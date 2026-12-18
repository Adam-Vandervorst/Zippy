// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 3002d1d76ef924914b99
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L12: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s7 = zp::res(b0, &L1);
    let s20 = zp::raf(b0, &L1);
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      {
        let mut rz8 = s7.read_zipper();
        for h9 in (rz8.child_mask()).iter() {
          rt.tick();
          rz8.descend_to_byte(h9);
          let p17 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h10 in (rz8.child_mask()).iter() {
            rt.tick();
            rz8.descend_to_byte(h10);
            for h11 in (rz8.child_mask()).iter() {
              rt.tick();
              rz8.descend_to_byte(h11);
              for h12 in (rz8.child_mask()).iter() {
                rt.tick();
                rz8.descend_to_byte(h12);
                for h13 in (rz8.child_mask()).iter() {
                  rt.tick();
                  rz8.descend_to_byte(h13);
                  for h14 in (rz8.child_mask()).iter() {
                    rt.tick();
                    rz8.descend_to_byte(h14);
                    for h15 in (rz8.child_mask()).iter() {
                      rt.tick();
                      rz8.descend_to_byte(h15);
                      for h16 in (rz8.child_mask()).iter() {
                        rt.tick();
                        rz8.descend_to_byte(h16);
                        let s18 = rz8.make_map();
                        let s19 = r4(rt, b"", &p17, &s18, &L0, &L2, &L3, &L4);
                        wz6.join_map_into(s19);
                        rz8.ascend_byte();
                      }
                      rz8.ascend_byte();
                    }
                    rz8.ascend_byte();
                  }
                  rz8.ascend_byte();
                }
                rz8.ascend_byte();
              }
              rz8.ascend_byte();
            }
            rz8.ascend_byte();
          }
          rz8.ascend_byte();
        }
      }
      {
        let mut rz21 = s20.read_zipper();
        for h22 in (rz21.child_mask()).iter() {
          rt.tick();
          rz21.descend_to_byte(h22);
          let hp30 = [h22];
          for h23 in (rz21.child_mask()).iter() {
            rt.tick();
            rz21.descend_to_byte(h23);
            let hp31 = [h23];
            for h24 in (rz21.child_mask()).iter() {
              rt.tick();
              rz21.descend_to_byte(h24);
              let hp32 = [h24];
              for h25 in (rz21.child_mask()).iter() {
                rt.tick();
                rz21.descend_to_byte(h25);
                let hp33 = [h25];
                for h26 in (rz21.child_mask()).iter() {
                  rt.tick();
                  rz21.descend_to_byte(h26);
                  let hp34 = [h26];
                  for h27 in (rz21.child_mask()).iter() {
                    rt.tick();
                    rz21.descend_to_byte(h27);
                    let hp35 = [h27];
                    for h28 in (rz21.child_mask()).iter() {
                      rt.tick();
                      rz21.descend_to_byte(h28);
                      let hp36 = [h28];
                      for h29 in (rz21.child_mask()).iter() {
                        rt.tick();
                        rz21.descend_to_byte(h29);
                        let hp37 = [h29];
                        let p38 = zp::cat_path(a0, &rz21.path()[0..8]);
                        let s39 = rz21.make_map();
                        let s40 = r0(rt, &p38, &s39);
                        wz6.join_map_into(s40);
                        rz21.ascend_byte();
                      }
                      rz21.ascend_byte();
                    }
                    rz21.ascend_byte();
                  }
                  rz21.ascend_byte();
                }
                rz21.ascend_byte();
              }
              rz21.ascend_byte();
            }
            rz21.ascend_byte();
          }
          rz21.ascend_byte();
        }
      }
    }
    let res41 = s5;
    rt.leave();
    res41
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s44 = zp::res(b0, &L1);
    let s57 = zp::raf(b0, &L1);
    let mut s42 = zp::Space::new();
    {
      let mut wz43 = s42.write_zipper();
      {
        let mut rz45 = s44.read_zipper();
        for h46 in (rz45.child_mask()).iter() {
          rt.tick();
          rz45.descend_to_byte(h46);
          let p54 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h47 in (rz45.child_mask()).iter() {
            rt.tick();
            rz45.descend_to_byte(h47);
            for h48 in (rz45.child_mask()).iter() {
              rt.tick();
              rz45.descend_to_byte(h48);
              for h49 in (rz45.child_mask()).iter() {
                rt.tick();
                rz45.descend_to_byte(h49);
                for h50 in (rz45.child_mask()).iter() {
                  rt.tick();
                  rz45.descend_to_byte(h50);
                  for h51 in (rz45.child_mask()).iter() {
                    rt.tick();
                    rz45.descend_to_byte(h51);
                    for h52 in (rz45.child_mask()).iter() {
                      rt.tick();
                      rz45.descend_to_byte(h52);
                      for h53 in (rz45.child_mask()).iter() {
                        rt.tick();
                        rz45.descend_to_byte(h53);
                        let s55 = rz45.make_map();
                        let s56 = r5(rt, b"", &p54, &s55, &L0, &L5, &L6, &L4);
                        wz43.join_map_into(s56);
                        rz45.ascend_byte();
                      }
                      rz45.ascend_byte();
                    }
                    rz45.ascend_byte();
                  }
                  rz45.ascend_byte();
                }
                rz45.ascend_byte();
              }
              rz45.ascend_byte();
            }
            rz45.ascend_byte();
          }
          rz45.ascend_byte();
        }
      }
      {
        let mut rz58 = s57.read_zipper();
        for h59 in (rz58.child_mask()).iter() {
          rt.tick();
          rz58.descend_to_byte(h59);
          let hp67 = [h59];
          for h60 in (rz58.child_mask()).iter() {
            rt.tick();
            rz58.descend_to_byte(h60);
            let hp68 = [h60];
            for h61 in (rz58.child_mask()).iter() {
              rt.tick();
              rz58.descend_to_byte(h61);
              let hp69 = [h61];
              for h62 in (rz58.child_mask()).iter() {
                rt.tick();
                rz58.descend_to_byte(h62);
                let hp70 = [h62];
                for h63 in (rz58.child_mask()).iter() {
                  rt.tick();
                  rz58.descend_to_byte(h63);
                  let hp71 = [h63];
                  for h64 in (rz58.child_mask()).iter() {
                    rt.tick();
                    rz58.descend_to_byte(h64);
                    let hp72 = [h64];
                    for h65 in (rz58.child_mask()).iter() {
                      rt.tick();
                      rz58.descend_to_byte(h65);
                      let hp73 = [h65];
                      for h66 in (rz58.child_mask()).iter() {
                        rt.tick();
                        rz58.descend_to_byte(h66);
                        let hp74 = [h66];
                        let p75 = zp::cat_path(a0, &rz58.path()[0..8]);
                        let s76 = rz58.make_map();
                        let s77 = r1(rt, &p75, &s76);
                        wz43.join_map_into(s77);
                        rz58.ascend_byte();
                      }
                      rz58.ascend_byte();
                    }
                    rz58.ascend_byte();
                  }
                  rz58.ascend_byte();
                }
                rz58.ascend_byte();
              }
              rz58.ascend_byte();
            }
            rz58.ascend_byte();
          }
          rz58.ascend_byte();
        }
      }
    }
    let res78 = s42;
    rt.leave();
    res78
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s81 = zp::res(b0, &L1);
    let s96 = zp::raf(b0, &L1);
    let mut s79 = zp::Space::new();
    {
      let mut wz80 = s79.write_zipper();
      {
        let mut rz82 = s81.read_zipper();
        for h83 in (rz82.child_mask()).iter() {
          rt.tick();
          rz82.descend_to_byte(h83);
          let p91 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h84 in (rz82.child_mask()).iter() {
            rt.tick();
            rz82.descend_to_byte(h84);
            for h85 in (rz82.child_mask()).iter() {
              rt.tick();
              rz82.descend_to_byte(h85);
              for h86 in (rz82.child_mask()).iter() {
                rt.tick();
                rz82.descend_to_byte(h86);
                for h87 in (rz82.child_mask()).iter() {
                  rt.tick();
                  rz82.descend_to_byte(h87);
                  for h88 in (rz82.child_mask()).iter() {
                    rt.tick();
                    rz82.descend_to_byte(h88);
                    for h89 in (rz82.child_mask()).iter() {
                      rt.tick();
                      rz82.descend_to_byte(h89);
                      for h90 in (rz82.child_mask()).iter() {
                        rt.tick();
                        rz82.descend_to_byte(h90);
                        rz82.descend_to(b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00");
                        let s92 = rz82.make_map();
                        rz82.ascend(16);
                        let s93 = zp::sub(&L0, &s92);
                        let s94 = rz82.make_map();
                        let s95 = r6(rt, b"", &p91, &s93, &s94, &L0, &L7, &L8, &L4);
                        wz80.join_map_into(s95);
                        rz82.ascend_byte();
                      }
                      rz82.ascend_byte();
                    }
                    rz82.ascend_byte();
                  }
                  rz82.ascend_byte();
                }
                rz82.ascend_byte();
              }
              rz82.ascend_byte();
            }
            rz82.ascend_byte();
          }
          rz82.ascend_byte();
        }
      }
      {
        let mut rz97 = s96.read_zipper();
        for h98 in (rz97.child_mask()).iter() {
          rt.tick();
          rz97.descend_to_byte(h98);
          let hp106 = [h98];
          for h99 in (rz97.child_mask()).iter() {
            rt.tick();
            rz97.descend_to_byte(h99);
            let hp107 = [h99];
            for h100 in (rz97.child_mask()).iter() {
              rt.tick();
              rz97.descend_to_byte(h100);
              let hp108 = [h100];
              for h101 in (rz97.child_mask()).iter() {
                rt.tick();
                rz97.descend_to_byte(h101);
                let hp109 = [h101];
                for h102 in (rz97.child_mask()).iter() {
                  rt.tick();
                  rz97.descend_to_byte(h102);
                  let hp110 = [h102];
                  for h103 in (rz97.child_mask()).iter() {
                    rt.tick();
                    rz97.descend_to_byte(h103);
                    let hp111 = [h103];
                    for h104 in (rz97.child_mask()).iter() {
                      rt.tick();
                      rz97.descend_to_byte(h104);
                      let hp112 = [h104];
                      for h105 in (rz97.child_mask()).iter() {
                        rt.tick();
                        rz97.descend_to_byte(h105);
                        let hp113 = [h105];
                        let p114 = zp::cat_path(a0, &rz97.path()[0..8]);
                        let s115 = rz97.make_map();
                        let s116 = r2(rt, &p114, &s115);
                        wz80.join_map_into(s116);
                        rz97.ascend_byte();
                      }
                      rz97.ascend_byte();
                    }
                    rz97.ascend_byte();
                  }
                  rz97.ascend_byte();
                }
                rz97.ascend_byte();
              }
              rz97.ascend_byte();
            }
            rz97.ascend_byte();
          }
          rz97.ascend_byte();
        }
      }
    }
    let res117 = s79;
    rt.leave();
    res117
}

fn r3(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s120 = zp::raf(b0, &L1);
    let s141 = zp::res(b0, &L1);
    let mut s118 = zp::Space::new();
    {
      let mut wz119 = s118.write_zipper();
      {
        let mut rz121 = s120.read_zipper();
        for h122 in (rz121.child_mask()).iter() {
          rt.tick();
          rz121.descend_to_byte(h122);
          let hp130 = [h122];
          for h123 in (rz121.child_mask()).iter() {
            rt.tick();
            rz121.descend_to_byte(h123);
            let hp131 = [h123];
            for h124 in (rz121.child_mask()).iter() {
              rt.tick();
              rz121.descend_to_byte(h124);
              let hp132 = [h124];
              for h125 in (rz121.child_mask()).iter() {
                rt.tick();
                rz121.descend_to_byte(h125);
                let hp133 = [h125];
                for h126 in (rz121.child_mask()).iter() {
                  rt.tick();
                  rz121.descend_to_byte(h126);
                  let hp134 = [h126];
                  for h127 in (rz121.child_mask()).iter() {
                    rt.tick();
                    rz121.descend_to_byte(h127);
                    let hp135 = [h127];
                    for h128 in (rz121.child_mask()).iter() {
                      rt.tick();
                      rz121.descend_to_byte(h128);
                      let hp136 = [h128];
                      for h129 in (rz121.child_mask()).iter() {
                        rt.tick();
                        rz121.descend_to_byte(h129);
                        let hp137 = [h129];
                        let p138 = zp::cat_path(a0, &rz121.path()[0..8]);
                        let s139 = rz121.make_map();
                        let s140 = r3(rt, &p138, &s139);
                        wz119.join_map_into(s140);
                        rz121.ascend_byte();
                      }
                      rz121.ascend_byte();
                    }
                    rz121.ascend_byte();
                  }
                  rz121.ascend_byte();
                }
                rz121.ascend_byte();
              }
              rz121.ascend_byte();
            }
            rz121.ascend_byte();
          }
          rz121.ascend_byte();
        }
      }
      let g142 = { let mut z = s141.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g142 {
        let p143 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        wz119.descend_to(&p143);
        let s144 = zp::unwrap(&L11, &p143);
        let s145 = zp::unwrap(&L12, &p143);
        let s146 = r7(rt, b"", b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00", &p143, &L0, &L9, &L10, &s144, &s145);
        let s147 = zp::inter(&s146, &L4);
        wz119.join_map_into(s147);
        wz119.ascend((&p143).len());
      }
    }
    let res148 = s118;
    rt.leave();
    res148
}

fn r4(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let s151 = zp::res(b0, &L1);
    let s164 = zp::raf(b0, &L1);
    let mut s149 = zp::Space::new();
    {
      let mut wz150 = s149.write_zipper();
      {
        let mut rz152 = s151.read_zipper();
        for h153 in (rz152.child_mask()).iter() {
          rt.tick();
          rz152.descend_to_byte(h153);
          let p161 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h154 in (rz152.child_mask()).iter() {
            rt.tick();
            rz152.descend_to_byte(h154);
            for h155 in (rz152.child_mask()).iter() {
              rt.tick();
              rz152.descend_to_byte(h155);
              for h156 in (rz152.child_mask()).iter() {
                rt.tick();
                rz152.descend_to_byte(h156);
                for h157 in (rz152.child_mask()).iter() {
                  rt.tick();
                  rz152.descend_to_byte(h157);
                  for h158 in (rz152.child_mask()).iter() {
                    rt.tick();
                    rz152.descend_to_byte(h158);
                    for h159 in (rz152.child_mask()).iter() {
                      rt.tick();
                      rz152.descend_to_byte(h159);
                      for h160 in (rz152.child_mask()).iter() {
                        rt.tick();
                        rz152.descend_to_byte(h160);
                        let s162 = rz152.make_map();
                        let s163 = r8(rt, b"", a1, &p161, &s162, b1, b2, b3, b4);
                        wz150.join_map_into(s163);
                        rz152.ascend_byte();
                      }
                      rz152.ascend_byte();
                    }
                    rz152.ascend_byte();
                  }
                  rz152.ascend_byte();
                }
                rz152.ascend_byte();
              }
              rz152.ascend_byte();
            }
            rz152.ascend_byte();
          }
          rz152.ascend_byte();
        }
      }
      {
        let mut rz165 = s164.read_zipper();
        for h166 in (rz165.child_mask()).iter() {
          rt.tick();
          rz165.descend_to_byte(h166);
          let hp174 = [h166];
          for h167 in (rz165.child_mask()).iter() {
            rt.tick();
            rz165.descend_to_byte(h167);
            let hp175 = [h167];
            for h168 in (rz165.child_mask()).iter() {
              rt.tick();
              rz165.descend_to_byte(h168);
              let hp176 = [h168];
              for h169 in (rz165.child_mask()).iter() {
                rt.tick();
                rz165.descend_to_byte(h169);
                let hp177 = [h169];
                for h170 in (rz165.child_mask()).iter() {
                  rt.tick();
                  rz165.descend_to_byte(h170);
                  let hp178 = [h170];
                  for h171 in (rz165.child_mask()).iter() {
                    rt.tick();
                    rz165.descend_to_byte(h171);
                    let hp179 = [h171];
                    for h172 in (rz165.child_mask()).iter() {
                      rt.tick();
                      rz165.descend_to_byte(h172);
                      let hp180 = [h172];
                      for h173 in (rz165.child_mask()).iter() {
                        rt.tick();
                        rz165.descend_to_byte(h173);
                        let hp181 = [h173];
                        let p182 = zp::cat_path(a0, &rz165.path()[0..8]);
                        let s183 = rz165.make_map();
                        let s184 = r4(rt, &p182, a1, &s183, b1, b2, b3, b4);
                        wz150.join_map_into(s184);
                        rz165.ascend_byte();
                      }
                      rz165.ascend_byte();
                    }
                    rz165.ascend_byte();
                  }
                  rz165.ascend_byte();
                }
                rz165.ascend_byte();
              }
              rz165.ascend_byte();
            }
            rz165.ascend_byte();
          }
          rz165.ascend_byte();
        }
      }
    }
    let res185 = s149;
    rt.leave();
    res185
}

fn r5(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let s188 = zp::res(b0, &L1);
    let s203 = zp::raf(b0, &L1);
    let mut s186 = zp::Space::new();
    {
      let mut wz187 = s186.write_zipper();
      {
        let mut rz189 = s188.read_zipper();
        for h190 in (rz189.child_mask()).iter() {
          rt.tick();
          rz189.descend_to_byte(h190);
          let p198 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h191 in (rz189.child_mask()).iter() {
            rt.tick();
            rz189.descend_to_byte(h191);
            for h192 in (rz189.child_mask()).iter() {
              rt.tick();
              rz189.descend_to_byte(h192);
              for h193 in (rz189.child_mask()).iter() {
                rt.tick();
                rz189.descend_to_byte(h193);
                for h194 in (rz189.child_mask()).iter() {
                  rt.tick();
                  rz189.descend_to_byte(h194);
                  for h195 in (rz189.child_mask()).iter() {
                    rt.tick();
                    rz189.descend_to_byte(h195);
                    for h196 in (rz189.child_mask()).iter() {
                      rt.tick();
                      rz189.descend_to_byte(h196);
                      for h197 in (rz189.child_mask()).iter() {
                        rt.tick();
                        rz189.descend_to_byte(h197);
                        rz189.descend_to(b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00");
                        let s199 = rz189.make_map();
                        rz189.ascend(16);
                        let s200 = zp::sub(&L0, &s199);
                        let s201 = rz189.make_map();
                        let s202 = r9(rt, b"", a1, &p198, &s200, &s201, b1, b2, b3, b4);
                        wz187.join_map_into(s202);
                        rz189.ascend_byte();
                      }
                      rz189.ascend_byte();
                    }
                    rz189.ascend_byte();
                  }
                  rz189.ascend_byte();
                }
                rz189.ascend_byte();
              }
              rz189.ascend_byte();
            }
            rz189.ascend_byte();
          }
          rz189.ascend_byte();
        }
      }
      {
        let mut rz204 = s203.read_zipper();
        for h205 in (rz204.child_mask()).iter() {
          rt.tick();
          rz204.descend_to_byte(h205);
          let hp213 = [h205];
          for h206 in (rz204.child_mask()).iter() {
            rt.tick();
            rz204.descend_to_byte(h206);
            let hp214 = [h206];
            for h207 in (rz204.child_mask()).iter() {
              rt.tick();
              rz204.descend_to_byte(h207);
              let hp215 = [h207];
              for h208 in (rz204.child_mask()).iter() {
                rt.tick();
                rz204.descend_to_byte(h208);
                let hp216 = [h208];
                for h209 in (rz204.child_mask()).iter() {
                  rt.tick();
                  rz204.descend_to_byte(h209);
                  let hp217 = [h209];
                  for h210 in (rz204.child_mask()).iter() {
                    rt.tick();
                    rz204.descend_to_byte(h210);
                    let hp218 = [h210];
                    for h211 in (rz204.child_mask()).iter() {
                      rt.tick();
                      rz204.descend_to_byte(h211);
                      let hp219 = [h211];
                      for h212 in (rz204.child_mask()).iter() {
                        rt.tick();
                        rz204.descend_to_byte(h212);
                        let hp220 = [h212];
                        let p221 = zp::cat_path(a0, &rz204.path()[0..8]);
                        let s222 = rz204.make_map();
                        let s223 = r5(rt, &p221, a1, &s222, b1, b2, b3, b4);
                        wz187.join_map_into(s223);
                        rz204.ascend_byte();
                      }
                      rz204.ascend_byte();
                    }
                    rz204.ascend_byte();
                  }
                  rz204.ascend_byte();
                }
                rz204.ascend_byte();
              }
              rz204.ascend_byte();
            }
            rz204.ascend_byte();
          }
          rz204.ascend_byte();
        }
      }
    }
    let res224 = s186;
    rt.leave();
    res224
}

fn r6(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    rt.enter();
    let s227 = zp::raf(b0, &L1);
    let s248 = zp::res(b0, &L1);
    let mut s225 = zp::Space::new();
    {
      let mut wz226 = s225.write_zipper();
      {
        let mut rz228 = s227.read_zipper();
        for h229 in (rz228.child_mask()).iter() {
          rt.tick();
          rz228.descend_to_byte(h229);
          let hp237 = [h229];
          for h230 in (rz228.child_mask()).iter() {
            rt.tick();
            rz228.descend_to_byte(h230);
            let hp238 = [h230];
            for h231 in (rz228.child_mask()).iter() {
              rt.tick();
              rz228.descend_to_byte(h231);
              let hp239 = [h231];
              for h232 in (rz228.child_mask()).iter() {
                rt.tick();
                rz228.descend_to_byte(h232);
                let hp240 = [h232];
                for h233 in (rz228.child_mask()).iter() {
                  rt.tick();
                  rz228.descend_to_byte(h233);
                  let hp241 = [h233];
                  for h234 in (rz228.child_mask()).iter() {
                    rt.tick();
                    rz228.descend_to_byte(h234);
                    let hp242 = [h234];
                    for h235 in (rz228.child_mask()).iter() {
                      rt.tick();
                      rz228.descend_to_byte(h235);
                      let hp243 = [h235];
                      for h236 in (rz228.child_mask()).iter() {
                        rt.tick();
                        rz228.descend_to_byte(h236);
                        let hp244 = [h236];
                        let p245 = zp::cat_path(a0, &rz228.path()[0..8]);
                        let s246 = rz228.make_map();
                        let s247 = r6(rt, &p245, a1, &s246, b1, b2, b3, b4, b5);
                        wz226.join_map_into(s247);
                        rz228.ascend_byte();
                      }
                      rz228.ascend_byte();
                    }
                    rz228.ascend_byte();
                  }
                  rz228.ascend_byte();
                }
                rz228.ascend_byte();
              }
              rz228.ascend_byte();
            }
            rz228.ascend_byte();
          }
          rz228.ascend_byte();
        }
      }
      let g249 = { let mut z = s248.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g249 {
        let p250 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p251 = zp::cat_path(&p250, a1);
        wz226.descend_to(&p251);
        let s252 = zp::unwrap(&L11, &p250);
        let s253 = zp::unwrap(&L12, &p250);
        let s254 = r7(rt, b"", b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p250, b2, b3, b4, &s252, &s253);
        let s255 = zp::inter(&s254, b5);
        wz226.join_map_into(s255);
        wz226.join_map_into(b1.clone());
        wz226.ascend((&p251).len());
      }
    }
    let res256 = s225;
    rt.leave();
    res256
}

fn r7(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let s259 = zp::raf(b0, &L1);
    let s280 = zp::res(b0, &L1);
    let mut s257 = zp::Space::new();
    {
      let mut wz258 = s257.write_zipper();
      {
        let mut rz260 = s259.read_zipper();
        for h261 in (rz260.child_mask()).iter() {
          rt.tick();
          rz260.descend_to_byte(h261);
          let hp269 = [h261];
          for h262 in (rz260.child_mask()).iter() {
            rt.tick();
            rz260.descend_to_byte(h262);
            let hp270 = [h262];
            for h263 in (rz260.child_mask()).iter() {
              rt.tick();
              rz260.descend_to_byte(h263);
              let hp271 = [h263];
              for h264 in (rz260.child_mask()).iter() {
                rt.tick();
                rz260.descend_to_byte(h264);
                let hp272 = [h264];
                for h265 in (rz260.child_mask()).iter() {
                  rt.tick();
                  rz260.descend_to_byte(h265);
                  let hp273 = [h265];
                  for h266 in (rz260.child_mask()).iter() {
                    rt.tick();
                    rz260.descend_to_byte(h266);
                    let hp274 = [h266];
                    for h267 in (rz260.child_mask()).iter() {
                      rt.tick();
                      rz260.descend_to_byte(h267);
                      let hp275 = [h267];
                      for h268 in (rz260.child_mask()).iter() {
                        rt.tick();
                        rz260.descend_to_byte(h268);
                        let hp276 = [h268];
                        let p277 = zp::cat_path(a0, &rz260.path()[0..8]);
                        let s278 = rz260.make_map();
                        let s279 = r7(rt, &p277, a1, a2, &s278, b1, b2, b3, b4);
                        wz258.join_map_into(s279);
                        rz260.ascend_byte();
                      }
                      rz260.ascend_byte();
                    }
                    rz260.ascend_byte();
                  }
                  rz260.ascend_byte();
                }
                rz260.ascend_byte();
              }
              rz260.ascend_byte();
            }
            rz260.ascend_byte();
          }
          rz260.ascend_byte();
        }
      }
      let g281 = { let mut z = s280.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g281 {
        wz258.descend_to(a1);
        let p282 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        wz258.descend_to(&p282);
        wz258.set_val(());
        wz258.ascend((&p282).len());
        wz258.ascend((a1).len());
        wz258.descend_to(&p282);
        wz258.descend_to(a2);
        wz258.set_val(());
        wz258.ascend((a2).len());
        wz258.ascend((&p282).len());
        let mut s283 = zp::Space::new();
        {
          let mut wz284 = s283.write_zipper();
          {
            let mut rz285 = b1.read_zipper();
            rz285.descend_to(&p282);
            wz284.join_into(&rz285);
          }
          {
            let mut rz286 = b2.read_zipper();
            rz286.descend_to(&p282);
            wz284.join_into(&rz286);
          }
        }
        let mut s287 = zp::Space::new();
        {
          let mut wz288 = s287.write_zipper();
          {
            let mut rz289 = b3.read_zipper();
            rz289.descend_to(&p282);
            wz288.join_into(&rz289);
          }
          {
            let mut rz290 = b4.read_zipper();
            rz290.descend_to(&p282);
            wz288.join_into(&rz290);
          }
        }
        zp::cat_into(&mut wz258, &s283, &s287);
      }
    }
    let res291 = s257;
    rt.leave();
    res291
}

fn r8(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let s294 = zp::res(b0, &L1);
    let s309 = zp::raf(b0, &L1);
    let mut s292 = zp::Space::new();
    {
      let mut wz293 = s292.write_zipper();
      {
        let mut rz295 = s294.read_zipper();
        for h296 in (rz295.child_mask()).iter() {
          rt.tick();
          rz295.descend_to_byte(h296);
          let p304 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h297 in (rz295.child_mask()).iter() {
            rt.tick();
            rz295.descend_to_byte(h297);
            for h298 in (rz295.child_mask()).iter() {
              rt.tick();
              rz295.descend_to_byte(h298);
              for h299 in (rz295.child_mask()).iter() {
                rt.tick();
                rz295.descend_to_byte(h299);
                for h300 in (rz295.child_mask()).iter() {
                  rt.tick();
                  rz295.descend_to_byte(h300);
                  for h301 in (rz295.child_mask()).iter() {
                    rt.tick();
                    rz295.descend_to_byte(h301);
                    for h302 in (rz295.child_mask()).iter() {
                      rt.tick();
                      rz295.descend_to_byte(h302);
                      for h303 in (rz295.child_mask()).iter() {
                        rt.tick();
                        rz295.descend_to_byte(h303);
                        rz295.descend_to(b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
                        let s305 = rz295.make_map();
                        rz295.ascend(16);
                        let s306 = zp::sub(&L0, &s305);
                        let s307 = rz295.make_map();
                        let s308 = r10(rt, b"", a1, a2, &p304, &s306, &s307, b1, b2, b3, b4);
                        wz293.join_map_into(s308);
                        rz295.ascend_byte();
                      }
                      rz295.ascend_byte();
                    }
                    rz295.ascend_byte();
                  }
                  rz295.ascend_byte();
                }
                rz295.ascend_byte();
              }
              rz295.ascend_byte();
            }
            rz295.ascend_byte();
          }
          rz295.ascend_byte();
        }
      }
      {
        let mut rz310 = s309.read_zipper();
        for h311 in (rz310.child_mask()).iter() {
          rt.tick();
          rz310.descend_to_byte(h311);
          let hp319 = [h311];
          for h312 in (rz310.child_mask()).iter() {
            rt.tick();
            rz310.descend_to_byte(h312);
            let hp320 = [h312];
            for h313 in (rz310.child_mask()).iter() {
              rt.tick();
              rz310.descend_to_byte(h313);
              let hp321 = [h313];
              for h314 in (rz310.child_mask()).iter() {
                rt.tick();
                rz310.descend_to_byte(h314);
                let hp322 = [h314];
                for h315 in (rz310.child_mask()).iter() {
                  rt.tick();
                  rz310.descend_to_byte(h315);
                  let hp323 = [h315];
                  for h316 in (rz310.child_mask()).iter() {
                    rt.tick();
                    rz310.descend_to_byte(h316);
                    let hp324 = [h316];
                    for h317 in (rz310.child_mask()).iter() {
                      rt.tick();
                      rz310.descend_to_byte(h317);
                      let hp325 = [h317];
                      for h318 in (rz310.child_mask()).iter() {
                        rt.tick();
                        rz310.descend_to_byte(h318);
                        let hp326 = [h318];
                        let p327 = zp::cat_path(a0, &rz310.path()[0..8]);
                        let s328 = rz310.make_map();
                        let s329 = r8(rt, &p327, a1, a2, &s328, b1, b2, b3, b4);
                        wz293.join_map_into(s329);
                        rz310.ascend_byte();
                      }
                      rz310.ascend_byte();
                    }
                    rz310.ascend_byte();
                  }
                  rz310.ascend_byte();
                }
                rz310.ascend_byte();
              }
              rz310.ascend_byte();
            }
            rz310.ascend_byte();
          }
          rz310.ascend_byte();
        }
      }
    }
    let res330 = s292;
    rt.leave();
    res330
}

fn r9(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    rt.enter();
    let s333 = zp::raf(b0, &L1);
    let s354 = zp::res(b0, &L1);
    let mut s331 = zp::Space::new();
    {
      let mut wz332 = s331.write_zipper();
      {
        let mut rz334 = s333.read_zipper();
        for h335 in (rz334.child_mask()).iter() {
          rt.tick();
          rz334.descend_to_byte(h335);
          let hp343 = [h335];
          for h336 in (rz334.child_mask()).iter() {
            rt.tick();
            rz334.descend_to_byte(h336);
            let hp344 = [h336];
            for h337 in (rz334.child_mask()).iter() {
              rt.tick();
              rz334.descend_to_byte(h337);
              let hp345 = [h337];
              for h338 in (rz334.child_mask()).iter() {
                rt.tick();
                rz334.descend_to_byte(h338);
                let hp346 = [h338];
                for h339 in (rz334.child_mask()).iter() {
                  rt.tick();
                  rz334.descend_to_byte(h339);
                  let hp347 = [h339];
                  for h340 in (rz334.child_mask()).iter() {
                    rt.tick();
                    rz334.descend_to_byte(h340);
                    let hp348 = [h340];
                    for h341 in (rz334.child_mask()).iter() {
                      rt.tick();
                      rz334.descend_to_byte(h341);
                      let hp349 = [h341];
                      for h342 in (rz334.child_mask()).iter() {
                        rt.tick();
                        rz334.descend_to_byte(h342);
                        let hp350 = [h342];
                        let p351 = zp::cat_path(a0, &rz334.path()[0..8]);
                        let s352 = rz334.make_map();
                        let s353 = r9(rt, &p351, a1, a2, &s352, b1, b2, b3, b4, b5);
                        wz332.join_map_into(s353);
                        rz334.ascend_byte();
                      }
                      rz334.ascend_byte();
                    }
                    rz334.ascend_byte();
                  }
                  rz334.ascend_byte();
                }
                rz334.ascend_byte();
              }
              rz334.ascend_byte();
            }
            rz334.ascend_byte();
          }
          rz334.ascend_byte();
        }
      }
      let g355 = { let mut z = s354.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g355 {
        let p356 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p357 = zp::cat_path(a1, a2);
        let p358 = zp::cat_path(&p356, &p357);
        wz332.descend_to(&p358);
        let s359 = zp::unwrap(&L11, &p356);
        let s360 = zp::unwrap(&L12, &p356);
        let s361 = r7(rt, b"", b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00", &p356, b2, b3, b4, &s359, &s360);
        let s362 = zp::inter(&s361, b5);
        wz332.join_map_into(s362);
        wz332.join_map_into(b1.clone());
        wz332.ascend((&p358).len());
      }
    }
    let res363 = s331;
    rt.leave();
    res363
}

fn r10(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    rt.enter();
    let s366 = zp::raf(b0, &L1);
    let s387 = zp::res(b0, &L1);
    let mut s364 = zp::Space::new();
    {
      let mut wz365 = s364.write_zipper();
      {
        let mut rz367 = s366.read_zipper();
        for h368 in (rz367.child_mask()).iter() {
          rt.tick();
          rz367.descend_to_byte(h368);
          let hp376 = [h368];
          for h369 in (rz367.child_mask()).iter() {
            rt.tick();
            rz367.descend_to_byte(h369);
            let hp377 = [h369];
            for h370 in (rz367.child_mask()).iter() {
              rt.tick();
              rz367.descend_to_byte(h370);
              let hp378 = [h370];
              for h371 in (rz367.child_mask()).iter() {
                rt.tick();
                rz367.descend_to_byte(h371);
                let hp379 = [h371];
                for h372 in (rz367.child_mask()).iter() {
                  rt.tick();
                  rz367.descend_to_byte(h372);
                  let hp380 = [h372];
                  for h373 in (rz367.child_mask()).iter() {
                    rt.tick();
                    rz367.descend_to_byte(h373);
                    let hp381 = [h373];
                    for h374 in (rz367.child_mask()).iter() {
                      rt.tick();
                      rz367.descend_to_byte(h374);
                      let hp382 = [h374];
                      for h375 in (rz367.child_mask()).iter() {
                        rt.tick();
                        rz367.descend_to_byte(h375);
                        let hp383 = [h375];
                        let p384 = zp::cat_path(a0, &rz367.path()[0..8]);
                        let s385 = rz367.make_map();
                        let s386 = r10(rt, &p384, a1, a2, a3, &s385, b1, b2, b3, b4, b5);
                        wz365.join_map_into(s386);
                        rz367.ascend_byte();
                      }
                      rz367.ascend_byte();
                    }
                    rz367.ascend_byte();
                  }
                  rz367.ascend_byte();
                }
                rz367.ascend_byte();
              }
              rz367.ascend_byte();
            }
            rz367.ascend_byte();
          }
          rz367.ascend_byte();
        }
      }
      let g388 = { let mut z = s387.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g388 {
        let p389 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p390 = zp::cat_path(a1, a2);
        let p391 = zp::cat_path(&p390, a3);
        let p392 = zp::cat_path(&p389, &p391);
        wz365.descend_to(&p392);
        let s393 = zp::unwrap(&L11, &p389);
        let s394 = zp::unwrap(&L12, &p389);
        let s395 = r7(rt, b"", b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p389, b2, b3, b4, &s393, &s394);
        let s396 = zp::inter(&s395, b5);
        wz365.join_map_into(s396);
        wz365.join_map_into(b1.clone());
        wz365.ascend((&p392).len());
      }
    }
    let res397 = s364;
    rt.leave();
    res397
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); std::sync::LazyLock::force(&L12); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r3(rt, b"", &L0);
    let s2 = r2(rt, b"", &s1);
    let s3 = r1(rt, b"", &s2);
    let s4 = r0(rt, b"", &s3);
    s4
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "3002d1d76ef924914b99", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
