// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key f5afad96acafbbf66105
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));

fn f54(rt: &mut zp::Rt, q31: &zp::Space, q36: &[u8], q53: &[u8]) -> zp::Space {
    let mut s55 = zp::Space::new();
    {
      let mut wz56 = s55.write_zipper();
      {
        let mut rz57 = q31.read_zipper();
        for h58 in (rz57.child_mask()).iter() {
          rt.tick();
          rz57.descend_to_byte(h58);
          let hp70 = [h58];
          let p71 = zp::cat_path(q36, &hp70);
          for h59 in (rz57.child_mask()).iter() {
            rt.tick();
            rz57.descend_to_byte(h59);
            let hp72 = [h59];
            let p73 = zp::cat_path(&p71, &hp72);
            for h60 in (rz57.child_mask()).iter() {
              rt.tick();
              rz57.descend_to_byte(h60);
              let hp74 = [h60];
              let p75 = zp::cat_path(&p73, &hp74);
              for h61 in (rz57.child_mask()).iter() {
                rt.tick();
                rz57.descend_to_byte(h61);
                let hp76 = [h61];
                let p77 = zp::cat_path(&p75, &hp76);
                let p78 = zp::cat_path(q53, &p77);
                for h62 in (rz57.child_mask()).iter() {
                  rt.tick();
                  rz57.descend_to_byte(h62);
                  let hp79 = [h62];
                  for h63 in (rz57.child_mask()).iter() {
                    rt.tick();
                    rz57.descend_to_byte(h63);
                    let hp80 = [h63];
                    for h64 in (rz57.child_mask()).iter() {
                      rt.tick();
                      rz57.descend_to_byte(h64);
                      let hp81 = [h64];
                      for h65 in (rz57.child_mask()).iter() {
                        rt.tick();
                        rz57.descend_to_byte(h65);
                        let hp82 = [h65];
                        for h66 in (rz57.child_mask()).iter() {
                          rt.tick();
                          rz57.descend_to_byte(h66);
                          let hp83 = [h66];
                          for h67 in (rz57.child_mask()).iter() {
                            rt.tick();
                            rz57.descend_to_byte(h67);
                            let hp84 = [h67];
                            for h68 in (rz57.child_mask()).iter() {
                              rt.tick();
                              rz57.descend_to_byte(h68);
                              let hp85 = [h68];
                              for h69 in (rz57.child_mask()).iter() {
                                rt.tick();
                                let hp86 = [h69];
                                let p87 = [h62, h63, h64, h65, h66, h67, h68, h69];
                                let p88 = zp::cat_path(&p78, &p87);
                                wz56.descend_to(&p88);
                                let s89 = r0(rt, &p88, b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01", b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00");
                                wz56.join_map_into(s89);
                                wz56.ascend((&p88).len());
                              }
                              rz57.ascend_byte();
                            }
                            rz57.ascend_byte();
                          }
                          rz57.ascend_byte();
                        }
                        rz57.ascend_byte();
                      }
                      rz57.ascend_byte();
                    }
                    rz57.ascend_byte();
                  }
                  rz57.ascend_byte();
                }
                rz57.ascend_byte();
              }
              rz57.ascend_byte();
            }
            rz57.ascend_byte();
          }
          rz57.ascend_byte();
        }
      }
    }
    s55
}

fn f184(rt: &mut zp::Rt, q160: &zp::Space, q165: &[u8], q182: &[u8], q183: &[u8]) -> zp::Space {
    let mut s185 = zp::Space::new();
    {
      let mut wz186 = s185.write_zipper();
      {
        let mut rz187 = q160.read_zipper();
        for h188 in (rz187.child_mask()).iter() {
          rt.tick();
          rz187.descend_to_byte(h188);
          let hp200 = [h188];
          let p201 = zp::cat_path(q182, &hp200);
          let p224 = zp::cat_path(q165, &hp200);
          for h189 in (rz187.child_mask()).iter() {
            rt.tick();
            rz187.descend_to_byte(h189);
            let hp202 = [h189];
            let p203 = zp::cat_path(&p201, &hp202);
            let p225 = zp::cat_path(&p224, &hp202);
            for h190 in (rz187.child_mask()).iter() {
              rt.tick();
              rz187.descend_to_byte(h190);
              let hp204 = [h190];
              let p205 = zp::cat_path(&p203, &hp204);
              let p226 = zp::cat_path(&p225, &hp204);
              for h191 in (rz187.child_mask()).iter() {
                rt.tick();
                rz187.descend_to_byte(h191);
                let hp206 = [h191];
                let p207 = zp::cat_path(&p205, &hp206);
                let p227 = zp::cat_path(&p226, &hp206);
                let p228 = zp::cat_path(q183, &p227);
                for h192 in (rz187.child_mask()).iter() {
                  rt.tick();
                  rz187.descend_to_byte(h192);
                  let hp208 = [h192];
                  let p209 = zp::cat_path(&p207, &hp208);
                  for h193 in (rz187.child_mask()).iter() {
                    rt.tick();
                    rz187.descend_to_byte(h193);
                    let hp210 = [h193];
                    let p211 = zp::cat_path(&p209, &hp210);
                    for h194 in (rz187.child_mask()).iter() {
                      rt.tick();
                      rz187.descend_to_byte(h194);
                      let hp212 = [h194];
                      let p213 = zp::cat_path(&p211, &hp212);
                      for h195 in (rz187.child_mask()).iter() {
                        rt.tick();
                        rz187.descend_to_byte(h195);
                        let hp214 = [h195];
                        let p215 = zp::cat_path(&p213, &hp214);
                        for h196 in (rz187.child_mask()).iter() {
                          rt.tick();
                          rz187.descend_to_byte(h196);
                          let hp216 = [h196];
                          let p217 = zp::cat_path(&p215, &hp216);
                          for h197 in (rz187.child_mask()).iter() {
                            rt.tick();
                            rz187.descend_to_byte(h197);
                            let hp218 = [h197];
                            let p219 = zp::cat_path(&p217, &hp218);
                            for h198 in (rz187.child_mask()).iter() {
                              rt.tick();
                              rz187.descend_to_byte(h198);
                              let hp220 = [h198];
                              let p221 = zp::cat_path(&p219, &hp220);
                              for h199 in (rz187.child_mask()).iter() {
                                rt.tick();
                                let hp222 = [h199];
                                let p223 = zp::cat_path(&p221, &hp222);
                                wz186.descend_to(&p223);
                                let p229 = [h192, h193, h194, h195, h196, h197, h198, h199];
                                let p230 = zp::cat_path(&p228, &p229);
                                let s231 = r0(rt, &p230, b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00", b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00");
                                wz186.join_map_into(s231);
                                wz186.ascend((&p223).len());
                              }
                              rz187.ascend_byte();
                            }
                            rz187.ascend_byte();
                          }
                          rz187.ascend_byte();
                        }
                        rz187.ascend_byte();
                      }
                      rz187.ascend_byte();
                    }
                    rz187.ascend_byte();
                  }
                  rz187.ascend_byte();
                }
                rz187.ascend_byte();
              }
              rz187.ascend_byte();
            }
            rz187.ascend_byte();
          }
          rz187.ascend_byte();
        }
      }
    }
    s185
}

fn f363(rt: &mut zp::Rt, q316: &zp::Space, q355: &[u8], q356: &[u8], q357: &zp::Space, q358: &zp::Space, q361: &[u8], q362: &[u8]) -> zp::Space {
    let mut s364 = zp::Space::new();
    {
      let mut wz365 = s364.write_zipper();
      {
        let mut rz366 = q316.read_zipper();
        for h367 in (rz366.child_mask()).iter() {
          rt.tick();
          rz366.descend_to_byte(h367);
          let hp373 = [h367];
          let p374 = zp::cat_path(q356, &hp373);
          let p387 = zp::cat_path(q355, &hp373);
          for h368 in (rz366.child_mask()).iter() {
            rt.tick();
            rz366.descend_to_byte(h368);
            let hp375 = [h368];
            let p376 = zp::cat_path(&p374, &hp375);
            let p388 = zp::cat_path(&p387, &hp375);
            for h369 in (rz366.child_mask()).iter() {
              rt.tick();
              rz366.descend_to_byte(h369);
              let hp377 = [h369];
              let p378 = zp::cat_path(&p376, &hp377);
              let p389 = zp::cat_path(&p388, &hp377);
              for h370 in (rz366.child_mask()).iter() {
                rt.tick();
                rz366.descend_to_byte(h370);
                let hp379 = [h370];
                let p380 = zp::cat_path(&p378, &hp379);
                let p390 = zp::cat_path(&p389, &hp379);
                for h371 in (rz366.child_mask()).iter() {
                  rt.tick();
                  rz366.descend_to_byte(h371);
                  let hp381 = [h371];
                  let p382 = zp::cat_path(&p380, &hp381);
                  let p391 = zp::cat_path(&p390, &hp381);
                  for h372 in (rz366.child_mask()).iter() {
                    rt.tick();
                    let hp383 = [h372];
                    let p384 = zp::cat_path(&p382, &hp383);
                    let p385 = zp::cat_path(q361, &p384);
                    let p386 = zp::cat_path(&p385, q362);
                    wz365.descend_to(&p386);
                    let p392 = zp::cat_path(&p391, &hp383);
                    {
                      let mut rz393 = q357.read_zipper();
                      rz393.descend_to(&p392);
                      wz365.join_into(&rz393);
                    }
                    wz365.join_map_into(q358.clone());
                    wz365.ascend((&p386).len());
                  }
                  rz366.ascend_byte();
                }
                rz366.ascend_byte();
              }
              rz366.ascend_byte();
            }
            rz366.ascend_byte();
          }
          rz366.ascend_byte();
        }
      }
    }
    s364
}

fn f292(rt: &mut zp::Rt, q261: &zp::Space, q269: &[u8], q270: &zp::Space, q272: &zp::Space, q291: &[u8]) -> zp::Space {
    let mut s293 = zp::Space::new();
    {
      let mut wz294 = s293.write_zipper();
      {
        let mut rz295 = q261.read_zipper();
        for h296 in (rz295.child_mask()).iter() {
          rt.tick();
          rz295.descend_to_byte(h296);
          let hp317 = [h296];
          let p318 = zp::cat_path(q269, &hp317);
          for h297 in (rz295.child_mask()).iter() {
            rt.tick();
            rz295.descend_to_byte(h297);
            let hp319 = [h297];
            let p320 = zp::cat_path(&p318, &hp319);
            for h298 in (rz295.child_mask()).iter() {
              rt.tick();
              rz295.descend_to_byte(h298);
              let hp321 = [h298];
              let p322 = zp::cat_path(&p320, &hp321);
              for h299 in (rz295.child_mask()).iter() {
                rt.tick();
                rz295.descend_to_byte(h299);
                let hp323 = [h299];
                let p324 = zp::cat_path(&p322, &hp323);
                for h300 in (rz295.child_mask()).iter() {
                  rt.tick();
                  rz295.descend_to_byte(h300);
                  let hp325 = [h300];
                  let p326 = zp::cat_path(&p324, &hp325);
                  for h301 in (rz295.child_mask()).iter() {
                    rt.tick();
                    rz295.descend_to_byte(h301);
                    let hp327 = [h301];
                    let p328 = zp::cat_path(&p326, &hp327);
                    for h302 in (rz295.child_mask()).iter() {
                      rt.tick();
                      rz295.descend_to_byte(h302);
                      let hp329 = [h302];
                      let p330 = zp::cat_path(&p328, &hp329);
                      for h303 in (rz295.child_mask()).iter() {
                        rt.tick();
                        rz295.descend_to_byte(h303);
                        let hp331 = [h303];
                        let p332 = zp::cat_path(&p330, &hp331);
                        for h304 in (rz295.child_mask()).iter() {
                          rt.tick();
                          rz295.descend_to_byte(h304);
                          let hp333 = [h304];
                          let p334 = zp::cat_path(&p332, &hp333);
                          let p359 = zp::cat_path(&p318, &rz295.path()[1..9]);
                          for h305 in (rz295.child_mask()).iter() {
                            rt.tick();
                            rz295.descend_to_byte(h305);
                            let hp335 = [h305];
                            let p336 = zp::cat_path(&p334, &hp335);
                            for h306 in (rz295.child_mask()).iter() {
                              rt.tick();
                              rz295.descend_to_byte(h306);
                              let hp337 = [h306];
                              let p338 = zp::cat_path(&p336, &hp337);
                              for h307 in (rz295.child_mask()).iter() {
                                rt.tick();
                                rz295.descend_to_byte(h307);
                                let hp339 = [h307];
                                let p340 = zp::cat_path(&p338, &hp339);
                                for h308 in (rz295.child_mask()).iter() {
                                  rt.tick();
                                  rz295.descend_to_byte(h308);
                                  let hp341 = [h308];
                                  let p342 = zp::cat_path(&p340, &hp341);
                                  for h309 in (rz295.child_mask()).iter() {
                                    rt.tick();
                                    rz295.descend_to_byte(h309);
                                    let hp343 = [h309];
                                    let p344 = zp::cat_path(&p342, &hp343);
                                    for h310 in (rz295.child_mask()).iter() {
                                      rt.tick();
                                      rz295.descend_to_byte(h310);
                                      let hp345 = [h310];
                                      let p346 = zp::cat_path(&p344, &hp345);
                                      for h311 in (rz295.child_mask()).iter() {
                                        rt.tick();
                                        rz295.descend_to_byte(h311);
                                        let hp347 = [h311];
                                        let p348 = zp::cat_path(&p346, &hp347);
                                        for h312 in (rz295.child_mask()).iter() {
                                          rt.tick();
                                          rz295.descend_to_byte(h312);
                                          let hp349 = [h312];
                                          let p350 = zp::cat_path(&p348, &hp349);
                                          let p360 = zp::cat_path(&p359, &rz295.path()[9..17]);
                                          for h313 in (rz295.child_mask()).iter() {
                                            rt.tick();
                                            rz295.descend_to_byte(h313);
                                            let hp351 = [h313];
                                            let p352 = zp::cat_path(&p350, &hp351);
                                            for h314 in (rz295.child_mask()).iter() {
                                              rt.tick();
                                              rz295.descend_to_byte(h314);
                                              let s315 = rz295.make_map();
                                              let hp353 = [h314];
                                              let p354 = zp::cat_path(&p352, &hp353);
                                              let s394 = f363(rt, &s315, &p354, &rz295.path()[17..19], q270, q272, &p360, q291);
                                              wz294.join_map_into(s394);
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
              rz295.ascend_byte();
            }
            rz295.ascend_byte();
          }
          rz295.ascend_byte();
        }
      }
    }
    s293
}

fn f234(rt: &mut zp::Rt, q113: &zp::Space, q118: &[u8], q135: &[u8], q233: &zp::Space) -> zp::Space {
    let mut s235 = zp::Space::new();
    {
      let mut wz236 = s235.write_zipper();
      {
        let mut rz237 = q113.read_zipper();
        for h238 in (rz237.child_mask()).iter() {
          rt.tick();
          rz237.descend_to_byte(h238);
          let hp273 = [h238];
          let p274 = zp::cat_path(q118, &hp273);
          for h239 in (rz237.child_mask()).iter() {
            rt.tick();
            rz237.descend_to_byte(h239);
            let hp275 = [h239];
            let p276 = zp::cat_path(&p274, &hp275);
            for h240 in (rz237.child_mask()).iter() {
              rt.tick();
              rz237.descend_to_byte(h240);
              let hp277 = [h240];
              let p278 = zp::cat_path(&p276, &hp277);
              for h241 in (rz237.child_mask()).iter() {
                rt.tick();
                rz237.descend_to_byte(h241);
                let hp279 = [h241];
                let p280 = zp::cat_path(&p278, &hp279);
                let p281 = zp::cat_path(q135, &p280);
                for h242 in (rz237.child_mask()).iter() {
                  rt.tick();
                  rz237.descend_to_byte(h242);
                  let hp282 = [h242];
                  for h243 in (rz237.child_mask()).iter() {
                    rt.tick();
                    rz237.descend_to_byte(h243);
                    let hp283 = [h243];
                    for h244 in (rz237.child_mask()).iter() {
                      rt.tick();
                      rz237.descend_to_byte(h244);
                      let hp284 = [h244];
                      for h245 in (rz237.child_mask()).iter() {
                        rt.tick();
                        rz237.descend_to_byte(h245);
                        let hp285 = [h245];
                        for h246 in (rz237.child_mask()).iter() {
                          rt.tick();
                          rz237.descend_to_byte(h246);
                          let hp286 = [h246];
                          for h247 in (rz237.child_mask()).iter() {
                            rt.tick();
                            rz237.descend_to_byte(h247);
                            let hp287 = [h247];
                            for h248 in (rz237.child_mask()).iter() {
                              rt.tick();
                              rz237.descend_to_byte(h248);
                              let hp288 = [h248];
                              for h249 in (rz237.child_mask()).iter() {
                                rt.tick();
                                rz237.descend_to_byte(h249);
                                rz237.descend_to(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00");
                                let s250 = rz237.make_map();
                                rz237.ascend(32);
                                let s251 = zp::sub(&L0, &s250);
                                let s271 = rz237.make_map();
                                let hp289 = [h249];
                                let p290 = zp::cat_path(&p281, &rz237.path()[4..12]);
                                {
                                  let mut rz252 = s251.read_zipper();
                                  for h253 in (rz252.child_mask()).iter() {
                                    rt.tick();
                                    rz252.descend_to_byte(h253);
                                    let hp262 = [h253];
                                    for h254 in (rz252.child_mask()).iter() {
                                      rt.tick();
                                      rz252.descend_to_byte(h254);
                                      let hp263 = [h254];
                                      for h255 in (rz252.child_mask()).iter() {
                                        rt.tick();
                                        rz252.descend_to_byte(h255);
                                        let hp264 = [h255];
                                        for h256 in (rz252.child_mask()).iter() {
                                          rt.tick();
                                          rz252.descend_to_byte(h256);
                                          let hp265 = [h256];
                                          for h257 in (rz252.child_mask()).iter() {
                                            rt.tick();
                                            rz252.descend_to_byte(h257);
                                            let hp266 = [h257];
                                            for h258 in (rz252.child_mask()).iter() {
                                              rt.tick();
                                              rz252.descend_to_byte(h258);
                                              let hp267 = [h258];
                                              for h259 in (rz252.child_mask()).iter() {
                                                rt.tick();
                                                rz252.descend_to_byte(h259);
                                                let s260 = rz252.make_map();
                                                let hp268 = [h259];
                                                let s395 = f292(rt, &s260, &rz252.path()[0..7], q233, &s271, &p290);
                                                wz236.join_map_into(s395);
                                                rz252.ascend_byte();
                                              }
                                              rz252.ascend_byte();
                                            }
                                            rz252.ascend_byte();
                                          }
                                          rz252.ascend_byte();
                                        }
                                        rz252.ascend_byte();
                                      }
                                      rz252.ascend_byte();
                                    }
                                    rz252.ascend_byte();
                                  }
                                }
                                rz237.ascend_byte();
                              }
                              rz237.ascend_byte();
                            }
                            rz237.ascend_byte();
                          }
                          rz237.ascend_byte();
                        }
                        rz237.ascend_byte();
                      }
                      rz237.ascend_byte();
                    }
                    rz237.ascend_byte();
                  }
                  rz237.ascend_byte();
                }
                rz237.ascend_byte();
              }
              rz237.ascend_byte();
            }
            rz237.ascend_byte();
          }
          rz237.ascend_byte();
        }
      }
    }
    s235
}

fn f490(rt: &mut zp::Rt, q466: &zp::Space, q471: &[u8], q488: &[u8], q489: &[u8]) -> zp::Space {
    let mut s491 = zp::Space::new();
    {
      let mut wz492 = s491.write_zipper();
      {
        let mut rz493 = q466.read_zipper();
        for h494 in (rz493.child_mask()).iter() {
          rt.tick();
          rz493.descend_to_byte(h494);
          let hp506 = [h494];
          let p507 = zp::cat_path(q488, &hp506);
          let p530 = zp::cat_path(q471, &hp506);
          for h495 in (rz493.child_mask()).iter() {
            rt.tick();
            rz493.descend_to_byte(h495);
            let hp508 = [h495];
            let p509 = zp::cat_path(&p507, &hp508);
            let p531 = zp::cat_path(&p530, &hp508);
            for h496 in (rz493.child_mask()).iter() {
              rt.tick();
              rz493.descend_to_byte(h496);
              let hp510 = [h496];
              let p511 = zp::cat_path(&p509, &hp510);
              let p532 = zp::cat_path(&p531, &hp510);
              for h497 in (rz493.child_mask()).iter() {
                rt.tick();
                rz493.descend_to_byte(h497);
                let hp512 = [h497];
                let p513 = zp::cat_path(&p511, &hp512);
                let p533 = zp::cat_path(&p532, &hp512);
                let p534 = zp::cat_path(q489, &p533);
                for h498 in (rz493.child_mask()).iter() {
                  rt.tick();
                  rz493.descend_to_byte(h498);
                  let hp514 = [h498];
                  let p515 = zp::cat_path(&p513, &hp514);
                  for h499 in (rz493.child_mask()).iter() {
                    rt.tick();
                    rz493.descend_to_byte(h499);
                    let hp516 = [h499];
                    let p517 = zp::cat_path(&p515, &hp516);
                    for h500 in (rz493.child_mask()).iter() {
                      rt.tick();
                      rz493.descend_to_byte(h500);
                      let hp518 = [h500];
                      let p519 = zp::cat_path(&p517, &hp518);
                      for h501 in (rz493.child_mask()).iter() {
                        rt.tick();
                        rz493.descend_to_byte(h501);
                        let hp520 = [h501];
                        let p521 = zp::cat_path(&p519, &hp520);
                        for h502 in (rz493.child_mask()).iter() {
                          rt.tick();
                          rz493.descend_to_byte(h502);
                          let hp522 = [h502];
                          let p523 = zp::cat_path(&p521, &hp522);
                          for h503 in (rz493.child_mask()).iter() {
                            rt.tick();
                            rz493.descend_to_byte(h503);
                            let hp524 = [h503];
                            let p525 = zp::cat_path(&p523, &hp524);
                            for h504 in (rz493.child_mask()).iter() {
                              rt.tick();
                              rz493.descend_to_byte(h504);
                              let hp526 = [h504];
                              let p527 = zp::cat_path(&p525, &hp526);
                              for h505 in (rz493.child_mask()).iter() {
                                rt.tick();
                                let hp528 = [h505];
                                let p529 = zp::cat_path(&p527, &hp528);
                                wz492.descend_to(&p529);
                                let p535 = [h498, h499, h500, h501, h502, h503, h504, h505];
                                let p536 = zp::cat_path(&p534, &p535);
                                let s537 = r0(rt, &p536, b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01", b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00");
                                wz492.join_map_into(s537);
                                wz492.ascend((&p529).len());
                              }
                              rz493.ascend_byte();
                            }
                            rz493.ascend_byte();
                          }
                          rz493.ascend_byte();
                        }
                        rz493.ascend_byte();
                      }
                      rz493.ascend_byte();
                    }
                    rz493.ascend_byte();
                  }
                  rz493.ascend_byte();
                }
                rz493.ascend_byte();
              }
              rz493.ascend_byte();
            }
            rz493.ascend_byte();
          }
          rz493.ascend_byte();
        }
      }
    }
    s491
}

fn f706(rt: &mut zp::Rt, q671: &zp::Space, q685: &[u8], q686: &[u8], q687: &[u8], q688: &zp::Space, q690: &zp::Space, q705: &[u8]) -> zp::Space {
    let mut s707 = zp::Space::new();
    {
      let mut wz708 = s707.write_zipper();
      {
        let mut rz709 = q671.read_zipper();
        for h710 in (rz709.child_mask()).iter() {
          rt.tick();
          rz709.descend_to_byte(h710);
          let hp729 = [h710];
          let p730 = zp::cat_path(q686, &hp729);
          let p756 = zp::cat_path(q685, &hp729);
          for h711 in (rz709.child_mask()).iter() {
            rt.tick();
            rz709.descend_to_byte(h711);
            let hp731 = [h711];
            let p732 = zp::cat_path(&p730, &hp731);
            let p757 = zp::cat_path(&p756, &hp731);
            for h712 in (rz709.child_mask()).iter() {
              rt.tick();
              rz709.descend_to_byte(h712);
              let hp733 = [h712];
              let p734 = zp::cat_path(&p732, &hp733);
              let p735 = zp::cat_path(q687, &p734);
              let p758 = zp::cat_path(&p757, &hp733);
              for h713 in (rz709.child_mask()).iter() {
                rt.tick();
                rz709.descend_to_byte(h713);
                let hp736 = [h713];
                let p759 = zp::cat_path(&p758, &hp736);
                for h714 in (rz709.child_mask()).iter() {
                  rt.tick();
                  rz709.descend_to_byte(h714);
                  let hp737 = [h714];
                  let p760 = zp::cat_path(&p759, &hp737);
                  for h715 in (rz709.child_mask()).iter() {
                    rt.tick();
                    rz709.descend_to_byte(h715);
                    let hp738 = [h715];
                    let p761 = zp::cat_path(&p760, &hp738);
                    for h716 in (rz709.child_mask()).iter() {
                      rt.tick();
                      rz709.descend_to_byte(h716);
                      let hp739 = [h716];
                      let p762 = zp::cat_path(&p761, &hp739);
                      for h717 in (rz709.child_mask()).iter() {
                        rt.tick();
                        rz709.descend_to_byte(h717);
                        let hp740 = [h717];
                        let p763 = zp::cat_path(&p762, &hp740);
                        for h718 in (rz709.child_mask()).iter() {
                          rt.tick();
                          rz709.descend_to_byte(h718);
                          let hp741 = [h718];
                          let p764 = zp::cat_path(&p763, &hp741);
                          for h719 in (rz709.child_mask()).iter() {
                            rt.tick();
                            rz709.descend_to_byte(h719);
                            let hp742 = [h719];
                            let p765 = zp::cat_path(&p764, &hp742);
                            for h720 in (rz709.child_mask()).iter() {
                              rt.tick();
                              rz709.descend_to_byte(h720);
                              let hp743 = [h720];
                              let p744 = zp::cat_path(&p735, &rz709.path()[3..11]);
                              let p766 = zp::cat_path(&p765, &hp743);
                              for h721 in (rz709.child_mask()).iter() {
                                rt.tick();
                                rz709.descend_to_byte(h721);
                                let hp745 = [h721];
                                let p767 = zp::cat_path(&p766, &hp745);
                                for h722 in (rz709.child_mask()).iter() {
                                  rt.tick();
                                  rz709.descend_to_byte(h722);
                                  let hp746 = [h722];
                                  let p768 = zp::cat_path(&p767, &hp746);
                                  for h723 in (rz709.child_mask()).iter() {
                                    rt.tick();
                                    rz709.descend_to_byte(h723);
                                    let hp747 = [h723];
                                    let p769 = zp::cat_path(&p768, &hp747);
                                    for h724 in (rz709.child_mask()).iter() {
                                      rt.tick();
                                      rz709.descend_to_byte(h724);
                                      let hp748 = [h724];
                                      let p770 = zp::cat_path(&p769, &hp748);
                                      for h725 in (rz709.child_mask()).iter() {
                                        rt.tick();
                                        rz709.descend_to_byte(h725);
                                        let hp749 = [h725];
                                        let p771 = zp::cat_path(&p770, &hp749);
                                        for h726 in (rz709.child_mask()).iter() {
                                          rt.tick();
                                          rz709.descend_to_byte(h726);
                                          let hp750 = [h726];
                                          let p772 = zp::cat_path(&p771, &hp750);
                                          for h727 in (rz709.child_mask()).iter() {
                                            rt.tick();
                                            rz709.descend_to_byte(h727);
                                            let hp751 = [h727];
                                            let p773 = zp::cat_path(&p772, &hp751);
                                            for h728 in (rz709.child_mask()).iter() {
                                              rt.tick();
                                              let hp752 = [h728];
                                              let p753 = [h721, h722, h723, h724, h725, h726, h727, h728];
                                              let p754 = zp::cat_path(&p744, &p753);
                                              let p755 = zp::cat_path(&p754, q705);
                                              wz708.descend_to(&p755);
                                              let p774 = zp::cat_path(&p773, &hp752);
                                              {
                                                let mut rz775 = q688.read_zipper();
                                                rz775.descend_to(&p774);
                                                wz708.join_into(&rz775);
                                              }
                                              wz708.join_map_into(q690.clone());
                                              wz708.ascend((&p755).len());
                                            }
                                            rz709.ascend_byte();
                                          }
                                          rz709.ascend_byte();
                                        }
                                        rz709.ascend_byte();
                                      }
                                      rz709.ascend_byte();
                                    }
                                    rz709.ascend_byte();
                                  }
                                  rz709.ascend_byte();
                                }
                                rz709.ascend_byte();
                              }
                              rz709.ascend_byte();
                            }
                            rz709.ascend_byte();
                          }
                          rz709.ascend_byte();
                        }
                        rz709.ascend_byte();
                      }
                      rz709.ascend_byte();
                    }
                    rz709.ascend_byte();
                  }
                  rz709.ascend_byte();
                }
                rz709.ascend_byte();
              }
              rz709.ascend_byte();
            }
            rz709.ascend_byte();
          }
          rz709.ascend_byte();
        }
      }
    }
    s707
}

fn f644(rt: &mut zp::Rt, q617: &zp::Space, q620: &[u8], q641: &[u8], q642: &[u8], q643: &zp::Space) -> zp::Space {
    let mut s645 = zp::Space::new();
    {
      let mut wz646 = s645.write_zipper();
      {
        let mut rz647 = q617.read_zipper();
        for h648 in (rz647.child_mask()).iter() {
          rt.tick();
          rz647.descend_to_byte(h648);
          let hp691 = [h648];
          let p692 = zp::cat_path(q620, &hp691);
          for h649 in (rz647.child_mask()).iter() {
            rt.tick();
            rz647.descend_to_byte(h649);
            let hp693 = [h649];
            let p694 = zp::cat_path(&p692, &hp693);
            for h650 in (rz647.child_mask()).iter() {
              rt.tick();
              rz647.descend_to_byte(h650);
              let hp695 = [h650];
              let p696 = zp::cat_path(&p694, &hp695);
              for h651 in (rz647.child_mask()).iter() {
                rt.tick();
                rz647.descend_to_byte(h651);
                let hp697 = [h651];
                let p698 = zp::cat_path(&p696, &hp697);
                for h652 in (rz647.child_mask()).iter() {
                  rt.tick();
                  rz647.descend_to_byte(h652);
                  let hp699 = [h652];
                  let p700 = zp::cat_path(&p698, &hp699);
                  for h653 in (rz647.child_mask()).iter() {
                    rt.tick();
                    rz647.descend_to_byte(h653);
                    rz647.descend_to(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01");
                    let s654 = rz647.make_map();
                    rz647.ascend(32);
                    let s655 = zp::sub(&L0, &s654);
                    let s689 = rz647.make_map();
                    let hp701 = [h653];
                    let p702 = zp::cat_path(&p700, &hp701);
                    let p703 = zp::cat_path(q641, &p702);
                    let p704 = zp::cat_path(q642, &p703);
                    {
                      let mut rz656 = s655.read_zipper();
                      for h657 in (rz656.child_mask()).iter() {
                        rt.tick();
                        rz656.descend_to_byte(h657);
                        let hp672 = [h657];
                        for h658 in (rz656.child_mask()).iter() {
                          rt.tick();
                          rz656.descend_to_byte(h658);
                          let hp673 = [h658];
                          for h659 in (rz656.child_mask()).iter() {
                            rt.tick();
                            rz656.descend_to_byte(h659);
                            let hp674 = [h659];
                            for h660 in (rz656.child_mask()).iter() {
                              rt.tick();
                              rz656.descend_to_byte(h660);
                              let hp675 = [h660];
                              for h661 in (rz656.child_mask()).iter() {
                                rt.tick();
                                rz656.descend_to_byte(h661);
                                let hp676 = [h661];
                                for h662 in (rz656.child_mask()).iter() {
                                  rt.tick();
                                  rz656.descend_to_byte(h662);
                                  let hp677 = [h662];
                                  for h663 in (rz656.child_mask()).iter() {
                                    rt.tick();
                                    rz656.descend_to_byte(h663);
                                    let hp678 = [h663];
                                    for h664 in (rz656.child_mask()).iter() {
                                      rt.tick();
                                      rz656.descend_to_byte(h664);
                                      let hp679 = [h664];
                                      for h665 in (rz656.child_mask()).iter() {
                                        rt.tick();
                                        rz656.descend_to_byte(h665);
                                        let hp680 = [h665];
                                        for h666 in (rz656.child_mask()).iter() {
                                          rt.tick();
                                          rz656.descend_to_byte(h666);
                                          let hp681 = [h666];
                                          for h667 in (rz656.child_mask()).iter() {
                                            rt.tick();
                                            rz656.descend_to_byte(h667);
                                            let hp682 = [h667];
                                            for h668 in (rz656.child_mask()).iter() {
                                              rt.tick();
                                              rz656.descend_to_byte(h668);
                                              let hp683 = [h668];
                                              for h669 in (rz656.child_mask()).iter() {
                                                rt.tick();
                                                rz656.descend_to_byte(h669);
                                                let s670 = rz656.make_map();
                                                let hp684 = [h669];
                                                let s776 = f706(rt, &s670, &rz656.path()[0..13], &rz656.path()[8..13], &rz656.path()[0..8], q643, &s689, &p704);
                                                wz646.join_map_into(s776);
                                                rz656.ascend_byte();
                                              }
                                              rz656.ascend_byte();
                                            }
                                            rz656.ascend_byte();
                                          }
                                          rz656.ascend_byte();
                                        }
                                        rz656.ascend_byte();
                                      }
                                      rz656.ascend_byte();
                                    }
                                    rz656.ascend_byte();
                                  }
                                  rz656.ascend_byte();
                                }
                                rz656.ascend_byte();
                              }
                              rz656.ascend_byte();
                            }
                            rz656.ascend_byte();
                          }
                          rz656.ascend_byte();
                        }
                        rz656.ascend_byte();
                      }
                    }
                    rz647.ascend_byte();
                  }
                  rz647.ascend_byte();
                }
                rz647.ascend_byte();
              }
              rz647.ascend_byte();
            }
            rz647.ascend_byte();
          }
          rz647.ascend_byte();
        }
      }
    }
    s645
}

fn f593(rt: &mut zp::Rt, q564: &zp::Space, q572: &[u8], q591: &[u8], q592: &zp::Space) -> zp::Space {
    let mut s594 = zp::Space::new();
    {
      let mut wz595 = s594.write_zipper();
      {
        let mut rz596 = q564.read_zipper();
        for h597 in (rz596.child_mask()).iter() {
          rt.tick();
          rz596.descend_to_byte(h597);
          let hp621 = [h597];
          let p622 = zp::cat_path(q572, &hp621);
          for h598 in (rz596.child_mask()).iter() {
            rt.tick();
            rz596.descend_to_byte(h598);
            let hp623 = [h598];
            for h599 in (rz596.child_mask()).iter() {
              rt.tick();
              rz596.descend_to_byte(h599);
              let hp624 = [h599];
              for h600 in (rz596.child_mask()).iter() {
                rt.tick();
                rz596.descend_to_byte(h600);
                let hp625 = [h600];
                for h601 in (rz596.child_mask()).iter() {
                  rt.tick();
                  rz596.descend_to_byte(h601);
                  let hp626 = [h601];
                  for h602 in (rz596.child_mask()).iter() {
                    rt.tick();
                    rz596.descend_to_byte(h602);
                    let hp627 = [h602];
                    for h603 in (rz596.child_mask()).iter() {
                      rt.tick();
                      rz596.descend_to_byte(h603);
                      let hp628 = [h603];
                      for h604 in (rz596.child_mask()).iter() {
                        rt.tick();
                        rz596.descend_to_byte(h604);
                        let hp629 = [h604];
                        for h605 in (rz596.child_mask()).iter() {
                          rt.tick();
                          rz596.descend_to_byte(h605);
                          let hp630 = [h605];
                          let p631 = zp::cat_path(&p622, &rz596.path()[1..9]);
                          for h606 in (rz596.child_mask()).iter() {
                            rt.tick();
                            rz596.descend_to_byte(h606);
                            let hp632 = [h606];
                            for h607 in (rz596.child_mask()).iter() {
                              rt.tick();
                              rz596.descend_to_byte(h607);
                              let hp633 = [h607];
                              for h608 in (rz596.child_mask()).iter() {
                                rt.tick();
                                rz596.descend_to_byte(h608);
                                let hp634 = [h608];
                                for h609 in (rz596.child_mask()).iter() {
                                  rt.tick();
                                  rz596.descend_to_byte(h609);
                                  let hp635 = [h609];
                                  for h610 in (rz596.child_mask()).iter() {
                                    rt.tick();
                                    rz596.descend_to_byte(h610);
                                    let hp636 = [h610];
                                    for h611 in (rz596.child_mask()).iter() {
                                      rt.tick();
                                      rz596.descend_to_byte(h611);
                                      let hp637 = [h611];
                                      for h612 in (rz596.child_mask()).iter() {
                                        rt.tick();
                                        rz596.descend_to_byte(h612);
                                        let hp638 = [h612];
                                        for h613 in (rz596.child_mask()).iter() {
                                          rt.tick();
                                          rz596.descend_to_byte(h613);
                                          let hp639 = [h613];
                                          let p640 = zp::cat_path(&p631, &rz596.path()[9..17]);
                                          for h614 in (rz596.child_mask()).iter() {
                                            rt.tick();
                                            rz596.descend_to_byte(h614);
                                            let hp618 = [h614];
                                            for h615 in (rz596.child_mask()).iter() {
                                              rt.tick();
                                              rz596.descend_to_byte(h615);
                                              let s616 = rz596.make_map();
                                              let hp619 = [h615];
                                              let s777 = f644(rt, &s616, &rz596.path()[17..19], &p640, q591, q592);
                                              wz595.join_map_into(s777);
                                              rz596.ascend_byte();
                                            }
                                            rz596.ascend_byte();
                                          }
                                          rz596.ascend_byte();
                                        }
                                        rz596.ascend_byte();
                                      }
                                      rz596.ascend_byte();
                                    }
                                    rz596.ascend_byte();
                                  }
                                  rz596.ascend_byte();
                                }
                                rz596.ascend_byte();
                              }
                              rz596.ascend_byte();
                            }
                            rz596.ascend_byte();
                          }
                          rz596.ascend_byte();
                        }
                        rz596.ascend_byte();
                      }
                      rz596.ascend_byte();
                    }
                    rz596.ascend_byte();
                  }
                  rz596.ascend_byte();
                }
                rz596.ascend_byte();
              }
              rz596.ascend_byte();
            }
            rz596.ascend_byte();
          }
          rz596.ascend_byte();
        }
      }
    }
    s594
}

fn f540(rt: &mut zp::Rt, q419: &zp::Space, q424: &[u8], q441: &[u8], q539: &zp::Space) -> zp::Space {
    let mut s541 = zp::Space::new();
    {
      let mut wz542 = s541.write_zipper();
      {
        let mut rz543 = q419.read_zipper();
        for h544 in (rz543.child_mask()).iter() {
          rt.tick();
          rz543.descend_to_byte(h544);
          let hp573 = [h544];
          let p574 = zp::cat_path(q424, &hp573);
          for h545 in (rz543.child_mask()).iter() {
            rt.tick();
            rz543.descend_to_byte(h545);
            let hp575 = [h545];
            let p576 = zp::cat_path(&p574, &hp575);
            for h546 in (rz543.child_mask()).iter() {
              rt.tick();
              rz543.descend_to_byte(h546);
              let hp577 = [h546];
              let p578 = zp::cat_path(&p576, &hp577);
              for h547 in (rz543.child_mask()).iter() {
                rt.tick();
                rz543.descend_to_byte(h547);
                let hp579 = [h547];
                let p580 = zp::cat_path(&p578, &hp579);
                let p581 = zp::cat_path(q441, &p580);
                for h548 in (rz543.child_mask()).iter() {
                  rt.tick();
                  rz543.descend_to_byte(h548);
                  let hp582 = [h548];
                  for h549 in (rz543.child_mask()).iter() {
                    rt.tick();
                    rz543.descend_to_byte(h549);
                    let hp583 = [h549];
                    for h550 in (rz543.child_mask()).iter() {
                      rt.tick();
                      rz543.descend_to_byte(h550);
                      let hp584 = [h550];
                      for h551 in (rz543.child_mask()).iter() {
                        rt.tick();
                        rz543.descend_to_byte(h551);
                        let hp585 = [h551];
                        for h552 in (rz543.child_mask()).iter() {
                          rt.tick();
                          rz543.descend_to_byte(h552);
                          let hp586 = [h552];
                          for h553 in (rz543.child_mask()).iter() {
                            rt.tick();
                            rz543.descend_to_byte(h553);
                            let hp587 = [h553];
                            for h554 in (rz543.child_mask()).iter() {
                              rt.tick();
                              rz543.descend_to_byte(h554);
                              let hp588 = [h554];
                              for h555 in (rz543.child_mask()).iter() {
                                rt.tick();
                                rz543.descend_to_byte(h555);
                                let hp589 = [h555];
                                let p590 = zp::cat_path(&p581, &rz543.path()[4..12]);
                                for h556 in (rz543.child_mask()).iter() {
                                  rt.tick();
                                  rz543.descend_to_byte(h556);
                                  let hp565 = [h556];
                                  for h557 in (rz543.child_mask()).iter() {
                                    rt.tick();
                                    rz543.descend_to_byte(h557);
                                    let hp566 = [h557];
                                    for h558 in (rz543.child_mask()).iter() {
                                      rt.tick();
                                      rz543.descend_to_byte(h558);
                                      let hp567 = [h558];
                                      for h559 in (rz543.child_mask()).iter() {
                                        rt.tick();
                                        rz543.descend_to_byte(h559);
                                        let hp568 = [h559];
                                        for h560 in (rz543.child_mask()).iter() {
                                          rt.tick();
                                          rz543.descend_to_byte(h560);
                                          let hp569 = [h560];
                                          for h561 in (rz543.child_mask()).iter() {
                                            rt.tick();
                                            rz543.descend_to_byte(h561);
                                            let hp570 = [h561];
                                            for h562 in (rz543.child_mask()).iter() {
                                              rt.tick();
                                              rz543.descend_to_byte(h562);
                                              let s563 = rz543.make_map();
                                              let hp571 = [h562];
                                              let s778 = f593(rt, &s563, &rz543.path()[12..19], &p590, q539);
                                              wz542.join_map_into(s778);
                                              rz543.ascend_byte();
                                            }
                                            rz543.ascend_byte();
                                          }
                                          rz543.ascend_byte();
                                        }
                                        rz543.ascend_byte();
                                      }
                                      rz543.ascend_byte();
                                    }
                                    rz543.ascend_byte();
                                  }
                                  rz543.ascend_byte();
                                }
                                rz543.ascend_byte();
                              }
                              rz543.ascend_byte();
                            }
                            rz543.ascend_byte();
                          }
                          rz543.ascend_byte();
                        }
                        rz543.ascend_byte();
                      }
                      rz543.ascend_byte();
                    }
                    rz543.ascend_byte();
                  }
                  rz543.ascend_byte();
                }
                rz543.ascend_byte();
              }
              rz543.ascend_byte();
            }
            rz543.ascend_byte();
          }
          rz543.ascend_byte();
        }
      }
    }
    s541
}

fn f873(rt: &mut zp::Rt, q849: &zp::Space, q854: &[u8], q871: &[u8], q872: &[u8]) -> zp::Space {
    let mut s874 = zp::Space::new();
    {
      let mut wz875 = s874.write_zipper();
      {
        let mut rz876 = q849.read_zipper();
        for h877 in (rz876.child_mask()).iter() {
          rt.tick();
          rz876.descend_to_byte(h877);
          let hp889 = [h877];
          let p890 = zp::cat_path(q871, &hp889);
          let p913 = zp::cat_path(q854, &hp889);
          for h878 in (rz876.child_mask()).iter() {
            rt.tick();
            rz876.descend_to_byte(h878);
            let hp891 = [h878];
            let p892 = zp::cat_path(&p890, &hp891);
            let p914 = zp::cat_path(&p913, &hp891);
            for h879 in (rz876.child_mask()).iter() {
              rt.tick();
              rz876.descend_to_byte(h879);
              let hp893 = [h879];
              let p894 = zp::cat_path(&p892, &hp893);
              let p915 = zp::cat_path(&p914, &hp893);
              for h880 in (rz876.child_mask()).iter() {
                rt.tick();
                rz876.descend_to_byte(h880);
                let hp895 = [h880];
                let p896 = zp::cat_path(&p894, &hp895);
                let p916 = zp::cat_path(&p915, &hp895);
                let p917 = zp::cat_path(q872, &p916);
                for h881 in (rz876.child_mask()).iter() {
                  rt.tick();
                  rz876.descend_to_byte(h881);
                  let hp897 = [h881];
                  let p898 = zp::cat_path(&p896, &hp897);
                  for h882 in (rz876.child_mask()).iter() {
                    rt.tick();
                    rz876.descend_to_byte(h882);
                    let hp899 = [h882];
                    let p900 = zp::cat_path(&p898, &hp899);
                    for h883 in (rz876.child_mask()).iter() {
                      rt.tick();
                      rz876.descend_to_byte(h883);
                      let hp901 = [h883];
                      let p902 = zp::cat_path(&p900, &hp901);
                      for h884 in (rz876.child_mask()).iter() {
                        rt.tick();
                        rz876.descend_to_byte(h884);
                        let hp903 = [h884];
                        let p904 = zp::cat_path(&p902, &hp903);
                        for h885 in (rz876.child_mask()).iter() {
                          rt.tick();
                          rz876.descend_to_byte(h885);
                          let hp905 = [h885];
                          let p906 = zp::cat_path(&p904, &hp905);
                          for h886 in (rz876.child_mask()).iter() {
                            rt.tick();
                            rz876.descend_to_byte(h886);
                            let hp907 = [h886];
                            let p908 = zp::cat_path(&p906, &hp907);
                            for h887 in (rz876.child_mask()).iter() {
                              rt.tick();
                              rz876.descend_to_byte(h887);
                              let hp909 = [h887];
                              let p910 = zp::cat_path(&p908, &hp909);
                              for h888 in (rz876.child_mask()).iter() {
                                rt.tick();
                                let hp911 = [h888];
                                let p912 = zp::cat_path(&p910, &hp911);
                                wz875.descend_to(&p912);
                                let p918 = [h881, h882, h883, h884, h885, h886, h887, h888];
                                let p919 = zp::cat_path(&p917, &p918);
                                let s920 = r0(rt, &p919, b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00", b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00");
                                wz875.join_map_into(s920);
                                wz875.ascend((&p912).len());
                              }
                              rz876.ascend_byte();
                            }
                            rz876.ascend_byte();
                          }
                          rz876.ascend_byte();
                        }
                        rz876.ascend_byte();
                      }
                      rz876.ascend_byte();
                    }
                    rz876.ascend_byte();
                  }
                  rz876.ascend_byte();
                }
                rz876.ascend_byte();
              }
              rz876.ascend_byte();
            }
            rz876.ascend_byte();
          }
          rz876.ascend_byte();
        }
      }
    }
    s874
}

fn f1189(rt: &mut zp::Rt, q1163: &zp::Space, q1183: &[u8], q1184: &[u8], q1185: &[u8], q1186: &zp::Space, q1187: &zp::Space, q1188: &[u8]) -> zp::Space {
    let mut s1190 = zp::Space::new();
    {
      let mut wz1191 = s1190.write_zipper();
      {
        let mut rz1192 = q1163.read_zipper();
        for h1193 in (rz1192.child_mask()).iter() {
          rt.tick();
          rz1192.descend_to_byte(h1193);
          let hp1206 = [h1193];
          let p1207 = zp::cat_path(q1184, &hp1206);
          let p1228 = zp::cat_path(q1183, &hp1206);
          for h1194 in (rz1192.child_mask()).iter() {
            rt.tick();
            rz1192.descend_to_byte(h1194);
            let hp1208 = [h1194];
            let p1209 = zp::cat_path(&p1207, &hp1208);
            let p1229 = zp::cat_path(&p1228, &hp1208);
            for h1195 in (rz1192.child_mask()).iter() {
              rt.tick();
              rz1192.descend_to_byte(h1195);
              let hp1210 = [h1195];
              let p1211 = zp::cat_path(&p1209, &hp1210);
              let p1230 = zp::cat_path(&p1229, &hp1210);
              for h1196 in (rz1192.child_mask()).iter() {
                rt.tick();
                rz1192.descend_to_byte(h1196);
                let hp1212 = [h1196];
                let p1213 = zp::cat_path(&p1211, &hp1212);
                let p1231 = zp::cat_path(&p1230, &hp1212);
                for h1197 in (rz1192.child_mask()).iter() {
                  rt.tick();
                  rz1192.descend_to_byte(h1197);
                  let hp1214 = [h1197];
                  let p1215 = zp::cat_path(&p1213, &hp1214);
                  let p1216 = zp::cat_path(q1185, &p1215);
                  let p1232 = zp::cat_path(&p1231, &hp1214);
                  for h1198 in (rz1192.child_mask()).iter() {
                    rt.tick();
                    rz1192.descend_to_byte(h1198);
                    let hp1217 = [h1198];
                    let p1233 = zp::cat_path(&p1232, &hp1217);
                    for h1199 in (rz1192.child_mask()).iter() {
                      rt.tick();
                      rz1192.descend_to_byte(h1199);
                      let hp1218 = [h1199];
                      let p1234 = zp::cat_path(&p1233, &hp1218);
                      for h1200 in (rz1192.child_mask()).iter() {
                        rt.tick();
                        rz1192.descend_to_byte(h1200);
                        let hp1219 = [h1200];
                        let p1235 = zp::cat_path(&p1234, &hp1219);
                        for h1201 in (rz1192.child_mask()).iter() {
                          rt.tick();
                          rz1192.descend_to_byte(h1201);
                          let hp1220 = [h1201];
                          let p1236 = zp::cat_path(&p1235, &hp1220);
                          for h1202 in (rz1192.child_mask()).iter() {
                            rt.tick();
                            rz1192.descend_to_byte(h1202);
                            let hp1221 = [h1202];
                            let p1237 = zp::cat_path(&p1236, &hp1221);
                            for h1203 in (rz1192.child_mask()).iter() {
                              rt.tick();
                              rz1192.descend_to_byte(h1203);
                              let hp1222 = [h1203];
                              let p1238 = zp::cat_path(&p1237, &hp1222);
                              for h1204 in (rz1192.child_mask()).iter() {
                                rt.tick();
                                rz1192.descend_to_byte(h1204);
                                let hp1223 = [h1204];
                                let p1239 = zp::cat_path(&p1238, &hp1223);
                                for h1205 in (rz1192.child_mask()).iter() {
                                  rt.tick();
                                  let hp1224 = [h1205];
                                  let p1225 = [h1198, h1199, h1200, h1201, h1202, h1203, h1204, h1205];
                                  let p1226 = zp::cat_path(&p1216, &p1225);
                                  let p1227 = zp::cat_path(&p1226, q1188);
                                  wz1191.descend_to(&p1227);
                                  let p1240 = zp::cat_path(&p1239, &hp1224);
                                  {
                                    let mut rz1241 = q1186.read_zipper();
                                    rz1241.descend_to(&p1240);
                                    wz1191.join_into(&rz1241);
                                  }
                                  wz1191.join_map_into(q1187.clone());
                                  wz1191.ascend((&p1227).len());
                                }
                                rz1192.ascend_byte();
                              }
                              rz1192.ascend_byte();
                            }
                            rz1192.ascend_byte();
                          }
                          rz1192.ascend_byte();
                        }
                        rz1192.ascend_byte();
                      }
                      rz1192.ascend_byte();
                    }
                    rz1192.ascend_byte();
                  }
                  rz1192.ascend_byte();
                }
                rz1192.ascend_byte();
              }
              rz1192.ascend_byte();
            }
            rz1192.ascend_byte();
          }
          rz1192.ascend_byte();
        }
      }
    }
    s1190
}

fn f1139(rt: &mut zp::Rt, q1108: &zp::Space, q1109: &zp::Space, q1111: &zp::Space, q1138: &[u8]) -> zp::Space {
    let mut s1140 = zp::Space::new();
    {
      let mut wz1141 = s1140.write_zipper();
      {
        let mut rz1142 = q1108.read_zipper();
        for h1143 in (rz1142.child_mask()).iter() {
          rt.tick();
          rz1142.descend_to_byte(h1143);
          let hp1164 = [h1143];
          for h1144 in (rz1142.child_mask()).iter() {
            rt.tick();
            rz1142.descend_to_byte(h1144);
            let hp1165 = [h1144];
            for h1145 in (rz1142.child_mask()).iter() {
              rt.tick();
              rz1142.descend_to_byte(h1145);
              let hp1166 = [h1145];
              for h1146 in (rz1142.child_mask()).iter() {
                rt.tick();
                rz1142.descend_to_byte(h1146);
                let hp1167 = [h1146];
                for h1147 in (rz1142.child_mask()).iter() {
                  rt.tick();
                  rz1142.descend_to_byte(h1147);
                  let hp1168 = [h1147];
                  for h1148 in (rz1142.child_mask()).iter() {
                    rt.tick();
                    rz1142.descend_to_byte(h1148);
                    let hp1169 = [h1148];
                    for h1149 in (rz1142.child_mask()).iter() {
                      rt.tick();
                      rz1142.descend_to_byte(h1149);
                      let hp1170 = [h1149];
                      for h1150 in (rz1142.child_mask()).iter() {
                        rt.tick();
                        rz1142.descend_to_byte(h1150);
                        let hp1171 = [h1150];
                        for h1151 in (rz1142.child_mask()).iter() {
                          rt.tick();
                          rz1142.descend_to_byte(h1151);
                          let hp1172 = [h1151];
                          for h1152 in (rz1142.child_mask()).iter() {
                            rt.tick();
                            rz1142.descend_to_byte(h1152);
                            let hp1173 = [h1152];
                            for h1153 in (rz1142.child_mask()).iter() {
                              rt.tick();
                              rz1142.descend_to_byte(h1153);
                              let hp1174 = [h1153];
                              for h1154 in (rz1142.child_mask()).iter() {
                                rt.tick();
                                rz1142.descend_to_byte(h1154);
                                let hp1175 = [h1154];
                                for h1155 in (rz1142.child_mask()).iter() {
                                  rt.tick();
                                  rz1142.descend_to_byte(h1155);
                                  let hp1176 = [h1155];
                                  for h1156 in (rz1142.child_mask()).iter() {
                                    rt.tick();
                                    rz1142.descend_to_byte(h1156);
                                    let hp1177 = [h1156];
                                    for h1157 in (rz1142.child_mask()).iter() {
                                      rt.tick();
                                      rz1142.descend_to_byte(h1157);
                                      let hp1178 = [h1157];
                                      for h1158 in (rz1142.child_mask()).iter() {
                                        rt.tick();
                                        rz1142.descend_to_byte(h1158);
                                        let hp1179 = [h1158];
                                        for h1159 in (rz1142.child_mask()).iter() {
                                          rt.tick();
                                          rz1142.descend_to_byte(h1159);
                                          let hp1180 = [h1159];
                                          for h1160 in (rz1142.child_mask()).iter() {
                                            rt.tick();
                                            rz1142.descend_to_byte(h1160);
                                            let hp1181 = [h1160];
                                            for h1161 in (rz1142.child_mask()).iter() {
                                              rt.tick();
                                              rz1142.descend_to_byte(h1161);
                                              let s1162 = rz1142.make_map();
                                              let hp1182 = [h1161];
                                              let s1242 = f1189(rt, &s1162, &rz1142.path()[0..19], &rz1142.path()[16..19], &rz1142.path()[0..16], q1109, q1111, q1138);
                                              wz1141.join_map_into(s1242);
                                              rz1142.ascend_byte();
                                            }
                                            rz1142.ascend_byte();
                                          }
                                          rz1142.ascend_byte();
                                        }
                                        rz1142.ascend_byte();
                                      }
                                      rz1142.ascend_byte();
                                    }
                                    rz1142.ascend_byte();
                                  }
                                  rz1142.ascend_byte();
                                }
                                rz1142.ascend_byte();
                              }
                              rz1142.ascend_byte();
                            }
                            rz1142.ascend_byte();
                          }
                          rz1142.ascend_byte();
                        }
                        rz1142.ascend_byte();
                      }
                      rz1142.ascend_byte();
                    }
                    rz1142.ascend_byte();
                  }
                  rz1142.ascend_byte();
                }
                rz1142.ascend_byte();
              }
              rz1142.ascend_byte();
            }
            rz1142.ascend_byte();
          }
          rz1142.ascend_byte();
        }
      }
    }
    s1140
}

fn f1083(rt: &mut zp::Rt, q1051: &zp::Space, q1057: &[u8], q1066: &[u8], q1081: &[u8], q1082: &zp::Space) -> zp::Space {
    let mut s1084 = zp::Space::new();
    {
      let mut wz1085 = s1084.write_zipper();
      {
        let mut rz1086 = q1051.read_zipper();
        for h1087 in (rz1086.child_mask()).iter() {
          rt.tick();
          rz1086.descend_to_byte(h1087);
          let hp1112 = [h1087];
          let p1113 = zp::cat_path(q1057, &hp1112);
          for h1088 in (rz1086.child_mask()).iter() {
            rt.tick();
            rz1086.descend_to_byte(h1088);
            let hp1114 = [h1088];
            let p1115 = zp::cat_path(&p1113, &hp1114);
            for h1089 in (rz1086.child_mask()).iter() {
              rt.tick();
              rz1086.descend_to_byte(h1089);
              let hp1116 = [h1089];
              let p1117 = zp::cat_path(&p1115, &hp1116);
              let p1118 = zp::cat_path(q1066, &p1117);
              for h1090 in (rz1086.child_mask()).iter() {
                rt.tick();
                rz1086.descend_to_byte(h1090);
                let hp1119 = [h1090];
                for h1091 in (rz1086.child_mask()).iter() {
                  rt.tick();
                  rz1086.descend_to_byte(h1091);
                  let hp1120 = [h1091];
                  for h1092 in (rz1086.child_mask()).iter() {
                    rt.tick();
                    rz1086.descend_to_byte(h1092);
                    let hp1121 = [h1092];
                    for h1093 in (rz1086.child_mask()).iter() {
                      rt.tick();
                      rz1086.descend_to_byte(h1093);
                      let hp1122 = [h1093];
                      for h1094 in (rz1086.child_mask()).iter() {
                        rt.tick();
                        rz1086.descend_to_byte(h1094);
                        let hp1123 = [h1094];
                        for h1095 in (rz1086.child_mask()).iter() {
                          rt.tick();
                          rz1086.descend_to_byte(h1095);
                          let hp1124 = [h1095];
                          for h1096 in (rz1086.child_mask()).iter() {
                            rt.tick();
                            rz1086.descend_to_byte(h1096);
                            let hp1125 = [h1096];
                            for h1097 in (rz1086.child_mask()).iter() {
                              rt.tick();
                              rz1086.descend_to_byte(h1097);
                              let hp1126 = [h1097];
                              let p1127 = zp::cat_path(&p1118, &rz1086.path()[3..11]);
                              for h1098 in (rz1086.child_mask()).iter() {
                                rt.tick();
                                rz1086.descend_to_byte(h1098);
                                let hp1128 = [h1098];
                                for h1099 in (rz1086.child_mask()).iter() {
                                  rt.tick();
                                  rz1086.descend_to_byte(h1099);
                                  let hp1129 = [h1099];
                                  for h1100 in (rz1086.child_mask()).iter() {
                                    rt.tick();
                                    rz1086.descend_to_byte(h1100);
                                    let hp1130 = [h1100];
                                    for h1101 in (rz1086.child_mask()).iter() {
                                      rt.tick();
                                      rz1086.descend_to_byte(h1101);
                                      let hp1131 = [h1101];
                                      for h1102 in (rz1086.child_mask()).iter() {
                                        rt.tick();
                                        rz1086.descend_to_byte(h1102);
                                        let hp1132 = [h1102];
                                        for h1103 in (rz1086.child_mask()).iter() {
                                          rt.tick();
                                          rz1086.descend_to_byte(h1103);
                                          let hp1133 = [h1103];
                                          for h1104 in (rz1086.child_mask()).iter() {
                                            rt.tick();
                                            rz1086.descend_to_byte(h1104);
                                            let hp1134 = [h1104];
                                            for h1105 in (rz1086.child_mask()).iter() {
                                              rt.tick();
                                              rz1086.descend_to_byte(h1105);
                                              rz1086.descend_to(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00");
                                              let s1106 = rz1086.make_map();
                                              rz1086.ascend(32);
                                              let s1107 = zp::sub(&L0, &s1106);
                                              let s1110 = rz1086.make_map();
                                              let hp1135 = [h1105];
                                              let p1136 = zp::cat_path(&p1127, &rz1086.path()[11..19]);
                                              let p1137 = zp::cat_path(q1081, &p1136);
                                              let s1243 = f1139(rt, &s1107, q1082, &s1110, &p1137);
                                              wz1085.join_map_into(s1243);
                                              rz1086.ascend_byte();
                                            }
                                            rz1086.ascend_byte();
                                          }
                                          rz1086.ascend_byte();
                                        }
                                        rz1086.ascend_byte();
                                      }
                                      rz1086.ascend_byte();
                                    }
                                    rz1086.ascend_byte();
                                  }
                                  rz1086.ascend_byte();
                                }
                                rz1086.ascend_byte();
                              }
                              rz1086.ascend_byte();
                            }
                            rz1086.ascend_byte();
                          }
                          rz1086.ascend_byte();
                        }
                        rz1086.ascend_byte();
                      }
                      rz1086.ascend_byte();
                    }
                    rz1086.ascend_byte();
                  }
                  rz1086.ascend_byte();
                }
                rz1086.ascend_byte();
              }
              rz1086.ascend_byte();
            }
            rz1086.ascend_byte();
          }
          rz1086.ascend_byte();
        }
      }
    }
    s1084
}

fn f1027(rt: &mut zp::Rt, q1000: &zp::Space, q1003: &[u8], q1024: &[u8], q1025: &[u8], q1026: &zp::Space) -> zp::Space {
    let mut s1028 = zp::Space::new();
    {
      let mut wz1029 = s1028.write_zipper();
      {
        let mut rz1030 = q1000.read_zipper();
        for h1031 in (rz1030.child_mask()).iter() {
          rt.tick();
          rz1030.descend_to_byte(h1031);
          let hp1067 = [h1031];
          let p1068 = zp::cat_path(q1003, &hp1067);
          for h1032 in (rz1030.child_mask()).iter() {
            rt.tick();
            rz1030.descend_to_byte(h1032);
            let hp1069 = [h1032];
            let p1070 = zp::cat_path(&p1068, &hp1069);
            for h1033 in (rz1030.child_mask()).iter() {
              rt.tick();
              rz1030.descend_to_byte(h1033);
              let hp1071 = [h1033];
              let p1072 = zp::cat_path(&p1070, &hp1071);
              for h1034 in (rz1030.child_mask()).iter() {
                rt.tick();
                rz1030.descend_to_byte(h1034);
                let hp1073 = [h1034];
                let p1074 = zp::cat_path(&p1072, &hp1073);
                for h1035 in (rz1030.child_mask()).iter() {
                  rt.tick();
                  rz1030.descend_to_byte(h1035);
                  let hp1075 = [h1035];
                  let p1076 = zp::cat_path(&p1074, &hp1075);
                  for h1036 in (rz1030.child_mask()).iter() {
                    rt.tick();
                    rz1030.descend_to_byte(h1036);
                    let hp1077 = [h1036];
                    let p1078 = zp::cat_path(&p1076, &hp1077);
                    let p1079 = zp::cat_path(q1024, &p1078);
                    let p1080 = zp::cat_path(q1025, &p1079);
                    for h1037 in (rz1030.child_mask()).iter() {
                      rt.tick();
                      rz1030.descend_to_byte(h1037);
                      let hp1058 = [h1037];
                      for h1038 in (rz1030.child_mask()).iter() {
                        rt.tick();
                        rz1030.descend_to_byte(h1038);
                        let hp1059 = [h1038];
                        for h1039 in (rz1030.child_mask()).iter() {
                          rt.tick();
                          rz1030.descend_to_byte(h1039);
                          let hp1060 = [h1039];
                          for h1040 in (rz1030.child_mask()).iter() {
                            rt.tick();
                            rz1030.descend_to_byte(h1040);
                            let hp1061 = [h1040];
                            for h1041 in (rz1030.child_mask()).iter() {
                              rt.tick();
                              rz1030.descend_to_byte(h1041);
                              let hp1062 = [h1041];
                              for h1042 in (rz1030.child_mask()).iter() {
                                rt.tick();
                                rz1030.descend_to_byte(h1042);
                                let hp1063 = [h1042];
                                for h1043 in (rz1030.child_mask()).iter() {
                                  rt.tick();
                                  rz1030.descend_to_byte(h1043);
                                  let hp1064 = [h1043];
                                  for h1044 in (rz1030.child_mask()).iter() {
                                    rt.tick();
                                    rz1030.descend_to_byte(h1044);
                                    let hp1065 = [h1044];
                                    for h1045 in (rz1030.child_mask()).iter() {
                                      rt.tick();
                                      rz1030.descend_to_byte(h1045);
                                      let hp1052 = [h1045];
                                      for h1046 in (rz1030.child_mask()).iter() {
                                        rt.tick();
                                        rz1030.descend_to_byte(h1046);
                                        let hp1053 = [h1046];
                                        for h1047 in (rz1030.child_mask()).iter() {
                                          rt.tick();
                                          rz1030.descend_to_byte(h1047);
                                          let hp1054 = [h1047];
                                          for h1048 in (rz1030.child_mask()).iter() {
                                            rt.tick();
                                            rz1030.descend_to_byte(h1048);
                                            let hp1055 = [h1048];
                                            for h1049 in (rz1030.child_mask()).iter() {
                                              rt.tick();
                                              rz1030.descend_to_byte(h1049);
                                              let s1050 = rz1030.make_map();
                                              let hp1056 = [h1049];
                                              let s1244 = f1083(rt, &s1050, &rz1030.path()[14..19], &rz1030.path()[6..14], &p1080, q1026);
                                              wz1029.join_map_into(s1244);
                                              rz1030.ascend_byte();
                                            }
                                            rz1030.ascend_byte();
                                          }
                                          rz1030.ascend_byte();
                                        }
                                        rz1030.ascend_byte();
                                      }
                                      rz1030.ascend_byte();
                                    }
                                    rz1030.ascend_byte();
                                  }
                                  rz1030.ascend_byte();
                                }
                                rz1030.ascend_byte();
                              }
                              rz1030.ascend_byte();
                            }
                            rz1030.ascend_byte();
                          }
                          rz1030.ascend_byte();
                        }
                        rz1030.ascend_byte();
                      }
                      rz1030.ascend_byte();
                    }
                    rz1030.ascend_byte();
                  }
                  rz1030.ascend_byte();
                }
                rz1030.ascend_byte();
              }
              rz1030.ascend_byte();
            }
            rz1030.ascend_byte();
          }
          rz1030.ascend_byte();
        }
      }
    }
    s1028
}

fn f976(rt: &mut zp::Rt, q947: &zp::Space, q955: &[u8], q974: &[u8], q975: &zp::Space) -> zp::Space {
    let mut s977 = zp::Space::new();
    {
      let mut wz978 = s977.write_zipper();
      {
        let mut rz979 = q947.read_zipper();
        for h980 in (rz979.child_mask()).iter() {
          rt.tick();
          rz979.descend_to_byte(h980);
          let hp1004 = [h980];
          let p1005 = zp::cat_path(q955, &hp1004);
          for h981 in (rz979.child_mask()).iter() {
            rt.tick();
            rz979.descend_to_byte(h981);
            let hp1006 = [h981];
            for h982 in (rz979.child_mask()).iter() {
              rt.tick();
              rz979.descend_to_byte(h982);
              let hp1007 = [h982];
              for h983 in (rz979.child_mask()).iter() {
                rt.tick();
                rz979.descend_to_byte(h983);
                let hp1008 = [h983];
                for h984 in (rz979.child_mask()).iter() {
                  rt.tick();
                  rz979.descend_to_byte(h984);
                  let hp1009 = [h984];
                  for h985 in (rz979.child_mask()).iter() {
                    rt.tick();
                    rz979.descend_to_byte(h985);
                    let hp1010 = [h985];
                    for h986 in (rz979.child_mask()).iter() {
                      rt.tick();
                      rz979.descend_to_byte(h986);
                      let hp1011 = [h986];
                      for h987 in (rz979.child_mask()).iter() {
                        rt.tick();
                        rz979.descend_to_byte(h987);
                        let hp1012 = [h987];
                        for h988 in (rz979.child_mask()).iter() {
                          rt.tick();
                          rz979.descend_to_byte(h988);
                          let hp1013 = [h988];
                          let p1014 = zp::cat_path(&p1005, &rz979.path()[1..9]);
                          for h989 in (rz979.child_mask()).iter() {
                            rt.tick();
                            rz979.descend_to_byte(h989);
                            let hp1015 = [h989];
                            for h990 in (rz979.child_mask()).iter() {
                              rt.tick();
                              rz979.descend_to_byte(h990);
                              let hp1016 = [h990];
                              for h991 in (rz979.child_mask()).iter() {
                                rt.tick();
                                rz979.descend_to_byte(h991);
                                let hp1017 = [h991];
                                for h992 in (rz979.child_mask()).iter() {
                                  rt.tick();
                                  rz979.descend_to_byte(h992);
                                  let hp1018 = [h992];
                                  for h993 in (rz979.child_mask()).iter() {
                                    rt.tick();
                                    rz979.descend_to_byte(h993);
                                    let hp1019 = [h993];
                                    for h994 in (rz979.child_mask()).iter() {
                                      rt.tick();
                                      rz979.descend_to_byte(h994);
                                      let hp1020 = [h994];
                                      for h995 in (rz979.child_mask()).iter() {
                                        rt.tick();
                                        rz979.descend_to_byte(h995);
                                        let hp1021 = [h995];
                                        for h996 in (rz979.child_mask()).iter() {
                                          rt.tick();
                                          rz979.descend_to_byte(h996);
                                          let hp1022 = [h996];
                                          let p1023 = zp::cat_path(&p1014, &rz979.path()[9..17]);
                                          for h997 in (rz979.child_mask()).iter() {
                                            rt.tick();
                                            rz979.descend_to_byte(h997);
                                            let hp1001 = [h997];
                                            for h998 in (rz979.child_mask()).iter() {
                                              rt.tick();
                                              rz979.descend_to_byte(h998);
                                              let s999 = rz979.make_map();
                                              let hp1002 = [h998];
                                              let s1245 = f1027(rt, &s999, &rz979.path()[17..19], &p1023, q974, q975);
                                              wz978.join_map_into(s1245);
                                              rz979.ascend_byte();
                                            }
                                            rz979.ascend_byte();
                                          }
                                          rz979.ascend_byte();
                                        }
                                        rz979.ascend_byte();
                                      }
                                      rz979.ascend_byte();
                                    }
                                    rz979.ascend_byte();
                                  }
                                  rz979.ascend_byte();
                                }
                                rz979.ascend_byte();
                              }
                              rz979.ascend_byte();
                            }
                            rz979.ascend_byte();
                          }
                          rz979.ascend_byte();
                        }
                        rz979.ascend_byte();
                      }
                      rz979.ascend_byte();
                    }
                    rz979.ascend_byte();
                  }
                  rz979.ascend_byte();
                }
                rz979.ascend_byte();
              }
              rz979.ascend_byte();
            }
            rz979.ascend_byte();
          }
          rz979.ascend_byte();
        }
      }
    }
    s977
}

fn f923(rt: &mut zp::Rt, q802: &zp::Space, q807: &[u8], q824: &[u8], q922: &zp::Space) -> zp::Space {
    let mut s924 = zp::Space::new();
    {
      let mut wz925 = s924.write_zipper();
      {
        let mut rz926 = q802.read_zipper();
        for h927 in (rz926.child_mask()).iter() {
          rt.tick();
          rz926.descend_to_byte(h927);
          let hp956 = [h927];
          let p957 = zp::cat_path(q807, &hp956);
          for h928 in (rz926.child_mask()).iter() {
            rt.tick();
            rz926.descend_to_byte(h928);
            let hp958 = [h928];
            let p959 = zp::cat_path(&p957, &hp958);
            for h929 in (rz926.child_mask()).iter() {
              rt.tick();
              rz926.descend_to_byte(h929);
              let hp960 = [h929];
              let p961 = zp::cat_path(&p959, &hp960);
              for h930 in (rz926.child_mask()).iter() {
                rt.tick();
                rz926.descend_to_byte(h930);
                let hp962 = [h930];
                let p963 = zp::cat_path(&p961, &hp962);
                let p964 = zp::cat_path(q824, &p963);
                for h931 in (rz926.child_mask()).iter() {
                  rt.tick();
                  rz926.descend_to_byte(h931);
                  let hp965 = [h931];
                  for h932 in (rz926.child_mask()).iter() {
                    rt.tick();
                    rz926.descend_to_byte(h932);
                    let hp966 = [h932];
                    for h933 in (rz926.child_mask()).iter() {
                      rt.tick();
                      rz926.descend_to_byte(h933);
                      let hp967 = [h933];
                      for h934 in (rz926.child_mask()).iter() {
                        rt.tick();
                        rz926.descend_to_byte(h934);
                        let hp968 = [h934];
                        for h935 in (rz926.child_mask()).iter() {
                          rt.tick();
                          rz926.descend_to_byte(h935);
                          let hp969 = [h935];
                          for h936 in (rz926.child_mask()).iter() {
                            rt.tick();
                            rz926.descend_to_byte(h936);
                            let hp970 = [h936];
                            for h937 in (rz926.child_mask()).iter() {
                              rt.tick();
                              rz926.descend_to_byte(h937);
                              let hp971 = [h937];
                              for h938 in (rz926.child_mask()).iter() {
                                rt.tick();
                                rz926.descend_to_byte(h938);
                                let hp972 = [h938];
                                let p973 = zp::cat_path(&p964, &rz926.path()[4..12]);
                                for h939 in (rz926.child_mask()).iter() {
                                  rt.tick();
                                  rz926.descend_to_byte(h939);
                                  let hp948 = [h939];
                                  for h940 in (rz926.child_mask()).iter() {
                                    rt.tick();
                                    rz926.descend_to_byte(h940);
                                    let hp949 = [h940];
                                    for h941 in (rz926.child_mask()).iter() {
                                      rt.tick();
                                      rz926.descend_to_byte(h941);
                                      let hp950 = [h941];
                                      for h942 in (rz926.child_mask()).iter() {
                                        rt.tick();
                                        rz926.descend_to_byte(h942);
                                        let hp951 = [h942];
                                        for h943 in (rz926.child_mask()).iter() {
                                          rt.tick();
                                          rz926.descend_to_byte(h943);
                                          let hp952 = [h943];
                                          for h944 in (rz926.child_mask()).iter() {
                                            rt.tick();
                                            rz926.descend_to_byte(h944);
                                            let hp953 = [h944];
                                            for h945 in (rz926.child_mask()).iter() {
                                              rt.tick();
                                              rz926.descend_to_byte(h945);
                                              let s946 = rz926.make_map();
                                              let hp954 = [h945];
                                              let s1246 = f976(rt, &s946, &rz926.path()[12..19], &p973, q922);
                                              wz925.join_map_into(s1246);
                                              rz926.ascend_byte();
                                            }
                                            rz926.ascend_byte();
                                          }
                                          rz926.ascend_byte();
                                        }
                                        rz926.ascend_byte();
                                      }
                                      rz926.ascend_byte();
                                    }
                                    rz926.ascend_byte();
                                  }
                                  rz926.ascend_byte();
                                }
                                rz926.ascend_byte();
                              }
                              rz926.ascend_byte();
                            }
                            rz926.ascend_byte();
                          }
                          rz926.ascend_byte();
                        }
                        rz926.ascend_byte();
                      }
                      rz926.ascend_byte();
                    }
                    rz926.ascend_byte();
                  }
                  rz926.ascend_byte();
                }
                rz926.ascend_byte();
              }
              rz926.ascend_byte();
            }
            rz926.ascend_byte();
          }
          rz926.ascend_byte();
        }
      }
    }
    s924
}

fn f1328(rt: &mut zp::Rt, q1272: &zp::Space, q1280: &[u8], q1312: &[u8], q1313: &[u8], q1315: &zp::Space, q1317: &zp::Space, q1319: &zp::Space, q1321: &zp::Space, q1323: &zp::Space, q1324: &[u8], q1325: &[u8], q1326: &[u8], q1327: &[u8]) -> zp::Space {
    let mut s1329 = zp::Space::new();
    {
      let mut wz1330 = s1329.write_zipper();
      {
        let mut rz1331 = q1272.read_zipper();
        for h1332 in (rz1331.child_mask()).iter() {
          rt.tick();
          rz1331.descend_to_byte(h1332);
          let hp1344 = [h1332];
          let p1345 = zp::cat_path(q1280, &hp1344);
          for h1333 in (rz1331.child_mask()).iter() {
            rt.tick();
            rz1331.descend_to_byte(h1333);
            let hp1346 = [h1333];
            let p1347 = zp::cat_path(&p1345, &hp1346);
            for h1334 in (rz1331.child_mask()).iter() {
              rt.tick();
              rz1331.descend_to_byte(h1334);
              let hp1348 = [h1334];
              let p1349 = zp::cat_path(&p1347, &hp1348);
              for h1335 in (rz1331.child_mask()).iter() {
                rt.tick();
                rz1331.descend_to_byte(h1335);
                let hp1350 = [h1335];
                let p1351 = zp::cat_path(&p1349, &hp1350);
                let p1352 = zp::cat_path(q1312, &p1351);
                for h1336 in (rz1331.child_mask()).iter() {
                  rt.tick();
                  rz1331.descend_to_byte(h1336);
                  let hp1353 = [h1336];
                  for h1337 in (rz1331.child_mask()).iter() {
                    rt.tick();
                    rz1331.descend_to_byte(h1337);
                    let hp1354 = [h1337];
                    for h1338 in (rz1331.child_mask()).iter() {
                      rt.tick();
                      rz1331.descend_to_byte(h1338);
                      let hp1355 = [h1338];
                      for h1339 in (rz1331.child_mask()).iter() {
                        rt.tick();
                        rz1331.descend_to_byte(h1339);
                        let hp1356 = [h1339];
                        for h1340 in (rz1331.child_mask()).iter() {
                          rt.tick();
                          rz1331.descend_to_byte(h1340);
                          let hp1357 = [h1340];
                          for h1341 in (rz1331.child_mask()).iter() {
                            rt.tick();
                            rz1331.descend_to_byte(h1341);
                            let hp1358 = [h1341];
                            for h1342 in (rz1331.child_mask()).iter() {
                              rt.tick();
                              rz1331.descend_to_byte(h1342);
                              let hp1359 = [h1342];
                              for h1343 in (rz1331.child_mask()).iter() {
                                rt.tick();
                                wz1330.descend_to(q1313);
                                let hp1360 = [h1343];
                                let p1361 = [h1336, h1337, h1338, h1339, h1340, h1341, h1342, h1343];
                                let p1362 = zp::cat_path(&p1352, &p1361);
                                wz1330.descend_to(&p1362);
                                wz1330.set_val(());
                                wz1330.ascend((&p1362).len());
                                wz1330.ascend((q1313).len());
                                wz1330.descend_to(&p1362);
                                wz1330.descend_to(q1324);
                                wz1330.set_val(());
                                wz1330.ascend((q1324).len());
                                wz1330.ascend((&p1362).len());
                                let mut s1363 = zp::Space::new();
                                {
                                  let mut wz1364 = s1363.write_zipper();
                                  {
                                    let mut rz1365 = q1317.read_zipper();
                                    rz1365.descend_to(&p1362);
                                    wz1364.join_into(&rz1365);
                                  }
                                  {
                                    let mut rz1366 = q1319.read_zipper();
                                    rz1366.descend_to(&p1362);
                                    wz1364.join_into(&rz1366);
                                  }
                                }
                                let mut s1367 = zp::Space::new();
                                {
                                  let mut wz1368 = s1367.write_zipper();
                                  {
                                    let mut rz1369 = q1321.read_zipper();
                                    rz1369.descend_to(&p1362);
                                    wz1368.join_into(&rz1369);
                                  }
                                  {
                                    let mut rz1370 = q1323.read_zipper();
                                    rz1370.descend_to(&p1362);
                                    wz1368.join_into(&rz1370);
                                  }
                                }
                                zp::cat_into(&mut wz1330, &s1363, &s1367);
                              }
                              rz1331.ascend_byte();
                            }
                            rz1331.ascend_byte();
                          }
                          rz1331.ascend_byte();
                        }
                        rz1331.ascend_byte();
                      }
                      rz1331.ascend_byte();
                    }
                    rz1331.ascend_byte();
                  }
                  rz1331.ascend_byte();
                }
                rz1331.ascend_byte();
              }
              rz1331.ascend_byte();
            }
            rz1331.ascend_byte();
          }
          rz1331.ascend_byte();
        }
      }
    }
    s1329
}

fn r0(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    rt.enter();
    let s1314 = zp::single(a0);
    let s1316 = zp::unwrap(&L2, a1);
    let s1318 = zp::unwrap(&L3, a1);
    let s1320 = zp::unwrap(&L2, a0);
    let s1322 = zp::unwrap(&L3, a0);
    let mut s1248 = zp::Space::new();
    {
      let mut wz1249 = s1248.write_zipper();
      {
        let mut rz1250 = L1.read_zipper();
        rz1250.descend_to(a2);
        for h1251 in (rz1250.child_mask()).iter() {
          rt.tick();
          rz1250.descend_to_byte(h1251);
          let hp1281 = [h1251];
          for h1252 in (rz1250.child_mask()).iter() {
            rt.tick();
            rz1250.descend_to_byte(h1252);
            let hp1282 = [h1252];
            let p1283 = [h1251, h1252];
            for h1253 in (rz1250.child_mask()).iter() {
              rt.tick();
              rz1250.descend_to_byte(h1253);
              let hp1284 = [h1253];
              let p1285 = [h1251, h1252, h1253];
              for h1254 in (rz1250.child_mask()).iter() {
                rt.tick();
                rz1250.descend_to_byte(h1254);
                let hp1286 = [h1254];
                let p1287 = [h1251, h1252, h1253, h1254];
                for h1255 in (rz1250.child_mask()).iter() {
                  rt.tick();
                  rz1250.descend_to_byte(h1255);
                  let hp1288 = [h1255];
                  let p1289 = [h1251, h1252, h1253, h1254, h1255];
                  for h1256 in (rz1250.child_mask()).iter() {
                    rt.tick();
                    rz1250.descend_to_byte(h1256);
                    let hp1290 = [h1256];
                    let p1291 = [h1251, h1252, h1253, h1254, h1255, h1256];
                    for h1257 in (rz1250.child_mask()).iter() {
                      rt.tick();
                      rz1250.descend_to_byte(h1257);
                      let hp1292 = [h1257];
                      let p1293 = [h1251, h1252, h1253, h1254, h1255, h1256, h1257];
                      for h1258 in (rz1250.child_mask()).iter() {
                        rt.tick();
                        rz1250.descend_to_byte(h1258);
                        let hp1294 = [h1258];
                        let p1295 = [h1251, h1252, h1253, h1254, h1255, h1256, h1257, h1258];
                        for h1259 in (rz1250.child_mask()).iter() {
                          rt.tick();
                          rz1250.descend_to_byte(h1259);
                          let hp1296 = [h1259];
                          for h1260 in (rz1250.child_mask()).iter() {
                            rt.tick();
                            rz1250.descend_to_byte(h1260);
                            let hp1297 = [h1260];
                            let p1298 = [h1259, h1260];
                            for h1261 in (rz1250.child_mask()).iter() {
                              rt.tick();
                              rz1250.descend_to_byte(h1261);
                              let hp1299 = [h1261];
                              let p1300 = [h1259, h1260, h1261];
                              for h1262 in (rz1250.child_mask()).iter() {
                                rt.tick();
                                rz1250.descend_to_byte(h1262);
                                let hp1301 = [h1262];
                                let p1302 = [h1259, h1260, h1261, h1262];
                                for h1263 in (rz1250.child_mask()).iter() {
                                  rt.tick();
                                  rz1250.descend_to_byte(h1263);
                                  let hp1303 = [h1263];
                                  let p1304 = [h1259, h1260, h1261, h1262, h1263];
                                  for h1264 in (rz1250.child_mask()).iter() {
                                    rt.tick();
                                    rz1250.descend_to_byte(h1264);
                                    let hp1305 = [h1264];
                                    let p1306 = [h1259, h1260, h1261, h1262, h1263, h1264];
                                    for h1265 in (rz1250.child_mask()).iter() {
                                      rt.tick();
                                      rz1250.descend_to_byte(h1265);
                                      let hp1307 = [h1265];
                                      let p1308 = [h1259, h1260, h1261, h1262, h1263, h1264, h1265];
                                      for h1266 in (rz1250.child_mask()).iter() {
                                        rt.tick();
                                        rz1250.descend_to_byte(h1266);
                                        let hp1309 = [h1266];
                                        let p1310 = [h1259, h1260, h1261, h1262, h1263, h1264, h1265, h1266];
                                        let p1311 = [h1251, h1252, h1253, h1254, h1255, h1256, h1257, h1258, h1259, h1260, h1261, h1262, h1263, h1264, h1265, h1266];
                                        for h1267 in (rz1250.child_mask()).iter() {
                                          rt.tick();
                                          rz1250.descend_to_byte(h1267);
                                          let hp1273 = [h1267];
                                          for h1268 in (rz1250.child_mask()).iter() {
                                            rt.tick();
                                            rz1250.descend_to_byte(h1268);
                                            let hp1274 = [h1268];
                                            let p1275 = [h1267, h1268];
                                            for h1269 in (rz1250.child_mask()).iter() {
                                              rt.tick();
                                              rz1250.descend_to_byte(h1269);
                                              let hp1276 = [h1269];
                                              let p1277 = [h1267, h1268, h1269];
                                              for h1270 in (rz1250.child_mask()).iter() {
                                                rt.tick();
                                                rz1250.descend_to_byte(h1270);
                                                let s1271 = rz1250.make_map();
                                                let hp1278 = [h1270];
                                                let p1279 = [h1267, h1268, h1269, h1270];
                                                let s1371 = f1328(rt, &s1271, &p1279, &p1311, a1, &s1314, &s1316, &s1318, &s1320, &s1322, a0, a0, a1, a2);
                                                wz1249.join_map_into(s1371);
                                                rz1250.ascend_byte();
                                              }
                                              rz1250.ascend_byte();
                                            }
                                            rz1250.ascend_byte();
                                          }
                                          rz1250.ascend_byte();
                                        }
                                        rz1250.ascend_byte();
                                      }
                                      rz1250.ascend_byte();
                                    }
                                    rz1250.ascend_byte();
                                  }
                                  rz1250.ascend_byte();
                                }
                                rz1250.ascend_byte();
                              }
                              rz1250.ascend_byte();
                            }
                            rz1250.ascend_byte();
                          }
                          rz1250.ascend_byte();
                        }
                        rz1250.ascend_byte();
                      }
                      rz1250.ascend_byte();
                    }
                    rz1250.ascend_byte();
                  }
                  rz1250.ascend_byte();
                }
                rz1250.ascend_byte();
              }
              rz1250.ascend_byte();
            }
            rz1250.ascend_byte();
          }
          rz1250.ascend_byte();
        }
      }
    }
    let s1372 = zp::unwrap(&L1, a2);
    let s1373 = zp::cat(&s1372, &s1372);
    let s1374 = zp::inter(&s1248, &s1373);
    let res1375 = s1374;
    rt.leave();
    res1375
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      {
        let mut rz9 = L0.read_zipper();
        for h10 in (rz9.child_mask()).iter() {
          rt.tick();
          rz9.descend_to_byte(h10);
          let hp37 = [h10];
          for h11 in (rz9.child_mask()).iter() {
            rt.tick();
            rz9.descend_to_byte(h11);
            let hp38 = [h11];
            for h12 in (rz9.child_mask()).iter() {
              rt.tick();
              rz9.descend_to_byte(h12);
              let hp39 = [h12];
              for h13 in (rz9.child_mask()).iter() {
                rt.tick();
                rz9.descend_to_byte(h13);
                let hp40 = [h13];
                for h14 in (rz9.child_mask()).iter() {
                  rt.tick();
                  rz9.descend_to_byte(h14);
                  let hp41 = [h14];
                  for h15 in (rz9.child_mask()).iter() {
                    rt.tick();
                    rz9.descend_to_byte(h15);
                    let hp42 = [h15];
                    for h16 in (rz9.child_mask()).iter() {
                      rt.tick();
                      rz9.descend_to_byte(h16);
                      let hp43 = [h16];
                      for h17 in (rz9.child_mask()).iter() {
                        rt.tick();
                        rz9.descend_to_byte(h17);
                        let hp44 = [h17];
                        for h18 in (rz9.child_mask()).iter() {
                          rt.tick();
                          rz9.descend_to_byte(h18);
                          let hp45 = [h18];
                          for h19 in (rz9.child_mask()).iter() {
                            rt.tick();
                            rz9.descend_to_byte(h19);
                            let hp46 = [h19];
                            for h20 in (rz9.child_mask()).iter() {
                              rt.tick();
                              rz9.descend_to_byte(h20);
                              let hp47 = [h20];
                              for h21 in (rz9.child_mask()).iter() {
                                rt.tick();
                                rz9.descend_to_byte(h21);
                                let hp48 = [h21];
                                for h22 in (rz9.child_mask()).iter() {
                                  rt.tick();
                                  rz9.descend_to_byte(h22);
                                  let hp49 = [h22];
                                  for h23 in (rz9.child_mask()).iter() {
                                    rt.tick();
                                    rz9.descend_to_byte(h23);
                                    let hp50 = [h23];
                                    for h24 in (rz9.child_mask()).iter() {
                                      rt.tick();
                                      rz9.descend_to_byte(h24);
                                      let hp51 = [h24];
                                      for h25 in (rz9.child_mask()).iter() {
                                        rt.tick();
                                        rz9.descend_to_byte(h25);
                                        let hp52 = [h25];
                                        for h26 in (rz9.child_mask()).iter() {
                                          rt.tick();
                                          rz9.descend_to_byte(h26);
                                          let hp32 = [h26];
                                          for h27 in (rz9.child_mask()).iter() {
                                            rt.tick();
                                            rz9.descend_to_byte(h27);
                                            let hp33 = [h27];
                                            for h28 in (rz9.child_mask()).iter() {
                                              rt.tick();
                                              rz9.descend_to_byte(h28);
                                              let hp34 = [h28];
                                              for h29 in (rz9.child_mask()).iter() {
                                                rt.tick();
                                                rz9.descend_to_byte(h29);
                                                let s30 = rz9.make_map();
                                                let hp35 = [h29];
                                                let s90 = f54(rt, &s30, &rz9.path()[16..20], &rz9.path()[0..16]);
                                                wz8.join_map_into(s90);
                                                rz9.ascend_byte();
                                              }
                                              rz9.ascend_byte();
                                            }
                                            rz9.ascend_byte();
                                          }
                                          rz9.ascend_byte();
                                        }
                                        rz9.ascend_byte();
                                      }
                                      rz9.ascend_byte();
                                    }
                                    rz9.ascend_byte();
                                  }
                                  rz9.ascend_byte();
                                }
                                rz9.ascend_byte();
                              }
                              rz9.ascend_byte();
                            }
                            rz9.ascend_byte();
                          }
                          rz9.ascend_byte();
                        }
                        rz9.ascend_byte();
                      }
                      rz9.ascend_byte();
                    }
                    rz9.ascend_byte();
                  }
                  rz9.ascend_byte();
                }
                rz9.ascend_byte();
              }
              rz9.ascend_byte();
            }
            rz9.ascend_byte();
          }
          rz9.ascend_byte();
        }
      }
    }
    let mut s136 = zp::Space::new();
    {
      let mut wz137 = s136.write_zipper();
      {
        let mut rz138 = L0.read_zipper();
        for h139 in (rz138.child_mask()).iter() {
          rt.tick();
          rz138.descend_to_byte(h139);
          let hp166 = [h139];
          for h140 in (rz138.child_mask()).iter() {
            rt.tick();
            rz138.descend_to_byte(h140);
            let hp167 = [h140];
            for h141 in (rz138.child_mask()).iter() {
              rt.tick();
              rz138.descend_to_byte(h141);
              let hp168 = [h141];
              for h142 in (rz138.child_mask()).iter() {
                rt.tick();
                rz138.descend_to_byte(h142);
                let hp169 = [h142];
                for h143 in (rz138.child_mask()).iter() {
                  rt.tick();
                  rz138.descend_to_byte(h143);
                  let hp170 = [h143];
                  for h144 in (rz138.child_mask()).iter() {
                    rt.tick();
                    rz138.descend_to_byte(h144);
                    let hp171 = [h144];
                    for h145 in (rz138.child_mask()).iter() {
                      rt.tick();
                      rz138.descend_to_byte(h145);
                      let hp172 = [h145];
                      for h146 in (rz138.child_mask()).iter() {
                        rt.tick();
                        rz138.descend_to_byte(h146);
                        let hp173 = [h146];
                        for h147 in (rz138.child_mask()).iter() {
                          rt.tick();
                          rz138.descend_to_byte(h147);
                          let hp174 = [h147];
                          for h148 in (rz138.child_mask()).iter() {
                            rt.tick();
                            rz138.descend_to_byte(h148);
                            let hp175 = [h148];
                            for h149 in (rz138.child_mask()).iter() {
                              rt.tick();
                              rz138.descend_to_byte(h149);
                              let hp176 = [h149];
                              for h150 in (rz138.child_mask()).iter() {
                                rt.tick();
                                rz138.descend_to_byte(h150);
                                let hp177 = [h150];
                                for h151 in (rz138.child_mask()).iter() {
                                  rt.tick();
                                  rz138.descend_to_byte(h151);
                                  let hp178 = [h151];
                                  for h152 in (rz138.child_mask()).iter() {
                                    rt.tick();
                                    rz138.descend_to_byte(h152);
                                    let hp179 = [h152];
                                    for h153 in (rz138.child_mask()).iter() {
                                      rt.tick();
                                      rz138.descend_to_byte(h153);
                                      let hp180 = [h153];
                                      for h154 in (rz138.child_mask()).iter() {
                                        rt.tick();
                                        rz138.descend_to_byte(h154);
                                        let hp181 = [h154];
                                        for h155 in (rz138.child_mask()).iter() {
                                          rt.tick();
                                          rz138.descend_to_byte(h155);
                                          let hp161 = [h155];
                                          for h156 in (rz138.child_mask()).iter() {
                                            rt.tick();
                                            rz138.descend_to_byte(h156);
                                            let hp162 = [h156];
                                            for h157 in (rz138.child_mask()).iter() {
                                              rt.tick();
                                              rz138.descend_to_byte(h157);
                                              let hp163 = [h157];
                                              for h158 in (rz138.child_mask()).iter() {
                                                rt.tick();
                                                rz138.descend_to_byte(h158);
                                                let s159 = rz138.make_map();
                                                let hp164 = [h158];
                                                let s232 = f184(rt, &s159, &rz138.path()[16..20], &rz138.path()[0..20], &rz138.path()[0..16]);
                                                wz137.join_map_into(s232);
                                                rz138.ascend_byte();
                                              }
                                              rz138.ascend_byte();
                                            }
                                            rz138.ascend_byte();
                                          }
                                          rz138.ascend_byte();
                                        }
                                        rz138.ascend_byte();
                                      }
                                      rz138.ascend_byte();
                                    }
                                    rz138.ascend_byte();
                                  }
                                  rz138.ascend_byte();
                                }
                                rz138.ascend_byte();
                              }
                              rz138.ascend_byte();
                            }
                            rz138.ascend_byte();
                          }
                          rz138.ascend_byte();
                        }
                        rz138.ascend_byte();
                      }
                      rz138.ascend_byte();
                    }
                    rz138.ascend_byte();
                  }
                  rz138.ascend_byte();
                }
                rz138.ascend_byte();
              }
              rz138.ascend_byte();
            }
            rz138.ascend_byte();
          }
          rz138.ascend_byte();
        }
      }
    }
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      {
        let mut rz91 = s7.read_zipper();
        for h92 in (rz91.child_mask()).iter() {
          rt.tick();
          rz91.descend_to_byte(h92);
          let hp119 = [h92];
          for h93 in (rz91.child_mask()).iter() {
            rt.tick();
            rz91.descend_to_byte(h93);
            let hp120 = [h93];
            for h94 in (rz91.child_mask()).iter() {
              rt.tick();
              rz91.descend_to_byte(h94);
              let hp121 = [h94];
              for h95 in (rz91.child_mask()).iter() {
                rt.tick();
                rz91.descend_to_byte(h95);
                let hp122 = [h95];
                for h96 in (rz91.child_mask()).iter() {
                  rt.tick();
                  rz91.descend_to_byte(h96);
                  let hp123 = [h96];
                  for h97 in (rz91.child_mask()).iter() {
                    rt.tick();
                    rz91.descend_to_byte(h97);
                    let hp124 = [h97];
                    for h98 in (rz91.child_mask()).iter() {
                      rt.tick();
                      rz91.descend_to_byte(h98);
                      let hp125 = [h98];
                      for h99 in (rz91.child_mask()).iter() {
                        rt.tick();
                        rz91.descend_to_byte(h99);
                        let hp126 = [h99];
                        for h100 in (rz91.child_mask()).iter() {
                          rt.tick();
                          rz91.descend_to_byte(h100);
                          let hp127 = [h100];
                          for h101 in (rz91.child_mask()).iter() {
                            rt.tick();
                            rz91.descend_to_byte(h101);
                            let hp128 = [h101];
                            for h102 in (rz91.child_mask()).iter() {
                              rt.tick();
                              rz91.descend_to_byte(h102);
                              let hp129 = [h102];
                              for h103 in (rz91.child_mask()).iter() {
                                rt.tick();
                                rz91.descend_to_byte(h103);
                                let hp130 = [h103];
                                for h104 in (rz91.child_mask()).iter() {
                                  rt.tick();
                                  rz91.descend_to_byte(h104);
                                  let hp131 = [h104];
                                  for h105 in (rz91.child_mask()).iter() {
                                    rt.tick();
                                    rz91.descend_to_byte(h105);
                                    let hp132 = [h105];
                                    for h106 in (rz91.child_mask()).iter() {
                                      rt.tick();
                                      rz91.descend_to_byte(h106);
                                      let hp133 = [h106];
                                      for h107 in (rz91.child_mask()).iter() {
                                        rt.tick();
                                        rz91.descend_to_byte(h107);
                                        let hp134 = [h107];
                                        for h108 in (rz91.child_mask()).iter() {
                                          rt.tick();
                                          rz91.descend_to_byte(h108);
                                          let hp114 = [h108];
                                          for h109 in (rz91.child_mask()).iter() {
                                            rt.tick();
                                            rz91.descend_to_byte(h109);
                                            let hp115 = [h109];
                                            for h110 in (rz91.child_mask()).iter() {
                                              rt.tick();
                                              rz91.descend_to_byte(h110);
                                              let hp116 = [h110];
                                              for h111 in (rz91.child_mask()).iter() {
                                                rt.tick();
                                                rz91.descend_to_byte(h111);
                                                let s112 = rz91.make_map();
                                                let hp117 = [h111];
                                                let s396 = f234(rt, &s112, &rz91.path()[16..20], &rz91.path()[0..16], &s136);
                                                wz6.join_map_into(s396);
                                                rz91.ascend_byte();
                                              }
                                              rz91.ascend_byte();
                                            }
                                            rz91.ascend_byte();
                                          }
                                          rz91.ascend_byte();
                                        }
                                        rz91.ascend_byte();
                                      }
                                      rz91.ascend_byte();
                                    }
                                    rz91.ascend_byte();
                                  }
                                  rz91.ascend_byte();
                                }
                                rz91.ascend_byte();
                              }
                              rz91.ascend_byte();
                            }
                            rz91.ascend_byte();
                          }
                          rz91.ascend_byte();
                        }
                        rz91.ascend_byte();
                      }
                      rz91.ascend_byte();
                    }
                    rz91.ascend_byte();
                  }
                  rz91.ascend_byte();
                }
                rz91.ascend_byte();
              }
              rz91.ascend_byte();
            }
            rz91.ascend_byte();
          }
          rz91.ascend_byte();
        }
      }
    }
    let mut s442 = zp::Space::new();
    {
      let mut wz443 = s442.write_zipper();
      {
        let mut rz444 = L0.read_zipper();
        for h445 in (rz444.child_mask()).iter() {
          rt.tick();
          rz444.descend_to_byte(h445);
          let hp472 = [h445];
          for h446 in (rz444.child_mask()).iter() {
            rt.tick();
            rz444.descend_to_byte(h446);
            let hp473 = [h446];
            for h447 in (rz444.child_mask()).iter() {
              rt.tick();
              rz444.descend_to_byte(h447);
              let hp474 = [h447];
              for h448 in (rz444.child_mask()).iter() {
                rt.tick();
                rz444.descend_to_byte(h448);
                let hp475 = [h448];
                for h449 in (rz444.child_mask()).iter() {
                  rt.tick();
                  rz444.descend_to_byte(h449);
                  let hp476 = [h449];
                  for h450 in (rz444.child_mask()).iter() {
                    rt.tick();
                    rz444.descend_to_byte(h450);
                    let hp477 = [h450];
                    for h451 in (rz444.child_mask()).iter() {
                      rt.tick();
                      rz444.descend_to_byte(h451);
                      let hp478 = [h451];
                      for h452 in (rz444.child_mask()).iter() {
                        rt.tick();
                        rz444.descend_to_byte(h452);
                        let hp479 = [h452];
                        for h453 in (rz444.child_mask()).iter() {
                          rt.tick();
                          rz444.descend_to_byte(h453);
                          let hp480 = [h453];
                          for h454 in (rz444.child_mask()).iter() {
                            rt.tick();
                            rz444.descend_to_byte(h454);
                            let hp481 = [h454];
                            for h455 in (rz444.child_mask()).iter() {
                              rt.tick();
                              rz444.descend_to_byte(h455);
                              let hp482 = [h455];
                              for h456 in (rz444.child_mask()).iter() {
                                rt.tick();
                                rz444.descend_to_byte(h456);
                                let hp483 = [h456];
                                for h457 in (rz444.child_mask()).iter() {
                                  rt.tick();
                                  rz444.descend_to_byte(h457);
                                  let hp484 = [h457];
                                  for h458 in (rz444.child_mask()).iter() {
                                    rt.tick();
                                    rz444.descend_to_byte(h458);
                                    let hp485 = [h458];
                                    for h459 in (rz444.child_mask()).iter() {
                                      rt.tick();
                                      rz444.descend_to_byte(h459);
                                      let hp486 = [h459];
                                      for h460 in (rz444.child_mask()).iter() {
                                        rt.tick();
                                        rz444.descend_to_byte(h460);
                                        let hp487 = [h460];
                                        for h461 in (rz444.child_mask()).iter() {
                                          rt.tick();
                                          rz444.descend_to_byte(h461);
                                          let hp467 = [h461];
                                          for h462 in (rz444.child_mask()).iter() {
                                            rt.tick();
                                            rz444.descend_to_byte(h462);
                                            let hp468 = [h462];
                                            for h463 in (rz444.child_mask()).iter() {
                                              rt.tick();
                                              rz444.descend_to_byte(h463);
                                              let hp469 = [h463];
                                              for h464 in (rz444.child_mask()).iter() {
                                                rt.tick();
                                                rz444.descend_to_byte(h464);
                                                let s465 = rz444.make_map();
                                                let hp470 = [h464];
                                                let s538 = f490(rt, &s465, &rz444.path()[16..20], &rz444.path()[0..20], &rz444.path()[0..16]);
                                                wz443.join_map_into(s538);
                                                rz444.ascend_byte();
                                              }
                                              rz444.ascend_byte();
                                            }
                                            rz444.ascend_byte();
                                          }
                                          rz444.ascend_byte();
                                        }
                                        rz444.ascend_byte();
                                      }
                                      rz444.ascend_byte();
                                    }
                                    rz444.ascend_byte();
                                  }
                                  rz444.ascend_byte();
                                }
                                rz444.ascend_byte();
                              }
                              rz444.ascend_byte();
                            }
                            rz444.ascend_byte();
                          }
                          rz444.ascend_byte();
                        }
                        rz444.ascend_byte();
                      }
                      rz444.ascend_byte();
                    }
                    rz444.ascend_byte();
                  }
                  rz444.ascend_byte();
                }
                rz444.ascend_byte();
              }
              rz444.ascend_byte();
            }
            rz444.ascend_byte();
          }
          rz444.ascend_byte();
        }
      }
    }
    let mut s3 = zp::Space::new();
    {
      let mut wz4 = s3.write_zipper();
      {
        let mut rz397 = s5.read_zipper();
        for h398 in (rz397.child_mask()).iter() {
          rt.tick();
          rz397.descend_to_byte(h398);
          let hp425 = [h398];
          for h399 in (rz397.child_mask()).iter() {
            rt.tick();
            rz397.descend_to_byte(h399);
            let hp426 = [h399];
            for h400 in (rz397.child_mask()).iter() {
              rt.tick();
              rz397.descend_to_byte(h400);
              let hp427 = [h400];
              for h401 in (rz397.child_mask()).iter() {
                rt.tick();
                rz397.descend_to_byte(h401);
                let hp428 = [h401];
                for h402 in (rz397.child_mask()).iter() {
                  rt.tick();
                  rz397.descend_to_byte(h402);
                  let hp429 = [h402];
                  for h403 in (rz397.child_mask()).iter() {
                    rt.tick();
                    rz397.descend_to_byte(h403);
                    let hp430 = [h403];
                    for h404 in (rz397.child_mask()).iter() {
                      rt.tick();
                      rz397.descend_to_byte(h404);
                      let hp431 = [h404];
                      for h405 in (rz397.child_mask()).iter() {
                        rt.tick();
                        rz397.descend_to_byte(h405);
                        let hp432 = [h405];
                        for h406 in (rz397.child_mask()).iter() {
                          rt.tick();
                          rz397.descend_to_byte(h406);
                          let hp433 = [h406];
                          for h407 in (rz397.child_mask()).iter() {
                            rt.tick();
                            rz397.descend_to_byte(h407);
                            let hp434 = [h407];
                            for h408 in (rz397.child_mask()).iter() {
                              rt.tick();
                              rz397.descend_to_byte(h408);
                              let hp435 = [h408];
                              for h409 in (rz397.child_mask()).iter() {
                                rt.tick();
                                rz397.descend_to_byte(h409);
                                let hp436 = [h409];
                                for h410 in (rz397.child_mask()).iter() {
                                  rt.tick();
                                  rz397.descend_to_byte(h410);
                                  let hp437 = [h410];
                                  for h411 in (rz397.child_mask()).iter() {
                                    rt.tick();
                                    rz397.descend_to_byte(h411);
                                    let hp438 = [h411];
                                    for h412 in (rz397.child_mask()).iter() {
                                      rt.tick();
                                      rz397.descend_to_byte(h412);
                                      let hp439 = [h412];
                                      for h413 in (rz397.child_mask()).iter() {
                                        rt.tick();
                                        rz397.descend_to_byte(h413);
                                        let hp440 = [h413];
                                        for h414 in (rz397.child_mask()).iter() {
                                          rt.tick();
                                          rz397.descend_to_byte(h414);
                                          let hp420 = [h414];
                                          for h415 in (rz397.child_mask()).iter() {
                                            rt.tick();
                                            rz397.descend_to_byte(h415);
                                            let hp421 = [h415];
                                            for h416 in (rz397.child_mask()).iter() {
                                              rt.tick();
                                              rz397.descend_to_byte(h416);
                                              let hp422 = [h416];
                                              for h417 in (rz397.child_mask()).iter() {
                                                rt.tick();
                                                rz397.descend_to_byte(h417);
                                                let s418 = rz397.make_map();
                                                let hp423 = [h417];
                                                let s779 = f540(rt, &s418, &rz397.path()[16..20], &rz397.path()[0..16], &s442);
                                                wz4.join_map_into(s779);
                                                rz397.ascend_byte();
                                              }
                                              rz397.ascend_byte();
                                            }
                                            rz397.ascend_byte();
                                          }
                                          rz397.ascend_byte();
                                        }
                                        rz397.ascend_byte();
                                      }
                                      rz397.ascend_byte();
                                    }
                                    rz397.ascend_byte();
                                  }
                                  rz397.ascend_byte();
                                }
                                rz397.ascend_byte();
                              }
                              rz397.ascend_byte();
                            }
                            rz397.ascend_byte();
                          }
                          rz397.ascend_byte();
                        }
                        rz397.ascend_byte();
                      }
                      rz397.ascend_byte();
                    }
                    rz397.ascend_byte();
                  }
                  rz397.ascend_byte();
                }
                rz397.ascend_byte();
              }
              rz397.ascend_byte();
            }
            rz397.ascend_byte();
          }
          rz397.ascend_byte();
        }
      }
    }
    let mut s825 = zp::Space::new();
    {
      let mut wz826 = s825.write_zipper();
      {
        let mut rz827 = L0.read_zipper();
        for h828 in (rz827.child_mask()).iter() {
          rt.tick();
          rz827.descend_to_byte(h828);
          let hp855 = [h828];
          for h829 in (rz827.child_mask()).iter() {
            rt.tick();
            rz827.descend_to_byte(h829);
            let hp856 = [h829];
            for h830 in (rz827.child_mask()).iter() {
              rt.tick();
              rz827.descend_to_byte(h830);
              let hp857 = [h830];
              for h831 in (rz827.child_mask()).iter() {
                rt.tick();
                rz827.descend_to_byte(h831);
                let hp858 = [h831];
                for h832 in (rz827.child_mask()).iter() {
                  rt.tick();
                  rz827.descend_to_byte(h832);
                  let hp859 = [h832];
                  for h833 in (rz827.child_mask()).iter() {
                    rt.tick();
                    rz827.descend_to_byte(h833);
                    let hp860 = [h833];
                    for h834 in (rz827.child_mask()).iter() {
                      rt.tick();
                      rz827.descend_to_byte(h834);
                      let hp861 = [h834];
                      for h835 in (rz827.child_mask()).iter() {
                        rt.tick();
                        rz827.descend_to_byte(h835);
                        let hp862 = [h835];
                        for h836 in (rz827.child_mask()).iter() {
                          rt.tick();
                          rz827.descend_to_byte(h836);
                          let hp863 = [h836];
                          for h837 in (rz827.child_mask()).iter() {
                            rt.tick();
                            rz827.descend_to_byte(h837);
                            let hp864 = [h837];
                            for h838 in (rz827.child_mask()).iter() {
                              rt.tick();
                              rz827.descend_to_byte(h838);
                              let hp865 = [h838];
                              for h839 in (rz827.child_mask()).iter() {
                                rt.tick();
                                rz827.descend_to_byte(h839);
                                let hp866 = [h839];
                                for h840 in (rz827.child_mask()).iter() {
                                  rt.tick();
                                  rz827.descend_to_byte(h840);
                                  let hp867 = [h840];
                                  for h841 in (rz827.child_mask()).iter() {
                                    rt.tick();
                                    rz827.descend_to_byte(h841);
                                    let hp868 = [h841];
                                    for h842 in (rz827.child_mask()).iter() {
                                      rt.tick();
                                      rz827.descend_to_byte(h842);
                                      let hp869 = [h842];
                                      for h843 in (rz827.child_mask()).iter() {
                                        rt.tick();
                                        rz827.descend_to_byte(h843);
                                        let hp870 = [h843];
                                        for h844 in (rz827.child_mask()).iter() {
                                          rt.tick();
                                          rz827.descend_to_byte(h844);
                                          let hp850 = [h844];
                                          for h845 in (rz827.child_mask()).iter() {
                                            rt.tick();
                                            rz827.descend_to_byte(h845);
                                            let hp851 = [h845];
                                            for h846 in (rz827.child_mask()).iter() {
                                              rt.tick();
                                              rz827.descend_to_byte(h846);
                                              let hp852 = [h846];
                                              for h847 in (rz827.child_mask()).iter() {
                                                rt.tick();
                                                rz827.descend_to_byte(h847);
                                                let s848 = rz827.make_map();
                                                let hp853 = [h847];
                                                let s921 = f873(rt, &s848, &rz827.path()[16..20], &rz827.path()[0..20], &rz827.path()[0..16]);
                                                wz826.join_map_into(s921);
                                                rz827.ascend_byte();
                                              }
                                              rz827.ascend_byte();
                                            }
                                            rz827.ascend_byte();
                                          }
                                          rz827.ascend_byte();
                                        }
                                        rz827.ascend_byte();
                                      }
                                      rz827.ascend_byte();
                                    }
                                    rz827.ascend_byte();
                                  }
                                  rz827.ascend_byte();
                                }
                                rz827.ascend_byte();
                              }
                              rz827.ascend_byte();
                            }
                            rz827.ascend_byte();
                          }
                          rz827.ascend_byte();
                        }
                        rz827.ascend_byte();
                      }
                      rz827.ascend_byte();
                    }
                    rz827.ascend_byte();
                  }
                  rz827.ascend_byte();
                }
                rz827.ascend_byte();
              }
              rz827.ascend_byte();
            }
            rz827.ascend_byte();
          }
          rz827.ascend_byte();
        }
      }
    }
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz780 = s3.read_zipper();
        for h781 in (rz780.child_mask()).iter() {
          rt.tick();
          rz780.descend_to_byte(h781);
          let hp808 = [h781];
          for h782 in (rz780.child_mask()).iter() {
            rt.tick();
            rz780.descend_to_byte(h782);
            let hp809 = [h782];
            for h783 in (rz780.child_mask()).iter() {
              rt.tick();
              rz780.descend_to_byte(h783);
              let hp810 = [h783];
              for h784 in (rz780.child_mask()).iter() {
                rt.tick();
                rz780.descend_to_byte(h784);
                let hp811 = [h784];
                for h785 in (rz780.child_mask()).iter() {
                  rt.tick();
                  rz780.descend_to_byte(h785);
                  let hp812 = [h785];
                  for h786 in (rz780.child_mask()).iter() {
                    rt.tick();
                    rz780.descend_to_byte(h786);
                    let hp813 = [h786];
                    for h787 in (rz780.child_mask()).iter() {
                      rt.tick();
                      rz780.descend_to_byte(h787);
                      let hp814 = [h787];
                      for h788 in (rz780.child_mask()).iter() {
                        rt.tick();
                        rz780.descend_to_byte(h788);
                        let hp815 = [h788];
                        for h789 in (rz780.child_mask()).iter() {
                          rt.tick();
                          rz780.descend_to_byte(h789);
                          let hp816 = [h789];
                          for h790 in (rz780.child_mask()).iter() {
                            rt.tick();
                            rz780.descend_to_byte(h790);
                            let hp817 = [h790];
                            for h791 in (rz780.child_mask()).iter() {
                              rt.tick();
                              rz780.descend_to_byte(h791);
                              let hp818 = [h791];
                              for h792 in (rz780.child_mask()).iter() {
                                rt.tick();
                                rz780.descend_to_byte(h792);
                                let hp819 = [h792];
                                for h793 in (rz780.child_mask()).iter() {
                                  rt.tick();
                                  rz780.descend_to_byte(h793);
                                  let hp820 = [h793];
                                  for h794 in (rz780.child_mask()).iter() {
                                    rt.tick();
                                    rz780.descend_to_byte(h794);
                                    let hp821 = [h794];
                                    for h795 in (rz780.child_mask()).iter() {
                                      rt.tick();
                                      rz780.descend_to_byte(h795);
                                      let hp822 = [h795];
                                      for h796 in (rz780.child_mask()).iter() {
                                        rt.tick();
                                        rz780.descend_to_byte(h796);
                                        let hp823 = [h796];
                                        for h797 in (rz780.child_mask()).iter() {
                                          rt.tick();
                                          rz780.descend_to_byte(h797);
                                          let hp803 = [h797];
                                          for h798 in (rz780.child_mask()).iter() {
                                            rt.tick();
                                            rz780.descend_to_byte(h798);
                                            let hp804 = [h798];
                                            for h799 in (rz780.child_mask()).iter() {
                                              rt.tick();
                                              rz780.descend_to_byte(h799);
                                              let hp805 = [h799];
                                              for h800 in (rz780.child_mask()).iter() {
                                                rt.tick();
                                                rz780.descend_to_byte(h800);
                                                let s801 = rz780.make_map();
                                                let hp806 = [h800];
                                                let s1247 = f923(rt, &s801, &rz780.path()[16..20], &rz780.path()[0..16], &s825);
                                                wz2.join_map_into(s1247);
                                                rz780.ascend_byte();
                                              }
                                              rz780.ascend_byte();
                                            }
                                            rz780.ascend_byte();
                                          }
                                          rz780.ascend_byte();
                                        }
                                        rz780.ascend_byte();
                                      }
                                      rz780.ascend_byte();
                                    }
                                    rz780.ascend_byte();
                                  }
                                  rz780.ascend_byte();
                                }
                                rz780.ascend_byte();
                              }
                              rz780.ascend_byte();
                            }
                            rz780.ascend_byte();
                          }
                          rz780.ascend_byte();
                        }
                        rz780.ascend_byte();
                      }
                      rz780.ascend_byte();
                    }
                    rz780.ascend_byte();
                  }
                  rz780.ascend_byte();
                }
                rz780.ascend_byte();
              }
              rz780.ascend_byte();
            }
            rz780.ascend_byte();
          }
          rz780.ascend_byte();
        }
      }
    }
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f5afad96acafbbf66105", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
