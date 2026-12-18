// cornerstone puzzle15: one BFS expansion of the 15-puzzle: n-ary iterations, `superpose`/`collapse` routines
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 0869f51249dcdff3b2cd
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"frontier", 1 paths
// value: 2 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x00\x01\x01" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x01" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x01" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01" as &[u8]]));
static L12: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L13: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L14: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x00\x01\x00\x01\x01" as &[u8]]));
static L15: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x00\x01\x01" as &[u8]]));
static L16: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x01\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x01\x00\x01\x00\x01\x01\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x01\x01\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x01\x01\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x01\x01\x01\x01\x01\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x01\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x01\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x01\x01\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x01\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x01\x01\x00\x01\x01\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x01\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x01\x01" as &[u8], b"\x01\x01\x00\x01\x00\x01\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x01" as &[u8], b"\x01\x01\x01\x00\x00\x00\x00\x01\x01\x01\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x01" as &[u8], b"\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x01\x01\x00\x01\x01\x01\x00\x01\x01\x01\x01" as &[u8], b"\x01\x01\x01\x00\x01\x01\x01\x01\x01\x00\x01\x01" as &[u8]]));
static L17: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x01\x01\x01" as &[u8]]));
static L18: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L19: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L20: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x00\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L21: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L22: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L23: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x00\x00\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L24: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x00\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L25: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L26: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L27: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L28: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L29: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L30: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L31: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L32: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L33: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d5 = b0.path().len();
    rt.enter();
    let mut s2 = zp::Space::new();
    {
      let mut wz3 = s2.write_zipper();
      for h4 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4);
        let s6 = r0(rt, n0, &mut *b0);
        wz3.join_map_into(s6);
        b0.ascend_byte();
      }
      for h7 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h7);
        let s8 = r1(rt, n0, &mut *b0);
        wz3.join_map_into(s8);
        b0.ascend_byte();
      }
    }
    let res9 = s2;
    rt.leave();
    res9
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d13 = b0.path().len();
    rt.enter();
    let mut z50 = L16.read_zipper();
    let mut s10 = zp::Space::new();
    {
      let mut wz11 = s10.write_zipper();
      for h12 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h12);
        let s14 = r0(rt, n0, &mut *b0);
        wz11.join_map_into(s14);
        b0.ascend_byte();
      }
      for h15 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h15);
        let p16 = zp::cat_path(&b0.path()[n0..d13], b"\x01");
        let s17 = zp::single(&p16);
        let s18 = zp::inter(&s17, &L0);
        let s19 = r3(rt, &mut s18.read_zipper());
        let s20 = zp::inter(&s17, &L1);
        let s21 = r3(rt, &mut s20.read_zipper());
        let s22 = zp::inter(&s17, &L2);
        let s23 = r3(rt, &mut s22.read_zipper());
        let s24 = zp::inter(&s17, &L3);
        let s25 = r3(rt, &mut s24.read_zipper());
        let s26 = zp::inter(&s17, &L4);
        let s27 = r3(rt, &mut s26.read_zipper());
        let s28 = zp::inter(&s17, &L5);
        let s29 = r3(rt, &mut s28.read_zipper());
        let s30 = zp::inter(&s17, &L6);
        let s31 = r3(rt, &mut s30.read_zipper());
        let s32 = zp::inter(&s17, &L7);
        let s33 = r3(rt, &mut s32.read_zipper());
        let s34 = zp::inter(&s17, &L8);
        let s35 = r3(rt, &mut s34.read_zipper());
        let s36 = zp::inter(&s17, &L9);
        let s37 = r3(rt, &mut s36.read_zipper());
        let s38 = zp::inter(&s17, &L10);
        let s39 = r3(rt, &mut s38.read_zipper());
        let s40 = zp::inter(&s17, &L11);
        let s41 = r3(rt, &mut s40.read_zipper());
        let s42 = zp::inter(&s17, &L12);
        let s43 = r3(rt, &mut s42.read_zipper());
        let s44 = zp::inter(&s17, &L13);
        let s45 = r3(rt, &mut s44.read_zipper());
        let s46 = zp::inter(&s17, &L14);
        let s47 = r3(rt, &mut s46.read_zipper());
        let s48 = zp::inter(&s17, &L15);
        let s49 = r3(rt, &mut s48.read_zipper());
        let s51 = r4(rt, 0, &mut z50);
        let s52 = r2(rt, d13 + 1, &p16, &mut *b0, &s19, &s21, &s23, &s25, &s27, &s29, &s31, &s33, &s35, &s37, &s39, &s41, &s43, &s45, &s47, &s49, &mut { let mut z = s51.read_zipper(); z.descend_to(&p16); z }, &mut s51.read_zipper());
        wz11.join_map_into(s52);
        b0.ascend_byte();
      }
    }
    let res53 = s10;
    rt.leave();
    res53
}

fn r2(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d57 = b0.path().len();
    rt.enter();
    let mut s54 = zp::Space::new();
    {
      let mut wz55 = s54.write_zipper();
      for h56 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h56);
        let s58 = r2(rt, n0, a1, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz55.join_map_into(s58);
        b0.ascend_byte();
      }
      for h59 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h59);
        let s60 = r5(rt, n0, a1, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz55.join_map_into(s60);
        b0.ascend_byte();
      }
    }
    let res61 = s54;
    rt.leave();
    res61
}

fn r3(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s62 = zp::Space::new();
    {
      let mut wz63 = s62.write_zipper();
      for h64 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h64);
        let s65 = r3(rt, &mut *b0);
        wz63.join_map_into(s65);
        b0.ascend_byte();
      }
      for h66 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h66);
        let s67 = r6(rt, &mut *b0);
        wz63.join_map_into(s67);
        b0.ascend_byte();
      }
    }
    let res68 = s62;
    rt.leave();
    res68
}

fn r4(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d72 = b0.path().len();
    rt.enter();
    let mut s69 = zp::Space::new();
    {
      let mut wz70 = s69.write_zipper();
      for h71 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h71);
        let s73 = r4(rt, n0, &mut *b0);
        wz70.join_map_into(s73);
        b0.ascend_byte();
      }
      for h74 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h74);
        let s75 = r7(rt, n0, &mut *b0);
        wz70.join_map_into(s75);
        b0.ascend_byte();
      }
    }
    let res76 = s69;
    rt.leave();
    res76
}

fn r5(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d80 = b0.path().len();
    rt.enter();
    let mut s77 = zp::Space::new();
    {
      let mut wz78 = s77.write_zipper();
      for h79 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h79);
        let s81 = r2(rt, n0, a1, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz78.join_map_into(s81);
        b0.ascend_byte();
      }
      for h82 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h82);
        let p83 = zp::cat_path(&b0.path()[n0..d80], b"\x01");
        let s84 = r8(rt, d80 + 1, &p83, a1, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz78.join_map_into(s84);
        b0.ascend_byte();
      }
    }
    let res85 = s77;
    rt.leave();
    res85
}

fn r6(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s86 = zp::Space::new();
    {
      let mut wz87 = s86.write_zipper();
      for h88 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h88);
        let s89 = r3(rt, &mut *b0);
        wz87.join_map_into(s89);
        b0.ascend_byte();
      }
      for h90 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h90);
        wz87.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let res91 = s86;
    rt.leave();
    res91
}

fn r7(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d95 = b0.path().len();
    rt.enter();
    let mut s92 = zp::Space::new();
    {
      let mut wz93 = s92.write_zipper();
      for h94 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h94);
        let s96 = r4(rt, n0, &mut *b0);
        wz93.join_map_into(s96);
        b0.ascend_byte();
      }
      for h97 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h97);
        let p98 = zp::cat_path(&b0.path()[n0..d95], b"\x01");
        let s99 = r9(rt, d95 + 1, &p98, &mut *b0);
        wz93.join_map_into(s99);
        b0.ascend_byte();
      }
    }
    let res100 = s92;
    rt.leave();
    res100
}

fn r8(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d104 = b0.path().len();
    rt.enter();
    let mut s101 = zp::Space::new();
    {
      let mut wz102 = s101.write_zipper();
      for h103 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h103);
        let s105 = r8(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz102.join_map_into(s105);
        b0.ascend_byte();
      }
      for h106 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h106);
        let s107 = r10(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz102.join_map_into(s107);
        b0.ascend_byte();
      }
    }
    let res108 = s101;
    rt.leave();
    res108
}

fn r9(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d112 = b0.path().len();
    rt.enter();
    let mut s109 = zp::Space::new();
    {
      let mut wz110 = s109.write_zipper();
      for h111 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h111);
        let s113 = r9(rt, n0, a1, &mut *b0);
        wz110.join_map_into(s113);
        b0.ascend_byte();
      }
      for h114 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h114);
        let s115 = r11(rt, n0, a1, &mut *b0);
        wz110.join_map_into(s115);
        b0.ascend_byte();
      }
    }
    let res116 = s109;
    rt.leave();
    res116
}

fn r10(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d120 = b0.path().len();
    rt.enter();
    let mut s117 = zp::Space::new();
    {
      let mut wz118 = s117.write_zipper();
      for h119 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h119);
        let s121 = r8(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz118.join_map_into(s121);
        b0.ascend_byte();
      }
      for h122 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h122);
        let p123 = zp::cat_path(&b0.path()[n0..d120], b"\x01");
        let s124 = r12(rt, d120 + 1, a1, &p123, a2, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz118.join_map_into(s124);
        b0.ascend_byte();
      }
    }
    let res125 = s117;
    rt.leave();
    res125
}

fn r11(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d129 = b0.path().len();
    rt.enter();
    let mut s126 = zp::Space::new();
    {
      let mut wz127 = s126.write_zipper();
      for h128 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h128);
        let s130 = r9(rt, n0, a1, &mut *b0);
        wz127.join_map_into(s130);
        b0.ascend_byte();
      }
      for h131 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h131);
        let p132 = zp::cat_path(&b0.path()[n0..d129], b"\x01");
        let p133 = zp::cat_path(a1, &p132);
        wz127.descend_to(&p133);
        let s134 = r13(rt, d129 + 1, &mut *b0);
        let s135 = zp::raf(&L17, &s134);
        wz127.join_map_into(s135);
        wz127.join_into(&*b0);
        wz127.ascend((&p133).len());
        b0.ascend_byte();
      }
    }
    let res136 = s126;
    rt.leave();
    res136
}

fn r12(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d140 = b0.path().len();
    rt.enter();
    let mut s137 = zp::Space::new();
    {
      let mut wz138 = s137.write_zipper();
      for h139 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h139);
        let s141 = r12(rt, n0, a1, a2, a3, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz138.join_map_into(s141);
        b0.ascend_byte();
      }
      for h142 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h142);
        let s143 = r14(rt, n0, a1, a2, a3, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz138.join_map_into(s143);
        b0.ascend_byte();
      }
    }
    let res144 = s137;
    rt.leave();
    res144
}

fn r13(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d148 = b0.path().len();
    rt.enter();
    let mut s145 = zp::Space::new();
    {
      let mut wz146 = s145.write_zipper();
      for h147 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h147);
        let s149 = r13(rt, n0, &mut *b0);
        wz146.join_map_into(s149);
        b0.ascend_byte();
      }
      for h150 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h150);
        let s151 = r15(rt, n0, &mut *b0);
        wz146.join_map_into(s151);
        b0.ascend_byte();
      }
    }
    let res152 = s145;
    rt.leave();
    res152
}

fn r14(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d156 = b0.path().len();
    rt.enter();
    let mut s153 = zp::Space::new();
    {
      let mut wz154 = s153.write_zipper();
      for h155 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h155);
        let s157 = r12(rt, n0, a1, a2, a3, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz154.join_map_into(s157);
        b0.ascend_byte();
      }
      for h158 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h158);
        let p159 = zp::cat_path(&b0.path()[n0..d156], b"\x01");
        let s160 = r16(rt, d156 + 1, a1, a2, &p159, a3, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz154.join_map_into(s160);
        b0.ascend_byte();
      }
    }
    let res161 = s153;
    rt.leave();
    res161
}

fn r15(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d165 = b0.path().len();
    rt.enter();
    let mut s162 = zp::Space::new();
    {
      let mut wz163 = s162.write_zipper();
      for h164 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h164);
        let s166 = r13(rt, n0, &mut *b0);
        wz163.join_map_into(s166);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p167 = zp::cat_path(&b0.path()[n0..d165], b"\x01");
        wz163.descend_to(&p167);
        wz163.set_val(());
        wz163.ascend((&p167).len());
      }
    }
    let res168 = s162;
    rt.leave();
    res168
}

fn r16(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d172 = b0.path().len();
    rt.enter();
    let mut s169 = zp::Space::new();
    {
      let mut wz170 = s169.write_zipper();
      for h171 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h171);
        let s173 = r16(rt, n0, a1, a2, a3, a4, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz170.join_map_into(s173);
        b0.ascend_byte();
      }
      for h174 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h174);
        let s175 = r17(rt, n0, a1, a2, a3, a4, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz170.join_map_into(s175);
        b0.ascend_byte();
      }
    }
    let res176 = s169;
    rt.leave();
    res176
}

fn r17(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d180 = b0.path().len();
    rt.enter();
    let mut s177 = zp::Space::new();
    {
      let mut wz178 = s177.write_zipper();
      for h179 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h179);
        let s181 = r16(rt, n0, a1, a2, a3, a4, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz178.join_map_into(s181);
        b0.ascend_byte();
      }
      for h182 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h182);
        let p183 = zp::cat_path(&b0.path()[n0..d180], b"\x01");
        let s184 = r18(rt, d180 + 1, a1, a2, a3, &p183, a4, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz178.join_map_into(s184);
        b0.ascend_byte();
      }
    }
    let res185 = s177;
    rt.leave();
    res185
}

fn r18(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d189 = b0.path().len();
    rt.enter();
    let mut s186 = zp::Space::new();
    {
      let mut wz187 = s186.write_zipper();
      for h188 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h188);
        let s190 = r18(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz187.join_map_into(s190);
        b0.ascend_byte();
      }
      for h191 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h191);
        let s192 = r19(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz187.join_map_into(s192);
        b0.ascend_byte();
      }
    }
    let res193 = s186;
    rt.leave();
    res193
}

fn r19(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d197 = b0.path().len();
    rt.enter();
    let mut s194 = zp::Space::new();
    {
      let mut wz195 = s194.write_zipper();
      for h196 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h196);
        let s198 = r18(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz195.join_map_into(s198);
        b0.ascend_byte();
      }
      for h199 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h199);
        let p200 = zp::cat_path(&b0.path()[n0..d197], b"\x01");
        let s201 = r20(rt, d197 + 1, a1, a2, a3, a4, &p200, a5, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz195.join_map_into(s201);
        b0.ascend_byte();
      }
    }
    let res202 = s194;
    rt.leave();
    res202
}

fn r20(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d206 = b0.path().len();
    rt.enter();
    let mut s203 = zp::Space::new();
    {
      let mut wz204 = s203.write_zipper();
      for h205 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h205);
        let s207 = r20(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz204.join_map_into(s207);
        b0.ascend_byte();
      }
      for h208 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h208);
        let s209 = r21(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz204.join_map_into(s209);
        b0.ascend_byte();
      }
    }
    let res210 = s203;
    rt.leave();
    res210
}

fn r21(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d214 = b0.path().len();
    rt.enter();
    let mut s211 = zp::Space::new();
    {
      let mut wz212 = s211.write_zipper();
      for h213 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h213);
        let s215 = r20(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz212.join_map_into(s215);
        b0.ascend_byte();
      }
      for h216 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h216);
        let p217 = zp::cat_path(&b0.path()[n0..d214], b"\x01");
        let s218 = r22(rt, d214 + 1, a1, a2, a3, a4, a5, &p217, a6, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz212.join_map_into(s218);
        b0.ascend_byte();
      }
    }
    let res219 = s211;
    rt.leave();
    res219
}

fn r22(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d223 = b0.path().len();
    rt.enter();
    let mut s220 = zp::Space::new();
    {
      let mut wz221 = s220.write_zipper();
      for h222 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h222);
        let s224 = r22(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz221.join_map_into(s224);
        b0.ascend_byte();
      }
      for h225 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h225);
        let s226 = r23(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz221.join_map_into(s226);
        b0.ascend_byte();
      }
    }
    let res227 = s220;
    rt.leave();
    res227
}

fn r23(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d231 = b0.path().len();
    rt.enter();
    let mut s228 = zp::Space::new();
    {
      let mut wz229 = s228.write_zipper();
      for h230 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h230);
        let s232 = r22(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz229.join_map_into(s232);
        b0.ascend_byte();
      }
      for h233 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h233);
        let p234 = zp::cat_path(&b0.path()[n0..d231], b"\x01");
        let s235 = r24(rt, d231 + 1, a1, a2, a3, a4, a5, a6, &p234, a7, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz229.join_map_into(s235);
        b0.ascend_byte();
      }
    }
    let res236 = s228;
    rt.leave();
    res236
}

fn r24(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d240 = b0.path().len();
    rt.enter();
    let mut s237 = zp::Space::new();
    {
      let mut wz238 = s237.write_zipper();
      for h239 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h239);
        let s241 = r24(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz238.join_map_into(s241);
        b0.ascend_byte();
      }
      for h242 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h242);
        let s243 = r25(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz238.join_map_into(s243);
        b0.ascend_byte();
      }
    }
    let res244 = s237;
    rt.leave();
    res244
}

fn r25(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d248 = b0.path().len();
    rt.enter();
    let mut s245 = zp::Space::new();
    {
      let mut wz246 = s245.write_zipper();
      for h247 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h247);
        let s249 = r24(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz246.join_map_into(s249);
        b0.ascend_byte();
      }
      for h250 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h250);
        let p251 = zp::cat_path(&b0.path()[n0..d248], b"\x01");
        let s252 = r26(rt, d248 + 1, a1, a2, a3, a4, a5, a6, a7, &p251, a8, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz246.join_map_into(s252);
        b0.ascend_byte();
      }
    }
    let res253 = s245;
    rt.leave();
    res253
}

fn r26(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d257 = b0.path().len();
    rt.enter();
    let mut s254 = zp::Space::new();
    {
      let mut wz255 = s254.write_zipper();
      for h256 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h256);
        let s258 = r26(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz255.join_map_into(s258);
        b0.ascend_byte();
      }
      for h259 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h259);
        let s260 = r27(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz255.join_map_into(s260);
        b0.ascend_byte();
      }
    }
    let res261 = s254;
    rt.leave();
    res261
}

fn r27(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d265 = b0.path().len();
    rt.enter();
    let mut s262 = zp::Space::new();
    {
      let mut wz263 = s262.write_zipper();
      for h264 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h264);
        let s266 = r26(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz263.join_map_into(s266);
        b0.ascend_byte();
      }
      for h267 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h267);
        let p268 = zp::cat_path(&b0.path()[n0..d265], b"\x01");
        let s269 = r28(rt, d265 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p268, a9, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz263.join_map_into(s269);
        b0.ascend_byte();
      }
    }
    let res270 = s262;
    rt.leave();
    res270
}

fn r28(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d274 = b0.path().len();
    rt.enter();
    let mut s271 = zp::Space::new();
    {
      let mut wz272 = s271.write_zipper();
      for h273 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h273);
        let s275 = r28(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz272.join_map_into(s275);
        b0.ascend_byte();
      }
      for h276 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h276);
        let s277 = r29(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz272.join_map_into(s277);
        b0.ascend_byte();
      }
    }
    let res278 = s271;
    rt.leave();
    res278
}

fn r29(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d282 = b0.path().len();
    rt.enter();
    let mut s279 = zp::Space::new();
    {
      let mut wz280 = s279.write_zipper();
      for h281 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h281);
        let s283 = r28(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz280.join_map_into(s283);
        b0.ascend_byte();
      }
      for h284 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h284);
        let p285 = zp::cat_path(&b0.path()[n0..d282], b"\x01");
        let s286 = r30(rt, d282 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p285, a10, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz280.join_map_into(s286);
        b0.ascend_byte();
      }
    }
    let res287 = s279;
    rt.leave();
    res287
}

fn r30(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d291 = b0.path().len();
    rt.enter();
    let mut s288 = zp::Space::new();
    {
      let mut wz289 = s288.write_zipper();
      for h290 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h290);
        let s292 = r30(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz289.join_map_into(s292);
        b0.ascend_byte();
      }
      for h293 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h293);
        let s294 = r31(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz289.join_map_into(s294);
        b0.ascend_byte();
      }
    }
    let res295 = s288;
    rt.leave();
    res295
}

fn r31(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d299 = b0.path().len();
    rt.enter();
    let mut s296 = zp::Space::new();
    {
      let mut wz297 = s296.write_zipper();
      for h298 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h298);
        let s300 = r30(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz297.join_map_into(s300);
        b0.ascend_byte();
      }
      for h301 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h301);
        let p302 = zp::cat_path(&b0.path()[n0..d299], b"\x01");
        let s303 = r32(rt, d299 + 1, a1, a2, &p302, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz297.join_map_into(s303);
        b0.ascend_byte();
      }
    }
    let res304 = s296;
    rt.leave();
    res304
}

fn r32(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d308 = b0.path().len();
    rt.enter();
    let mut s305 = zp::Space::new();
    {
      let mut wz306 = s305.write_zipper();
      for h307 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h307);
        let s309 = r32(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz306.join_map_into(s309);
        b0.ascend_byte();
      }
      for h310 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h310);
        let s311 = r33(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz306.join_map_into(s311);
        b0.ascend_byte();
      }
    }
    let res312 = s305;
    rt.leave();
    res312
}

fn r33(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d316 = b0.path().len();
    rt.enter();
    let mut s313 = zp::Space::new();
    {
      let mut wz314 = s313.write_zipper();
      for h315 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h315);
        let s317 = r32(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz314.join_map_into(s317);
        b0.ascend_byte();
      }
      for h318 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h318);
        let p319 = zp::cat_path(&b0.path()[n0..d316], b"\x01");
        let s320 = r34(rt, d316 + 1, a1, a2, a3, &p319, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz314.join_map_into(s320);
        b0.ascend_byte();
      }
    }
    let res321 = s313;
    rt.leave();
    res321
}

fn r34(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d325 = b0.path().len();
    rt.enter();
    let mut s322 = zp::Space::new();
    {
      let mut wz323 = s322.write_zipper();
      for h324 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h324);
        let s326 = r34(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz323.join_map_into(s326);
        b0.ascend_byte();
      }
      for h327 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h327);
        let s328 = r35(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz323.join_map_into(s328);
        b0.ascend_byte();
      }
    }
    let res329 = s322;
    rt.leave();
    res329
}

fn r35(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d333 = b0.path().len();
    rt.enter();
    let mut s330 = zp::Space::new();
    {
      let mut wz331 = s330.write_zipper();
      for h332 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h332);
        let s334 = r34(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz331.join_map_into(s334);
        b0.ascend_byte();
      }
      for h335 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h335);
        let p336 = zp::cat_path(&b0.path()[n0..d333], b"\x01");
        let s337 = r36(rt, d333 + 1, a1, a2, a3, a4, &p336, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz331.join_map_into(s337);
        b0.ascend_byte();
      }
    }
    let res338 = s330;
    rt.leave();
    res338
}

fn r36(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d342 = b0.path().len();
    rt.enter();
    let mut s339 = zp::Space::new();
    {
      let mut wz340 = s339.write_zipper();
      for h341 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h341);
        let s343 = r36(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz340.join_map_into(s343);
        b0.ascend_byte();
      }
      for h344 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h344);
        let s345 = r37(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz340.join_map_into(s345);
        b0.ascend_byte();
      }
    }
    let res346 = s339;
    rt.leave();
    res346
}

fn r37(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d350 = b0.path().len();
    rt.enter();
    let mut s347 = zp::Space::new();
    {
      let mut wz348 = s347.write_zipper();
      for h349 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h349);
        let s351 = r36(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz348.join_map_into(s351);
        b0.ascend_byte();
      }
      for h352 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h352);
        let p353 = zp::cat_path(&b0.path()[n0..d350], b"\x01");
        let s354 = r38(rt, d350 + 1, a1, a2, a3, a4, a5, &p353, a6, a7, a8, a9, a10, a11, a12, a13, a14, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz348.join_map_into(s354);
        b0.ascend_byte();
      }
    }
    let res355 = s347;
    rt.leave();
    res355
}

fn r38(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], a15: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d359 = b0.path().len();
    rt.enter();
    let mut s356 = zp::Space::new();
    {
      let mut wz357 = s356.write_zipper();
      for h358 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h358);
        let s360 = r38(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz357.join_map_into(s360);
        b0.ascend_byte();
      }
      for h361 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h361);
        let s362 = r39(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz357.join_map_into(s362);
        b0.ascend_byte();
      }
    }
    let res363 = s356;
    rt.leave();
    res363
}

fn r39(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], a15: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d367 = b0.path().len();
    rt.enter();
    let mut s364 = zp::Space::new();
    {
      let mut wz365 = s364.write_zipper();
      for h366 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h366);
        let s368 = r38(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz365.join_map_into(s368);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p369 = zp::cat_path(a1, a2);
        let p370 = zp::cat_path(&p369, a7);
        let p371 = zp::cat_path(&p370, a8);
        let p372 = zp::cat_path(&p371, a9);
        let p373 = zp::cat_path(&p372, a10);
        let p374 = zp::cat_path(&p373, a11);
        let p375 = zp::cat_path(&p374, a12);
        let p376 = zp::cat_path(&p375, a13);
        let p377 = zp::cat_path(&p376, a14);
        let p378 = zp::cat_path(&p377, a3);
        let p379 = zp::cat_path(&p378, a4);
        let p380 = zp::cat_path(&p379, a5);
        let p381 = zp::cat_path(&p380, a6);
        let p382 = zp::cat_path(&b0.path()[n0..d367], b"\x01");
        let p383 = zp::cat_path(&p381, &p382);
        let s384 = zp::single(&p383);
        let s385 = r42(rt, 0, &mut s384.read_zipper());
        let s386 = zp::cat(b1, &s385);
        let s387 = r43(rt, 0, &mut s384.read_zipper());
        let s388 = zp::cat(b2, &s387);
        let s389 = r44(rt, 0, &mut s384.read_zipper());
        let s390 = zp::cat(b3, &s389);
        let s391 = r45(rt, 0, &mut s384.read_zipper());
        let s392 = zp::cat(b4, &s391);
        let s393 = r46(rt, 0, &mut s384.read_zipper());
        let s394 = zp::cat(b5, &s393);
        let s395 = r47(rt, 0, &mut s384.read_zipper());
        let s396 = zp::cat(b6, &s395);
        let s397 = r48(rt, 0, &mut s384.read_zipper());
        let s398 = zp::cat(b7, &s397);
        let s399 = r49(rt, 0, &mut s384.read_zipper());
        let s400 = zp::cat(b8, &s399);
        let s401 = r50(rt, 0, &mut s384.read_zipper());
        let s402 = zp::cat(b9, &s401);
        let s403 = r51(rt, 0, &mut s384.read_zipper());
        let s404 = zp::cat(b10, &s403);
        let s405 = r52(rt, 0, &mut s384.read_zipper());
        let s406 = zp::cat(b11, &s405);
        let s407 = r53(rt, 0, &mut s384.read_zipper());
        let s408 = zp::cat(b12, &s407);
        let s409 = r54(rt, 0, &mut s384.read_zipper());
        let s410 = zp::cat(b13, &s409);
        let s411 = r55(rt, 0, &mut s384.read_zipper());
        let s412 = zp::cat(b14, &s411);
        let s413 = r56(rt, 0, &mut s384.read_zipper());
        let s414 = zp::cat(b15, &s413);
        let s415 = r57(rt, 0, &mut s384.read_zipper());
        let s416 = zp::cat(b16, &s415);
        let mut s417 = s386.clone();
        zp::grow(&mut s417, s388.clone());
        zp::grow(&mut s417, s390.clone());
        zp::grow(&mut s417, s392.clone());
        zp::grow(&mut s417, s394.clone());
        zp::grow(&mut s417, s396.clone());
        zp::grow(&mut s417, s398.clone());
        zp::grow(&mut s417, s400.clone());
        zp::grow(&mut s417, s402.clone());
        zp::grow(&mut s417, s404.clone());
        zp::grow(&mut s417, s406.clone());
        zp::grow(&mut s417, s408.clone());
        zp::grow(&mut s417, s410.clone());
        zp::grow(&mut s417, s412.clone());
        zp::grow(&mut s417, s414.clone());
        zp::grow(&mut s417, s416.clone());
        let s418 = r41(rt, 0, a15, &mut s417.read_zipper(), &mut *b17);
        let s419 = r40(rt, 0, a15, &mut s418.read_zipper(), &mut *b18);
        wz365.join_map_into(s419);
      }
    }
    let res420 = s364;
    rt.leave();
    res420
}

fn r40(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d424 = b0.path().len();
    rt.enter();
    let mut s421 = zp::Space::new();
    {
      let mut wz422 = s421.write_zipper();
      for h423 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h423);
        let s425 = r40(rt, n0, a1, &mut *b0, &mut *b1);
        wz422.join_map_into(s425);
        b0.ascend_byte();
      }
      for h426 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h426);
        let s427 = r58(rt, n0, a1, &mut *b0, &mut *b1);
        wz422.join_map_into(s427);
        b0.ascend_byte();
      }
    }
    let res428 = s421;
    rt.leave();
    res428
}

fn r41(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d432 = b0.path().len();
    rt.enter();
    let mut s429 = zp::Space::new();
    {
      let mut wz430 = s429.write_zipper();
      for h431 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h431);
        let s433 = r41(rt, n0, a1, &mut *b0, &mut *b1);
        wz430.join_map_into(s433);
        b0.ascend_byte();
      }
      for h434 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h434);
        let s435 = r59(rt, n0, a1, &mut *b0, &mut *b1);
        wz430.join_map_into(s435);
        b0.ascend_byte();
      }
    }
    let res436 = s429;
    rt.leave();
    res436
}

fn r42(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d440 = b0.path().len();
    rt.enter();
    let mut s437 = zp::Space::new();
    {
      let mut wz438 = s437.write_zipper();
      for h439 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h439);
        let s441 = r42(rt, n0, &mut *b0);
        wz438.join_map_into(s441);
        b0.ascend_byte();
      }
      for h442 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h442);
        let s443 = r60(rt, n0, &mut *b0);
        wz438.join_map_into(s443);
        b0.ascend_byte();
      }
    }
    let res444 = s437;
    rt.leave();
    res444
}

fn r43(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d448 = b0.path().len();
    rt.enter();
    let mut s445 = zp::Space::new();
    {
      let mut wz446 = s445.write_zipper();
      for h447 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h447);
        let s449 = r43(rt, n0, &mut *b0);
        wz446.join_map_into(s449);
        b0.ascend_byte();
      }
      for h450 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h450);
        let s451 = r61(rt, n0, &mut *b0);
        wz446.join_map_into(s451);
        b0.ascend_byte();
      }
    }
    let res452 = s445;
    rt.leave();
    res452
}

fn r44(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d456 = b0.path().len();
    rt.enter();
    let mut s453 = zp::Space::new();
    {
      let mut wz454 = s453.write_zipper();
      for h455 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h455);
        let s457 = r44(rt, n0, &mut *b0);
        wz454.join_map_into(s457);
        b0.ascend_byte();
      }
      for h458 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h458);
        let s459 = r62(rt, n0, &mut *b0);
        wz454.join_map_into(s459);
        b0.ascend_byte();
      }
    }
    let res460 = s453;
    rt.leave();
    res460
}

fn r45(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d464 = b0.path().len();
    rt.enter();
    let mut s461 = zp::Space::new();
    {
      let mut wz462 = s461.write_zipper();
      for h463 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h463);
        let s465 = r45(rt, n0, &mut *b0);
        wz462.join_map_into(s465);
        b0.ascend_byte();
      }
      for h466 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h466);
        let s467 = r63(rt, n0, &mut *b0);
        wz462.join_map_into(s467);
        b0.ascend_byte();
      }
    }
    let res468 = s461;
    rt.leave();
    res468
}

fn r46(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d472 = b0.path().len();
    rt.enter();
    let mut s469 = zp::Space::new();
    {
      let mut wz470 = s469.write_zipper();
      for h471 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h471);
        let s473 = r46(rt, n0, &mut *b0);
        wz470.join_map_into(s473);
        b0.ascend_byte();
      }
      for h474 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h474);
        let s475 = r64(rt, n0, &mut *b0);
        wz470.join_map_into(s475);
        b0.ascend_byte();
      }
    }
    let res476 = s469;
    rt.leave();
    res476
}

fn r47(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d480 = b0.path().len();
    rt.enter();
    let mut s477 = zp::Space::new();
    {
      let mut wz478 = s477.write_zipper();
      for h479 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h479);
        let s481 = r47(rt, n0, &mut *b0);
        wz478.join_map_into(s481);
        b0.ascend_byte();
      }
      for h482 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h482);
        let s483 = r65(rt, n0, &mut *b0);
        wz478.join_map_into(s483);
        b0.ascend_byte();
      }
    }
    let res484 = s477;
    rt.leave();
    res484
}

fn r48(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d488 = b0.path().len();
    rt.enter();
    let mut s485 = zp::Space::new();
    {
      let mut wz486 = s485.write_zipper();
      for h487 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h487);
        let s489 = r48(rt, n0, &mut *b0);
        wz486.join_map_into(s489);
        b0.ascend_byte();
      }
      for h490 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h490);
        let s491 = r66(rt, n0, &mut *b0);
        wz486.join_map_into(s491);
        b0.ascend_byte();
      }
    }
    let res492 = s485;
    rt.leave();
    res492
}

fn r49(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d496 = b0.path().len();
    rt.enter();
    let mut s493 = zp::Space::new();
    {
      let mut wz494 = s493.write_zipper();
      for h495 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h495);
        let s497 = r49(rt, n0, &mut *b0);
        wz494.join_map_into(s497);
        b0.ascend_byte();
      }
      for h498 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h498);
        let s499 = r67(rt, n0, &mut *b0);
        wz494.join_map_into(s499);
        b0.ascend_byte();
      }
    }
    let res500 = s493;
    rt.leave();
    res500
}

fn r50(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d504 = b0.path().len();
    rt.enter();
    let mut s501 = zp::Space::new();
    {
      let mut wz502 = s501.write_zipper();
      for h503 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h503);
        let s505 = r50(rt, n0, &mut *b0);
        wz502.join_map_into(s505);
        b0.ascend_byte();
      }
      for h506 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h506);
        let s507 = r68(rt, n0, &mut *b0);
        wz502.join_map_into(s507);
        b0.ascend_byte();
      }
    }
    let res508 = s501;
    rt.leave();
    res508
}

fn r51(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d512 = b0.path().len();
    rt.enter();
    let mut s509 = zp::Space::new();
    {
      let mut wz510 = s509.write_zipper();
      for h511 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h511);
        let s513 = r51(rt, n0, &mut *b0);
        wz510.join_map_into(s513);
        b0.ascend_byte();
      }
      for h514 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h514);
        let s515 = r69(rt, n0, &mut *b0);
        wz510.join_map_into(s515);
        b0.ascend_byte();
      }
    }
    let res516 = s509;
    rt.leave();
    res516
}

fn r52(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d520 = b0.path().len();
    rt.enter();
    let mut s517 = zp::Space::new();
    {
      let mut wz518 = s517.write_zipper();
      for h519 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h519);
        let s521 = r52(rt, n0, &mut *b0);
        wz518.join_map_into(s521);
        b0.ascend_byte();
      }
      for h522 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h522);
        let s523 = r70(rt, n0, &mut *b0);
        wz518.join_map_into(s523);
        b0.ascend_byte();
      }
    }
    let res524 = s517;
    rt.leave();
    res524
}

fn r53(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d528 = b0.path().len();
    rt.enter();
    let mut s525 = zp::Space::new();
    {
      let mut wz526 = s525.write_zipper();
      for h527 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h527);
        let s529 = r53(rt, n0, &mut *b0);
        wz526.join_map_into(s529);
        b0.ascend_byte();
      }
      for h530 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h530);
        let s531 = r71(rt, n0, &mut *b0);
        wz526.join_map_into(s531);
        b0.ascend_byte();
      }
    }
    let res532 = s525;
    rt.leave();
    res532
}

fn r54(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d536 = b0.path().len();
    rt.enter();
    let mut s533 = zp::Space::new();
    {
      let mut wz534 = s533.write_zipper();
      for h535 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h535);
        let s537 = r54(rt, n0, &mut *b0);
        wz534.join_map_into(s537);
        b0.ascend_byte();
      }
      for h538 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h538);
        let s539 = r72(rt, n0, &mut *b0);
        wz534.join_map_into(s539);
        b0.ascend_byte();
      }
    }
    let res540 = s533;
    rt.leave();
    res540
}

fn r55(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d544 = b0.path().len();
    rt.enter();
    let mut s541 = zp::Space::new();
    {
      let mut wz542 = s541.write_zipper();
      for h543 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h543);
        let s545 = r55(rt, n0, &mut *b0);
        wz542.join_map_into(s545);
        b0.ascend_byte();
      }
      for h546 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h546);
        let s547 = r73(rt, n0, &mut *b0);
        wz542.join_map_into(s547);
        b0.ascend_byte();
      }
    }
    let res548 = s541;
    rt.leave();
    res548
}

fn r56(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d552 = b0.path().len();
    rt.enter();
    let mut s549 = zp::Space::new();
    {
      let mut wz550 = s549.write_zipper();
      for h551 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h551);
        let s553 = r56(rt, n0, &mut *b0);
        wz550.join_map_into(s553);
        b0.ascend_byte();
      }
      for h554 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h554);
        let s555 = r74(rt, n0, &mut *b0);
        wz550.join_map_into(s555);
        b0.ascend_byte();
      }
    }
    let res556 = s549;
    rt.leave();
    res556
}

fn r57(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d560 = b0.path().len();
    rt.enter();
    let mut s557 = zp::Space::new();
    {
      let mut wz558 = s557.write_zipper();
      for h559 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h559);
        let s561 = r57(rt, n0, &mut *b0);
        wz558.join_map_into(s561);
        b0.ascend_byte();
      }
      for h562 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h562);
        let s563 = r75(rt, n0, &mut *b0);
        wz558.join_map_into(s563);
        b0.ascend_byte();
      }
    }
    let res564 = s557;
    rt.leave();
    res564
}

fn r58(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d568 = b0.path().len();
    rt.enter();
    let mut s565 = zp::Space::new();
    {
      let mut wz566 = s565.write_zipper();
      for h567 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h567);
        let s569 = r40(rt, n0, a1, &mut *b0, &mut *b1);
        wz566.join_map_into(s569);
        b0.ascend_byte();
      }
      for h570 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h570);
        let p571 = zp::cat_path(&b0.path()[n0..d568], b"\x01");
        let p572 = zp::cat_path(a1, &p571);
        let p573 = zp::cat_path(&p572, a1);
        let s574 = b0.make_map();
        b0.descend_to(b"\x00\x01\x00\x01\x00\x01\x01");
        let s575 = b0.make_map();
        b0.ascend(7);
        b0.descend_to(b"\x01\x00\x00\x01\x00\x00\x01\x01");
        let s576 = b0.make_map();
        b0.ascend(8);
        let s577 = zp::cat(&s575, &s576);
        b0.descend_to(b"\x01\x00\x00\x01\x00\x01\x01");
        let s578 = b0.make_map();
        b0.ascend(7);
        let s579 = zp::cat(&s577, &s578);
        b0.descend_to(b"\x01\x00\x00\x01\x01");
        let s580 = b0.make_map();
        b0.ascend(5);
        let s581 = zp::cat(&s579, &s580);
        b0.descend_to(b"\x01\x00\x01\x00\x00\x00\x01\x01");
        let s582 = b0.make_map();
        b0.ascend(8);
        let s583 = zp::cat(&s581, &s582);
        b0.descend_to(b"\x01\x00\x01\x00\x00\x01\x01");
        let s584 = b0.make_map();
        b0.ascend(7);
        let s585 = zp::cat(&s583, &s584);
        b0.descend_to(b"\x01\x00\x01\x00\x01\x01");
        let s586 = b0.make_map();
        b0.ascend(6);
        let s587 = zp::cat(&s585, &s586);
        b0.descend_to(b"\x01\x00\x01\x01");
        let s588 = b0.make_map();
        b0.ascend(4);
        let s589 = zp::cat(&s587, &s588);
        b0.descend_to(b"\x01\x01");
        let s590 = b0.make_map();
        b0.ascend(2);
        let s591 = zp::cat(&s589, &s590);
        b0.descend_to(b"\x00\x01\x00\x01\x01");
        let s592 = b0.make_map();
        b0.ascend(5);
        let s593 = zp::cat(&s591, &s592);
        b0.descend_to(b"\x00\x01\x01");
        let s594 = b0.make_map();
        b0.ascend(3);
        let s595 = zp::cat(&s593, &s594);
        b0.descend_to(b"\x01\x00\x00\x00\x00\x00\x01\x01");
        let s596 = b0.make_map();
        b0.ascend(8);
        let s597 = zp::cat(&s595, &s596);
        b0.descend_to(b"\x01\x00\x00\x00\x00\x01\x01");
        let s598 = b0.make_map();
        b0.ascend(7);
        let s599 = zp::cat(&s597, &s598);
        b0.descend_to(b"\x01\x00\x00\x00\x01\x00\x01\x01");
        let s600 = b0.make_map();
        b0.ascend(8);
        let s601 = zp::cat(&s599, &s600);
        b0.descend_to(b"\x01\x00\x00\x00\x01\x01");
        let s602 = b0.make_map();
        b0.ascend(6);
        let s603 = zp::cat(&s601, &s602);
        b0.descend_to(b"\x00\x01\x00\x01\x00\x00\x01\x01");
        let s604 = b0.make_map();
        b0.ascend(8);
        let s605 = zp::cat(&s604, &s576);
        let s606 = zp::cat(&s605, &s578);
        let s607 = zp::cat(&s606, &s580);
        let s608 = zp::cat(&s607, &s582);
        let s609 = zp::cat(&s608, &s584);
        let s610 = zp::cat(&s609, &s586);
        let s611 = zp::cat(&s610, &s588);
        let s612 = zp::cat(&s611, &s590);
        let s613 = zp::cat(&s612, &s592);
        let s614 = zp::cat(&s613, &s594);
        let s615 = zp::cat(&s614, &s596);
        let s616 = zp::cat(&s615, &s598);
        let s617 = zp::cat(&s616, &s600);
        let s618 = zp::cat(&s617, &s602);
        let s619 = zp::cat(&s604, &s575);
        let s620 = zp::cat(&s619, &s578);
        let s621 = zp::cat(&s620, &s580);
        let s622 = zp::cat(&s621, &s582);
        let s623 = zp::cat(&s622, &s584);
        let s624 = zp::cat(&s623, &s586);
        let s625 = zp::cat(&s624, &s588);
        let s626 = zp::cat(&s625, &s590);
        let s627 = zp::cat(&s626, &s592);
        let s628 = zp::cat(&s627, &s594);
        let s629 = zp::cat(&s628, &s596);
        let s630 = zp::cat(&s629, &s598);
        let s631 = zp::cat(&s630, &s600);
        let s632 = zp::cat(&s631, &s602);
        let s633 = zp::cat(&s619, &s576);
        let s634 = zp::cat(&s633, &s580);
        let s635 = zp::cat(&s634, &s582);
        let s636 = zp::cat(&s635, &s584);
        let s637 = zp::cat(&s636, &s586);
        let s638 = zp::cat(&s637, &s588);
        let s639 = zp::cat(&s638, &s590);
        let s640 = zp::cat(&s639, &s592);
        let s641 = zp::cat(&s640, &s594);
        let s642 = zp::cat(&s641, &s596);
        let s643 = zp::cat(&s642, &s598);
        let s644 = zp::cat(&s643, &s600);
        let s645 = zp::cat(&s644, &s602);
        let s646 = zp::cat(&s633, &s578);
        let s647 = zp::cat(&s646, &s582);
        let s648 = zp::cat(&s647, &s584);
        let s649 = zp::cat(&s648, &s586);
        let s650 = zp::cat(&s649, &s588);
        let s651 = zp::cat(&s650, &s590);
        let s652 = zp::cat(&s651, &s592);
        let s653 = zp::cat(&s652, &s594);
        let s654 = zp::cat(&s653, &s596);
        let s655 = zp::cat(&s654, &s598);
        let s656 = zp::cat(&s655, &s600);
        let s657 = zp::cat(&s656, &s602);
        let s658 = zp::cat(&s646, &s580);
        let s659 = zp::cat(&s658, &s584);
        let s660 = zp::cat(&s659, &s586);
        let s661 = zp::cat(&s660, &s588);
        let s662 = zp::cat(&s661, &s590);
        let s663 = zp::cat(&s662, &s592);
        let s664 = zp::cat(&s663, &s594);
        let s665 = zp::cat(&s664, &s596);
        let s666 = zp::cat(&s665, &s598);
        let s667 = zp::cat(&s666, &s600);
        let s668 = zp::cat(&s667, &s602);
        let s669 = zp::cat(&s658, &s582);
        let s670 = zp::cat(&s669, &s586);
        let s671 = zp::cat(&s670, &s588);
        let s672 = zp::cat(&s671, &s590);
        let s673 = zp::cat(&s672, &s592);
        let s674 = zp::cat(&s673, &s594);
        let s675 = zp::cat(&s674, &s596);
        let s676 = zp::cat(&s675, &s598);
        let s677 = zp::cat(&s676, &s600);
        let s678 = zp::cat(&s677, &s602);
        let s679 = zp::cat(&s669, &s584);
        let s680 = zp::cat(&s679, &s588);
        let s681 = zp::cat(&s680, &s590);
        let s682 = zp::cat(&s681, &s592);
        let s683 = zp::cat(&s682, &s594);
        let s684 = zp::cat(&s683, &s596);
        let s685 = zp::cat(&s684, &s598);
        let s686 = zp::cat(&s685, &s600);
        let s687 = zp::cat(&s686, &s602);
        let s688 = zp::cat(&s679, &s586);
        let s689 = zp::cat(&s688, &s590);
        let s690 = zp::cat(&s689, &s592);
        let s691 = zp::cat(&s690, &s594);
        let s692 = zp::cat(&s691, &s596);
        let s693 = zp::cat(&s692, &s598);
        let s694 = zp::cat(&s693, &s600);
        let s695 = zp::cat(&s694, &s602);
        let s696 = zp::cat(&s688, &s588);
        let s697 = zp::cat(&s696, &s592);
        let s698 = zp::cat(&s697, &s594);
        let s699 = zp::cat(&s698, &s596);
        let s700 = zp::cat(&s699, &s598);
        let s701 = zp::cat(&s700, &s600);
        let s702 = zp::cat(&s701, &s602);
        let s703 = zp::cat(&s696, &s590);
        let s704 = zp::cat(&s703, &s594);
        let s705 = zp::cat(&s704, &s596);
        let s706 = zp::cat(&s705, &s598);
        let s707 = zp::cat(&s706, &s600);
        let s708 = zp::cat(&s707, &s602);
        let s709 = zp::cat(&s703, &s592);
        let s710 = zp::cat(&s709, &s596);
        let s711 = zp::cat(&s710, &s598);
        let s712 = zp::cat(&s711, &s600);
        let s713 = zp::cat(&s712, &s602);
        let s714 = zp::cat(&s709, &s594);
        let s715 = zp::cat(&s714, &s598);
        let s716 = zp::cat(&s715, &s600);
        let s717 = zp::cat(&s716, &s602);
        let s718 = zp::cat(&s714, &s596);
        let s719 = zp::cat(&s718, &s600);
        let s720 = zp::cat(&s719, &s602);
        let s721 = zp::cat(&s718, &s598);
        let s722 = zp::cat(&s721, &s602);
        let s723 = zp::cat(&s721, &s600);
        b1.descend_to(&p573);
        let s724 = r76(rt, b"", &mut *b1, &s574, &s603, &s618, &s632, &s645, &s657, &s668, &s678, &s687, &s695, &s702, &s708, &s713, &s717, &s720, &s722, &s723);
        b1.ascend((&p573).len());
        wz566.join_map_into(s724);
        b0.ascend_byte();
      }
    }
    let res725 = s565;
    rt.leave();
    res725
}

fn r59(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d729 = b0.path().len();
    let d732 = b1.path().len();
    rt.enter();
    let p731 = zp::cat_path(&b0.path()[n0..d729], b"\x01");
    let s733 = r77(rt, d732, &p731, &mut *b1);
    let mut s734 = zp::Space::new();
    {
      let mut wz735 = s734.write_zipper();
      for h736 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h736);
        wz735.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let mut s726 = zp::Space::new();
    {
      let mut wz727 = s726.write_zipper();
      for h728 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h728);
        let s730 = r41(rt, n0, a1, &mut *b0, &mut *b1);
        wz727.join_map_into(s730);
        b0.ascend_byte();
      }
      zp::cat_into(&mut wz727, &s733, &s734);
    }
    let res737 = s726;
    rt.leave();
    res737
}

fn r60(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d741 = b0.path().len();
    rt.enter();
    let mut s738 = zp::Space::new();
    {
      let mut wz739 = s738.write_zipper();
      for h740 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h740);
        let s742 = r42(rt, n0, &mut *b0);
        wz739.join_map_into(s742);
        b0.ascend_byte();
      }
      for h743 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h743);
        let p744 = zp::cat_path(&b0.path()[n0..d741], b"\x01");
        let p747 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p744);
        let mut s745 = zp::Space::new();
        {
          let mut wz746 = s745.write_zipper();
          wz746.descend_to(&p747);
          wz746.set_val(());
          wz746.ascend((&p747).len());
          wz746.join_map_into(L18.clone());
        }
        let s748 = r78(rt, d741 + 1, &p744, &mut *b0, &s745);
        wz739.join_map_into(s748);
        b0.ascend_byte();
      }
    }
    let res749 = s738;
    rt.leave();
    res749
}

fn r61(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d753 = b0.path().len();
    rt.enter();
    let mut s750 = zp::Space::new();
    {
      let mut wz751 = s750.write_zipper();
      for h752 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h752);
        let s754 = r43(rt, n0, &mut *b0);
        wz751.join_map_into(s754);
        b0.ascend_byte();
      }
      for h755 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h755);
        let p756 = zp::cat_path(&b0.path()[n0..d753], b"\x01");
        let p759 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p756);
        let mut s757 = zp::Space::new();
        {
          let mut wz758 = s757.write_zipper();
          wz758.descend_to(&p759);
          wz758.set_val(());
          wz758.ascend((&p759).len());
          wz758.join_map_into(L19.clone());
        }
        let s760 = r79(rt, d753 + 1, &p756, &mut *b0, &s757);
        wz751.join_map_into(s760);
        b0.ascend_byte();
      }
    }
    let res761 = s750;
    rt.leave();
    res761
}

fn r62(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d765 = b0.path().len();
    rt.enter();
    let mut s762 = zp::Space::new();
    {
      let mut wz763 = s762.write_zipper();
      for h764 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h764);
        let s766 = r44(rt, n0, &mut *b0);
        wz763.join_map_into(s766);
        b0.ascend_byte();
      }
      for h767 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h767);
        let p768 = zp::cat_path(&b0.path()[n0..d765], b"\x01");
        let p771 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p768);
        let mut s769 = zp::Space::new();
        {
          let mut wz770 = s769.write_zipper();
          wz770.descend_to(&p771);
          wz770.set_val(());
          wz770.ascend((&p771).len());
          wz770.join_map_into(L20.clone());
        }
        let s772 = r80(rt, d765 + 1, &p768, &mut *b0, &s769);
        wz763.join_map_into(s772);
        b0.ascend_byte();
      }
    }
    let res773 = s762;
    rt.leave();
    res773
}

fn r63(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d777 = b0.path().len();
    rt.enter();
    let mut s774 = zp::Space::new();
    {
      let mut wz775 = s774.write_zipper();
      for h776 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h776);
        let s778 = r45(rt, n0, &mut *b0);
        wz775.join_map_into(s778);
        b0.ascend_byte();
      }
      for h779 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h779);
        let p780 = zp::cat_path(&b0.path()[n0..d777], b"\x01");
        let p783 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p780);
        let mut s781 = zp::Space::new();
        {
          let mut wz782 = s781.write_zipper();
          wz782.descend_to(&p783);
          wz782.set_val(());
          wz782.ascend((&p783).len());
          wz782.join_map_into(L21.clone());
        }
        let s784 = r81(rt, d777 + 1, &p780, &mut *b0, &s781);
        wz775.join_map_into(s784);
        b0.ascend_byte();
      }
    }
    let res785 = s774;
    rt.leave();
    res785
}

fn r64(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d789 = b0.path().len();
    rt.enter();
    let mut s786 = zp::Space::new();
    {
      let mut wz787 = s786.write_zipper();
      for h788 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h788);
        let s790 = r46(rt, n0, &mut *b0);
        wz787.join_map_into(s790);
        b0.ascend_byte();
      }
      for h791 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h791);
        let p792 = zp::cat_path(&b0.path()[n0..d789], b"\x01");
        let p795 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p792);
        let mut s793 = zp::Space::new();
        {
          let mut wz794 = s793.write_zipper();
          wz794.descend_to(&p795);
          wz794.set_val(());
          wz794.ascend((&p795).len());
          wz794.join_map_into(L22.clone());
        }
        let s796 = r82(rt, d789 + 1, &p792, &mut *b0, &s793);
        wz787.join_map_into(s796);
        b0.ascend_byte();
      }
    }
    let res797 = s786;
    rt.leave();
    res797
}

fn r65(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d801 = b0.path().len();
    rt.enter();
    let mut s798 = zp::Space::new();
    {
      let mut wz799 = s798.write_zipper();
      for h800 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h800);
        let s802 = r47(rt, n0, &mut *b0);
        wz799.join_map_into(s802);
        b0.ascend_byte();
      }
      for h803 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h803);
        let p804 = zp::cat_path(&b0.path()[n0..d801], b"\x01");
        let p807 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p804);
        let mut s805 = zp::Space::new();
        {
          let mut wz806 = s805.write_zipper();
          wz806.descend_to(&p807);
          wz806.set_val(());
          wz806.ascend((&p807).len());
          wz806.join_map_into(L23.clone());
        }
        let s808 = r83(rt, d801 + 1, &p804, &mut *b0, &s805);
        wz799.join_map_into(s808);
        b0.ascend_byte();
      }
    }
    let res809 = s798;
    rt.leave();
    res809
}

fn r66(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d813 = b0.path().len();
    rt.enter();
    let mut s810 = zp::Space::new();
    {
      let mut wz811 = s810.write_zipper();
      for h812 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h812);
        let s814 = r48(rt, n0, &mut *b0);
        wz811.join_map_into(s814);
        b0.ascend_byte();
      }
      for h815 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h815);
        let p816 = zp::cat_path(&b0.path()[n0..d813], b"\x01");
        let p819 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p816);
        let mut s817 = zp::Space::new();
        {
          let mut wz818 = s817.write_zipper();
          wz818.descend_to(&p819);
          wz818.set_val(());
          wz818.ascend((&p819).len());
          wz818.join_map_into(L24.clone());
        }
        let s820 = r84(rt, d813 + 1, &p816, &mut *b0, &s817);
        wz811.join_map_into(s820);
        b0.ascend_byte();
      }
    }
    let res821 = s810;
    rt.leave();
    res821
}

fn r67(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d825 = b0.path().len();
    rt.enter();
    let mut s822 = zp::Space::new();
    {
      let mut wz823 = s822.write_zipper();
      for h824 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h824);
        let s826 = r49(rt, n0, &mut *b0);
        wz823.join_map_into(s826);
        b0.ascend_byte();
      }
      for h827 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h827);
        let p828 = zp::cat_path(&b0.path()[n0..d825], b"\x01");
        let p831 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p828);
        let mut s829 = zp::Space::new();
        {
          let mut wz830 = s829.write_zipper();
          wz830.descend_to(&p831);
          wz830.set_val(());
          wz830.ascend((&p831).len());
          wz830.join_map_into(L25.clone());
        }
        let s832 = r85(rt, d825 + 1, &p828, &mut *b0, &s829);
        wz823.join_map_into(s832);
        b0.ascend_byte();
      }
    }
    let res833 = s822;
    rt.leave();
    res833
}

fn r68(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d837 = b0.path().len();
    rt.enter();
    let mut s834 = zp::Space::new();
    {
      let mut wz835 = s834.write_zipper();
      for h836 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h836);
        let s838 = r50(rt, n0, &mut *b0);
        wz835.join_map_into(s838);
        b0.ascend_byte();
      }
      for h839 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h839);
        let p840 = zp::cat_path(&b0.path()[n0..d837], b"\x01");
        let p843 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p840);
        let mut s841 = zp::Space::new();
        {
          let mut wz842 = s841.write_zipper();
          wz842.descend_to(&p843);
          wz842.set_val(());
          wz842.ascend((&p843).len());
          wz842.join_map_into(L26.clone());
        }
        let s844 = r86(rt, d837 + 1, &p840, &mut *b0, &s841);
        wz835.join_map_into(s844);
        b0.ascend_byte();
      }
    }
    let res845 = s834;
    rt.leave();
    res845
}

fn r69(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d849 = b0.path().len();
    rt.enter();
    let mut s846 = zp::Space::new();
    {
      let mut wz847 = s846.write_zipper();
      for h848 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h848);
        let s850 = r51(rt, n0, &mut *b0);
        wz847.join_map_into(s850);
        b0.ascend_byte();
      }
      for h851 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h851);
        let p852 = zp::cat_path(&b0.path()[n0..d849], b"\x01");
        let p855 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p852);
        let mut s853 = zp::Space::new();
        {
          let mut wz854 = s853.write_zipper();
          wz854.descend_to(&p855);
          wz854.set_val(());
          wz854.ascend((&p855).len());
          wz854.join_map_into(L27.clone());
        }
        let s856 = r87(rt, d849 + 1, &p852, &mut *b0, &s853);
        wz847.join_map_into(s856);
        b0.ascend_byte();
      }
    }
    let res857 = s846;
    rt.leave();
    res857
}

fn r70(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d861 = b0.path().len();
    rt.enter();
    let mut s858 = zp::Space::new();
    {
      let mut wz859 = s858.write_zipper();
      for h860 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h860);
        let s862 = r52(rt, n0, &mut *b0);
        wz859.join_map_into(s862);
        b0.ascend_byte();
      }
      for h863 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h863);
        let p864 = zp::cat_path(&b0.path()[n0..d861], b"\x01");
        let p867 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p864);
        let mut s865 = zp::Space::new();
        {
          let mut wz866 = s865.write_zipper();
          wz866.descend_to(&p867);
          wz866.set_val(());
          wz866.ascend((&p867).len());
          wz866.join_map_into(L28.clone());
        }
        let s868 = r88(rt, d861 + 1, &p864, &mut *b0, &s865);
        wz859.join_map_into(s868);
        b0.ascend_byte();
      }
    }
    let res869 = s858;
    rt.leave();
    res869
}

fn r71(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d873 = b0.path().len();
    rt.enter();
    let mut s870 = zp::Space::new();
    {
      let mut wz871 = s870.write_zipper();
      for h872 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h872);
        let s874 = r53(rt, n0, &mut *b0);
        wz871.join_map_into(s874);
        b0.ascend_byte();
      }
      for h875 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h875);
        let p876 = zp::cat_path(&b0.path()[n0..d873], b"\x01");
        let p879 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p876);
        let mut s877 = zp::Space::new();
        {
          let mut wz878 = s877.write_zipper();
          wz878.descend_to(&p879);
          wz878.set_val(());
          wz878.ascend((&p879).len());
          wz878.join_map_into(L29.clone());
        }
        let s880 = r89(rt, d873 + 1, &p876, &mut *b0, &s877);
        wz871.join_map_into(s880);
        b0.ascend_byte();
      }
    }
    let res881 = s870;
    rt.leave();
    res881
}

fn r72(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d885 = b0.path().len();
    rt.enter();
    let mut s882 = zp::Space::new();
    {
      let mut wz883 = s882.write_zipper();
      for h884 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h884);
        let s886 = r54(rt, n0, &mut *b0);
        wz883.join_map_into(s886);
        b0.ascend_byte();
      }
      for h887 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h887);
        let p888 = zp::cat_path(&b0.path()[n0..d885], b"\x01");
        let p891 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p888);
        let mut s889 = zp::Space::new();
        {
          let mut wz890 = s889.write_zipper();
          wz890.descend_to(&p891);
          wz890.set_val(());
          wz890.ascend((&p891).len());
          wz890.join_map_into(L30.clone());
        }
        let s892 = r90(rt, d885 + 1, &p888, &mut *b0, &s889);
        wz883.join_map_into(s892);
        b0.ascend_byte();
      }
    }
    let res893 = s882;
    rt.leave();
    res893
}

fn r73(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d897 = b0.path().len();
    rt.enter();
    let mut s894 = zp::Space::new();
    {
      let mut wz895 = s894.write_zipper();
      for h896 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h896);
        let s898 = r55(rt, n0, &mut *b0);
        wz895.join_map_into(s898);
        b0.ascend_byte();
      }
      for h899 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h899);
        let p900 = zp::cat_path(&b0.path()[n0..d897], b"\x01");
        let p903 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p900);
        let mut s901 = zp::Space::new();
        {
          let mut wz902 = s901.write_zipper();
          wz902.descend_to(&p903);
          wz902.set_val(());
          wz902.ascend((&p903).len());
          wz902.join_map_into(L31.clone());
        }
        let s904 = r91(rt, d897 + 1, &p900, &mut *b0, &s901);
        wz895.join_map_into(s904);
        b0.ascend_byte();
      }
    }
    let res905 = s894;
    rt.leave();
    res905
}

fn r74(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d909 = b0.path().len();
    rt.enter();
    let mut s906 = zp::Space::new();
    {
      let mut wz907 = s906.write_zipper();
      for h908 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h908);
        let s910 = r56(rt, n0, &mut *b0);
        wz907.join_map_into(s910);
        b0.ascend_byte();
      }
      for h911 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h911);
        let p912 = zp::cat_path(&b0.path()[n0..d909], b"\x01");
        let p915 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p912);
        let mut s913 = zp::Space::new();
        {
          let mut wz914 = s913.write_zipper();
          wz914.descend_to(&p915);
          wz914.set_val(());
          wz914.ascend((&p915).len());
          wz914.join_map_into(L32.clone());
        }
        let s916 = r92(rt, d909 + 1, &p912, &mut *b0, &s913);
        wz907.join_map_into(s916);
        b0.ascend_byte();
      }
    }
    let res917 = s906;
    rt.leave();
    res917
}

fn r75(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d921 = b0.path().len();
    rt.enter();
    let mut s918 = zp::Space::new();
    {
      let mut wz919 = s918.write_zipper();
      for h920 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h920);
        let s922 = r57(rt, n0, &mut *b0);
        wz919.join_map_into(s922);
        b0.ascend_byte();
      }
      for h923 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h923);
        let p924 = zp::cat_path(&b0.path()[n0..d921], b"\x01");
        let p927 = zp::cat_path(b"\x00\x01\x00\x01\x00\x00\x01\x01", &p924);
        let mut s925 = zp::Space::new();
        {
          let mut wz926 = s925.write_zipper();
          wz926.descend_to(&p927);
          wz926.set_val(());
          wz926.ascend((&p927).len());
          wz926.join_map_into(L33.clone());
        }
        let s928 = r93(rt, d921 + 1, &p924, &mut *b0, &s925);
        wz919.join_map_into(s928);
        b0.ascend_byte();
      }
    }
    let res929 = s918;
    rt.leave();
    res929
}

fn r76(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s930 = zp::Space::new();
    {
      let mut wz931 = s930.write_zipper();
      for h932 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h932);
        let p933 = zp::cat_path(a0, b"\x00");
        let s934 = r76(rt, &p933, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17);
        wz931.join_map_into(s934);
        b0.ascend_byte();
      }
      for h935 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h935);
        let p936 = zp::cat_path(a0, b"\x01");
        let s937 = r94(rt, &p936, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17);
        wz931.join_map_into(s937);
        b0.ascend_byte();
      }
    }
    let res938 = s930;
    rt.leave();
    res938
}

fn r77(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d942 = b0.path().len();
    rt.enter();
    let mut s939 = zp::Space::new();
    {
      let mut wz940 = s939.write_zipper();
      for h941 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h941);
        let s943 = r77(rt, n0, a1, &mut *b0);
        wz940.join_map_into(s943);
        b0.ascend_byte();
      }
      for h944 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h944);
        let s945 = r95(rt, n0, a1, &mut *b0);
        wz940.join_map_into(s945);
        b0.ascend_byte();
      }
    }
    let res946 = s939;
    rt.leave();
    res946
}

fn r78(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d950 = b0.path().len();
    rt.enter();
    let mut s947 = zp::Space::new();
    {
      let mut wz948 = s947.write_zipper();
      for h949 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h949);
        let s951 = r78(rt, n0, a1, &mut *b0, b1);
        wz948.join_map_into(s951);
        b0.ascend_byte();
      }
      for h952 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h952);
        let s953 = r96(rt, n0, a1, &mut *b0, b1);
        wz948.join_map_into(s953);
        b0.ascend_byte();
      }
    }
    let res954 = s947;
    rt.leave();
    res954
}

fn r79(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d958 = b0.path().len();
    rt.enter();
    let mut s955 = zp::Space::new();
    {
      let mut wz956 = s955.write_zipper();
      for h957 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h957);
        let s959 = r79(rt, n0, a1, &mut *b0, b1);
        wz956.join_map_into(s959);
        b0.ascend_byte();
      }
      for h960 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h960);
        let s961 = r97(rt, n0, a1, &mut *b0, b1);
        wz956.join_map_into(s961);
        b0.ascend_byte();
      }
    }
    let res962 = s955;
    rt.leave();
    res962
}

fn r80(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d966 = b0.path().len();
    rt.enter();
    let mut s963 = zp::Space::new();
    {
      let mut wz964 = s963.write_zipper();
      for h965 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h965);
        let s967 = r80(rt, n0, a1, &mut *b0, b1);
        wz964.join_map_into(s967);
        b0.ascend_byte();
      }
      for h968 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h968);
        let s969 = r98(rt, n0, a1, &mut *b0, b1);
        wz964.join_map_into(s969);
        b0.ascend_byte();
      }
    }
    let res970 = s963;
    rt.leave();
    res970
}

fn r81(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d974 = b0.path().len();
    rt.enter();
    let mut s971 = zp::Space::new();
    {
      let mut wz972 = s971.write_zipper();
      for h973 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h973);
        let s975 = r81(rt, n0, a1, &mut *b0, b1);
        wz972.join_map_into(s975);
        b0.ascend_byte();
      }
      for h976 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h976);
        let s977 = r99(rt, n0, a1, &mut *b0, b1);
        wz972.join_map_into(s977);
        b0.ascend_byte();
      }
    }
    let res978 = s971;
    rt.leave();
    res978
}

fn r82(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d982 = b0.path().len();
    rt.enter();
    let mut s979 = zp::Space::new();
    {
      let mut wz980 = s979.write_zipper();
      for h981 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h981);
        let s983 = r82(rt, n0, a1, &mut *b0, b1);
        wz980.join_map_into(s983);
        b0.ascend_byte();
      }
      for h984 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h984);
        let s985 = r100(rt, n0, a1, &mut *b0, b1);
        wz980.join_map_into(s985);
        b0.ascend_byte();
      }
    }
    let res986 = s979;
    rt.leave();
    res986
}

fn r83(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d990 = b0.path().len();
    rt.enter();
    let mut s987 = zp::Space::new();
    {
      let mut wz988 = s987.write_zipper();
      for h989 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h989);
        let s991 = r83(rt, n0, a1, &mut *b0, b1);
        wz988.join_map_into(s991);
        b0.ascend_byte();
      }
      for h992 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h992);
        let s993 = r101(rt, n0, a1, &mut *b0, b1);
        wz988.join_map_into(s993);
        b0.ascend_byte();
      }
    }
    let res994 = s987;
    rt.leave();
    res994
}

fn r84(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d998 = b0.path().len();
    rt.enter();
    let mut s995 = zp::Space::new();
    {
      let mut wz996 = s995.write_zipper();
      for h997 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h997);
        let s999 = r84(rt, n0, a1, &mut *b0, b1);
        wz996.join_map_into(s999);
        b0.ascend_byte();
      }
      for h1000 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1000);
        let s1001 = r102(rt, n0, a1, &mut *b0, b1);
        wz996.join_map_into(s1001);
        b0.ascend_byte();
      }
    }
    let res1002 = s995;
    rt.leave();
    res1002
}

fn r85(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1006 = b0.path().len();
    rt.enter();
    let mut s1003 = zp::Space::new();
    {
      let mut wz1004 = s1003.write_zipper();
      for h1005 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1005);
        let s1007 = r85(rt, n0, a1, &mut *b0, b1);
        wz1004.join_map_into(s1007);
        b0.ascend_byte();
      }
      for h1008 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1008);
        let s1009 = r103(rt, n0, a1, &mut *b0, b1);
        wz1004.join_map_into(s1009);
        b0.ascend_byte();
      }
    }
    let res1010 = s1003;
    rt.leave();
    res1010
}

fn r86(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1014 = b0.path().len();
    rt.enter();
    let mut s1011 = zp::Space::new();
    {
      let mut wz1012 = s1011.write_zipper();
      for h1013 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1013);
        let s1015 = r86(rt, n0, a1, &mut *b0, b1);
        wz1012.join_map_into(s1015);
        b0.ascend_byte();
      }
      for h1016 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1016);
        let s1017 = r104(rt, n0, a1, &mut *b0, b1);
        wz1012.join_map_into(s1017);
        b0.ascend_byte();
      }
    }
    let res1018 = s1011;
    rt.leave();
    res1018
}

fn r87(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1022 = b0.path().len();
    rt.enter();
    let mut s1019 = zp::Space::new();
    {
      let mut wz1020 = s1019.write_zipper();
      for h1021 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1021);
        let s1023 = r87(rt, n0, a1, &mut *b0, b1);
        wz1020.join_map_into(s1023);
        b0.ascend_byte();
      }
      for h1024 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1024);
        let s1025 = r105(rt, n0, a1, &mut *b0, b1);
        wz1020.join_map_into(s1025);
        b0.ascend_byte();
      }
    }
    let res1026 = s1019;
    rt.leave();
    res1026
}

fn r88(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1030 = b0.path().len();
    rt.enter();
    let mut s1027 = zp::Space::new();
    {
      let mut wz1028 = s1027.write_zipper();
      for h1029 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1029);
        let s1031 = r88(rt, n0, a1, &mut *b0, b1);
        wz1028.join_map_into(s1031);
        b0.ascend_byte();
      }
      for h1032 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1032);
        let s1033 = r106(rt, n0, a1, &mut *b0, b1);
        wz1028.join_map_into(s1033);
        b0.ascend_byte();
      }
    }
    let res1034 = s1027;
    rt.leave();
    res1034
}

fn r89(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1038 = b0.path().len();
    rt.enter();
    let mut s1035 = zp::Space::new();
    {
      let mut wz1036 = s1035.write_zipper();
      for h1037 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1037);
        let s1039 = r89(rt, n0, a1, &mut *b0, b1);
        wz1036.join_map_into(s1039);
        b0.ascend_byte();
      }
      for h1040 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1040);
        let s1041 = r107(rt, n0, a1, &mut *b0, b1);
        wz1036.join_map_into(s1041);
        b0.ascend_byte();
      }
    }
    let res1042 = s1035;
    rt.leave();
    res1042
}

fn r90(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1046 = b0.path().len();
    rt.enter();
    let mut s1043 = zp::Space::new();
    {
      let mut wz1044 = s1043.write_zipper();
      for h1045 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1045);
        let s1047 = r90(rt, n0, a1, &mut *b0, b1);
        wz1044.join_map_into(s1047);
        b0.ascend_byte();
      }
      for h1048 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1048);
        let s1049 = r108(rt, n0, a1, &mut *b0, b1);
        wz1044.join_map_into(s1049);
        b0.ascend_byte();
      }
    }
    let res1050 = s1043;
    rt.leave();
    res1050
}

fn r91(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1054 = b0.path().len();
    rt.enter();
    let mut s1051 = zp::Space::new();
    {
      let mut wz1052 = s1051.write_zipper();
      for h1053 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1053);
        let s1055 = r91(rt, n0, a1, &mut *b0, b1);
        wz1052.join_map_into(s1055);
        b0.ascend_byte();
      }
      for h1056 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1056);
        let s1057 = r109(rt, n0, a1, &mut *b0, b1);
        wz1052.join_map_into(s1057);
        b0.ascend_byte();
      }
    }
    let res1058 = s1051;
    rt.leave();
    res1058
}

fn r92(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1062 = b0.path().len();
    rt.enter();
    let mut s1059 = zp::Space::new();
    {
      let mut wz1060 = s1059.write_zipper();
      for h1061 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1061);
        let s1063 = r92(rt, n0, a1, &mut *b0, b1);
        wz1060.join_map_into(s1063);
        b0.ascend_byte();
      }
      for h1064 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1064);
        let s1065 = r110(rt, n0, a1, &mut *b0, b1);
        wz1060.join_map_into(s1065);
        b0.ascend_byte();
      }
    }
    let res1066 = s1059;
    rt.leave();
    res1066
}

fn r93(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1070 = b0.path().len();
    rt.enter();
    let mut s1067 = zp::Space::new();
    {
      let mut wz1068 = s1067.write_zipper();
      for h1069 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1069);
        let s1071 = r93(rt, n0, a1, &mut *b0, b1);
        wz1068.join_map_into(s1071);
        b0.ascend_byte();
      }
      for h1072 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1072);
        let s1073 = r111(rt, n0, a1, &mut *b0, b1);
        wz1068.join_map_into(s1073);
        b0.ascend_byte();
      }
    }
    let res1074 = s1067;
    rt.leave();
    res1074
}

fn r94(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s1075 = zp::Space::new();
    {
      let mut wz1076 = s1075.write_zipper();
      for h1077 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1077);
        let p1078 = zp::cat_path(a0, b"\x00");
        let s1079 = r76(rt, &p1078, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17);
        wz1076.join_map_into(s1079);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p1080 = zp::cat_path(a0, b"\x01");
        let s1081 = zp::single(&p1080);
        let s1082 = zp::inter(&s1081, &L0);
        zp::cat_into(&mut wz1076, &s1082, b2);
        let s1083 = zp::inter(&s1081, &L1);
        zp::cat_into(&mut wz1076, &s1083, b3);
        let s1084 = zp::inter(&s1081, &L2);
        zp::cat_into(&mut wz1076, &s1084, b4);
        let s1085 = zp::inter(&s1081, &L3);
        zp::cat_into(&mut wz1076, &s1085, b5);
        let s1086 = zp::inter(&s1081, &L4);
        zp::cat_into(&mut wz1076, &s1086, b6);
        let s1087 = zp::inter(&s1081, &L5);
        zp::cat_into(&mut wz1076, &s1087, b7);
        let s1088 = zp::inter(&s1081, &L6);
        zp::cat_into(&mut wz1076, &s1088, b8);
        let s1089 = zp::inter(&s1081, &L7);
        zp::cat_into(&mut wz1076, &s1089, b9);
        let s1090 = zp::inter(&s1081, &L8);
        zp::cat_into(&mut wz1076, &s1090, b10);
        let s1091 = zp::inter(&s1081, &L9);
        zp::cat_into(&mut wz1076, &s1091, b11);
        let s1092 = zp::inter(&s1081, &L10);
        zp::cat_into(&mut wz1076, &s1092, b12);
        let s1093 = zp::inter(&s1081, &L11);
        zp::cat_into(&mut wz1076, &s1093, b13);
        let s1094 = zp::inter(&s1081, &L12);
        zp::cat_into(&mut wz1076, &s1094, b14);
        let s1095 = zp::inter(&s1081, &L13);
        zp::cat_into(&mut wz1076, &s1095, b15);
        let s1096 = zp::inter(&s1081, &L14);
        zp::cat_into(&mut wz1076, &s1096, b16);
        let s1097 = zp::inter(&s1081, &L15);
        zp::cat_into(&mut wz1076, &s1097, b17);
      }
    }
    let res1098 = s1075;
    rt.leave();
    res1098
}

fn r95(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d1102 = b0.path().len();
    rt.enter();
    let mut s1099 = zp::Space::new();
    {
      let mut wz1100 = s1099.write_zipper();
      for h1101 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1101);
        let s1103 = r77(rt, n0, a1, &mut *b0);
        wz1100.join_map_into(s1103);
        b0.ascend_byte();
      }
      for h1104 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1104);
        let p1105 = zp::cat_path(&b0.path()[n0..d1102], b"\x01");
        wz1100.descend_to(&p1105);
        b0.descend_to(a1);
        wz1100.join_into(&*b0);
        b0.ascend((a1).len());
        wz1100.ascend((&p1105).len());
        b0.ascend_byte();
      }
    }
    let res1106 = s1099;
    rt.leave();
    res1106
}

fn r96(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1110 = b0.path().len();
    rt.enter();
    let mut s1107 = zp::Space::new();
    {
      let mut wz1108 = s1107.write_zipper();
      for h1109 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1109);
        let s1111 = r78(rt, n0, a1, &mut *b0, b1);
        wz1108.join_map_into(s1111);
        b0.ascend_byte();
      }
      for h1112 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1112);
        let p1113 = zp::cat_path(&b0.path()[n0..d1110], b"\x01");
        let p1116 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1113);
        let mut s1114 = zp::Space::new();
        {
          let mut wz1115 = s1114.write_zipper();
          wz1115.descend_to(&p1116);
          wz1115.set_val(());
          wz1115.ascend((&p1116).len());
          wz1115.join_map_into(b1.clone());
        }
        let s1117 = r112(rt, d1110 + 1, a1, &p1113, &mut *b0, &s1114);
        wz1108.join_map_into(s1117);
        b0.ascend_byte();
      }
    }
    let res1118 = s1107;
    rt.leave();
    res1118
}

fn r97(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1122 = b0.path().len();
    rt.enter();
    let mut s1119 = zp::Space::new();
    {
      let mut wz1120 = s1119.write_zipper();
      for h1121 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1121);
        let s1123 = r79(rt, n0, a1, &mut *b0, b1);
        wz1120.join_map_into(s1123);
        b0.ascend_byte();
      }
      for h1124 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1124);
        let p1125 = zp::cat_path(&b0.path()[n0..d1122], b"\x01");
        let p1128 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1125);
        let mut s1126 = zp::Space::new();
        {
          let mut wz1127 = s1126.write_zipper();
          wz1127.descend_to(&p1128);
          wz1127.set_val(());
          wz1127.ascend((&p1128).len());
          wz1127.join_map_into(b1.clone());
        }
        let s1129 = r113(rt, d1122 + 1, a1, &p1125, &mut *b0, &s1126);
        wz1120.join_map_into(s1129);
        b0.ascend_byte();
      }
    }
    let res1130 = s1119;
    rt.leave();
    res1130
}

fn r98(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1134 = b0.path().len();
    rt.enter();
    let mut s1131 = zp::Space::new();
    {
      let mut wz1132 = s1131.write_zipper();
      for h1133 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1133);
        let s1135 = r80(rt, n0, a1, &mut *b0, b1);
        wz1132.join_map_into(s1135);
        b0.ascend_byte();
      }
      for h1136 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1136);
        let p1137 = zp::cat_path(&b0.path()[n0..d1134], b"\x01");
        let p1140 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1137);
        let mut s1138 = zp::Space::new();
        {
          let mut wz1139 = s1138.write_zipper();
          wz1139.descend_to(&p1140);
          wz1139.set_val(());
          wz1139.ascend((&p1140).len());
          wz1139.join_map_into(b1.clone());
        }
        let s1141 = r114(rt, d1134 + 1, a1, &p1137, &mut *b0, &s1138);
        wz1132.join_map_into(s1141);
        b0.ascend_byte();
      }
    }
    let res1142 = s1131;
    rt.leave();
    res1142
}

fn r99(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1146 = b0.path().len();
    rt.enter();
    let mut s1143 = zp::Space::new();
    {
      let mut wz1144 = s1143.write_zipper();
      for h1145 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1145);
        let s1147 = r81(rt, n0, a1, &mut *b0, b1);
        wz1144.join_map_into(s1147);
        b0.ascend_byte();
      }
      for h1148 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1148);
        let p1149 = zp::cat_path(&b0.path()[n0..d1146], b"\x01");
        let p1152 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1149);
        let mut s1150 = zp::Space::new();
        {
          let mut wz1151 = s1150.write_zipper();
          wz1151.descend_to(&p1152);
          wz1151.set_val(());
          wz1151.ascend((&p1152).len());
          wz1151.join_map_into(b1.clone());
        }
        let s1153 = r115(rt, d1146 + 1, a1, &p1149, &mut *b0, &s1150);
        wz1144.join_map_into(s1153);
        b0.ascend_byte();
      }
    }
    let res1154 = s1143;
    rt.leave();
    res1154
}

fn r100(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1158 = b0.path().len();
    rt.enter();
    let mut s1155 = zp::Space::new();
    {
      let mut wz1156 = s1155.write_zipper();
      for h1157 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1157);
        let s1159 = r82(rt, n0, a1, &mut *b0, b1);
        wz1156.join_map_into(s1159);
        b0.ascend_byte();
      }
      for h1160 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1160);
        let p1161 = zp::cat_path(&b0.path()[n0..d1158], b"\x01");
        let p1164 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1161);
        let mut s1162 = zp::Space::new();
        {
          let mut wz1163 = s1162.write_zipper();
          wz1163.descend_to(&p1164);
          wz1163.set_val(());
          wz1163.ascend((&p1164).len());
          wz1163.join_map_into(b1.clone());
        }
        let s1165 = r116(rt, d1158 + 1, a1, &p1161, &mut *b0, &s1162);
        wz1156.join_map_into(s1165);
        b0.ascend_byte();
      }
    }
    let res1166 = s1155;
    rt.leave();
    res1166
}

fn r101(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1170 = b0.path().len();
    rt.enter();
    let mut s1167 = zp::Space::new();
    {
      let mut wz1168 = s1167.write_zipper();
      for h1169 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1169);
        let s1171 = r83(rt, n0, a1, &mut *b0, b1);
        wz1168.join_map_into(s1171);
        b0.ascend_byte();
      }
      for h1172 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1172);
        let p1173 = zp::cat_path(&b0.path()[n0..d1170], b"\x01");
        let p1176 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1173);
        let mut s1174 = zp::Space::new();
        {
          let mut wz1175 = s1174.write_zipper();
          wz1175.descend_to(&p1176);
          wz1175.set_val(());
          wz1175.ascend((&p1176).len());
          wz1175.join_map_into(b1.clone());
        }
        let s1177 = r117(rt, d1170 + 1, a1, &p1173, &mut *b0, &s1174);
        wz1168.join_map_into(s1177);
        b0.ascend_byte();
      }
    }
    let res1178 = s1167;
    rt.leave();
    res1178
}

fn r102(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1182 = b0.path().len();
    rt.enter();
    let mut s1179 = zp::Space::new();
    {
      let mut wz1180 = s1179.write_zipper();
      for h1181 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1181);
        let s1183 = r84(rt, n0, a1, &mut *b0, b1);
        wz1180.join_map_into(s1183);
        b0.ascend_byte();
      }
      for h1184 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1184);
        let p1185 = zp::cat_path(&b0.path()[n0..d1182], b"\x01");
        let p1188 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1185);
        let mut s1186 = zp::Space::new();
        {
          let mut wz1187 = s1186.write_zipper();
          wz1187.descend_to(&p1188);
          wz1187.set_val(());
          wz1187.ascend((&p1188).len());
          wz1187.join_map_into(b1.clone());
        }
        let s1189 = r118(rt, d1182 + 1, a1, &p1185, &mut *b0, &s1186);
        wz1180.join_map_into(s1189);
        b0.ascend_byte();
      }
    }
    let res1190 = s1179;
    rt.leave();
    res1190
}

fn r103(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1194 = b0.path().len();
    rt.enter();
    let mut s1191 = zp::Space::new();
    {
      let mut wz1192 = s1191.write_zipper();
      for h1193 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1193);
        let s1195 = r85(rt, n0, a1, &mut *b0, b1);
        wz1192.join_map_into(s1195);
        b0.ascend_byte();
      }
      for h1196 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1196);
        let p1197 = zp::cat_path(&b0.path()[n0..d1194], b"\x01");
        let p1200 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1197);
        let mut s1198 = zp::Space::new();
        {
          let mut wz1199 = s1198.write_zipper();
          wz1199.descend_to(&p1200);
          wz1199.set_val(());
          wz1199.ascend((&p1200).len());
          wz1199.join_map_into(b1.clone());
        }
        let s1201 = r119(rt, d1194 + 1, a1, &p1197, &mut *b0, &s1198);
        wz1192.join_map_into(s1201);
        b0.ascend_byte();
      }
    }
    let res1202 = s1191;
    rt.leave();
    res1202
}

fn r104(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1206 = b0.path().len();
    rt.enter();
    let mut s1203 = zp::Space::new();
    {
      let mut wz1204 = s1203.write_zipper();
      for h1205 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1205);
        let s1207 = r86(rt, n0, a1, &mut *b0, b1);
        wz1204.join_map_into(s1207);
        b0.ascend_byte();
      }
      for h1208 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1208);
        let p1209 = zp::cat_path(&b0.path()[n0..d1206], b"\x01");
        let p1212 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1209);
        let mut s1210 = zp::Space::new();
        {
          let mut wz1211 = s1210.write_zipper();
          wz1211.descend_to(&p1212);
          wz1211.set_val(());
          wz1211.ascend((&p1212).len());
          wz1211.join_map_into(b1.clone());
        }
        let s1213 = r120(rt, d1206 + 1, a1, &p1209, &mut *b0, &s1210);
        wz1204.join_map_into(s1213);
        b0.ascend_byte();
      }
    }
    let res1214 = s1203;
    rt.leave();
    res1214
}

fn r105(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1218 = b0.path().len();
    rt.enter();
    let mut s1215 = zp::Space::new();
    {
      let mut wz1216 = s1215.write_zipper();
      for h1217 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1217);
        let s1219 = r87(rt, n0, a1, &mut *b0, b1);
        wz1216.join_map_into(s1219);
        b0.ascend_byte();
      }
      for h1220 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1220);
        let p1221 = zp::cat_path(&b0.path()[n0..d1218], b"\x01");
        let p1224 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1221);
        let mut s1222 = zp::Space::new();
        {
          let mut wz1223 = s1222.write_zipper();
          wz1223.descend_to(&p1224);
          wz1223.set_val(());
          wz1223.ascend((&p1224).len());
          wz1223.join_map_into(b1.clone());
        }
        let s1225 = r121(rt, d1218 + 1, a1, &p1221, &mut *b0, &s1222);
        wz1216.join_map_into(s1225);
        b0.ascend_byte();
      }
    }
    let res1226 = s1215;
    rt.leave();
    res1226
}

fn r106(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1230 = b0.path().len();
    rt.enter();
    let mut s1227 = zp::Space::new();
    {
      let mut wz1228 = s1227.write_zipper();
      for h1229 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1229);
        let s1231 = r88(rt, n0, a1, &mut *b0, b1);
        wz1228.join_map_into(s1231);
        b0.ascend_byte();
      }
      for h1232 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1232);
        let p1233 = zp::cat_path(&b0.path()[n0..d1230], b"\x01");
        let p1236 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1233);
        let mut s1234 = zp::Space::new();
        {
          let mut wz1235 = s1234.write_zipper();
          wz1235.descend_to(&p1236);
          wz1235.set_val(());
          wz1235.ascend((&p1236).len());
          wz1235.join_map_into(b1.clone());
        }
        let s1237 = r122(rt, d1230 + 1, a1, &p1233, &mut *b0, &s1234);
        wz1228.join_map_into(s1237);
        b0.ascend_byte();
      }
    }
    let res1238 = s1227;
    rt.leave();
    res1238
}

fn r107(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1242 = b0.path().len();
    rt.enter();
    let mut s1239 = zp::Space::new();
    {
      let mut wz1240 = s1239.write_zipper();
      for h1241 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1241);
        let s1243 = r89(rt, n0, a1, &mut *b0, b1);
        wz1240.join_map_into(s1243);
        b0.ascend_byte();
      }
      for h1244 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1244);
        let p1245 = zp::cat_path(&b0.path()[n0..d1242], b"\x01");
        let p1248 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1245);
        let mut s1246 = zp::Space::new();
        {
          let mut wz1247 = s1246.write_zipper();
          wz1247.descend_to(&p1248);
          wz1247.set_val(());
          wz1247.ascend((&p1248).len());
          wz1247.join_map_into(b1.clone());
        }
        let s1249 = r123(rt, d1242 + 1, a1, &p1245, &mut *b0, &s1246);
        wz1240.join_map_into(s1249);
        b0.ascend_byte();
      }
    }
    let res1250 = s1239;
    rt.leave();
    res1250
}

fn r108(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1254 = b0.path().len();
    rt.enter();
    let mut s1251 = zp::Space::new();
    {
      let mut wz1252 = s1251.write_zipper();
      for h1253 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1253);
        let s1255 = r90(rt, n0, a1, &mut *b0, b1);
        wz1252.join_map_into(s1255);
        b0.ascend_byte();
      }
      for h1256 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1256);
        let p1257 = zp::cat_path(&b0.path()[n0..d1254], b"\x01");
        let p1260 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1257);
        let mut s1258 = zp::Space::new();
        {
          let mut wz1259 = s1258.write_zipper();
          wz1259.descend_to(&p1260);
          wz1259.set_val(());
          wz1259.ascend((&p1260).len());
          wz1259.join_map_into(b1.clone());
        }
        let s1261 = r124(rt, d1254 + 1, a1, &p1257, &mut *b0, &s1258);
        wz1252.join_map_into(s1261);
        b0.ascend_byte();
      }
    }
    let res1262 = s1251;
    rt.leave();
    res1262
}

fn r109(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1266 = b0.path().len();
    rt.enter();
    let mut s1263 = zp::Space::new();
    {
      let mut wz1264 = s1263.write_zipper();
      for h1265 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1265);
        let s1267 = r91(rt, n0, a1, &mut *b0, b1);
        wz1264.join_map_into(s1267);
        b0.ascend_byte();
      }
      for h1268 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1268);
        let p1269 = zp::cat_path(&b0.path()[n0..d1266], b"\x01");
        let p1272 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1269);
        let mut s1270 = zp::Space::new();
        {
          let mut wz1271 = s1270.write_zipper();
          wz1271.descend_to(&p1272);
          wz1271.set_val(());
          wz1271.ascend((&p1272).len());
          wz1271.join_map_into(b1.clone());
        }
        let s1273 = r125(rt, d1266 + 1, a1, &p1269, &mut *b0, &s1270);
        wz1264.join_map_into(s1273);
        b0.ascend_byte();
      }
    }
    let res1274 = s1263;
    rt.leave();
    res1274
}

fn r110(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1278 = b0.path().len();
    rt.enter();
    let mut s1275 = zp::Space::new();
    {
      let mut wz1276 = s1275.write_zipper();
      for h1277 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1277);
        let s1279 = r92(rt, n0, a1, &mut *b0, b1);
        wz1276.join_map_into(s1279);
        b0.ascend_byte();
      }
      for h1280 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1280);
        let p1281 = zp::cat_path(&b0.path()[n0..d1278], b"\x01");
        let p1284 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1281);
        let mut s1282 = zp::Space::new();
        {
          let mut wz1283 = s1282.write_zipper();
          wz1283.descend_to(&p1284);
          wz1283.set_val(());
          wz1283.ascend((&p1284).len());
          wz1283.join_map_into(b1.clone());
        }
        let s1285 = r126(rt, d1278 + 1, a1, &p1281, &mut *b0, &s1282);
        wz1276.join_map_into(s1285);
        b0.ascend_byte();
      }
    }
    let res1286 = s1275;
    rt.leave();
    res1286
}

fn r111(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1290 = b0.path().len();
    rt.enter();
    let mut s1287 = zp::Space::new();
    {
      let mut wz1288 = s1287.write_zipper();
      for h1289 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1289);
        let s1291 = r93(rt, n0, a1, &mut *b0, b1);
        wz1288.join_map_into(s1291);
        b0.ascend_byte();
      }
      for h1292 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1292);
        let p1293 = zp::cat_path(&b0.path()[n0..d1290], b"\x01");
        let p1296 = zp::cat_path(b"\x00\x01\x00\x01\x00\x01\x01", &p1293);
        let mut s1294 = zp::Space::new();
        {
          let mut wz1295 = s1294.write_zipper();
          wz1295.descend_to(&p1296);
          wz1295.set_val(());
          wz1295.ascend((&p1296).len());
          wz1295.join_map_into(b1.clone());
        }
        let s1297 = r127(rt, d1290 + 1, a1, &p1293, &mut *b0, &s1294);
        wz1288.join_map_into(s1297);
        b0.ascend_byte();
      }
    }
    let res1298 = s1287;
    rt.leave();
    res1298
}

fn r112(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1302 = b0.path().len();
    rt.enter();
    let mut s1299 = zp::Space::new();
    {
      let mut wz1300 = s1299.write_zipper();
      for h1301 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1301);
        let s1303 = r112(rt, n0, a1, a2, &mut *b0, b1);
        wz1300.join_map_into(s1303);
        b0.ascend_byte();
      }
      for h1304 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1304);
        let s1305 = r128(rt, n0, a1, a2, &mut *b0, b1);
        wz1300.join_map_into(s1305);
        b0.ascend_byte();
      }
    }
    let res1306 = s1299;
    rt.leave();
    res1306
}

fn r113(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1310 = b0.path().len();
    rt.enter();
    let mut s1307 = zp::Space::new();
    {
      let mut wz1308 = s1307.write_zipper();
      for h1309 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1309);
        let s1311 = r113(rt, n0, a1, a2, &mut *b0, b1);
        wz1308.join_map_into(s1311);
        b0.ascend_byte();
      }
      for h1312 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1312);
        let s1313 = r129(rt, n0, a1, a2, &mut *b0, b1);
        wz1308.join_map_into(s1313);
        b0.ascend_byte();
      }
    }
    let res1314 = s1307;
    rt.leave();
    res1314
}

fn r114(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1318 = b0.path().len();
    rt.enter();
    let mut s1315 = zp::Space::new();
    {
      let mut wz1316 = s1315.write_zipper();
      for h1317 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1317);
        let s1319 = r114(rt, n0, a1, a2, &mut *b0, b1);
        wz1316.join_map_into(s1319);
        b0.ascend_byte();
      }
      for h1320 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1320);
        let s1321 = r130(rt, n0, a1, a2, &mut *b0, b1);
        wz1316.join_map_into(s1321);
        b0.ascend_byte();
      }
    }
    let res1322 = s1315;
    rt.leave();
    res1322
}

fn r115(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1326 = b0.path().len();
    rt.enter();
    let mut s1323 = zp::Space::new();
    {
      let mut wz1324 = s1323.write_zipper();
      for h1325 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1325);
        let s1327 = r115(rt, n0, a1, a2, &mut *b0, b1);
        wz1324.join_map_into(s1327);
        b0.ascend_byte();
      }
      for h1328 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1328);
        let s1329 = r131(rt, n0, a1, a2, &mut *b0, b1);
        wz1324.join_map_into(s1329);
        b0.ascend_byte();
      }
    }
    let res1330 = s1323;
    rt.leave();
    res1330
}

fn r116(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1334 = b0.path().len();
    rt.enter();
    let mut s1331 = zp::Space::new();
    {
      let mut wz1332 = s1331.write_zipper();
      for h1333 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1333);
        let s1335 = r116(rt, n0, a1, a2, &mut *b0, b1);
        wz1332.join_map_into(s1335);
        b0.ascend_byte();
      }
      for h1336 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1336);
        let s1337 = r132(rt, n0, a1, a2, &mut *b0, b1);
        wz1332.join_map_into(s1337);
        b0.ascend_byte();
      }
    }
    let res1338 = s1331;
    rt.leave();
    res1338
}

fn r117(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1342 = b0.path().len();
    rt.enter();
    let mut s1339 = zp::Space::new();
    {
      let mut wz1340 = s1339.write_zipper();
      for h1341 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1341);
        let s1343 = r117(rt, n0, a1, a2, &mut *b0, b1);
        wz1340.join_map_into(s1343);
        b0.ascend_byte();
      }
      for h1344 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1344);
        let s1345 = r133(rt, n0, a1, a2, &mut *b0, b1);
        wz1340.join_map_into(s1345);
        b0.ascend_byte();
      }
    }
    let res1346 = s1339;
    rt.leave();
    res1346
}

fn r118(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1350 = b0.path().len();
    rt.enter();
    let mut s1347 = zp::Space::new();
    {
      let mut wz1348 = s1347.write_zipper();
      for h1349 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1349);
        let s1351 = r118(rt, n0, a1, a2, &mut *b0, b1);
        wz1348.join_map_into(s1351);
        b0.ascend_byte();
      }
      for h1352 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1352);
        let s1353 = r134(rt, n0, a1, a2, &mut *b0, b1);
        wz1348.join_map_into(s1353);
        b0.ascend_byte();
      }
    }
    let res1354 = s1347;
    rt.leave();
    res1354
}

fn r119(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1358 = b0.path().len();
    rt.enter();
    let mut s1355 = zp::Space::new();
    {
      let mut wz1356 = s1355.write_zipper();
      for h1357 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1357);
        let s1359 = r119(rt, n0, a1, a2, &mut *b0, b1);
        wz1356.join_map_into(s1359);
        b0.ascend_byte();
      }
      for h1360 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1360);
        let s1361 = r135(rt, n0, a1, a2, &mut *b0, b1);
        wz1356.join_map_into(s1361);
        b0.ascend_byte();
      }
    }
    let res1362 = s1355;
    rt.leave();
    res1362
}

fn r120(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1366 = b0.path().len();
    rt.enter();
    let mut s1363 = zp::Space::new();
    {
      let mut wz1364 = s1363.write_zipper();
      for h1365 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1365);
        let s1367 = r120(rt, n0, a1, a2, &mut *b0, b1);
        wz1364.join_map_into(s1367);
        b0.ascend_byte();
      }
      for h1368 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1368);
        let s1369 = r136(rt, n0, a1, a2, &mut *b0, b1);
        wz1364.join_map_into(s1369);
        b0.ascend_byte();
      }
    }
    let res1370 = s1363;
    rt.leave();
    res1370
}

fn r121(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1374 = b0.path().len();
    rt.enter();
    let mut s1371 = zp::Space::new();
    {
      let mut wz1372 = s1371.write_zipper();
      for h1373 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1373);
        let s1375 = r121(rt, n0, a1, a2, &mut *b0, b1);
        wz1372.join_map_into(s1375);
        b0.ascend_byte();
      }
      for h1376 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1376);
        let s1377 = r137(rt, n0, a1, a2, &mut *b0, b1);
        wz1372.join_map_into(s1377);
        b0.ascend_byte();
      }
    }
    let res1378 = s1371;
    rt.leave();
    res1378
}

fn r122(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1382 = b0.path().len();
    rt.enter();
    let mut s1379 = zp::Space::new();
    {
      let mut wz1380 = s1379.write_zipper();
      for h1381 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1381);
        let s1383 = r122(rt, n0, a1, a2, &mut *b0, b1);
        wz1380.join_map_into(s1383);
        b0.ascend_byte();
      }
      for h1384 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1384);
        let s1385 = r138(rt, n0, a1, a2, &mut *b0, b1);
        wz1380.join_map_into(s1385);
        b0.ascend_byte();
      }
    }
    let res1386 = s1379;
    rt.leave();
    res1386
}

fn r123(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1390 = b0.path().len();
    rt.enter();
    let mut s1387 = zp::Space::new();
    {
      let mut wz1388 = s1387.write_zipper();
      for h1389 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1389);
        let s1391 = r123(rt, n0, a1, a2, &mut *b0, b1);
        wz1388.join_map_into(s1391);
        b0.ascend_byte();
      }
      for h1392 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1392);
        let s1393 = r139(rt, n0, a1, a2, &mut *b0, b1);
        wz1388.join_map_into(s1393);
        b0.ascend_byte();
      }
    }
    let res1394 = s1387;
    rt.leave();
    res1394
}

fn r124(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1398 = b0.path().len();
    rt.enter();
    let mut s1395 = zp::Space::new();
    {
      let mut wz1396 = s1395.write_zipper();
      for h1397 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1397);
        let s1399 = r124(rt, n0, a1, a2, &mut *b0, b1);
        wz1396.join_map_into(s1399);
        b0.ascend_byte();
      }
      for h1400 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1400);
        let s1401 = r140(rt, n0, a1, a2, &mut *b0, b1);
        wz1396.join_map_into(s1401);
        b0.ascend_byte();
      }
    }
    let res1402 = s1395;
    rt.leave();
    res1402
}

fn r125(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1406 = b0.path().len();
    rt.enter();
    let mut s1403 = zp::Space::new();
    {
      let mut wz1404 = s1403.write_zipper();
      for h1405 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1405);
        let s1407 = r125(rt, n0, a1, a2, &mut *b0, b1);
        wz1404.join_map_into(s1407);
        b0.ascend_byte();
      }
      for h1408 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1408);
        let s1409 = r141(rt, n0, a1, a2, &mut *b0, b1);
        wz1404.join_map_into(s1409);
        b0.ascend_byte();
      }
    }
    let res1410 = s1403;
    rt.leave();
    res1410
}

fn r126(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1414 = b0.path().len();
    rt.enter();
    let mut s1411 = zp::Space::new();
    {
      let mut wz1412 = s1411.write_zipper();
      for h1413 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1413);
        let s1415 = r126(rt, n0, a1, a2, &mut *b0, b1);
        wz1412.join_map_into(s1415);
        b0.ascend_byte();
      }
      for h1416 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1416);
        let s1417 = r142(rt, n0, a1, a2, &mut *b0, b1);
        wz1412.join_map_into(s1417);
        b0.ascend_byte();
      }
    }
    let res1418 = s1411;
    rt.leave();
    res1418
}

fn r127(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1422 = b0.path().len();
    rt.enter();
    let mut s1419 = zp::Space::new();
    {
      let mut wz1420 = s1419.write_zipper();
      for h1421 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1421);
        let s1423 = r127(rt, n0, a1, a2, &mut *b0, b1);
        wz1420.join_map_into(s1423);
        b0.ascend_byte();
      }
      for h1424 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1424);
        let s1425 = r143(rt, n0, a1, a2, &mut *b0, b1);
        wz1420.join_map_into(s1425);
        b0.ascend_byte();
      }
    }
    let res1426 = s1419;
    rt.leave();
    res1426
}

fn r128(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1430 = b0.path().len();
    rt.enter();
    let mut s1427 = zp::Space::new();
    {
      let mut wz1428 = s1427.write_zipper();
      for h1429 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1429);
        let s1431 = r112(rt, n0, a1, a2, &mut *b0, b1);
        wz1428.join_map_into(s1431);
        b0.ascend_byte();
      }
      for h1432 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1432);
        let p1433 = zp::cat_path(&b0.path()[n0..d1430], b"\x01");
        let p1436 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1433);
        let mut s1434 = zp::Space::new();
        {
          let mut wz1435 = s1434.write_zipper();
          wz1435.descend_to(&p1436);
          wz1435.set_val(());
          wz1435.ascend((&p1436).len());
          wz1435.join_map_into(b1.clone());
        }
        let s1437 = r144(rt, d1430 + 1, a1, a2, &p1433, &mut *b0, &s1434);
        wz1428.join_map_into(s1437);
        b0.ascend_byte();
      }
    }
    let res1438 = s1427;
    rt.leave();
    res1438
}

fn r129(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1442 = b0.path().len();
    rt.enter();
    let mut s1439 = zp::Space::new();
    {
      let mut wz1440 = s1439.write_zipper();
      for h1441 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1441);
        let s1443 = r113(rt, n0, a1, a2, &mut *b0, b1);
        wz1440.join_map_into(s1443);
        b0.ascend_byte();
      }
      for h1444 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1444);
        let p1445 = zp::cat_path(&b0.path()[n0..d1442], b"\x01");
        let p1448 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1445);
        let mut s1446 = zp::Space::new();
        {
          let mut wz1447 = s1446.write_zipper();
          wz1447.descend_to(&p1448);
          wz1447.set_val(());
          wz1447.ascend((&p1448).len());
          wz1447.join_map_into(b1.clone());
        }
        let s1449 = r145(rt, d1442 + 1, a1, a2, &p1445, &mut *b0, &s1446);
        wz1440.join_map_into(s1449);
        b0.ascend_byte();
      }
    }
    let res1450 = s1439;
    rt.leave();
    res1450
}

fn r130(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1454 = b0.path().len();
    rt.enter();
    let mut s1451 = zp::Space::new();
    {
      let mut wz1452 = s1451.write_zipper();
      for h1453 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1453);
        let s1455 = r114(rt, n0, a1, a2, &mut *b0, b1);
        wz1452.join_map_into(s1455);
        b0.ascend_byte();
      }
      for h1456 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1456);
        let p1457 = zp::cat_path(&b0.path()[n0..d1454], b"\x01");
        let p1460 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1457);
        let mut s1458 = zp::Space::new();
        {
          let mut wz1459 = s1458.write_zipper();
          wz1459.descend_to(&p1460);
          wz1459.set_val(());
          wz1459.ascend((&p1460).len());
          wz1459.join_map_into(b1.clone());
        }
        let s1461 = r146(rt, d1454 + 1, a1, a2, &p1457, &mut *b0, &s1458);
        wz1452.join_map_into(s1461);
        b0.ascend_byte();
      }
    }
    let res1462 = s1451;
    rt.leave();
    res1462
}

fn r131(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1466 = b0.path().len();
    rt.enter();
    let mut s1463 = zp::Space::new();
    {
      let mut wz1464 = s1463.write_zipper();
      for h1465 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1465);
        let s1467 = r115(rt, n0, a1, a2, &mut *b0, b1);
        wz1464.join_map_into(s1467);
        b0.ascend_byte();
      }
      for h1468 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1468);
        let p1469 = zp::cat_path(&b0.path()[n0..d1466], b"\x01");
        let p1472 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1469);
        let mut s1470 = zp::Space::new();
        {
          let mut wz1471 = s1470.write_zipper();
          wz1471.descend_to(&p1472);
          wz1471.set_val(());
          wz1471.ascend((&p1472).len());
          wz1471.join_map_into(b1.clone());
        }
        let s1473 = r147(rt, d1466 + 1, a1, a2, &p1469, &mut *b0, &s1470);
        wz1464.join_map_into(s1473);
        b0.ascend_byte();
      }
    }
    let res1474 = s1463;
    rt.leave();
    res1474
}

fn r132(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1478 = b0.path().len();
    rt.enter();
    let mut s1475 = zp::Space::new();
    {
      let mut wz1476 = s1475.write_zipper();
      for h1477 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1477);
        let s1479 = r116(rt, n0, a1, a2, &mut *b0, b1);
        wz1476.join_map_into(s1479);
        b0.ascend_byte();
      }
      for h1480 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1480);
        let p1481 = zp::cat_path(&b0.path()[n0..d1478], b"\x01");
        let p1484 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1481);
        let mut s1482 = zp::Space::new();
        {
          let mut wz1483 = s1482.write_zipper();
          wz1483.descend_to(&p1484);
          wz1483.set_val(());
          wz1483.ascend((&p1484).len());
          wz1483.join_map_into(b1.clone());
        }
        let s1485 = r148(rt, d1478 + 1, a1, a2, &p1481, &mut *b0, &s1482);
        wz1476.join_map_into(s1485);
        b0.ascend_byte();
      }
    }
    let res1486 = s1475;
    rt.leave();
    res1486
}

fn r133(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1490 = b0.path().len();
    rt.enter();
    let mut s1487 = zp::Space::new();
    {
      let mut wz1488 = s1487.write_zipper();
      for h1489 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1489);
        let s1491 = r117(rt, n0, a1, a2, &mut *b0, b1);
        wz1488.join_map_into(s1491);
        b0.ascend_byte();
      }
      for h1492 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1492);
        let p1493 = zp::cat_path(&b0.path()[n0..d1490], b"\x01");
        let p1496 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1493);
        let mut s1494 = zp::Space::new();
        {
          let mut wz1495 = s1494.write_zipper();
          wz1495.descend_to(&p1496);
          wz1495.set_val(());
          wz1495.ascend((&p1496).len());
          wz1495.join_map_into(b1.clone());
        }
        let s1497 = r149(rt, d1490 + 1, a1, a2, &p1493, &mut *b0, &s1494);
        wz1488.join_map_into(s1497);
        b0.ascend_byte();
      }
    }
    let res1498 = s1487;
    rt.leave();
    res1498
}

fn r134(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1502 = b0.path().len();
    rt.enter();
    let mut s1499 = zp::Space::new();
    {
      let mut wz1500 = s1499.write_zipper();
      for h1501 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1501);
        let s1503 = r118(rt, n0, a1, a2, &mut *b0, b1);
        wz1500.join_map_into(s1503);
        b0.ascend_byte();
      }
      for h1504 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1504);
        let p1505 = zp::cat_path(&b0.path()[n0..d1502], b"\x01");
        let p1508 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1505);
        let mut s1506 = zp::Space::new();
        {
          let mut wz1507 = s1506.write_zipper();
          wz1507.descend_to(&p1508);
          wz1507.set_val(());
          wz1507.ascend((&p1508).len());
          wz1507.join_map_into(b1.clone());
        }
        let s1509 = r150(rt, d1502 + 1, a1, a2, &p1505, &mut *b0, &s1506);
        wz1500.join_map_into(s1509);
        b0.ascend_byte();
      }
    }
    let res1510 = s1499;
    rt.leave();
    res1510
}

fn r135(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1514 = b0.path().len();
    rt.enter();
    let mut s1511 = zp::Space::new();
    {
      let mut wz1512 = s1511.write_zipper();
      for h1513 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1513);
        let s1515 = r119(rt, n0, a1, a2, &mut *b0, b1);
        wz1512.join_map_into(s1515);
        b0.ascend_byte();
      }
      for h1516 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1516);
        let p1517 = zp::cat_path(&b0.path()[n0..d1514], b"\x01");
        let p1520 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1517);
        let mut s1518 = zp::Space::new();
        {
          let mut wz1519 = s1518.write_zipper();
          wz1519.descend_to(&p1520);
          wz1519.set_val(());
          wz1519.ascend((&p1520).len());
          wz1519.join_map_into(b1.clone());
        }
        let s1521 = r151(rt, d1514 + 1, a1, a2, &p1517, &mut *b0, &s1518);
        wz1512.join_map_into(s1521);
        b0.ascend_byte();
      }
    }
    let res1522 = s1511;
    rt.leave();
    res1522
}

fn r136(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1526 = b0.path().len();
    rt.enter();
    let mut s1523 = zp::Space::new();
    {
      let mut wz1524 = s1523.write_zipper();
      for h1525 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1525);
        let s1527 = r120(rt, n0, a1, a2, &mut *b0, b1);
        wz1524.join_map_into(s1527);
        b0.ascend_byte();
      }
      for h1528 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1528);
        let p1529 = zp::cat_path(&b0.path()[n0..d1526], b"\x01");
        let p1532 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1529);
        let mut s1530 = zp::Space::new();
        {
          let mut wz1531 = s1530.write_zipper();
          wz1531.descend_to(&p1532);
          wz1531.set_val(());
          wz1531.ascend((&p1532).len());
          wz1531.join_map_into(b1.clone());
        }
        let s1533 = r152(rt, d1526 + 1, a1, a2, &p1529, &mut *b0, &s1530);
        wz1524.join_map_into(s1533);
        b0.ascend_byte();
      }
    }
    let res1534 = s1523;
    rt.leave();
    res1534
}

fn r137(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1538 = b0.path().len();
    rt.enter();
    let mut s1535 = zp::Space::new();
    {
      let mut wz1536 = s1535.write_zipper();
      for h1537 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1537);
        let s1539 = r121(rt, n0, a1, a2, &mut *b0, b1);
        wz1536.join_map_into(s1539);
        b0.ascend_byte();
      }
      for h1540 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1540);
        let p1541 = zp::cat_path(&b0.path()[n0..d1538], b"\x01");
        let p1544 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1541);
        let mut s1542 = zp::Space::new();
        {
          let mut wz1543 = s1542.write_zipper();
          wz1543.descend_to(&p1544);
          wz1543.set_val(());
          wz1543.ascend((&p1544).len());
          wz1543.join_map_into(b1.clone());
        }
        let s1545 = r153(rt, d1538 + 1, a1, a2, &p1541, &mut *b0, &s1542);
        wz1536.join_map_into(s1545);
        b0.ascend_byte();
      }
    }
    let res1546 = s1535;
    rt.leave();
    res1546
}

fn r138(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1550 = b0.path().len();
    rt.enter();
    let mut s1547 = zp::Space::new();
    {
      let mut wz1548 = s1547.write_zipper();
      for h1549 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1549);
        let s1551 = r122(rt, n0, a1, a2, &mut *b0, b1);
        wz1548.join_map_into(s1551);
        b0.ascend_byte();
      }
      for h1552 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1552);
        let p1553 = zp::cat_path(&b0.path()[n0..d1550], b"\x01");
        let p1556 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1553);
        let mut s1554 = zp::Space::new();
        {
          let mut wz1555 = s1554.write_zipper();
          wz1555.descend_to(&p1556);
          wz1555.set_val(());
          wz1555.ascend((&p1556).len());
          wz1555.join_map_into(b1.clone());
        }
        let s1557 = r154(rt, d1550 + 1, a1, a2, &p1553, &mut *b0, &s1554);
        wz1548.join_map_into(s1557);
        b0.ascend_byte();
      }
    }
    let res1558 = s1547;
    rt.leave();
    res1558
}

fn r139(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1562 = b0.path().len();
    rt.enter();
    let mut s1559 = zp::Space::new();
    {
      let mut wz1560 = s1559.write_zipper();
      for h1561 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1561);
        let s1563 = r123(rt, n0, a1, a2, &mut *b0, b1);
        wz1560.join_map_into(s1563);
        b0.ascend_byte();
      }
      for h1564 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1564);
        let p1565 = zp::cat_path(&b0.path()[n0..d1562], b"\x01");
        let p1568 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1565);
        let mut s1566 = zp::Space::new();
        {
          let mut wz1567 = s1566.write_zipper();
          wz1567.descend_to(&p1568);
          wz1567.set_val(());
          wz1567.ascend((&p1568).len());
          wz1567.join_map_into(b1.clone());
        }
        let s1569 = r155(rt, d1562 + 1, a1, a2, &p1565, &mut *b0, &s1566);
        wz1560.join_map_into(s1569);
        b0.ascend_byte();
      }
    }
    let res1570 = s1559;
    rt.leave();
    res1570
}

fn r140(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1574 = b0.path().len();
    rt.enter();
    let mut s1571 = zp::Space::new();
    {
      let mut wz1572 = s1571.write_zipper();
      for h1573 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1573);
        let s1575 = r124(rt, n0, a1, a2, &mut *b0, b1);
        wz1572.join_map_into(s1575);
        b0.ascend_byte();
      }
      for h1576 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1576);
        let p1577 = zp::cat_path(&b0.path()[n0..d1574], b"\x01");
        let p1580 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1577);
        let mut s1578 = zp::Space::new();
        {
          let mut wz1579 = s1578.write_zipper();
          wz1579.descend_to(&p1580);
          wz1579.set_val(());
          wz1579.ascend((&p1580).len());
          wz1579.join_map_into(b1.clone());
        }
        let s1581 = r156(rt, d1574 + 1, a1, a2, &p1577, &mut *b0, &s1578);
        wz1572.join_map_into(s1581);
        b0.ascend_byte();
      }
    }
    let res1582 = s1571;
    rt.leave();
    res1582
}

fn r141(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1586 = b0.path().len();
    rt.enter();
    let mut s1583 = zp::Space::new();
    {
      let mut wz1584 = s1583.write_zipper();
      for h1585 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1585);
        let s1587 = r125(rt, n0, a1, a2, &mut *b0, b1);
        wz1584.join_map_into(s1587);
        b0.ascend_byte();
      }
      for h1588 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1588);
        let p1589 = zp::cat_path(&b0.path()[n0..d1586], b"\x01");
        let p1592 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1589);
        let mut s1590 = zp::Space::new();
        {
          let mut wz1591 = s1590.write_zipper();
          wz1591.descend_to(&p1592);
          wz1591.set_val(());
          wz1591.ascend((&p1592).len());
          wz1591.join_map_into(b1.clone());
        }
        let s1593 = r157(rt, d1586 + 1, a1, a2, &p1589, &mut *b0, &s1590);
        wz1584.join_map_into(s1593);
        b0.ascend_byte();
      }
    }
    let res1594 = s1583;
    rt.leave();
    res1594
}

fn r142(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1598 = b0.path().len();
    rt.enter();
    let mut s1595 = zp::Space::new();
    {
      let mut wz1596 = s1595.write_zipper();
      for h1597 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1597);
        let s1599 = r126(rt, n0, a1, a2, &mut *b0, b1);
        wz1596.join_map_into(s1599);
        b0.ascend_byte();
      }
      for h1600 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1600);
        let p1601 = zp::cat_path(&b0.path()[n0..d1598], b"\x01");
        let p1604 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1601);
        let mut s1602 = zp::Space::new();
        {
          let mut wz1603 = s1602.write_zipper();
          wz1603.descend_to(&p1604);
          wz1603.set_val(());
          wz1603.ascend((&p1604).len());
          wz1603.join_map_into(b1.clone());
        }
        let s1605 = r158(rt, d1598 + 1, a1, a2, &p1601, &mut *b0, &s1602);
        wz1596.join_map_into(s1605);
        b0.ascend_byte();
      }
    }
    let res1606 = s1595;
    rt.leave();
    res1606
}

fn r143(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1610 = b0.path().len();
    rt.enter();
    let mut s1607 = zp::Space::new();
    {
      let mut wz1608 = s1607.write_zipper();
      for h1609 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1609);
        let s1611 = r127(rt, n0, a1, a2, &mut *b0, b1);
        wz1608.join_map_into(s1611);
        b0.ascend_byte();
      }
      for h1612 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1612);
        let p1613 = zp::cat_path(&b0.path()[n0..d1610], b"\x01");
        let p1616 = zp::cat_path(b"\x01\x00\x00\x01\x00\x00\x01\x01", &p1613);
        let mut s1614 = zp::Space::new();
        {
          let mut wz1615 = s1614.write_zipper();
          wz1615.descend_to(&p1616);
          wz1615.set_val(());
          wz1615.ascend((&p1616).len());
          wz1615.join_map_into(b1.clone());
        }
        let s1617 = r159(rt, d1610 + 1, a1, a2, &p1613, &mut *b0, &s1614);
        wz1608.join_map_into(s1617);
        b0.ascend_byte();
      }
    }
    let res1618 = s1607;
    rt.leave();
    res1618
}

fn r144(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1622 = b0.path().len();
    rt.enter();
    let mut s1619 = zp::Space::new();
    {
      let mut wz1620 = s1619.write_zipper();
      for h1621 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1621);
        let s1623 = r144(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1620.join_map_into(s1623);
        b0.ascend_byte();
      }
      for h1624 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1624);
        let s1625 = r160(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1620.join_map_into(s1625);
        b0.ascend_byte();
      }
    }
    let res1626 = s1619;
    rt.leave();
    res1626
}

fn r145(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1630 = b0.path().len();
    rt.enter();
    let mut s1627 = zp::Space::new();
    {
      let mut wz1628 = s1627.write_zipper();
      for h1629 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1629);
        let s1631 = r145(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1628.join_map_into(s1631);
        b0.ascend_byte();
      }
      for h1632 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1632);
        let s1633 = r161(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1628.join_map_into(s1633);
        b0.ascend_byte();
      }
    }
    let res1634 = s1627;
    rt.leave();
    res1634
}

fn r146(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1638 = b0.path().len();
    rt.enter();
    let mut s1635 = zp::Space::new();
    {
      let mut wz1636 = s1635.write_zipper();
      for h1637 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1637);
        let s1639 = r146(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1636.join_map_into(s1639);
        b0.ascend_byte();
      }
      for h1640 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1640);
        let s1641 = r162(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1636.join_map_into(s1641);
        b0.ascend_byte();
      }
    }
    let res1642 = s1635;
    rt.leave();
    res1642
}

fn r147(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1646 = b0.path().len();
    rt.enter();
    let mut s1643 = zp::Space::new();
    {
      let mut wz1644 = s1643.write_zipper();
      for h1645 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1645);
        let s1647 = r147(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1644.join_map_into(s1647);
        b0.ascend_byte();
      }
      for h1648 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1648);
        let s1649 = r163(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1644.join_map_into(s1649);
        b0.ascend_byte();
      }
    }
    let res1650 = s1643;
    rt.leave();
    res1650
}

fn r148(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1654 = b0.path().len();
    rt.enter();
    let mut s1651 = zp::Space::new();
    {
      let mut wz1652 = s1651.write_zipper();
      for h1653 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1653);
        let s1655 = r148(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1652.join_map_into(s1655);
        b0.ascend_byte();
      }
      for h1656 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1656);
        let s1657 = r164(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1652.join_map_into(s1657);
        b0.ascend_byte();
      }
    }
    let res1658 = s1651;
    rt.leave();
    res1658
}

fn r149(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1662 = b0.path().len();
    rt.enter();
    let mut s1659 = zp::Space::new();
    {
      let mut wz1660 = s1659.write_zipper();
      for h1661 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1661);
        let s1663 = r149(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1660.join_map_into(s1663);
        b0.ascend_byte();
      }
      for h1664 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1664);
        let s1665 = r165(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1660.join_map_into(s1665);
        b0.ascend_byte();
      }
    }
    let res1666 = s1659;
    rt.leave();
    res1666
}

fn r150(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1670 = b0.path().len();
    rt.enter();
    let mut s1667 = zp::Space::new();
    {
      let mut wz1668 = s1667.write_zipper();
      for h1669 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1669);
        let s1671 = r150(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1668.join_map_into(s1671);
        b0.ascend_byte();
      }
      for h1672 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1672);
        let s1673 = r166(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1668.join_map_into(s1673);
        b0.ascend_byte();
      }
    }
    let res1674 = s1667;
    rt.leave();
    res1674
}

fn r151(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1678 = b0.path().len();
    rt.enter();
    let mut s1675 = zp::Space::new();
    {
      let mut wz1676 = s1675.write_zipper();
      for h1677 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1677);
        let s1679 = r151(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1676.join_map_into(s1679);
        b0.ascend_byte();
      }
      for h1680 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1680);
        let s1681 = r167(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1676.join_map_into(s1681);
        b0.ascend_byte();
      }
    }
    let res1682 = s1675;
    rt.leave();
    res1682
}

fn r152(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1686 = b0.path().len();
    rt.enter();
    let mut s1683 = zp::Space::new();
    {
      let mut wz1684 = s1683.write_zipper();
      for h1685 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1685);
        let s1687 = r152(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1684.join_map_into(s1687);
        b0.ascend_byte();
      }
      for h1688 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1688);
        let s1689 = r168(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1684.join_map_into(s1689);
        b0.ascend_byte();
      }
    }
    let res1690 = s1683;
    rt.leave();
    res1690
}

fn r153(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1694 = b0.path().len();
    rt.enter();
    let mut s1691 = zp::Space::new();
    {
      let mut wz1692 = s1691.write_zipper();
      for h1693 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1693);
        let s1695 = r153(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1692.join_map_into(s1695);
        b0.ascend_byte();
      }
      for h1696 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1696);
        let s1697 = r169(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1692.join_map_into(s1697);
        b0.ascend_byte();
      }
    }
    let res1698 = s1691;
    rt.leave();
    res1698
}

fn r154(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1702 = b0.path().len();
    rt.enter();
    let mut s1699 = zp::Space::new();
    {
      let mut wz1700 = s1699.write_zipper();
      for h1701 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1701);
        let s1703 = r154(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1700.join_map_into(s1703);
        b0.ascend_byte();
      }
      for h1704 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1704);
        let s1705 = r170(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1700.join_map_into(s1705);
        b0.ascend_byte();
      }
    }
    let res1706 = s1699;
    rt.leave();
    res1706
}

fn r155(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1710 = b0.path().len();
    rt.enter();
    let mut s1707 = zp::Space::new();
    {
      let mut wz1708 = s1707.write_zipper();
      for h1709 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1709);
        let s1711 = r155(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1708.join_map_into(s1711);
        b0.ascend_byte();
      }
      for h1712 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1712);
        let s1713 = r171(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1708.join_map_into(s1713);
        b0.ascend_byte();
      }
    }
    let res1714 = s1707;
    rt.leave();
    res1714
}

fn r156(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1718 = b0.path().len();
    rt.enter();
    let mut s1715 = zp::Space::new();
    {
      let mut wz1716 = s1715.write_zipper();
      for h1717 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1717);
        let s1719 = r156(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1716.join_map_into(s1719);
        b0.ascend_byte();
      }
      for h1720 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1720);
        let s1721 = r172(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1716.join_map_into(s1721);
        b0.ascend_byte();
      }
    }
    let res1722 = s1715;
    rt.leave();
    res1722
}

fn r157(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1726 = b0.path().len();
    rt.enter();
    let mut s1723 = zp::Space::new();
    {
      let mut wz1724 = s1723.write_zipper();
      for h1725 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1725);
        let s1727 = r157(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1724.join_map_into(s1727);
        b0.ascend_byte();
      }
      for h1728 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1728);
        let s1729 = r173(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1724.join_map_into(s1729);
        b0.ascend_byte();
      }
    }
    let res1730 = s1723;
    rt.leave();
    res1730
}

fn r158(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1734 = b0.path().len();
    rt.enter();
    let mut s1731 = zp::Space::new();
    {
      let mut wz1732 = s1731.write_zipper();
      for h1733 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1733);
        let s1735 = r158(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1732.join_map_into(s1735);
        b0.ascend_byte();
      }
      for h1736 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1736);
        let s1737 = r174(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1732.join_map_into(s1737);
        b0.ascend_byte();
      }
    }
    let res1738 = s1731;
    rt.leave();
    res1738
}

fn r159(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1742 = b0.path().len();
    rt.enter();
    let mut s1739 = zp::Space::new();
    {
      let mut wz1740 = s1739.write_zipper();
      for h1741 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1741);
        let s1743 = r159(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1740.join_map_into(s1743);
        b0.ascend_byte();
      }
      for h1744 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1744);
        let s1745 = r175(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1740.join_map_into(s1745);
        b0.ascend_byte();
      }
    }
    let res1746 = s1739;
    rt.leave();
    res1746
}

fn r160(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1750 = b0.path().len();
    rt.enter();
    let mut s1747 = zp::Space::new();
    {
      let mut wz1748 = s1747.write_zipper();
      for h1749 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1749);
        let s1751 = r144(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1748.join_map_into(s1751);
        b0.ascend_byte();
      }
      for h1752 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1752);
        let p1753 = zp::cat_path(&b0.path()[n0..d1750], b"\x01");
        let p1756 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p1753);
        let mut s1754 = zp::Space::new();
        {
          let mut wz1755 = s1754.write_zipper();
          wz1755.descend_to(&p1756);
          wz1755.set_val(());
          wz1755.ascend((&p1756).len());
          wz1755.join_map_into(b1.clone());
        }
        let s1757 = r176(rt, d1750 + 1, a1, a2, a3, &p1753, &mut *b0, &s1754);
        wz1748.join_map_into(s1757);
        b0.ascend_byte();
      }
    }
    let res1758 = s1747;
    rt.leave();
    res1758
}

fn r161(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1762 = b0.path().len();
    rt.enter();
    let mut s1759 = zp::Space::new();
    {
      let mut wz1760 = s1759.write_zipper();
      for h1761 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1761);
        let s1763 = r145(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1760.join_map_into(s1763);
        b0.ascend_byte();
      }
      for h1764 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1764);
        let p1765 = zp::cat_path(&b0.path()[n0..d1762], b"\x01");
        let p1768 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p1765);
        let mut s1766 = zp::Space::new();
        {
          let mut wz1767 = s1766.write_zipper();
          wz1767.descend_to(&p1768);
          wz1767.set_val(());
          wz1767.ascend((&p1768).len());
          wz1767.join_map_into(b1.clone());
        }
        let s1769 = r177(rt, d1762 + 1, a1, a2, a3, &p1765, &mut *b0, &s1766);
        wz1760.join_map_into(s1769);
        b0.ascend_byte();
      }
    }
    let res1770 = s1759;
    rt.leave();
    res1770
}

fn r162(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1774 = b0.path().len();
    rt.enter();
    let mut s1771 = zp::Space::new();
    {
      let mut wz1772 = s1771.write_zipper();
      for h1773 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1773);
        let s1775 = r146(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1772.join_map_into(s1775);
        b0.ascend_byte();
      }
      for h1776 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1776);
        let p1777 = zp::cat_path(&b0.path()[n0..d1774], b"\x01");
        let p1780 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p1777);
        let mut s1778 = zp::Space::new();
        {
          let mut wz1779 = s1778.write_zipper();
          wz1779.descend_to(&p1780);
          wz1779.set_val(());
          wz1779.ascend((&p1780).len());
          wz1779.join_map_into(b1.clone());
        }
        let s1781 = r178(rt, d1774 + 1, a1, a2, a3, &p1777, &mut *b0, &s1778);
        wz1772.join_map_into(s1781);
        b0.ascend_byte();
      }
    }
    let res1782 = s1771;
    rt.leave();
    res1782
}

fn r163(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1786 = b0.path().len();
    rt.enter();
    let mut s1783 = zp::Space::new();
    {
      let mut wz1784 = s1783.write_zipper();
      for h1785 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1785);
        let s1787 = r147(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1784.join_map_into(s1787);
        b0.ascend_byte();
      }
      for h1788 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1788);
        let p1789 = zp::cat_path(&b0.path()[n0..d1786], b"\x01");
        let p1792 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p1789);
        let mut s1790 = zp::Space::new();
        {
          let mut wz1791 = s1790.write_zipper();
          wz1791.descend_to(&p1792);
          wz1791.set_val(());
          wz1791.ascend((&p1792).len());
          wz1791.join_map_into(b1.clone());
        }
        let s1793 = r179(rt, d1786 + 1, a1, a2, a3, &p1789, &mut *b0, &s1790);
        wz1784.join_map_into(s1793);
        b0.ascend_byte();
      }
    }
    let res1794 = s1783;
    rt.leave();
    res1794
}

fn r164(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1798 = b0.path().len();
    rt.enter();
    let mut s1795 = zp::Space::new();
    {
      let mut wz1796 = s1795.write_zipper();
      for h1797 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1797);
        let s1799 = r148(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1796.join_map_into(s1799);
        b0.ascend_byte();
      }
      for h1800 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1800);
        let p1801 = zp::cat_path(&b0.path()[n0..d1798], b"\x01");
        let p1804 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1801);
        let mut s1802 = zp::Space::new();
        {
          let mut wz1803 = s1802.write_zipper();
          wz1803.descend_to(&p1804);
          wz1803.set_val(());
          wz1803.ascend((&p1804).len());
          wz1803.join_map_into(b1.clone());
        }
        let s1805 = r180(rt, d1798 + 1, a1, a2, a3, &p1801, &mut *b0, &s1802);
        wz1796.join_map_into(s1805);
        b0.ascend_byte();
      }
    }
    let res1806 = s1795;
    rt.leave();
    res1806
}

fn r165(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1810 = b0.path().len();
    rt.enter();
    let mut s1807 = zp::Space::new();
    {
      let mut wz1808 = s1807.write_zipper();
      for h1809 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1809);
        let s1811 = r149(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1808.join_map_into(s1811);
        b0.ascend_byte();
      }
      for h1812 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1812);
        let p1813 = zp::cat_path(&b0.path()[n0..d1810], b"\x01");
        let p1816 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1813);
        let mut s1814 = zp::Space::new();
        {
          let mut wz1815 = s1814.write_zipper();
          wz1815.descend_to(&p1816);
          wz1815.set_val(());
          wz1815.ascend((&p1816).len());
          wz1815.join_map_into(b1.clone());
        }
        let s1817 = r181(rt, d1810 + 1, a1, a2, a3, &p1813, &mut *b0, &s1814);
        wz1808.join_map_into(s1817);
        b0.ascend_byte();
      }
    }
    let res1818 = s1807;
    rt.leave();
    res1818
}

fn r166(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1822 = b0.path().len();
    rt.enter();
    let mut s1819 = zp::Space::new();
    {
      let mut wz1820 = s1819.write_zipper();
      for h1821 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1821);
        let s1823 = r150(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1820.join_map_into(s1823);
        b0.ascend_byte();
      }
      for h1824 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1824);
        let p1825 = zp::cat_path(&b0.path()[n0..d1822], b"\x01");
        let p1828 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1825);
        let mut s1826 = zp::Space::new();
        {
          let mut wz1827 = s1826.write_zipper();
          wz1827.descend_to(&p1828);
          wz1827.set_val(());
          wz1827.ascend((&p1828).len());
          wz1827.join_map_into(b1.clone());
        }
        let s1829 = r182(rt, d1822 + 1, a1, a2, a3, &p1825, &mut *b0, &s1826);
        wz1820.join_map_into(s1829);
        b0.ascend_byte();
      }
    }
    let res1830 = s1819;
    rt.leave();
    res1830
}

fn r167(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1834 = b0.path().len();
    rt.enter();
    let mut s1831 = zp::Space::new();
    {
      let mut wz1832 = s1831.write_zipper();
      for h1833 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1833);
        let s1835 = r151(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1832.join_map_into(s1835);
        b0.ascend_byte();
      }
      for h1836 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1836);
        let p1837 = zp::cat_path(&b0.path()[n0..d1834], b"\x01");
        let p1840 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1837);
        let mut s1838 = zp::Space::new();
        {
          let mut wz1839 = s1838.write_zipper();
          wz1839.descend_to(&p1840);
          wz1839.set_val(());
          wz1839.ascend((&p1840).len());
          wz1839.join_map_into(b1.clone());
        }
        let s1841 = r183(rt, d1834 + 1, a1, a2, a3, &p1837, &mut *b0, &s1838);
        wz1832.join_map_into(s1841);
        b0.ascend_byte();
      }
    }
    let res1842 = s1831;
    rt.leave();
    res1842
}

fn r168(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1846 = b0.path().len();
    rt.enter();
    let mut s1843 = zp::Space::new();
    {
      let mut wz1844 = s1843.write_zipper();
      for h1845 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1845);
        let s1847 = r152(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1844.join_map_into(s1847);
        b0.ascend_byte();
      }
      for h1848 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1848);
        let p1849 = zp::cat_path(&b0.path()[n0..d1846], b"\x01");
        let p1852 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1849);
        let mut s1850 = zp::Space::new();
        {
          let mut wz1851 = s1850.write_zipper();
          wz1851.descend_to(&p1852);
          wz1851.set_val(());
          wz1851.ascend((&p1852).len());
          wz1851.join_map_into(b1.clone());
        }
        let s1853 = r184(rt, d1846 + 1, a1, a2, a3, &p1849, &mut *b0, &s1850);
        wz1844.join_map_into(s1853);
        b0.ascend_byte();
      }
    }
    let res1854 = s1843;
    rt.leave();
    res1854
}

fn r169(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1858 = b0.path().len();
    rt.enter();
    let mut s1855 = zp::Space::new();
    {
      let mut wz1856 = s1855.write_zipper();
      for h1857 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1857);
        let s1859 = r153(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1856.join_map_into(s1859);
        b0.ascend_byte();
      }
      for h1860 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1860);
        let p1861 = zp::cat_path(&b0.path()[n0..d1858], b"\x01");
        let p1864 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1861);
        let mut s1862 = zp::Space::new();
        {
          let mut wz1863 = s1862.write_zipper();
          wz1863.descend_to(&p1864);
          wz1863.set_val(());
          wz1863.ascend((&p1864).len());
          wz1863.join_map_into(b1.clone());
        }
        let s1865 = r185(rt, d1858 + 1, a1, a2, a3, &p1861, &mut *b0, &s1862);
        wz1856.join_map_into(s1865);
        b0.ascend_byte();
      }
    }
    let res1866 = s1855;
    rt.leave();
    res1866
}

fn r170(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1870 = b0.path().len();
    rt.enter();
    let mut s1867 = zp::Space::new();
    {
      let mut wz1868 = s1867.write_zipper();
      for h1869 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1869);
        let s1871 = r154(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1868.join_map_into(s1871);
        b0.ascend_byte();
      }
      for h1872 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1872);
        let p1873 = zp::cat_path(&b0.path()[n0..d1870], b"\x01");
        let p1876 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1873);
        let mut s1874 = zp::Space::new();
        {
          let mut wz1875 = s1874.write_zipper();
          wz1875.descend_to(&p1876);
          wz1875.set_val(());
          wz1875.ascend((&p1876).len());
          wz1875.join_map_into(b1.clone());
        }
        let s1877 = r186(rt, d1870 + 1, a1, a2, a3, &p1873, &mut *b0, &s1874);
        wz1868.join_map_into(s1877);
        b0.ascend_byte();
      }
    }
    let res1878 = s1867;
    rt.leave();
    res1878
}

fn r171(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1882 = b0.path().len();
    rt.enter();
    let mut s1879 = zp::Space::new();
    {
      let mut wz1880 = s1879.write_zipper();
      for h1881 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1881);
        let s1883 = r155(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1880.join_map_into(s1883);
        b0.ascend_byte();
      }
      for h1884 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1884);
        let p1885 = zp::cat_path(&b0.path()[n0..d1882], b"\x01");
        let p1888 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1885);
        let mut s1886 = zp::Space::new();
        {
          let mut wz1887 = s1886.write_zipper();
          wz1887.descend_to(&p1888);
          wz1887.set_val(());
          wz1887.ascend((&p1888).len());
          wz1887.join_map_into(b1.clone());
        }
        let s1889 = r187(rt, d1882 + 1, a1, a2, a3, &p1885, &mut *b0, &s1886);
        wz1880.join_map_into(s1889);
        b0.ascend_byte();
      }
    }
    let res1890 = s1879;
    rt.leave();
    res1890
}

fn r172(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1894 = b0.path().len();
    rt.enter();
    let mut s1891 = zp::Space::new();
    {
      let mut wz1892 = s1891.write_zipper();
      for h1893 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1893);
        let s1895 = r156(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1892.join_map_into(s1895);
        b0.ascend_byte();
      }
      for h1896 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1896);
        let p1897 = zp::cat_path(&b0.path()[n0..d1894], b"\x01");
        let p1900 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1897);
        let mut s1898 = zp::Space::new();
        {
          let mut wz1899 = s1898.write_zipper();
          wz1899.descend_to(&p1900);
          wz1899.set_val(());
          wz1899.ascend((&p1900).len());
          wz1899.join_map_into(b1.clone());
        }
        let s1901 = r188(rt, d1894 + 1, a1, a2, a3, &p1897, &mut *b0, &s1898);
        wz1892.join_map_into(s1901);
        b0.ascend_byte();
      }
    }
    let res1902 = s1891;
    rt.leave();
    res1902
}

fn r173(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1906 = b0.path().len();
    rt.enter();
    let mut s1903 = zp::Space::new();
    {
      let mut wz1904 = s1903.write_zipper();
      for h1905 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1905);
        let s1907 = r157(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1904.join_map_into(s1907);
        b0.ascend_byte();
      }
      for h1908 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1908);
        let p1909 = zp::cat_path(&b0.path()[n0..d1906], b"\x01");
        let p1912 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1909);
        let mut s1910 = zp::Space::new();
        {
          let mut wz1911 = s1910.write_zipper();
          wz1911.descend_to(&p1912);
          wz1911.set_val(());
          wz1911.ascend((&p1912).len());
          wz1911.join_map_into(b1.clone());
        }
        let s1913 = r189(rt, d1906 + 1, a1, a2, a3, &p1909, &mut *b0, &s1910);
        wz1904.join_map_into(s1913);
        b0.ascend_byte();
      }
    }
    let res1914 = s1903;
    rt.leave();
    res1914
}

fn r174(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1918 = b0.path().len();
    rt.enter();
    let mut s1915 = zp::Space::new();
    {
      let mut wz1916 = s1915.write_zipper();
      for h1917 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1917);
        let s1919 = r158(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1916.join_map_into(s1919);
        b0.ascend_byte();
      }
      for h1920 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1920);
        let p1921 = zp::cat_path(&b0.path()[n0..d1918], b"\x01");
        let p1924 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1921);
        let mut s1922 = zp::Space::new();
        {
          let mut wz1923 = s1922.write_zipper();
          wz1923.descend_to(&p1924);
          wz1923.set_val(());
          wz1923.ascend((&p1924).len());
          wz1923.join_map_into(b1.clone());
        }
        let s1925 = r190(rt, d1918 + 1, a1, a2, a3, &p1921, &mut *b0, &s1922);
        wz1916.join_map_into(s1925);
        b0.ascend_byte();
      }
    }
    let res1926 = s1915;
    rt.leave();
    res1926
}

fn r175(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1930 = b0.path().len();
    rt.enter();
    let mut s1927 = zp::Space::new();
    {
      let mut wz1928 = s1927.write_zipper();
      for h1929 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1929);
        let s1931 = r159(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1928.join_map_into(s1931);
        b0.ascend_byte();
      }
      for h1932 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1932);
        let p1933 = zp::cat_path(&b0.path()[n0..d1930], b"\x01");
        let p1936 = zp::cat_path(b"\x01\x00\x00\x01\x00\x01\x01", &p1933);
        let mut s1934 = zp::Space::new();
        {
          let mut wz1935 = s1934.write_zipper();
          wz1935.descend_to(&p1936);
          wz1935.set_val(());
          wz1935.ascend((&p1936).len());
          wz1935.join_map_into(b1.clone());
        }
        let s1937 = r191(rt, d1930 + 1, a1, a2, a3, &p1933, &mut *b0, &s1934);
        wz1928.join_map_into(s1937);
        b0.ascend_byte();
      }
    }
    let res1938 = s1927;
    rt.leave();
    res1938
}

fn r176(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1942 = b0.path().len();
    rt.enter();
    let mut s1939 = zp::Space::new();
    {
      let mut wz1940 = s1939.write_zipper();
      for h1941 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1941);
        let s1943 = r176(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1940.join_map_into(s1943);
        b0.ascend_byte();
      }
      for h1944 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1944);
        let s1945 = r192(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1940.join_map_into(s1945);
        b0.ascend_byte();
      }
    }
    let res1946 = s1939;
    rt.leave();
    res1946
}

fn r177(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1950 = b0.path().len();
    rt.enter();
    let mut s1947 = zp::Space::new();
    {
      let mut wz1948 = s1947.write_zipper();
      for h1949 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1949);
        let s1951 = r177(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1948.join_map_into(s1951);
        b0.ascend_byte();
      }
      for h1952 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1952);
        let s1953 = r193(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1948.join_map_into(s1953);
        b0.ascend_byte();
      }
    }
    let res1954 = s1947;
    rt.leave();
    res1954
}

fn r178(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1958 = b0.path().len();
    rt.enter();
    let mut s1955 = zp::Space::new();
    {
      let mut wz1956 = s1955.write_zipper();
      for h1957 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1957);
        let s1959 = r178(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1956.join_map_into(s1959);
        b0.ascend_byte();
      }
      for h1960 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1960);
        let s1961 = r194(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1956.join_map_into(s1961);
        b0.ascend_byte();
      }
    }
    let res1962 = s1955;
    rt.leave();
    res1962
}

fn r179(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1966 = b0.path().len();
    rt.enter();
    let mut s1963 = zp::Space::new();
    {
      let mut wz1964 = s1963.write_zipper();
      for h1965 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1965);
        let s1967 = r179(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1964.join_map_into(s1967);
        b0.ascend_byte();
      }
      for h1968 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1968);
        let s1969 = r195(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1964.join_map_into(s1969);
        b0.ascend_byte();
      }
    }
    let res1970 = s1963;
    rt.leave();
    res1970
}

fn r180(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1974 = b0.path().len();
    rt.enter();
    let mut s1971 = zp::Space::new();
    {
      let mut wz1972 = s1971.write_zipper();
      for h1973 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1973);
        let s1975 = r180(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1972.join_map_into(s1975);
        b0.ascend_byte();
      }
      for h1976 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1976);
        let s1977 = r196(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1972.join_map_into(s1977);
        b0.ascend_byte();
      }
    }
    let res1978 = s1971;
    rt.leave();
    res1978
}

fn r181(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1982 = b0.path().len();
    rt.enter();
    let mut s1979 = zp::Space::new();
    {
      let mut wz1980 = s1979.write_zipper();
      for h1981 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1981);
        let s1983 = r181(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1980.join_map_into(s1983);
        b0.ascend_byte();
      }
      for h1984 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1984);
        let s1985 = r197(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1980.join_map_into(s1985);
        b0.ascend_byte();
      }
    }
    let res1986 = s1979;
    rt.leave();
    res1986
}

fn r182(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1990 = b0.path().len();
    rt.enter();
    let mut s1987 = zp::Space::new();
    {
      let mut wz1988 = s1987.write_zipper();
      for h1989 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1989);
        let s1991 = r182(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1988.join_map_into(s1991);
        b0.ascend_byte();
      }
      for h1992 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1992);
        let s1993 = r198(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1988.join_map_into(s1993);
        b0.ascend_byte();
      }
    }
    let res1994 = s1987;
    rt.leave();
    res1994
}

fn r183(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1998 = b0.path().len();
    rt.enter();
    let mut s1995 = zp::Space::new();
    {
      let mut wz1996 = s1995.write_zipper();
      for h1997 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1997);
        let s1999 = r183(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1996.join_map_into(s1999);
        b0.ascend_byte();
      }
      for h2000 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2000);
        let s2001 = r199(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1996.join_map_into(s2001);
        b0.ascend_byte();
      }
    }
    let res2002 = s1995;
    rt.leave();
    res2002
}

fn r184(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2006 = b0.path().len();
    rt.enter();
    let mut s2003 = zp::Space::new();
    {
      let mut wz2004 = s2003.write_zipper();
      for h2005 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2005);
        let s2007 = r184(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2004.join_map_into(s2007);
        b0.ascend_byte();
      }
      for h2008 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2008);
        let s2009 = r200(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2004.join_map_into(s2009);
        b0.ascend_byte();
      }
    }
    let res2010 = s2003;
    rt.leave();
    res2010
}

fn r185(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2014 = b0.path().len();
    rt.enter();
    let mut s2011 = zp::Space::new();
    {
      let mut wz2012 = s2011.write_zipper();
      for h2013 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2013);
        let s2015 = r185(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2012.join_map_into(s2015);
        b0.ascend_byte();
      }
      for h2016 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2016);
        let s2017 = r201(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2012.join_map_into(s2017);
        b0.ascend_byte();
      }
    }
    let res2018 = s2011;
    rt.leave();
    res2018
}

fn r186(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2022 = b0.path().len();
    rt.enter();
    let mut s2019 = zp::Space::new();
    {
      let mut wz2020 = s2019.write_zipper();
      for h2021 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2021);
        let s2023 = r186(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2020.join_map_into(s2023);
        b0.ascend_byte();
      }
      for h2024 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2024);
        let s2025 = r202(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2020.join_map_into(s2025);
        b0.ascend_byte();
      }
    }
    let res2026 = s2019;
    rt.leave();
    res2026
}

fn r187(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2030 = b0.path().len();
    rt.enter();
    let mut s2027 = zp::Space::new();
    {
      let mut wz2028 = s2027.write_zipper();
      for h2029 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2029);
        let s2031 = r187(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2028.join_map_into(s2031);
        b0.ascend_byte();
      }
      for h2032 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2032);
        let s2033 = r203(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2028.join_map_into(s2033);
        b0.ascend_byte();
      }
    }
    let res2034 = s2027;
    rt.leave();
    res2034
}

fn r188(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2038 = b0.path().len();
    rt.enter();
    let mut s2035 = zp::Space::new();
    {
      let mut wz2036 = s2035.write_zipper();
      for h2037 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2037);
        let s2039 = r188(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2036.join_map_into(s2039);
        b0.ascend_byte();
      }
      for h2040 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2040);
        let s2041 = r204(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2036.join_map_into(s2041);
        b0.ascend_byte();
      }
    }
    let res2042 = s2035;
    rt.leave();
    res2042
}

fn r189(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2046 = b0.path().len();
    rt.enter();
    let mut s2043 = zp::Space::new();
    {
      let mut wz2044 = s2043.write_zipper();
      for h2045 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2045);
        let s2047 = r189(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2044.join_map_into(s2047);
        b0.ascend_byte();
      }
      for h2048 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2048);
        let s2049 = r205(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2044.join_map_into(s2049);
        b0.ascend_byte();
      }
    }
    let res2050 = s2043;
    rt.leave();
    res2050
}

fn r190(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2054 = b0.path().len();
    rt.enter();
    let mut s2051 = zp::Space::new();
    {
      let mut wz2052 = s2051.write_zipper();
      for h2053 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2053);
        let s2055 = r190(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2052.join_map_into(s2055);
        b0.ascend_byte();
      }
      for h2056 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2056);
        let s2057 = r206(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2052.join_map_into(s2057);
        b0.ascend_byte();
      }
    }
    let res2058 = s2051;
    rt.leave();
    res2058
}

fn r191(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2062 = b0.path().len();
    rt.enter();
    let mut s2059 = zp::Space::new();
    {
      let mut wz2060 = s2059.write_zipper();
      for h2061 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2061);
        let s2063 = r191(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2060.join_map_into(s2063);
        b0.ascend_byte();
      }
      for h2064 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2064);
        let s2065 = r207(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2060.join_map_into(s2065);
        b0.ascend_byte();
      }
    }
    let res2066 = s2059;
    rt.leave();
    res2066
}

fn r192(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2070 = b0.path().len();
    rt.enter();
    let mut s2067 = zp::Space::new();
    {
      let mut wz2068 = s2067.write_zipper();
      for h2069 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2069);
        let s2071 = r176(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2068.join_map_into(s2071);
        b0.ascend_byte();
      }
      for h2072 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2072);
        let p2073 = zp::cat_path(&b0.path()[n0..d2070], b"\x01");
        let p2076 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2073);
        let mut s2074 = zp::Space::new();
        {
          let mut wz2075 = s2074.write_zipper();
          wz2075.descend_to(&p2076);
          wz2075.set_val(());
          wz2075.ascend((&p2076).len());
          wz2075.join_map_into(b1.clone());
        }
        let s2077 = r208(rt, d2070 + 1, a1, a2, a3, a4, &p2073, &mut *b0, &s2074);
        wz2068.join_map_into(s2077);
        b0.ascend_byte();
      }
    }
    let res2078 = s2067;
    rt.leave();
    res2078
}

fn r193(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2082 = b0.path().len();
    rt.enter();
    let mut s2079 = zp::Space::new();
    {
      let mut wz2080 = s2079.write_zipper();
      for h2081 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2081);
        let s2083 = r177(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2080.join_map_into(s2083);
        b0.ascend_byte();
      }
      for h2084 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2084);
        let p2085 = zp::cat_path(&b0.path()[n0..d2082], b"\x01");
        let p2088 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2085);
        let mut s2086 = zp::Space::new();
        {
          let mut wz2087 = s2086.write_zipper();
          wz2087.descend_to(&p2088);
          wz2087.set_val(());
          wz2087.ascend((&p2088).len());
          wz2087.join_map_into(b1.clone());
        }
        let s2089 = r209(rt, d2082 + 1, a1, a2, a3, a4, &p2085, &mut *b0, &s2086);
        wz2080.join_map_into(s2089);
        b0.ascend_byte();
      }
    }
    let res2090 = s2079;
    rt.leave();
    res2090
}

fn r194(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2094 = b0.path().len();
    rt.enter();
    let mut s2091 = zp::Space::new();
    {
      let mut wz2092 = s2091.write_zipper();
      for h2093 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2093);
        let s2095 = r178(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2092.join_map_into(s2095);
        b0.ascend_byte();
      }
      for h2096 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2096);
        let p2097 = zp::cat_path(&b0.path()[n0..d2094], b"\x01");
        let p2100 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2097);
        let mut s2098 = zp::Space::new();
        {
          let mut wz2099 = s2098.write_zipper();
          wz2099.descend_to(&p2100);
          wz2099.set_val(());
          wz2099.ascend((&p2100).len());
          wz2099.join_map_into(b1.clone());
        }
        let s2101 = r210(rt, d2094 + 1, a1, a2, a3, a4, &p2097, &mut *b0, &s2098);
        wz2092.join_map_into(s2101);
        b0.ascend_byte();
      }
    }
    let res2102 = s2091;
    rt.leave();
    res2102
}

fn r195(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2106 = b0.path().len();
    rt.enter();
    let mut s2103 = zp::Space::new();
    {
      let mut wz2104 = s2103.write_zipper();
      for h2105 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2105);
        let s2107 = r179(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2104.join_map_into(s2107);
        b0.ascend_byte();
      }
      for h2108 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2108);
        let p2109 = zp::cat_path(&b0.path()[n0..d2106], b"\x01");
        let p2112 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2109);
        let mut s2110 = zp::Space::new();
        {
          let mut wz2111 = s2110.write_zipper();
          wz2111.descend_to(&p2112);
          wz2111.set_val(());
          wz2111.ascend((&p2112).len());
          wz2111.join_map_into(b1.clone());
        }
        let s2113 = r211(rt, d2106 + 1, a1, a2, a3, a4, &p2109, &mut *b0, &s2110);
        wz2104.join_map_into(s2113);
        b0.ascend_byte();
      }
    }
    let res2114 = s2103;
    rt.leave();
    res2114
}

fn r196(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2118 = b0.path().len();
    rt.enter();
    let mut s2115 = zp::Space::new();
    {
      let mut wz2116 = s2115.write_zipper();
      for h2117 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2117);
        let s2119 = r180(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2116.join_map_into(s2119);
        b0.ascend_byte();
      }
      for h2120 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2120);
        let p2121 = zp::cat_path(&b0.path()[n0..d2118], b"\x01");
        let p2124 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2121);
        let mut s2122 = zp::Space::new();
        {
          let mut wz2123 = s2122.write_zipper();
          wz2123.descend_to(&p2124);
          wz2123.set_val(());
          wz2123.ascend((&p2124).len());
          wz2123.join_map_into(b1.clone());
        }
        let s2125 = r212(rt, d2118 + 1, a1, a2, a3, a4, &p2121, &mut *b0, &s2122);
        wz2116.join_map_into(s2125);
        b0.ascend_byte();
      }
    }
    let res2126 = s2115;
    rt.leave();
    res2126
}

fn r197(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2130 = b0.path().len();
    rt.enter();
    let mut s2127 = zp::Space::new();
    {
      let mut wz2128 = s2127.write_zipper();
      for h2129 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2129);
        let s2131 = r181(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2128.join_map_into(s2131);
        b0.ascend_byte();
      }
      for h2132 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2132);
        let p2133 = zp::cat_path(&b0.path()[n0..d2130], b"\x01");
        let p2136 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2133);
        let mut s2134 = zp::Space::new();
        {
          let mut wz2135 = s2134.write_zipper();
          wz2135.descend_to(&p2136);
          wz2135.set_val(());
          wz2135.ascend((&p2136).len());
          wz2135.join_map_into(b1.clone());
        }
        let s2137 = r213(rt, d2130 + 1, a1, a2, a3, a4, &p2133, &mut *b0, &s2134);
        wz2128.join_map_into(s2137);
        b0.ascend_byte();
      }
    }
    let res2138 = s2127;
    rt.leave();
    res2138
}

fn r198(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2142 = b0.path().len();
    rt.enter();
    let mut s2139 = zp::Space::new();
    {
      let mut wz2140 = s2139.write_zipper();
      for h2141 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2141);
        let s2143 = r182(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2140.join_map_into(s2143);
        b0.ascend_byte();
      }
      for h2144 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2144);
        let p2145 = zp::cat_path(&b0.path()[n0..d2142], b"\x01");
        let p2148 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2145);
        let mut s2146 = zp::Space::new();
        {
          let mut wz2147 = s2146.write_zipper();
          wz2147.descend_to(&p2148);
          wz2147.set_val(());
          wz2147.ascend((&p2148).len());
          wz2147.join_map_into(b1.clone());
        }
        let s2149 = r214(rt, d2142 + 1, a1, a2, a3, a4, &p2145, &mut *b0, &s2146);
        wz2140.join_map_into(s2149);
        b0.ascend_byte();
      }
    }
    let res2150 = s2139;
    rt.leave();
    res2150
}

fn r199(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2154 = b0.path().len();
    rt.enter();
    let mut s2151 = zp::Space::new();
    {
      let mut wz2152 = s2151.write_zipper();
      for h2153 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2153);
        let s2155 = r183(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2152.join_map_into(s2155);
        b0.ascend_byte();
      }
      for h2156 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2156);
        let p2157 = zp::cat_path(&b0.path()[n0..d2154], b"\x01");
        let p2160 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2157);
        let mut s2158 = zp::Space::new();
        {
          let mut wz2159 = s2158.write_zipper();
          wz2159.descend_to(&p2160);
          wz2159.set_val(());
          wz2159.ascend((&p2160).len());
          wz2159.join_map_into(b1.clone());
        }
        let s2161 = r215(rt, d2154 + 1, a1, a2, a3, a4, &p2157, &mut *b0, &s2158);
        wz2152.join_map_into(s2161);
        b0.ascend_byte();
      }
    }
    let res2162 = s2151;
    rt.leave();
    res2162
}

fn r200(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2166 = b0.path().len();
    rt.enter();
    let mut s2163 = zp::Space::new();
    {
      let mut wz2164 = s2163.write_zipper();
      for h2165 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2165);
        let s2167 = r184(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2164.join_map_into(s2167);
        b0.ascend_byte();
      }
      for h2168 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2168);
        let p2169 = zp::cat_path(&b0.path()[n0..d2166], b"\x01");
        let p2172 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2169);
        let mut s2170 = zp::Space::new();
        {
          let mut wz2171 = s2170.write_zipper();
          wz2171.descend_to(&p2172);
          wz2171.set_val(());
          wz2171.ascend((&p2172).len());
          wz2171.join_map_into(b1.clone());
        }
        let s2173 = r216(rt, d2166 + 1, a1, a2, a3, a4, &p2169, &mut *b0, &s2170);
        wz2164.join_map_into(s2173);
        b0.ascend_byte();
      }
    }
    let res2174 = s2163;
    rt.leave();
    res2174
}

fn r201(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2178 = b0.path().len();
    rt.enter();
    let mut s2175 = zp::Space::new();
    {
      let mut wz2176 = s2175.write_zipper();
      for h2177 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2177);
        let s2179 = r185(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2176.join_map_into(s2179);
        b0.ascend_byte();
      }
      for h2180 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2180);
        let p2181 = zp::cat_path(&b0.path()[n0..d2178], b"\x01");
        let p2184 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2181);
        let mut s2182 = zp::Space::new();
        {
          let mut wz2183 = s2182.write_zipper();
          wz2183.descend_to(&p2184);
          wz2183.set_val(());
          wz2183.ascend((&p2184).len());
          wz2183.join_map_into(b1.clone());
        }
        let s2185 = r217(rt, d2178 + 1, a1, a2, a3, a4, &p2181, &mut *b0, &s2182);
        wz2176.join_map_into(s2185);
        b0.ascend_byte();
      }
    }
    let res2186 = s2175;
    rt.leave();
    res2186
}

fn r202(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2190 = b0.path().len();
    rt.enter();
    let mut s2187 = zp::Space::new();
    {
      let mut wz2188 = s2187.write_zipper();
      for h2189 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2189);
        let s2191 = r186(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2188.join_map_into(s2191);
        b0.ascend_byte();
      }
      for h2192 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2192);
        let p2193 = zp::cat_path(&b0.path()[n0..d2190], b"\x01");
        let p2196 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2193);
        let mut s2194 = zp::Space::new();
        {
          let mut wz2195 = s2194.write_zipper();
          wz2195.descend_to(&p2196);
          wz2195.set_val(());
          wz2195.ascend((&p2196).len());
          wz2195.join_map_into(b1.clone());
        }
        let s2197 = r218(rt, d2190 + 1, a1, a2, a3, a4, &p2193, &mut *b0, &s2194);
        wz2188.join_map_into(s2197);
        b0.ascend_byte();
      }
    }
    let res2198 = s2187;
    rt.leave();
    res2198
}

fn r203(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2202 = b0.path().len();
    rt.enter();
    let mut s2199 = zp::Space::new();
    {
      let mut wz2200 = s2199.write_zipper();
      for h2201 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2201);
        let s2203 = r187(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2200.join_map_into(s2203);
        b0.ascend_byte();
      }
      for h2204 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2204);
        let p2205 = zp::cat_path(&b0.path()[n0..d2202], b"\x01");
        let p2208 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2205);
        let mut s2206 = zp::Space::new();
        {
          let mut wz2207 = s2206.write_zipper();
          wz2207.descend_to(&p2208);
          wz2207.set_val(());
          wz2207.ascend((&p2208).len());
          wz2207.join_map_into(b1.clone());
        }
        let s2209 = r219(rt, d2202 + 1, a1, a2, a3, a4, &p2205, &mut *b0, &s2206);
        wz2200.join_map_into(s2209);
        b0.ascend_byte();
      }
    }
    let res2210 = s2199;
    rt.leave();
    res2210
}

fn r204(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2214 = b0.path().len();
    rt.enter();
    let mut s2211 = zp::Space::new();
    {
      let mut wz2212 = s2211.write_zipper();
      for h2213 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2213);
        let s2215 = r188(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2212.join_map_into(s2215);
        b0.ascend_byte();
      }
      for h2216 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2216);
        let p2217 = zp::cat_path(&b0.path()[n0..d2214], b"\x01");
        let p2220 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2217);
        let mut s2218 = zp::Space::new();
        {
          let mut wz2219 = s2218.write_zipper();
          wz2219.descend_to(&p2220);
          wz2219.set_val(());
          wz2219.ascend((&p2220).len());
          wz2219.join_map_into(b1.clone());
        }
        let s2221 = r220(rt, d2214 + 1, a1, a2, a3, a4, &p2217, &mut *b0, &s2218);
        wz2212.join_map_into(s2221);
        b0.ascend_byte();
      }
    }
    let res2222 = s2211;
    rt.leave();
    res2222
}

fn r205(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2226 = b0.path().len();
    rt.enter();
    let mut s2223 = zp::Space::new();
    {
      let mut wz2224 = s2223.write_zipper();
      for h2225 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2225);
        let s2227 = r189(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2224.join_map_into(s2227);
        b0.ascend_byte();
      }
      for h2228 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2228);
        let p2229 = zp::cat_path(&b0.path()[n0..d2226], b"\x01");
        let p2232 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2229);
        let mut s2230 = zp::Space::new();
        {
          let mut wz2231 = s2230.write_zipper();
          wz2231.descend_to(&p2232);
          wz2231.set_val(());
          wz2231.ascend((&p2232).len());
          wz2231.join_map_into(b1.clone());
        }
        let s2233 = r221(rt, d2226 + 1, a1, a2, a3, a4, &p2229, &mut *b0, &s2230);
        wz2224.join_map_into(s2233);
        b0.ascend_byte();
      }
    }
    let res2234 = s2223;
    rt.leave();
    res2234
}

fn r206(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2238 = b0.path().len();
    rt.enter();
    let mut s2235 = zp::Space::new();
    {
      let mut wz2236 = s2235.write_zipper();
      for h2237 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2237);
        let s2239 = r190(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2236.join_map_into(s2239);
        b0.ascend_byte();
      }
      for h2240 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2240);
        let p2241 = zp::cat_path(&b0.path()[n0..d2238], b"\x01");
        let p2244 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2241);
        let mut s2242 = zp::Space::new();
        {
          let mut wz2243 = s2242.write_zipper();
          wz2243.descend_to(&p2244);
          wz2243.set_val(());
          wz2243.ascend((&p2244).len());
          wz2243.join_map_into(b1.clone());
        }
        let s2245 = r222(rt, d2238 + 1, a1, a2, a3, a4, &p2241, &mut *b0, &s2242);
        wz2236.join_map_into(s2245);
        b0.ascend_byte();
      }
    }
    let res2246 = s2235;
    rt.leave();
    res2246
}

fn r207(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2250 = b0.path().len();
    rt.enter();
    let mut s2247 = zp::Space::new();
    {
      let mut wz2248 = s2247.write_zipper();
      for h2249 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2249);
        let s2251 = r191(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz2248.join_map_into(s2251);
        b0.ascend_byte();
      }
      for h2252 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2252);
        let p2253 = zp::cat_path(&b0.path()[n0..d2250], b"\x01");
        let p2256 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p2253);
        let mut s2254 = zp::Space::new();
        {
          let mut wz2255 = s2254.write_zipper();
          wz2255.descend_to(&p2256);
          wz2255.set_val(());
          wz2255.ascend((&p2256).len());
          wz2255.join_map_into(b1.clone());
        }
        let s2257 = r223(rt, d2250 + 1, a1, a2, a3, a4, &p2253, &mut *b0, &s2254);
        wz2248.join_map_into(s2257);
        b0.ascend_byte();
      }
    }
    let res2258 = s2247;
    rt.leave();
    res2258
}

fn r208(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2262 = b0.path().len();
    rt.enter();
    let mut s2259 = zp::Space::new();
    {
      let mut wz2260 = s2259.write_zipper();
      for h2261 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2261);
        let s2263 = r208(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2260.join_map_into(s2263);
        b0.ascend_byte();
      }
      for h2264 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2264);
        let s2265 = r224(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2260.join_map_into(s2265);
        b0.ascend_byte();
      }
    }
    let res2266 = s2259;
    rt.leave();
    res2266
}

fn r209(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2270 = b0.path().len();
    rt.enter();
    let mut s2267 = zp::Space::new();
    {
      let mut wz2268 = s2267.write_zipper();
      for h2269 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2269);
        let s2271 = r209(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2268.join_map_into(s2271);
        b0.ascend_byte();
      }
      for h2272 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2272);
        let s2273 = r225(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2268.join_map_into(s2273);
        b0.ascend_byte();
      }
    }
    let res2274 = s2267;
    rt.leave();
    res2274
}

fn r210(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2278 = b0.path().len();
    rt.enter();
    let mut s2275 = zp::Space::new();
    {
      let mut wz2276 = s2275.write_zipper();
      for h2277 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2277);
        let s2279 = r210(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2276.join_map_into(s2279);
        b0.ascend_byte();
      }
      for h2280 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2280);
        let s2281 = r226(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2276.join_map_into(s2281);
        b0.ascend_byte();
      }
    }
    let res2282 = s2275;
    rt.leave();
    res2282
}

fn r211(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2286 = b0.path().len();
    rt.enter();
    let mut s2283 = zp::Space::new();
    {
      let mut wz2284 = s2283.write_zipper();
      for h2285 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2285);
        let s2287 = r211(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2284.join_map_into(s2287);
        b0.ascend_byte();
      }
      for h2288 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2288);
        let s2289 = r227(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2284.join_map_into(s2289);
        b0.ascend_byte();
      }
    }
    let res2290 = s2283;
    rt.leave();
    res2290
}

fn r212(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2294 = b0.path().len();
    rt.enter();
    let mut s2291 = zp::Space::new();
    {
      let mut wz2292 = s2291.write_zipper();
      for h2293 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2293);
        let s2295 = r212(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2292.join_map_into(s2295);
        b0.ascend_byte();
      }
      for h2296 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2296);
        let s2297 = r228(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2292.join_map_into(s2297);
        b0.ascend_byte();
      }
    }
    let res2298 = s2291;
    rt.leave();
    res2298
}

fn r213(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2302 = b0.path().len();
    rt.enter();
    let mut s2299 = zp::Space::new();
    {
      let mut wz2300 = s2299.write_zipper();
      for h2301 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2301);
        let s2303 = r213(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2300.join_map_into(s2303);
        b0.ascend_byte();
      }
      for h2304 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2304);
        let s2305 = r229(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2300.join_map_into(s2305);
        b0.ascend_byte();
      }
    }
    let res2306 = s2299;
    rt.leave();
    res2306
}

fn r214(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2310 = b0.path().len();
    rt.enter();
    let mut s2307 = zp::Space::new();
    {
      let mut wz2308 = s2307.write_zipper();
      for h2309 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2309);
        let s2311 = r214(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2308.join_map_into(s2311);
        b0.ascend_byte();
      }
      for h2312 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2312);
        let s2313 = r230(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2308.join_map_into(s2313);
        b0.ascend_byte();
      }
    }
    let res2314 = s2307;
    rt.leave();
    res2314
}

fn r215(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2318 = b0.path().len();
    rt.enter();
    let mut s2315 = zp::Space::new();
    {
      let mut wz2316 = s2315.write_zipper();
      for h2317 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2317);
        let s2319 = r215(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2316.join_map_into(s2319);
        b0.ascend_byte();
      }
      for h2320 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2320);
        let s2321 = r231(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2316.join_map_into(s2321);
        b0.ascend_byte();
      }
    }
    let res2322 = s2315;
    rt.leave();
    res2322
}

fn r216(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2326 = b0.path().len();
    rt.enter();
    let mut s2323 = zp::Space::new();
    {
      let mut wz2324 = s2323.write_zipper();
      for h2325 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2325);
        let s2327 = r216(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2324.join_map_into(s2327);
        b0.ascend_byte();
      }
      for h2328 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2328);
        let s2329 = r232(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2324.join_map_into(s2329);
        b0.ascend_byte();
      }
    }
    let res2330 = s2323;
    rt.leave();
    res2330
}

fn r217(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2334 = b0.path().len();
    rt.enter();
    let mut s2331 = zp::Space::new();
    {
      let mut wz2332 = s2331.write_zipper();
      for h2333 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2333);
        let s2335 = r217(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2332.join_map_into(s2335);
        b0.ascend_byte();
      }
      for h2336 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2336);
        let s2337 = r233(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2332.join_map_into(s2337);
        b0.ascend_byte();
      }
    }
    let res2338 = s2331;
    rt.leave();
    res2338
}

fn r218(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2342 = b0.path().len();
    rt.enter();
    let mut s2339 = zp::Space::new();
    {
      let mut wz2340 = s2339.write_zipper();
      for h2341 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2341);
        let s2343 = r218(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2340.join_map_into(s2343);
        b0.ascend_byte();
      }
      for h2344 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2344);
        let s2345 = r234(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2340.join_map_into(s2345);
        b0.ascend_byte();
      }
    }
    let res2346 = s2339;
    rt.leave();
    res2346
}

fn r219(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2350 = b0.path().len();
    rt.enter();
    let mut s2347 = zp::Space::new();
    {
      let mut wz2348 = s2347.write_zipper();
      for h2349 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2349);
        let s2351 = r219(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2348.join_map_into(s2351);
        b0.ascend_byte();
      }
      for h2352 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2352);
        let s2353 = r235(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2348.join_map_into(s2353);
        b0.ascend_byte();
      }
    }
    let res2354 = s2347;
    rt.leave();
    res2354
}

fn r220(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2358 = b0.path().len();
    rt.enter();
    let mut s2355 = zp::Space::new();
    {
      let mut wz2356 = s2355.write_zipper();
      for h2357 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2357);
        let s2359 = r220(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2356.join_map_into(s2359);
        b0.ascend_byte();
      }
      for h2360 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2360);
        let s2361 = r236(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2356.join_map_into(s2361);
        b0.ascend_byte();
      }
    }
    let res2362 = s2355;
    rt.leave();
    res2362
}

fn r221(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2366 = b0.path().len();
    rt.enter();
    let mut s2363 = zp::Space::new();
    {
      let mut wz2364 = s2363.write_zipper();
      for h2365 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2365);
        let s2367 = r221(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2364.join_map_into(s2367);
        b0.ascend_byte();
      }
      for h2368 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2368);
        let s2369 = r237(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2364.join_map_into(s2369);
        b0.ascend_byte();
      }
    }
    let res2370 = s2363;
    rt.leave();
    res2370
}

fn r222(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2374 = b0.path().len();
    rt.enter();
    let mut s2371 = zp::Space::new();
    {
      let mut wz2372 = s2371.write_zipper();
      for h2373 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2373);
        let s2375 = r222(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2372.join_map_into(s2375);
        b0.ascend_byte();
      }
      for h2376 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2376);
        let s2377 = r238(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2372.join_map_into(s2377);
        b0.ascend_byte();
      }
    }
    let res2378 = s2371;
    rt.leave();
    res2378
}

fn r223(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2382 = b0.path().len();
    rt.enter();
    let mut s2379 = zp::Space::new();
    {
      let mut wz2380 = s2379.write_zipper();
      for h2381 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2381);
        let s2383 = r223(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2380.join_map_into(s2383);
        b0.ascend_byte();
      }
      for h2384 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2384);
        let s2385 = r239(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2380.join_map_into(s2385);
        b0.ascend_byte();
      }
    }
    let res2386 = s2379;
    rt.leave();
    res2386
}

fn r224(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2390 = b0.path().len();
    rt.enter();
    let mut s2387 = zp::Space::new();
    {
      let mut wz2388 = s2387.write_zipper();
      for h2389 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2389);
        let s2391 = r208(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2388.join_map_into(s2391);
        b0.ascend_byte();
      }
      for h2392 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2392);
        let p2393 = zp::cat_path(&b0.path()[n0..d2390], b"\x01");
        let p2396 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2393);
        let mut s2394 = zp::Space::new();
        {
          let mut wz2395 = s2394.write_zipper();
          wz2395.descend_to(&p2396);
          wz2395.set_val(());
          wz2395.ascend((&p2396).len());
          wz2395.join_map_into(b1.clone());
        }
        let s2397 = r240(rt, d2390 + 1, a1, a2, a3, a4, a5, &p2393, &mut *b0, &s2394);
        wz2388.join_map_into(s2397);
        b0.ascend_byte();
      }
    }
    let res2398 = s2387;
    rt.leave();
    res2398
}

fn r225(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2402 = b0.path().len();
    rt.enter();
    let mut s2399 = zp::Space::new();
    {
      let mut wz2400 = s2399.write_zipper();
      for h2401 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2401);
        let s2403 = r209(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2400.join_map_into(s2403);
        b0.ascend_byte();
      }
      for h2404 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2404);
        let p2405 = zp::cat_path(&b0.path()[n0..d2402], b"\x01");
        let p2408 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2405);
        let mut s2406 = zp::Space::new();
        {
          let mut wz2407 = s2406.write_zipper();
          wz2407.descend_to(&p2408);
          wz2407.set_val(());
          wz2407.ascend((&p2408).len());
          wz2407.join_map_into(b1.clone());
        }
        let s2409 = r241(rt, d2402 + 1, a1, a2, a3, a4, a5, &p2405, &mut *b0, &s2406);
        wz2400.join_map_into(s2409);
        b0.ascend_byte();
      }
    }
    let res2410 = s2399;
    rt.leave();
    res2410
}

fn r226(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2414 = b0.path().len();
    rt.enter();
    let mut s2411 = zp::Space::new();
    {
      let mut wz2412 = s2411.write_zipper();
      for h2413 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2413);
        let s2415 = r210(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2412.join_map_into(s2415);
        b0.ascend_byte();
      }
      for h2416 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2416);
        let p2417 = zp::cat_path(&b0.path()[n0..d2414], b"\x01");
        let p2420 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2417);
        let mut s2418 = zp::Space::new();
        {
          let mut wz2419 = s2418.write_zipper();
          wz2419.descend_to(&p2420);
          wz2419.set_val(());
          wz2419.ascend((&p2420).len());
          wz2419.join_map_into(b1.clone());
        }
        let s2421 = r242(rt, d2414 + 1, a1, a2, a3, a4, a5, &p2417, &mut *b0, &s2418);
        wz2412.join_map_into(s2421);
        b0.ascend_byte();
      }
    }
    let res2422 = s2411;
    rt.leave();
    res2422
}

fn r227(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2426 = b0.path().len();
    rt.enter();
    let mut s2423 = zp::Space::new();
    {
      let mut wz2424 = s2423.write_zipper();
      for h2425 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2425);
        let s2427 = r211(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2424.join_map_into(s2427);
        b0.ascend_byte();
      }
      for h2428 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2428);
        let p2429 = zp::cat_path(&b0.path()[n0..d2426], b"\x01");
        let p2432 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2429);
        let mut s2430 = zp::Space::new();
        {
          let mut wz2431 = s2430.write_zipper();
          wz2431.descend_to(&p2432);
          wz2431.set_val(());
          wz2431.ascend((&p2432).len());
          wz2431.join_map_into(b1.clone());
        }
        let s2433 = r243(rt, d2426 + 1, a1, a2, a3, a4, a5, &p2429, &mut *b0, &s2430);
        wz2424.join_map_into(s2433);
        b0.ascend_byte();
      }
    }
    let res2434 = s2423;
    rt.leave();
    res2434
}

fn r228(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2438 = b0.path().len();
    rt.enter();
    let mut s2435 = zp::Space::new();
    {
      let mut wz2436 = s2435.write_zipper();
      for h2437 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2437);
        let s2439 = r212(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2436.join_map_into(s2439);
        b0.ascend_byte();
      }
      for h2440 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2440);
        let p2441 = zp::cat_path(&b0.path()[n0..d2438], b"\x01");
        let p2444 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2441);
        let mut s2442 = zp::Space::new();
        {
          let mut wz2443 = s2442.write_zipper();
          wz2443.descend_to(&p2444);
          wz2443.set_val(());
          wz2443.ascend((&p2444).len());
          wz2443.join_map_into(b1.clone());
        }
        let s2445 = r244(rt, d2438 + 1, a1, a2, a3, a4, a5, &p2441, &mut *b0, &s2442);
        wz2436.join_map_into(s2445);
        b0.ascend_byte();
      }
    }
    let res2446 = s2435;
    rt.leave();
    res2446
}

fn r229(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2450 = b0.path().len();
    rt.enter();
    let mut s2447 = zp::Space::new();
    {
      let mut wz2448 = s2447.write_zipper();
      for h2449 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2449);
        let s2451 = r213(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2448.join_map_into(s2451);
        b0.ascend_byte();
      }
      for h2452 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2452);
        let p2453 = zp::cat_path(&b0.path()[n0..d2450], b"\x01");
        let p2456 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2453);
        let mut s2454 = zp::Space::new();
        {
          let mut wz2455 = s2454.write_zipper();
          wz2455.descend_to(&p2456);
          wz2455.set_val(());
          wz2455.ascend((&p2456).len());
          wz2455.join_map_into(b1.clone());
        }
        let s2457 = r245(rt, d2450 + 1, a1, a2, a3, a4, a5, &p2453, &mut *b0, &s2454);
        wz2448.join_map_into(s2457);
        b0.ascend_byte();
      }
    }
    let res2458 = s2447;
    rt.leave();
    res2458
}

fn r230(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2462 = b0.path().len();
    rt.enter();
    let mut s2459 = zp::Space::new();
    {
      let mut wz2460 = s2459.write_zipper();
      for h2461 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2461);
        let s2463 = r214(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2460.join_map_into(s2463);
        b0.ascend_byte();
      }
      for h2464 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2464);
        let p2465 = zp::cat_path(&b0.path()[n0..d2462], b"\x01");
        let p2468 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2465);
        let mut s2466 = zp::Space::new();
        {
          let mut wz2467 = s2466.write_zipper();
          wz2467.descend_to(&p2468);
          wz2467.set_val(());
          wz2467.ascend((&p2468).len());
          wz2467.join_map_into(b1.clone());
        }
        let s2469 = r246(rt, d2462 + 1, a1, a2, a3, a4, a5, &p2465, &mut *b0, &s2466);
        wz2460.join_map_into(s2469);
        b0.ascend_byte();
      }
    }
    let res2470 = s2459;
    rt.leave();
    res2470
}

fn r231(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2474 = b0.path().len();
    rt.enter();
    let mut s2471 = zp::Space::new();
    {
      let mut wz2472 = s2471.write_zipper();
      for h2473 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2473);
        let s2475 = r215(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2472.join_map_into(s2475);
        b0.ascend_byte();
      }
      for h2476 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2476);
        let p2477 = zp::cat_path(&b0.path()[n0..d2474], b"\x01");
        let p2480 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2477);
        let mut s2478 = zp::Space::new();
        {
          let mut wz2479 = s2478.write_zipper();
          wz2479.descend_to(&p2480);
          wz2479.set_val(());
          wz2479.ascend((&p2480).len());
          wz2479.join_map_into(b1.clone());
        }
        let s2481 = r247(rt, d2474 + 1, a1, a2, a3, a4, a5, &p2477, &mut *b0, &s2478);
        wz2472.join_map_into(s2481);
        b0.ascend_byte();
      }
    }
    let res2482 = s2471;
    rt.leave();
    res2482
}

fn r232(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2486 = b0.path().len();
    rt.enter();
    let mut s2483 = zp::Space::new();
    {
      let mut wz2484 = s2483.write_zipper();
      for h2485 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2485);
        let s2487 = r216(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2484.join_map_into(s2487);
        b0.ascend_byte();
      }
      for h2488 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2488);
        let p2489 = zp::cat_path(&b0.path()[n0..d2486], b"\x01");
        let p2492 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2489);
        let mut s2490 = zp::Space::new();
        {
          let mut wz2491 = s2490.write_zipper();
          wz2491.descend_to(&p2492);
          wz2491.set_val(());
          wz2491.ascend((&p2492).len());
          wz2491.join_map_into(b1.clone());
        }
        let s2493 = r248(rt, d2486 + 1, a1, a2, a3, a4, a5, &p2489, &mut *b0, &s2490);
        wz2484.join_map_into(s2493);
        b0.ascend_byte();
      }
    }
    let res2494 = s2483;
    rt.leave();
    res2494
}

fn r233(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2498 = b0.path().len();
    rt.enter();
    let mut s2495 = zp::Space::new();
    {
      let mut wz2496 = s2495.write_zipper();
      for h2497 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2497);
        let s2499 = r217(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2496.join_map_into(s2499);
        b0.ascend_byte();
      }
      for h2500 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2500);
        let p2501 = zp::cat_path(&b0.path()[n0..d2498], b"\x01");
        let p2504 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2501);
        let mut s2502 = zp::Space::new();
        {
          let mut wz2503 = s2502.write_zipper();
          wz2503.descend_to(&p2504);
          wz2503.set_val(());
          wz2503.ascend((&p2504).len());
          wz2503.join_map_into(b1.clone());
        }
        let s2505 = r249(rt, d2498 + 1, a1, a2, a3, a4, a5, &p2501, &mut *b0, &s2502);
        wz2496.join_map_into(s2505);
        b0.ascend_byte();
      }
    }
    let res2506 = s2495;
    rt.leave();
    res2506
}

fn r234(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2510 = b0.path().len();
    rt.enter();
    let mut s2507 = zp::Space::new();
    {
      let mut wz2508 = s2507.write_zipper();
      for h2509 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2509);
        let s2511 = r218(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2508.join_map_into(s2511);
        b0.ascend_byte();
      }
      for h2512 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2512);
        let p2513 = zp::cat_path(&b0.path()[n0..d2510], b"\x01");
        let p2516 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2513);
        let mut s2514 = zp::Space::new();
        {
          let mut wz2515 = s2514.write_zipper();
          wz2515.descend_to(&p2516);
          wz2515.set_val(());
          wz2515.ascend((&p2516).len());
          wz2515.join_map_into(b1.clone());
        }
        let s2517 = r250(rt, d2510 + 1, a1, a2, a3, a4, a5, &p2513, &mut *b0, &s2514);
        wz2508.join_map_into(s2517);
        b0.ascend_byte();
      }
    }
    let res2518 = s2507;
    rt.leave();
    res2518
}

fn r235(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2522 = b0.path().len();
    rt.enter();
    let mut s2519 = zp::Space::new();
    {
      let mut wz2520 = s2519.write_zipper();
      for h2521 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2521);
        let s2523 = r219(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2520.join_map_into(s2523);
        b0.ascend_byte();
      }
      for h2524 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2524);
        let p2525 = zp::cat_path(&b0.path()[n0..d2522], b"\x01");
        let p2528 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2525);
        let mut s2526 = zp::Space::new();
        {
          let mut wz2527 = s2526.write_zipper();
          wz2527.descend_to(&p2528);
          wz2527.set_val(());
          wz2527.ascend((&p2528).len());
          wz2527.join_map_into(b1.clone());
        }
        let s2529 = r251(rt, d2522 + 1, a1, a2, a3, a4, a5, &p2525, &mut *b0, &s2526);
        wz2520.join_map_into(s2529);
        b0.ascend_byte();
      }
    }
    let res2530 = s2519;
    rt.leave();
    res2530
}

fn r236(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2534 = b0.path().len();
    rt.enter();
    let mut s2531 = zp::Space::new();
    {
      let mut wz2532 = s2531.write_zipper();
      for h2533 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2533);
        let s2535 = r220(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2532.join_map_into(s2535);
        b0.ascend_byte();
      }
      for h2536 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2536);
        let p2537 = zp::cat_path(&b0.path()[n0..d2534], b"\x01");
        let p2540 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2537);
        let mut s2538 = zp::Space::new();
        {
          let mut wz2539 = s2538.write_zipper();
          wz2539.descend_to(&p2540);
          wz2539.set_val(());
          wz2539.ascend((&p2540).len());
          wz2539.join_map_into(b1.clone());
        }
        let s2541 = r252(rt, d2534 + 1, a1, a2, a3, a4, a5, &p2537, &mut *b0, &s2538);
        wz2532.join_map_into(s2541);
        b0.ascend_byte();
      }
    }
    let res2542 = s2531;
    rt.leave();
    res2542
}

fn r237(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2546 = b0.path().len();
    rt.enter();
    let mut s2543 = zp::Space::new();
    {
      let mut wz2544 = s2543.write_zipper();
      for h2545 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2545);
        let s2547 = r221(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2544.join_map_into(s2547);
        b0.ascend_byte();
      }
      for h2548 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2548);
        let p2549 = zp::cat_path(&b0.path()[n0..d2546], b"\x01");
        let p2552 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2549);
        let mut s2550 = zp::Space::new();
        {
          let mut wz2551 = s2550.write_zipper();
          wz2551.descend_to(&p2552);
          wz2551.set_val(());
          wz2551.ascend((&p2552).len());
          wz2551.join_map_into(b1.clone());
        }
        let s2553 = r253(rt, d2546 + 1, a1, a2, a3, a4, a5, &p2549, &mut *b0, &s2550);
        wz2544.join_map_into(s2553);
        b0.ascend_byte();
      }
    }
    let res2554 = s2543;
    rt.leave();
    res2554
}

fn r238(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2558 = b0.path().len();
    rt.enter();
    let mut s2555 = zp::Space::new();
    {
      let mut wz2556 = s2555.write_zipper();
      for h2557 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2557);
        let s2559 = r222(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2556.join_map_into(s2559);
        b0.ascend_byte();
      }
      for h2560 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2560);
        let p2561 = zp::cat_path(&b0.path()[n0..d2558], b"\x01");
        let p2564 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2561);
        let mut s2562 = zp::Space::new();
        {
          let mut wz2563 = s2562.write_zipper();
          wz2563.descend_to(&p2564);
          wz2563.set_val(());
          wz2563.ascend((&p2564).len());
          wz2563.join_map_into(b1.clone());
        }
        let s2565 = r254(rt, d2558 + 1, a1, a2, a3, a4, a5, &p2561, &mut *b0, &s2562);
        wz2556.join_map_into(s2565);
        b0.ascend_byte();
      }
    }
    let res2566 = s2555;
    rt.leave();
    res2566
}

fn r239(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2570 = b0.path().len();
    rt.enter();
    let mut s2567 = zp::Space::new();
    {
      let mut wz2568 = s2567.write_zipper();
      for h2569 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2569);
        let s2571 = r223(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz2568.join_map_into(s2571);
        b0.ascend_byte();
      }
      for h2572 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2572);
        let p2573 = zp::cat_path(&b0.path()[n0..d2570], b"\x01");
        let p2576 = zp::cat_path(b"\x01\x00\x01\x00\x00\x00\x01\x01", &p2573);
        let mut s2574 = zp::Space::new();
        {
          let mut wz2575 = s2574.write_zipper();
          wz2575.descend_to(&p2576);
          wz2575.set_val(());
          wz2575.ascend((&p2576).len());
          wz2575.join_map_into(b1.clone());
        }
        let s2577 = r255(rt, d2570 + 1, a1, a2, a3, a4, a5, &p2573, &mut *b0, &s2574);
        wz2568.join_map_into(s2577);
        b0.ascend_byte();
      }
    }
    let res2578 = s2567;
    rt.leave();
    res2578
}

fn r240(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2582 = b0.path().len();
    rt.enter();
    let mut s2579 = zp::Space::new();
    {
      let mut wz2580 = s2579.write_zipper();
      for h2581 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2581);
        let s2583 = r240(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2580.join_map_into(s2583);
        b0.ascend_byte();
      }
      for h2584 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2584);
        let s2585 = r256(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2580.join_map_into(s2585);
        b0.ascend_byte();
      }
    }
    let res2586 = s2579;
    rt.leave();
    res2586
}

fn r241(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2590 = b0.path().len();
    rt.enter();
    let mut s2587 = zp::Space::new();
    {
      let mut wz2588 = s2587.write_zipper();
      for h2589 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2589);
        let s2591 = r241(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2588.join_map_into(s2591);
        b0.ascend_byte();
      }
      for h2592 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2592);
        let s2593 = r257(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2588.join_map_into(s2593);
        b0.ascend_byte();
      }
    }
    let res2594 = s2587;
    rt.leave();
    res2594
}

fn r242(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2598 = b0.path().len();
    rt.enter();
    let mut s2595 = zp::Space::new();
    {
      let mut wz2596 = s2595.write_zipper();
      for h2597 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2597);
        let s2599 = r242(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2596.join_map_into(s2599);
        b0.ascend_byte();
      }
      for h2600 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2600);
        let s2601 = r258(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2596.join_map_into(s2601);
        b0.ascend_byte();
      }
    }
    let res2602 = s2595;
    rt.leave();
    res2602
}

fn r243(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2606 = b0.path().len();
    rt.enter();
    let mut s2603 = zp::Space::new();
    {
      let mut wz2604 = s2603.write_zipper();
      for h2605 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2605);
        let s2607 = r243(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2604.join_map_into(s2607);
        b0.ascend_byte();
      }
      for h2608 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2608);
        let s2609 = r259(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2604.join_map_into(s2609);
        b0.ascend_byte();
      }
    }
    let res2610 = s2603;
    rt.leave();
    res2610
}

fn r244(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2614 = b0.path().len();
    rt.enter();
    let mut s2611 = zp::Space::new();
    {
      let mut wz2612 = s2611.write_zipper();
      for h2613 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2613);
        let s2615 = r244(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2612.join_map_into(s2615);
        b0.ascend_byte();
      }
      for h2616 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2616);
        let s2617 = r260(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2612.join_map_into(s2617);
        b0.ascend_byte();
      }
    }
    let res2618 = s2611;
    rt.leave();
    res2618
}

fn r245(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2622 = b0.path().len();
    rt.enter();
    let mut s2619 = zp::Space::new();
    {
      let mut wz2620 = s2619.write_zipper();
      for h2621 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2621);
        let s2623 = r245(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2620.join_map_into(s2623);
        b0.ascend_byte();
      }
      for h2624 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2624);
        let s2625 = r261(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2620.join_map_into(s2625);
        b0.ascend_byte();
      }
    }
    let res2626 = s2619;
    rt.leave();
    res2626
}

fn r246(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2630 = b0.path().len();
    rt.enter();
    let mut s2627 = zp::Space::new();
    {
      let mut wz2628 = s2627.write_zipper();
      for h2629 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2629);
        let s2631 = r246(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2628.join_map_into(s2631);
        b0.ascend_byte();
      }
      for h2632 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2632);
        let s2633 = r262(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2628.join_map_into(s2633);
        b0.ascend_byte();
      }
    }
    let res2634 = s2627;
    rt.leave();
    res2634
}

fn r247(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2638 = b0.path().len();
    rt.enter();
    let mut s2635 = zp::Space::new();
    {
      let mut wz2636 = s2635.write_zipper();
      for h2637 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2637);
        let s2639 = r247(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2636.join_map_into(s2639);
        b0.ascend_byte();
      }
      for h2640 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2640);
        let s2641 = r263(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2636.join_map_into(s2641);
        b0.ascend_byte();
      }
    }
    let res2642 = s2635;
    rt.leave();
    res2642
}

fn r248(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2646 = b0.path().len();
    rt.enter();
    let mut s2643 = zp::Space::new();
    {
      let mut wz2644 = s2643.write_zipper();
      for h2645 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2645);
        let s2647 = r248(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2644.join_map_into(s2647);
        b0.ascend_byte();
      }
      for h2648 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2648);
        let s2649 = r264(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2644.join_map_into(s2649);
        b0.ascend_byte();
      }
    }
    let res2650 = s2643;
    rt.leave();
    res2650
}

fn r249(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2654 = b0.path().len();
    rt.enter();
    let mut s2651 = zp::Space::new();
    {
      let mut wz2652 = s2651.write_zipper();
      for h2653 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2653);
        let s2655 = r249(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2652.join_map_into(s2655);
        b0.ascend_byte();
      }
      for h2656 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2656);
        let s2657 = r265(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2652.join_map_into(s2657);
        b0.ascend_byte();
      }
    }
    let res2658 = s2651;
    rt.leave();
    res2658
}

fn r250(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2662 = b0.path().len();
    rt.enter();
    let mut s2659 = zp::Space::new();
    {
      let mut wz2660 = s2659.write_zipper();
      for h2661 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2661);
        let s2663 = r250(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2660.join_map_into(s2663);
        b0.ascend_byte();
      }
      for h2664 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2664);
        let s2665 = r266(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2660.join_map_into(s2665);
        b0.ascend_byte();
      }
    }
    let res2666 = s2659;
    rt.leave();
    res2666
}

fn r251(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2670 = b0.path().len();
    rt.enter();
    let mut s2667 = zp::Space::new();
    {
      let mut wz2668 = s2667.write_zipper();
      for h2669 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2669);
        let s2671 = r251(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2668.join_map_into(s2671);
        b0.ascend_byte();
      }
      for h2672 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2672);
        let s2673 = r267(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2668.join_map_into(s2673);
        b0.ascend_byte();
      }
    }
    let res2674 = s2667;
    rt.leave();
    res2674
}

fn r252(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2678 = b0.path().len();
    rt.enter();
    let mut s2675 = zp::Space::new();
    {
      let mut wz2676 = s2675.write_zipper();
      for h2677 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2677);
        let s2679 = r252(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2676.join_map_into(s2679);
        b0.ascend_byte();
      }
      for h2680 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2680);
        let s2681 = r268(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2676.join_map_into(s2681);
        b0.ascend_byte();
      }
    }
    let res2682 = s2675;
    rt.leave();
    res2682
}

fn r253(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2686 = b0.path().len();
    rt.enter();
    let mut s2683 = zp::Space::new();
    {
      let mut wz2684 = s2683.write_zipper();
      for h2685 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2685);
        let s2687 = r253(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2684.join_map_into(s2687);
        b0.ascend_byte();
      }
      for h2688 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2688);
        let s2689 = r269(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2684.join_map_into(s2689);
        b0.ascend_byte();
      }
    }
    let res2690 = s2683;
    rt.leave();
    res2690
}

fn r254(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2694 = b0.path().len();
    rt.enter();
    let mut s2691 = zp::Space::new();
    {
      let mut wz2692 = s2691.write_zipper();
      for h2693 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2693);
        let s2695 = r254(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2692.join_map_into(s2695);
        b0.ascend_byte();
      }
      for h2696 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2696);
        let s2697 = r270(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2692.join_map_into(s2697);
        b0.ascend_byte();
      }
    }
    let res2698 = s2691;
    rt.leave();
    res2698
}

fn r255(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2702 = b0.path().len();
    rt.enter();
    let mut s2699 = zp::Space::new();
    {
      let mut wz2700 = s2699.write_zipper();
      for h2701 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2701);
        let s2703 = r255(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2700.join_map_into(s2703);
        b0.ascend_byte();
      }
      for h2704 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2704);
        let s2705 = r271(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2700.join_map_into(s2705);
        b0.ascend_byte();
      }
    }
    let res2706 = s2699;
    rt.leave();
    res2706
}

fn r256(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2710 = b0.path().len();
    rt.enter();
    let mut s2707 = zp::Space::new();
    {
      let mut wz2708 = s2707.write_zipper();
      for h2709 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2709);
        let s2711 = r240(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2708.join_map_into(s2711);
        b0.ascend_byte();
      }
      for h2712 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2712);
        let p2713 = zp::cat_path(&b0.path()[n0..d2710], b"\x01");
        let p2716 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p2713);
        let mut s2714 = zp::Space::new();
        {
          let mut wz2715 = s2714.write_zipper();
          wz2715.descend_to(&p2716);
          wz2715.set_val(());
          wz2715.ascend((&p2716).len());
          wz2715.join_map_into(b1.clone());
        }
        let s2717 = r272(rt, d2710 + 1, a1, a2, a3, a4, a5, a6, &p2713, &mut *b0, &s2714);
        wz2708.join_map_into(s2717);
        b0.ascend_byte();
      }
    }
    let res2718 = s2707;
    rt.leave();
    res2718
}

fn r257(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2722 = b0.path().len();
    rt.enter();
    let mut s2719 = zp::Space::new();
    {
      let mut wz2720 = s2719.write_zipper();
      for h2721 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2721);
        let s2723 = r241(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2720.join_map_into(s2723);
        b0.ascend_byte();
      }
      for h2724 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2724);
        let p2725 = zp::cat_path(&b0.path()[n0..d2722], b"\x01");
        let p2728 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p2725);
        let mut s2726 = zp::Space::new();
        {
          let mut wz2727 = s2726.write_zipper();
          wz2727.descend_to(&p2728);
          wz2727.set_val(());
          wz2727.ascend((&p2728).len());
          wz2727.join_map_into(b1.clone());
        }
        let s2729 = r273(rt, d2722 + 1, a1, a2, a3, a4, a5, a6, &p2725, &mut *b0, &s2726);
        wz2720.join_map_into(s2729);
        b0.ascend_byte();
      }
    }
    let res2730 = s2719;
    rt.leave();
    res2730
}

fn r258(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2734 = b0.path().len();
    rt.enter();
    let mut s2731 = zp::Space::new();
    {
      let mut wz2732 = s2731.write_zipper();
      for h2733 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2733);
        let s2735 = r242(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2732.join_map_into(s2735);
        b0.ascend_byte();
      }
      for h2736 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2736);
        let p2737 = zp::cat_path(&b0.path()[n0..d2734], b"\x01");
        let p2740 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p2737);
        let mut s2738 = zp::Space::new();
        {
          let mut wz2739 = s2738.write_zipper();
          wz2739.descend_to(&p2740);
          wz2739.set_val(());
          wz2739.ascend((&p2740).len());
          wz2739.join_map_into(b1.clone());
        }
        let s2741 = r274(rt, d2734 + 1, a1, a2, a3, a4, a5, a6, &p2737, &mut *b0, &s2738);
        wz2732.join_map_into(s2741);
        b0.ascend_byte();
      }
    }
    let res2742 = s2731;
    rt.leave();
    res2742
}

fn r259(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2746 = b0.path().len();
    rt.enter();
    let mut s2743 = zp::Space::new();
    {
      let mut wz2744 = s2743.write_zipper();
      for h2745 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2745);
        let s2747 = r243(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2744.join_map_into(s2747);
        b0.ascend_byte();
      }
      for h2748 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2748);
        let p2749 = zp::cat_path(&b0.path()[n0..d2746], b"\x01");
        let p2752 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p2749);
        let mut s2750 = zp::Space::new();
        {
          let mut wz2751 = s2750.write_zipper();
          wz2751.descend_to(&p2752);
          wz2751.set_val(());
          wz2751.ascend((&p2752).len());
          wz2751.join_map_into(b1.clone());
        }
        let s2753 = r275(rt, d2746 + 1, a1, a2, a3, a4, a5, a6, &p2749, &mut *b0, &s2750);
        wz2744.join_map_into(s2753);
        b0.ascend_byte();
      }
    }
    let res2754 = s2743;
    rt.leave();
    res2754
}

fn r260(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2758 = b0.path().len();
    rt.enter();
    let mut s2755 = zp::Space::new();
    {
      let mut wz2756 = s2755.write_zipper();
      for h2757 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2757);
        let s2759 = r244(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2756.join_map_into(s2759);
        b0.ascend_byte();
      }
      for h2760 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2760);
        let p2761 = zp::cat_path(&b0.path()[n0..d2758], b"\x01");
        let p2764 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p2761);
        let mut s2762 = zp::Space::new();
        {
          let mut wz2763 = s2762.write_zipper();
          wz2763.descend_to(&p2764);
          wz2763.set_val(());
          wz2763.ascend((&p2764).len());
          wz2763.join_map_into(b1.clone());
        }
        let s2765 = r276(rt, d2758 + 1, a1, a2, a3, a4, a5, a6, &p2761, &mut *b0, &s2762);
        wz2756.join_map_into(s2765);
        b0.ascend_byte();
      }
    }
    let res2766 = s2755;
    rt.leave();
    res2766
}

fn r261(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2770 = b0.path().len();
    rt.enter();
    let mut s2767 = zp::Space::new();
    {
      let mut wz2768 = s2767.write_zipper();
      for h2769 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2769);
        let s2771 = r245(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2768.join_map_into(s2771);
        b0.ascend_byte();
      }
      for h2772 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2772);
        let p2773 = zp::cat_path(&b0.path()[n0..d2770], b"\x01");
        let p2776 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p2773);
        let mut s2774 = zp::Space::new();
        {
          let mut wz2775 = s2774.write_zipper();
          wz2775.descend_to(&p2776);
          wz2775.set_val(());
          wz2775.ascend((&p2776).len());
          wz2775.join_map_into(b1.clone());
        }
        let s2777 = r277(rt, d2770 + 1, a1, a2, a3, a4, a5, a6, &p2773, &mut *b0, &s2774);
        wz2768.join_map_into(s2777);
        b0.ascend_byte();
      }
    }
    let res2778 = s2767;
    rt.leave();
    res2778
}

fn r262(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2782 = b0.path().len();
    rt.enter();
    let mut s2779 = zp::Space::new();
    {
      let mut wz2780 = s2779.write_zipper();
      for h2781 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2781);
        let s2783 = r246(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2780.join_map_into(s2783);
        b0.ascend_byte();
      }
      for h2784 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2784);
        let p2785 = zp::cat_path(&b0.path()[n0..d2782], b"\x01");
        let p2788 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p2785);
        let mut s2786 = zp::Space::new();
        {
          let mut wz2787 = s2786.write_zipper();
          wz2787.descend_to(&p2788);
          wz2787.set_val(());
          wz2787.ascend((&p2788).len());
          wz2787.join_map_into(b1.clone());
        }
        let s2789 = r278(rt, d2782 + 1, a1, a2, a3, a4, a5, a6, &p2785, &mut *b0, &s2786);
        wz2780.join_map_into(s2789);
        b0.ascend_byte();
      }
    }
    let res2790 = s2779;
    rt.leave();
    res2790
}

fn r263(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2794 = b0.path().len();
    rt.enter();
    let mut s2791 = zp::Space::new();
    {
      let mut wz2792 = s2791.write_zipper();
      for h2793 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2793);
        let s2795 = r247(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2792.join_map_into(s2795);
        b0.ascend_byte();
      }
      for h2796 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2796);
        let p2797 = zp::cat_path(&b0.path()[n0..d2794], b"\x01");
        let p2800 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2797);
        let mut s2798 = zp::Space::new();
        {
          let mut wz2799 = s2798.write_zipper();
          wz2799.descend_to(&p2800);
          wz2799.set_val(());
          wz2799.ascend((&p2800).len());
          wz2799.join_map_into(b1.clone());
        }
        let s2801 = r279(rt, d2794 + 1, a1, a2, a3, a4, a5, a6, &p2797, &mut *b0, &s2798);
        wz2792.join_map_into(s2801);
        b0.ascend_byte();
      }
    }
    let res2802 = s2791;
    rt.leave();
    res2802
}

fn r264(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2806 = b0.path().len();
    rt.enter();
    let mut s2803 = zp::Space::new();
    {
      let mut wz2804 = s2803.write_zipper();
      for h2805 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2805);
        let s2807 = r248(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2804.join_map_into(s2807);
        b0.ascend_byte();
      }
      for h2808 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2808);
        let p2809 = zp::cat_path(&b0.path()[n0..d2806], b"\x01");
        let p2812 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2809);
        let mut s2810 = zp::Space::new();
        {
          let mut wz2811 = s2810.write_zipper();
          wz2811.descend_to(&p2812);
          wz2811.set_val(());
          wz2811.ascend((&p2812).len());
          wz2811.join_map_into(b1.clone());
        }
        let s2813 = r280(rt, d2806 + 1, a1, a2, a3, a4, a5, a6, &p2809, &mut *b0, &s2810);
        wz2804.join_map_into(s2813);
        b0.ascend_byte();
      }
    }
    let res2814 = s2803;
    rt.leave();
    res2814
}

fn r265(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2818 = b0.path().len();
    rt.enter();
    let mut s2815 = zp::Space::new();
    {
      let mut wz2816 = s2815.write_zipper();
      for h2817 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2817);
        let s2819 = r249(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2816.join_map_into(s2819);
        b0.ascend_byte();
      }
      for h2820 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2820);
        let p2821 = zp::cat_path(&b0.path()[n0..d2818], b"\x01");
        let p2824 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2821);
        let mut s2822 = zp::Space::new();
        {
          let mut wz2823 = s2822.write_zipper();
          wz2823.descend_to(&p2824);
          wz2823.set_val(());
          wz2823.ascend((&p2824).len());
          wz2823.join_map_into(b1.clone());
        }
        let s2825 = r281(rt, d2818 + 1, a1, a2, a3, a4, a5, a6, &p2821, &mut *b0, &s2822);
        wz2816.join_map_into(s2825);
        b0.ascend_byte();
      }
    }
    let res2826 = s2815;
    rt.leave();
    res2826
}

fn r266(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2830 = b0.path().len();
    rt.enter();
    let mut s2827 = zp::Space::new();
    {
      let mut wz2828 = s2827.write_zipper();
      for h2829 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2829);
        let s2831 = r250(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2828.join_map_into(s2831);
        b0.ascend_byte();
      }
      for h2832 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2832);
        let p2833 = zp::cat_path(&b0.path()[n0..d2830], b"\x01");
        let p2836 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2833);
        let mut s2834 = zp::Space::new();
        {
          let mut wz2835 = s2834.write_zipper();
          wz2835.descend_to(&p2836);
          wz2835.set_val(());
          wz2835.ascend((&p2836).len());
          wz2835.join_map_into(b1.clone());
        }
        let s2837 = r282(rt, d2830 + 1, a1, a2, a3, a4, a5, a6, &p2833, &mut *b0, &s2834);
        wz2828.join_map_into(s2837);
        b0.ascend_byte();
      }
    }
    let res2838 = s2827;
    rt.leave();
    res2838
}

fn r267(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2842 = b0.path().len();
    rt.enter();
    let mut s2839 = zp::Space::new();
    {
      let mut wz2840 = s2839.write_zipper();
      for h2841 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2841);
        let s2843 = r251(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2840.join_map_into(s2843);
        b0.ascend_byte();
      }
      for h2844 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2844);
        let p2845 = zp::cat_path(&b0.path()[n0..d2842], b"\x01");
        let p2848 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2845);
        let mut s2846 = zp::Space::new();
        {
          let mut wz2847 = s2846.write_zipper();
          wz2847.descend_to(&p2848);
          wz2847.set_val(());
          wz2847.ascend((&p2848).len());
          wz2847.join_map_into(b1.clone());
        }
        let s2849 = r283(rt, d2842 + 1, a1, a2, a3, a4, a5, a6, &p2845, &mut *b0, &s2846);
        wz2840.join_map_into(s2849);
        b0.ascend_byte();
      }
    }
    let res2850 = s2839;
    rt.leave();
    res2850
}

fn r268(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2854 = b0.path().len();
    rt.enter();
    let mut s2851 = zp::Space::new();
    {
      let mut wz2852 = s2851.write_zipper();
      for h2853 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2853);
        let s2855 = r252(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2852.join_map_into(s2855);
        b0.ascend_byte();
      }
      for h2856 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2856);
        let p2857 = zp::cat_path(&b0.path()[n0..d2854], b"\x01");
        let p2860 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2857);
        let mut s2858 = zp::Space::new();
        {
          let mut wz2859 = s2858.write_zipper();
          wz2859.descend_to(&p2860);
          wz2859.set_val(());
          wz2859.ascend((&p2860).len());
          wz2859.join_map_into(b1.clone());
        }
        let s2861 = r284(rt, d2854 + 1, a1, a2, a3, a4, a5, a6, &p2857, &mut *b0, &s2858);
        wz2852.join_map_into(s2861);
        b0.ascend_byte();
      }
    }
    let res2862 = s2851;
    rt.leave();
    res2862
}

fn r269(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2866 = b0.path().len();
    rt.enter();
    let mut s2863 = zp::Space::new();
    {
      let mut wz2864 = s2863.write_zipper();
      for h2865 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2865);
        let s2867 = r253(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2864.join_map_into(s2867);
        b0.ascend_byte();
      }
      for h2868 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2868);
        let p2869 = zp::cat_path(&b0.path()[n0..d2866], b"\x01");
        let p2872 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2869);
        let mut s2870 = zp::Space::new();
        {
          let mut wz2871 = s2870.write_zipper();
          wz2871.descend_to(&p2872);
          wz2871.set_val(());
          wz2871.ascend((&p2872).len());
          wz2871.join_map_into(b1.clone());
        }
        let s2873 = r285(rt, d2866 + 1, a1, a2, a3, a4, a5, a6, &p2869, &mut *b0, &s2870);
        wz2864.join_map_into(s2873);
        b0.ascend_byte();
      }
    }
    let res2874 = s2863;
    rt.leave();
    res2874
}

fn r270(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2878 = b0.path().len();
    rt.enter();
    let mut s2875 = zp::Space::new();
    {
      let mut wz2876 = s2875.write_zipper();
      for h2877 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2877);
        let s2879 = r254(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2876.join_map_into(s2879);
        b0.ascend_byte();
      }
      for h2880 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2880);
        let p2881 = zp::cat_path(&b0.path()[n0..d2878], b"\x01");
        let p2884 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2881);
        let mut s2882 = zp::Space::new();
        {
          let mut wz2883 = s2882.write_zipper();
          wz2883.descend_to(&p2884);
          wz2883.set_val(());
          wz2883.ascend((&p2884).len());
          wz2883.join_map_into(b1.clone());
        }
        let s2885 = r286(rt, d2878 + 1, a1, a2, a3, a4, a5, a6, &p2881, &mut *b0, &s2882);
        wz2876.join_map_into(s2885);
        b0.ascend_byte();
      }
    }
    let res2886 = s2875;
    rt.leave();
    res2886
}

fn r271(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2890 = b0.path().len();
    rt.enter();
    let mut s2887 = zp::Space::new();
    {
      let mut wz2888 = s2887.write_zipper();
      for h2889 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2889);
        let s2891 = r255(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz2888.join_map_into(s2891);
        b0.ascend_byte();
      }
      for h2892 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2892);
        let p2893 = zp::cat_path(&b0.path()[n0..d2890], b"\x01");
        let p2896 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", &p2893);
        let mut s2894 = zp::Space::new();
        {
          let mut wz2895 = s2894.write_zipper();
          wz2895.descend_to(&p2896);
          wz2895.set_val(());
          wz2895.ascend((&p2896).len());
          wz2895.join_map_into(b1.clone());
        }
        let s2897 = r287(rt, d2890 + 1, a1, a2, a3, a4, a5, a6, &p2893, &mut *b0, &s2894);
        wz2888.join_map_into(s2897);
        b0.ascend_byte();
      }
    }
    let res2898 = s2887;
    rt.leave();
    res2898
}

fn r272(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2902 = b0.path().len();
    rt.enter();
    let mut s2899 = zp::Space::new();
    {
      let mut wz2900 = s2899.write_zipper();
      for h2901 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2901);
        let s2903 = r272(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2900.join_map_into(s2903);
        b0.ascend_byte();
      }
      for h2904 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2904);
        let s2905 = r288(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2900.join_map_into(s2905);
        b0.ascend_byte();
      }
    }
    let res2906 = s2899;
    rt.leave();
    res2906
}

fn r273(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2910 = b0.path().len();
    rt.enter();
    let mut s2907 = zp::Space::new();
    {
      let mut wz2908 = s2907.write_zipper();
      for h2909 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2909);
        let s2911 = r273(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2908.join_map_into(s2911);
        b0.ascend_byte();
      }
      for h2912 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2912);
        let s2913 = r289(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2908.join_map_into(s2913);
        b0.ascend_byte();
      }
    }
    let res2914 = s2907;
    rt.leave();
    res2914
}

fn r274(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2918 = b0.path().len();
    rt.enter();
    let mut s2915 = zp::Space::new();
    {
      let mut wz2916 = s2915.write_zipper();
      for h2917 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2917);
        let s2919 = r274(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2916.join_map_into(s2919);
        b0.ascend_byte();
      }
      for h2920 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2920);
        let s2921 = r290(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2916.join_map_into(s2921);
        b0.ascend_byte();
      }
    }
    let res2922 = s2915;
    rt.leave();
    res2922
}

fn r275(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2926 = b0.path().len();
    rt.enter();
    let mut s2923 = zp::Space::new();
    {
      let mut wz2924 = s2923.write_zipper();
      for h2925 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2925);
        let s2927 = r275(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2924.join_map_into(s2927);
        b0.ascend_byte();
      }
      for h2928 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2928);
        let s2929 = r291(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2924.join_map_into(s2929);
        b0.ascend_byte();
      }
    }
    let res2930 = s2923;
    rt.leave();
    res2930
}

fn r276(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2934 = b0.path().len();
    rt.enter();
    let mut s2931 = zp::Space::new();
    {
      let mut wz2932 = s2931.write_zipper();
      for h2933 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2933);
        let s2935 = r276(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2932.join_map_into(s2935);
        b0.ascend_byte();
      }
      for h2936 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2936);
        let s2937 = r292(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2932.join_map_into(s2937);
        b0.ascend_byte();
      }
    }
    let res2938 = s2931;
    rt.leave();
    res2938
}

fn r277(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2942 = b0.path().len();
    rt.enter();
    let mut s2939 = zp::Space::new();
    {
      let mut wz2940 = s2939.write_zipper();
      for h2941 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2941);
        let s2943 = r277(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2940.join_map_into(s2943);
        b0.ascend_byte();
      }
      for h2944 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2944);
        let s2945 = r293(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2940.join_map_into(s2945);
        b0.ascend_byte();
      }
    }
    let res2946 = s2939;
    rt.leave();
    res2946
}

fn r278(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2950 = b0.path().len();
    rt.enter();
    let mut s2947 = zp::Space::new();
    {
      let mut wz2948 = s2947.write_zipper();
      for h2949 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2949);
        let s2951 = r278(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2948.join_map_into(s2951);
        b0.ascend_byte();
      }
      for h2952 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2952);
        let s2953 = r294(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2948.join_map_into(s2953);
        b0.ascend_byte();
      }
    }
    let res2954 = s2947;
    rt.leave();
    res2954
}

fn r279(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2958 = b0.path().len();
    rt.enter();
    let mut s2955 = zp::Space::new();
    {
      let mut wz2956 = s2955.write_zipper();
      for h2957 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2957);
        let s2959 = r279(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2956.join_map_into(s2959);
        b0.ascend_byte();
      }
      for h2960 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2960);
        let s2961 = r295(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2956.join_map_into(s2961);
        b0.ascend_byte();
      }
    }
    let res2962 = s2955;
    rt.leave();
    res2962
}

fn r280(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2966 = b0.path().len();
    rt.enter();
    let mut s2963 = zp::Space::new();
    {
      let mut wz2964 = s2963.write_zipper();
      for h2965 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2965);
        let s2967 = r280(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2964.join_map_into(s2967);
        b0.ascend_byte();
      }
      for h2968 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2968);
        let s2969 = r296(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2964.join_map_into(s2969);
        b0.ascend_byte();
      }
    }
    let res2970 = s2963;
    rt.leave();
    res2970
}

fn r281(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2974 = b0.path().len();
    rt.enter();
    let mut s2971 = zp::Space::new();
    {
      let mut wz2972 = s2971.write_zipper();
      for h2973 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2973);
        let s2975 = r281(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2972.join_map_into(s2975);
        b0.ascend_byte();
      }
      for h2976 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2976);
        let s2977 = r297(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2972.join_map_into(s2977);
        b0.ascend_byte();
      }
    }
    let res2978 = s2971;
    rt.leave();
    res2978
}

fn r282(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2982 = b0.path().len();
    rt.enter();
    let mut s2979 = zp::Space::new();
    {
      let mut wz2980 = s2979.write_zipper();
      for h2981 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2981);
        let s2983 = r282(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2980.join_map_into(s2983);
        b0.ascend_byte();
      }
      for h2984 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2984);
        let s2985 = r298(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2980.join_map_into(s2985);
        b0.ascend_byte();
      }
    }
    let res2986 = s2979;
    rt.leave();
    res2986
}

fn r283(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2990 = b0.path().len();
    rt.enter();
    let mut s2987 = zp::Space::new();
    {
      let mut wz2988 = s2987.write_zipper();
      for h2989 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2989);
        let s2991 = r283(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2988.join_map_into(s2991);
        b0.ascend_byte();
      }
      for h2992 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2992);
        let s2993 = r299(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2988.join_map_into(s2993);
        b0.ascend_byte();
      }
    }
    let res2994 = s2987;
    rt.leave();
    res2994
}

fn r284(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2998 = b0.path().len();
    rt.enter();
    let mut s2995 = zp::Space::new();
    {
      let mut wz2996 = s2995.write_zipper();
      for h2997 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2997);
        let s2999 = r284(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2996.join_map_into(s2999);
        b0.ascend_byte();
      }
      for h3000 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3000);
        let s3001 = r300(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz2996.join_map_into(s3001);
        b0.ascend_byte();
      }
    }
    let res3002 = s2995;
    rt.leave();
    res3002
}

fn r285(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3006 = b0.path().len();
    rt.enter();
    let mut s3003 = zp::Space::new();
    {
      let mut wz3004 = s3003.write_zipper();
      for h3005 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3005);
        let s3007 = r285(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3004.join_map_into(s3007);
        b0.ascend_byte();
      }
      for h3008 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3008);
        let s3009 = r301(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3004.join_map_into(s3009);
        b0.ascend_byte();
      }
    }
    let res3010 = s3003;
    rt.leave();
    res3010
}

fn r286(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3014 = b0.path().len();
    rt.enter();
    let mut s3011 = zp::Space::new();
    {
      let mut wz3012 = s3011.write_zipper();
      for h3013 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3013);
        let s3015 = r286(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3012.join_map_into(s3015);
        b0.ascend_byte();
      }
      for h3016 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3016);
        let s3017 = r302(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3012.join_map_into(s3017);
        b0.ascend_byte();
      }
    }
    let res3018 = s3011;
    rt.leave();
    res3018
}

fn r287(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3022 = b0.path().len();
    rt.enter();
    let mut s3019 = zp::Space::new();
    {
      let mut wz3020 = s3019.write_zipper();
      for h3021 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3021);
        let s3023 = r287(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3020.join_map_into(s3023);
        b0.ascend_byte();
      }
      for h3024 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3024);
        let s3025 = r303(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3020.join_map_into(s3025);
        b0.ascend_byte();
      }
    }
    let res3026 = s3019;
    rt.leave();
    res3026
}

fn r288(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3030 = b0.path().len();
    rt.enter();
    let mut s3027 = zp::Space::new();
    {
      let mut wz3028 = s3027.write_zipper();
      for h3029 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3029);
        let s3031 = r272(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3028.join_map_into(s3031);
        b0.ascend_byte();
      }
      for h3032 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3032);
        let p3033 = zp::cat_path(&b0.path()[n0..d3030], b"\x01");
        let p3036 = zp::cat_path(b"\x01\x00\x01\x01", &p3033);
        let mut s3034 = zp::Space::new();
        {
          let mut wz3035 = s3034.write_zipper();
          wz3035.descend_to(&p3036);
          wz3035.set_val(());
          wz3035.ascend((&p3036).len());
          wz3035.join_map_into(b1.clone());
        }
        let s3037 = r304(rt, d3030 + 1, a1, a2, a3, a4, a5, a6, a7, &p3033, &mut *b0, &s3034);
        wz3028.join_map_into(s3037);
        b0.ascend_byte();
      }
    }
    let res3038 = s3027;
    rt.leave();
    res3038
}

fn r289(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3042 = b0.path().len();
    rt.enter();
    let mut s3039 = zp::Space::new();
    {
      let mut wz3040 = s3039.write_zipper();
      for h3041 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3041);
        let s3043 = r273(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3040.join_map_into(s3043);
        b0.ascend_byte();
      }
      for h3044 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3044);
        let p3045 = zp::cat_path(&b0.path()[n0..d3042], b"\x01");
        let p3048 = zp::cat_path(b"\x01\x00\x01\x01", &p3045);
        let mut s3046 = zp::Space::new();
        {
          let mut wz3047 = s3046.write_zipper();
          wz3047.descend_to(&p3048);
          wz3047.set_val(());
          wz3047.ascend((&p3048).len());
          wz3047.join_map_into(b1.clone());
        }
        let s3049 = r305(rt, d3042 + 1, a1, a2, a3, a4, a5, a6, a7, &p3045, &mut *b0, &s3046);
        wz3040.join_map_into(s3049);
        b0.ascend_byte();
      }
    }
    let res3050 = s3039;
    rt.leave();
    res3050
}

fn r290(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3054 = b0.path().len();
    rt.enter();
    let mut s3051 = zp::Space::new();
    {
      let mut wz3052 = s3051.write_zipper();
      for h3053 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3053);
        let s3055 = r274(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3052.join_map_into(s3055);
        b0.ascend_byte();
      }
      for h3056 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3056);
        let p3057 = zp::cat_path(&b0.path()[n0..d3054], b"\x01");
        let p3060 = zp::cat_path(b"\x01\x00\x01\x01", &p3057);
        let mut s3058 = zp::Space::new();
        {
          let mut wz3059 = s3058.write_zipper();
          wz3059.descend_to(&p3060);
          wz3059.set_val(());
          wz3059.ascend((&p3060).len());
          wz3059.join_map_into(b1.clone());
        }
        let s3061 = r306(rt, d3054 + 1, a1, a2, a3, a4, a5, a6, a7, &p3057, &mut *b0, &s3058);
        wz3052.join_map_into(s3061);
        b0.ascend_byte();
      }
    }
    let res3062 = s3051;
    rt.leave();
    res3062
}

fn r291(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3066 = b0.path().len();
    rt.enter();
    let mut s3063 = zp::Space::new();
    {
      let mut wz3064 = s3063.write_zipper();
      for h3065 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3065);
        let s3067 = r275(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3064.join_map_into(s3067);
        b0.ascend_byte();
      }
      for h3068 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3068);
        let p3069 = zp::cat_path(&b0.path()[n0..d3066], b"\x01");
        let p3072 = zp::cat_path(b"\x01\x00\x01\x01", &p3069);
        let mut s3070 = zp::Space::new();
        {
          let mut wz3071 = s3070.write_zipper();
          wz3071.descend_to(&p3072);
          wz3071.set_val(());
          wz3071.ascend((&p3072).len());
          wz3071.join_map_into(b1.clone());
        }
        let s3073 = r307(rt, d3066 + 1, a1, a2, a3, a4, a5, a6, a7, &p3069, &mut *b0, &s3070);
        wz3064.join_map_into(s3073);
        b0.ascend_byte();
      }
    }
    let res3074 = s3063;
    rt.leave();
    res3074
}

fn r292(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3078 = b0.path().len();
    rt.enter();
    let mut s3075 = zp::Space::new();
    {
      let mut wz3076 = s3075.write_zipper();
      for h3077 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3077);
        let s3079 = r276(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3076.join_map_into(s3079);
        b0.ascend_byte();
      }
      for h3080 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3080);
        let p3081 = zp::cat_path(&b0.path()[n0..d3078], b"\x01");
        let p3084 = zp::cat_path(b"\x01\x00\x01\x01", &p3081);
        let mut s3082 = zp::Space::new();
        {
          let mut wz3083 = s3082.write_zipper();
          wz3083.descend_to(&p3084);
          wz3083.set_val(());
          wz3083.ascend((&p3084).len());
          wz3083.join_map_into(b1.clone());
        }
        let s3085 = r308(rt, d3078 + 1, a1, a2, a3, a4, a5, a6, a7, &p3081, &mut *b0, &s3082);
        wz3076.join_map_into(s3085);
        b0.ascend_byte();
      }
    }
    let res3086 = s3075;
    rt.leave();
    res3086
}

fn r293(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3090 = b0.path().len();
    rt.enter();
    let mut s3087 = zp::Space::new();
    {
      let mut wz3088 = s3087.write_zipper();
      for h3089 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3089);
        let s3091 = r277(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3088.join_map_into(s3091);
        b0.ascend_byte();
      }
      for h3092 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3092);
        let p3093 = zp::cat_path(&b0.path()[n0..d3090], b"\x01");
        let p3096 = zp::cat_path(b"\x01\x00\x01\x01", &p3093);
        let mut s3094 = zp::Space::new();
        {
          let mut wz3095 = s3094.write_zipper();
          wz3095.descend_to(&p3096);
          wz3095.set_val(());
          wz3095.ascend((&p3096).len());
          wz3095.join_map_into(b1.clone());
        }
        let s3097 = r309(rt, d3090 + 1, a1, a2, a3, a4, a5, a6, a7, &p3093, &mut *b0, &s3094);
        wz3088.join_map_into(s3097);
        b0.ascend_byte();
      }
    }
    let res3098 = s3087;
    rt.leave();
    res3098
}

fn r294(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3102 = b0.path().len();
    rt.enter();
    let mut s3099 = zp::Space::new();
    {
      let mut wz3100 = s3099.write_zipper();
      for h3101 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3101);
        let s3103 = r278(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3100.join_map_into(s3103);
        b0.ascend_byte();
      }
      for h3104 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3104);
        let p3105 = zp::cat_path(&b0.path()[n0..d3102], b"\x01");
        let p3108 = zp::cat_path(b"\x01\x00\x01\x01", &p3105);
        let mut s3106 = zp::Space::new();
        {
          let mut wz3107 = s3106.write_zipper();
          wz3107.descend_to(&p3108);
          wz3107.set_val(());
          wz3107.ascend((&p3108).len());
          wz3107.join_map_into(b1.clone());
        }
        let s3109 = r310(rt, d3102 + 1, a1, a2, a3, a4, a5, a6, a7, &p3105, &mut *b0, &s3106);
        wz3100.join_map_into(s3109);
        b0.ascend_byte();
      }
    }
    let res3110 = s3099;
    rt.leave();
    res3110
}

fn r295(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3114 = b0.path().len();
    rt.enter();
    let mut s3111 = zp::Space::new();
    {
      let mut wz3112 = s3111.write_zipper();
      for h3113 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3113);
        let s3115 = r279(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3112.join_map_into(s3115);
        b0.ascend_byte();
      }
      for h3116 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3116);
        let p3117 = zp::cat_path(&b0.path()[n0..d3114], b"\x01");
        let p3120 = zp::cat_path(b"\x01\x00\x01\x01", &p3117);
        let mut s3118 = zp::Space::new();
        {
          let mut wz3119 = s3118.write_zipper();
          wz3119.descend_to(&p3120);
          wz3119.set_val(());
          wz3119.ascend((&p3120).len());
          wz3119.join_map_into(b1.clone());
        }
        let s3121 = r311(rt, d3114 + 1, a1, a2, a3, a4, a5, a6, a7, &p3117, &mut *b0, &s3118);
        wz3112.join_map_into(s3121);
        b0.ascend_byte();
      }
    }
    let res3122 = s3111;
    rt.leave();
    res3122
}

fn r296(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3126 = b0.path().len();
    rt.enter();
    let mut s3123 = zp::Space::new();
    {
      let mut wz3124 = s3123.write_zipper();
      for h3125 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3125);
        let s3127 = r280(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3124.join_map_into(s3127);
        b0.ascend_byte();
      }
      for h3128 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3128);
        let p3129 = zp::cat_path(&b0.path()[n0..d3126], b"\x01");
        let p3132 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p3129);
        let mut s3130 = zp::Space::new();
        {
          let mut wz3131 = s3130.write_zipper();
          wz3131.descend_to(&p3132);
          wz3131.set_val(());
          wz3131.ascend((&p3132).len());
          wz3131.join_map_into(b1.clone());
        }
        let s3133 = r312(rt, d3126 + 1, a1, a2, a3, a4, a5, a6, a7, &p3129, &mut *b0, &s3130);
        wz3124.join_map_into(s3133);
        b0.ascend_byte();
      }
    }
    let res3134 = s3123;
    rt.leave();
    res3134
}

fn r297(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3138 = b0.path().len();
    rt.enter();
    let mut s3135 = zp::Space::new();
    {
      let mut wz3136 = s3135.write_zipper();
      for h3137 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3137);
        let s3139 = r281(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3136.join_map_into(s3139);
        b0.ascend_byte();
      }
      for h3140 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3140);
        let p3141 = zp::cat_path(&b0.path()[n0..d3138], b"\x01");
        let p3144 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p3141);
        let mut s3142 = zp::Space::new();
        {
          let mut wz3143 = s3142.write_zipper();
          wz3143.descend_to(&p3144);
          wz3143.set_val(());
          wz3143.ascend((&p3144).len());
          wz3143.join_map_into(b1.clone());
        }
        let s3145 = r313(rt, d3138 + 1, a1, a2, a3, a4, a5, a6, a7, &p3141, &mut *b0, &s3142);
        wz3136.join_map_into(s3145);
        b0.ascend_byte();
      }
    }
    let res3146 = s3135;
    rt.leave();
    res3146
}

fn r298(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3150 = b0.path().len();
    rt.enter();
    let mut s3147 = zp::Space::new();
    {
      let mut wz3148 = s3147.write_zipper();
      for h3149 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3149);
        let s3151 = r282(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3148.join_map_into(s3151);
        b0.ascend_byte();
      }
      for h3152 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3152);
        let p3153 = zp::cat_path(&b0.path()[n0..d3150], b"\x01");
        let p3156 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p3153);
        let mut s3154 = zp::Space::new();
        {
          let mut wz3155 = s3154.write_zipper();
          wz3155.descend_to(&p3156);
          wz3155.set_val(());
          wz3155.ascend((&p3156).len());
          wz3155.join_map_into(b1.clone());
        }
        let s3157 = r314(rt, d3150 + 1, a1, a2, a3, a4, a5, a6, a7, &p3153, &mut *b0, &s3154);
        wz3148.join_map_into(s3157);
        b0.ascend_byte();
      }
    }
    let res3158 = s3147;
    rt.leave();
    res3158
}

fn r299(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3162 = b0.path().len();
    rt.enter();
    let mut s3159 = zp::Space::new();
    {
      let mut wz3160 = s3159.write_zipper();
      for h3161 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3161);
        let s3163 = r283(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3160.join_map_into(s3163);
        b0.ascend_byte();
      }
      for h3164 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3164);
        let p3165 = zp::cat_path(&b0.path()[n0..d3162], b"\x01");
        let p3168 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p3165);
        let mut s3166 = zp::Space::new();
        {
          let mut wz3167 = s3166.write_zipper();
          wz3167.descend_to(&p3168);
          wz3167.set_val(());
          wz3167.ascend((&p3168).len());
          wz3167.join_map_into(b1.clone());
        }
        let s3169 = r315(rt, d3162 + 1, a1, a2, a3, a4, a5, a6, a7, &p3165, &mut *b0, &s3166);
        wz3160.join_map_into(s3169);
        b0.ascend_byte();
      }
    }
    let res3170 = s3159;
    rt.leave();
    res3170
}

fn r300(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3174 = b0.path().len();
    rt.enter();
    let mut s3171 = zp::Space::new();
    {
      let mut wz3172 = s3171.write_zipper();
      for h3173 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3173);
        let s3175 = r284(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3172.join_map_into(s3175);
        b0.ascend_byte();
      }
      for h3176 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3176);
        let p3177 = zp::cat_path(&b0.path()[n0..d3174], b"\x01");
        let p3180 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p3177);
        let mut s3178 = zp::Space::new();
        {
          let mut wz3179 = s3178.write_zipper();
          wz3179.descend_to(&p3180);
          wz3179.set_val(());
          wz3179.ascend((&p3180).len());
          wz3179.join_map_into(b1.clone());
        }
        let s3181 = r316(rt, d3174 + 1, a1, a2, a3, a4, a5, a6, a7, &p3177, &mut *b0, &s3178);
        wz3172.join_map_into(s3181);
        b0.ascend_byte();
      }
    }
    let res3182 = s3171;
    rt.leave();
    res3182
}

fn r301(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3186 = b0.path().len();
    rt.enter();
    let mut s3183 = zp::Space::new();
    {
      let mut wz3184 = s3183.write_zipper();
      for h3185 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3185);
        let s3187 = r285(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3184.join_map_into(s3187);
        b0.ascend_byte();
      }
      for h3188 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3188);
        let p3189 = zp::cat_path(&b0.path()[n0..d3186], b"\x01");
        let p3192 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p3189);
        let mut s3190 = zp::Space::new();
        {
          let mut wz3191 = s3190.write_zipper();
          wz3191.descend_to(&p3192);
          wz3191.set_val(());
          wz3191.ascend((&p3192).len());
          wz3191.join_map_into(b1.clone());
        }
        let s3193 = r317(rt, d3186 + 1, a1, a2, a3, a4, a5, a6, a7, &p3189, &mut *b0, &s3190);
        wz3184.join_map_into(s3193);
        b0.ascend_byte();
      }
    }
    let res3194 = s3183;
    rt.leave();
    res3194
}

fn r302(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3198 = b0.path().len();
    rt.enter();
    let mut s3195 = zp::Space::new();
    {
      let mut wz3196 = s3195.write_zipper();
      for h3197 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3197);
        let s3199 = r286(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3196.join_map_into(s3199);
        b0.ascend_byte();
      }
      for h3200 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3200);
        let p3201 = zp::cat_path(&b0.path()[n0..d3198], b"\x01");
        let p3204 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p3201);
        let mut s3202 = zp::Space::new();
        {
          let mut wz3203 = s3202.write_zipper();
          wz3203.descend_to(&p3204);
          wz3203.set_val(());
          wz3203.ascend((&p3204).len());
          wz3203.join_map_into(b1.clone());
        }
        let s3205 = r318(rt, d3198 + 1, a1, a2, a3, a4, a5, a6, a7, &p3201, &mut *b0, &s3202);
        wz3196.join_map_into(s3205);
        b0.ascend_byte();
      }
    }
    let res3206 = s3195;
    rt.leave();
    res3206
}

fn r303(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3210 = b0.path().len();
    rt.enter();
    let mut s3207 = zp::Space::new();
    {
      let mut wz3208 = s3207.write_zipper();
      for h3209 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3209);
        let s3211 = r287(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz3208.join_map_into(s3211);
        b0.ascend_byte();
      }
      for h3212 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3212);
        let p3213 = zp::cat_path(&b0.path()[n0..d3210], b"\x01");
        let p3216 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", &p3213);
        let mut s3214 = zp::Space::new();
        {
          let mut wz3215 = s3214.write_zipper();
          wz3215.descend_to(&p3216);
          wz3215.set_val(());
          wz3215.ascend((&p3216).len());
          wz3215.join_map_into(b1.clone());
        }
        let s3217 = r319(rt, d3210 + 1, a1, a2, a3, a4, a5, a6, a7, &p3213, &mut *b0, &s3214);
        wz3208.join_map_into(s3217);
        b0.ascend_byte();
      }
    }
    let res3218 = s3207;
    rt.leave();
    res3218
}

fn r304(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3222 = b0.path().len();
    rt.enter();
    let mut s3219 = zp::Space::new();
    {
      let mut wz3220 = s3219.write_zipper();
      for h3221 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3221);
        let s3223 = r304(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3220.join_map_into(s3223);
        b0.ascend_byte();
      }
      for h3224 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3224);
        let s3225 = r320(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3220.join_map_into(s3225);
        b0.ascend_byte();
      }
    }
    let res3226 = s3219;
    rt.leave();
    res3226
}

fn r305(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3230 = b0.path().len();
    rt.enter();
    let mut s3227 = zp::Space::new();
    {
      let mut wz3228 = s3227.write_zipper();
      for h3229 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3229);
        let s3231 = r305(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3228.join_map_into(s3231);
        b0.ascend_byte();
      }
      for h3232 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3232);
        let s3233 = r321(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3228.join_map_into(s3233);
        b0.ascend_byte();
      }
    }
    let res3234 = s3227;
    rt.leave();
    res3234
}

fn r306(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3238 = b0.path().len();
    rt.enter();
    let mut s3235 = zp::Space::new();
    {
      let mut wz3236 = s3235.write_zipper();
      for h3237 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3237);
        let s3239 = r306(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3236.join_map_into(s3239);
        b0.ascend_byte();
      }
      for h3240 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3240);
        let s3241 = r322(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3236.join_map_into(s3241);
        b0.ascend_byte();
      }
    }
    let res3242 = s3235;
    rt.leave();
    res3242
}

fn r307(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3246 = b0.path().len();
    rt.enter();
    let mut s3243 = zp::Space::new();
    {
      let mut wz3244 = s3243.write_zipper();
      for h3245 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3245);
        let s3247 = r307(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3244.join_map_into(s3247);
        b0.ascend_byte();
      }
      for h3248 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3248);
        let s3249 = r323(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3244.join_map_into(s3249);
        b0.ascend_byte();
      }
    }
    let res3250 = s3243;
    rt.leave();
    res3250
}

fn r308(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3254 = b0.path().len();
    rt.enter();
    let mut s3251 = zp::Space::new();
    {
      let mut wz3252 = s3251.write_zipper();
      for h3253 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3253);
        let s3255 = r308(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3252.join_map_into(s3255);
        b0.ascend_byte();
      }
      for h3256 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3256);
        let s3257 = r324(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3252.join_map_into(s3257);
        b0.ascend_byte();
      }
    }
    let res3258 = s3251;
    rt.leave();
    res3258
}

fn r309(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3262 = b0.path().len();
    rt.enter();
    let mut s3259 = zp::Space::new();
    {
      let mut wz3260 = s3259.write_zipper();
      for h3261 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3261);
        let s3263 = r309(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3260.join_map_into(s3263);
        b0.ascend_byte();
      }
      for h3264 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3264);
        let s3265 = r325(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3260.join_map_into(s3265);
        b0.ascend_byte();
      }
    }
    let res3266 = s3259;
    rt.leave();
    res3266
}

fn r310(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3270 = b0.path().len();
    rt.enter();
    let mut s3267 = zp::Space::new();
    {
      let mut wz3268 = s3267.write_zipper();
      for h3269 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3269);
        let s3271 = r310(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3268.join_map_into(s3271);
        b0.ascend_byte();
      }
      for h3272 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3272);
        let s3273 = r326(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3268.join_map_into(s3273);
        b0.ascend_byte();
      }
    }
    let res3274 = s3267;
    rt.leave();
    res3274
}

fn r311(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3278 = b0.path().len();
    rt.enter();
    let mut s3275 = zp::Space::new();
    {
      let mut wz3276 = s3275.write_zipper();
      for h3277 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3277);
        let s3279 = r311(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3276.join_map_into(s3279);
        b0.ascend_byte();
      }
      for h3280 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3280);
        let s3281 = r327(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3276.join_map_into(s3281);
        b0.ascend_byte();
      }
    }
    let res3282 = s3275;
    rt.leave();
    res3282
}

fn r312(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3286 = b0.path().len();
    rt.enter();
    let mut s3283 = zp::Space::new();
    {
      let mut wz3284 = s3283.write_zipper();
      for h3285 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3285);
        let s3287 = r312(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3284.join_map_into(s3287);
        b0.ascend_byte();
      }
      for h3288 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3288);
        let s3289 = r328(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3284.join_map_into(s3289);
        b0.ascend_byte();
      }
    }
    let res3290 = s3283;
    rt.leave();
    res3290
}

fn r313(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3294 = b0.path().len();
    rt.enter();
    let mut s3291 = zp::Space::new();
    {
      let mut wz3292 = s3291.write_zipper();
      for h3293 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3293);
        let s3295 = r313(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3292.join_map_into(s3295);
        b0.ascend_byte();
      }
      for h3296 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3296);
        let s3297 = r329(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3292.join_map_into(s3297);
        b0.ascend_byte();
      }
    }
    let res3298 = s3291;
    rt.leave();
    res3298
}

fn r314(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3302 = b0.path().len();
    rt.enter();
    let mut s3299 = zp::Space::new();
    {
      let mut wz3300 = s3299.write_zipper();
      for h3301 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3301);
        let s3303 = r314(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3300.join_map_into(s3303);
        b0.ascend_byte();
      }
      for h3304 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3304);
        let s3305 = r330(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3300.join_map_into(s3305);
        b0.ascend_byte();
      }
    }
    let res3306 = s3299;
    rt.leave();
    res3306
}

fn r315(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3310 = b0.path().len();
    rt.enter();
    let mut s3307 = zp::Space::new();
    {
      let mut wz3308 = s3307.write_zipper();
      for h3309 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3309);
        let s3311 = r315(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3308.join_map_into(s3311);
        b0.ascend_byte();
      }
      for h3312 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3312);
        let s3313 = r331(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3308.join_map_into(s3313);
        b0.ascend_byte();
      }
    }
    let res3314 = s3307;
    rt.leave();
    res3314
}

fn r316(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3318 = b0.path().len();
    rt.enter();
    let mut s3315 = zp::Space::new();
    {
      let mut wz3316 = s3315.write_zipper();
      for h3317 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3317);
        let s3319 = r316(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3316.join_map_into(s3319);
        b0.ascend_byte();
      }
      for h3320 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3320);
        let s3321 = r332(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3316.join_map_into(s3321);
        b0.ascend_byte();
      }
    }
    let res3322 = s3315;
    rt.leave();
    res3322
}

fn r317(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3326 = b0.path().len();
    rt.enter();
    let mut s3323 = zp::Space::new();
    {
      let mut wz3324 = s3323.write_zipper();
      for h3325 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3325);
        let s3327 = r317(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3324.join_map_into(s3327);
        b0.ascend_byte();
      }
      for h3328 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3328);
        let s3329 = r333(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3324.join_map_into(s3329);
        b0.ascend_byte();
      }
    }
    let res3330 = s3323;
    rt.leave();
    res3330
}

fn r318(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3334 = b0.path().len();
    rt.enter();
    let mut s3331 = zp::Space::new();
    {
      let mut wz3332 = s3331.write_zipper();
      for h3333 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3333);
        let s3335 = r318(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3332.join_map_into(s3335);
        b0.ascend_byte();
      }
      for h3336 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3336);
        let s3337 = r334(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3332.join_map_into(s3337);
        b0.ascend_byte();
      }
    }
    let res3338 = s3331;
    rt.leave();
    res3338
}

fn r319(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3342 = b0.path().len();
    rt.enter();
    let mut s3339 = zp::Space::new();
    {
      let mut wz3340 = s3339.write_zipper();
      for h3341 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3341);
        let s3343 = r319(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3340.join_map_into(s3343);
        b0.ascend_byte();
      }
      for h3344 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3344);
        let s3345 = r335(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3340.join_map_into(s3345);
        b0.ascend_byte();
      }
    }
    let res3346 = s3339;
    rt.leave();
    res3346
}

fn r320(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3350 = b0.path().len();
    rt.enter();
    let mut s3347 = zp::Space::new();
    {
      let mut wz3348 = s3347.write_zipper();
      for h3349 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3349);
        let s3351 = r304(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3348.join_map_into(s3351);
        b0.ascend_byte();
      }
      for h3352 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3352);
        let p3353 = zp::cat_path(&b0.path()[n0..d3350], b"\x01");
        let p3356 = zp::cat_path(b"\x01\x01", &p3353);
        let mut s3354 = zp::Space::new();
        {
          let mut wz3355 = s3354.write_zipper();
          wz3355.descend_to(&p3356);
          wz3355.set_val(());
          wz3355.ascend((&p3356).len());
          wz3355.join_map_into(b1.clone());
        }
        let s3357 = r336(rt, d3350 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3353, &mut *b0, &s3354);
        wz3348.join_map_into(s3357);
        b0.ascend_byte();
      }
    }
    let res3358 = s3347;
    rt.leave();
    res3358
}

fn r321(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3362 = b0.path().len();
    rt.enter();
    let mut s3359 = zp::Space::new();
    {
      let mut wz3360 = s3359.write_zipper();
      for h3361 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3361);
        let s3363 = r305(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3360.join_map_into(s3363);
        b0.ascend_byte();
      }
      for h3364 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3364);
        let p3365 = zp::cat_path(&b0.path()[n0..d3362], b"\x01");
        let p3368 = zp::cat_path(b"\x01\x01", &p3365);
        let mut s3366 = zp::Space::new();
        {
          let mut wz3367 = s3366.write_zipper();
          wz3367.descend_to(&p3368);
          wz3367.set_val(());
          wz3367.ascend((&p3368).len());
          wz3367.join_map_into(b1.clone());
        }
        let s3369 = r337(rt, d3362 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3365, &mut *b0, &s3366);
        wz3360.join_map_into(s3369);
        b0.ascend_byte();
      }
    }
    let res3370 = s3359;
    rt.leave();
    res3370
}

fn r322(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3374 = b0.path().len();
    rt.enter();
    let mut s3371 = zp::Space::new();
    {
      let mut wz3372 = s3371.write_zipper();
      for h3373 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3373);
        let s3375 = r306(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3372.join_map_into(s3375);
        b0.ascend_byte();
      }
      for h3376 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3376);
        let p3377 = zp::cat_path(&b0.path()[n0..d3374], b"\x01");
        let p3380 = zp::cat_path(b"\x01\x01", &p3377);
        let mut s3378 = zp::Space::new();
        {
          let mut wz3379 = s3378.write_zipper();
          wz3379.descend_to(&p3380);
          wz3379.set_val(());
          wz3379.ascend((&p3380).len());
          wz3379.join_map_into(b1.clone());
        }
        let s3381 = r338(rt, d3374 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3377, &mut *b0, &s3378);
        wz3372.join_map_into(s3381);
        b0.ascend_byte();
      }
    }
    let res3382 = s3371;
    rt.leave();
    res3382
}

fn r323(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3386 = b0.path().len();
    rt.enter();
    let mut s3383 = zp::Space::new();
    {
      let mut wz3384 = s3383.write_zipper();
      for h3385 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3385);
        let s3387 = r307(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3384.join_map_into(s3387);
        b0.ascend_byte();
      }
      for h3388 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3388);
        let p3389 = zp::cat_path(&b0.path()[n0..d3386], b"\x01");
        let p3392 = zp::cat_path(b"\x01\x01", &p3389);
        let mut s3390 = zp::Space::new();
        {
          let mut wz3391 = s3390.write_zipper();
          wz3391.descend_to(&p3392);
          wz3391.set_val(());
          wz3391.ascend((&p3392).len());
          wz3391.join_map_into(b1.clone());
        }
        let s3393 = r339(rt, d3386 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3389, &mut *b0, &s3390);
        wz3384.join_map_into(s3393);
        b0.ascend_byte();
      }
    }
    let res3394 = s3383;
    rt.leave();
    res3394
}

fn r324(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3398 = b0.path().len();
    rt.enter();
    let mut s3395 = zp::Space::new();
    {
      let mut wz3396 = s3395.write_zipper();
      for h3397 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3397);
        let s3399 = r308(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3396.join_map_into(s3399);
        b0.ascend_byte();
      }
      for h3400 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3400);
        let p3401 = zp::cat_path(&b0.path()[n0..d3398], b"\x01");
        let p3404 = zp::cat_path(b"\x01\x01", &p3401);
        let mut s3402 = zp::Space::new();
        {
          let mut wz3403 = s3402.write_zipper();
          wz3403.descend_to(&p3404);
          wz3403.set_val(());
          wz3403.ascend((&p3404).len());
          wz3403.join_map_into(b1.clone());
        }
        let s3405 = r340(rt, d3398 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3401, &mut *b0, &s3402);
        wz3396.join_map_into(s3405);
        b0.ascend_byte();
      }
    }
    let res3406 = s3395;
    rt.leave();
    res3406
}

fn r325(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3410 = b0.path().len();
    rt.enter();
    let mut s3407 = zp::Space::new();
    {
      let mut wz3408 = s3407.write_zipper();
      for h3409 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3409);
        let s3411 = r309(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3408.join_map_into(s3411);
        b0.ascend_byte();
      }
      for h3412 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3412);
        let p3413 = zp::cat_path(&b0.path()[n0..d3410], b"\x01");
        let p3416 = zp::cat_path(b"\x01\x01", &p3413);
        let mut s3414 = zp::Space::new();
        {
          let mut wz3415 = s3414.write_zipper();
          wz3415.descend_to(&p3416);
          wz3415.set_val(());
          wz3415.ascend((&p3416).len());
          wz3415.join_map_into(b1.clone());
        }
        let s3417 = r341(rt, d3410 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3413, &mut *b0, &s3414);
        wz3408.join_map_into(s3417);
        b0.ascend_byte();
      }
    }
    let res3418 = s3407;
    rt.leave();
    res3418
}

fn r326(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3422 = b0.path().len();
    rt.enter();
    let mut s3419 = zp::Space::new();
    {
      let mut wz3420 = s3419.write_zipper();
      for h3421 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3421);
        let s3423 = r310(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3420.join_map_into(s3423);
        b0.ascend_byte();
      }
      for h3424 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3424);
        let p3425 = zp::cat_path(&b0.path()[n0..d3422], b"\x01");
        let p3428 = zp::cat_path(b"\x01\x01", &p3425);
        let mut s3426 = zp::Space::new();
        {
          let mut wz3427 = s3426.write_zipper();
          wz3427.descend_to(&p3428);
          wz3427.set_val(());
          wz3427.ascend((&p3428).len());
          wz3427.join_map_into(b1.clone());
        }
        let s3429 = r342(rt, d3422 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3425, &mut *b0, &s3426);
        wz3420.join_map_into(s3429);
        b0.ascend_byte();
      }
    }
    let res3430 = s3419;
    rt.leave();
    res3430
}

fn r327(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3434 = b0.path().len();
    rt.enter();
    let mut s3431 = zp::Space::new();
    {
      let mut wz3432 = s3431.write_zipper();
      for h3433 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3433);
        let s3435 = r311(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3432.join_map_into(s3435);
        b0.ascend_byte();
      }
      for h3436 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3436);
        let p3437 = zp::cat_path(&b0.path()[n0..d3434], b"\x01");
        let p3440 = zp::cat_path(b"\x01\x01", &p3437);
        let mut s3438 = zp::Space::new();
        {
          let mut wz3439 = s3438.write_zipper();
          wz3439.descend_to(&p3440);
          wz3439.set_val(());
          wz3439.ascend((&p3440).len());
          wz3439.join_map_into(b1.clone());
        }
        let s3441 = r343(rt, d3434 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3437, &mut *b0, &s3438);
        wz3432.join_map_into(s3441);
        b0.ascend_byte();
      }
    }
    let res3442 = s3431;
    rt.leave();
    res3442
}

fn r328(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3446 = b0.path().len();
    rt.enter();
    let mut s3443 = zp::Space::new();
    {
      let mut wz3444 = s3443.write_zipper();
      for h3445 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3445);
        let s3447 = r312(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3444.join_map_into(s3447);
        b0.ascend_byte();
      }
      for h3448 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3448);
        let p3449 = zp::cat_path(&b0.path()[n0..d3446], b"\x01");
        let p3452 = zp::cat_path(b"\x01\x01", &p3449);
        let mut s3450 = zp::Space::new();
        {
          let mut wz3451 = s3450.write_zipper();
          wz3451.descend_to(&p3452);
          wz3451.set_val(());
          wz3451.ascend((&p3452).len());
          wz3451.join_map_into(b1.clone());
        }
        let s3453 = r344(rt, d3446 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3449, &mut *b0, &s3450);
        wz3444.join_map_into(s3453);
        b0.ascend_byte();
      }
    }
    let res3454 = s3443;
    rt.leave();
    res3454
}

fn r329(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3458 = b0.path().len();
    rt.enter();
    let mut s3455 = zp::Space::new();
    {
      let mut wz3456 = s3455.write_zipper();
      for h3457 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3457);
        let s3459 = r313(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3456.join_map_into(s3459);
        b0.ascend_byte();
      }
      for h3460 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3460);
        let p3461 = zp::cat_path(&b0.path()[n0..d3458], b"\x01");
        let p3464 = zp::cat_path(b"\x01\x00\x01\x01", &p3461);
        let mut s3462 = zp::Space::new();
        {
          let mut wz3463 = s3462.write_zipper();
          wz3463.descend_to(&p3464);
          wz3463.set_val(());
          wz3463.ascend((&p3464).len());
          wz3463.join_map_into(b1.clone());
        }
        let s3465 = r345(rt, d3458 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3461, &mut *b0, &s3462);
        wz3456.join_map_into(s3465);
        b0.ascend_byte();
      }
    }
    let res3466 = s3455;
    rt.leave();
    res3466
}

fn r330(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3470 = b0.path().len();
    rt.enter();
    let mut s3467 = zp::Space::new();
    {
      let mut wz3468 = s3467.write_zipper();
      for h3469 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3469);
        let s3471 = r314(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3468.join_map_into(s3471);
        b0.ascend_byte();
      }
      for h3472 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3472);
        let p3473 = zp::cat_path(&b0.path()[n0..d3470], b"\x01");
        let p3476 = zp::cat_path(b"\x01\x00\x01\x01", &p3473);
        let mut s3474 = zp::Space::new();
        {
          let mut wz3475 = s3474.write_zipper();
          wz3475.descend_to(&p3476);
          wz3475.set_val(());
          wz3475.ascend((&p3476).len());
          wz3475.join_map_into(b1.clone());
        }
        let s3477 = r346(rt, d3470 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3473, &mut *b0, &s3474);
        wz3468.join_map_into(s3477);
        b0.ascend_byte();
      }
    }
    let res3478 = s3467;
    rt.leave();
    res3478
}

fn r331(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3482 = b0.path().len();
    rt.enter();
    let mut s3479 = zp::Space::new();
    {
      let mut wz3480 = s3479.write_zipper();
      for h3481 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3481);
        let s3483 = r315(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3480.join_map_into(s3483);
        b0.ascend_byte();
      }
      for h3484 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3484);
        let p3485 = zp::cat_path(&b0.path()[n0..d3482], b"\x01");
        let p3488 = zp::cat_path(b"\x01\x00\x01\x01", &p3485);
        let mut s3486 = zp::Space::new();
        {
          let mut wz3487 = s3486.write_zipper();
          wz3487.descend_to(&p3488);
          wz3487.set_val(());
          wz3487.ascend((&p3488).len());
          wz3487.join_map_into(b1.clone());
        }
        let s3489 = r347(rt, d3482 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3485, &mut *b0, &s3486);
        wz3480.join_map_into(s3489);
        b0.ascend_byte();
      }
    }
    let res3490 = s3479;
    rt.leave();
    res3490
}

fn r332(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3494 = b0.path().len();
    rt.enter();
    let mut s3491 = zp::Space::new();
    {
      let mut wz3492 = s3491.write_zipper();
      for h3493 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3493);
        let s3495 = r316(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3492.join_map_into(s3495);
        b0.ascend_byte();
      }
      for h3496 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3496);
        let p3497 = zp::cat_path(&b0.path()[n0..d3494], b"\x01");
        let p3500 = zp::cat_path(b"\x01\x00\x01\x01", &p3497);
        let mut s3498 = zp::Space::new();
        {
          let mut wz3499 = s3498.write_zipper();
          wz3499.descend_to(&p3500);
          wz3499.set_val(());
          wz3499.ascend((&p3500).len());
          wz3499.join_map_into(b1.clone());
        }
        let s3501 = r348(rt, d3494 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3497, &mut *b0, &s3498);
        wz3492.join_map_into(s3501);
        b0.ascend_byte();
      }
    }
    let res3502 = s3491;
    rt.leave();
    res3502
}

fn r333(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3506 = b0.path().len();
    rt.enter();
    let mut s3503 = zp::Space::new();
    {
      let mut wz3504 = s3503.write_zipper();
      for h3505 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3505);
        let s3507 = r317(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3504.join_map_into(s3507);
        b0.ascend_byte();
      }
      for h3508 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3508);
        let p3509 = zp::cat_path(&b0.path()[n0..d3506], b"\x01");
        let p3512 = zp::cat_path(b"\x01\x00\x01\x01", &p3509);
        let mut s3510 = zp::Space::new();
        {
          let mut wz3511 = s3510.write_zipper();
          wz3511.descend_to(&p3512);
          wz3511.set_val(());
          wz3511.ascend((&p3512).len());
          wz3511.join_map_into(b1.clone());
        }
        let s3513 = r349(rt, d3506 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3509, &mut *b0, &s3510);
        wz3504.join_map_into(s3513);
        b0.ascend_byte();
      }
    }
    let res3514 = s3503;
    rt.leave();
    res3514
}

fn r334(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3518 = b0.path().len();
    rt.enter();
    let mut s3515 = zp::Space::new();
    {
      let mut wz3516 = s3515.write_zipper();
      for h3517 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3517);
        let s3519 = r318(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3516.join_map_into(s3519);
        b0.ascend_byte();
      }
      for h3520 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3520);
        let p3521 = zp::cat_path(&b0.path()[n0..d3518], b"\x01");
        let p3524 = zp::cat_path(b"\x01\x00\x01\x01", &p3521);
        let mut s3522 = zp::Space::new();
        {
          let mut wz3523 = s3522.write_zipper();
          wz3523.descend_to(&p3524);
          wz3523.set_val(());
          wz3523.ascend((&p3524).len());
          wz3523.join_map_into(b1.clone());
        }
        let s3525 = r350(rt, d3518 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3521, &mut *b0, &s3522);
        wz3516.join_map_into(s3525);
        b0.ascend_byte();
      }
    }
    let res3526 = s3515;
    rt.leave();
    res3526
}

fn r335(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3530 = b0.path().len();
    rt.enter();
    let mut s3527 = zp::Space::new();
    {
      let mut wz3528 = s3527.write_zipper();
      for h3529 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3529);
        let s3531 = r319(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz3528.join_map_into(s3531);
        b0.ascend_byte();
      }
      for h3532 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3532);
        let p3533 = zp::cat_path(&b0.path()[n0..d3530], b"\x01");
        let p3536 = zp::cat_path(b"\x01\x00\x01\x01", &p3533);
        let mut s3534 = zp::Space::new();
        {
          let mut wz3535 = s3534.write_zipper();
          wz3535.descend_to(&p3536);
          wz3535.set_val(());
          wz3535.ascend((&p3536).len());
          wz3535.join_map_into(b1.clone());
        }
        let s3537 = r351(rt, d3530 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p3533, &mut *b0, &s3534);
        wz3528.join_map_into(s3537);
        b0.ascend_byte();
      }
    }
    let res3538 = s3527;
    rt.leave();
    res3538
}

fn r336(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3542 = b0.path().len();
    rt.enter();
    let mut s3539 = zp::Space::new();
    {
      let mut wz3540 = s3539.write_zipper();
      for h3541 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3541);
        let s3543 = r336(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3540.join_map_into(s3543);
        b0.ascend_byte();
      }
      for h3544 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3544);
        let s3545 = r352(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3540.join_map_into(s3545);
        b0.ascend_byte();
      }
    }
    let res3546 = s3539;
    rt.leave();
    res3546
}

fn r337(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3550 = b0.path().len();
    rt.enter();
    let mut s3547 = zp::Space::new();
    {
      let mut wz3548 = s3547.write_zipper();
      for h3549 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3549);
        let s3551 = r337(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3548.join_map_into(s3551);
        b0.ascend_byte();
      }
      for h3552 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3552);
        let s3553 = r353(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3548.join_map_into(s3553);
        b0.ascend_byte();
      }
    }
    let res3554 = s3547;
    rt.leave();
    res3554
}

fn r338(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3558 = b0.path().len();
    rt.enter();
    let mut s3555 = zp::Space::new();
    {
      let mut wz3556 = s3555.write_zipper();
      for h3557 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3557);
        let s3559 = r338(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3556.join_map_into(s3559);
        b0.ascend_byte();
      }
      for h3560 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3560);
        let s3561 = r354(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3556.join_map_into(s3561);
        b0.ascend_byte();
      }
    }
    let res3562 = s3555;
    rt.leave();
    res3562
}

fn r339(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3566 = b0.path().len();
    rt.enter();
    let mut s3563 = zp::Space::new();
    {
      let mut wz3564 = s3563.write_zipper();
      for h3565 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3565);
        let s3567 = r339(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3564.join_map_into(s3567);
        b0.ascend_byte();
      }
      for h3568 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3568);
        let s3569 = r355(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3564.join_map_into(s3569);
        b0.ascend_byte();
      }
    }
    let res3570 = s3563;
    rt.leave();
    res3570
}

fn r340(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3574 = b0.path().len();
    rt.enter();
    let mut s3571 = zp::Space::new();
    {
      let mut wz3572 = s3571.write_zipper();
      for h3573 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3573);
        let s3575 = r340(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3572.join_map_into(s3575);
        b0.ascend_byte();
      }
      for h3576 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3576);
        let s3577 = r356(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3572.join_map_into(s3577);
        b0.ascend_byte();
      }
    }
    let res3578 = s3571;
    rt.leave();
    res3578
}

fn r341(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3582 = b0.path().len();
    rt.enter();
    let mut s3579 = zp::Space::new();
    {
      let mut wz3580 = s3579.write_zipper();
      for h3581 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3581);
        let s3583 = r341(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3580.join_map_into(s3583);
        b0.ascend_byte();
      }
      for h3584 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3584);
        let s3585 = r357(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3580.join_map_into(s3585);
        b0.ascend_byte();
      }
    }
    let res3586 = s3579;
    rt.leave();
    res3586
}

fn r342(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3590 = b0.path().len();
    rt.enter();
    let mut s3587 = zp::Space::new();
    {
      let mut wz3588 = s3587.write_zipper();
      for h3589 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3589);
        let s3591 = r342(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3588.join_map_into(s3591);
        b0.ascend_byte();
      }
      for h3592 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3592);
        let s3593 = r358(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3588.join_map_into(s3593);
        b0.ascend_byte();
      }
    }
    let res3594 = s3587;
    rt.leave();
    res3594
}

fn r343(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3598 = b0.path().len();
    rt.enter();
    let mut s3595 = zp::Space::new();
    {
      let mut wz3596 = s3595.write_zipper();
      for h3597 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3597);
        let s3599 = r343(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3596.join_map_into(s3599);
        b0.ascend_byte();
      }
      for h3600 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3600);
        let s3601 = r359(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3596.join_map_into(s3601);
        b0.ascend_byte();
      }
    }
    let res3602 = s3595;
    rt.leave();
    res3602
}

fn r344(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3606 = b0.path().len();
    rt.enter();
    let mut s3603 = zp::Space::new();
    {
      let mut wz3604 = s3603.write_zipper();
      for h3605 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3605);
        let s3607 = r344(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3604.join_map_into(s3607);
        b0.ascend_byte();
      }
      for h3608 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3608);
        let s3609 = r360(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3604.join_map_into(s3609);
        b0.ascend_byte();
      }
    }
    let res3610 = s3603;
    rt.leave();
    res3610
}

fn r345(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3614 = b0.path().len();
    rt.enter();
    let mut s3611 = zp::Space::new();
    {
      let mut wz3612 = s3611.write_zipper();
      for h3613 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3613);
        let s3615 = r345(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3612.join_map_into(s3615);
        b0.ascend_byte();
      }
      for h3616 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3616);
        let s3617 = r361(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3612.join_map_into(s3617);
        b0.ascend_byte();
      }
    }
    let res3618 = s3611;
    rt.leave();
    res3618
}

fn r346(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3622 = b0.path().len();
    rt.enter();
    let mut s3619 = zp::Space::new();
    {
      let mut wz3620 = s3619.write_zipper();
      for h3621 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3621);
        let s3623 = r346(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3620.join_map_into(s3623);
        b0.ascend_byte();
      }
      for h3624 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3624);
        let s3625 = r362(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3620.join_map_into(s3625);
        b0.ascend_byte();
      }
    }
    let res3626 = s3619;
    rt.leave();
    res3626
}

fn r347(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3630 = b0.path().len();
    rt.enter();
    let mut s3627 = zp::Space::new();
    {
      let mut wz3628 = s3627.write_zipper();
      for h3629 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3629);
        let s3631 = r347(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3628.join_map_into(s3631);
        b0.ascend_byte();
      }
      for h3632 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3632);
        let s3633 = r363(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3628.join_map_into(s3633);
        b0.ascend_byte();
      }
    }
    let res3634 = s3627;
    rt.leave();
    res3634
}

fn r348(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3638 = b0.path().len();
    rt.enter();
    let mut s3635 = zp::Space::new();
    {
      let mut wz3636 = s3635.write_zipper();
      for h3637 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3637);
        let s3639 = r348(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3636.join_map_into(s3639);
        b0.ascend_byte();
      }
      for h3640 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3640);
        let s3641 = r364(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3636.join_map_into(s3641);
        b0.ascend_byte();
      }
    }
    let res3642 = s3635;
    rt.leave();
    res3642
}

fn r349(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3646 = b0.path().len();
    rt.enter();
    let mut s3643 = zp::Space::new();
    {
      let mut wz3644 = s3643.write_zipper();
      for h3645 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3645);
        let s3647 = r349(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3644.join_map_into(s3647);
        b0.ascend_byte();
      }
      for h3648 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3648);
        let s3649 = r365(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3644.join_map_into(s3649);
        b0.ascend_byte();
      }
    }
    let res3650 = s3643;
    rt.leave();
    res3650
}

fn r350(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3654 = b0.path().len();
    rt.enter();
    let mut s3651 = zp::Space::new();
    {
      let mut wz3652 = s3651.write_zipper();
      for h3653 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3653);
        let s3655 = r350(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3652.join_map_into(s3655);
        b0.ascend_byte();
      }
      for h3656 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3656);
        let s3657 = r366(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3652.join_map_into(s3657);
        b0.ascend_byte();
      }
    }
    let res3658 = s3651;
    rt.leave();
    res3658
}

fn r351(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3662 = b0.path().len();
    rt.enter();
    let mut s3659 = zp::Space::new();
    {
      let mut wz3660 = s3659.write_zipper();
      for h3661 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3661);
        let s3663 = r351(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3660.join_map_into(s3663);
        b0.ascend_byte();
      }
      for h3664 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3664);
        let s3665 = r367(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3660.join_map_into(s3665);
        b0.ascend_byte();
      }
    }
    let res3666 = s3659;
    rt.leave();
    res3666
}

fn r352(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3670 = b0.path().len();
    rt.enter();
    let mut s3667 = zp::Space::new();
    {
      let mut wz3668 = s3667.write_zipper();
      for h3669 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3669);
        let s3671 = r336(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3668.join_map_into(s3671);
        b0.ascend_byte();
      }
      for h3672 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3672);
        let p3673 = zp::cat_path(&b0.path()[n0..d3670], b"\x01");
        let p3676 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3673);
        let mut s3674 = zp::Space::new();
        {
          let mut wz3675 = s3674.write_zipper();
          wz3675.descend_to(&p3676);
          wz3675.set_val(());
          wz3675.ascend((&p3676).len());
          wz3675.join_map_into(b1.clone());
        }
        let s3677 = r368(rt, d3670 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3673, &mut *b0, &s3674);
        wz3668.join_map_into(s3677);
        b0.ascend_byte();
      }
    }
    let res3678 = s3667;
    rt.leave();
    res3678
}

fn r353(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3682 = b0.path().len();
    rt.enter();
    let mut s3679 = zp::Space::new();
    {
      let mut wz3680 = s3679.write_zipper();
      for h3681 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3681);
        let s3683 = r337(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3680.join_map_into(s3683);
        b0.ascend_byte();
      }
      for h3684 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3684);
        let p3685 = zp::cat_path(&b0.path()[n0..d3682], b"\x01");
        let p3688 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3685);
        let mut s3686 = zp::Space::new();
        {
          let mut wz3687 = s3686.write_zipper();
          wz3687.descend_to(&p3688);
          wz3687.set_val(());
          wz3687.ascend((&p3688).len());
          wz3687.join_map_into(b1.clone());
        }
        let s3689 = r369(rt, d3682 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3685, &mut *b0, &s3686);
        wz3680.join_map_into(s3689);
        b0.ascend_byte();
      }
    }
    let res3690 = s3679;
    rt.leave();
    res3690
}

fn r354(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3694 = b0.path().len();
    rt.enter();
    let mut s3691 = zp::Space::new();
    {
      let mut wz3692 = s3691.write_zipper();
      for h3693 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3693);
        let s3695 = r338(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3692.join_map_into(s3695);
        b0.ascend_byte();
      }
      for h3696 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3696);
        let p3697 = zp::cat_path(&b0.path()[n0..d3694], b"\x01");
        let p3700 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3697);
        let mut s3698 = zp::Space::new();
        {
          let mut wz3699 = s3698.write_zipper();
          wz3699.descend_to(&p3700);
          wz3699.set_val(());
          wz3699.ascend((&p3700).len());
          wz3699.join_map_into(b1.clone());
        }
        let s3701 = r370(rt, d3694 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3697, &mut *b0, &s3698);
        wz3692.join_map_into(s3701);
        b0.ascend_byte();
      }
    }
    let res3702 = s3691;
    rt.leave();
    res3702
}

fn r355(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3706 = b0.path().len();
    rt.enter();
    let mut s3703 = zp::Space::new();
    {
      let mut wz3704 = s3703.write_zipper();
      for h3705 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3705);
        let s3707 = r339(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3704.join_map_into(s3707);
        b0.ascend_byte();
      }
      for h3708 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3708);
        let p3709 = zp::cat_path(&b0.path()[n0..d3706], b"\x01");
        let p3712 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3709);
        let mut s3710 = zp::Space::new();
        {
          let mut wz3711 = s3710.write_zipper();
          wz3711.descend_to(&p3712);
          wz3711.set_val(());
          wz3711.ascend((&p3712).len());
          wz3711.join_map_into(b1.clone());
        }
        let s3713 = r371(rt, d3706 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3709, &mut *b0, &s3710);
        wz3704.join_map_into(s3713);
        b0.ascend_byte();
      }
    }
    let res3714 = s3703;
    rt.leave();
    res3714
}

fn r356(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3718 = b0.path().len();
    rt.enter();
    let mut s3715 = zp::Space::new();
    {
      let mut wz3716 = s3715.write_zipper();
      for h3717 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3717);
        let s3719 = r340(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3716.join_map_into(s3719);
        b0.ascend_byte();
      }
      for h3720 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3720);
        let p3721 = zp::cat_path(&b0.path()[n0..d3718], b"\x01");
        let p3724 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3721);
        let mut s3722 = zp::Space::new();
        {
          let mut wz3723 = s3722.write_zipper();
          wz3723.descend_to(&p3724);
          wz3723.set_val(());
          wz3723.ascend((&p3724).len());
          wz3723.join_map_into(b1.clone());
        }
        let s3725 = r372(rt, d3718 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3721, &mut *b0, &s3722);
        wz3716.join_map_into(s3725);
        b0.ascend_byte();
      }
    }
    let res3726 = s3715;
    rt.leave();
    res3726
}

fn r357(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3730 = b0.path().len();
    rt.enter();
    let mut s3727 = zp::Space::new();
    {
      let mut wz3728 = s3727.write_zipper();
      for h3729 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3729);
        let s3731 = r341(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3728.join_map_into(s3731);
        b0.ascend_byte();
      }
      for h3732 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3732);
        let p3733 = zp::cat_path(&b0.path()[n0..d3730], b"\x01");
        let p3736 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3733);
        let mut s3734 = zp::Space::new();
        {
          let mut wz3735 = s3734.write_zipper();
          wz3735.descend_to(&p3736);
          wz3735.set_val(());
          wz3735.ascend((&p3736).len());
          wz3735.join_map_into(b1.clone());
        }
        let s3737 = r373(rt, d3730 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3733, &mut *b0, &s3734);
        wz3728.join_map_into(s3737);
        b0.ascend_byte();
      }
    }
    let res3738 = s3727;
    rt.leave();
    res3738
}

fn r358(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3742 = b0.path().len();
    rt.enter();
    let mut s3739 = zp::Space::new();
    {
      let mut wz3740 = s3739.write_zipper();
      for h3741 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3741);
        let s3743 = r342(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3740.join_map_into(s3743);
        b0.ascend_byte();
      }
      for h3744 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3744);
        let p3745 = zp::cat_path(&b0.path()[n0..d3742], b"\x01");
        let p3748 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3745);
        let mut s3746 = zp::Space::new();
        {
          let mut wz3747 = s3746.write_zipper();
          wz3747.descend_to(&p3748);
          wz3747.set_val(());
          wz3747.ascend((&p3748).len());
          wz3747.join_map_into(b1.clone());
        }
        let s3749 = r374(rt, d3742 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3745, &mut *b0, &s3746);
        wz3740.join_map_into(s3749);
        b0.ascend_byte();
      }
    }
    let res3750 = s3739;
    rt.leave();
    res3750
}

fn r359(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3754 = b0.path().len();
    rt.enter();
    let mut s3751 = zp::Space::new();
    {
      let mut wz3752 = s3751.write_zipper();
      for h3753 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3753);
        let s3755 = r343(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3752.join_map_into(s3755);
        b0.ascend_byte();
      }
      for h3756 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3756);
        let p3757 = zp::cat_path(&b0.path()[n0..d3754], b"\x01");
        let p3760 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3757);
        let mut s3758 = zp::Space::new();
        {
          let mut wz3759 = s3758.write_zipper();
          wz3759.descend_to(&p3760);
          wz3759.set_val(());
          wz3759.ascend((&p3760).len());
          wz3759.join_map_into(b1.clone());
        }
        let s3761 = r375(rt, d3754 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3757, &mut *b0, &s3758);
        wz3752.join_map_into(s3761);
        b0.ascend_byte();
      }
    }
    let res3762 = s3751;
    rt.leave();
    res3762
}

fn r360(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3766 = b0.path().len();
    rt.enter();
    let mut s3763 = zp::Space::new();
    {
      let mut wz3764 = s3763.write_zipper();
      for h3765 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3765);
        let s3767 = r344(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3764.join_map_into(s3767);
        b0.ascend_byte();
      }
      for h3768 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3768);
        let p3769 = zp::cat_path(&b0.path()[n0..d3766], b"\x01");
        let p3772 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3769);
        let mut s3770 = zp::Space::new();
        {
          let mut wz3771 = s3770.write_zipper();
          wz3771.descend_to(&p3772);
          wz3771.set_val(());
          wz3771.ascend((&p3772).len());
          wz3771.join_map_into(b1.clone());
        }
        let s3773 = r376(rt, d3766 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3769, &mut *b0, &s3770);
        wz3764.join_map_into(s3773);
        b0.ascend_byte();
      }
    }
    let res3774 = s3763;
    rt.leave();
    res3774
}

fn r361(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3778 = b0.path().len();
    rt.enter();
    let mut s3775 = zp::Space::new();
    {
      let mut wz3776 = s3775.write_zipper();
      for h3777 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3777);
        let s3779 = r345(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3776.join_map_into(s3779);
        b0.ascend_byte();
      }
      for h3780 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3780);
        let p3781 = zp::cat_path(&b0.path()[n0..d3778], b"\x01");
        let p3784 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p3781);
        let mut s3782 = zp::Space::new();
        {
          let mut wz3783 = s3782.write_zipper();
          wz3783.descend_to(&p3784);
          wz3783.set_val(());
          wz3783.ascend((&p3784).len());
          wz3783.join_map_into(b1.clone());
        }
        let s3785 = r377(rt, d3778 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3781, &mut *b0, &s3782);
        wz3776.join_map_into(s3785);
        b0.ascend_byte();
      }
    }
    let res3786 = s3775;
    rt.leave();
    res3786
}

fn r362(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3790 = b0.path().len();
    rt.enter();
    let mut s3787 = zp::Space::new();
    {
      let mut wz3788 = s3787.write_zipper();
      for h3789 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3789);
        let s3791 = r346(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3788.join_map_into(s3791);
        b0.ascend_byte();
      }
      for h3792 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3792);
        let p3793 = zp::cat_path(&b0.path()[n0..d3790], b"\x01");
        let p3796 = zp::cat_path(b"\x01\x01", &p3793);
        let mut s3794 = zp::Space::new();
        {
          let mut wz3795 = s3794.write_zipper();
          wz3795.descend_to(&p3796);
          wz3795.set_val(());
          wz3795.ascend((&p3796).len());
          wz3795.join_map_into(b1.clone());
        }
        let s3797 = r378(rt, d3790 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3793, &mut *b0, &s3794);
        wz3788.join_map_into(s3797);
        b0.ascend_byte();
      }
    }
    let res3798 = s3787;
    rt.leave();
    res3798
}

fn r363(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3802 = b0.path().len();
    rt.enter();
    let mut s3799 = zp::Space::new();
    {
      let mut wz3800 = s3799.write_zipper();
      for h3801 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3801);
        let s3803 = r347(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3800.join_map_into(s3803);
        b0.ascend_byte();
      }
      for h3804 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3804);
        let p3805 = zp::cat_path(&b0.path()[n0..d3802], b"\x01");
        let p3808 = zp::cat_path(b"\x01\x01", &p3805);
        let mut s3806 = zp::Space::new();
        {
          let mut wz3807 = s3806.write_zipper();
          wz3807.descend_to(&p3808);
          wz3807.set_val(());
          wz3807.ascend((&p3808).len());
          wz3807.join_map_into(b1.clone());
        }
        let s3809 = r379(rt, d3802 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3805, &mut *b0, &s3806);
        wz3800.join_map_into(s3809);
        b0.ascend_byte();
      }
    }
    let res3810 = s3799;
    rt.leave();
    res3810
}

fn r364(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3814 = b0.path().len();
    rt.enter();
    let mut s3811 = zp::Space::new();
    {
      let mut wz3812 = s3811.write_zipper();
      for h3813 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3813);
        let s3815 = r348(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3812.join_map_into(s3815);
        b0.ascend_byte();
      }
      for h3816 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3816);
        let p3817 = zp::cat_path(&b0.path()[n0..d3814], b"\x01");
        let p3820 = zp::cat_path(b"\x01\x01", &p3817);
        let mut s3818 = zp::Space::new();
        {
          let mut wz3819 = s3818.write_zipper();
          wz3819.descend_to(&p3820);
          wz3819.set_val(());
          wz3819.ascend((&p3820).len());
          wz3819.join_map_into(b1.clone());
        }
        let s3821 = r380(rt, d3814 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3817, &mut *b0, &s3818);
        wz3812.join_map_into(s3821);
        b0.ascend_byte();
      }
    }
    let res3822 = s3811;
    rt.leave();
    res3822
}

fn r365(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3826 = b0.path().len();
    rt.enter();
    let mut s3823 = zp::Space::new();
    {
      let mut wz3824 = s3823.write_zipper();
      for h3825 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3825);
        let s3827 = r349(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3824.join_map_into(s3827);
        b0.ascend_byte();
      }
      for h3828 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3828);
        let p3829 = zp::cat_path(&b0.path()[n0..d3826], b"\x01");
        let p3832 = zp::cat_path(b"\x01\x01", &p3829);
        let mut s3830 = zp::Space::new();
        {
          let mut wz3831 = s3830.write_zipper();
          wz3831.descend_to(&p3832);
          wz3831.set_val(());
          wz3831.ascend((&p3832).len());
          wz3831.join_map_into(b1.clone());
        }
        let s3833 = r381(rt, d3826 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3829, &mut *b0, &s3830);
        wz3824.join_map_into(s3833);
        b0.ascend_byte();
      }
    }
    let res3834 = s3823;
    rt.leave();
    res3834
}

fn r366(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3838 = b0.path().len();
    rt.enter();
    let mut s3835 = zp::Space::new();
    {
      let mut wz3836 = s3835.write_zipper();
      for h3837 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3837);
        let s3839 = r350(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3836.join_map_into(s3839);
        b0.ascend_byte();
      }
      for h3840 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3840);
        let p3841 = zp::cat_path(&b0.path()[n0..d3838], b"\x01");
        let p3844 = zp::cat_path(b"\x01\x01", &p3841);
        let mut s3842 = zp::Space::new();
        {
          let mut wz3843 = s3842.write_zipper();
          wz3843.descend_to(&p3844);
          wz3843.set_val(());
          wz3843.ascend((&p3844).len());
          wz3843.join_map_into(b1.clone());
        }
        let s3845 = r382(rt, d3838 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3841, &mut *b0, &s3842);
        wz3836.join_map_into(s3845);
        b0.ascend_byte();
      }
    }
    let res3846 = s3835;
    rt.leave();
    res3846
}

fn r367(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3850 = b0.path().len();
    rt.enter();
    let mut s3847 = zp::Space::new();
    {
      let mut wz3848 = s3847.write_zipper();
      for h3849 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3849);
        let s3851 = r351(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz3848.join_map_into(s3851);
        b0.ascend_byte();
      }
      for h3852 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3852);
        let p3853 = zp::cat_path(&b0.path()[n0..d3850], b"\x01");
        let p3856 = zp::cat_path(b"\x01\x01", &p3853);
        let mut s3854 = zp::Space::new();
        {
          let mut wz3855 = s3854.write_zipper();
          wz3855.descend_to(&p3856);
          wz3855.set_val(());
          wz3855.ascend((&p3856).len());
          wz3855.join_map_into(b1.clone());
        }
        let s3857 = r383(rt, d3850 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p3853, &mut *b0, &s3854);
        wz3848.join_map_into(s3857);
        b0.ascend_byte();
      }
    }
    let res3858 = s3847;
    rt.leave();
    res3858
}

fn r368(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3862 = b0.path().len();
    rt.enter();
    let mut s3859 = zp::Space::new();
    {
      let mut wz3860 = s3859.write_zipper();
      for h3861 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3861);
        let s3863 = r368(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3860.join_map_into(s3863);
        b0.ascend_byte();
      }
      for h3864 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3864);
        let s3865 = r384(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3860.join_map_into(s3865);
        b0.ascend_byte();
      }
    }
    let res3866 = s3859;
    rt.leave();
    res3866
}

fn r369(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3870 = b0.path().len();
    rt.enter();
    let mut s3867 = zp::Space::new();
    {
      let mut wz3868 = s3867.write_zipper();
      for h3869 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3869);
        let s3871 = r369(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3868.join_map_into(s3871);
        b0.ascend_byte();
      }
      for h3872 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3872);
        let s3873 = r385(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3868.join_map_into(s3873);
        b0.ascend_byte();
      }
    }
    let res3874 = s3867;
    rt.leave();
    res3874
}

fn r370(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3878 = b0.path().len();
    rt.enter();
    let mut s3875 = zp::Space::new();
    {
      let mut wz3876 = s3875.write_zipper();
      for h3877 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3877);
        let s3879 = r370(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3876.join_map_into(s3879);
        b0.ascend_byte();
      }
      for h3880 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3880);
        let s3881 = r386(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3876.join_map_into(s3881);
        b0.ascend_byte();
      }
    }
    let res3882 = s3875;
    rt.leave();
    res3882
}

fn r371(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3886 = b0.path().len();
    rt.enter();
    let mut s3883 = zp::Space::new();
    {
      let mut wz3884 = s3883.write_zipper();
      for h3885 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3885);
        let s3887 = r371(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3884.join_map_into(s3887);
        b0.ascend_byte();
      }
      for h3888 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3888);
        let s3889 = r387(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3884.join_map_into(s3889);
        b0.ascend_byte();
      }
    }
    let res3890 = s3883;
    rt.leave();
    res3890
}

fn r372(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3894 = b0.path().len();
    rt.enter();
    let mut s3891 = zp::Space::new();
    {
      let mut wz3892 = s3891.write_zipper();
      for h3893 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3893);
        let s3895 = r372(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3892.join_map_into(s3895);
        b0.ascend_byte();
      }
      for h3896 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3896);
        let s3897 = r388(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3892.join_map_into(s3897);
        b0.ascend_byte();
      }
    }
    let res3898 = s3891;
    rt.leave();
    res3898
}

fn r373(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3902 = b0.path().len();
    rt.enter();
    let mut s3899 = zp::Space::new();
    {
      let mut wz3900 = s3899.write_zipper();
      for h3901 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3901);
        let s3903 = r373(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3900.join_map_into(s3903);
        b0.ascend_byte();
      }
      for h3904 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3904);
        let s3905 = r389(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3900.join_map_into(s3905);
        b0.ascend_byte();
      }
    }
    let res3906 = s3899;
    rt.leave();
    res3906
}

fn r374(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3910 = b0.path().len();
    rt.enter();
    let mut s3907 = zp::Space::new();
    {
      let mut wz3908 = s3907.write_zipper();
      for h3909 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3909);
        let s3911 = r374(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3908.join_map_into(s3911);
        b0.ascend_byte();
      }
      for h3912 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3912);
        let s3913 = r390(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3908.join_map_into(s3913);
        b0.ascend_byte();
      }
    }
    let res3914 = s3907;
    rt.leave();
    res3914
}

fn r375(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3918 = b0.path().len();
    rt.enter();
    let mut s3915 = zp::Space::new();
    {
      let mut wz3916 = s3915.write_zipper();
      for h3917 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3917);
        let s3919 = r375(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3916.join_map_into(s3919);
        b0.ascend_byte();
      }
      for h3920 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3920);
        let s3921 = r391(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3916.join_map_into(s3921);
        b0.ascend_byte();
      }
    }
    let res3922 = s3915;
    rt.leave();
    res3922
}

fn r376(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3926 = b0.path().len();
    rt.enter();
    let mut s3923 = zp::Space::new();
    {
      let mut wz3924 = s3923.write_zipper();
      for h3925 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3925);
        let s3927 = r376(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3924.join_map_into(s3927);
        b0.ascend_byte();
      }
      for h3928 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3928);
        let s3929 = r392(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3924.join_map_into(s3929);
        b0.ascend_byte();
      }
    }
    let res3930 = s3923;
    rt.leave();
    res3930
}

fn r377(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3934 = b0.path().len();
    rt.enter();
    let mut s3931 = zp::Space::new();
    {
      let mut wz3932 = s3931.write_zipper();
      for h3933 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3933);
        let s3935 = r377(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3932.join_map_into(s3935);
        b0.ascend_byte();
      }
      for h3936 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3936);
        let s3937 = r393(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3932.join_map_into(s3937);
        b0.ascend_byte();
      }
    }
    let res3938 = s3931;
    rt.leave();
    res3938
}

fn r378(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3942 = b0.path().len();
    rt.enter();
    let mut s3939 = zp::Space::new();
    {
      let mut wz3940 = s3939.write_zipper();
      for h3941 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3941);
        let s3943 = r378(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3940.join_map_into(s3943);
        b0.ascend_byte();
      }
      for h3944 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3944);
        let s3945 = r394(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3940.join_map_into(s3945);
        b0.ascend_byte();
      }
    }
    let res3946 = s3939;
    rt.leave();
    res3946
}

fn r379(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3950 = b0.path().len();
    rt.enter();
    let mut s3947 = zp::Space::new();
    {
      let mut wz3948 = s3947.write_zipper();
      for h3949 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3949);
        let s3951 = r379(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3948.join_map_into(s3951);
        b0.ascend_byte();
      }
      for h3952 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3952);
        let s3953 = r395(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3948.join_map_into(s3953);
        b0.ascend_byte();
      }
    }
    let res3954 = s3947;
    rt.leave();
    res3954
}

fn r380(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3958 = b0.path().len();
    rt.enter();
    let mut s3955 = zp::Space::new();
    {
      let mut wz3956 = s3955.write_zipper();
      for h3957 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3957);
        let s3959 = r380(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3956.join_map_into(s3959);
        b0.ascend_byte();
      }
      for h3960 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3960);
        let s3961 = r396(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3956.join_map_into(s3961);
        b0.ascend_byte();
      }
    }
    let res3962 = s3955;
    rt.leave();
    res3962
}

fn r381(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3966 = b0.path().len();
    rt.enter();
    let mut s3963 = zp::Space::new();
    {
      let mut wz3964 = s3963.write_zipper();
      for h3965 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3965);
        let s3967 = r381(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3964.join_map_into(s3967);
        b0.ascend_byte();
      }
      for h3968 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3968);
        let s3969 = r397(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3964.join_map_into(s3969);
        b0.ascend_byte();
      }
    }
    let res3970 = s3963;
    rt.leave();
    res3970
}

fn r382(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3974 = b0.path().len();
    rt.enter();
    let mut s3971 = zp::Space::new();
    {
      let mut wz3972 = s3971.write_zipper();
      for h3973 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3973);
        let s3975 = r382(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3972.join_map_into(s3975);
        b0.ascend_byte();
      }
      for h3976 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3976);
        let s3977 = r398(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3972.join_map_into(s3977);
        b0.ascend_byte();
      }
    }
    let res3978 = s3971;
    rt.leave();
    res3978
}

fn r383(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3982 = b0.path().len();
    rt.enter();
    let mut s3979 = zp::Space::new();
    {
      let mut wz3980 = s3979.write_zipper();
      for h3981 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3981);
        let s3983 = r383(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3980.join_map_into(s3983);
        b0.ascend_byte();
      }
      for h3984 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3984);
        let s3985 = r399(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3980.join_map_into(s3985);
        b0.ascend_byte();
      }
    }
    let res3986 = s3979;
    rt.leave();
    res3986
}

fn r384(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3990 = b0.path().len();
    rt.enter();
    let mut s3987 = zp::Space::new();
    {
      let mut wz3988 = s3987.write_zipper();
      for h3989 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3989);
        let s3991 = r368(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz3988.join_map_into(s3991);
        b0.ascend_byte();
      }
      for h3992 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3992);
        let p3993 = zp::cat_path(&b0.path()[n0..d3990], b"\x01");
        let p3996 = zp::cat_path(b"\x00\x01\x01", &p3993);
        let mut s3994 = zp::Space::new();
        {
          let mut wz3995 = s3994.write_zipper();
          wz3995.descend_to(&p3996);
          wz3995.set_val(());
          wz3995.ascend((&p3996).len());
          wz3995.join_map_into(b1.clone());
        }
        let s3997 = r400(rt, d3990 + 1, a1, a2, &p3993, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s3994);
        wz3988.join_map_into(s3997);
        b0.ascend_byte();
      }
    }
    let res3998 = s3987;
    rt.leave();
    res3998
}

fn r385(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4002 = b0.path().len();
    rt.enter();
    let mut s3999 = zp::Space::new();
    {
      let mut wz4000 = s3999.write_zipper();
      for h4001 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4001);
        let s4003 = r369(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4000.join_map_into(s4003);
        b0.ascend_byte();
      }
      for h4004 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4004);
        let p4005 = zp::cat_path(&b0.path()[n0..d4002], b"\x01");
        let p4008 = zp::cat_path(b"\x00\x01\x01", &p4005);
        let mut s4006 = zp::Space::new();
        {
          let mut wz4007 = s4006.write_zipper();
          wz4007.descend_to(&p4008);
          wz4007.set_val(());
          wz4007.ascend((&p4008).len());
          wz4007.join_map_into(b1.clone());
        }
        let s4009 = r401(rt, d4002 + 1, a1, a2, &p4005, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4006);
        wz4000.join_map_into(s4009);
        b0.ascend_byte();
      }
    }
    let res4010 = s3999;
    rt.leave();
    res4010
}

fn r386(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4014 = b0.path().len();
    rt.enter();
    let mut s4011 = zp::Space::new();
    {
      let mut wz4012 = s4011.write_zipper();
      for h4013 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4013);
        let s4015 = r370(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4012.join_map_into(s4015);
        b0.ascend_byte();
      }
      for h4016 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4016);
        let p4017 = zp::cat_path(&b0.path()[n0..d4014], b"\x01");
        let p4020 = zp::cat_path(b"\x00\x01\x01", &p4017);
        let mut s4018 = zp::Space::new();
        {
          let mut wz4019 = s4018.write_zipper();
          wz4019.descend_to(&p4020);
          wz4019.set_val(());
          wz4019.ascend((&p4020).len());
          wz4019.join_map_into(b1.clone());
        }
        let s4021 = r402(rt, d4014 + 1, a1, a2, &p4017, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4018);
        wz4012.join_map_into(s4021);
        b0.ascend_byte();
      }
    }
    let res4022 = s4011;
    rt.leave();
    res4022
}

fn r387(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4026 = b0.path().len();
    rt.enter();
    let mut s4023 = zp::Space::new();
    {
      let mut wz4024 = s4023.write_zipper();
      for h4025 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4025);
        let s4027 = r371(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4024.join_map_into(s4027);
        b0.ascend_byte();
      }
      for h4028 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4028);
        let p4029 = zp::cat_path(&b0.path()[n0..d4026], b"\x01");
        let p4032 = zp::cat_path(b"\x00\x01\x01", &p4029);
        let mut s4030 = zp::Space::new();
        {
          let mut wz4031 = s4030.write_zipper();
          wz4031.descend_to(&p4032);
          wz4031.set_val(());
          wz4031.ascend((&p4032).len());
          wz4031.join_map_into(b1.clone());
        }
        let s4033 = r403(rt, d4026 + 1, a1, a2, &p4029, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4030);
        wz4024.join_map_into(s4033);
        b0.ascend_byte();
      }
    }
    let res4034 = s4023;
    rt.leave();
    res4034
}

fn r388(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4038 = b0.path().len();
    rt.enter();
    let mut s4035 = zp::Space::new();
    {
      let mut wz4036 = s4035.write_zipper();
      for h4037 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4037);
        let s4039 = r372(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4036.join_map_into(s4039);
        b0.ascend_byte();
      }
      for h4040 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4040);
        let p4041 = zp::cat_path(&b0.path()[n0..d4038], b"\x01");
        let p4044 = zp::cat_path(b"\x00\x01\x01", &p4041);
        let mut s4042 = zp::Space::new();
        {
          let mut wz4043 = s4042.write_zipper();
          wz4043.descend_to(&p4044);
          wz4043.set_val(());
          wz4043.ascend((&p4044).len());
          wz4043.join_map_into(b1.clone());
        }
        let s4045 = r404(rt, d4038 + 1, a1, a2, &p4041, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4042);
        wz4036.join_map_into(s4045);
        b0.ascend_byte();
      }
    }
    let res4046 = s4035;
    rt.leave();
    res4046
}

fn r389(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4050 = b0.path().len();
    rt.enter();
    let mut s4047 = zp::Space::new();
    {
      let mut wz4048 = s4047.write_zipper();
      for h4049 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4049);
        let s4051 = r373(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4048.join_map_into(s4051);
        b0.ascend_byte();
      }
      for h4052 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4052);
        let p4053 = zp::cat_path(&b0.path()[n0..d4050], b"\x01");
        let p4056 = zp::cat_path(b"\x00\x01\x01", &p4053);
        let mut s4054 = zp::Space::new();
        {
          let mut wz4055 = s4054.write_zipper();
          wz4055.descend_to(&p4056);
          wz4055.set_val(());
          wz4055.ascend((&p4056).len());
          wz4055.join_map_into(b1.clone());
        }
        let s4057 = r405(rt, d4050 + 1, a1, a2, &p4053, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4054);
        wz4048.join_map_into(s4057);
        b0.ascend_byte();
      }
    }
    let res4058 = s4047;
    rt.leave();
    res4058
}

fn r390(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4062 = b0.path().len();
    rt.enter();
    let mut s4059 = zp::Space::new();
    {
      let mut wz4060 = s4059.write_zipper();
      for h4061 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4061);
        let s4063 = r374(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4060.join_map_into(s4063);
        b0.ascend_byte();
      }
      for h4064 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4064);
        let p4065 = zp::cat_path(&b0.path()[n0..d4062], b"\x01");
        let p4068 = zp::cat_path(b"\x00\x01\x01", &p4065);
        let mut s4066 = zp::Space::new();
        {
          let mut wz4067 = s4066.write_zipper();
          wz4067.descend_to(&p4068);
          wz4067.set_val(());
          wz4067.ascend((&p4068).len());
          wz4067.join_map_into(b1.clone());
        }
        let s4069 = r406(rt, d4062 + 1, a1, a2, &p4065, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4066);
        wz4060.join_map_into(s4069);
        b0.ascend_byte();
      }
    }
    let res4070 = s4059;
    rt.leave();
    res4070
}

fn r391(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4074 = b0.path().len();
    rt.enter();
    let mut s4071 = zp::Space::new();
    {
      let mut wz4072 = s4071.write_zipper();
      for h4073 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4073);
        let s4075 = r375(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4072.join_map_into(s4075);
        b0.ascend_byte();
      }
      for h4076 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4076);
        let p4077 = zp::cat_path(&b0.path()[n0..d4074], b"\x01");
        let p4080 = zp::cat_path(b"\x00\x01\x01", &p4077);
        let mut s4078 = zp::Space::new();
        {
          let mut wz4079 = s4078.write_zipper();
          wz4079.descend_to(&p4080);
          wz4079.set_val(());
          wz4079.ascend((&p4080).len());
          wz4079.join_map_into(b1.clone());
        }
        let s4081 = r407(rt, d4074 + 1, a1, a2, &p4077, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4078);
        wz4072.join_map_into(s4081);
        b0.ascend_byte();
      }
    }
    let res4082 = s4071;
    rt.leave();
    res4082
}

fn r392(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4086 = b0.path().len();
    rt.enter();
    let mut s4083 = zp::Space::new();
    {
      let mut wz4084 = s4083.write_zipper();
      for h4085 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4085);
        let s4087 = r376(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4084.join_map_into(s4087);
        b0.ascend_byte();
      }
      for h4088 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4088);
        let p4089 = zp::cat_path(&b0.path()[n0..d4086], b"\x01");
        let p4092 = zp::cat_path(b"\x00\x01\x01", &p4089);
        let mut s4090 = zp::Space::new();
        {
          let mut wz4091 = s4090.write_zipper();
          wz4091.descend_to(&p4092);
          wz4091.set_val(());
          wz4091.ascend((&p4092).len());
          wz4091.join_map_into(b1.clone());
        }
        let s4093 = r408(rt, d4086 + 1, a1, a2, &p4089, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4090);
        wz4084.join_map_into(s4093);
        b0.ascend_byte();
      }
    }
    let res4094 = s4083;
    rt.leave();
    res4094
}

fn r393(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4098 = b0.path().len();
    rt.enter();
    let mut s4095 = zp::Space::new();
    {
      let mut wz4096 = s4095.write_zipper();
      for h4097 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4097);
        let s4099 = r377(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4096.join_map_into(s4099);
        b0.ascend_byte();
      }
      for h4100 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4100);
        let p4101 = zp::cat_path(&b0.path()[n0..d4098], b"\x01");
        let p4104 = zp::cat_path(b"\x00\x01\x01", &p4101);
        let mut s4102 = zp::Space::new();
        {
          let mut wz4103 = s4102.write_zipper();
          wz4103.descend_to(&p4104);
          wz4103.set_val(());
          wz4103.ascend((&p4104).len());
          wz4103.join_map_into(b1.clone());
        }
        let s4105 = r409(rt, d4098 + 1, a1, a2, &p4101, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4102);
        wz4096.join_map_into(s4105);
        b0.ascend_byte();
      }
    }
    let res4106 = s4095;
    rt.leave();
    res4106
}

fn r394(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4110 = b0.path().len();
    rt.enter();
    let mut s4107 = zp::Space::new();
    {
      let mut wz4108 = s4107.write_zipper();
      for h4109 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4109);
        let s4111 = r378(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4108.join_map_into(s4111);
        b0.ascend_byte();
      }
      for h4112 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4112);
        let p4113 = zp::cat_path(&b0.path()[n0..d4110], b"\x01");
        let p4116 = zp::cat_path(b"\x00\x01\x01", &p4113);
        let mut s4114 = zp::Space::new();
        {
          let mut wz4115 = s4114.write_zipper();
          wz4115.descend_to(&p4116);
          wz4115.set_val(());
          wz4115.ascend((&p4116).len());
          wz4115.join_map_into(b1.clone());
        }
        let s4117 = r410(rt, d4110 + 1, a1, a2, &p4113, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4114);
        wz4108.join_map_into(s4117);
        b0.ascend_byte();
      }
    }
    let res4118 = s4107;
    rt.leave();
    res4118
}

fn r395(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4122 = b0.path().len();
    rt.enter();
    let mut s4119 = zp::Space::new();
    {
      let mut wz4120 = s4119.write_zipper();
      for h4121 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4121);
        let s4123 = r379(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4120.join_map_into(s4123);
        b0.ascend_byte();
      }
      for h4124 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4124);
        let p4125 = zp::cat_path(&b0.path()[n0..d4122], b"\x01");
        let p4128 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p4125);
        let mut s4126 = zp::Space::new();
        {
          let mut wz4127 = s4126.write_zipper();
          wz4127.descend_to(&p4128);
          wz4127.set_val(());
          wz4127.ascend((&p4128).len());
          wz4127.join_map_into(b1.clone());
        }
        let s4129 = r411(rt, d4122 + 1, a1, a2, &p4125, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4126);
        wz4120.join_map_into(s4129);
        b0.ascend_byte();
      }
    }
    let res4130 = s4119;
    rt.leave();
    res4130
}

fn r396(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4134 = b0.path().len();
    rt.enter();
    let mut s4131 = zp::Space::new();
    {
      let mut wz4132 = s4131.write_zipper();
      for h4133 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4133);
        let s4135 = r380(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4132.join_map_into(s4135);
        b0.ascend_byte();
      }
      for h4136 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4136);
        let p4137 = zp::cat_path(&b0.path()[n0..d4134], b"\x01");
        let p4140 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p4137);
        let mut s4138 = zp::Space::new();
        {
          let mut wz4139 = s4138.write_zipper();
          wz4139.descend_to(&p4140);
          wz4139.set_val(());
          wz4139.ascend((&p4140).len());
          wz4139.join_map_into(b1.clone());
        }
        let s4141 = r412(rt, d4134 + 1, a1, a2, &p4137, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4138);
        wz4132.join_map_into(s4141);
        b0.ascend_byte();
      }
    }
    let res4142 = s4131;
    rt.leave();
    res4142
}

fn r397(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4146 = b0.path().len();
    rt.enter();
    let mut s4143 = zp::Space::new();
    {
      let mut wz4144 = s4143.write_zipper();
      for h4145 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4145);
        let s4147 = r381(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4144.join_map_into(s4147);
        b0.ascend_byte();
      }
      for h4148 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4148);
        let p4149 = zp::cat_path(&b0.path()[n0..d4146], b"\x01");
        let p4152 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p4149);
        let mut s4150 = zp::Space::new();
        {
          let mut wz4151 = s4150.write_zipper();
          wz4151.descend_to(&p4152);
          wz4151.set_val(());
          wz4151.ascend((&p4152).len());
          wz4151.join_map_into(b1.clone());
        }
        let s4153 = r413(rt, d4146 + 1, a1, a2, &p4149, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4150);
        wz4144.join_map_into(s4153);
        b0.ascend_byte();
      }
    }
    let res4154 = s4143;
    rt.leave();
    res4154
}

fn r398(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4158 = b0.path().len();
    rt.enter();
    let mut s4155 = zp::Space::new();
    {
      let mut wz4156 = s4155.write_zipper();
      for h4157 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4157);
        let s4159 = r382(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4156.join_map_into(s4159);
        b0.ascend_byte();
      }
      for h4160 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4160);
        let p4161 = zp::cat_path(&b0.path()[n0..d4158], b"\x01");
        let p4164 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p4161);
        let mut s4162 = zp::Space::new();
        {
          let mut wz4163 = s4162.write_zipper();
          wz4163.descend_to(&p4164);
          wz4163.set_val(());
          wz4163.ascend((&p4164).len());
          wz4163.join_map_into(b1.clone());
        }
        let s4165 = r414(rt, d4158 + 1, a1, a2, &p4161, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4162);
        wz4156.join_map_into(s4165);
        b0.ascend_byte();
      }
    }
    let res4166 = s4155;
    rt.leave();
    res4166
}

fn r399(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4170 = b0.path().len();
    rt.enter();
    let mut s4167 = zp::Space::new();
    {
      let mut wz4168 = s4167.write_zipper();
      for h4169 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4169);
        let s4171 = r383(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz4168.join_map_into(s4171);
        b0.ascend_byte();
      }
      for h4172 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4172);
        let p4173 = zp::cat_path(&b0.path()[n0..d4170], b"\x01");
        let p4176 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p4173);
        let mut s4174 = zp::Space::new();
        {
          let mut wz4175 = s4174.write_zipper();
          wz4175.descend_to(&p4176);
          wz4175.set_val(());
          wz4175.ascend((&p4176).len());
          wz4175.join_map_into(b1.clone());
        }
        let s4177 = r415(rt, d4170 + 1, a1, a2, &p4173, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s4174);
        wz4168.join_map_into(s4177);
        b0.ascend_byte();
      }
    }
    let res4178 = s4167;
    rt.leave();
    res4178
}

fn r400(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4182 = b0.path().len();
    rt.enter();
    let mut s4179 = zp::Space::new();
    {
      let mut wz4180 = s4179.write_zipper();
      for h4181 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4181);
        let s4183 = r400(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4180.join_map_into(s4183);
        b0.ascend_byte();
      }
      for h4184 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4184);
        let s4185 = r416(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4180.join_map_into(s4185);
        b0.ascend_byte();
      }
    }
    let res4186 = s4179;
    rt.leave();
    res4186
}

fn r401(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4190 = b0.path().len();
    rt.enter();
    let mut s4187 = zp::Space::new();
    {
      let mut wz4188 = s4187.write_zipper();
      for h4189 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4189);
        let s4191 = r401(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4188.join_map_into(s4191);
        b0.ascend_byte();
      }
      for h4192 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4192);
        let s4193 = r417(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4188.join_map_into(s4193);
        b0.ascend_byte();
      }
    }
    let res4194 = s4187;
    rt.leave();
    res4194
}

fn r402(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4198 = b0.path().len();
    rt.enter();
    let mut s4195 = zp::Space::new();
    {
      let mut wz4196 = s4195.write_zipper();
      for h4197 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4197);
        let s4199 = r402(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4196.join_map_into(s4199);
        b0.ascend_byte();
      }
      for h4200 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4200);
        let s4201 = r418(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4196.join_map_into(s4201);
        b0.ascend_byte();
      }
    }
    let res4202 = s4195;
    rt.leave();
    res4202
}

fn r403(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4206 = b0.path().len();
    rt.enter();
    let mut s4203 = zp::Space::new();
    {
      let mut wz4204 = s4203.write_zipper();
      for h4205 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4205);
        let s4207 = r403(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4204.join_map_into(s4207);
        b0.ascend_byte();
      }
      for h4208 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4208);
        let s4209 = r419(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4204.join_map_into(s4209);
        b0.ascend_byte();
      }
    }
    let res4210 = s4203;
    rt.leave();
    res4210
}

fn r404(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4214 = b0.path().len();
    rt.enter();
    let mut s4211 = zp::Space::new();
    {
      let mut wz4212 = s4211.write_zipper();
      for h4213 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4213);
        let s4215 = r404(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4212.join_map_into(s4215);
        b0.ascend_byte();
      }
      for h4216 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4216);
        let s4217 = r420(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4212.join_map_into(s4217);
        b0.ascend_byte();
      }
    }
    let res4218 = s4211;
    rt.leave();
    res4218
}

fn r405(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4222 = b0.path().len();
    rt.enter();
    let mut s4219 = zp::Space::new();
    {
      let mut wz4220 = s4219.write_zipper();
      for h4221 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4221);
        let s4223 = r405(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4220.join_map_into(s4223);
        b0.ascend_byte();
      }
      for h4224 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4224);
        let s4225 = r421(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4220.join_map_into(s4225);
        b0.ascend_byte();
      }
    }
    let res4226 = s4219;
    rt.leave();
    res4226
}

fn r406(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4230 = b0.path().len();
    rt.enter();
    let mut s4227 = zp::Space::new();
    {
      let mut wz4228 = s4227.write_zipper();
      for h4229 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4229);
        let s4231 = r406(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4228.join_map_into(s4231);
        b0.ascend_byte();
      }
      for h4232 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4232);
        let s4233 = r422(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4228.join_map_into(s4233);
        b0.ascend_byte();
      }
    }
    let res4234 = s4227;
    rt.leave();
    res4234
}

fn r407(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4238 = b0.path().len();
    rt.enter();
    let mut s4235 = zp::Space::new();
    {
      let mut wz4236 = s4235.write_zipper();
      for h4237 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4237);
        let s4239 = r407(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4236.join_map_into(s4239);
        b0.ascend_byte();
      }
      for h4240 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4240);
        let s4241 = r423(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4236.join_map_into(s4241);
        b0.ascend_byte();
      }
    }
    let res4242 = s4235;
    rt.leave();
    res4242
}

fn r408(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4246 = b0.path().len();
    rt.enter();
    let mut s4243 = zp::Space::new();
    {
      let mut wz4244 = s4243.write_zipper();
      for h4245 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4245);
        let s4247 = r408(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4244.join_map_into(s4247);
        b0.ascend_byte();
      }
      for h4248 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4248);
        let s4249 = r424(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4244.join_map_into(s4249);
        b0.ascend_byte();
      }
    }
    let res4250 = s4243;
    rt.leave();
    res4250
}

fn r409(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4254 = b0.path().len();
    rt.enter();
    let mut s4251 = zp::Space::new();
    {
      let mut wz4252 = s4251.write_zipper();
      for h4253 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4253);
        let s4255 = r409(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4252.join_map_into(s4255);
        b0.ascend_byte();
      }
      for h4256 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4256);
        let s4257 = r425(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4252.join_map_into(s4257);
        b0.ascend_byte();
      }
    }
    let res4258 = s4251;
    rt.leave();
    res4258
}

fn r410(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4262 = b0.path().len();
    rt.enter();
    let mut s4259 = zp::Space::new();
    {
      let mut wz4260 = s4259.write_zipper();
      for h4261 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4261);
        let s4263 = r410(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4260.join_map_into(s4263);
        b0.ascend_byte();
      }
      for h4264 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4264);
        let s4265 = r426(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4260.join_map_into(s4265);
        b0.ascend_byte();
      }
    }
    let res4266 = s4259;
    rt.leave();
    res4266
}

fn r411(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4270 = b0.path().len();
    rt.enter();
    let mut s4267 = zp::Space::new();
    {
      let mut wz4268 = s4267.write_zipper();
      for h4269 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4269);
        let s4271 = r411(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4268.join_map_into(s4271);
        b0.ascend_byte();
      }
      for h4272 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4272);
        let s4273 = r427(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4268.join_map_into(s4273);
        b0.ascend_byte();
      }
    }
    let res4274 = s4267;
    rt.leave();
    res4274
}

fn r412(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4278 = b0.path().len();
    rt.enter();
    let mut s4275 = zp::Space::new();
    {
      let mut wz4276 = s4275.write_zipper();
      for h4277 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4277);
        let s4279 = r412(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4276.join_map_into(s4279);
        b0.ascend_byte();
      }
      for h4280 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4280);
        let s4281 = r428(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4276.join_map_into(s4281);
        b0.ascend_byte();
      }
    }
    let res4282 = s4275;
    rt.leave();
    res4282
}

fn r413(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4286 = b0.path().len();
    rt.enter();
    let mut s4283 = zp::Space::new();
    {
      let mut wz4284 = s4283.write_zipper();
      for h4285 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4285);
        let s4287 = r413(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4284.join_map_into(s4287);
        b0.ascend_byte();
      }
      for h4288 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4288);
        let s4289 = r429(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4284.join_map_into(s4289);
        b0.ascend_byte();
      }
    }
    let res4290 = s4283;
    rt.leave();
    res4290
}

fn r414(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4294 = b0.path().len();
    rt.enter();
    let mut s4291 = zp::Space::new();
    {
      let mut wz4292 = s4291.write_zipper();
      for h4293 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4293);
        let s4295 = r414(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4292.join_map_into(s4295);
        b0.ascend_byte();
      }
      for h4296 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4296);
        let s4297 = r430(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4292.join_map_into(s4297);
        b0.ascend_byte();
      }
    }
    let res4298 = s4291;
    rt.leave();
    res4298
}

fn r415(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4302 = b0.path().len();
    rt.enter();
    let mut s4299 = zp::Space::new();
    {
      let mut wz4300 = s4299.write_zipper();
      for h4301 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4301);
        let s4303 = r415(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4300.join_map_into(s4303);
        b0.ascend_byte();
      }
      for h4304 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4304);
        let s4305 = r431(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4300.join_map_into(s4305);
        b0.ascend_byte();
      }
    }
    let res4306 = s4299;
    rt.leave();
    res4306
}

fn r416(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4310 = b0.path().len();
    rt.enter();
    let mut s4307 = zp::Space::new();
    {
      let mut wz4308 = s4307.write_zipper();
      for h4309 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4309);
        let s4311 = r400(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4308.join_map_into(s4311);
        b0.ascend_byte();
      }
      for h4312 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4312);
        let p4313 = zp::cat_path(&b0.path()[n0..d4310], b"\x01");
        let p4316 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4313);
        let mut s4314 = zp::Space::new();
        {
          let mut wz4315 = s4314.write_zipper();
          wz4315.descend_to(&p4316);
          wz4315.set_val(());
          wz4315.ascend((&p4316).len());
          wz4315.join_map_into(b1.clone());
        }
        let s4317 = r432(rt, d4310 + 1, a1, a2, a3, &p4313, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4314);
        wz4308.join_map_into(s4317);
        b0.ascend_byte();
      }
    }
    let res4318 = s4307;
    rt.leave();
    res4318
}

fn r417(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4322 = b0.path().len();
    rt.enter();
    let mut s4319 = zp::Space::new();
    {
      let mut wz4320 = s4319.write_zipper();
      for h4321 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4321);
        let s4323 = r401(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4320.join_map_into(s4323);
        b0.ascend_byte();
      }
      for h4324 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4324);
        let p4325 = zp::cat_path(&b0.path()[n0..d4322], b"\x01");
        let p4328 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4325);
        let mut s4326 = zp::Space::new();
        {
          let mut wz4327 = s4326.write_zipper();
          wz4327.descend_to(&p4328);
          wz4327.set_val(());
          wz4327.ascend((&p4328).len());
          wz4327.join_map_into(b1.clone());
        }
        let s4329 = r433(rt, d4322 + 1, a1, a2, a3, &p4325, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4326);
        wz4320.join_map_into(s4329);
        b0.ascend_byte();
      }
    }
    let res4330 = s4319;
    rt.leave();
    res4330
}

fn r418(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4334 = b0.path().len();
    rt.enter();
    let mut s4331 = zp::Space::new();
    {
      let mut wz4332 = s4331.write_zipper();
      for h4333 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4333);
        let s4335 = r402(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4332.join_map_into(s4335);
        b0.ascend_byte();
      }
      for h4336 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4336);
        let p4337 = zp::cat_path(&b0.path()[n0..d4334], b"\x01");
        let p4340 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4337);
        let mut s4338 = zp::Space::new();
        {
          let mut wz4339 = s4338.write_zipper();
          wz4339.descend_to(&p4340);
          wz4339.set_val(());
          wz4339.ascend((&p4340).len());
          wz4339.join_map_into(b1.clone());
        }
        let s4341 = r434(rt, d4334 + 1, a1, a2, a3, &p4337, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4338);
        wz4332.join_map_into(s4341);
        b0.ascend_byte();
      }
    }
    let res4342 = s4331;
    rt.leave();
    res4342
}

fn r419(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4346 = b0.path().len();
    rt.enter();
    let mut s4343 = zp::Space::new();
    {
      let mut wz4344 = s4343.write_zipper();
      for h4345 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4345);
        let s4347 = r403(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4344.join_map_into(s4347);
        b0.ascend_byte();
      }
      for h4348 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4348);
        let p4349 = zp::cat_path(&b0.path()[n0..d4346], b"\x01");
        let p4352 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4349);
        let mut s4350 = zp::Space::new();
        {
          let mut wz4351 = s4350.write_zipper();
          wz4351.descend_to(&p4352);
          wz4351.set_val(());
          wz4351.ascend((&p4352).len());
          wz4351.join_map_into(b1.clone());
        }
        let s4353 = r435(rt, d4346 + 1, a1, a2, a3, &p4349, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4350);
        wz4344.join_map_into(s4353);
        b0.ascend_byte();
      }
    }
    let res4354 = s4343;
    rt.leave();
    res4354
}

fn r420(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4358 = b0.path().len();
    rt.enter();
    let mut s4355 = zp::Space::new();
    {
      let mut wz4356 = s4355.write_zipper();
      for h4357 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4357);
        let s4359 = r404(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4356.join_map_into(s4359);
        b0.ascend_byte();
      }
      for h4360 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4360);
        let p4361 = zp::cat_path(&b0.path()[n0..d4358], b"\x01");
        let p4364 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4361);
        let mut s4362 = zp::Space::new();
        {
          let mut wz4363 = s4362.write_zipper();
          wz4363.descend_to(&p4364);
          wz4363.set_val(());
          wz4363.ascend((&p4364).len());
          wz4363.join_map_into(b1.clone());
        }
        let s4365 = r436(rt, d4358 + 1, a1, a2, a3, &p4361, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4362);
        wz4356.join_map_into(s4365);
        b0.ascend_byte();
      }
    }
    let res4366 = s4355;
    rt.leave();
    res4366
}

fn r421(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4370 = b0.path().len();
    rt.enter();
    let mut s4367 = zp::Space::new();
    {
      let mut wz4368 = s4367.write_zipper();
      for h4369 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4369);
        let s4371 = r405(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4368.join_map_into(s4371);
        b0.ascend_byte();
      }
      for h4372 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4372);
        let p4373 = zp::cat_path(&b0.path()[n0..d4370], b"\x01");
        let p4376 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4373);
        let mut s4374 = zp::Space::new();
        {
          let mut wz4375 = s4374.write_zipper();
          wz4375.descend_to(&p4376);
          wz4375.set_val(());
          wz4375.ascend((&p4376).len());
          wz4375.join_map_into(b1.clone());
        }
        let s4377 = r437(rt, d4370 + 1, a1, a2, a3, &p4373, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4374);
        wz4368.join_map_into(s4377);
        b0.ascend_byte();
      }
    }
    let res4378 = s4367;
    rt.leave();
    res4378
}

fn r422(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4382 = b0.path().len();
    rt.enter();
    let mut s4379 = zp::Space::new();
    {
      let mut wz4380 = s4379.write_zipper();
      for h4381 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4381);
        let s4383 = r406(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4380.join_map_into(s4383);
        b0.ascend_byte();
      }
      for h4384 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4384);
        let p4385 = zp::cat_path(&b0.path()[n0..d4382], b"\x01");
        let p4388 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4385);
        let mut s4386 = zp::Space::new();
        {
          let mut wz4387 = s4386.write_zipper();
          wz4387.descend_to(&p4388);
          wz4387.set_val(());
          wz4387.ascend((&p4388).len());
          wz4387.join_map_into(b1.clone());
        }
        let s4389 = r438(rt, d4382 + 1, a1, a2, a3, &p4385, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4386);
        wz4380.join_map_into(s4389);
        b0.ascend_byte();
      }
    }
    let res4390 = s4379;
    rt.leave();
    res4390
}

fn r423(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4394 = b0.path().len();
    rt.enter();
    let mut s4391 = zp::Space::new();
    {
      let mut wz4392 = s4391.write_zipper();
      for h4393 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4393);
        let s4395 = r407(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4392.join_map_into(s4395);
        b0.ascend_byte();
      }
      for h4396 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4396);
        let p4397 = zp::cat_path(&b0.path()[n0..d4394], b"\x01");
        let p4400 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4397);
        let mut s4398 = zp::Space::new();
        {
          let mut wz4399 = s4398.write_zipper();
          wz4399.descend_to(&p4400);
          wz4399.set_val(());
          wz4399.ascend((&p4400).len());
          wz4399.join_map_into(b1.clone());
        }
        let s4401 = r439(rt, d4394 + 1, a1, a2, a3, &p4397, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4398);
        wz4392.join_map_into(s4401);
        b0.ascend_byte();
      }
    }
    let res4402 = s4391;
    rt.leave();
    res4402
}

fn r424(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4406 = b0.path().len();
    rt.enter();
    let mut s4403 = zp::Space::new();
    {
      let mut wz4404 = s4403.write_zipper();
      for h4405 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4405);
        let s4407 = r408(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4404.join_map_into(s4407);
        b0.ascend_byte();
      }
      for h4408 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4408);
        let p4409 = zp::cat_path(&b0.path()[n0..d4406], b"\x01");
        let p4412 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4409);
        let mut s4410 = zp::Space::new();
        {
          let mut wz4411 = s4410.write_zipper();
          wz4411.descend_to(&p4412);
          wz4411.set_val(());
          wz4411.ascend((&p4412).len());
          wz4411.join_map_into(b1.clone());
        }
        let s4413 = r440(rt, d4406 + 1, a1, a2, a3, &p4409, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4410);
        wz4404.join_map_into(s4413);
        b0.ascend_byte();
      }
    }
    let res4414 = s4403;
    rt.leave();
    res4414
}

fn r425(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4418 = b0.path().len();
    rt.enter();
    let mut s4415 = zp::Space::new();
    {
      let mut wz4416 = s4415.write_zipper();
      for h4417 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4417);
        let s4419 = r409(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4416.join_map_into(s4419);
        b0.ascend_byte();
      }
      for h4420 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4420);
        let p4421 = zp::cat_path(&b0.path()[n0..d4418], b"\x01");
        let p4424 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4421);
        let mut s4422 = zp::Space::new();
        {
          let mut wz4423 = s4422.write_zipper();
          wz4423.descend_to(&p4424);
          wz4423.set_val(());
          wz4423.ascend((&p4424).len());
          wz4423.join_map_into(b1.clone());
        }
        let s4425 = r441(rt, d4418 + 1, a1, a2, a3, &p4421, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4422);
        wz4416.join_map_into(s4425);
        b0.ascend_byte();
      }
    }
    let res4426 = s4415;
    rt.leave();
    res4426
}

fn r426(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4430 = b0.path().len();
    rt.enter();
    let mut s4427 = zp::Space::new();
    {
      let mut wz4428 = s4427.write_zipper();
      for h4429 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4429);
        let s4431 = r410(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4428.join_map_into(s4431);
        b0.ascend_byte();
      }
      for h4432 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4432);
        let p4433 = zp::cat_path(&b0.path()[n0..d4430], b"\x01");
        let p4436 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4433);
        let mut s4434 = zp::Space::new();
        {
          let mut wz4435 = s4434.write_zipper();
          wz4435.descend_to(&p4436);
          wz4435.set_val(());
          wz4435.ascend((&p4436).len());
          wz4435.join_map_into(b1.clone());
        }
        let s4437 = r442(rt, d4430 + 1, a1, a2, a3, &p4433, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4434);
        wz4428.join_map_into(s4437);
        b0.ascend_byte();
      }
    }
    let res4438 = s4427;
    rt.leave();
    res4438
}

fn r427(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4442 = b0.path().len();
    rt.enter();
    let mut s4439 = zp::Space::new();
    {
      let mut wz4440 = s4439.write_zipper();
      for h4441 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4441);
        let s4443 = r411(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4440.join_map_into(s4443);
        b0.ascend_byte();
      }
      for h4444 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4444);
        let p4445 = zp::cat_path(&b0.path()[n0..d4442], b"\x01");
        let p4448 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4445);
        let mut s4446 = zp::Space::new();
        {
          let mut wz4447 = s4446.write_zipper();
          wz4447.descend_to(&p4448);
          wz4447.set_val(());
          wz4447.ascend((&p4448).len());
          wz4447.join_map_into(b1.clone());
        }
        let s4449 = r443(rt, d4442 + 1, a1, a2, a3, &p4445, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4446);
        wz4440.join_map_into(s4449);
        b0.ascend_byte();
      }
    }
    let res4450 = s4439;
    rt.leave();
    res4450
}

fn r428(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4454 = b0.path().len();
    rt.enter();
    let mut s4451 = zp::Space::new();
    {
      let mut wz4452 = s4451.write_zipper();
      for h4453 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4453);
        let s4455 = r412(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4452.join_map_into(s4455);
        b0.ascend_byte();
      }
      for h4456 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4456);
        let p4457 = zp::cat_path(&b0.path()[n0..d4454], b"\x01");
        let p4460 = zp::cat_path(b"\x00\x01\x01", &p4457);
        let mut s4458 = zp::Space::new();
        {
          let mut wz4459 = s4458.write_zipper();
          wz4459.descend_to(&p4460);
          wz4459.set_val(());
          wz4459.ascend((&p4460).len());
          wz4459.join_map_into(b1.clone());
        }
        let s4461 = r444(rt, d4454 + 1, a1, a2, a3, &p4457, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4458);
        wz4452.join_map_into(s4461);
        b0.ascend_byte();
      }
    }
    let res4462 = s4451;
    rt.leave();
    res4462
}

fn r429(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4466 = b0.path().len();
    rt.enter();
    let mut s4463 = zp::Space::new();
    {
      let mut wz4464 = s4463.write_zipper();
      for h4465 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4465);
        let s4467 = r413(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4464.join_map_into(s4467);
        b0.ascend_byte();
      }
      for h4468 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4468);
        let p4469 = zp::cat_path(&b0.path()[n0..d4466], b"\x01");
        let p4472 = zp::cat_path(b"\x00\x01\x01", &p4469);
        let mut s4470 = zp::Space::new();
        {
          let mut wz4471 = s4470.write_zipper();
          wz4471.descend_to(&p4472);
          wz4471.set_val(());
          wz4471.ascend((&p4472).len());
          wz4471.join_map_into(b1.clone());
        }
        let s4473 = r445(rt, d4466 + 1, a1, a2, a3, &p4469, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4470);
        wz4464.join_map_into(s4473);
        b0.ascend_byte();
      }
    }
    let res4474 = s4463;
    rt.leave();
    res4474
}

fn r430(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4478 = b0.path().len();
    rt.enter();
    let mut s4475 = zp::Space::new();
    {
      let mut wz4476 = s4475.write_zipper();
      for h4477 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4477);
        let s4479 = r414(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4476.join_map_into(s4479);
        b0.ascend_byte();
      }
      for h4480 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4480);
        let p4481 = zp::cat_path(&b0.path()[n0..d4478], b"\x01");
        let p4484 = zp::cat_path(b"\x00\x01\x01", &p4481);
        let mut s4482 = zp::Space::new();
        {
          let mut wz4483 = s4482.write_zipper();
          wz4483.descend_to(&p4484);
          wz4483.set_val(());
          wz4483.ascend((&p4484).len());
          wz4483.join_map_into(b1.clone());
        }
        let s4485 = r446(rt, d4478 + 1, a1, a2, a3, &p4481, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4482);
        wz4476.join_map_into(s4485);
        b0.ascend_byte();
      }
    }
    let res4486 = s4475;
    rt.leave();
    res4486
}

fn r431(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4490 = b0.path().len();
    rt.enter();
    let mut s4487 = zp::Space::new();
    {
      let mut wz4488 = s4487.write_zipper();
      for h4489 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4489);
        let s4491 = r415(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz4488.join_map_into(s4491);
        b0.ascend_byte();
      }
      for h4492 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4492);
        let p4493 = zp::cat_path(&b0.path()[n0..d4490], b"\x01");
        let p4496 = zp::cat_path(b"\x00\x01\x01", &p4493);
        let mut s4494 = zp::Space::new();
        {
          let mut wz4495 = s4494.write_zipper();
          wz4495.descend_to(&p4496);
          wz4495.set_val(());
          wz4495.ascend((&p4496).len());
          wz4495.join_map_into(b1.clone());
        }
        let s4497 = r447(rt, d4490 + 1, a1, a2, a3, &p4493, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s4494);
        wz4488.join_map_into(s4497);
        b0.ascend_byte();
      }
    }
    let res4498 = s4487;
    rt.leave();
    res4498
}

fn r432(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4502 = b0.path().len();
    rt.enter();
    let mut s4499 = zp::Space::new();
    {
      let mut wz4500 = s4499.write_zipper();
      for h4501 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4501);
        let s4503 = r432(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4500.join_map_into(s4503);
        b0.ascend_byte();
      }
      for h4504 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4504);
        let s4505 = r448(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4500.join_map_into(s4505);
        b0.ascend_byte();
      }
    }
    let res4506 = s4499;
    rt.leave();
    res4506
}

fn r433(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4510 = b0.path().len();
    rt.enter();
    let mut s4507 = zp::Space::new();
    {
      let mut wz4508 = s4507.write_zipper();
      for h4509 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4509);
        let s4511 = r433(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4508.join_map_into(s4511);
        b0.ascend_byte();
      }
      for h4512 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4512);
        let s4513 = r449(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4508.join_map_into(s4513);
        b0.ascend_byte();
      }
    }
    let res4514 = s4507;
    rt.leave();
    res4514
}

fn r434(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4518 = b0.path().len();
    rt.enter();
    let mut s4515 = zp::Space::new();
    {
      let mut wz4516 = s4515.write_zipper();
      for h4517 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4517);
        let s4519 = r434(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4516.join_map_into(s4519);
        b0.ascend_byte();
      }
      for h4520 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4520);
        let s4521 = r450(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4516.join_map_into(s4521);
        b0.ascend_byte();
      }
    }
    let res4522 = s4515;
    rt.leave();
    res4522
}

fn r435(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4526 = b0.path().len();
    rt.enter();
    let mut s4523 = zp::Space::new();
    {
      let mut wz4524 = s4523.write_zipper();
      for h4525 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4525);
        let s4527 = r435(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4524.join_map_into(s4527);
        b0.ascend_byte();
      }
      for h4528 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4528);
        let s4529 = r451(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4524.join_map_into(s4529);
        b0.ascend_byte();
      }
    }
    let res4530 = s4523;
    rt.leave();
    res4530
}

fn r436(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4534 = b0.path().len();
    rt.enter();
    let mut s4531 = zp::Space::new();
    {
      let mut wz4532 = s4531.write_zipper();
      for h4533 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4533);
        let s4535 = r436(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4532.join_map_into(s4535);
        b0.ascend_byte();
      }
      for h4536 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4536);
        let s4537 = r452(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4532.join_map_into(s4537);
        b0.ascend_byte();
      }
    }
    let res4538 = s4531;
    rt.leave();
    res4538
}

fn r437(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4542 = b0.path().len();
    rt.enter();
    let mut s4539 = zp::Space::new();
    {
      let mut wz4540 = s4539.write_zipper();
      for h4541 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4541);
        let s4543 = r437(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4540.join_map_into(s4543);
        b0.ascend_byte();
      }
      for h4544 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4544);
        let s4545 = r453(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4540.join_map_into(s4545);
        b0.ascend_byte();
      }
    }
    let res4546 = s4539;
    rt.leave();
    res4546
}

fn r438(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4550 = b0.path().len();
    rt.enter();
    let mut s4547 = zp::Space::new();
    {
      let mut wz4548 = s4547.write_zipper();
      for h4549 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4549);
        let s4551 = r438(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4548.join_map_into(s4551);
        b0.ascend_byte();
      }
      for h4552 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4552);
        let s4553 = r454(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4548.join_map_into(s4553);
        b0.ascend_byte();
      }
    }
    let res4554 = s4547;
    rt.leave();
    res4554
}

fn r439(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4558 = b0.path().len();
    rt.enter();
    let mut s4555 = zp::Space::new();
    {
      let mut wz4556 = s4555.write_zipper();
      for h4557 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4557);
        let s4559 = r439(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4556.join_map_into(s4559);
        b0.ascend_byte();
      }
      for h4560 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4560);
        let s4561 = r455(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4556.join_map_into(s4561);
        b0.ascend_byte();
      }
    }
    let res4562 = s4555;
    rt.leave();
    res4562
}

fn r440(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4566 = b0.path().len();
    rt.enter();
    let mut s4563 = zp::Space::new();
    {
      let mut wz4564 = s4563.write_zipper();
      for h4565 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4565);
        let s4567 = r440(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4564.join_map_into(s4567);
        b0.ascend_byte();
      }
      for h4568 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4568);
        let s4569 = r456(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4564.join_map_into(s4569);
        b0.ascend_byte();
      }
    }
    let res4570 = s4563;
    rt.leave();
    res4570
}

fn r441(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4574 = b0.path().len();
    rt.enter();
    let mut s4571 = zp::Space::new();
    {
      let mut wz4572 = s4571.write_zipper();
      for h4573 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4573);
        let s4575 = r441(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4572.join_map_into(s4575);
        b0.ascend_byte();
      }
      for h4576 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4576);
        let s4577 = r457(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4572.join_map_into(s4577);
        b0.ascend_byte();
      }
    }
    let res4578 = s4571;
    rt.leave();
    res4578
}

fn r442(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4582 = b0.path().len();
    rt.enter();
    let mut s4579 = zp::Space::new();
    {
      let mut wz4580 = s4579.write_zipper();
      for h4581 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4581);
        let s4583 = r442(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4580.join_map_into(s4583);
        b0.ascend_byte();
      }
      for h4584 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4584);
        let s4585 = r458(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4580.join_map_into(s4585);
        b0.ascend_byte();
      }
    }
    let res4586 = s4579;
    rt.leave();
    res4586
}

fn r443(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4590 = b0.path().len();
    rt.enter();
    let mut s4587 = zp::Space::new();
    {
      let mut wz4588 = s4587.write_zipper();
      for h4589 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4589);
        let s4591 = r443(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4588.join_map_into(s4591);
        b0.ascend_byte();
      }
      for h4592 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4592);
        let s4593 = r459(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4588.join_map_into(s4593);
        b0.ascend_byte();
      }
    }
    let res4594 = s4587;
    rt.leave();
    res4594
}

fn r444(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4598 = b0.path().len();
    rt.enter();
    let mut s4595 = zp::Space::new();
    {
      let mut wz4596 = s4595.write_zipper();
      for h4597 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4597);
        let s4599 = r444(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4596.join_map_into(s4599);
        b0.ascend_byte();
      }
      for h4600 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4600);
        let s4601 = r460(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4596.join_map_into(s4601);
        b0.ascend_byte();
      }
    }
    let res4602 = s4595;
    rt.leave();
    res4602
}

fn r445(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4606 = b0.path().len();
    rt.enter();
    let mut s4603 = zp::Space::new();
    {
      let mut wz4604 = s4603.write_zipper();
      for h4605 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4605);
        let s4607 = r445(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4604.join_map_into(s4607);
        b0.ascend_byte();
      }
      for h4608 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4608);
        let s4609 = r461(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4604.join_map_into(s4609);
        b0.ascend_byte();
      }
    }
    let res4610 = s4603;
    rt.leave();
    res4610
}

fn r446(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4614 = b0.path().len();
    rt.enter();
    let mut s4611 = zp::Space::new();
    {
      let mut wz4612 = s4611.write_zipper();
      for h4613 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4613);
        let s4615 = r446(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4612.join_map_into(s4615);
        b0.ascend_byte();
      }
      for h4616 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4616);
        let s4617 = r462(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4612.join_map_into(s4617);
        b0.ascend_byte();
      }
    }
    let res4618 = s4611;
    rt.leave();
    res4618
}

fn r447(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4622 = b0.path().len();
    rt.enter();
    let mut s4619 = zp::Space::new();
    {
      let mut wz4620 = s4619.write_zipper();
      for h4621 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4621);
        let s4623 = r447(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4620.join_map_into(s4623);
        b0.ascend_byte();
      }
      for h4624 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4624);
        let s4625 = r463(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4620.join_map_into(s4625);
        b0.ascend_byte();
      }
    }
    let res4626 = s4619;
    rt.leave();
    res4626
}

fn r448(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4630 = b0.path().len();
    rt.enter();
    let mut s4627 = zp::Space::new();
    {
      let mut wz4628 = s4627.write_zipper();
      for h4629 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4629);
        let s4631 = r432(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4628.join_map_into(s4631);
        b0.ascend_byte();
      }
      for h4632 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4632);
        let p4633 = zp::cat_path(&b0.path()[n0..d4630], b"\x01");
        let p4636 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4633);
        let mut s4634 = zp::Space::new();
        {
          let mut wz4635 = s4634.write_zipper();
          wz4635.descend_to(&p4636);
          wz4635.set_val(());
          wz4635.ascend((&p4636).len());
          wz4635.join_map_into(b1.clone());
        }
        let s4637 = r464(rt, d4630 + 1, a1, a2, a3, a4, &p4633, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4634);
        wz4628.join_map_into(s4637);
        b0.ascend_byte();
      }
    }
    let res4638 = s4627;
    rt.leave();
    res4638
}

fn r449(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4642 = b0.path().len();
    rt.enter();
    let mut s4639 = zp::Space::new();
    {
      let mut wz4640 = s4639.write_zipper();
      for h4641 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4641);
        let s4643 = r433(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4640.join_map_into(s4643);
        b0.ascend_byte();
      }
      for h4644 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4644);
        let p4645 = zp::cat_path(&b0.path()[n0..d4642], b"\x01");
        let p4648 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4645);
        let mut s4646 = zp::Space::new();
        {
          let mut wz4647 = s4646.write_zipper();
          wz4647.descend_to(&p4648);
          wz4647.set_val(());
          wz4647.ascend((&p4648).len());
          wz4647.join_map_into(b1.clone());
        }
        let s4649 = r465(rt, d4642 + 1, a1, a2, a3, a4, &p4645, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4646);
        wz4640.join_map_into(s4649);
        b0.ascend_byte();
      }
    }
    let res4650 = s4639;
    rt.leave();
    res4650
}

fn r450(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4654 = b0.path().len();
    rt.enter();
    let mut s4651 = zp::Space::new();
    {
      let mut wz4652 = s4651.write_zipper();
      for h4653 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4653);
        let s4655 = r434(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4652.join_map_into(s4655);
        b0.ascend_byte();
      }
      for h4656 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4656);
        let p4657 = zp::cat_path(&b0.path()[n0..d4654], b"\x01");
        let p4660 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4657);
        let mut s4658 = zp::Space::new();
        {
          let mut wz4659 = s4658.write_zipper();
          wz4659.descend_to(&p4660);
          wz4659.set_val(());
          wz4659.ascend((&p4660).len());
          wz4659.join_map_into(b1.clone());
        }
        let s4661 = r466(rt, d4654 + 1, a1, a2, a3, a4, &p4657, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4658);
        wz4652.join_map_into(s4661);
        b0.ascend_byte();
      }
    }
    let res4662 = s4651;
    rt.leave();
    res4662
}

fn r451(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4666 = b0.path().len();
    rt.enter();
    let mut s4663 = zp::Space::new();
    {
      let mut wz4664 = s4663.write_zipper();
      for h4665 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4665);
        let s4667 = r435(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4664.join_map_into(s4667);
        b0.ascend_byte();
      }
      for h4668 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4668);
        let p4669 = zp::cat_path(&b0.path()[n0..d4666], b"\x01");
        let p4672 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4669);
        let mut s4670 = zp::Space::new();
        {
          let mut wz4671 = s4670.write_zipper();
          wz4671.descend_to(&p4672);
          wz4671.set_val(());
          wz4671.ascend((&p4672).len());
          wz4671.join_map_into(b1.clone());
        }
        let s4673 = r467(rt, d4666 + 1, a1, a2, a3, a4, &p4669, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4670);
        wz4664.join_map_into(s4673);
        b0.ascend_byte();
      }
    }
    let res4674 = s4663;
    rt.leave();
    res4674
}

fn r452(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4678 = b0.path().len();
    rt.enter();
    let mut s4675 = zp::Space::new();
    {
      let mut wz4676 = s4675.write_zipper();
      for h4677 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4677);
        let s4679 = r436(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4676.join_map_into(s4679);
        b0.ascend_byte();
      }
      for h4680 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4680);
        let p4681 = zp::cat_path(&b0.path()[n0..d4678], b"\x01");
        let p4684 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4681);
        let mut s4682 = zp::Space::new();
        {
          let mut wz4683 = s4682.write_zipper();
          wz4683.descend_to(&p4684);
          wz4683.set_val(());
          wz4683.ascend((&p4684).len());
          wz4683.join_map_into(b1.clone());
        }
        let s4685 = r468(rt, d4678 + 1, a1, a2, a3, a4, &p4681, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4682);
        wz4676.join_map_into(s4685);
        b0.ascend_byte();
      }
    }
    let res4686 = s4675;
    rt.leave();
    res4686
}

fn r453(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4690 = b0.path().len();
    rt.enter();
    let mut s4687 = zp::Space::new();
    {
      let mut wz4688 = s4687.write_zipper();
      for h4689 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4689);
        let s4691 = r437(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4688.join_map_into(s4691);
        b0.ascend_byte();
      }
      for h4692 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4692);
        let p4693 = zp::cat_path(&b0.path()[n0..d4690], b"\x01");
        let p4696 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4693);
        let mut s4694 = zp::Space::new();
        {
          let mut wz4695 = s4694.write_zipper();
          wz4695.descend_to(&p4696);
          wz4695.set_val(());
          wz4695.ascend((&p4696).len());
          wz4695.join_map_into(b1.clone());
        }
        let s4697 = r469(rt, d4690 + 1, a1, a2, a3, a4, &p4693, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4694);
        wz4688.join_map_into(s4697);
        b0.ascend_byte();
      }
    }
    let res4698 = s4687;
    rt.leave();
    res4698
}

fn r454(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4702 = b0.path().len();
    rt.enter();
    let mut s4699 = zp::Space::new();
    {
      let mut wz4700 = s4699.write_zipper();
      for h4701 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4701);
        let s4703 = r438(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4700.join_map_into(s4703);
        b0.ascend_byte();
      }
      for h4704 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4704);
        let p4705 = zp::cat_path(&b0.path()[n0..d4702], b"\x01");
        let p4708 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4705);
        let mut s4706 = zp::Space::new();
        {
          let mut wz4707 = s4706.write_zipper();
          wz4707.descend_to(&p4708);
          wz4707.set_val(());
          wz4707.ascend((&p4708).len());
          wz4707.join_map_into(b1.clone());
        }
        let s4709 = r470(rt, d4702 + 1, a1, a2, a3, a4, &p4705, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4706);
        wz4700.join_map_into(s4709);
        b0.ascend_byte();
      }
    }
    let res4710 = s4699;
    rt.leave();
    res4710
}

fn r455(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4714 = b0.path().len();
    rt.enter();
    let mut s4711 = zp::Space::new();
    {
      let mut wz4712 = s4711.write_zipper();
      for h4713 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4713);
        let s4715 = r439(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4712.join_map_into(s4715);
        b0.ascend_byte();
      }
      for h4716 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4716);
        let p4717 = zp::cat_path(&b0.path()[n0..d4714], b"\x01");
        let p4720 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4717);
        let mut s4718 = zp::Space::new();
        {
          let mut wz4719 = s4718.write_zipper();
          wz4719.descend_to(&p4720);
          wz4719.set_val(());
          wz4719.ascend((&p4720).len());
          wz4719.join_map_into(b1.clone());
        }
        let s4721 = r471(rt, d4714 + 1, a1, a2, a3, a4, &p4717, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4718);
        wz4712.join_map_into(s4721);
        b0.ascend_byte();
      }
    }
    let res4722 = s4711;
    rt.leave();
    res4722
}

fn r456(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4726 = b0.path().len();
    rt.enter();
    let mut s4723 = zp::Space::new();
    {
      let mut wz4724 = s4723.write_zipper();
      for h4725 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4725);
        let s4727 = r440(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4724.join_map_into(s4727);
        b0.ascend_byte();
      }
      for h4728 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4728);
        let p4729 = zp::cat_path(&b0.path()[n0..d4726], b"\x01");
        let p4732 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4729);
        let mut s4730 = zp::Space::new();
        {
          let mut wz4731 = s4730.write_zipper();
          wz4731.descend_to(&p4732);
          wz4731.set_val(());
          wz4731.ascend((&p4732).len());
          wz4731.join_map_into(b1.clone());
        }
        let s4733 = r472(rt, d4726 + 1, a1, a2, a3, a4, &p4729, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4730);
        wz4724.join_map_into(s4733);
        b0.ascend_byte();
      }
    }
    let res4734 = s4723;
    rt.leave();
    res4734
}

fn r457(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4738 = b0.path().len();
    rt.enter();
    let mut s4735 = zp::Space::new();
    {
      let mut wz4736 = s4735.write_zipper();
      for h4737 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4737);
        let s4739 = r441(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4736.join_map_into(s4739);
        b0.ascend_byte();
      }
      for h4740 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4740);
        let p4741 = zp::cat_path(&b0.path()[n0..d4738], b"\x01");
        let p4744 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4741);
        let mut s4742 = zp::Space::new();
        {
          let mut wz4743 = s4742.write_zipper();
          wz4743.descend_to(&p4744);
          wz4743.set_val(());
          wz4743.ascend((&p4744).len());
          wz4743.join_map_into(b1.clone());
        }
        let s4745 = r473(rt, d4738 + 1, a1, a2, a3, a4, &p4741, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4742);
        wz4736.join_map_into(s4745);
        b0.ascend_byte();
      }
    }
    let res4746 = s4735;
    rt.leave();
    res4746
}

fn r458(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4750 = b0.path().len();
    rt.enter();
    let mut s4747 = zp::Space::new();
    {
      let mut wz4748 = s4747.write_zipper();
      for h4749 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4749);
        let s4751 = r442(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4748.join_map_into(s4751);
        b0.ascend_byte();
      }
      for h4752 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4752);
        let p4753 = zp::cat_path(&b0.path()[n0..d4750], b"\x01");
        let p4756 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4753);
        let mut s4754 = zp::Space::new();
        {
          let mut wz4755 = s4754.write_zipper();
          wz4755.descend_to(&p4756);
          wz4755.set_val(());
          wz4755.ascend((&p4756).len());
          wz4755.join_map_into(b1.clone());
        }
        let s4757 = r474(rt, d4750 + 1, a1, a2, a3, a4, &p4753, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4754);
        wz4748.join_map_into(s4757);
        b0.ascend_byte();
      }
    }
    let res4758 = s4747;
    rt.leave();
    res4758
}

fn r459(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4762 = b0.path().len();
    rt.enter();
    let mut s4759 = zp::Space::new();
    {
      let mut wz4760 = s4759.write_zipper();
      for h4761 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4761);
        let s4763 = r443(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4760.join_map_into(s4763);
        b0.ascend_byte();
      }
      for h4764 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4764);
        let p4765 = zp::cat_path(&b0.path()[n0..d4762], b"\x01");
        let p4768 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4765);
        let mut s4766 = zp::Space::new();
        {
          let mut wz4767 = s4766.write_zipper();
          wz4767.descend_to(&p4768);
          wz4767.set_val(());
          wz4767.ascend((&p4768).len());
          wz4767.join_map_into(b1.clone());
        }
        let s4769 = r475(rt, d4762 + 1, a1, a2, a3, a4, &p4765, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4766);
        wz4760.join_map_into(s4769);
        b0.ascend_byte();
      }
    }
    let res4770 = s4759;
    rt.leave();
    res4770
}

fn r460(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4774 = b0.path().len();
    rt.enter();
    let mut s4771 = zp::Space::new();
    {
      let mut wz4772 = s4771.write_zipper();
      for h4773 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4773);
        let s4775 = r444(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4772.join_map_into(s4775);
        b0.ascend_byte();
      }
      for h4776 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4776);
        let p4777 = zp::cat_path(&b0.path()[n0..d4774], b"\x01");
        let p4780 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p4777);
        let mut s4778 = zp::Space::new();
        {
          let mut wz4779 = s4778.write_zipper();
          wz4779.descend_to(&p4780);
          wz4779.set_val(());
          wz4779.ascend((&p4780).len());
          wz4779.join_map_into(b1.clone());
        }
        let s4781 = r476(rt, d4774 + 1, a1, a2, a3, a4, &p4777, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4778);
        wz4772.join_map_into(s4781);
        b0.ascend_byte();
      }
    }
    let res4782 = s4771;
    rt.leave();
    res4782
}

fn r461(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4786 = b0.path().len();
    rt.enter();
    let mut s4783 = zp::Space::new();
    {
      let mut wz4784 = s4783.write_zipper();
      for h4785 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4785);
        let s4787 = r445(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4784.join_map_into(s4787);
        b0.ascend_byte();
      }
      for h4788 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4788);
        let p4789 = zp::cat_path(&b0.path()[n0..d4786], b"\x01");
        let p4792 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4789);
        let mut s4790 = zp::Space::new();
        {
          let mut wz4791 = s4790.write_zipper();
          wz4791.descend_to(&p4792);
          wz4791.set_val(());
          wz4791.ascend((&p4792).len());
          wz4791.join_map_into(b1.clone());
        }
        let s4793 = r477(rt, d4786 + 1, a1, a2, a3, a4, &p4789, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4790);
        wz4784.join_map_into(s4793);
        b0.ascend_byte();
      }
    }
    let res4794 = s4783;
    rt.leave();
    res4794
}

fn r462(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4798 = b0.path().len();
    rt.enter();
    let mut s4795 = zp::Space::new();
    {
      let mut wz4796 = s4795.write_zipper();
      for h4797 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4797);
        let s4799 = r446(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4796.join_map_into(s4799);
        b0.ascend_byte();
      }
      for h4800 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4800);
        let p4801 = zp::cat_path(&b0.path()[n0..d4798], b"\x01");
        let p4804 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4801);
        let mut s4802 = zp::Space::new();
        {
          let mut wz4803 = s4802.write_zipper();
          wz4803.descend_to(&p4804);
          wz4803.set_val(());
          wz4803.ascend((&p4804).len());
          wz4803.join_map_into(b1.clone());
        }
        let s4805 = r478(rt, d4798 + 1, a1, a2, a3, a4, &p4801, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4802);
        wz4796.join_map_into(s4805);
        b0.ascend_byte();
      }
    }
    let res4806 = s4795;
    rt.leave();
    res4806
}

fn r463(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4810 = b0.path().len();
    rt.enter();
    let mut s4807 = zp::Space::new();
    {
      let mut wz4808 = s4807.write_zipper();
      for h4809 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4809);
        let s4811 = r447(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz4808.join_map_into(s4811);
        b0.ascend_byte();
      }
      for h4812 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4812);
        let p4813 = zp::cat_path(&b0.path()[n0..d4810], b"\x01");
        let p4816 = zp::cat_path(b"\x01\x00\x00\x00\x00\x00\x01\x01", &p4813);
        let mut s4814 = zp::Space::new();
        {
          let mut wz4815 = s4814.write_zipper();
          wz4815.descend_to(&p4816);
          wz4815.set_val(());
          wz4815.ascend((&p4816).len());
          wz4815.join_map_into(b1.clone());
        }
        let s4817 = r479(rt, d4810 + 1, a1, a2, a3, a4, &p4813, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s4814);
        wz4808.join_map_into(s4817);
        b0.ascend_byte();
      }
    }
    let res4818 = s4807;
    rt.leave();
    res4818
}

fn r464(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4822 = b0.path().len();
    rt.enter();
    let mut s4819 = zp::Space::new();
    {
      let mut wz4820 = s4819.write_zipper();
      for h4821 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4821);
        let s4823 = r464(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4820.join_map_into(s4823);
        b0.ascend_byte();
      }
      for h4824 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4824);
        let s4825 = r480(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4820.join_map_into(s4825);
        b0.ascend_byte();
      }
    }
    let res4826 = s4819;
    rt.leave();
    res4826
}

fn r465(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4830 = b0.path().len();
    rt.enter();
    let mut s4827 = zp::Space::new();
    {
      let mut wz4828 = s4827.write_zipper();
      for h4829 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4829);
        let s4831 = r465(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4828.join_map_into(s4831);
        b0.ascend_byte();
      }
      for h4832 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4832);
        let s4833 = r481(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4828.join_map_into(s4833);
        b0.ascend_byte();
      }
    }
    let res4834 = s4827;
    rt.leave();
    res4834
}

fn r466(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4838 = b0.path().len();
    rt.enter();
    let mut s4835 = zp::Space::new();
    {
      let mut wz4836 = s4835.write_zipper();
      for h4837 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4837);
        let s4839 = r466(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4836.join_map_into(s4839);
        b0.ascend_byte();
      }
      for h4840 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4840);
        let s4841 = r482(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4836.join_map_into(s4841);
        b0.ascend_byte();
      }
    }
    let res4842 = s4835;
    rt.leave();
    res4842
}

fn r467(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4846 = b0.path().len();
    rt.enter();
    let mut s4843 = zp::Space::new();
    {
      let mut wz4844 = s4843.write_zipper();
      for h4845 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4845);
        let s4847 = r467(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4844.join_map_into(s4847);
        b0.ascend_byte();
      }
      for h4848 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4848);
        let s4849 = r483(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4844.join_map_into(s4849);
        b0.ascend_byte();
      }
    }
    let res4850 = s4843;
    rt.leave();
    res4850
}

fn r468(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4854 = b0.path().len();
    rt.enter();
    let mut s4851 = zp::Space::new();
    {
      let mut wz4852 = s4851.write_zipper();
      for h4853 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4853);
        let s4855 = r468(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4852.join_map_into(s4855);
        b0.ascend_byte();
      }
      for h4856 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4856);
        let s4857 = r484(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4852.join_map_into(s4857);
        b0.ascend_byte();
      }
    }
    let res4858 = s4851;
    rt.leave();
    res4858
}

fn r469(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4862 = b0.path().len();
    rt.enter();
    let mut s4859 = zp::Space::new();
    {
      let mut wz4860 = s4859.write_zipper();
      for h4861 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4861);
        let s4863 = r469(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4860.join_map_into(s4863);
        b0.ascend_byte();
      }
      for h4864 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4864);
        let s4865 = r485(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4860.join_map_into(s4865);
        b0.ascend_byte();
      }
    }
    let res4866 = s4859;
    rt.leave();
    res4866
}

fn r470(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4870 = b0.path().len();
    rt.enter();
    let mut s4867 = zp::Space::new();
    {
      let mut wz4868 = s4867.write_zipper();
      for h4869 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4869);
        let s4871 = r470(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4868.join_map_into(s4871);
        b0.ascend_byte();
      }
      for h4872 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4872);
        let s4873 = r486(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4868.join_map_into(s4873);
        b0.ascend_byte();
      }
    }
    let res4874 = s4867;
    rt.leave();
    res4874
}

fn r471(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4878 = b0.path().len();
    rt.enter();
    let mut s4875 = zp::Space::new();
    {
      let mut wz4876 = s4875.write_zipper();
      for h4877 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4877);
        let s4879 = r471(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4876.join_map_into(s4879);
        b0.ascend_byte();
      }
      for h4880 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4880);
        let s4881 = r487(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4876.join_map_into(s4881);
        b0.ascend_byte();
      }
    }
    let res4882 = s4875;
    rt.leave();
    res4882
}

fn r472(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4886 = b0.path().len();
    rt.enter();
    let mut s4883 = zp::Space::new();
    {
      let mut wz4884 = s4883.write_zipper();
      for h4885 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4885);
        let s4887 = r472(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4884.join_map_into(s4887);
        b0.ascend_byte();
      }
      for h4888 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4888);
        let s4889 = r488(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4884.join_map_into(s4889);
        b0.ascend_byte();
      }
    }
    let res4890 = s4883;
    rt.leave();
    res4890
}

fn r473(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4894 = b0.path().len();
    rt.enter();
    let mut s4891 = zp::Space::new();
    {
      let mut wz4892 = s4891.write_zipper();
      for h4893 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4893);
        let s4895 = r473(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4892.join_map_into(s4895);
        b0.ascend_byte();
      }
      for h4896 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4896);
        let s4897 = r489(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4892.join_map_into(s4897);
        b0.ascend_byte();
      }
    }
    let res4898 = s4891;
    rt.leave();
    res4898
}

fn r474(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4902 = b0.path().len();
    rt.enter();
    let mut s4899 = zp::Space::new();
    {
      let mut wz4900 = s4899.write_zipper();
      for h4901 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4901);
        let s4903 = r474(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4900.join_map_into(s4903);
        b0.ascend_byte();
      }
      for h4904 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4904);
        let s4905 = r490(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4900.join_map_into(s4905);
        b0.ascend_byte();
      }
    }
    let res4906 = s4899;
    rt.leave();
    res4906
}

fn r475(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4910 = b0.path().len();
    rt.enter();
    let mut s4907 = zp::Space::new();
    {
      let mut wz4908 = s4907.write_zipper();
      for h4909 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4909);
        let s4911 = r475(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4908.join_map_into(s4911);
        b0.ascend_byte();
      }
      for h4912 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4912);
        let s4913 = r491(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4908.join_map_into(s4913);
        b0.ascend_byte();
      }
    }
    let res4914 = s4907;
    rt.leave();
    res4914
}

fn r476(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4918 = b0.path().len();
    rt.enter();
    let mut s4915 = zp::Space::new();
    {
      let mut wz4916 = s4915.write_zipper();
      for h4917 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4917);
        let s4919 = r476(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4916.join_map_into(s4919);
        b0.ascend_byte();
      }
      for h4920 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4920);
        let s4921 = r492(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4916.join_map_into(s4921);
        b0.ascend_byte();
      }
    }
    let res4922 = s4915;
    rt.leave();
    res4922
}

fn r477(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4926 = b0.path().len();
    rt.enter();
    let mut s4923 = zp::Space::new();
    {
      let mut wz4924 = s4923.write_zipper();
      for h4925 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4925);
        let s4927 = r477(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4924.join_map_into(s4927);
        b0.ascend_byte();
      }
      for h4928 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4928);
        let s4929 = r493(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4924.join_map_into(s4929);
        b0.ascend_byte();
      }
    }
    let res4930 = s4923;
    rt.leave();
    res4930
}

fn r478(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4934 = b0.path().len();
    rt.enter();
    let mut s4931 = zp::Space::new();
    {
      let mut wz4932 = s4931.write_zipper();
      for h4933 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4933);
        let s4935 = r478(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4932.join_map_into(s4935);
        b0.ascend_byte();
      }
      for h4936 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4936);
        let s4937 = r494(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4932.join_map_into(s4937);
        b0.ascend_byte();
      }
    }
    let res4938 = s4931;
    rt.leave();
    res4938
}

fn r479(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4942 = b0.path().len();
    rt.enter();
    let mut s4939 = zp::Space::new();
    {
      let mut wz4940 = s4939.write_zipper();
      for h4941 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4941);
        let s4943 = r479(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4940.join_map_into(s4943);
        b0.ascend_byte();
      }
      for h4944 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4944);
        let s4945 = r495(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4940.join_map_into(s4945);
        b0.ascend_byte();
      }
    }
    let res4946 = s4939;
    rt.leave();
    res4946
}

fn r480(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4950 = b0.path().len();
    rt.enter();
    let mut s4947 = zp::Space::new();
    {
      let mut wz4948 = s4947.write_zipper();
      for h4949 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4949);
        let s4951 = r464(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4948.join_map_into(s4951);
        b0.ascend_byte();
      }
      for h4952 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4952);
        let s4953 = r496(rt, d4950 + 1, &mut *b0);
        wz4948.join_map_into(s4953);
        if !(b0.child_mask()).is_empty_mask() {
          let p4954 = zp::cat_path(&b0.path()[n0..d4950], b"\x01");
          let p4955 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p4954);
          wz4948.descend_to(&p4955);
          wz4948.set_val(());
          wz4948.ascend((&p4955).len());
          wz4948.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res4956 = s4947;
    rt.leave();
    res4956
}

fn r481(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4960 = b0.path().len();
    rt.enter();
    let mut s4957 = zp::Space::new();
    {
      let mut wz4958 = s4957.write_zipper();
      for h4959 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4959);
        let s4961 = r465(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4958.join_map_into(s4961);
        b0.ascend_byte();
      }
      for h4962 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4962);
        let s4963 = r496(rt, d4960 + 1, &mut *b0);
        wz4958.join_map_into(s4963);
        if !(b0.child_mask()).is_empty_mask() {
          let p4964 = zp::cat_path(&b0.path()[n0..d4960], b"\x01");
          let p4965 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p4964);
          wz4958.descend_to(&p4965);
          wz4958.set_val(());
          wz4958.ascend((&p4965).len());
          wz4958.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res4966 = s4957;
    rt.leave();
    res4966
}

fn r482(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4970 = b0.path().len();
    rt.enter();
    let mut s4967 = zp::Space::new();
    {
      let mut wz4968 = s4967.write_zipper();
      for h4969 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4969);
        let s4971 = r466(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4968.join_map_into(s4971);
        b0.ascend_byte();
      }
      for h4972 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4972);
        let s4973 = r496(rt, d4970 + 1, &mut *b0);
        wz4968.join_map_into(s4973);
        if !(b0.child_mask()).is_empty_mask() {
          let p4974 = zp::cat_path(&b0.path()[n0..d4970], b"\x01");
          let p4975 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p4974);
          wz4968.descend_to(&p4975);
          wz4968.set_val(());
          wz4968.ascend((&p4975).len());
          wz4968.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res4976 = s4967;
    rt.leave();
    res4976
}

fn r483(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4980 = b0.path().len();
    rt.enter();
    let mut s4977 = zp::Space::new();
    {
      let mut wz4978 = s4977.write_zipper();
      for h4979 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4979);
        let s4981 = r467(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4978.join_map_into(s4981);
        b0.ascend_byte();
      }
      for h4982 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4982);
        let s4983 = r496(rt, d4980 + 1, &mut *b0);
        wz4978.join_map_into(s4983);
        if !(b0.child_mask()).is_empty_mask() {
          let p4984 = zp::cat_path(&b0.path()[n0..d4980], b"\x01");
          let p4985 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p4984);
          wz4978.descend_to(&p4985);
          wz4978.set_val(());
          wz4978.ascend((&p4985).len());
          wz4978.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res4986 = s4977;
    rt.leave();
    res4986
}

fn r484(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d4990 = b0.path().len();
    rt.enter();
    let mut s4987 = zp::Space::new();
    {
      let mut wz4988 = s4987.write_zipper();
      for h4989 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4989);
        let s4991 = r468(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4988.join_map_into(s4991);
        b0.ascend_byte();
      }
      for h4992 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4992);
        let s4993 = r496(rt, d4990 + 1, &mut *b0);
        wz4988.join_map_into(s4993);
        if !(b0.child_mask()).is_empty_mask() {
          let p4994 = zp::cat_path(&b0.path()[n0..d4990], b"\x01");
          let p4995 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p4994);
          wz4988.descend_to(&p4995);
          wz4988.set_val(());
          wz4988.ascend((&p4995).len());
          wz4988.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res4996 = s4987;
    rt.leave();
    res4996
}

fn r485(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5000 = b0.path().len();
    rt.enter();
    let mut s4997 = zp::Space::new();
    {
      let mut wz4998 = s4997.write_zipper();
      for h4999 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4999);
        let s5001 = r469(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz4998.join_map_into(s5001);
        b0.ascend_byte();
      }
      for h5002 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5002);
        let s5003 = r496(rt, d5000 + 1, &mut *b0);
        wz4998.join_map_into(s5003);
        if !(b0.child_mask()).is_empty_mask() {
          let p5004 = zp::cat_path(&b0.path()[n0..d5000], b"\x01");
          let p5005 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5004);
          wz4998.descend_to(&p5005);
          wz4998.set_val(());
          wz4998.ascend((&p5005).len());
          wz4998.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5006 = s4997;
    rt.leave();
    res5006
}

fn r486(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5010 = b0.path().len();
    rt.enter();
    let mut s5007 = zp::Space::new();
    {
      let mut wz5008 = s5007.write_zipper();
      for h5009 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5009);
        let s5011 = r470(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5008.join_map_into(s5011);
        b0.ascend_byte();
      }
      for h5012 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5012);
        let s5013 = r496(rt, d5010 + 1, &mut *b0);
        wz5008.join_map_into(s5013);
        if !(b0.child_mask()).is_empty_mask() {
          let p5014 = zp::cat_path(&b0.path()[n0..d5010], b"\x01");
          let p5015 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5014);
          wz5008.descend_to(&p5015);
          wz5008.set_val(());
          wz5008.ascend((&p5015).len());
          wz5008.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5016 = s5007;
    rt.leave();
    res5016
}

fn r487(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5020 = b0.path().len();
    rt.enter();
    let mut s5017 = zp::Space::new();
    {
      let mut wz5018 = s5017.write_zipper();
      for h5019 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5019);
        let s5021 = r471(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5018.join_map_into(s5021);
        b0.ascend_byte();
      }
      for h5022 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5022);
        let s5023 = r496(rt, d5020 + 1, &mut *b0);
        wz5018.join_map_into(s5023);
        if !(b0.child_mask()).is_empty_mask() {
          let p5024 = zp::cat_path(&b0.path()[n0..d5020], b"\x01");
          let p5025 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5024);
          wz5018.descend_to(&p5025);
          wz5018.set_val(());
          wz5018.ascend((&p5025).len());
          wz5018.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5026 = s5017;
    rt.leave();
    res5026
}

fn r488(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5030 = b0.path().len();
    rt.enter();
    let mut s5027 = zp::Space::new();
    {
      let mut wz5028 = s5027.write_zipper();
      for h5029 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5029);
        let s5031 = r472(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5028.join_map_into(s5031);
        b0.ascend_byte();
      }
      for h5032 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5032);
        let s5033 = r496(rt, d5030 + 1, &mut *b0);
        wz5028.join_map_into(s5033);
        if !(b0.child_mask()).is_empty_mask() {
          let p5034 = zp::cat_path(&b0.path()[n0..d5030], b"\x01");
          let p5035 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5034);
          wz5028.descend_to(&p5035);
          wz5028.set_val(());
          wz5028.ascend((&p5035).len());
          wz5028.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5036 = s5027;
    rt.leave();
    res5036
}

fn r489(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5040 = b0.path().len();
    rt.enter();
    let mut s5037 = zp::Space::new();
    {
      let mut wz5038 = s5037.write_zipper();
      for h5039 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5039);
        let s5041 = r473(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5038.join_map_into(s5041);
        b0.ascend_byte();
      }
      for h5042 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5042);
        let s5043 = r496(rt, d5040 + 1, &mut *b0);
        wz5038.join_map_into(s5043);
        if !(b0.child_mask()).is_empty_mask() {
          let p5044 = zp::cat_path(&b0.path()[n0..d5040], b"\x01");
          let p5045 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5044);
          wz5038.descend_to(&p5045);
          wz5038.set_val(());
          wz5038.ascend((&p5045).len());
          wz5038.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5046 = s5037;
    rt.leave();
    res5046
}

fn r490(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5050 = b0.path().len();
    rt.enter();
    let mut s5047 = zp::Space::new();
    {
      let mut wz5048 = s5047.write_zipper();
      for h5049 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5049);
        let s5051 = r474(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5048.join_map_into(s5051);
        b0.ascend_byte();
      }
      for h5052 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5052);
        let s5053 = r496(rt, d5050 + 1, &mut *b0);
        wz5048.join_map_into(s5053);
        if !(b0.child_mask()).is_empty_mask() {
          let p5054 = zp::cat_path(&b0.path()[n0..d5050], b"\x01");
          let p5055 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5054);
          wz5048.descend_to(&p5055);
          wz5048.set_val(());
          wz5048.ascend((&p5055).len());
          wz5048.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5056 = s5047;
    rt.leave();
    res5056
}

fn r491(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5060 = b0.path().len();
    rt.enter();
    let mut s5057 = zp::Space::new();
    {
      let mut wz5058 = s5057.write_zipper();
      for h5059 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5059);
        let s5061 = r475(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5058.join_map_into(s5061);
        b0.ascend_byte();
      }
      for h5062 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5062);
        let s5063 = r496(rt, d5060 + 1, &mut *b0);
        wz5058.join_map_into(s5063);
        if !(b0.child_mask()).is_empty_mask() {
          let p5064 = zp::cat_path(&b0.path()[n0..d5060], b"\x01");
          let p5065 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5064);
          wz5058.descend_to(&p5065);
          wz5058.set_val(());
          wz5058.ascend((&p5065).len());
          wz5058.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5066 = s5057;
    rt.leave();
    res5066
}

fn r492(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5070 = b0.path().len();
    rt.enter();
    let mut s5067 = zp::Space::new();
    {
      let mut wz5068 = s5067.write_zipper();
      for h5069 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5069);
        let s5071 = r476(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5068.join_map_into(s5071);
        b0.ascend_byte();
      }
      for h5072 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5072);
        let s5073 = r496(rt, d5070 + 1, &mut *b0);
        wz5068.join_map_into(s5073);
        if !(b0.child_mask()).is_empty_mask() {
          let p5074 = zp::cat_path(&b0.path()[n0..d5070], b"\x01");
          let p5075 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5074);
          wz5068.descend_to(&p5075);
          wz5068.set_val(());
          wz5068.ascend((&p5075).len());
          wz5068.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5076 = s5067;
    rt.leave();
    res5076
}

fn r493(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5080 = b0.path().len();
    rt.enter();
    let mut s5077 = zp::Space::new();
    {
      let mut wz5078 = s5077.write_zipper();
      for h5079 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5079);
        let s5081 = r477(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5078.join_map_into(s5081);
        b0.ascend_byte();
      }
      for h5082 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5082);
        let s5083 = r496(rt, d5080 + 1, &mut *b0);
        wz5078.join_map_into(s5083);
        if !(b0.child_mask()).is_empty_mask() {
          let p5084 = zp::cat_path(&b0.path()[n0..d5080], b"\x01");
          let p5085 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5084);
          wz5078.descend_to(&p5085);
          wz5078.set_val(());
          wz5078.ascend((&p5085).len());
          wz5078.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5086 = s5077;
    rt.leave();
    res5086
}

fn r494(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5090 = b0.path().len();
    rt.enter();
    let mut s5087 = zp::Space::new();
    {
      let mut wz5088 = s5087.write_zipper();
      for h5089 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5089);
        let s5091 = r478(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5088.join_map_into(s5091);
        b0.ascend_byte();
      }
      for h5092 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5092);
        let s5093 = r496(rt, d5090 + 1, &mut *b0);
        wz5088.join_map_into(s5093);
        if !(b0.child_mask()).is_empty_mask() {
          let p5094 = zp::cat_path(&b0.path()[n0..d5090], b"\x01");
          let p5095 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p5094);
          wz5088.descend_to(&p5095);
          wz5088.set_val(());
          wz5088.ascend((&p5095).len());
          wz5088.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5096 = s5087;
    rt.leave();
    res5096
}

fn r495(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d5100 = b0.path().len();
    rt.enter();
    let mut s5097 = zp::Space::new();
    {
      let mut wz5098 = s5097.write_zipper();
      for h5099 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5099);
        let s5101 = r479(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz5098.join_map_into(s5101);
        b0.ascend_byte();
      }
      for h5102 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5102);
        let s5103 = r497(rt, d5100 + 1, &mut *b0);
        wz5098.join_map_into(s5103);
        if !(b0.child_mask()).is_empty_mask() {
          let p5104 = zp::cat_path(&b0.path()[n0..d5100], b"\x01");
          let p5105 = zp::cat_path(b"\x01\x00\x00\x00\x00\x01\x01", &p5104);
          wz5098.descend_to(&p5105);
          wz5098.set_val(());
          wz5098.ascend((&p5105).len());
          wz5098.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res5106 = s5097;
    rt.leave();
    res5106
}

fn r496(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d5110 = b0.path().len();
    rt.enter();
    let mut s5107 = zp::Space::new();
    {
      let mut wz5108 = s5107.write_zipper();
      for h5109 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5109);
        let s5111 = r496(rt, n0, &mut *b0);
        wz5108.join_map_into(s5111);
        b0.ascend_byte();
      }
      for h5112 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5112);
        let s5113 = r498(rt, n0, &mut *b0);
        wz5108.join_map_into(s5113);
        b0.ascend_byte();
      }
    }
    let res5114 = s5107;
    rt.leave();
    res5114
}

fn r497(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d5118 = b0.path().len();
    rt.enter();
    let mut s5115 = zp::Space::new();
    {
      let mut wz5116 = s5115.write_zipper();
      for h5117 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5117);
        let s5119 = r497(rt, n0, &mut *b0);
        wz5116.join_map_into(s5119);
        b0.ascend_byte();
      }
      for h5120 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5120);
        let s5121 = r499(rt, n0, &mut *b0);
        wz5116.join_map_into(s5121);
        b0.ascend_byte();
      }
    }
    let res5122 = s5115;
    rt.leave();
    res5122
}

fn r498(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d5126 = b0.path().len();
    rt.enter();
    let mut s5123 = zp::Space::new();
    {
      let mut wz5124 = s5123.write_zipper();
      for h5125 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5125);
        let s5127 = r496(rt, n0, &mut *b0);
        wz5124.join_map_into(s5127);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p5128 = zp::cat_path(&b0.path()[n0..d5126], b"\x01");
        let p5129 = zp::cat_path(b"\x01\x00\x00\x00\x01\x01", &p5128);
        wz5124.descend_to(&p5129);
        wz5124.set_val(());
        wz5124.ascend((&p5129).len());
      }
    }
    let res5130 = s5123;
    rt.leave();
    res5130
}

fn r499(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d5134 = b0.path().len();
    rt.enter();
    let mut s5131 = zp::Space::new();
    {
      let mut wz5132 = s5131.write_zipper();
      for h5133 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h5133);
        let s5135 = r497(rt, n0, &mut *b0);
        wz5132.join_map_into(s5135);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p5136 = zp::cat_path(&b0.path()[n0..d5134], b"\x01");
        let p5137 = zp::cat_path(b"\x01\x00\x00\x00\x01\x00\x01\x01", &p5136);
        wz5132.descend_to(&p5137);
        wz5132.set_val(());
        wz5132.ascend((&p5137).len());
      }
    }
    let res5138 = s5131;
    rt.leave();
    res5138
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); std::sync::LazyLock::force(&L12); std::sync::LazyLock::force(&L13); std::sync::LazyLock::force(&L14); std::sync::LazyLock::force(&L15); std::sync::LazyLock::force(&L16); std::sync::LazyLock::force(&L17); std::sync::LazyLock::force(&L18); std::sync::LazyLock::force(&L19); std::sync::LazyLock::force(&L20); std::sync::LazyLock::force(&L21); std::sync::LazyLock::force(&L22); std::sync::LazyLock::force(&L23); std::sync::LazyLock::force(&L24); std::sync::LazyLock::force(&L25); std::sync::LazyLock::force(&L26); std::sync::LazyLock::force(&L27); std::sync::LazyLock::force(&L28); std::sync::LazyLock::force(&L29); std::sync::LazyLock::force(&L30); std::sync::LazyLock::force(&L31); std::sync::LazyLock::force(&L32); std::sync::LazyLock::force(&L33); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, 0, &mut i.m[0].read_zipper());
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "0869f51249dcdff3b2cd", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
