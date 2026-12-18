// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 92b21900ce47eaabd835
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8]]));

fn f255(rt: &mut zp::Rt, q239: &zp::Space, q245: &[u8], q254: &[u8]) -> zp::Space {
    let mut s256 = zp::Space::new();
    {
      let mut wz257 = s256.write_zipper();
      {
        let mut rz258 = q239.read_zipper();
        for h259 in (rz258.child_mask()).iter() {
          rt.tick();
          rz258.descend_to_byte(h259);
          let hp278 = [h259];
          let p279 = zp::cat_path(q245, &hp278);
          for h260 in (rz258.child_mask()).iter() {
            rt.tick();
            rz258.descend_to_byte(h260);
            let hp280 = [h260];
            let p281 = zp::cat_path(&p279, &hp280);
            for h261 in (rz258.child_mask()).iter() {
              rt.tick();
              rz258.descend_to_byte(h261);
              let hp282 = [h261];
              let p283 = zp::cat_path(&p281, &hp282);
              let p284 = zp::cat_path(q254, &p283);
              for h262 in (rz258.child_mask()).iter() {
                rt.tick();
                rz258.descend_to_byte(h262);
                let hp285 = [h262];
                for h263 in (rz258.child_mask()).iter() {
                  rt.tick();
                  rz258.descend_to_byte(h263);
                  let hp286 = [h263];
                  for h264 in (rz258.child_mask()).iter() {
                    rt.tick();
                    rz258.descend_to_byte(h264);
                    let hp287 = [h264];
                    for h265 in (rz258.child_mask()).iter() {
                      rt.tick();
                      rz258.descend_to_byte(h265);
                      let hp288 = [h265];
                      for h266 in (rz258.child_mask()).iter() {
                        rt.tick();
                        rz258.descend_to_byte(h266);
                        let hp289 = [h266];
                        for h267 in (rz258.child_mask()).iter() {
                          rt.tick();
                          rz258.descend_to_byte(h267);
                          let hp290 = [h267];
                          for h268 in (rz258.child_mask()).iter() {
                            rt.tick();
                            rz258.descend_to_byte(h268);
                            let hp291 = [h268];
                            for h269 in (rz258.child_mask()).iter() {
                              rt.tick();
                              rz258.descend_to_byte(h269);
                              let hp292 = [h269];
                              let p293 = zp::cat_path(&p284, &rz258.path()[3..11]);
                              for h270 in (rz258.child_mask()).iter() {
                                rt.tick();
                                rz258.descend_to_byte(h270);
                                let hp294 = [h270];
                                for h271 in (rz258.child_mask()).iter() {
                                  rt.tick();
                                  rz258.descend_to_byte(h271);
                                  let hp295 = [h271];
                                  for h272 in (rz258.child_mask()).iter() {
                                    rt.tick();
                                    rz258.descend_to_byte(h272);
                                    let hp296 = [h272];
                                    for h273 in (rz258.child_mask()).iter() {
                                      rt.tick();
                                      rz258.descend_to_byte(h273);
                                      let hp297 = [h273];
                                      for h274 in (rz258.child_mask()).iter() {
                                        rt.tick();
                                        rz258.descend_to_byte(h274);
                                        let hp298 = [h274];
                                        for h275 in (rz258.child_mask()).iter() {
                                          rt.tick();
                                          rz258.descend_to_byte(h275);
                                          let hp299 = [h275];
                                          for h276 in (rz258.child_mask()).iter() {
                                            rt.tick();
                                            rz258.descend_to_byte(h276);
                                            let hp300 = [h276];
                                            for h277 in (rz258.child_mask()).iter() {
                                              rt.tick();
                                              let hp301 = [h277];
                                              let p302 = [h270, h271, h272, h273, h274, h275, h276, h277];
                                              let p303 = zp::cat_path(&p293, &p302);
                                              wz257.descend_to(&p303);
                                              wz257.set_val(());
                                              wz257.ascend((&p303).len());
                                            }
                                            rz258.ascend_byte();
                                          }
                                          rz258.ascend_byte();
                                        }
                                        rz258.ascend_byte();
                                      }
                                      rz258.ascend_byte();
                                    }
                                    rz258.ascend_byte();
                                  }
                                  rz258.ascend_byte();
                                }
                                rz258.ascend_byte();
                              }
                              rz258.ascend_byte();
                            }
                            rz258.ascend_byte();
                          }
                          rz258.ascend_byte();
                        }
                        rz258.ascend_byte();
                      }
                      rz258.ascend_byte();
                    }
                    rz258.ascend_byte();
                  }
                  rz258.ascend_byte();
                }
                rz258.ascend_byte();
              }
              rz258.ascend_byte();
            }
            rz258.ascend_byte();
          }
          rz258.ascend_byte();
        }
      }
    }
    s256
}

fn f199(rt: &mut zp::Rt, q173: &zp::Space, q176: &[u8], q197: &[u8], q198: &[u8]) -> zp::Space {
    let mut s200 = zp::Space::new();
    {
      let mut wz201 = s200.write_zipper();
      {
        let mut rz202 = q173.read_zipper();
        for h203 in (rz202.child_mask()).iter() {
          rt.tick();
          rz202.descend_to_byte(h203);
          let hp209 = [h203];
          let p210 = zp::cat_path(q176, &hp209);
          for h204 in (rz202.child_mask()).iter() {
            rt.tick();
            rz202.descend_to_byte(h204);
            let hp211 = [h204];
            let p212 = zp::cat_path(&p210, &hp211);
            for h205 in (rz202.child_mask()).iter() {
              rt.tick();
              rz202.descend_to_byte(h205);
              let hp213 = [h205];
              let p214 = zp::cat_path(&p212, &hp213);
              for h206 in (rz202.child_mask()).iter() {
                rt.tick();
                rz202.descend_to_byte(h206);
                let hp215 = [h206];
                let p216 = zp::cat_path(&p214, &hp215);
                for h207 in (rz202.child_mask()).iter() {
                  rt.tick();
                  rz202.descend_to_byte(h207);
                  let hp217 = [h207];
                  let p218 = zp::cat_path(&p216, &hp217);
                  for h208 in (rz202.child_mask()).iter() {
                    rt.tick();
                    rz202.descend_to_byte(h208);
                    let hp219 = [h208];
                    let p220 = zp::cat_path(&p218, &hp219);
                    let p221 = zp::cat_path(q197, &p220);
                    let p222 = zp::cat_path(q198, &p221);
                    wz201.descend_to(&p222);
                    let mut s223 = zp::Space::new();
                    {
                      let mut wz224 = s223.write_zipper();
                      for h225 in (rz202.child_mask()).iter() {
                        rt.tick();
                        rz202.descend_to_byte(h225);
                        let hp246 = [h225];
                        for h226 in (rz202.child_mask()).iter() {
                          rt.tick();
                          rz202.descend_to_byte(h226);
                          let hp247 = [h226];
                          for h227 in (rz202.child_mask()).iter() {
                            rt.tick();
                            rz202.descend_to_byte(h227);
                            let hp248 = [h227];
                            for h228 in (rz202.child_mask()).iter() {
                              rt.tick();
                              rz202.descend_to_byte(h228);
                              let hp249 = [h228];
                              for h229 in (rz202.child_mask()).iter() {
                                rt.tick();
                                rz202.descend_to_byte(h229);
                                let hp250 = [h229];
                                for h230 in (rz202.child_mask()).iter() {
                                  rt.tick();
                                  rz202.descend_to_byte(h230);
                                  let hp251 = [h230];
                                  for h231 in (rz202.child_mask()).iter() {
                                    rt.tick();
                                    rz202.descend_to_byte(h231);
                                    let hp252 = [h231];
                                    for h232 in (rz202.child_mask()).iter() {
                                      rt.tick();
                                      rz202.descend_to_byte(h232);
                                      let hp253 = [h232];
                                      for h233 in (rz202.child_mask()).iter() {
                                        rt.tick();
                                        rz202.descend_to_byte(h233);
                                        let hp240 = [h233];
                                        for h234 in (rz202.child_mask()).iter() {
                                          rt.tick();
                                          rz202.descend_to_byte(h234);
                                          let hp241 = [h234];
                                          for h235 in (rz202.child_mask()).iter() {
                                            rt.tick();
                                            rz202.descend_to_byte(h235);
                                            let hp242 = [h235];
                                            for h236 in (rz202.child_mask()).iter() {
                                              rt.tick();
                                              rz202.descend_to_byte(h236);
                                              let hp243 = [h236];
                                              for h237 in (rz202.child_mask()).iter() {
                                                rt.tick();
                                                rz202.descend_to_byte(h237);
                                                let s238 = rz202.make_map();
                                                let hp244 = [h237];
                                                let s304 = f255(rt, &s238, &rz202.path()[14..19], &rz202.path()[6..14]);
                                                wz224.join_map_into(s304);
                                                rz202.ascend_byte();
                                              }
                                              rz202.ascend_byte();
                                            }
                                            rz202.ascend_byte();
                                          }
                                          rz202.ascend_byte();
                                        }
                                        rz202.ascend_byte();
                                      }
                                      rz202.ascend_byte();
                                    }
                                    rz202.ascend_byte();
                                  }
                                  rz202.ascend_byte();
                                }
                                rz202.ascend_byte();
                              }
                              rz202.ascend_byte();
                            }
                            rz202.ascend_byte();
                          }
                          rz202.ascend_byte();
                        }
                        rz202.ascend_byte();
                      }
                    }
                    let s305 = zp::raf(&L6, &s223);
                    wz201.join_map_into(s305);
                    wz201.join_into(&rz202);
                    wz201.ascend((&p222).len());
                    rz202.ascend_byte();
                  }
                  rz202.ascend_byte();
                }
                rz202.ascend_byte();
              }
              rz202.ascend_byte();
            }
            rz202.ascend_byte();
          }
          rz202.ascend_byte();
        }
      }
    }
    s200
}

fn f149(rt: &mut zp::Rt, q121: &zp::Space, q129: &[u8], q148: &[u8]) -> zp::Space {
    let mut s150 = zp::Space::new();
    {
      let mut wz151 = s150.write_zipper();
      {
        let mut rz152 = q121.read_zipper();
        for h153 in (rz152.child_mask()).iter() {
          rt.tick();
          rz152.descend_to_byte(h153);
          let hp177 = [h153];
          let p178 = zp::cat_path(q129, &hp177);
          for h154 in (rz152.child_mask()).iter() {
            rt.tick();
            rz152.descend_to_byte(h154);
            let hp179 = [h154];
            for h155 in (rz152.child_mask()).iter() {
              rt.tick();
              rz152.descend_to_byte(h155);
              let hp180 = [h155];
              for h156 in (rz152.child_mask()).iter() {
                rt.tick();
                rz152.descend_to_byte(h156);
                let hp181 = [h156];
                for h157 in (rz152.child_mask()).iter() {
                  rt.tick();
                  rz152.descend_to_byte(h157);
                  let hp182 = [h157];
                  for h158 in (rz152.child_mask()).iter() {
                    rt.tick();
                    rz152.descend_to_byte(h158);
                    let hp183 = [h158];
                    for h159 in (rz152.child_mask()).iter() {
                      rt.tick();
                      rz152.descend_to_byte(h159);
                      let hp184 = [h159];
                      for h160 in (rz152.child_mask()).iter() {
                        rt.tick();
                        rz152.descend_to_byte(h160);
                        let hp185 = [h160];
                        for h161 in (rz152.child_mask()).iter() {
                          rt.tick();
                          rz152.descend_to_byte(h161);
                          let hp186 = [h161];
                          let p187 = zp::cat_path(&p178, &rz152.path()[1..9]);
                          for h162 in (rz152.child_mask()).iter() {
                            rt.tick();
                            rz152.descend_to_byte(h162);
                            let hp188 = [h162];
                            for h163 in (rz152.child_mask()).iter() {
                              rt.tick();
                              rz152.descend_to_byte(h163);
                              let hp189 = [h163];
                              for h164 in (rz152.child_mask()).iter() {
                                rt.tick();
                                rz152.descend_to_byte(h164);
                                let hp190 = [h164];
                                for h165 in (rz152.child_mask()).iter() {
                                  rt.tick();
                                  rz152.descend_to_byte(h165);
                                  let hp191 = [h165];
                                  for h166 in (rz152.child_mask()).iter() {
                                    rt.tick();
                                    rz152.descend_to_byte(h166);
                                    let hp192 = [h166];
                                    for h167 in (rz152.child_mask()).iter() {
                                      rt.tick();
                                      rz152.descend_to_byte(h167);
                                      let hp193 = [h167];
                                      for h168 in (rz152.child_mask()).iter() {
                                        rt.tick();
                                        rz152.descend_to_byte(h168);
                                        let hp194 = [h168];
                                        for h169 in (rz152.child_mask()).iter() {
                                          rt.tick();
                                          rz152.descend_to_byte(h169);
                                          let hp195 = [h169];
                                          let p196 = zp::cat_path(&p187, &rz152.path()[9..17]);
                                          for h170 in (rz152.child_mask()).iter() {
                                            rt.tick();
                                            rz152.descend_to_byte(h170);
                                            let hp174 = [h170];
                                            for h171 in (rz152.child_mask()).iter() {
                                              rt.tick();
                                              rz152.descend_to_byte(h171);
                                              let s172 = rz152.make_map();
                                              let hp175 = [h171];
                                              let s306 = f199(rt, &s172, &rz152.path()[17..19], &p196, q148);
                                              wz151.join_map_into(s306);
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
              rz152.ascend_byte();
            }
            rz152.ascend_byte();
          }
          rz152.ascend_byte();
        }
      }
    }
    s150
}

fn f97(rt: &mut zp::Rt, q74: &zp::Space, q79: &[u8], q96: &[u8]) -> zp::Space {
    let mut s98 = zp::Space::new();
    {
      let mut wz99 = s98.write_zipper();
      {
        let mut rz100 = q74.read_zipper();
        for h101 in (rz100.child_mask()).iter() {
          rt.tick();
          rz100.descend_to_byte(h101);
          let hp130 = [h101];
          let p131 = zp::cat_path(q79, &hp130);
          for h102 in (rz100.child_mask()).iter() {
            rt.tick();
            rz100.descend_to_byte(h102);
            let hp132 = [h102];
            let p133 = zp::cat_path(&p131, &hp132);
            for h103 in (rz100.child_mask()).iter() {
              rt.tick();
              rz100.descend_to_byte(h103);
              let hp134 = [h103];
              let p135 = zp::cat_path(&p133, &hp134);
              for h104 in (rz100.child_mask()).iter() {
                rt.tick();
                rz100.descend_to_byte(h104);
                let hp136 = [h104];
                let p137 = zp::cat_path(&p135, &hp136);
                let p138 = zp::cat_path(q96, &p137);
                for h105 in (rz100.child_mask()).iter() {
                  rt.tick();
                  rz100.descend_to_byte(h105);
                  let hp139 = [h105];
                  for h106 in (rz100.child_mask()).iter() {
                    rt.tick();
                    rz100.descend_to_byte(h106);
                    let hp140 = [h106];
                    for h107 in (rz100.child_mask()).iter() {
                      rt.tick();
                      rz100.descend_to_byte(h107);
                      let hp141 = [h107];
                      for h108 in (rz100.child_mask()).iter() {
                        rt.tick();
                        rz100.descend_to_byte(h108);
                        let hp142 = [h108];
                        for h109 in (rz100.child_mask()).iter() {
                          rt.tick();
                          rz100.descend_to_byte(h109);
                          let hp143 = [h109];
                          for h110 in (rz100.child_mask()).iter() {
                            rt.tick();
                            rz100.descend_to_byte(h110);
                            let hp144 = [h110];
                            for h111 in (rz100.child_mask()).iter() {
                              rt.tick();
                              rz100.descend_to_byte(h111);
                              let hp145 = [h111];
                              for h112 in (rz100.child_mask()).iter() {
                                rt.tick();
                                rz100.descend_to_byte(h112);
                                let hp146 = [h112];
                                let p147 = zp::cat_path(&p138, &rz100.path()[4..12]);
                                for h113 in (rz100.child_mask()).iter() {
                                  rt.tick();
                                  rz100.descend_to_byte(h113);
                                  let hp122 = [h113];
                                  for h114 in (rz100.child_mask()).iter() {
                                    rt.tick();
                                    rz100.descend_to_byte(h114);
                                    let hp123 = [h114];
                                    for h115 in (rz100.child_mask()).iter() {
                                      rt.tick();
                                      rz100.descend_to_byte(h115);
                                      let hp124 = [h115];
                                      for h116 in (rz100.child_mask()).iter() {
                                        rt.tick();
                                        rz100.descend_to_byte(h116);
                                        let hp125 = [h116];
                                        for h117 in (rz100.child_mask()).iter() {
                                          rt.tick();
                                          rz100.descend_to_byte(h117);
                                          let hp126 = [h117];
                                          for h118 in (rz100.child_mask()).iter() {
                                            rt.tick();
                                            rz100.descend_to_byte(h118);
                                            let hp127 = [h118];
                                            for h119 in (rz100.child_mask()).iter() {
                                              rt.tick();
                                              rz100.descend_to_byte(h119);
                                              let s120 = rz100.make_map();
                                              let hp128 = [h119];
                                              let s307 = f149(rt, &s120, &rz100.path()[12..19], &p147);
                                              wz99.join_map_into(s307);
                                              rz100.ascend_byte();
                                            }
                                            rz100.ascend_byte();
                                          }
                                          rz100.ascend_byte();
                                        }
                                        rz100.ascend_byte();
                                      }
                                      rz100.ascend_byte();
                                    }
                                    rz100.ascend_byte();
                                  }
                                  rz100.ascend_byte();
                                }
                                rz100.ascend_byte();
                              }
                              rz100.ascend_byte();
                            }
                            rz100.ascend_byte();
                          }
                          rz100.ascend_byte();
                        }
                        rz100.ascend_byte();
                      }
                      rz100.ascend_byte();
                    }
                    rz100.ascend_byte();
                  }
                  rz100.ascend_byte();
                }
                rz100.ascend_byte();
              }
              rz100.ascend_byte();
            }
            rz100.ascend_byte();
          }
          rz100.ascend_byte();
        }
      }
    }
    s98
}

fn f999(rt: &mut zp::Rt, q979: &zp::Space, q981: &[u8], q998: &[u8]) -> zp::Space {
    let mut s1000 = zp::Space::new();
    {
      let mut wz1001 = s1000.write_zipper();
      {
        let mut rz1002 = q979.read_zipper();
        for h1003 in (rz1002.child_mask()).iter() {
          rt.tick();
          rz1002.descend_to_byte(h1003);
          let hp1018 = [h1003];
          let p1019 = zp::cat_path(q981, &hp1018);
          for h1004 in (rz1002.child_mask()).iter() {
            rt.tick();
            rz1002.descend_to_byte(h1004);
            let hp1020 = [h1004];
            let p1021 = zp::cat_path(&p1019, &hp1020);
            for h1005 in (rz1002.child_mask()).iter() {
              rt.tick();
              rz1002.descend_to_byte(h1005);
              let hp1022 = [h1005];
              let p1023 = zp::cat_path(&p1021, &hp1022);
              for h1006 in (rz1002.child_mask()).iter() {
                rt.tick();
                rz1002.descend_to_byte(h1006);
                let hp1024 = [h1006];
                let p1025 = zp::cat_path(&p1023, &hp1024);
                for h1007 in (rz1002.child_mask()).iter() {
                  rt.tick();
                  rz1002.descend_to_byte(h1007);
                  let hp1026 = [h1007];
                  let p1027 = zp::cat_path(&p1025, &hp1026);
                  for h1008 in (rz1002.child_mask()).iter() {
                    rt.tick();
                    rz1002.descend_to_byte(h1008);
                    let hp1028 = [h1008];
                    let p1029 = zp::cat_path(&p1027, &hp1028);
                    for h1009 in (rz1002.child_mask()).iter() {
                      rt.tick();
                      rz1002.descend_to_byte(h1009);
                      let hp1030 = [h1009];
                      let p1031 = zp::cat_path(&p1029, &hp1030);
                      let p1032 = zp::cat_path(q998, &p1031);
                      for h1010 in (rz1002.child_mask()).iter() {
                        rt.tick();
                        rz1002.descend_to_byte(h1010);
                        let hp1033 = [h1010];
                        for h1011 in (rz1002.child_mask()).iter() {
                          rt.tick();
                          rz1002.descend_to_byte(h1011);
                          let hp1034 = [h1011];
                          for h1012 in (rz1002.child_mask()).iter() {
                            rt.tick();
                            rz1002.descend_to_byte(h1012);
                            let hp1035 = [h1012];
                            for h1013 in (rz1002.child_mask()).iter() {
                              rt.tick();
                              rz1002.descend_to_byte(h1013);
                              let hp1036 = [h1013];
                              for h1014 in (rz1002.child_mask()).iter() {
                                rt.tick();
                                rz1002.descend_to_byte(h1014);
                                let hp1037 = [h1014];
                                for h1015 in (rz1002.child_mask()).iter() {
                                  rt.tick();
                                  rz1002.descend_to_byte(h1015);
                                  let hp1038 = [h1015];
                                  for h1016 in (rz1002.child_mask()).iter() {
                                    rt.tick();
                                    rz1002.descend_to_byte(h1016);
                                    let hp1039 = [h1016];
                                    for h1017 in (rz1002.child_mask()).iter() {
                                      rt.tick();
                                      let hp1040 = [h1017];
                                      let p1041 = [h1010, h1011, h1012, h1013, h1014, h1015, h1016, h1017];
                                      let p1042 = zp::cat_path(&p1032, &p1041);
                                      let p1043 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01", &p1042);
                                      wz1001.descend_to(&p1043);
                                      wz1001.set_val(());
                                      wz1001.ascend((&p1043).len());
                                    }
                                    rz1002.ascend_byte();
                                  }
                                  rz1002.ascend_byte();
                                }
                                rz1002.ascend_byte();
                              }
                              rz1002.ascend_byte();
                            }
                            rz1002.ascend_byte();
                          }
                          rz1002.ascend_byte();
                        }
                        rz1002.ascend_byte();
                      }
                      rz1002.ascend_byte();
                    }
                    rz1002.ascend_byte();
                  }
                  rz1002.ascend_byte();
                }
                rz1002.ascend_byte();
              }
              rz1002.ascend_byte();
            }
            rz1002.ascend_byte();
          }
          rz1002.ascend_byte();
        }
      }
    }
    s1000
}

fn f955(rt: &mut zp::Rt, q925: &zp::Space, q932: &[u8], q953: &[u8], q954: &zp::Space) -> zp::Space {
    let mut s956 = zp::Space::new();
    {
      let mut wz957 = s956.write_zipper();
      {
        let mut rz958 = q925.read_zipper();
        for h959 in (rz958.child_mask()).iter() {
          rt.tick();
          rz958.descend_to_byte(h959);
          let hp1045 = [h959];
          let p1046 = zp::cat_path(q932, &hp1045);
          for h960 in (rz958.child_mask()).iter() {
            rt.tick();
            rz958.descend_to_byte(h960);
            for h961 in (rz958.child_mask()).iter() {
              rt.tick();
              rz958.descend_to_byte(h961);
              let hp982 = [h961];
              for h962 in (rz958.child_mask()).iter() {
                rt.tick();
                rz958.descend_to_byte(h962);
                let hp983 = [h962];
                for h963 in (rz958.child_mask()).iter() {
                  rt.tick();
                  rz958.descend_to_byte(h963);
                  let hp984 = [h963];
                  for h964 in (rz958.child_mask()).iter() {
                    rt.tick();
                    rz958.descend_to_byte(h964);
                    let hp985 = [h964];
                    for h965 in (rz958.child_mask()).iter() {
                      rt.tick();
                      rz958.descend_to_byte(h965);
                      let hp986 = [h965];
                      for h966 in (rz958.child_mask()).iter() {
                        rt.tick();
                        rz958.descend_to_byte(h966);
                        let hp987 = [h966];
                        for h967 in (rz958.child_mask()).iter() {
                          rt.tick();
                          rz958.descend_to_byte(h967);
                          let hp988 = [h967];
                          for h968 in (rz958.child_mask()).iter() {
                            rt.tick();
                            rz958.descend_to_byte(h968);
                            let hp989 = [h968];
                            for h969 in (rz958.child_mask()).iter() {
                              rt.tick();
                              rz958.descend_to_byte(h969);
                              let hp990 = [h969];
                              for h970 in (rz958.child_mask()).iter() {
                                rt.tick();
                                rz958.descend_to_byte(h970);
                                let hp991 = [h970];
                                for h971 in (rz958.child_mask()).iter() {
                                  rt.tick();
                                  rz958.descend_to_byte(h971);
                                  let hp992 = [h971];
                                  for h972 in (rz958.child_mask()).iter() {
                                    rt.tick();
                                    rz958.descend_to_byte(h972);
                                    let hp993 = [h972];
                                    for h973 in (rz958.child_mask()).iter() {
                                      rt.tick();
                                      rz958.descend_to_byte(h973);
                                      let hp994 = [h973];
                                      for h974 in (rz958.child_mask()).iter() {
                                        rt.tick();
                                        rz958.descend_to_byte(h974);
                                        let hp995 = [h974];
                                        for h975 in (rz958.child_mask()).iter() {
                                          rt.tick();
                                          rz958.descend_to_byte(h975);
                                          let hp996 = [h975];
                                          for h976 in (rz958.child_mask()).iter() {
                                            rt.tick();
                                            rz958.descend_to_byte(h976);
                                            let hp997 = [h976];
                                            for h977 in (rz958.child_mask()).iter() {
                                              rt.tick();
                                              rz958.descend_to_byte(h977);
                                              let s978 = rz958.make_map();
                                              let hp980 = [h977];
                                              let s1044 = f999(rt, &s978, &hp980, &rz958.path()[2..18]);
                                              wz957.join_map_into(s1044);
                                              rz958.ascend_byte();
                                            }
                                            rz958.ascend_byte();
                                          }
                                          rz958.ascend_byte();
                                        }
                                        rz958.ascend_byte();
                                      }
                                      rz958.ascend_byte();
                                    }
                                    rz958.ascend_byte();
                                  }
                                  rz958.ascend_byte();
                                }
                                rz958.ascend_byte();
                              }
                              rz958.ascend_byte();
                            }
                            rz958.ascend_byte();
                          }
                          rz958.ascend_byte();
                        }
                        rz958.ascend_byte();
                      }
                      rz958.ascend_byte();
                    }
                    rz958.ascend_byte();
                  }
                  rz958.ascend_byte();
                }
                rz958.ascend_byte();
              }
              rz958.ascend_byte();
            }
            let hp1047 = [h960];
            if !(rz958.child_mask()).is_empty_mask() {
              let p1048 = zp::cat_path(&p1046, &hp1047);
              let p1049 = zp::cat_path(q953, &p1048);
              let p1050 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00", &p1049);
              wz957.descend_to(&p1050);
              wz957.set_val(());
              wz957.ascend((&p1050).len());
              wz957.join_map_into(q954.clone());
            }
            rz958.ascend_byte();
          }
          rz958.ascend_byte();
        }
      }
    }
    s956
}

fn f901(rt: &mut zp::Rt, q874: &zp::Space, q878: &[u8], q887: &[u8], q900: &zp::Space) -> zp::Space {
    let mut s902 = zp::Space::new();
    {
      let mut wz903 = s902.write_zipper();
      {
        let mut rz904 = q874.read_zipper();
        for h905 in (rz904.child_mask()).iter() {
          rt.tick();
          rz904.descend_to_byte(h905);
          let hp933 = [h905];
          let p934 = zp::cat_path(q878, &hp933);
          for h906 in (rz904.child_mask()).iter() {
            rt.tick();
            rz904.descend_to_byte(h906);
            let hp935 = [h906];
            let p936 = zp::cat_path(&p934, &hp935);
            for h907 in (rz904.child_mask()).iter() {
              rt.tick();
              rz904.descend_to_byte(h907);
              let hp937 = [h907];
              let p938 = zp::cat_path(&p936, &hp937);
              for h908 in (rz904.child_mask()).iter() {
                rt.tick();
                rz904.descend_to_byte(h908);
                let hp939 = [h908];
                let p940 = zp::cat_path(&p938, &hp939);
                for h909 in (rz904.child_mask()).iter() {
                  rt.tick();
                  rz904.descend_to_byte(h909);
                  let hp941 = [h909];
                  let p942 = zp::cat_path(&p940, &hp941);
                  let p943 = zp::cat_path(q887, &p942);
                  for h910 in (rz904.child_mask()).iter() {
                    rt.tick();
                    rz904.descend_to_byte(h910);
                    let hp944 = [h910];
                    for h911 in (rz904.child_mask()).iter() {
                      rt.tick();
                      rz904.descend_to_byte(h911);
                      let hp945 = [h911];
                      for h912 in (rz904.child_mask()).iter() {
                        rt.tick();
                        rz904.descend_to_byte(h912);
                        let hp946 = [h912];
                        for h913 in (rz904.child_mask()).iter() {
                          rt.tick();
                          rz904.descend_to_byte(h913);
                          let hp947 = [h913];
                          for h914 in (rz904.child_mask()).iter() {
                            rt.tick();
                            rz904.descend_to_byte(h914);
                            let hp948 = [h914];
                            for h915 in (rz904.child_mask()).iter() {
                              rt.tick();
                              rz904.descend_to_byte(h915);
                              let hp949 = [h915];
                              for h916 in (rz904.child_mask()).iter() {
                                rt.tick();
                                rz904.descend_to_byte(h916);
                                let hp950 = [h916];
                                for h917 in (rz904.child_mask()).iter() {
                                  rt.tick();
                                  rz904.descend_to_byte(h917);
                                  let hp951 = [h917];
                                  let p952 = zp::cat_path(&p943, &rz904.path()[5..13]);
                                  for h918 in (rz904.child_mask()).iter() {
                                    rt.tick();
                                    rz904.descend_to_byte(h918);
                                    let hp926 = [h918];
                                    for h919 in (rz904.child_mask()).iter() {
                                      rt.tick();
                                      rz904.descend_to_byte(h919);
                                      let hp927 = [h919];
                                      for h920 in (rz904.child_mask()).iter() {
                                        rt.tick();
                                        rz904.descend_to_byte(h920);
                                        let hp928 = [h920];
                                        for h921 in (rz904.child_mask()).iter() {
                                          rt.tick();
                                          rz904.descend_to_byte(h921);
                                          let hp929 = [h921];
                                          for h922 in (rz904.child_mask()).iter() {
                                            rt.tick();
                                            rz904.descend_to_byte(h922);
                                            let hp930 = [h922];
                                            for h923 in (rz904.child_mask()).iter() {
                                              rt.tick();
                                              rz904.descend_to_byte(h923);
                                              let s924 = rz904.make_map();
                                              let hp931 = [h923];
                                              let s1051 = f955(rt, &s924, &rz904.path()[13..19], &p952, q900);
                                              wz903.join_map_into(s1051);
                                              rz904.ascend_byte();
                                            }
                                            rz904.ascend_byte();
                                          }
                                          rz904.ascend_byte();
                                        }
                                        rz904.ascend_byte();
                                      }
                                      rz904.ascend_byte();
                                    }
                                    rz904.ascend_byte();
                                  }
                                  rz904.ascend_byte();
                                }
                                rz904.ascend_byte();
                              }
                              rz904.ascend_byte();
                            }
                            rz904.ascend_byte();
                          }
                          rz904.ascend_byte();
                        }
                        rz904.ascend_byte();
                      }
                      rz904.ascend_byte();
                    }
                    rz904.ascend_byte();
                  }
                  rz904.ascend_byte();
                }
                rz904.ascend_byte();
              }
              rz904.ascend_byte();
            }
            rz904.ascend_byte();
          }
          rz904.ascend_byte();
        }
      }
    }
    s902
}

fn f850(rt: &mut zp::Rt, q824: &zp::Space, q849: &[u8]) -> zp::Space {
    let mut s851 = zp::Space::new();
    {
      let mut wz852 = s851.write_zipper();
      {
        let mut rz853 = q824.read_zipper();
        for h854 in (rz853.child_mask()).iter() {
          rt.tick();
          rz853.descend_to_byte(h854);
          let hp890 = [h854];
          for h855 in (rz853.child_mask()).iter() {
            rt.tick();
            rz853.descend_to_byte(h855);
            let hp891 = [h855];
            for h856 in (rz853.child_mask()).iter() {
              rt.tick();
              rz853.descend_to_byte(h856);
              let hp892 = [h856];
              for h857 in (rz853.child_mask()).iter() {
                rt.tick();
                rz853.descend_to_byte(h857);
                let hp893 = [h857];
                for h858 in (rz853.child_mask()).iter() {
                  rt.tick();
                  rz853.descend_to_byte(h858);
                  let hp894 = [h858];
                  for h859 in (rz853.child_mask()).iter() {
                    rt.tick();
                    rz853.descend_to_byte(h859);
                    let hp895 = [h859];
                    for h860 in (rz853.child_mask()).iter() {
                      rt.tick();
                      rz853.descend_to_byte(h860);
                      let hp896 = [h860];
                      for h861 in (rz853.child_mask()).iter() {
                        rt.tick();
                        rz853.descend_to_byte(h861);
                        let hp897 = [h861];
                        let p898 = zp::cat_path(q849, &rz853.path()[0..8]);
                        let p899 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01", &p898);
                        let mut s888 = zp::Space::new();
                        {
                          let mut wz889 = s888.write_zipper();
                          wz889.descend_to(&p899);
                          wz889.set_val(());
                          wz889.ascend((&p899).len());
                          wz889.join_map_into(L7.clone());
                        }
                        for h862 in (rz853.child_mask()).iter() {
                          rt.tick();
                          rz853.descend_to_byte(h862);
                          let hp879 = [h862];
                          for h863 in (rz853.child_mask()).iter() {
                            rt.tick();
                            rz853.descend_to_byte(h863);
                            let hp880 = [h863];
                            for h864 in (rz853.child_mask()).iter() {
                              rt.tick();
                              rz853.descend_to_byte(h864);
                              let hp881 = [h864];
                              for h865 in (rz853.child_mask()).iter() {
                                rt.tick();
                                rz853.descend_to_byte(h865);
                                let hp882 = [h865];
                                for h866 in (rz853.child_mask()).iter() {
                                  rt.tick();
                                  rz853.descend_to_byte(h866);
                                  let hp883 = [h866];
                                  for h867 in (rz853.child_mask()).iter() {
                                    rt.tick();
                                    rz853.descend_to_byte(h867);
                                    let hp884 = [h867];
                                    for h868 in (rz853.child_mask()).iter() {
                                      rt.tick();
                                      rz853.descend_to_byte(h868);
                                      let hp885 = [h868];
                                      for h869 in (rz853.child_mask()).iter() {
                                        rt.tick();
                                        rz853.descend_to_byte(h869);
                                        let hp886 = [h869];
                                        for h870 in (rz853.child_mask()).iter() {
                                          rt.tick();
                                          rz853.descend_to_byte(h870);
                                          let hp875 = [h870];
                                          for h871 in (rz853.child_mask()).iter() {
                                            rt.tick();
                                            rz853.descend_to_byte(h871);
                                            let hp876 = [h871];
                                            for h872 in (rz853.child_mask()).iter() {
                                              rt.tick();
                                              rz853.descend_to_byte(h872);
                                              let s873 = rz853.make_map();
                                              let hp877 = [h872];
                                              let s1052 = f901(rt, &s873, &rz853.path()[16..19], &rz853.path()[8..16], &s888);
                                              wz852.join_map_into(s1052);
                                              rz853.ascend_byte();
                                            }
                                            rz853.ascend_byte();
                                          }
                                          rz853.ascend_byte();
                                        }
                                        rz853.ascend_byte();
                                      }
                                      rz853.ascend_byte();
                                    }
                                    rz853.ascend_byte();
                                  }
                                  rz853.ascend_byte();
                                }
                                rz853.ascend_byte();
                              }
                              rz853.ascend_byte();
                            }
                            rz853.ascend_byte();
                          }
                          rz853.ascend_byte();
                        }
                        rz853.ascend_byte();
                      }
                      rz853.ascend_byte();
                    }
                    rz853.ascend_byte();
                  }
                  rz853.ascend_byte();
                }
                rz853.ascend_byte();
              }
              rz853.ascend_byte();
            }
            rz853.ascend_byte();
          }
          rz853.ascend_byte();
        }
      }
    }
    s851
}

fn f800(rt: &mut zp::Rt, q793: &zp::Space, q799: &[u8]) -> zp::Space {
    let mut s801 = zp::Space::new();
    {
      let mut wz802 = s801.write_zipper();
      {
        let mut rz803 = q793.read_zipper();
        for h804 in (rz803.child_mask()).iter() {
          rt.tick();
          rz803.descend_to_byte(h804);
          let hp825 = [h804];
          let p826 = zp::cat_path(q799, &hp825);
          for h805 in (rz803.child_mask()).iter() {
            rt.tick();
            rz803.descend_to_byte(h805);
            let hp827 = [h805];
            let p828 = zp::cat_path(&p826, &hp827);
            for h806 in (rz803.child_mask()).iter() {
              rt.tick();
              rz803.descend_to_byte(h806);
              let hp829 = [h806];
              let p830 = zp::cat_path(&p828, &hp829);
              for h807 in (rz803.child_mask()).iter() {
                rt.tick();
                rz803.descend_to_byte(h807);
                let hp831 = [h807];
                for h808 in (rz803.child_mask()).iter() {
                  rt.tick();
                  rz803.descend_to_byte(h808);
                  let hp832 = [h808];
                  for h809 in (rz803.child_mask()).iter() {
                    rt.tick();
                    rz803.descend_to_byte(h809);
                    let hp833 = [h809];
                    for h810 in (rz803.child_mask()).iter() {
                      rt.tick();
                      rz803.descend_to_byte(h810);
                      let hp834 = [h810];
                      for h811 in (rz803.child_mask()).iter() {
                        rt.tick();
                        rz803.descend_to_byte(h811);
                        let hp835 = [h811];
                        for h812 in (rz803.child_mask()).iter() {
                          rt.tick();
                          rz803.descend_to_byte(h812);
                          let hp836 = [h812];
                          for h813 in (rz803.child_mask()).iter() {
                            rt.tick();
                            rz803.descend_to_byte(h813);
                            let hp837 = [h813];
                            for h814 in (rz803.child_mask()).iter() {
                              rt.tick();
                              rz803.descend_to_byte(h814);
                              let hp838 = [h814];
                              let p839 = zp::cat_path(&p830, &rz803.path()[3..11]);
                              for h815 in (rz803.child_mask()).iter() {
                                rt.tick();
                                rz803.descend_to_byte(h815);
                                let hp840 = [h815];
                                for h816 in (rz803.child_mask()).iter() {
                                  rt.tick();
                                  rz803.descend_to_byte(h816);
                                  let hp841 = [h816];
                                  for h817 in (rz803.child_mask()).iter() {
                                    rt.tick();
                                    rz803.descend_to_byte(h817);
                                    let hp842 = [h817];
                                    for h818 in (rz803.child_mask()).iter() {
                                      rt.tick();
                                      rz803.descend_to_byte(h818);
                                      let hp843 = [h818];
                                      for h819 in (rz803.child_mask()).iter() {
                                        rt.tick();
                                        rz803.descend_to_byte(h819);
                                        let hp844 = [h819];
                                        for h820 in (rz803.child_mask()).iter() {
                                          rt.tick();
                                          rz803.descend_to_byte(h820);
                                          let hp845 = [h820];
                                          for h821 in (rz803.child_mask()).iter() {
                                            rt.tick();
                                            rz803.descend_to_byte(h821);
                                            let hp846 = [h821];
                                            for h822 in (rz803.child_mask()).iter() {
                                              rt.tick();
                                              rz803.descend_to_byte(h822);
                                              let s823 = rz803.make_map();
                                              let hp847 = [h822];
                                              let p848 = zp::cat_path(&p839, &rz803.path()[11..19]);
                                              let s1053 = f850(rt, &s823, &p848);
                                              wz802.join_map_into(s1053);
                                              rz803.ascend_byte();
                                            }
                                            rz803.ascend_byte();
                                          }
                                          rz803.ascend_byte();
                                        }
                                        rz803.ascend_byte();
                                      }
                                      rz803.ascend_byte();
                                    }
                                    rz803.ascend_byte();
                                  }
                                  rz803.ascend_byte();
                                }
                                rz803.ascend_byte();
                              }
                              rz803.ascend_byte();
                            }
                            rz803.ascend_byte();
                          }
                          rz803.ascend_byte();
                        }
                        rz803.ascend_byte();
                      }
                      rz803.ascend_byte();
                    }
                    rz803.ascend_byte();
                  }
                  rz803.ascend_byte();
                }
                rz803.ascend_byte();
              }
              rz803.ascend_byte();
            }
            rz803.ascend_byte();
          }
          rz803.ascend_byte();
        }
      }
    }
    s801
}

fn f1271(rt: &mut zp::Rt, q1251: &zp::Space, q1253: &[u8], q1270: &[u8]) -> zp::Space {
    let mut s1272 = zp::Space::new();
    {
      let mut wz1273 = s1272.write_zipper();
      {
        let mut rz1274 = q1251.read_zipper();
        for h1275 in (rz1274.child_mask()).iter() {
          rt.tick();
          rz1274.descend_to_byte(h1275);
          let hp1290 = [h1275];
          let p1291 = zp::cat_path(q1253, &hp1290);
          for h1276 in (rz1274.child_mask()).iter() {
            rt.tick();
            rz1274.descend_to_byte(h1276);
            let hp1292 = [h1276];
            let p1293 = zp::cat_path(&p1291, &hp1292);
            for h1277 in (rz1274.child_mask()).iter() {
              rt.tick();
              rz1274.descend_to_byte(h1277);
              let hp1294 = [h1277];
              let p1295 = zp::cat_path(&p1293, &hp1294);
              for h1278 in (rz1274.child_mask()).iter() {
                rt.tick();
                rz1274.descend_to_byte(h1278);
                let hp1296 = [h1278];
                let p1297 = zp::cat_path(&p1295, &hp1296);
                for h1279 in (rz1274.child_mask()).iter() {
                  rt.tick();
                  rz1274.descend_to_byte(h1279);
                  let hp1298 = [h1279];
                  let p1299 = zp::cat_path(&p1297, &hp1298);
                  for h1280 in (rz1274.child_mask()).iter() {
                    rt.tick();
                    rz1274.descend_to_byte(h1280);
                    let hp1300 = [h1280];
                    let p1301 = zp::cat_path(&p1299, &hp1300);
                    for h1281 in (rz1274.child_mask()).iter() {
                      rt.tick();
                      rz1274.descend_to_byte(h1281);
                      let hp1302 = [h1281];
                      let p1303 = zp::cat_path(&p1301, &hp1302);
                      let p1304 = zp::cat_path(q1270, &p1303);
                      for h1282 in (rz1274.child_mask()).iter() {
                        rt.tick();
                        rz1274.descend_to_byte(h1282);
                        let hp1305 = [h1282];
                        for h1283 in (rz1274.child_mask()).iter() {
                          rt.tick();
                          rz1274.descend_to_byte(h1283);
                          let hp1306 = [h1283];
                          for h1284 in (rz1274.child_mask()).iter() {
                            rt.tick();
                            rz1274.descend_to_byte(h1284);
                            let hp1307 = [h1284];
                            for h1285 in (rz1274.child_mask()).iter() {
                              rt.tick();
                              rz1274.descend_to_byte(h1285);
                              let hp1308 = [h1285];
                              for h1286 in (rz1274.child_mask()).iter() {
                                rt.tick();
                                rz1274.descend_to_byte(h1286);
                                let hp1309 = [h1286];
                                for h1287 in (rz1274.child_mask()).iter() {
                                  rt.tick();
                                  rz1274.descend_to_byte(h1287);
                                  let hp1310 = [h1287];
                                  for h1288 in (rz1274.child_mask()).iter() {
                                    rt.tick();
                                    rz1274.descend_to_byte(h1288);
                                    let hp1311 = [h1288];
                                    for h1289 in (rz1274.child_mask()).iter() {
                                      rt.tick();
                                      let hp1312 = [h1289];
                                      let p1313 = [h1282, h1283, h1284, h1285, h1286, h1287, h1288, h1289];
                                      let p1314 = zp::cat_path(&p1304, &p1313);
                                      let p1315 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01", &p1314);
                                      wz1273.descend_to(&p1315);
                                      wz1273.set_val(());
                                      wz1273.ascend((&p1315).len());
                                    }
                                    rz1274.ascend_byte();
                                  }
                                  rz1274.ascend_byte();
                                }
                                rz1274.ascend_byte();
                              }
                              rz1274.ascend_byte();
                            }
                            rz1274.ascend_byte();
                          }
                          rz1274.ascend_byte();
                        }
                        rz1274.ascend_byte();
                      }
                      rz1274.ascend_byte();
                    }
                    rz1274.ascend_byte();
                  }
                  rz1274.ascend_byte();
                }
                rz1274.ascend_byte();
              }
              rz1274.ascend_byte();
            }
            rz1274.ascend_byte();
          }
          rz1274.ascend_byte();
        }
      }
    }
    s1272
}

fn f1227(rt: &mut zp::Rt, q1197: &zp::Space, q1204: &[u8], q1225: &[u8], q1226: &zp::Space) -> zp::Space {
    let mut s1228 = zp::Space::new();
    {
      let mut wz1229 = s1228.write_zipper();
      {
        let mut rz1230 = q1197.read_zipper();
        for h1231 in (rz1230.child_mask()).iter() {
          rt.tick();
          rz1230.descend_to_byte(h1231);
          let hp1317 = [h1231];
          let p1318 = zp::cat_path(q1204, &hp1317);
          for h1232 in (rz1230.child_mask()).iter() {
            rt.tick();
            rz1230.descend_to_byte(h1232);
            for h1233 in (rz1230.child_mask()).iter() {
              rt.tick();
              rz1230.descend_to_byte(h1233);
              let hp1254 = [h1233];
              for h1234 in (rz1230.child_mask()).iter() {
                rt.tick();
                rz1230.descend_to_byte(h1234);
                let hp1255 = [h1234];
                for h1235 in (rz1230.child_mask()).iter() {
                  rt.tick();
                  rz1230.descend_to_byte(h1235);
                  let hp1256 = [h1235];
                  for h1236 in (rz1230.child_mask()).iter() {
                    rt.tick();
                    rz1230.descend_to_byte(h1236);
                    let hp1257 = [h1236];
                    for h1237 in (rz1230.child_mask()).iter() {
                      rt.tick();
                      rz1230.descend_to_byte(h1237);
                      let hp1258 = [h1237];
                      for h1238 in (rz1230.child_mask()).iter() {
                        rt.tick();
                        rz1230.descend_to_byte(h1238);
                        let hp1259 = [h1238];
                        for h1239 in (rz1230.child_mask()).iter() {
                          rt.tick();
                          rz1230.descend_to_byte(h1239);
                          let hp1260 = [h1239];
                          for h1240 in (rz1230.child_mask()).iter() {
                            rt.tick();
                            rz1230.descend_to_byte(h1240);
                            let hp1261 = [h1240];
                            for h1241 in (rz1230.child_mask()).iter() {
                              rt.tick();
                              rz1230.descend_to_byte(h1241);
                              let hp1262 = [h1241];
                              for h1242 in (rz1230.child_mask()).iter() {
                                rt.tick();
                                rz1230.descend_to_byte(h1242);
                                let hp1263 = [h1242];
                                for h1243 in (rz1230.child_mask()).iter() {
                                  rt.tick();
                                  rz1230.descend_to_byte(h1243);
                                  let hp1264 = [h1243];
                                  for h1244 in (rz1230.child_mask()).iter() {
                                    rt.tick();
                                    rz1230.descend_to_byte(h1244);
                                    let hp1265 = [h1244];
                                    for h1245 in (rz1230.child_mask()).iter() {
                                      rt.tick();
                                      rz1230.descend_to_byte(h1245);
                                      let hp1266 = [h1245];
                                      for h1246 in (rz1230.child_mask()).iter() {
                                        rt.tick();
                                        rz1230.descend_to_byte(h1246);
                                        let hp1267 = [h1246];
                                        for h1247 in (rz1230.child_mask()).iter() {
                                          rt.tick();
                                          rz1230.descend_to_byte(h1247);
                                          let hp1268 = [h1247];
                                          for h1248 in (rz1230.child_mask()).iter() {
                                            rt.tick();
                                            rz1230.descend_to_byte(h1248);
                                            let hp1269 = [h1248];
                                            for h1249 in (rz1230.child_mask()).iter() {
                                              rt.tick();
                                              rz1230.descend_to_byte(h1249);
                                              let s1250 = rz1230.make_map();
                                              let hp1252 = [h1249];
                                              let s1316 = f1271(rt, &s1250, &hp1252, &rz1230.path()[2..18]);
                                              wz1229.join_map_into(s1316);
                                              rz1230.ascend_byte();
                                            }
                                            rz1230.ascend_byte();
                                          }
                                          rz1230.ascend_byte();
                                        }
                                        rz1230.ascend_byte();
                                      }
                                      rz1230.ascend_byte();
                                    }
                                    rz1230.ascend_byte();
                                  }
                                  rz1230.ascend_byte();
                                }
                                rz1230.ascend_byte();
                              }
                              rz1230.ascend_byte();
                            }
                            rz1230.ascend_byte();
                          }
                          rz1230.ascend_byte();
                        }
                        rz1230.ascend_byte();
                      }
                      rz1230.ascend_byte();
                    }
                    rz1230.ascend_byte();
                  }
                  rz1230.ascend_byte();
                }
                rz1230.ascend_byte();
              }
              rz1230.ascend_byte();
            }
            let hp1319 = [h1232];
            if !(rz1230.child_mask()).is_empty_mask() {
              let p1320 = zp::cat_path(&p1318, &hp1319);
              let p1321 = zp::cat_path(q1225, &p1320);
              let p1322 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00", &p1321);
              wz1229.descend_to(&p1322);
              wz1229.set_val(());
              wz1229.ascend((&p1322).len());
              wz1229.join_map_into(q1226.clone());
            }
            rz1230.ascend_byte();
          }
          rz1230.ascend_byte();
        }
      }
    }
    s1228
}

fn f1173(rt: &mut zp::Rt, q1146: &zp::Space, q1150: &[u8], q1159: &[u8], q1172: &zp::Space) -> zp::Space {
    let mut s1174 = zp::Space::new();
    {
      let mut wz1175 = s1174.write_zipper();
      {
        let mut rz1176 = q1146.read_zipper();
        for h1177 in (rz1176.child_mask()).iter() {
          rt.tick();
          rz1176.descend_to_byte(h1177);
          let hp1205 = [h1177];
          let p1206 = zp::cat_path(q1150, &hp1205);
          for h1178 in (rz1176.child_mask()).iter() {
            rt.tick();
            rz1176.descend_to_byte(h1178);
            let hp1207 = [h1178];
            let p1208 = zp::cat_path(&p1206, &hp1207);
            for h1179 in (rz1176.child_mask()).iter() {
              rt.tick();
              rz1176.descend_to_byte(h1179);
              let hp1209 = [h1179];
              let p1210 = zp::cat_path(&p1208, &hp1209);
              for h1180 in (rz1176.child_mask()).iter() {
                rt.tick();
                rz1176.descend_to_byte(h1180);
                let hp1211 = [h1180];
                let p1212 = zp::cat_path(&p1210, &hp1211);
                for h1181 in (rz1176.child_mask()).iter() {
                  rt.tick();
                  rz1176.descend_to_byte(h1181);
                  let hp1213 = [h1181];
                  let p1214 = zp::cat_path(&p1212, &hp1213);
                  let p1215 = zp::cat_path(q1159, &p1214);
                  for h1182 in (rz1176.child_mask()).iter() {
                    rt.tick();
                    rz1176.descend_to_byte(h1182);
                    let hp1216 = [h1182];
                    for h1183 in (rz1176.child_mask()).iter() {
                      rt.tick();
                      rz1176.descend_to_byte(h1183);
                      let hp1217 = [h1183];
                      for h1184 in (rz1176.child_mask()).iter() {
                        rt.tick();
                        rz1176.descend_to_byte(h1184);
                        let hp1218 = [h1184];
                        for h1185 in (rz1176.child_mask()).iter() {
                          rt.tick();
                          rz1176.descend_to_byte(h1185);
                          let hp1219 = [h1185];
                          for h1186 in (rz1176.child_mask()).iter() {
                            rt.tick();
                            rz1176.descend_to_byte(h1186);
                            let hp1220 = [h1186];
                            for h1187 in (rz1176.child_mask()).iter() {
                              rt.tick();
                              rz1176.descend_to_byte(h1187);
                              let hp1221 = [h1187];
                              for h1188 in (rz1176.child_mask()).iter() {
                                rt.tick();
                                rz1176.descend_to_byte(h1188);
                                let hp1222 = [h1188];
                                for h1189 in (rz1176.child_mask()).iter() {
                                  rt.tick();
                                  rz1176.descend_to_byte(h1189);
                                  let hp1223 = [h1189];
                                  let p1224 = zp::cat_path(&p1215, &rz1176.path()[5..13]);
                                  for h1190 in (rz1176.child_mask()).iter() {
                                    rt.tick();
                                    rz1176.descend_to_byte(h1190);
                                    let hp1198 = [h1190];
                                    for h1191 in (rz1176.child_mask()).iter() {
                                      rt.tick();
                                      rz1176.descend_to_byte(h1191);
                                      let hp1199 = [h1191];
                                      for h1192 in (rz1176.child_mask()).iter() {
                                        rt.tick();
                                        rz1176.descend_to_byte(h1192);
                                        let hp1200 = [h1192];
                                        for h1193 in (rz1176.child_mask()).iter() {
                                          rt.tick();
                                          rz1176.descend_to_byte(h1193);
                                          let hp1201 = [h1193];
                                          for h1194 in (rz1176.child_mask()).iter() {
                                            rt.tick();
                                            rz1176.descend_to_byte(h1194);
                                            let hp1202 = [h1194];
                                            for h1195 in (rz1176.child_mask()).iter() {
                                              rt.tick();
                                              rz1176.descend_to_byte(h1195);
                                              let s1196 = rz1176.make_map();
                                              let hp1203 = [h1195];
                                              let s1323 = f1227(rt, &s1196, &rz1176.path()[13..19], &p1224, q1172);
                                              wz1175.join_map_into(s1323);
                                              rz1176.ascend_byte();
                                            }
                                            rz1176.ascend_byte();
                                          }
                                          rz1176.ascend_byte();
                                        }
                                        rz1176.ascend_byte();
                                      }
                                      rz1176.ascend_byte();
                                    }
                                    rz1176.ascend_byte();
                                  }
                                  rz1176.ascend_byte();
                                }
                                rz1176.ascend_byte();
                              }
                              rz1176.ascend_byte();
                            }
                            rz1176.ascend_byte();
                          }
                          rz1176.ascend_byte();
                        }
                        rz1176.ascend_byte();
                      }
                      rz1176.ascend_byte();
                    }
                    rz1176.ascend_byte();
                  }
                  rz1176.ascend_byte();
                }
                rz1176.ascend_byte();
              }
              rz1176.ascend_byte();
            }
            rz1176.ascend_byte();
          }
          rz1176.ascend_byte();
        }
      }
    }
    s1174
}

fn f1122(rt: &mut zp::Rt, q1096: &zp::Space, q1121: &[u8]) -> zp::Space {
    let mut s1123 = zp::Space::new();
    {
      let mut wz1124 = s1123.write_zipper();
      {
        let mut rz1125 = q1096.read_zipper();
        for h1126 in (rz1125.child_mask()).iter() {
          rt.tick();
          rz1125.descend_to_byte(h1126);
          let hp1162 = [h1126];
          for h1127 in (rz1125.child_mask()).iter() {
            rt.tick();
            rz1125.descend_to_byte(h1127);
            let hp1163 = [h1127];
            for h1128 in (rz1125.child_mask()).iter() {
              rt.tick();
              rz1125.descend_to_byte(h1128);
              let hp1164 = [h1128];
              for h1129 in (rz1125.child_mask()).iter() {
                rt.tick();
                rz1125.descend_to_byte(h1129);
                let hp1165 = [h1129];
                for h1130 in (rz1125.child_mask()).iter() {
                  rt.tick();
                  rz1125.descend_to_byte(h1130);
                  let hp1166 = [h1130];
                  for h1131 in (rz1125.child_mask()).iter() {
                    rt.tick();
                    rz1125.descend_to_byte(h1131);
                    let hp1167 = [h1131];
                    for h1132 in (rz1125.child_mask()).iter() {
                      rt.tick();
                      rz1125.descend_to_byte(h1132);
                      let hp1168 = [h1132];
                      for h1133 in (rz1125.child_mask()).iter() {
                        rt.tick();
                        rz1125.descend_to_byte(h1133);
                        let hp1169 = [h1133];
                        let p1170 = zp::cat_path(q1121, &rz1125.path()[0..8]);
                        let p1171 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00", &p1170);
                        let mut s1160 = zp::Space::new();
                        {
                          let mut wz1161 = s1160.write_zipper();
                          wz1161.descend_to(&p1171);
                          wz1161.set_val(());
                          wz1161.ascend((&p1171).len());
                          wz1161.join_map_into(L8.clone());
                        }
                        for h1134 in (rz1125.child_mask()).iter() {
                          rt.tick();
                          rz1125.descend_to_byte(h1134);
                          let hp1151 = [h1134];
                          for h1135 in (rz1125.child_mask()).iter() {
                            rt.tick();
                            rz1125.descend_to_byte(h1135);
                            let hp1152 = [h1135];
                            for h1136 in (rz1125.child_mask()).iter() {
                              rt.tick();
                              rz1125.descend_to_byte(h1136);
                              let hp1153 = [h1136];
                              for h1137 in (rz1125.child_mask()).iter() {
                                rt.tick();
                                rz1125.descend_to_byte(h1137);
                                let hp1154 = [h1137];
                                for h1138 in (rz1125.child_mask()).iter() {
                                  rt.tick();
                                  rz1125.descend_to_byte(h1138);
                                  let hp1155 = [h1138];
                                  for h1139 in (rz1125.child_mask()).iter() {
                                    rt.tick();
                                    rz1125.descend_to_byte(h1139);
                                    let hp1156 = [h1139];
                                    for h1140 in (rz1125.child_mask()).iter() {
                                      rt.tick();
                                      rz1125.descend_to_byte(h1140);
                                      let hp1157 = [h1140];
                                      for h1141 in (rz1125.child_mask()).iter() {
                                        rt.tick();
                                        rz1125.descend_to_byte(h1141);
                                        let hp1158 = [h1141];
                                        for h1142 in (rz1125.child_mask()).iter() {
                                          rt.tick();
                                          rz1125.descend_to_byte(h1142);
                                          let hp1147 = [h1142];
                                          for h1143 in (rz1125.child_mask()).iter() {
                                            rt.tick();
                                            rz1125.descend_to_byte(h1143);
                                            let hp1148 = [h1143];
                                            for h1144 in (rz1125.child_mask()).iter() {
                                              rt.tick();
                                              rz1125.descend_to_byte(h1144);
                                              let s1145 = rz1125.make_map();
                                              let hp1149 = [h1144];
                                              let s1324 = f1173(rt, &s1145, &rz1125.path()[16..19], &rz1125.path()[8..16], &s1160);
                                              wz1124.join_map_into(s1324);
                                              rz1125.ascend_byte();
                                            }
                                            rz1125.ascend_byte();
                                          }
                                          rz1125.ascend_byte();
                                        }
                                        rz1125.ascend_byte();
                                      }
                                      rz1125.ascend_byte();
                                    }
                                    rz1125.ascend_byte();
                                  }
                                  rz1125.ascend_byte();
                                }
                                rz1125.ascend_byte();
                              }
                              rz1125.ascend_byte();
                            }
                            rz1125.ascend_byte();
                          }
                          rz1125.ascend_byte();
                        }
                        rz1125.ascend_byte();
                      }
                      rz1125.ascend_byte();
                    }
                    rz1125.ascend_byte();
                  }
                  rz1125.ascend_byte();
                }
                rz1125.ascend_byte();
              }
              rz1125.ascend_byte();
            }
            rz1125.ascend_byte();
          }
          rz1125.ascend_byte();
        }
      }
    }
    s1123
}

fn f1072(rt: &mut zp::Rt, q1065: &zp::Space, q1071: &[u8]) -> zp::Space {
    let mut s1073 = zp::Space::new();
    {
      let mut wz1074 = s1073.write_zipper();
      {
        let mut rz1075 = q1065.read_zipper();
        for h1076 in (rz1075.child_mask()).iter() {
          rt.tick();
          rz1075.descend_to_byte(h1076);
          let hp1097 = [h1076];
          let p1098 = zp::cat_path(q1071, &hp1097);
          for h1077 in (rz1075.child_mask()).iter() {
            rt.tick();
            rz1075.descend_to_byte(h1077);
            let hp1099 = [h1077];
            let p1100 = zp::cat_path(&p1098, &hp1099);
            for h1078 in (rz1075.child_mask()).iter() {
              rt.tick();
              rz1075.descend_to_byte(h1078);
              let hp1101 = [h1078];
              let p1102 = zp::cat_path(&p1100, &hp1101);
              for h1079 in (rz1075.child_mask()).iter() {
                rt.tick();
                rz1075.descend_to_byte(h1079);
                let hp1103 = [h1079];
                for h1080 in (rz1075.child_mask()).iter() {
                  rt.tick();
                  rz1075.descend_to_byte(h1080);
                  let hp1104 = [h1080];
                  for h1081 in (rz1075.child_mask()).iter() {
                    rt.tick();
                    rz1075.descend_to_byte(h1081);
                    let hp1105 = [h1081];
                    for h1082 in (rz1075.child_mask()).iter() {
                      rt.tick();
                      rz1075.descend_to_byte(h1082);
                      let hp1106 = [h1082];
                      for h1083 in (rz1075.child_mask()).iter() {
                        rt.tick();
                        rz1075.descend_to_byte(h1083);
                        let hp1107 = [h1083];
                        for h1084 in (rz1075.child_mask()).iter() {
                          rt.tick();
                          rz1075.descend_to_byte(h1084);
                          let hp1108 = [h1084];
                          for h1085 in (rz1075.child_mask()).iter() {
                            rt.tick();
                            rz1075.descend_to_byte(h1085);
                            let hp1109 = [h1085];
                            for h1086 in (rz1075.child_mask()).iter() {
                              rt.tick();
                              rz1075.descend_to_byte(h1086);
                              let hp1110 = [h1086];
                              let p1111 = zp::cat_path(&p1102, &rz1075.path()[3..11]);
                              for h1087 in (rz1075.child_mask()).iter() {
                                rt.tick();
                                rz1075.descend_to_byte(h1087);
                                let hp1112 = [h1087];
                                for h1088 in (rz1075.child_mask()).iter() {
                                  rt.tick();
                                  rz1075.descend_to_byte(h1088);
                                  let hp1113 = [h1088];
                                  for h1089 in (rz1075.child_mask()).iter() {
                                    rt.tick();
                                    rz1075.descend_to_byte(h1089);
                                    let hp1114 = [h1089];
                                    for h1090 in (rz1075.child_mask()).iter() {
                                      rt.tick();
                                      rz1075.descend_to_byte(h1090);
                                      let hp1115 = [h1090];
                                      for h1091 in (rz1075.child_mask()).iter() {
                                        rt.tick();
                                        rz1075.descend_to_byte(h1091);
                                        let hp1116 = [h1091];
                                        for h1092 in (rz1075.child_mask()).iter() {
                                          rt.tick();
                                          rz1075.descend_to_byte(h1092);
                                          let hp1117 = [h1092];
                                          for h1093 in (rz1075.child_mask()).iter() {
                                            rt.tick();
                                            rz1075.descend_to_byte(h1093);
                                            let hp1118 = [h1093];
                                            for h1094 in (rz1075.child_mask()).iter() {
                                              rt.tick();
                                              rz1075.descend_to_byte(h1094);
                                              let s1095 = rz1075.make_map();
                                              let hp1119 = [h1094];
                                              let p1120 = zp::cat_path(&p1111, &rz1075.path()[11..19]);
                                              let s1325 = f1122(rt, &s1095, &p1120);
                                              wz1074.join_map_into(s1325);
                                              rz1075.ascend_byte();
                                            }
                                            rz1075.ascend_byte();
                                          }
                                          rz1075.ascend_byte();
                                        }
                                        rz1075.ascend_byte();
                                      }
                                      rz1075.ascend_byte();
                                    }
                                    rz1075.ascend_byte();
                                  }
                                  rz1075.ascend_byte();
                                }
                                rz1075.ascend_byte();
                              }
                              rz1075.ascend_byte();
                            }
                            rz1075.ascend_byte();
                          }
                          rz1075.ascend_byte();
                        }
                        rz1075.ascend_byte();
                      }
                      rz1075.ascend_byte();
                    }
                    rz1075.ascend_byte();
                  }
                  rz1075.ascend_byte();
                }
                rz1075.ascend_byte();
              }
              rz1075.ascend_byte();
            }
            rz1075.ascend_byte();
          }
          rz1075.ascend_byte();
        }
      }
    }
    s1073
}

fn f1543(rt: &mut zp::Rt, q1523: &zp::Space, q1525: &[u8], q1542: &[u8]) -> zp::Space {
    let mut s1544 = zp::Space::new();
    {
      let mut wz1545 = s1544.write_zipper();
      {
        let mut rz1546 = q1523.read_zipper();
        for h1547 in (rz1546.child_mask()).iter() {
          rt.tick();
          rz1546.descend_to_byte(h1547);
          let hp1562 = [h1547];
          let p1563 = zp::cat_path(q1525, &hp1562);
          for h1548 in (rz1546.child_mask()).iter() {
            rt.tick();
            rz1546.descend_to_byte(h1548);
            let hp1564 = [h1548];
            let p1565 = zp::cat_path(&p1563, &hp1564);
            for h1549 in (rz1546.child_mask()).iter() {
              rt.tick();
              rz1546.descend_to_byte(h1549);
              let hp1566 = [h1549];
              let p1567 = zp::cat_path(&p1565, &hp1566);
              for h1550 in (rz1546.child_mask()).iter() {
                rt.tick();
                rz1546.descend_to_byte(h1550);
                let hp1568 = [h1550];
                let p1569 = zp::cat_path(&p1567, &hp1568);
                for h1551 in (rz1546.child_mask()).iter() {
                  rt.tick();
                  rz1546.descend_to_byte(h1551);
                  let hp1570 = [h1551];
                  let p1571 = zp::cat_path(&p1569, &hp1570);
                  for h1552 in (rz1546.child_mask()).iter() {
                    rt.tick();
                    rz1546.descend_to_byte(h1552);
                    let hp1572 = [h1552];
                    let p1573 = zp::cat_path(&p1571, &hp1572);
                    for h1553 in (rz1546.child_mask()).iter() {
                      rt.tick();
                      rz1546.descend_to_byte(h1553);
                      let hp1574 = [h1553];
                      let p1575 = zp::cat_path(&p1573, &hp1574);
                      let p1576 = zp::cat_path(q1542, &p1575);
                      for h1554 in (rz1546.child_mask()).iter() {
                        rt.tick();
                        rz1546.descend_to_byte(h1554);
                        let hp1577 = [h1554];
                        for h1555 in (rz1546.child_mask()).iter() {
                          rt.tick();
                          rz1546.descend_to_byte(h1555);
                          let hp1578 = [h1555];
                          for h1556 in (rz1546.child_mask()).iter() {
                            rt.tick();
                            rz1546.descend_to_byte(h1556);
                            let hp1579 = [h1556];
                            for h1557 in (rz1546.child_mask()).iter() {
                              rt.tick();
                              rz1546.descend_to_byte(h1557);
                              let hp1580 = [h1557];
                              for h1558 in (rz1546.child_mask()).iter() {
                                rt.tick();
                                rz1546.descend_to_byte(h1558);
                                let hp1581 = [h1558];
                                for h1559 in (rz1546.child_mask()).iter() {
                                  rt.tick();
                                  rz1546.descend_to_byte(h1559);
                                  let hp1582 = [h1559];
                                  for h1560 in (rz1546.child_mask()).iter() {
                                    rt.tick();
                                    rz1546.descend_to_byte(h1560);
                                    let hp1583 = [h1560];
                                    for h1561 in (rz1546.child_mask()).iter() {
                                      rt.tick();
                                      let hp1584 = [h1561];
                                      let p1585 = [h1554, h1555, h1556, h1557, h1558, h1559, h1560, h1561];
                                      let p1586 = zp::cat_path(&p1576, &p1585);
                                      let p1587 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01", &p1586);
                                      wz1545.descend_to(&p1587);
                                      wz1545.set_val(());
                                      wz1545.ascend((&p1587).len());
                                    }
                                    rz1546.ascend_byte();
                                  }
                                  rz1546.ascend_byte();
                                }
                                rz1546.ascend_byte();
                              }
                              rz1546.ascend_byte();
                            }
                            rz1546.ascend_byte();
                          }
                          rz1546.ascend_byte();
                        }
                        rz1546.ascend_byte();
                      }
                      rz1546.ascend_byte();
                    }
                    rz1546.ascend_byte();
                  }
                  rz1546.ascend_byte();
                }
                rz1546.ascend_byte();
              }
              rz1546.ascend_byte();
            }
            rz1546.ascend_byte();
          }
          rz1546.ascend_byte();
        }
      }
    }
    s1544
}

fn f1499(rt: &mut zp::Rt, q1469: &zp::Space, q1476: &[u8], q1497: &[u8], q1498: &zp::Space) -> zp::Space {
    let mut s1500 = zp::Space::new();
    {
      let mut wz1501 = s1500.write_zipper();
      {
        let mut rz1502 = q1469.read_zipper();
        for h1503 in (rz1502.child_mask()).iter() {
          rt.tick();
          rz1502.descend_to_byte(h1503);
          let hp1589 = [h1503];
          let p1590 = zp::cat_path(q1476, &hp1589);
          for h1504 in (rz1502.child_mask()).iter() {
            rt.tick();
            rz1502.descend_to_byte(h1504);
            for h1505 in (rz1502.child_mask()).iter() {
              rt.tick();
              rz1502.descend_to_byte(h1505);
              let hp1526 = [h1505];
              for h1506 in (rz1502.child_mask()).iter() {
                rt.tick();
                rz1502.descend_to_byte(h1506);
                let hp1527 = [h1506];
                for h1507 in (rz1502.child_mask()).iter() {
                  rt.tick();
                  rz1502.descend_to_byte(h1507);
                  let hp1528 = [h1507];
                  for h1508 in (rz1502.child_mask()).iter() {
                    rt.tick();
                    rz1502.descend_to_byte(h1508);
                    let hp1529 = [h1508];
                    for h1509 in (rz1502.child_mask()).iter() {
                      rt.tick();
                      rz1502.descend_to_byte(h1509);
                      let hp1530 = [h1509];
                      for h1510 in (rz1502.child_mask()).iter() {
                        rt.tick();
                        rz1502.descend_to_byte(h1510);
                        let hp1531 = [h1510];
                        for h1511 in (rz1502.child_mask()).iter() {
                          rt.tick();
                          rz1502.descend_to_byte(h1511);
                          let hp1532 = [h1511];
                          for h1512 in (rz1502.child_mask()).iter() {
                            rt.tick();
                            rz1502.descend_to_byte(h1512);
                            let hp1533 = [h1512];
                            for h1513 in (rz1502.child_mask()).iter() {
                              rt.tick();
                              rz1502.descend_to_byte(h1513);
                              let hp1534 = [h1513];
                              for h1514 in (rz1502.child_mask()).iter() {
                                rt.tick();
                                rz1502.descend_to_byte(h1514);
                                let hp1535 = [h1514];
                                for h1515 in (rz1502.child_mask()).iter() {
                                  rt.tick();
                                  rz1502.descend_to_byte(h1515);
                                  let hp1536 = [h1515];
                                  for h1516 in (rz1502.child_mask()).iter() {
                                    rt.tick();
                                    rz1502.descend_to_byte(h1516);
                                    let hp1537 = [h1516];
                                    for h1517 in (rz1502.child_mask()).iter() {
                                      rt.tick();
                                      rz1502.descend_to_byte(h1517);
                                      let hp1538 = [h1517];
                                      for h1518 in (rz1502.child_mask()).iter() {
                                        rt.tick();
                                        rz1502.descend_to_byte(h1518);
                                        let hp1539 = [h1518];
                                        for h1519 in (rz1502.child_mask()).iter() {
                                          rt.tick();
                                          rz1502.descend_to_byte(h1519);
                                          let hp1540 = [h1519];
                                          for h1520 in (rz1502.child_mask()).iter() {
                                            rt.tick();
                                            rz1502.descend_to_byte(h1520);
                                            let hp1541 = [h1520];
                                            for h1521 in (rz1502.child_mask()).iter() {
                                              rt.tick();
                                              rz1502.descend_to_byte(h1521);
                                              let s1522 = rz1502.make_map();
                                              let hp1524 = [h1521];
                                              let s1588 = f1543(rt, &s1522, &hp1524, &rz1502.path()[2..18]);
                                              wz1501.join_map_into(s1588);
                                              rz1502.ascend_byte();
                                            }
                                            rz1502.ascend_byte();
                                          }
                                          rz1502.ascend_byte();
                                        }
                                        rz1502.ascend_byte();
                                      }
                                      rz1502.ascend_byte();
                                    }
                                    rz1502.ascend_byte();
                                  }
                                  rz1502.ascend_byte();
                                }
                                rz1502.ascend_byte();
                              }
                              rz1502.ascend_byte();
                            }
                            rz1502.ascend_byte();
                          }
                          rz1502.ascend_byte();
                        }
                        rz1502.ascend_byte();
                      }
                      rz1502.ascend_byte();
                    }
                    rz1502.ascend_byte();
                  }
                  rz1502.ascend_byte();
                }
                rz1502.ascend_byte();
              }
              rz1502.ascend_byte();
            }
            let hp1591 = [h1504];
            if !(rz1502.child_mask()).is_empty_mask() {
              let p1592 = zp::cat_path(&p1590, &hp1591);
              let p1593 = zp::cat_path(q1497, &p1592);
              let p1594 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01", &p1593);
              wz1501.descend_to(&p1594);
              wz1501.set_val(());
              wz1501.ascend((&p1594).len());
              wz1501.join_map_into(q1498.clone());
            }
            rz1502.ascend_byte();
          }
          rz1502.ascend_byte();
        }
      }
    }
    s1500
}

fn f1445(rt: &mut zp::Rt, q1418: &zp::Space, q1422: &[u8], q1431: &[u8], q1444: &zp::Space) -> zp::Space {
    let mut s1446 = zp::Space::new();
    {
      let mut wz1447 = s1446.write_zipper();
      {
        let mut rz1448 = q1418.read_zipper();
        for h1449 in (rz1448.child_mask()).iter() {
          rt.tick();
          rz1448.descend_to_byte(h1449);
          let hp1477 = [h1449];
          let p1478 = zp::cat_path(q1422, &hp1477);
          for h1450 in (rz1448.child_mask()).iter() {
            rt.tick();
            rz1448.descend_to_byte(h1450);
            let hp1479 = [h1450];
            let p1480 = zp::cat_path(&p1478, &hp1479);
            for h1451 in (rz1448.child_mask()).iter() {
              rt.tick();
              rz1448.descend_to_byte(h1451);
              let hp1481 = [h1451];
              let p1482 = zp::cat_path(&p1480, &hp1481);
              for h1452 in (rz1448.child_mask()).iter() {
                rt.tick();
                rz1448.descend_to_byte(h1452);
                let hp1483 = [h1452];
                let p1484 = zp::cat_path(&p1482, &hp1483);
                for h1453 in (rz1448.child_mask()).iter() {
                  rt.tick();
                  rz1448.descend_to_byte(h1453);
                  let hp1485 = [h1453];
                  let p1486 = zp::cat_path(&p1484, &hp1485);
                  let p1487 = zp::cat_path(q1431, &p1486);
                  for h1454 in (rz1448.child_mask()).iter() {
                    rt.tick();
                    rz1448.descend_to_byte(h1454);
                    let hp1488 = [h1454];
                    for h1455 in (rz1448.child_mask()).iter() {
                      rt.tick();
                      rz1448.descend_to_byte(h1455);
                      let hp1489 = [h1455];
                      for h1456 in (rz1448.child_mask()).iter() {
                        rt.tick();
                        rz1448.descend_to_byte(h1456);
                        let hp1490 = [h1456];
                        for h1457 in (rz1448.child_mask()).iter() {
                          rt.tick();
                          rz1448.descend_to_byte(h1457);
                          let hp1491 = [h1457];
                          for h1458 in (rz1448.child_mask()).iter() {
                            rt.tick();
                            rz1448.descend_to_byte(h1458);
                            let hp1492 = [h1458];
                            for h1459 in (rz1448.child_mask()).iter() {
                              rt.tick();
                              rz1448.descend_to_byte(h1459);
                              let hp1493 = [h1459];
                              for h1460 in (rz1448.child_mask()).iter() {
                                rt.tick();
                                rz1448.descend_to_byte(h1460);
                                let hp1494 = [h1460];
                                for h1461 in (rz1448.child_mask()).iter() {
                                  rt.tick();
                                  rz1448.descend_to_byte(h1461);
                                  let hp1495 = [h1461];
                                  let p1496 = zp::cat_path(&p1487, &rz1448.path()[5..13]);
                                  for h1462 in (rz1448.child_mask()).iter() {
                                    rt.tick();
                                    rz1448.descend_to_byte(h1462);
                                    let hp1470 = [h1462];
                                    for h1463 in (rz1448.child_mask()).iter() {
                                      rt.tick();
                                      rz1448.descend_to_byte(h1463);
                                      let hp1471 = [h1463];
                                      for h1464 in (rz1448.child_mask()).iter() {
                                        rt.tick();
                                        rz1448.descend_to_byte(h1464);
                                        let hp1472 = [h1464];
                                        for h1465 in (rz1448.child_mask()).iter() {
                                          rt.tick();
                                          rz1448.descend_to_byte(h1465);
                                          let hp1473 = [h1465];
                                          for h1466 in (rz1448.child_mask()).iter() {
                                            rt.tick();
                                            rz1448.descend_to_byte(h1466);
                                            let hp1474 = [h1466];
                                            for h1467 in (rz1448.child_mask()).iter() {
                                              rt.tick();
                                              rz1448.descend_to_byte(h1467);
                                              let s1468 = rz1448.make_map();
                                              let hp1475 = [h1467];
                                              let s1595 = f1499(rt, &s1468, &rz1448.path()[13..19], &p1496, q1444);
                                              wz1447.join_map_into(s1595);
                                              rz1448.ascend_byte();
                                            }
                                            rz1448.ascend_byte();
                                          }
                                          rz1448.ascend_byte();
                                        }
                                        rz1448.ascend_byte();
                                      }
                                      rz1448.ascend_byte();
                                    }
                                    rz1448.ascend_byte();
                                  }
                                  rz1448.ascend_byte();
                                }
                                rz1448.ascend_byte();
                              }
                              rz1448.ascend_byte();
                            }
                            rz1448.ascend_byte();
                          }
                          rz1448.ascend_byte();
                        }
                        rz1448.ascend_byte();
                      }
                      rz1448.ascend_byte();
                    }
                    rz1448.ascend_byte();
                  }
                  rz1448.ascend_byte();
                }
                rz1448.ascend_byte();
              }
              rz1448.ascend_byte();
            }
            rz1448.ascend_byte();
          }
          rz1448.ascend_byte();
        }
      }
    }
    s1446
}

fn f1394(rt: &mut zp::Rt, q1368: &zp::Space, q1393: &[u8]) -> zp::Space {
    let mut s1395 = zp::Space::new();
    {
      let mut wz1396 = s1395.write_zipper();
      {
        let mut rz1397 = q1368.read_zipper();
        for h1398 in (rz1397.child_mask()).iter() {
          rt.tick();
          rz1397.descend_to_byte(h1398);
          let hp1434 = [h1398];
          for h1399 in (rz1397.child_mask()).iter() {
            rt.tick();
            rz1397.descend_to_byte(h1399);
            let hp1435 = [h1399];
            for h1400 in (rz1397.child_mask()).iter() {
              rt.tick();
              rz1397.descend_to_byte(h1400);
              let hp1436 = [h1400];
              for h1401 in (rz1397.child_mask()).iter() {
                rt.tick();
                rz1397.descend_to_byte(h1401);
                let hp1437 = [h1401];
                for h1402 in (rz1397.child_mask()).iter() {
                  rt.tick();
                  rz1397.descend_to_byte(h1402);
                  let hp1438 = [h1402];
                  for h1403 in (rz1397.child_mask()).iter() {
                    rt.tick();
                    rz1397.descend_to_byte(h1403);
                    let hp1439 = [h1403];
                    for h1404 in (rz1397.child_mask()).iter() {
                      rt.tick();
                      rz1397.descend_to_byte(h1404);
                      let hp1440 = [h1404];
                      for h1405 in (rz1397.child_mask()).iter() {
                        rt.tick();
                        rz1397.descend_to_byte(h1405);
                        let hp1441 = [h1405];
                        let p1442 = zp::cat_path(q1393, &rz1397.path()[0..8]);
                        let p1443 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00", &p1442);
                        let mut s1432 = zp::Space::new();
                        {
                          let mut wz1433 = s1432.write_zipper();
                          wz1433.descend_to(&p1443);
                          wz1433.set_val(());
                          wz1433.ascend((&p1443).len());
                          wz1433.join_map_into(L9.clone());
                        }
                        for h1406 in (rz1397.child_mask()).iter() {
                          rt.tick();
                          rz1397.descend_to_byte(h1406);
                          let hp1423 = [h1406];
                          for h1407 in (rz1397.child_mask()).iter() {
                            rt.tick();
                            rz1397.descend_to_byte(h1407);
                            let hp1424 = [h1407];
                            for h1408 in (rz1397.child_mask()).iter() {
                              rt.tick();
                              rz1397.descend_to_byte(h1408);
                              let hp1425 = [h1408];
                              for h1409 in (rz1397.child_mask()).iter() {
                                rt.tick();
                                rz1397.descend_to_byte(h1409);
                                let hp1426 = [h1409];
                                for h1410 in (rz1397.child_mask()).iter() {
                                  rt.tick();
                                  rz1397.descend_to_byte(h1410);
                                  let hp1427 = [h1410];
                                  for h1411 in (rz1397.child_mask()).iter() {
                                    rt.tick();
                                    rz1397.descend_to_byte(h1411);
                                    let hp1428 = [h1411];
                                    for h1412 in (rz1397.child_mask()).iter() {
                                      rt.tick();
                                      rz1397.descend_to_byte(h1412);
                                      let hp1429 = [h1412];
                                      for h1413 in (rz1397.child_mask()).iter() {
                                        rt.tick();
                                        rz1397.descend_to_byte(h1413);
                                        let hp1430 = [h1413];
                                        for h1414 in (rz1397.child_mask()).iter() {
                                          rt.tick();
                                          rz1397.descend_to_byte(h1414);
                                          let hp1419 = [h1414];
                                          for h1415 in (rz1397.child_mask()).iter() {
                                            rt.tick();
                                            rz1397.descend_to_byte(h1415);
                                            let hp1420 = [h1415];
                                            for h1416 in (rz1397.child_mask()).iter() {
                                              rt.tick();
                                              rz1397.descend_to_byte(h1416);
                                              let s1417 = rz1397.make_map();
                                              let hp1421 = [h1416];
                                              let s1596 = f1445(rt, &s1417, &rz1397.path()[16..19], &rz1397.path()[8..16], &s1432);
                                              wz1396.join_map_into(s1596);
                                              rz1397.ascend_byte();
                                            }
                                            rz1397.ascend_byte();
                                          }
                                          rz1397.ascend_byte();
                                        }
                                        rz1397.ascend_byte();
                                      }
                                      rz1397.ascend_byte();
                                    }
                                    rz1397.ascend_byte();
                                  }
                                  rz1397.ascend_byte();
                                }
                                rz1397.ascend_byte();
                              }
                              rz1397.ascend_byte();
                            }
                            rz1397.ascend_byte();
                          }
                          rz1397.ascend_byte();
                        }
                        rz1397.ascend_byte();
                      }
                      rz1397.ascend_byte();
                    }
                    rz1397.ascend_byte();
                  }
                  rz1397.ascend_byte();
                }
                rz1397.ascend_byte();
              }
              rz1397.ascend_byte();
            }
            rz1397.ascend_byte();
          }
          rz1397.ascend_byte();
        }
      }
    }
    s1395
}

fn f1344(rt: &mut zp::Rt, q1337: &zp::Space, q1343: &[u8]) -> zp::Space {
    let mut s1345 = zp::Space::new();
    {
      let mut wz1346 = s1345.write_zipper();
      {
        let mut rz1347 = q1337.read_zipper();
        for h1348 in (rz1347.child_mask()).iter() {
          rt.tick();
          rz1347.descend_to_byte(h1348);
          let hp1369 = [h1348];
          let p1370 = zp::cat_path(q1343, &hp1369);
          for h1349 in (rz1347.child_mask()).iter() {
            rt.tick();
            rz1347.descend_to_byte(h1349);
            let hp1371 = [h1349];
            let p1372 = zp::cat_path(&p1370, &hp1371);
            for h1350 in (rz1347.child_mask()).iter() {
              rt.tick();
              rz1347.descend_to_byte(h1350);
              let hp1373 = [h1350];
              let p1374 = zp::cat_path(&p1372, &hp1373);
              for h1351 in (rz1347.child_mask()).iter() {
                rt.tick();
                rz1347.descend_to_byte(h1351);
                let hp1375 = [h1351];
                for h1352 in (rz1347.child_mask()).iter() {
                  rt.tick();
                  rz1347.descend_to_byte(h1352);
                  let hp1376 = [h1352];
                  for h1353 in (rz1347.child_mask()).iter() {
                    rt.tick();
                    rz1347.descend_to_byte(h1353);
                    let hp1377 = [h1353];
                    for h1354 in (rz1347.child_mask()).iter() {
                      rt.tick();
                      rz1347.descend_to_byte(h1354);
                      let hp1378 = [h1354];
                      for h1355 in (rz1347.child_mask()).iter() {
                        rt.tick();
                        rz1347.descend_to_byte(h1355);
                        let hp1379 = [h1355];
                        for h1356 in (rz1347.child_mask()).iter() {
                          rt.tick();
                          rz1347.descend_to_byte(h1356);
                          let hp1380 = [h1356];
                          for h1357 in (rz1347.child_mask()).iter() {
                            rt.tick();
                            rz1347.descend_to_byte(h1357);
                            let hp1381 = [h1357];
                            for h1358 in (rz1347.child_mask()).iter() {
                              rt.tick();
                              rz1347.descend_to_byte(h1358);
                              let hp1382 = [h1358];
                              let p1383 = zp::cat_path(&p1374, &rz1347.path()[3..11]);
                              for h1359 in (rz1347.child_mask()).iter() {
                                rt.tick();
                                rz1347.descend_to_byte(h1359);
                                let hp1384 = [h1359];
                                for h1360 in (rz1347.child_mask()).iter() {
                                  rt.tick();
                                  rz1347.descend_to_byte(h1360);
                                  let hp1385 = [h1360];
                                  for h1361 in (rz1347.child_mask()).iter() {
                                    rt.tick();
                                    rz1347.descend_to_byte(h1361);
                                    let hp1386 = [h1361];
                                    for h1362 in (rz1347.child_mask()).iter() {
                                      rt.tick();
                                      rz1347.descend_to_byte(h1362);
                                      let hp1387 = [h1362];
                                      for h1363 in (rz1347.child_mask()).iter() {
                                        rt.tick();
                                        rz1347.descend_to_byte(h1363);
                                        let hp1388 = [h1363];
                                        for h1364 in (rz1347.child_mask()).iter() {
                                          rt.tick();
                                          rz1347.descend_to_byte(h1364);
                                          let hp1389 = [h1364];
                                          for h1365 in (rz1347.child_mask()).iter() {
                                            rt.tick();
                                            rz1347.descend_to_byte(h1365);
                                            let hp1390 = [h1365];
                                            for h1366 in (rz1347.child_mask()).iter() {
                                              rt.tick();
                                              rz1347.descend_to_byte(h1366);
                                              let s1367 = rz1347.make_map();
                                              let hp1391 = [h1366];
                                              let p1392 = zp::cat_path(&p1383, &rz1347.path()[11..19]);
                                              let s1597 = f1394(rt, &s1367, &p1392);
                                              wz1346.join_map_into(s1597);
                                              rz1347.ascend_byte();
                                            }
                                            rz1347.ascend_byte();
                                          }
                                          rz1347.ascend_byte();
                                        }
                                        rz1347.ascend_byte();
                                      }
                                      rz1347.ascend_byte();
                                    }
                                    rz1347.ascend_byte();
                                  }
                                  rz1347.ascend_byte();
                                }
                                rz1347.ascend_byte();
                              }
                              rz1347.ascend_byte();
                            }
                            rz1347.ascend_byte();
                          }
                          rz1347.ascend_byte();
                        }
                        rz1347.ascend_byte();
                      }
                      rz1347.ascend_byte();
                    }
                    rz1347.ascend_byte();
                  }
                  rz1347.ascend_byte();
                }
                rz1347.ascend_byte();
              }
              rz1347.ascend_byte();
            }
            rz1347.ascend_byte();
          }
          rz1347.ascend_byte();
        }
      }
    }
    s1345
}

fn f1815(rt: &mut zp::Rt, q1795: &zp::Space, q1797: &[u8], q1814: &[u8]) -> zp::Space {
    let mut s1816 = zp::Space::new();
    {
      let mut wz1817 = s1816.write_zipper();
      {
        let mut rz1818 = q1795.read_zipper();
        for h1819 in (rz1818.child_mask()).iter() {
          rt.tick();
          rz1818.descend_to_byte(h1819);
          let hp1834 = [h1819];
          let p1835 = zp::cat_path(q1797, &hp1834);
          for h1820 in (rz1818.child_mask()).iter() {
            rt.tick();
            rz1818.descend_to_byte(h1820);
            let hp1836 = [h1820];
            let p1837 = zp::cat_path(&p1835, &hp1836);
            for h1821 in (rz1818.child_mask()).iter() {
              rt.tick();
              rz1818.descend_to_byte(h1821);
              let hp1838 = [h1821];
              let p1839 = zp::cat_path(&p1837, &hp1838);
              for h1822 in (rz1818.child_mask()).iter() {
                rt.tick();
                rz1818.descend_to_byte(h1822);
                let hp1840 = [h1822];
                let p1841 = zp::cat_path(&p1839, &hp1840);
                for h1823 in (rz1818.child_mask()).iter() {
                  rt.tick();
                  rz1818.descend_to_byte(h1823);
                  let hp1842 = [h1823];
                  let p1843 = zp::cat_path(&p1841, &hp1842);
                  for h1824 in (rz1818.child_mask()).iter() {
                    rt.tick();
                    rz1818.descend_to_byte(h1824);
                    let hp1844 = [h1824];
                    let p1845 = zp::cat_path(&p1843, &hp1844);
                    for h1825 in (rz1818.child_mask()).iter() {
                      rt.tick();
                      rz1818.descend_to_byte(h1825);
                      let hp1846 = [h1825];
                      let p1847 = zp::cat_path(&p1845, &hp1846);
                      let p1848 = zp::cat_path(q1814, &p1847);
                      for h1826 in (rz1818.child_mask()).iter() {
                        rt.tick();
                        rz1818.descend_to_byte(h1826);
                        let hp1849 = [h1826];
                        for h1827 in (rz1818.child_mask()).iter() {
                          rt.tick();
                          rz1818.descend_to_byte(h1827);
                          let hp1850 = [h1827];
                          for h1828 in (rz1818.child_mask()).iter() {
                            rt.tick();
                            rz1818.descend_to_byte(h1828);
                            let hp1851 = [h1828];
                            for h1829 in (rz1818.child_mask()).iter() {
                              rt.tick();
                              rz1818.descend_to_byte(h1829);
                              let hp1852 = [h1829];
                              for h1830 in (rz1818.child_mask()).iter() {
                                rt.tick();
                                rz1818.descend_to_byte(h1830);
                                let hp1853 = [h1830];
                                for h1831 in (rz1818.child_mask()).iter() {
                                  rt.tick();
                                  rz1818.descend_to_byte(h1831);
                                  let hp1854 = [h1831];
                                  for h1832 in (rz1818.child_mask()).iter() {
                                    rt.tick();
                                    rz1818.descend_to_byte(h1832);
                                    let hp1855 = [h1832];
                                    for h1833 in (rz1818.child_mask()).iter() {
                                      rt.tick();
                                      let hp1856 = [h1833];
                                      let p1857 = [h1826, h1827, h1828, h1829, h1830, h1831, h1832, h1833];
                                      let p1858 = zp::cat_path(&p1848, &p1857);
                                      let p1859 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00", &p1858);
                                      wz1817.descend_to(&p1859);
                                      wz1817.set_val(());
                                      wz1817.ascend((&p1859).len());
                                    }
                                    rz1818.ascend_byte();
                                  }
                                  rz1818.ascend_byte();
                                }
                                rz1818.ascend_byte();
                              }
                              rz1818.ascend_byte();
                            }
                            rz1818.ascend_byte();
                          }
                          rz1818.ascend_byte();
                        }
                        rz1818.ascend_byte();
                      }
                      rz1818.ascend_byte();
                    }
                    rz1818.ascend_byte();
                  }
                  rz1818.ascend_byte();
                }
                rz1818.ascend_byte();
              }
              rz1818.ascend_byte();
            }
            rz1818.ascend_byte();
          }
          rz1818.ascend_byte();
        }
      }
    }
    s1816
}

fn f1771(rt: &mut zp::Rt, q1741: &zp::Space, q1748: &[u8], q1769: &[u8], q1770: &zp::Space) -> zp::Space {
    let mut s1772 = zp::Space::new();
    {
      let mut wz1773 = s1772.write_zipper();
      {
        let mut rz1774 = q1741.read_zipper();
        for h1775 in (rz1774.child_mask()).iter() {
          rt.tick();
          rz1774.descend_to_byte(h1775);
          let hp1861 = [h1775];
          let p1862 = zp::cat_path(q1748, &hp1861);
          for h1776 in (rz1774.child_mask()).iter() {
            rt.tick();
            rz1774.descend_to_byte(h1776);
            for h1777 in (rz1774.child_mask()).iter() {
              rt.tick();
              rz1774.descend_to_byte(h1777);
              let hp1798 = [h1777];
              for h1778 in (rz1774.child_mask()).iter() {
                rt.tick();
                rz1774.descend_to_byte(h1778);
                let hp1799 = [h1778];
                for h1779 in (rz1774.child_mask()).iter() {
                  rt.tick();
                  rz1774.descend_to_byte(h1779);
                  let hp1800 = [h1779];
                  for h1780 in (rz1774.child_mask()).iter() {
                    rt.tick();
                    rz1774.descend_to_byte(h1780);
                    let hp1801 = [h1780];
                    for h1781 in (rz1774.child_mask()).iter() {
                      rt.tick();
                      rz1774.descend_to_byte(h1781);
                      let hp1802 = [h1781];
                      for h1782 in (rz1774.child_mask()).iter() {
                        rt.tick();
                        rz1774.descend_to_byte(h1782);
                        let hp1803 = [h1782];
                        for h1783 in (rz1774.child_mask()).iter() {
                          rt.tick();
                          rz1774.descend_to_byte(h1783);
                          let hp1804 = [h1783];
                          for h1784 in (rz1774.child_mask()).iter() {
                            rt.tick();
                            rz1774.descend_to_byte(h1784);
                            let hp1805 = [h1784];
                            for h1785 in (rz1774.child_mask()).iter() {
                              rt.tick();
                              rz1774.descend_to_byte(h1785);
                              let hp1806 = [h1785];
                              for h1786 in (rz1774.child_mask()).iter() {
                                rt.tick();
                                rz1774.descend_to_byte(h1786);
                                let hp1807 = [h1786];
                                for h1787 in (rz1774.child_mask()).iter() {
                                  rt.tick();
                                  rz1774.descend_to_byte(h1787);
                                  let hp1808 = [h1787];
                                  for h1788 in (rz1774.child_mask()).iter() {
                                    rt.tick();
                                    rz1774.descend_to_byte(h1788);
                                    let hp1809 = [h1788];
                                    for h1789 in (rz1774.child_mask()).iter() {
                                      rt.tick();
                                      rz1774.descend_to_byte(h1789);
                                      let hp1810 = [h1789];
                                      for h1790 in (rz1774.child_mask()).iter() {
                                        rt.tick();
                                        rz1774.descend_to_byte(h1790);
                                        let hp1811 = [h1790];
                                        for h1791 in (rz1774.child_mask()).iter() {
                                          rt.tick();
                                          rz1774.descend_to_byte(h1791);
                                          let hp1812 = [h1791];
                                          for h1792 in (rz1774.child_mask()).iter() {
                                            rt.tick();
                                            rz1774.descend_to_byte(h1792);
                                            let hp1813 = [h1792];
                                            for h1793 in (rz1774.child_mask()).iter() {
                                              rt.tick();
                                              rz1774.descend_to_byte(h1793);
                                              let s1794 = rz1774.make_map();
                                              let hp1796 = [h1793];
                                              let s1860 = f1815(rt, &s1794, &hp1796, &rz1774.path()[2..18]);
                                              wz1773.join_map_into(s1860);
                                              rz1774.ascend_byte();
                                            }
                                            rz1774.ascend_byte();
                                          }
                                          rz1774.ascend_byte();
                                        }
                                        rz1774.ascend_byte();
                                      }
                                      rz1774.ascend_byte();
                                    }
                                    rz1774.ascend_byte();
                                  }
                                  rz1774.ascend_byte();
                                }
                                rz1774.ascend_byte();
                              }
                              rz1774.ascend_byte();
                            }
                            rz1774.ascend_byte();
                          }
                          rz1774.ascend_byte();
                        }
                        rz1774.ascend_byte();
                      }
                      rz1774.ascend_byte();
                    }
                    rz1774.ascend_byte();
                  }
                  rz1774.ascend_byte();
                }
                rz1774.ascend_byte();
              }
              rz1774.ascend_byte();
            }
            let hp1863 = [h1776];
            if !(rz1774.child_mask()).is_empty_mask() {
              let p1864 = zp::cat_path(&p1862, &hp1863);
              let p1865 = zp::cat_path(q1769, &p1864);
              let p1866 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01", &p1865);
              wz1773.descend_to(&p1866);
              wz1773.set_val(());
              wz1773.ascend((&p1866).len());
              wz1773.join_map_into(q1770.clone());
            }
            rz1774.ascend_byte();
          }
          rz1774.ascend_byte();
        }
      }
    }
    s1772
}

fn f1717(rt: &mut zp::Rt, q1690: &zp::Space, q1694: &[u8], q1703: &[u8], q1716: &zp::Space) -> zp::Space {
    let mut s1718 = zp::Space::new();
    {
      let mut wz1719 = s1718.write_zipper();
      {
        let mut rz1720 = q1690.read_zipper();
        for h1721 in (rz1720.child_mask()).iter() {
          rt.tick();
          rz1720.descend_to_byte(h1721);
          let hp1749 = [h1721];
          let p1750 = zp::cat_path(q1694, &hp1749);
          for h1722 in (rz1720.child_mask()).iter() {
            rt.tick();
            rz1720.descend_to_byte(h1722);
            let hp1751 = [h1722];
            let p1752 = zp::cat_path(&p1750, &hp1751);
            for h1723 in (rz1720.child_mask()).iter() {
              rt.tick();
              rz1720.descend_to_byte(h1723);
              let hp1753 = [h1723];
              let p1754 = zp::cat_path(&p1752, &hp1753);
              for h1724 in (rz1720.child_mask()).iter() {
                rt.tick();
                rz1720.descend_to_byte(h1724);
                let hp1755 = [h1724];
                let p1756 = zp::cat_path(&p1754, &hp1755);
                for h1725 in (rz1720.child_mask()).iter() {
                  rt.tick();
                  rz1720.descend_to_byte(h1725);
                  let hp1757 = [h1725];
                  let p1758 = zp::cat_path(&p1756, &hp1757);
                  let p1759 = zp::cat_path(q1703, &p1758);
                  for h1726 in (rz1720.child_mask()).iter() {
                    rt.tick();
                    rz1720.descend_to_byte(h1726);
                    let hp1760 = [h1726];
                    for h1727 in (rz1720.child_mask()).iter() {
                      rt.tick();
                      rz1720.descend_to_byte(h1727);
                      let hp1761 = [h1727];
                      for h1728 in (rz1720.child_mask()).iter() {
                        rt.tick();
                        rz1720.descend_to_byte(h1728);
                        let hp1762 = [h1728];
                        for h1729 in (rz1720.child_mask()).iter() {
                          rt.tick();
                          rz1720.descend_to_byte(h1729);
                          let hp1763 = [h1729];
                          for h1730 in (rz1720.child_mask()).iter() {
                            rt.tick();
                            rz1720.descend_to_byte(h1730);
                            let hp1764 = [h1730];
                            for h1731 in (rz1720.child_mask()).iter() {
                              rt.tick();
                              rz1720.descend_to_byte(h1731);
                              let hp1765 = [h1731];
                              for h1732 in (rz1720.child_mask()).iter() {
                                rt.tick();
                                rz1720.descend_to_byte(h1732);
                                let hp1766 = [h1732];
                                for h1733 in (rz1720.child_mask()).iter() {
                                  rt.tick();
                                  rz1720.descend_to_byte(h1733);
                                  let hp1767 = [h1733];
                                  let p1768 = zp::cat_path(&p1759, &rz1720.path()[5..13]);
                                  for h1734 in (rz1720.child_mask()).iter() {
                                    rt.tick();
                                    rz1720.descend_to_byte(h1734);
                                    let hp1742 = [h1734];
                                    for h1735 in (rz1720.child_mask()).iter() {
                                      rt.tick();
                                      rz1720.descend_to_byte(h1735);
                                      let hp1743 = [h1735];
                                      for h1736 in (rz1720.child_mask()).iter() {
                                        rt.tick();
                                        rz1720.descend_to_byte(h1736);
                                        let hp1744 = [h1736];
                                        for h1737 in (rz1720.child_mask()).iter() {
                                          rt.tick();
                                          rz1720.descend_to_byte(h1737);
                                          let hp1745 = [h1737];
                                          for h1738 in (rz1720.child_mask()).iter() {
                                            rt.tick();
                                            rz1720.descend_to_byte(h1738);
                                            let hp1746 = [h1738];
                                            for h1739 in (rz1720.child_mask()).iter() {
                                              rt.tick();
                                              rz1720.descend_to_byte(h1739);
                                              let s1740 = rz1720.make_map();
                                              let hp1747 = [h1739];
                                              let s1867 = f1771(rt, &s1740, &rz1720.path()[13..19], &p1768, q1716);
                                              wz1719.join_map_into(s1867);
                                              rz1720.ascend_byte();
                                            }
                                            rz1720.ascend_byte();
                                          }
                                          rz1720.ascend_byte();
                                        }
                                        rz1720.ascend_byte();
                                      }
                                      rz1720.ascend_byte();
                                    }
                                    rz1720.ascend_byte();
                                  }
                                  rz1720.ascend_byte();
                                }
                                rz1720.ascend_byte();
                              }
                              rz1720.ascend_byte();
                            }
                            rz1720.ascend_byte();
                          }
                          rz1720.ascend_byte();
                        }
                        rz1720.ascend_byte();
                      }
                      rz1720.ascend_byte();
                    }
                    rz1720.ascend_byte();
                  }
                  rz1720.ascend_byte();
                }
                rz1720.ascend_byte();
              }
              rz1720.ascend_byte();
            }
            rz1720.ascend_byte();
          }
          rz1720.ascend_byte();
        }
      }
    }
    s1718
}

fn f1666(rt: &mut zp::Rt, q1640: &zp::Space, q1665: &[u8]) -> zp::Space {
    let mut s1667 = zp::Space::new();
    {
      let mut wz1668 = s1667.write_zipper();
      {
        let mut rz1669 = q1640.read_zipper();
        for h1670 in (rz1669.child_mask()).iter() {
          rt.tick();
          rz1669.descend_to_byte(h1670);
          let hp1706 = [h1670];
          for h1671 in (rz1669.child_mask()).iter() {
            rt.tick();
            rz1669.descend_to_byte(h1671);
            let hp1707 = [h1671];
            for h1672 in (rz1669.child_mask()).iter() {
              rt.tick();
              rz1669.descend_to_byte(h1672);
              let hp1708 = [h1672];
              for h1673 in (rz1669.child_mask()).iter() {
                rt.tick();
                rz1669.descend_to_byte(h1673);
                let hp1709 = [h1673];
                for h1674 in (rz1669.child_mask()).iter() {
                  rt.tick();
                  rz1669.descend_to_byte(h1674);
                  let hp1710 = [h1674];
                  for h1675 in (rz1669.child_mask()).iter() {
                    rt.tick();
                    rz1669.descend_to_byte(h1675);
                    let hp1711 = [h1675];
                    for h1676 in (rz1669.child_mask()).iter() {
                      rt.tick();
                      rz1669.descend_to_byte(h1676);
                      let hp1712 = [h1676];
                      for h1677 in (rz1669.child_mask()).iter() {
                        rt.tick();
                        rz1669.descend_to_byte(h1677);
                        let hp1713 = [h1677];
                        let p1714 = zp::cat_path(q1665, &rz1669.path()[0..8]);
                        let p1715 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00", &p1714);
                        let mut s1704 = zp::Space::new();
                        {
                          let mut wz1705 = s1704.write_zipper();
                          wz1705.descend_to(&p1715);
                          wz1705.set_val(());
                          wz1705.ascend((&p1715).len());
                          wz1705.join_map_into(L10.clone());
                        }
                        for h1678 in (rz1669.child_mask()).iter() {
                          rt.tick();
                          rz1669.descend_to_byte(h1678);
                          let hp1695 = [h1678];
                          for h1679 in (rz1669.child_mask()).iter() {
                            rt.tick();
                            rz1669.descend_to_byte(h1679);
                            let hp1696 = [h1679];
                            for h1680 in (rz1669.child_mask()).iter() {
                              rt.tick();
                              rz1669.descend_to_byte(h1680);
                              let hp1697 = [h1680];
                              for h1681 in (rz1669.child_mask()).iter() {
                                rt.tick();
                                rz1669.descend_to_byte(h1681);
                                let hp1698 = [h1681];
                                for h1682 in (rz1669.child_mask()).iter() {
                                  rt.tick();
                                  rz1669.descend_to_byte(h1682);
                                  let hp1699 = [h1682];
                                  for h1683 in (rz1669.child_mask()).iter() {
                                    rt.tick();
                                    rz1669.descend_to_byte(h1683);
                                    let hp1700 = [h1683];
                                    for h1684 in (rz1669.child_mask()).iter() {
                                      rt.tick();
                                      rz1669.descend_to_byte(h1684);
                                      let hp1701 = [h1684];
                                      for h1685 in (rz1669.child_mask()).iter() {
                                        rt.tick();
                                        rz1669.descend_to_byte(h1685);
                                        let hp1702 = [h1685];
                                        for h1686 in (rz1669.child_mask()).iter() {
                                          rt.tick();
                                          rz1669.descend_to_byte(h1686);
                                          let hp1691 = [h1686];
                                          for h1687 in (rz1669.child_mask()).iter() {
                                            rt.tick();
                                            rz1669.descend_to_byte(h1687);
                                            let hp1692 = [h1687];
                                            for h1688 in (rz1669.child_mask()).iter() {
                                              rt.tick();
                                              rz1669.descend_to_byte(h1688);
                                              let s1689 = rz1669.make_map();
                                              let hp1693 = [h1688];
                                              let s1868 = f1717(rt, &s1689, &rz1669.path()[16..19], &rz1669.path()[8..16], &s1704);
                                              wz1668.join_map_into(s1868);
                                              rz1669.ascend_byte();
                                            }
                                            rz1669.ascend_byte();
                                          }
                                          rz1669.ascend_byte();
                                        }
                                        rz1669.ascend_byte();
                                      }
                                      rz1669.ascend_byte();
                                    }
                                    rz1669.ascend_byte();
                                  }
                                  rz1669.ascend_byte();
                                }
                                rz1669.ascend_byte();
                              }
                              rz1669.ascend_byte();
                            }
                            rz1669.ascend_byte();
                          }
                          rz1669.ascend_byte();
                        }
                        rz1669.ascend_byte();
                      }
                      rz1669.ascend_byte();
                    }
                    rz1669.ascend_byte();
                  }
                  rz1669.ascend_byte();
                }
                rz1669.ascend_byte();
              }
              rz1669.ascend_byte();
            }
            rz1669.ascend_byte();
          }
          rz1669.ascend_byte();
        }
      }
    }
    s1667
}

fn f1616(rt: &mut zp::Rt, q1609: &zp::Space, q1615: &[u8]) -> zp::Space {
    let mut s1617 = zp::Space::new();
    {
      let mut wz1618 = s1617.write_zipper();
      {
        let mut rz1619 = q1609.read_zipper();
        for h1620 in (rz1619.child_mask()).iter() {
          rt.tick();
          rz1619.descend_to_byte(h1620);
          let hp1641 = [h1620];
          let p1642 = zp::cat_path(q1615, &hp1641);
          for h1621 in (rz1619.child_mask()).iter() {
            rt.tick();
            rz1619.descend_to_byte(h1621);
            let hp1643 = [h1621];
            let p1644 = zp::cat_path(&p1642, &hp1643);
            for h1622 in (rz1619.child_mask()).iter() {
              rt.tick();
              rz1619.descend_to_byte(h1622);
              let hp1645 = [h1622];
              let p1646 = zp::cat_path(&p1644, &hp1645);
              for h1623 in (rz1619.child_mask()).iter() {
                rt.tick();
                rz1619.descend_to_byte(h1623);
                let hp1647 = [h1623];
                for h1624 in (rz1619.child_mask()).iter() {
                  rt.tick();
                  rz1619.descend_to_byte(h1624);
                  let hp1648 = [h1624];
                  for h1625 in (rz1619.child_mask()).iter() {
                    rt.tick();
                    rz1619.descend_to_byte(h1625);
                    let hp1649 = [h1625];
                    for h1626 in (rz1619.child_mask()).iter() {
                      rt.tick();
                      rz1619.descend_to_byte(h1626);
                      let hp1650 = [h1626];
                      for h1627 in (rz1619.child_mask()).iter() {
                        rt.tick();
                        rz1619.descend_to_byte(h1627);
                        let hp1651 = [h1627];
                        for h1628 in (rz1619.child_mask()).iter() {
                          rt.tick();
                          rz1619.descend_to_byte(h1628);
                          let hp1652 = [h1628];
                          for h1629 in (rz1619.child_mask()).iter() {
                            rt.tick();
                            rz1619.descend_to_byte(h1629);
                            let hp1653 = [h1629];
                            for h1630 in (rz1619.child_mask()).iter() {
                              rt.tick();
                              rz1619.descend_to_byte(h1630);
                              let hp1654 = [h1630];
                              let p1655 = zp::cat_path(&p1646, &rz1619.path()[3..11]);
                              for h1631 in (rz1619.child_mask()).iter() {
                                rt.tick();
                                rz1619.descend_to_byte(h1631);
                                let hp1656 = [h1631];
                                for h1632 in (rz1619.child_mask()).iter() {
                                  rt.tick();
                                  rz1619.descend_to_byte(h1632);
                                  let hp1657 = [h1632];
                                  for h1633 in (rz1619.child_mask()).iter() {
                                    rt.tick();
                                    rz1619.descend_to_byte(h1633);
                                    let hp1658 = [h1633];
                                    for h1634 in (rz1619.child_mask()).iter() {
                                      rt.tick();
                                      rz1619.descend_to_byte(h1634);
                                      let hp1659 = [h1634];
                                      for h1635 in (rz1619.child_mask()).iter() {
                                        rt.tick();
                                        rz1619.descend_to_byte(h1635);
                                        let hp1660 = [h1635];
                                        for h1636 in (rz1619.child_mask()).iter() {
                                          rt.tick();
                                          rz1619.descend_to_byte(h1636);
                                          let hp1661 = [h1636];
                                          for h1637 in (rz1619.child_mask()).iter() {
                                            rt.tick();
                                            rz1619.descend_to_byte(h1637);
                                            let hp1662 = [h1637];
                                            for h1638 in (rz1619.child_mask()).iter() {
                                              rt.tick();
                                              rz1619.descend_to_byte(h1638);
                                              let s1639 = rz1619.make_map();
                                              let hp1663 = [h1638];
                                              let p1664 = zp::cat_path(&p1655, &rz1619.path()[11..19]);
                                              let s1869 = f1666(rt, &s1639, &p1664);
                                              wz1618.join_map_into(s1869);
                                              rz1619.ascend_byte();
                                            }
                                            rz1619.ascend_byte();
                                          }
                                          rz1619.ascend_byte();
                                        }
                                        rz1619.ascend_byte();
                                      }
                                      rz1619.ascend_byte();
                                    }
                                    rz1619.ascend_byte();
                                  }
                                  rz1619.ascend_byte();
                                }
                                rz1619.ascend_byte();
                              }
                              rz1619.ascend_byte();
                            }
                            rz1619.ascend_byte();
                          }
                          rz1619.ascend_byte();
                        }
                        rz1619.ascend_byte();
                      }
                      rz1619.ascend_byte();
                    }
                    rz1619.ascend_byte();
                  }
                  rz1619.ascend_byte();
                }
                rz1619.ascend_byte();
              }
              rz1619.ascend_byte();
            }
            rz1619.ascend_byte();
          }
          rz1619.ascend_byte();
        }
      }
    }
    s1617
}

fn f2048(rt: &mut zp::Rt, q2018: &zp::Space, q2025: &[u8], q2026: &[u8], q2047: &[u8]) -> zp::Space {
    let mut s2049 = zp::Space::new();
    {
      let mut wz2050 = s2049.write_zipper();
      {
        let mut rz2051 = q2018.read_zipper();
        for h2052 in (rz2051.child_mask()).iter() {
          rt.tick();
          rz2051.descend_to_byte(h2052);
          let hp2054 = [h2052];
          let p2055 = zp::cat_path(q2025, &hp2054);
          for h2053 in (rz2051.child_mask()).iter() {
            rt.tick();
            rz2051.descend_to_byte(h2053);
            let hp2056 = [h2053];
            let p2057 = zp::cat_path(&p2055, &hp2056);
            let p2058 = zp::cat_path(q2047, &p2057);
            wz2050.descend_to(&p2058);
            rz2051.descend_to(q2026);
            wz2050.join_into(&rz2051);
            rz2051.ascend((q2026).len());
            wz2050.ascend((&p2058).len());
            rz2051.ascend_byte();
          }
          rz2051.ascend_byte();
        }
      }
    }
    s2049
}

fn f1994(rt: &mut zp::Rt, q1970: &zp::Space, q1974: &[u8], q1983: &[u8], q1993: &[u8]) -> zp::Space {
    let mut s1995 = zp::Space::new();
    {
      let mut wz1996 = s1995.write_zipper();
      {
        let mut rz1997 = q1970.read_zipper();
        for h1998 in (rz1997.child_mask()).iter() {
          rt.tick();
          rz1997.descend_to_byte(h1998);
          let hp2027 = [h1998];
          let p2028 = zp::cat_path(q1974, &hp2027);
          for h1999 in (rz1997.child_mask()).iter() {
            rt.tick();
            rz1997.descend_to_byte(h1999);
            let hp2029 = [h1999];
            let p2030 = zp::cat_path(&p2028, &hp2029);
            for h2000 in (rz1997.child_mask()).iter() {
              rt.tick();
              rz1997.descend_to_byte(h2000);
              let hp2031 = [h2000];
              let p2032 = zp::cat_path(&p2030, &hp2031);
              for h2001 in (rz1997.child_mask()).iter() {
                rt.tick();
                rz1997.descend_to_byte(h2001);
                let hp2033 = [h2001];
                let p2034 = zp::cat_path(&p2032, &hp2033);
                for h2002 in (rz1997.child_mask()).iter() {
                  rt.tick();
                  rz1997.descend_to_byte(h2002);
                  let hp2035 = [h2002];
                  let p2036 = zp::cat_path(&p2034, &hp2035);
                  let p2037 = zp::cat_path(q1983, &p2036);
                  for h2003 in (rz1997.child_mask()).iter() {
                    rt.tick();
                    rz1997.descend_to_byte(h2003);
                    let hp2038 = [h2003];
                    for h2004 in (rz1997.child_mask()).iter() {
                      rt.tick();
                      rz1997.descend_to_byte(h2004);
                      let hp2039 = [h2004];
                      for h2005 in (rz1997.child_mask()).iter() {
                        rt.tick();
                        rz1997.descend_to_byte(h2005);
                        let hp2040 = [h2005];
                        for h2006 in (rz1997.child_mask()).iter() {
                          rt.tick();
                          rz1997.descend_to_byte(h2006);
                          let hp2041 = [h2006];
                          for h2007 in (rz1997.child_mask()).iter() {
                            rt.tick();
                            rz1997.descend_to_byte(h2007);
                            let hp2042 = [h2007];
                            for h2008 in (rz1997.child_mask()).iter() {
                              rt.tick();
                              rz1997.descend_to_byte(h2008);
                              let hp2043 = [h2008];
                              for h2009 in (rz1997.child_mask()).iter() {
                                rt.tick();
                                rz1997.descend_to_byte(h2009);
                                let hp2044 = [h2009];
                                for h2010 in (rz1997.child_mask()).iter() {
                                  rt.tick();
                                  rz1997.descend_to_byte(h2010);
                                  let hp2045 = [h2010];
                                  let p2046 = zp::cat_path(&p2037, &rz1997.path()[5..13]);
                                  for h2011 in (rz1997.child_mask()).iter() {
                                    rt.tick();
                                    rz1997.descend_to_byte(h2011);
                                    let hp2019 = [h2011];
                                    for h2012 in (rz1997.child_mask()).iter() {
                                      rt.tick();
                                      rz1997.descend_to_byte(h2012);
                                      let hp2020 = [h2012];
                                      for h2013 in (rz1997.child_mask()).iter() {
                                        rt.tick();
                                        rz1997.descend_to_byte(h2013);
                                        let hp2021 = [h2013];
                                        for h2014 in (rz1997.child_mask()).iter() {
                                          rt.tick();
                                          rz1997.descend_to_byte(h2014);
                                          let hp2022 = [h2014];
                                          for h2015 in (rz1997.child_mask()).iter() {
                                            rt.tick();
                                            rz1997.descend_to_byte(h2015);
                                            let hp2023 = [h2015];
                                            for h2016 in (rz1997.child_mask()).iter() {
                                              rt.tick();
                                              rz1997.descend_to_byte(h2016);
                                              let s2017 = rz1997.make_map();
                                              let hp2024 = [h2016];
                                              let s2059 = f2048(rt, &s2017, &rz1997.path()[13..19], q1993, &p2046);
                                              wz1996.join_map_into(s2059);
                                              rz1997.ascend_byte();
                                            }
                                            rz1997.ascend_byte();
                                          }
                                          rz1997.ascend_byte();
                                        }
                                        rz1997.ascend_byte();
                                      }
                                      rz1997.ascend_byte();
                                    }
                                    rz1997.ascend_byte();
                                  }
                                  rz1997.ascend_byte();
                                }
                                rz1997.ascend_byte();
                              }
                              rz1997.ascend_byte();
                            }
                            rz1997.ascend_byte();
                          }
                          rz1997.ascend_byte();
                        }
                        rz1997.ascend_byte();
                      }
                      rz1997.ascend_byte();
                    }
                    rz1997.ascend_byte();
                  }
                  rz1997.ascend_byte();
                }
                rz1997.ascend_byte();
              }
              rz1997.ascend_byte();
            }
            rz1997.ascend_byte();
          }
          rz1997.ascend_byte();
        }
      }
    }
    s1995
}

fn f1943(rt: &mut zp::Rt, q1914: &zp::Space, q1939: &[u8], q1940: &zp::Space, q1941: &zp::Space, q1942: &[u8]) -> zp::Space {
    let mut s1944 = zp::Space::new();
    {
      let mut wz1945 = s1944.write_zipper();
      {
        let mut rz1946 = q1914.read_zipper();
        for h1947 in (rz1946.child_mask()).iter() {
          rt.tick();
          rz1946.descend_to_byte(h1947);
          let hp1984 = [h1947];
          for h1948 in (rz1946.child_mask()).iter() {
            rt.tick();
            rz1946.descend_to_byte(h1948);
            let hp1985 = [h1948];
            for h1949 in (rz1946.child_mask()).iter() {
              rt.tick();
              rz1946.descend_to_byte(h1949);
              let hp1986 = [h1949];
              for h1950 in (rz1946.child_mask()).iter() {
                rt.tick();
                rz1946.descend_to_byte(h1950);
                let hp1987 = [h1950];
                for h1951 in (rz1946.child_mask()).iter() {
                  rt.tick();
                  rz1946.descend_to_byte(h1951);
                  let hp1988 = [h1951];
                  for h1952 in (rz1946.child_mask()).iter() {
                    rt.tick();
                    rz1946.descend_to_byte(h1952);
                    let hp1989 = [h1952];
                    for h1953 in (rz1946.child_mask()).iter() {
                      rt.tick();
                      rz1946.descend_to_byte(h1953);
                      let hp1990 = [h1953];
                      for h1954 in (rz1946.child_mask()).iter() {
                        rt.tick();
                        rz1946.descend_to_byte(h1954);
                        let hp1991 = [h1954];
                        let p1992 = zp::cat_path(q1939, &rz1946.path()[0..8]);
                        let mut s1955 = zp::Space::new();
                        {
                          let mut wz1956 = s1955.write_zipper();
                          {
                            let mut rz1957 = q1940.read_zipper();
                            for h1958 in (rz1957.child_mask()).iter() {
                              rt.tick();
                              rz1957.descend_to_byte(h1958);
                              let hp1975 = [h1958];
                              for h1959 in (rz1957.child_mask()).iter() {
                                rt.tick();
                                rz1957.descend_to_byte(h1959);
                                let hp1976 = [h1959];
                                for h1960 in (rz1957.child_mask()).iter() {
                                  rt.tick();
                                  rz1957.descend_to_byte(h1960);
                                  let hp1977 = [h1960];
                                  for h1961 in (rz1957.child_mask()).iter() {
                                    rt.tick();
                                    rz1957.descend_to_byte(h1961);
                                    let hp1978 = [h1961];
                                    for h1962 in (rz1957.child_mask()).iter() {
                                      rt.tick();
                                      rz1957.descend_to_byte(h1962);
                                      let hp1979 = [h1962];
                                      for h1963 in (rz1957.child_mask()).iter() {
                                        rt.tick();
                                        rz1957.descend_to_byte(h1963);
                                        let hp1980 = [h1963];
                                        for h1964 in (rz1957.child_mask()).iter() {
                                          rt.tick();
                                          rz1957.descend_to_byte(h1964);
                                          let hp1981 = [h1964];
                                          for h1965 in (rz1957.child_mask()).iter() {
                                            rt.tick();
                                            rz1957.descend_to_byte(h1965);
                                            let hp1982 = [h1965];
                                            for h1966 in (rz1957.child_mask()).iter() {
                                              rt.tick();
                                              rz1957.descend_to_byte(h1966);
                                              let hp1971 = [h1966];
                                              for h1967 in (rz1957.child_mask()).iter() {
                                                rt.tick();
                                                rz1957.descend_to_byte(h1967);
                                                let hp1972 = [h1967];
                                                for h1968 in (rz1957.child_mask()).iter() {
                                                rt.tick();
                                                rz1957.descend_to_byte(h1968);
                                                let s1969 = rz1957.make_map();
                                                let hp1973 = [h1968];
                                                let s2060 = f1994(rt, &s1969, &rz1957.path()[8..11], &rz1957.path()[0..8], &p1992);
                                                wz1956.join_map_into(s2060);
                                                rz1957.ascend_byte();
                                                }
                                                rz1957.ascend_byte();
                                              }
                                              rz1957.ascend_byte();
                                            }
                                            rz1957.ascend_byte();
                                          }
                                          rz1957.ascend_byte();
                                        }
                                        rz1957.ascend_byte();
                                      }
                                      rz1957.ascend_byte();
                                    }
                                    rz1957.ascend_byte();
                                  }
                                  rz1957.ascend_byte();
                                }
                                rz1957.ascend_byte();
                              }
                              rz1957.ascend_byte();
                            }
                          }
                        }
                        let s2061 = rz1946.make_map();
                        zp::cat_into(&mut wz1945, &s1955, &s2061);
                        rz1946.ascend_byte();
                      }
                      rz1946.ascend_byte();
                    }
                    rz1946.ascend_byte();
                  }
                  rz1946.ascend_byte();
                }
                rz1946.ascend_byte();
              }
              rz1946.ascend_byte();
            }
            rz1946.ascend_byte();
          }
          rz1946.ascend_byte();
        }
      }
    }
    s1944
}

fn f1890(rt: &mut zp::Rt, q1880: &zp::Space, q1886: &[u8], q1887: &zp::Space, q1888: &zp::Space, q1889: &[u8]) -> zp::Space {
    let mut s1891 = zp::Space::new();
    {
      let mut wz1892 = s1891.write_zipper();
      {
        let mut rz1893 = q1880.read_zipper();
        for h1894 in (rz1893.child_mask()).iter() {
          rt.tick();
          rz1893.descend_to_byte(h1894);
          let hp1915 = [h1894];
          let p1916 = zp::cat_path(q1886, &hp1915);
          for h1895 in (rz1893.child_mask()).iter() {
            rt.tick();
            rz1893.descend_to_byte(h1895);
            let hp1917 = [h1895];
            let p1918 = zp::cat_path(&p1916, &hp1917);
            for h1896 in (rz1893.child_mask()).iter() {
              rt.tick();
              rz1893.descend_to_byte(h1896);
              let hp1919 = [h1896];
              let p1920 = zp::cat_path(&p1918, &hp1919);
              for h1897 in (rz1893.child_mask()).iter() {
                rt.tick();
                rz1893.descend_to_byte(h1897);
                let hp1921 = [h1897];
                for h1898 in (rz1893.child_mask()).iter() {
                  rt.tick();
                  rz1893.descend_to_byte(h1898);
                  let hp1922 = [h1898];
                  for h1899 in (rz1893.child_mask()).iter() {
                    rt.tick();
                    rz1893.descend_to_byte(h1899);
                    let hp1923 = [h1899];
                    for h1900 in (rz1893.child_mask()).iter() {
                      rt.tick();
                      rz1893.descend_to_byte(h1900);
                      let hp1924 = [h1900];
                      for h1901 in (rz1893.child_mask()).iter() {
                        rt.tick();
                        rz1893.descend_to_byte(h1901);
                        let hp1925 = [h1901];
                        for h1902 in (rz1893.child_mask()).iter() {
                          rt.tick();
                          rz1893.descend_to_byte(h1902);
                          let hp1926 = [h1902];
                          for h1903 in (rz1893.child_mask()).iter() {
                            rt.tick();
                            rz1893.descend_to_byte(h1903);
                            let hp1927 = [h1903];
                            for h1904 in (rz1893.child_mask()).iter() {
                              rt.tick();
                              rz1893.descend_to_byte(h1904);
                              let hp1928 = [h1904];
                              let p1929 = zp::cat_path(&p1920, &rz1893.path()[3..11]);
                              for h1905 in (rz1893.child_mask()).iter() {
                                rt.tick();
                                rz1893.descend_to_byte(h1905);
                                let hp1930 = [h1905];
                                for h1906 in (rz1893.child_mask()).iter() {
                                  rt.tick();
                                  rz1893.descend_to_byte(h1906);
                                  let hp1931 = [h1906];
                                  for h1907 in (rz1893.child_mask()).iter() {
                                    rt.tick();
                                    rz1893.descend_to_byte(h1907);
                                    let hp1932 = [h1907];
                                    for h1908 in (rz1893.child_mask()).iter() {
                                      rt.tick();
                                      rz1893.descend_to_byte(h1908);
                                      let hp1933 = [h1908];
                                      for h1909 in (rz1893.child_mask()).iter() {
                                        rt.tick();
                                        rz1893.descend_to_byte(h1909);
                                        let hp1934 = [h1909];
                                        for h1910 in (rz1893.child_mask()).iter() {
                                          rt.tick();
                                          rz1893.descend_to_byte(h1910);
                                          let hp1935 = [h1910];
                                          for h1911 in (rz1893.child_mask()).iter() {
                                            rt.tick();
                                            rz1893.descend_to_byte(h1911);
                                            let hp1936 = [h1911];
                                            for h1912 in (rz1893.child_mask()).iter() {
                                              rt.tick();
                                              rz1893.descend_to_byte(h1912);
                                              let s1913 = rz1893.make_map();
                                              let hp1937 = [h1912];
                                              let p1938 = zp::cat_path(&p1929, &rz1893.path()[11..19]);
                                              let s2062 = f1943(rt, &s1913, &p1938, q1887, q1888, q1889);
                                              wz1892.join_map_into(s2062);
                                              rz1893.ascend_byte();
                                            }
                                            rz1893.ascend_byte();
                                          }
                                          rz1893.ascend_byte();
                                        }
                                        rz1893.ascend_byte();
                                      }
                                      rz1893.ascend_byte();
                                    }
                                    rz1893.ascend_byte();
                                  }
                                  rz1893.ascend_byte();
                                }
                                rz1893.ascend_byte();
                              }
                              rz1893.ascend_byte();
                            }
                            rz1893.ascend_byte();
                          }
                          rz1893.ascend_byte();
                        }
                        rz1893.ascend_byte();
                      }
                      rz1893.ascend_byte();
                    }
                    rz1893.ascend_byte();
                  }
                  rz1893.ascend_byte();
                }
                rz1893.ascend_byte();
              }
              rz1893.ascend_byte();
            }
            rz1893.ascend_byte();
          }
          rz1893.ascend_byte();
        }
      }
    }
    s1891
}

fn f2263(rt: &mut zp::Rt, q2230: &zp::Space, q2237: &[u8], q2258: &[u8], q2259: &zp::Space, q2260: &zp::Space, q2261: &zp::Space, q2262: &zp::Space) -> zp::Space {
    let mut s2264 = zp::Space::new();
    {
      let mut wz2265 = s2264.write_zipper();
      {
        let mut rz2266 = q2230.read_zipper();
        for h2267 in (rz2266.child_mask()).iter() {
          rt.tick();
          rz2266.descend_to_byte(h2267);
          let hp2269 = [h2267];
          let p2270 = zp::cat_path(q2237, &hp2269);
          for h2268 in (rz2266.child_mask()).iter() {
            rt.tick();
            let hp2271 = [h2268];
            let p2272 = zp::cat_path(&p2270, &hp2271);
            let p2273 = zp::cat_path(q2258, &p2272);
            let s2274 = zp::single(&p2273);
            let s2275 = zp::inter(&s2274, &L1);
            zp::cat_into(&mut wz2265, &s2275, q2259);
            let s2276 = zp::inter(&s2274, &L2);
            zp::cat_into(&mut wz2265, &s2276, q2260);
            let s2277 = zp::inter(&s2274, &L3);
            zp::cat_into(&mut wz2265, &s2277, q2261);
            let s2278 = zp::inter(&s2274, &L4);
            zp::cat_into(&mut wz2265, &s2278, q2262);
          }
          rz2266.ascend_byte();
        }
      }
    }
    s2264
}

fn f2206(rt: &mut zp::Rt, q2168: &zp::Space, q2174: &[u8], q2190: &[u8], q2196: &zp::Space, q2200: &zp::Space, q2203: &zp::Space, q2205: &zp::Space) -> zp::Space {
    let mut s2207 = zp::Space::new();
    {
      let mut wz2208 = s2207.write_zipper();
      {
        let mut rz2209 = q2168.read_zipper();
        for h2210 in (rz2209.child_mask()).iter() {
          rt.tick();
          rz2209.descend_to_byte(h2210);
          let hp2238 = [h2210];
          let p2239 = zp::cat_path(q2174, &hp2238);
          for h2211 in (rz2209.child_mask()).iter() {
            rt.tick();
            rz2209.descend_to_byte(h2211);
            let hp2240 = [h2211];
            let p2241 = zp::cat_path(&p2239, &hp2240);
            for h2212 in (rz2209.child_mask()).iter() {
              rt.tick();
              rz2209.descend_to_byte(h2212);
              let hp2242 = [h2212];
              let p2243 = zp::cat_path(&p2241, &hp2242);
              for h2213 in (rz2209.child_mask()).iter() {
                rt.tick();
                rz2209.descend_to_byte(h2213);
                let hp2244 = [h2213];
                let p2245 = zp::cat_path(&p2243, &hp2244);
                for h2214 in (rz2209.child_mask()).iter() {
                  rt.tick();
                  rz2209.descend_to_byte(h2214);
                  let hp2246 = [h2214];
                  let p2247 = zp::cat_path(&p2245, &hp2246);
                  let p2248 = zp::cat_path(q2190, &p2247);
                  for h2215 in (rz2209.child_mask()).iter() {
                    rt.tick();
                    rz2209.descend_to_byte(h2215);
                    let hp2249 = [h2215];
                    for h2216 in (rz2209.child_mask()).iter() {
                      rt.tick();
                      rz2209.descend_to_byte(h2216);
                      let hp2250 = [h2216];
                      for h2217 in (rz2209.child_mask()).iter() {
                        rt.tick();
                        rz2209.descend_to_byte(h2217);
                        let hp2251 = [h2217];
                        for h2218 in (rz2209.child_mask()).iter() {
                          rt.tick();
                          rz2209.descend_to_byte(h2218);
                          let hp2252 = [h2218];
                          for h2219 in (rz2209.child_mask()).iter() {
                            rt.tick();
                            rz2209.descend_to_byte(h2219);
                            let hp2253 = [h2219];
                            for h2220 in (rz2209.child_mask()).iter() {
                              rt.tick();
                              rz2209.descend_to_byte(h2220);
                              let hp2254 = [h2220];
                              for h2221 in (rz2209.child_mask()).iter() {
                                rt.tick();
                                rz2209.descend_to_byte(h2221);
                                let hp2255 = [h2221];
                                for h2222 in (rz2209.child_mask()).iter() {
                                  rt.tick();
                                  rz2209.descend_to_byte(h2222);
                                  let hp2256 = [h2222];
                                  let p2257 = zp::cat_path(&p2248, &rz2209.path()[5..13]);
                                  for h2223 in (rz2209.child_mask()).iter() {
                                    rt.tick();
                                    rz2209.descend_to_byte(h2223);
                                    let hp2231 = [h2223];
                                    for h2224 in (rz2209.child_mask()).iter() {
                                      rt.tick();
                                      rz2209.descend_to_byte(h2224);
                                      let hp2232 = [h2224];
                                      for h2225 in (rz2209.child_mask()).iter() {
                                        rt.tick();
                                        rz2209.descend_to_byte(h2225);
                                        let hp2233 = [h2225];
                                        for h2226 in (rz2209.child_mask()).iter() {
                                          rt.tick();
                                          rz2209.descend_to_byte(h2226);
                                          let hp2234 = [h2226];
                                          for h2227 in (rz2209.child_mask()).iter() {
                                            rt.tick();
                                            rz2209.descend_to_byte(h2227);
                                            let hp2235 = [h2227];
                                            for h2228 in (rz2209.child_mask()).iter() {
                                              rt.tick();
                                              rz2209.descend_to_byte(h2228);
                                              let s2229 = rz2209.make_map();
                                              let hp2236 = [h2228];
                                              let s2279 = f2263(rt, &s2229, &rz2209.path()[13..19], &p2257, q2196, q2200, q2203, q2205);
                                              wz2208.join_map_into(s2279);
                                              rz2209.ascend_byte();
                                            }
                                            rz2209.ascend_byte();
                                          }
                                          rz2209.ascend_byte();
                                        }
                                        rz2209.ascend_byte();
                                      }
                                      rz2209.ascend_byte();
                                    }
                                    rz2209.ascend_byte();
                                  }
                                  rz2209.ascend_byte();
                                }
                                rz2209.ascend_byte();
                              }
                              rz2209.ascend_byte();
                            }
                            rz2209.ascend_byte();
                          }
                          rz2209.ascend_byte();
                        }
                        rz2209.ascend_byte();
                      }
                      rz2209.ascend_byte();
                    }
                    rz2209.ascend_byte();
                  }
                  rz2209.ascend_byte();
                }
                rz2209.ascend_byte();
              }
              rz2209.ascend_byte();
            }
            rz2209.ascend_byte();
          }
          rz2209.ascend_byte();
        }
      }
    }
    s2207
}

fn f2132(rt: &mut zp::Rt, q2104: &zp::Space, q2129: &[u8], q2130: &[u8], q2131: &zp::Space) -> zp::Space {
    let mut s2133 = zp::Space::new();
    {
      let mut wz2134 = s2133.write_zipper();
      {
        let mut rz2135 = q2104.read_zipper();
        for h2136 in (rz2135.child_mask()).iter() {
          rt.tick();
          rz2135.descend_to_byte(h2136);
          let hp2144 = [h2136];
          for h2137 in (rz2135.child_mask()).iter() {
            rt.tick();
            rz2135.descend_to_byte(h2137);
            let hp2145 = [h2137];
            for h2138 in (rz2135.child_mask()).iter() {
              rt.tick();
              rz2135.descend_to_byte(h2138);
              let hp2146 = [h2138];
              for h2139 in (rz2135.child_mask()).iter() {
                rt.tick();
                rz2135.descend_to_byte(h2139);
                let hp2147 = [h2139];
                for h2140 in (rz2135.child_mask()).iter() {
                  rt.tick();
                  rz2135.descend_to_byte(h2140);
                  let hp2148 = [h2140];
                  for h2141 in (rz2135.child_mask()).iter() {
                    rt.tick();
                    rz2135.descend_to_byte(h2141);
                    let hp2149 = [h2141];
                    for h2142 in (rz2135.child_mask()).iter() {
                      rt.tick();
                      rz2135.descend_to_byte(h2142);
                      let hp2150 = [h2142];
                      for h2143 in (rz2135.child_mask()).iter() {
                        rt.tick();
                        rz2135.descend_to_byte(h2143);
                        let hp2151 = [h2143];
                        let p2152 = zp::cat_path(q2129, &rz2135.path()[0..8]);
                        let p2153 = zp::cat_path(q2130, &p2152);
                        let p2154 = zp::cat_path(&p2153, q2130);
                        rz2135.descend_to(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01");
                        let s2191 = rz2135.make_map();
                        rz2135.ascend(32);
                        rz2135.descend_to(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00");
                        let s2192 = rz2135.make_map();
                        rz2135.ascend(32);
                        let s2193 = zp::cat(&s2191, &s2192);
                        rz2135.descend_to(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01");
                        let s2194 = rz2135.make_map();
                        rz2135.ascend(32);
                        let s2195 = zp::cat(&s2193, &s2194);
                        rz2135.descend_to(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00");
                        let s2197 = rz2135.make_map();
                        rz2135.ascend(32);
                        let s2198 = zp::cat(&s2197, &s2192);
                        let s2199 = zp::cat(&s2198, &s2194);
                        let s2201 = zp::cat(&s2197, &s2191);
                        let s2202 = zp::cat(&s2201, &s2194);
                        let s2204 = zp::cat(&s2201, &s2192);
                        {
                          let mut rz2155 = q2131.read_zipper();
                          rz2155.descend_to(&p2154);
                          for h2156 in (rz2155.child_mask()).iter() {
                            rt.tick();
                            rz2155.descend_to_byte(h2156);
                            let hp2175 = [h2156];
                            for h2157 in (rz2155.child_mask()).iter() {
                              rt.tick();
                              rz2155.descend_to_byte(h2157);
                              let hp2176 = [h2157];
                              let p2177 = [h2156, h2157];
                              for h2158 in (rz2155.child_mask()).iter() {
                                rt.tick();
                                rz2155.descend_to_byte(h2158);
                                let hp2178 = [h2158];
                                let p2179 = [h2156, h2157, h2158];
                                for h2159 in (rz2155.child_mask()).iter() {
                                  rt.tick();
                                  rz2155.descend_to_byte(h2159);
                                  let hp2180 = [h2159];
                                  let p2181 = [h2156, h2157, h2158, h2159];
                                  for h2160 in (rz2155.child_mask()).iter() {
                                    rt.tick();
                                    rz2155.descend_to_byte(h2160);
                                    let hp2182 = [h2160];
                                    let p2183 = [h2156, h2157, h2158, h2159, h2160];
                                    for h2161 in (rz2155.child_mask()).iter() {
                                      rt.tick();
                                      rz2155.descend_to_byte(h2161);
                                      let hp2184 = [h2161];
                                      let p2185 = [h2156, h2157, h2158, h2159, h2160, h2161];
                                      for h2162 in (rz2155.child_mask()).iter() {
                                        rt.tick();
                                        rz2155.descend_to_byte(h2162);
                                        let hp2186 = [h2162];
                                        let p2187 = [h2156, h2157, h2158, h2159, h2160, h2161, h2162];
                                        for h2163 in (rz2155.child_mask()).iter() {
                                          rt.tick();
                                          rz2155.descend_to_byte(h2163);
                                          let hp2188 = [h2163];
                                          let p2189 = [h2156, h2157, h2158, h2159, h2160, h2161, h2162, h2163];
                                          for h2164 in (rz2155.child_mask()).iter() {
                                            rt.tick();
                                            rz2155.descend_to_byte(h2164);
                                            let hp2169 = [h2164];
                                            for h2165 in (rz2155.child_mask()).iter() {
                                              rt.tick();
                                              rz2155.descend_to_byte(h2165);
                                              let hp2170 = [h2165];
                                              let p2171 = [h2164, h2165];
                                              for h2166 in (rz2155.child_mask()).iter() {
                                                rt.tick();
                                                rz2155.descend_to_byte(h2166);
                                                let s2167 = rz2155.make_map();
                                                let hp2172 = [h2166];
                                                let p2173 = [h2164, h2165, h2166];
                                                let s2280 = f2206(rt, &s2167, &p2173, &p2189, &s2195, &s2199, &s2202, &s2204);
                                                wz2134.join_map_into(s2280);
                                                rz2155.ascend_byte();
                                              }
                                              rz2155.ascend_byte();
                                            }
                                            rz2155.ascend_byte();
                                          }
                                          rz2155.ascend_byte();
                                        }
                                        rz2155.ascend_byte();
                                      }
                                      rz2155.ascend_byte();
                                    }
                                    rz2155.ascend_byte();
                                  }
                                  rz2155.ascend_byte();
                                }
                                rz2155.ascend_byte();
                              }
                              rz2155.ascend_byte();
                            }
                            rz2155.ascend_byte();
                          }
                        }
                        rz2135.ascend_byte();
                      }
                      rz2135.ascend_byte();
                    }
                    rz2135.ascend_byte();
                  }
                  rz2135.ascend_byte();
                }
                rz2135.ascend_byte();
              }
              rz2135.ascend_byte();
            }
            rz2135.ascend_byte();
          }
          rz2135.ascend_byte();
        }
      }
    }
    s2133
}

fn f2080(rt: &mut zp::Rt, q2071: &zp::Space, q2077: &[u8], q2078: &[u8], q2079: &zp::Space) -> zp::Space {
    let mut s2081 = zp::Space::new();
    {
      let mut wz2082 = s2081.write_zipper();
      {
        let mut rz2083 = q2071.read_zipper();
        for h2084 in (rz2083.child_mask()).iter() {
          rt.tick();
          rz2083.descend_to_byte(h2084);
          let hp2105 = [h2084];
          let p2106 = zp::cat_path(q2077, &hp2105);
          for h2085 in (rz2083.child_mask()).iter() {
            rt.tick();
            rz2083.descend_to_byte(h2085);
            let hp2107 = [h2085];
            let p2108 = zp::cat_path(&p2106, &hp2107);
            for h2086 in (rz2083.child_mask()).iter() {
              rt.tick();
              rz2083.descend_to_byte(h2086);
              let hp2109 = [h2086];
              let p2110 = zp::cat_path(&p2108, &hp2109);
              for h2087 in (rz2083.child_mask()).iter() {
                rt.tick();
                rz2083.descend_to_byte(h2087);
                let hp2111 = [h2087];
                for h2088 in (rz2083.child_mask()).iter() {
                  rt.tick();
                  rz2083.descend_to_byte(h2088);
                  let hp2112 = [h2088];
                  for h2089 in (rz2083.child_mask()).iter() {
                    rt.tick();
                    rz2083.descend_to_byte(h2089);
                    let hp2113 = [h2089];
                    for h2090 in (rz2083.child_mask()).iter() {
                      rt.tick();
                      rz2083.descend_to_byte(h2090);
                      let hp2114 = [h2090];
                      for h2091 in (rz2083.child_mask()).iter() {
                        rt.tick();
                        rz2083.descend_to_byte(h2091);
                        let hp2115 = [h2091];
                        for h2092 in (rz2083.child_mask()).iter() {
                          rt.tick();
                          rz2083.descend_to_byte(h2092);
                          let hp2116 = [h2092];
                          for h2093 in (rz2083.child_mask()).iter() {
                            rt.tick();
                            rz2083.descend_to_byte(h2093);
                            let hp2117 = [h2093];
                            for h2094 in (rz2083.child_mask()).iter() {
                              rt.tick();
                              rz2083.descend_to_byte(h2094);
                              let hp2118 = [h2094];
                              let p2119 = zp::cat_path(&p2110, &rz2083.path()[3..11]);
                              for h2095 in (rz2083.child_mask()).iter() {
                                rt.tick();
                                rz2083.descend_to_byte(h2095);
                                let hp2120 = [h2095];
                                for h2096 in (rz2083.child_mask()).iter() {
                                  rt.tick();
                                  rz2083.descend_to_byte(h2096);
                                  let hp2121 = [h2096];
                                  for h2097 in (rz2083.child_mask()).iter() {
                                    rt.tick();
                                    rz2083.descend_to_byte(h2097);
                                    let hp2122 = [h2097];
                                    for h2098 in (rz2083.child_mask()).iter() {
                                      rt.tick();
                                      rz2083.descend_to_byte(h2098);
                                      let hp2123 = [h2098];
                                      for h2099 in (rz2083.child_mask()).iter() {
                                        rt.tick();
                                        rz2083.descend_to_byte(h2099);
                                        let hp2124 = [h2099];
                                        for h2100 in (rz2083.child_mask()).iter() {
                                          rt.tick();
                                          rz2083.descend_to_byte(h2100);
                                          let hp2125 = [h2100];
                                          for h2101 in (rz2083.child_mask()).iter() {
                                            rt.tick();
                                            rz2083.descend_to_byte(h2101);
                                            let hp2126 = [h2101];
                                            for h2102 in (rz2083.child_mask()).iter() {
                                              rt.tick();
                                              rz2083.descend_to_byte(h2102);
                                              let s2103 = rz2083.make_map();
                                              let hp2127 = [h2102];
                                              let p2128 = zp::cat_path(&p2119, &rz2083.path()[11..19]);
                                              let s2281 = f2132(rt, &s2103, &p2128, q2078, q2079);
                                              wz2082.join_map_into(s2281);
                                              rz2083.ascend_byte();
                                            }
                                            rz2083.ascend_byte();
                                          }
                                          rz2083.ascend_byte();
                                        }
                                        rz2083.ascend_byte();
                                      }
                                      rz2083.ascend_byte();
                                    }
                                    rz2083.ascend_byte();
                                  }
                                  rz2083.ascend_byte();
                                }
                                rz2083.ascend_byte();
                              }
                              rz2083.ascend_byte();
                            }
                            rz2083.ascend_byte();
                          }
                          rz2083.ascend_byte();
                        }
                        rz2083.ascend_byte();
                      }
                      rz2083.ascend_byte();
                    }
                    rz2083.ascend_byte();
                  }
                  rz2083.ascend_byte();
                }
                rz2083.ascend_byte();
              }
              rz2083.ascend_byte();
            }
            rz2083.ascend_byte();
          }
          rz2083.ascend_byte();
        }
      }
    }
    s2081
}

fn f739(rt: &mut zp::Rt, q706: &zp::Space, q709: &[u8], q726: &[u8], q731: &[u8], q732: &zp::Space, q733: &zp::Space, q734: &zp::Space, q735: &zp::Space, q736: &zp::Space, q737: &[u8], q738: &zp::Space) -> zp::Space {
    let mut s740 = zp::Space::new();
    {
      let mut wz741 = s740.write_zipper();
      {
        let mut rz742 = q706.read_zipper();
        for h743 in (rz742.child_mask()).iter() {
          rt.tick();
          rz742.descend_to_byte(h743);
          let hp761 = [h743];
          let p762 = zp::cat_path(q709, &hp761);
          for h744 in (rz742.child_mask()).iter() {
            rt.tick();
            rz742.descend_to_byte(h744);
            let hp763 = [h744];
            let p764 = zp::cat_path(&p762, &hp763);
            for h745 in (rz742.child_mask()).iter() {
              rt.tick();
              rz742.descend_to_byte(h745);
              let hp765 = [h745];
              let p766 = zp::cat_path(&p764, &hp765);
              for h746 in (rz742.child_mask()).iter() {
                rt.tick();
                rz742.descend_to_byte(h746);
                let hp767 = [h746];
                let p768 = zp::cat_path(&p766, &hp767);
                for h747 in (rz742.child_mask()).iter() {
                  rt.tick();
                  rz742.descend_to_byte(h747);
                  let hp769 = [h747];
                  let p770 = zp::cat_path(&p768, &hp769);
                  for h748 in (rz742.child_mask()).iter() {
                    rt.tick();
                    rz742.descend_to_byte(h748);
                    let hp771 = [h748];
                    let p772 = zp::cat_path(&p770, &hp771);
                    let p773 = zp::cat_path(q726, &p772);
                    for h749 in (rz742.child_mask()).iter() {
                      rt.tick();
                      rz742.descend_to_byte(h749);
                      let hp774 = [h749];
                      for h750 in (rz742.child_mask()).iter() {
                        rt.tick();
                        rz742.descend_to_byte(h750);
                        let hp775 = [h750];
                        for h751 in (rz742.child_mask()).iter() {
                          rt.tick();
                          rz742.descend_to_byte(h751);
                          let hp776 = [h751];
                          for h752 in (rz742.child_mask()).iter() {
                            rt.tick();
                            rz742.descend_to_byte(h752);
                            let hp777 = [h752];
                            for h753 in (rz742.child_mask()).iter() {
                              rt.tick();
                              rz742.descend_to_byte(h753);
                              let hp778 = [h753];
                              for h754 in (rz742.child_mask()).iter() {
                                rt.tick();
                                rz742.descend_to_byte(h754);
                                let hp779 = [h754];
                                for h755 in (rz742.child_mask()).iter() {
                                  rt.tick();
                                  rz742.descend_to_byte(h755);
                                  let hp780 = [h755];
                                  for h756 in (rz742.child_mask()).iter() {
                                    rt.tick();
                                    let hp781 = [h756];
                                    let p782 = [h749, h750, h751, h752, h753, h754, h755, h756];
                                    let p783 = zp::cat_path(&p773, &p782);
                                    let p784 = zp::cat_path(q731, &p783);
                                    let s785 = zp::single(&p784);
                                    let mut s759 = zp::Space::new();
                                    {
                                      let mut wz760 = s759.write_zipper();
                                      {
                                        let mut rz786 = s785.read_zipper();
                                        for h787 in (rz786.child_mask()).iter() {
                                          rt.tick();
                                          rz786.descend_to_byte(h787);
                                          let hp794 = [h787];
                                          for h788 in (rz786.child_mask()).iter() {
                                            rt.tick();
                                            rz786.descend_to_byte(h788);
                                            let hp795 = [h788];
                                            for h789 in (rz786.child_mask()).iter() {
                                              rt.tick();
                                              rz786.descend_to_byte(h789);
                                              let hp796 = [h789];
                                              for h790 in (rz786.child_mask()).iter() {
                                                rt.tick();
                                                rz786.descend_to_byte(h790);
                                                let hp797 = [h790];
                                                for h791 in (rz786.child_mask()).iter() {
                                                rt.tick();
                                                rz786.descend_to_byte(h791);
                                                let s792 = rz786.make_map();
                                                let hp798 = [h791];
                                                let s1054 = f800(rt, &s792, &rz786.path()[0..5]);
                                                wz760.join_map_into(s1054);
                                                rz786.ascend_byte();
                                                }
                                                rz786.ascend_byte();
                                              }
                                              rz786.ascend_byte();
                                            }
                                            rz786.ascend_byte();
                                          }
                                          rz786.ascend_byte();
                                        }
                                      }
                                    }
                                    let s1055 = zp::cat(q732, &s759);
                                    let mut s1056 = zp::Space::new();
                                    {
                                      let mut wz1057 = s1056.write_zipper();
                                      {
                                        let mut rz1058 = s785.read_zipper();
                                        for h1059 in (rz1058.child_mask()).iter() {
                                          rt.tick();
                                          rz1058.descend_to_byte(h1059);
                                          let hp1066 = [h1059];
                                          for h1060 in (rz1058.child_mask()).iter() {
                                            rt.tick();
                                            rz1058.descend_to_byte(h1060);
                                            let hp1067 = [h1060];
                                            for h1061 in (rz1058.child_mask()).iter() {
                                              rt.tick();
                                              rz1058.descend_to_byte(h1061);
                                              let hp1068 = [h1061];
                                              for h1062 in (rz1058.child_mask()).iter() {
                                                rt.tick();
                                                rz1058.descend_to_byte(h1062);
                                                let hp1069 = [h1062];
                                                for h1063 in (rz1058.child_mask()).iter() {
                                                rt.tick();
                                                rz1058.descend_to_byte(h1063);
                                                let s1064 = rz1058.make_map();
                                                let hp1070 = [h1063];
                                                let s1326 = f1072(rt, &s1064, &rz1058.path()[0..5]);
                                                wz1057.join_map_into(s1326);
                                                rz1058.ascend_byte();
                                                }
                                                rz1058.ascend_byte();
                                              }
                                              rz1058.ascend_byte();
                                            }
                                            rz1058.ascend_byte();
                                          }
                                          rz1058.ascend_byte();
                                        }
                                      }
                                    }
                                    let s1327 = zp::cat(q733, &s1056);
                                    let mut s1328 = zp::Space::new();
                                    {
                                      let mut wz1329 = s1328.write_zipper();
                                      {
                                        let mut rz1330 = s785.read_zipper();
                                        for h1331 in (rz1330.child_mask()).iter() {
                                          rt.tick();
                                          rz1330.descend_to_byte(h1331);
                                          let hp1338 = [h1331];
                                          for h1332 in (rz1330.child_mask()).iter() {
                                            rt.tick();
                                            rz1330.descend_to_byte(h1332);
                                            let hp1339 = [h1332];
                                            for h1333 in (rz1330.child_mask()).iter() {
                                              rt.tick();
                                              rz1330.descend_to_byte(h1333);
                                              let hp1340 = [h1333];
                                              for h1334 in (rz1330.child_mask()).iter() {
                                                rt.tick();
                                                rz1330.descend_to_byte(h1334);
                                                let hp1341 = [h1334];
                                                for h1335 in (rz1330.child_mask()).iter() {
                                                rt.tick();
                                                rz1330.descend_to_byte(h1335);
                                                let s1336 = rz1330.make_map();
                                                let hp1342 = [h1335];
                                                let s1598 = f1344(rt, &s1336, &rz1330.path()[0..5]);
                                                wz1329.join_map_into(s1598);
                                                rz1330.ascend_byte();
                                                }
                                                rz1330.ascend_byte();
                                              }
                                              rz1330.ascend_byte();
                                            }
                                            rz1330.ascend_byte();
                                          }
                                          rz1330.ascend_byte();
                                        }
                                      }
                                    }
                                    let s1599 = zp::cat(q734, &s1328);
                                    let mut s1600 = zp::Space::new();
                                    {
                                      let mut wz1601 = s1600.write_zipper();
                                      {
                                        let mut rz1602 = s785.read_zipper();
                                        for h1603 in (rz1602.child_mask()).iter() {
                                          rt.tick();
                                          rz1602.descend_to_byte(h1603);
                                          let hp1610 = [h1603];
                                          for h1604 in (rz1602.child_mask()).iter() {
                                            rt.tick();
                                            rz1602.descend_to_byte(h1604);
                                            let hp1611 = [h1604];
                                            for h1605 in (rz1602.child_mask()).iter() {
                                              rt.tick();
                                              rz1602.descend_to_byte(h1605);
                                              let hp1612 = [h1605];
                                              for h1606 in (rz1602.child_mask()).iter() {
                                                rt.tick();
                                                rz1602.descend_to_byte(h1606);
                                                let hp1613 = [h1606];
                                                for h1607 in (rz1602.child_mask()).iter() {
                                                rt.tick();
                                                rz1602.descend_to_byte(h1607);
                                                let s1608 = rz1602.make_map();
                                                let hp1614 = [h1607];
                                                let s1870 = f1616(rt, &s1608, &rz1602.path()[0..5]);
                                                wz1601.join_map_into(s1870);
                                                rz1602.ascend_byte();
                                                }
                                                rz1602.ascend_byte();
                                              }
                                              rz1602.ascend_byte();
                                            }
                                            rz1602.ascend_byte();
                                          }
                                          rz1602.ascend_byte();
                                        }
                                      }
                                    }
                                    let s1871 = zp::cat(q735, &s1600);
                                    let mut s1872 = s1055.clone();
                                    zp::grow(&mut s1872, s1327.clone());
                                    zp::grow(&mut s1872, s1599.clone());
                                    zp::grow(&mut s1872, s1871.clone());
                                    let mut s757 = zp::Space::new();
                                    {
                                      let mut wz758 = s757.write_zipper();
                                      {
                                        let mut rz1873 = s1872.read_zipper();
                                        for h1874 in (rz1873.child_mask()).iter() {
                                          rt.tick();
                                          rz1873.descend_to_byte(h1874);
                                          let hp1881 = [h1874];
                                          for h1875 in (rz1873.child_mask()).iter() {
                                            rt.tick();
                                            rz1873.descend_to_byte(h1875);
                                            let hp1882 = [h1875];
                                            for h1876 in (rz1873.child_mask()).iter() {
                                              rt.tick();
                                              rz1873.descend_to_byte(h1876);
                                              let hp1883 = [h1876];
                                              for h1877 in (rz1873.child_mask()).iter() {
                                                rt.tick();
                                                rz1873.descend_to_byte(h1877);
                                                let hp1884 = [h1877];
                                                for h1878 in (rz1873.child_mask()).iter() {
                                                rt.tick();
                                                rz1873.descend_to_byte(h1878);
                                                let s1879 = rz1873.make_map();
                                                let hp1885 = [h1878];
                                                let s2063 = f1890(rt, &s1879, &rz1873.path()[0..5], q736, q738, q737);
                                                wz758.join_map_into(s2063);
                                                rz1873.ascend_byte();
                                                }
                                                rz1873.ascend_byte();
                                              }
                                              rz1873.ascend_byte();
                                            }
                                            rz1873.ascend_byte();
                                          }
                                          rz1873.ascend_byte();
                                        }
                                      }
                                    }
                                    {
                                      let mut rz2064 = s757.read_zipper();
                                      for h2065 in (rz2064.child_mask()).iter() {
                                        rt.tick();
                                        rz2064.descend_to_byte(h2065);
                                        let hp2072 = [h2065];
                                        for h2066 in (rz2064.child_mask()).iter() {
                                          rt.tick();
                                          rz2064.descend_to_byte(h2066);
                                          let hp2073 = [h2066];
                                          for h2067 in (rz2064.child_mask()).iter() {
                                            rt.tick();
                                            rz2064.descend_to_byte(h2067);
                                            let hp2074 = [h2067];
                                            for h2068 in (rz2064.child_mask()).iter() {
                                              rt.tick();
                                              rz2064.descend_to_byte(h2068);
                                              let hp2075 = [h2068];
                                              for h2069 in (rz2064.child_mask()).iter() {
                                                rt.tick();
                                                rz2064.descend_to_byte(h2069);
                                                let s2070 = rz2064.make_map();
                                                let hp2076 = [h2069];
                                                let s2282 = f2080(rt, &s2070, &rz2064.path()[0..5], q737, q738);
                                                wz741.join_map_into(s2282);
                                                rz2064.ascend_byte();
                                              }
                                              rz2064.ascend_byte();
                                            }
                                            rz2064.ascend_byte();
                                          }
                                          rz2064.ascend_byte();
                                        }
                                        rz2064.ascend_byte();
                                      }
                                    }
                                  }
                                  rz742.ascend_byte();
                                }
                                rz742.ascend_byte();
                              }
                              rz742.ascend_byte();
                            }
                            rz742.ascend_byte();
                          }
                          rz742.ascend_byte();
                        }
                        rz742.ascend_byte();
                      }
                      rz742.ascend_byte();
                    }
                    rz742.ascend_byte();
                  }
                  rz742.ascend_byte();
                }
                rz742.ascend_byte();
              }
              rz742.ascend_byte();
            }
            rz742.ascend_byte();
          }
          rz742.ascend_byte();
        }
      }
    }
    s740
}

fn f682(rt: &mut zp::Rt, q646: &zp::Space, q654: &[u8], q673: &[u8], q674: &[u8], q675: &zp::Space, q676: &zp::Space, q677: &zp::Space, q678: &zp::Space, q679: &zp::Space, q680: &[u8], q681: &zp::Space) -> zp::Space {
    let mut s683 = zp::Space::new();
    {
      let mut wz684 = s683.write_zipper();
      {
        let mut rz685 = q646.read_zipper();
        for h686 in (rz685.child_mask()).iter() {
          rt.tick();
          rz685.descend_to_byte(h686);
          let hp727 = [h686];
          let p728 = zp::cat_path(q654, &hp727);
          let p729 = zp::cat_path(q673, &p728);
          let p730 = zp::cat_path(q674, &p729);
          for h687 in (rz685.child_mask()).iter() {
            rt.tick();
            rz685.descend_to_byte(h687);
            let hp710 = [h687];
            for h688 in (rz685.child_mask()).iter() {
              rt.tick();
              rz685.descend_to_byte(h688);
              let hp711 = [h688];
              for h689 in (rz685.child_mask()).iter() {
                rt.tick();
                rz685.descend_to_byte(h689);
                let hp712 = [h689];
                for h690 in (rz685.child_mask()).iter() {
                  rt.tick();
                  rz685.descend_to_byte(h690);
                  let hp713 = [h690];
                  for h691 in (rz685.child_mask()).iter() {
                    rt.tick();
                    rz685.descend_to_byte(h691);
                    let hp714 = [h691];
                    for h692 in (rz685.child_mask()).iter() {
                      rt.tick();
                      rz685.descend_to_byte(h692);
                      let hp715 = [h692];
                      for h693 in (rz685.child_mask()).iter() {
                        rt.tick();
                        rz685.descend_to_byte(h693);
                        let hp716 = [h693];
                        for h694 in (rz685.child_mask()).iter() {
                          rt.tick();
                          rz685.descend_to_byte(h694);
                          let hp717 = [h694];
                          for h695 in (rz685.child_mask()).iter() {
                            rt.tick();
                            rz685.descend_to_byte(h695);
                            let hp718 = [h695];
                            for h696 in (rz685.child_mask()).iter() {
                              rt.tick();
                              rz685.descend_to_byte(h696);
                              let hp719 = [h696];
                              for h697 in (rz685.child_mask()).iter() {
                                rt.tick();
                                rz685.descend_to_byte(h697);
                                let hp720 = [h697];
                                for h698 in (rz685.child_mask()).iter() {
                                  rt.tick();
                                  rz685.descend_to_byte(h698);
                                  let hp721 = [h698];
                                  for h699 in (rz685.child_mask()).iter() {
                                    rt.tick();
                                    rz685.descend_to_byte(h699);
                                    let hp722 = [h699];
                                    for h700 in (rz685.child_mask()).iter() {
                                      rt.tick();
                                      rz685.descend_to_byte(h700);
                                      let hp723 = [h700];
                                      for h701 in (rz685.child_mask()).iter() {
                                        rt.tick();
                                        rz685.descend_to_byte(h701);
                                        let hp724 = [h701];
                                        for h702 in (rz685.child_mask()).iter() {
                                          rt.tick();
                                          rz685.descend_to_byte(h702);
                                          let hp725 = [h702];
                                          for h703 in (rz685.child_mask()).iter() {
                                            rt.tick();
                                            rz685.descend_to_byte(h703);
                                            let hp707 = [h703];
                                            for h704 in (rz685.child_mask()).iter() {
                                              rt.tick();
                                              rz685.descend_to_byte(h704);
                                              let s705 = rz685.make_map();
                                              let hp708 = [h704];
                                              let s2283 = f739(rt, &s705, &rz685.path()[17..19], &rz685.path()[1..17], &p730, q675, q676, q677, q678, q679, q680, q681);
                                              wz684.join_map_into(s2283);
                                              rz685.ascend_byte();
                                            }
                                            rz685.ascend_byte();
                                          }
                                          rz685.ascend_byte();
                                        }
                                        rz685.ascend_byte();
                                      }
                                      rz685.ascend_byte();
                                    }
                                    rz685.ascend_byte();
                                  }
                                  rz685.ascend_byte();
                                }
                                rz685.ascend_byte();
                              }
                              rz685.ascend_byte();
                            }
                            rz685.ascend_byte();
                          }
                          rz685.ascend_byte();
                        }
                        rz685.ascend_byte();
                      }
                      rz685.ascend_byte();
                    }
                    rz685.ascend_byte();
                  }
                  rz685.ascend_byte();
                }
                rz685.ascend_byte();
              }
              rz685.ascend_byte();
            }
            rz685.ascend_byte();
          }
          rz685.ascend_byte();
        }
      }
    }
    s683
}

fn f622(rt: &mut zp::Rt, q584: &zp::Space, q589: &[u8], q598: &[u8], q614: &[u8], q615: &zp::Space, q616: &zp::Space, q617: &zp::Space, q618: &zp::Space, q619: &zp::Space, q620: &[u8], q621: &zp::Space) -> zp::Space {
    let mut s623 = zp::Space::new();
    {
      let mut wz624 = s623.write_zipper();
      {
        let mut rz625 = q584.read_zipper();
        for h626 in (rz625.child_mask()).iter() {
          rt.tick();
          rz625.descend_to_byte(h626);
          let hp655 = [h626];
          let p656 = zp::cat_path(q589, &hp655);
          for h627 in (rz625.child_mask()).iter() {
            rt.tick();
            rz625.descend_to_byte(h627);
            let hp657 = [h627];
            let p658 = zp::cat_path(&p656, &hp657);
            for h628 in (rz625.child_mask()).iter() {
              rt.tick();
              rz625.descend_to_byte(h628);
              let hp659 = [h628];
              let p660 = zp::cat_path(&p658, &hp659);
              for h629 in (rz625.child_mask()).iter() {
                rt.tick();
                rz625.descend_to_byte(h629);
                let hp661 = [h629];
                let p662 = zp::cat_path(&p660, &hp661);
                let p663 = zp::cat_path(q598, &p662);
                for h630 in (rz625.child_mask()).iter() {
                  rt.tick();
                  rz625.descend_to_byte(h630);
                  let hp664 = [h630];
                  for h631 in (rz625.child_mask()).iter() {
                    rt.tick();
                    rz625.descend_to_byte(h631);
                    let hp665 = [h631];
                    for h632 in (rz625.child_mask()).iter() {
                      rt.tick();
                      rz625.descend_to_byte(h632);
                      let hp666 = [h632];
                      for h633 in (rz625.child_mask()).iter() {
                        rt.tick();
                        rz625.descend_to_byte(h633);
                        let hp667 = [h633];
                        for h634 in (rz625.child_mask()).iter() {
                          rt.tick();
                          rz625.descend_to_byte(h634);
                          let hp668 = [h634];
                          for h635 in (rz625.child_mask()).iter() {
                            rt.tick();
                            rz625.descend_to_byte(h635);
                            let hp669 = [h635];
                            for h636 in (rz625.child_mask()).iter() {
                              rt.tick();
                              rz625.descend_to_byte(h636);
                              let hp670 = [h636];
                              for h637 in (rz625.child_mask()).iter() {
                                rt.tick();
                                rz625.descend_to_byte(h637);
                                let hp671 = [h637];
                                let p672 = zp::cat_path(&p663, &rz625.path()[4..12]);
                                for h638 in (rz625.child_mask()).iter() {
                                  rt.tick();
                                  rz625.descend_to_byte(h638);
                                  let hp647 = [h638];
                                  for h639 in (rz625.child_mask()).iter() {
                                    rt.tick();
                                    rz625.descend_to_byte(h639);
                                    let hp648 = [h639];
                                    for h640 in (rz625.child_mask()).iter() {
                                      rt.tick();
                                      rz625.descend_to_byte(h640);
                                      let hp649 = [h640];
                                      for h641 in (rz625.child_mask()).iter() {
                                        rt.tick();
                                        rz625.descend_to_byte(h641);
                                        let hp650 = [h641];
                                        for h642 in (rz625.child_mask()).iter() {
                                          rt.tick();
                                          rz625.descend_to_byte(h642);
                                          let hp651 = [h642];
                                          for h643 in (rz625.child_mask()).iter() {
                                            rt.tick();
                                            rz625.descend_to_byte(h643);
                                            let hp652 = [h643];
                                            for h644 in (rz625.child_mask()).iter() {
                                              rt.tick();
                                              rz625.descend_to_byte(h644);
                                              let s645 = rz625.make_map();
                                              let hp653 = [h644];
                                              let s2284 = f682(rt, &s645, &rz625.path()[12..19], &p672, q614, q615, q616, q617, q618, q619, q620, q621);
                                              wz624.join_map_into(s2284);
                                              rz625.ascend_byte();
                                            }
                                            rz625.ascend_byte();
                                          }
                                          rz625.ascend_byte();
                                        }
                                        rz625.ascend_byte();
                                      }
                                      rz625.ascend_byte();
                                    }
                                    rz625.ascend_byte();
                                  }
                                  rz625.ascend_byte();
                                }
                                rz625.ascend_byte();
                              }
                              rz625.ascend_byte();
                            }
                            rz625.ascend_byte();
                          }
                          rz625.ascend_byte();
                        }
                        rz625.ascend_byte();
                      }
                      rz625.ascend_byte();
                    }
                    rz625.ascend_byte();
                  }
                  rz625.ascend_byte();
                }
                rz625.ascend_byte();
              }
              rz625.ascend_byte();
            }
            rz625.ascend_byte();
          }
          rz625.ascend_byte();
        }
      }
    }
    s623
}

fn f560(rt: &mut zp::Rt, q527: &zp::Space, q529: &[u8], q552: &[u8], q553: &zp::Space, q554: &zp::Space, q555: &zp::Space, q556: &zp::Space, q557: &zp::Space, q558: &[u8], q559: &zp::Space) -> zp::Space {
    let mut s561 = zp::Space::new();
    {
      let mut wz562 = s561.write_zipper();
      {
        let mut rz563 = q527.read_zipper();
        for h564 in (rz563.child_mask()).iter() {
          rt.tick();
          rz563.descend_to_byte(h564);
          let hp599 = [h564];
          let p600 = zp::cat_path(q529, &hp599);
          for h565 in (rz563.child_mask()).iter() {
            rt.tick();
            rz563.descend_to_byte(h565);
            let hp601 = [h565];
            let p602 = zp::cat_path(&p600, &hp601);
            for h566 in (rz563.child_mask()).iter() {
              rt.tick();
              rz563.descend_to_byte(h566);
              let hp603 = [h566];
              let p604 = zp::cat_path(&p602, &hp603);
              for h567 in (rz563.child_mask()).iter() {
                rt.tick();
                rz563.descend_to_byte(h567);
                let hp605 = [h567];
                let p606 = zp::cat_path(&p604, &hp605);
                for h568 in (rz563.child_mask()).iter() {
                  rt.tick();
                  rz563.descend_to_byte(h568);
                  let hp607 = [h568];
                  let p608 = zp::cat_path(&p606, &hp607);
                  for h569 in (rz563.child_mask()).iter() {
                    rt.tick();
                    rz563.descend_to_byte(h569);
                    let hp609 = [h569];
                    let p610 = zp::cat_path(&p608, &hp609);
                    for h570 in (rz563.child_mask()).iter() {
                      rt.tick();
                      rz563.descend_to_byte(h570);
                      let hp611 = [h570];
                      let p612 = zp::cat_path(&p610, &hp611);
                      let p613 = zp::cat_path(q552, &p612);
                      for h571 in (rz563.child_mask()).iter() {
                        rt.tick();
                        rz563.descend_to_byte(h571);
                        let hp590 = [h571];
                        for h572 in (rz563.child_mask()).iter() {
                          rt.tick();
                          rz563.descend_to_byte(h572);
                          let hp591 = [h572];
                          for h573 in (rz563.child_mask()).iter() {
                            rt.tick();
                            rz563.descend_to_byte(h573);
                            let hp592 = [h573];
                            for h574 in (rz563.child_mask()).iter() {
                              rt.tick();
                              rz563.descend_to_byte(h574);
                              let hp593 = [h574];
                              for h575 in (rz563.child_mask()).iter() {
                                rt.tick();
                                rz563.descend_to_byte(h575);
                                let hp594 = [h575];
                                for h576 in (rz563.child_mask()).iter() {
                                  rt.tick();
                                  rz563.descend_to_byte(h576);
                                  let hp595 = [h576];
                                  for h577 in (rz563.child_mask()).iter() {
                                    rt.tick();
                                    rz563.descend_to_byte(h577);
                                    let hp596 = [h577];
                                    for h578 in (rz563.child_mask()).iter() {
                                      rt.tick();
                                      rz563.descend_to_byte(h578);
                                      let hp597 = [h578];
                                      for h579 in (rz563.child_mask()).iter() {
                                        rt.tick();
                                        rz563.descend_to_byte(h579);
                                        let hp585 = [h579];
                                        for h580 in (rz563.child_mask()).iter() {
                                          rt.tick();
                                          rz563.descend_to_byte(h580);
                                          let hp586 = [h580];
                                          for h581 in (rz563.child_mask()).iter() {
                                            rt.tick();
                                            rz563.descend_to_byte(h581);
                                            let hp587 = [h581];
                                            for h582 in (rz563.child_mask()).iter() {
                                              rt.tick();
                                              rz563.descend_to_byte(h582);
                                              let s583 = rz563.make_map();
                                              let hp588 = [h582];
                                              let s2285 = f622(rt, &s583, &rz563.path()[15..19], &rz563.path()[7..15], &p613, q553, q554, q555, q556, q557, q558, q559);
                                              wz562.join_map_into(s2285);
                                              rz563.ascend_byte();
                                            }
                                            rz563.ascend_byte();
                                          }
                                          rz563.ascend_byte();
                                        }
                                        rz563.ascend_byte();
                                      }
                                      rz563.ascend_byte();
                                    }
                                    rz563.ascend_byte();
                                  }
                                  rz563.ascend_byte();
                                }
                                rz563.ascend_byte();
                              }
                              rz563.ascend_byte();
                            }
                            rz563.ascend_byte();
                          }
                          rz563.ascend_byte();
                        }
                        rz563.ascend_byte();
                      }
                      rz563.ascend_byte();
                    }
                    rz563.ascend_byte();
                  }
                  rz563.ascend_byte();
                }
                rz563.ascend_byte();
              }
              rz563.ascend_byte();
            }
            rz563.ascend_byte();
          }
          rz563.ascend_byte();
        }
      }
    }
    s561
}

fn f503(rt: &mut zp::Rt, q334: &zp::Space, q341: &[u8], q396: &zp::Space, q430: &zp::Space, q464: &zp::Space, q498: &zp::Space, q500: &zp::Space, q501: &[u8], q502: &zp::Space) -> zp::Space {
    let mut s504 = zp::Space::new();
    {
      let mut wz505 = s504.write_zipper();
      {
        let mut rz506 = q334.read_zipper();
        for h507 in (rz506.child_mask()).iter() {
          rt.tick();
          rz506.descend_to_byte(h507);
          let hp530 = [h507];
          let p531 = zp::cat_path(q341, &hp530);
          for h508 in (rz506.child_mask()).iter() {
            rt.tick();
            rz506.descend_to_byte(h508);
            let hp532 = [h508];
            let p533 = zp::cat_path(&p531, &hp532);
            for h509 in (rz506.child_mask()).iter() {
              rt.tick();
              rz506.descend_to_byte(h509);
              let hp534 = [h509];
              for h510 in (rz506.child_mask()).iter() {
                rt.tick();
                rz506.descend_to_byte(h510);
                let hp535 = [h510];
                for h511 in (rz506.child_mask()).iter() {
                  rt.tick();
                  rz506.descend_to_byte(h511);
                  let hp536 = [h511];
                  for h512 in (rz506.child_mask()).iter() {
                    rt.tick();
                    rz506.descend_to_byte(h512);
                    let hp537 = [h512];
                    for h513 in (rz506.child_mask()).iter() {
                      rt.tick();
                      rz506.descend_to_byte(h513);
                      let hp538 = [h513];
                      for h514 in (rz506.child_mask()).iter() {
                        rt.tick();
                        rz506.descend_to_byte(h514);
                        let hp539 = [h514];
                        for h515 in (rz506.child_mask()).iter() {
                          rt.tick();
                          rz506.descend_to_byte(h515);
                          let hp540 = [h515];
                          for h516 in (rz506.child_mask()).iter() {
                            rt.tick();
                            rz506.descend_to_byte(h516);
                            let hp541 = [h516];
                            let p542 = zp::cat_path(&p533, &rz506.path()[2..10]);
                            for h517 in (rz506.child_mask()).iter() {
                              rt.tick();
                              rz506.descend_to_byte(h517);
                              let hp543 = [h517];
                              for h518 in (rz506.child_mask()).iter() {
                                rt.tick();
                                rz506.descend_to_byte(h518);
                                let hp544 = [h518];
                                for h519 in (rz506.child_mask()).iter() {
                                  rt.tick();
                                  rz506.descend_to_byte(h519);
                                  let hp545 = [h519];
                                  for h520 in (rz506.child_mask()).iter() {
                                    rt.tick();
                                    rz506.descend_to_byte(h520);
                                    let hp546 = [h520];
                                    for h521 in (rz506.child_mask()).iter() {
                                      rt.tick();
                                      rz506.descend_to_byte(h521);
                                      let hp547 = [h521];
                                      for h522 in (rz506.child_mask()).iter() {
                                        rt.tick();
                                        rz506.descend_to_byte(h522);
                                        let hp548 = [h522];
                                        for h523 in (rz506.child_mask()).iter() {
                                          rt.tick();
                                          rz506.descend_to_byte(h523);
                                          let hp549 = [h523];
                                          for h524 in (rz506.child_mask()).iter() {
                                            rt.tick();
                                            rz506.descend_to_byte(h524);
                                            let hp550 = [h524];
                                            let p551 = zp::cat_path(&p542, &rz506.path()[10..18]);
                                            for h525 in (rz506.child_mask()).iter() {
                                              rt.tick();
                                              rz506.descend_to_byte(h525);
                                              let s526 = rz506.make_map();
                                              let hp528 = [h525];
                                              let s2286 = f560(rt, &s526, &hp528, &p551, q396, q430, q464, q498, q500, q501, q502);
                                              wz505.join_map_into(s2286);
                                              rz506.ascend_byte();
                                            }
                                            rz506.ascend_byte();
                                          }
                                          rz506.ascend_byte();
                                        }
                                        rz506.ascend_byte();
                                      }
                                      rz506.ascend_byte();
                                    }
                                    rz506.ascend_byte();
                                  }
                                  rz506.ascend_byte();
                                }
                                rz506.ascend_byte();
                              }
                              rz506.ascend_byte();
                            }
                            rz506.ascend_byte();
                          }
                          rz506.ascend_byte();
                        }
                        rz506.ascend_byte();
                      }
                      rz506.ascend_byte();
                    }
                    rz506.ascend_byte();
                  }
                  rz506.ascend_byte();
                }
                rz506.ascend_byte();
              }
              rz506.ascend_byte();
            }
            rz506.ascend_byte();
          }
          rz506.ascend_byte();
        }
      }
    }
    s504
}

fn f310(rt: &mut zp::Rt, q28: &zp::Space, q32: &[u8], q49: &[u8], q309: &zp::Space) -> zp::Space {
    let mut s311 = zp::Space::new();
    {
      let mut wz312 = s311.write_zipper();
      {
        let mut rz313 = q28.read_zipper();
        for h314 in (rz313.child_mask()).iter() {
          rt.tick();
          rz313.descend_to_byte(h314);
          let hp342 = [h314];
          let p343 = zp::cat_path(q32, &hp342);
          for h315 in (rz313.child_mask()).iter() {
            rt.tick();
            rz313.descend_to_byte(h315);
            let hp344 = [h315];
            let p345 = zp::cat_path(&p343, &hp344);
            for h316 in (rz313.child_mask()).iter() {
              rt.tick();
              rz313.descend_to_byte(h316);
              let hp346 = [h316];
              let p347 = zp::cat_path(&p345, &hp346);
              for h317 in (rz313.child_mask()).iter() {
                rt.tick();
                rz313.descend_to_byte(h317);
                let hp348 = [h317];
                let p349 = zp::cat_path(&p347, &hp348);
                for h318 in (rz313.child_mask()).iter() {
                  rt.tick();
                  rz313.descend_to_byte(h318);
                  let hp350 = [h318];
                  let p351 = zp::cat_path(&p349, &hp350);
                  let p352 = zp::cat_path(q49, &p351);
                  for h319 in (rz313.child_mask()).iter() {
                    rt.tick();
                    rz313.descend_to_byte(h319);
                    let hp353 = [h319];
                    for h320 in (rz313.child_mask()).iter() {
                      rt.tick();
                      rz313.descend_to_byte(h320);
                      let hp354 = [h320];
                      for h321 in (rz313.child_mask()).iter() {
                        rt.tick();
                        rz313.descend_to_byte(h321);
                        let hp355 = [h321];
                        for h322 in (rz313.child_mask()).iter() {
                          rt.tick();
                          rz313.descend_to_byte(h322);
                          let hp356 = [h322];
                          for h323 in (rz313.child_mask()).iter() {
                            rt.tick();
                            rz313.descend_to_byte(h323);
                            let hp357 = [h323];
                            for h324 in (rz313.child_mask()).iter() {
                              rt.tick();
                              rz313.descend_to_byte(h324);
                              let hp358 = [h324];
                              for h325 in (rz313.child_mask()).iter() {
                                rt.tick();
                                rz313.descend_to_byte(h325);
                                let hp359 = [h325];
                                for h326 in (rz313.child_mask()).iter() {
                                  rt.tick();
                                  rz313.descend_to_byte(h326);
                                  let hp360 = [h326];
                                  let p361 = zp::cat_path(&p352, &rz313.path()[5..13]);
                                  let s362 = zp::single(&p361);
                                  let s363 = zp::inter(&s362, &L1);
                                  let s364 = zp::tails_union(&s363);
                                  let s365 = zp::tails_union(&s364);
                                  let s366 = zp::tails_union(&s365);
                                  let s367 = zp::tails_union(&s366);
                                  let s368 = zp::tails_union(&s367);
                                  let s369 = zp::tails_union(&s368);
                                  let s370 = zp::tails_union(&s369);
                                  let s371 = zp::tails_union(&s370);
                                  let s372 = zp::tails_union(&s371);
                                  let s373 = zp::tails_union(&s372);
                                  let s374 = zp::tails_union(&s373);
                                  let s375 = zp::tails_union(&s374);
                                  let s376 = zp::tails_union(&s375);
                                  let s377 = zp::tails_union(&s376);
                                  let s378 = zp::tails_union(&s377);
                                  let s379 = zp::tails_union(&s378);
                                  let s380 = zp::tails_union(&s379);
                                  let s381 = zp::tails_union(&s380);
                                  let s382 = zp::tails_union(&s381);
                                  let s383 = zp::tails_union(&s382);
                                  let s384 = zp::tails_union(&s383);
                                  let s385 = zp::tails_union(&s384);
                                  let s386 = zp::tails_union(&s385);
                                  let s387 = zp::tails_union(&s386);
                                  let s388 = zp::tails_union(&s387);
                                  let s389 = zp::tails_union(&s388);
                                  let s390 = zp::tails_union(&s389);
                                  let s391 = zp::tails_union(&s390);
                                  let s392 = zp::tails_union(&s391);
                                  let s393 = zp::tails_union(&s392);
                                  let s394 = zp::tails_union(&s393);
                                  let s395 = zp::tails_union(&s394);
                                  let s397 = zp::inter(&s362, &L2);
                                  let s398 = zp::tails_union(&s397);
                                  let s399 = zp::tails_union(&s398);
                                  let s400 = zp::tails_union(&s399);
                                  let s401 = zp::tails_union(&s400);
                                  let s402 = zp::tails_union(&s401);
                                  let s403 = zp::tails_union(&s402);
                                  let s404 = zp::tails_union(&s403);
                                  let s405 = zp::tails_union(&s404);
                                  let s406 = zp::tails_union(&s405);
                                  let s407 = zp::tails_union(&s406);
                                  let s408 = zp::tails_union(&s407);
                                  let s409 = zp::tails_union(&s408);
                                  let s410 = zp::tails_union(&s409);
                                  let s411 = zp::tails_union(&s410);
                                  let s412 = zp::tails_union(&s411);
                                  let s413 = zp::tails_union(&s412);
                                  let s414 = zp::tails_union(&s413);
                                  let s415 = zp::tails_union(&s414);
                                  let s416 = zp::tails_union(&s415);
                                  let s417 = zp::tails_union(&s416);
                                  let s418 = zp::tails_union(&s417);
                                  let s419 = zp::tails_union(&s418);
                                  let s420 = zp::tails_union(&s419);
                                  let s421 = zp::tails_union(&s420);
                                  let s422 = zp::tails_union(&s421);
                                  let s423 = zp::tails_union(&s422);
                                  let s424 = zp::tails_union(&s423);
                                  let s425 = zp::tails_union(&s424);
                                  let s426 = zp::tails_union(&s425);
                                  let s427 = zp::tails_union(&s426);
                                  let s428 = zp::tails_union(&s427);
                                  let s429 = zp::tails_union(&s428);
                                  let s431 = zp::inter(&s362, &L3);
                                  let s432 = zp::tails_union(&s431);
                                  let s433 = zp::tails_union(&s432);
                                  let s434 = zp::tails_union(&s433);
                                  let s435 = zp::tails_union(&s434);
                                  let s436 = zp::tails_union(&s435);
                                  let s437 = zp::tails_union(&s436);
                                  let s438 = zp::tails_union(&s437);
                                  let s439 = zp::tails_union(&s438);
                                  let s440 = zp::tails_union(&s439);
                                  let s441 = zp::tails_union(&s440);
                                  let s442 = zp::tails_union(&s441);
                                  let s443 = zp::tails_union(&s442);
                                  let s444 = zp::tails_union(&s443);
                                  let s445 = zp::tails_union(&s444);
                                  let s446 = zp::tails_union(&s445);
                                  let s447 = zp::tails_union(&s446);
                                  let s448 = zp::tails_union(&s447);
                                  let s449 = zp::tails_union(&s448);
                                  let s450 = zp::tails_union(&s449);
                                  let s451 = zp::tails_union(&s450);
                                  let s452 = zp::tails_union(&s451);
                                  let s453 = zp::tails_union(&s452);
                                  let s454 = zp::tails_union(&s453);
                                  let s455 = zp::tails_union(&s454);
                                  let s456 = zp::tails_union(&s455);
                                  let s457 = zp::tails_union(&s456);
                                  let s458 = zp::tails_union(&s457);
                                  let s459 = zp::tails_union(&s458);
                                  let s460 = zp::tails_union(&s459);
                                  let s461 = zp::tails_union(&s460);
                                  let s462 = zp::tails_union(&s461);
                                  let s463 = zp::tails_union(&s462);
                                  let s465 = zp::inter(&s362, &L4);
                                  let s466 = zp::tails_union(&s465);
                                  let s467 = zp::tails_union(&s466);
                                  let s468 = zp::tails_union(&s467);
                                  let s469 = zp::tails_union(&s468);
                                  let s470 = zp::tails_union(&s469);
                                  let s471 = zp::tails_union(&s470);
                                  let s472 = zp::tails_union(&s471);
                                  let s473 = zp::tails_union(&s472);
                                  let s474 = zp::tails_union(&s473);
                                  let s475 = zp::tails_union(&s474);
                                  let s476 = zp::tails_union(&s475);
                                  let s477 = zp::tails_union(&s476);
                                  let s478 = zp::tails_union(&s477);
                                  let s479 = zp::tails_union(&s478);
                                  let s480 = zp::tails_union(&s479);
                                  let s481 = zp::tails_union(&s480);
                                  let s482 = zp::tails_union(&s481);
                                  let s483 = zp::tails_union(&s482);
                                  let s484 = zp::tails_union(&s483);
                                  let s485 = zp::tails_union(&s484);
                                  let s486 = zp::tails_union(&s485);
                                  let s487 = zp::tails_union(&s486);
                                  let s488 = zp::tails_union(&s487);
                                  let s489 = zp::tails_union(&s488);
                                  let s490 = zp::tails_union(&s489);
                                  let s491 = zp::tails_union(&s490);
                                  let s492 = zp::tails_union(&s491);
                                  let s493 = zp::tails_union(&s492);
                                  let s494 = zp::tails_union(&s493);
                                  let s495 = zp::tails_union(&s494);
                                  let s496 = zp::tails_union(&s495);
                                  let s497 = zp::tails_union(&s496);
                                  let s499 = zp::unwrap(q309, &p361);
                                  for h327 in (rz313.child_mask()).iter() {
                                    rt.tick();
                                    rz313.descend_to_byte(h327);
                                    let hp335 = [h327];
                                    for h328 in (rz313.child_mask()).iter() {
                                      rt.tick();
                                      rz313.descend_to_byte(h328);
                                      let hp336 = [h328];
                                      for h329 in (rz313.child_mask()).iter() {
                                        rt.tick();
                                        rz313.descend_to_byte(h329);
                                        let hp337 = [h329];
                                        for h330 in (rz313.child_mask()).iter() {
                                          rt.tick();
                                          rz313.descend_to_byte(h330);
                                          let hp338 = [h330];
                                          for h331 in (rz313.child_mask()).iter() {
                                            rt.tick();
                                            rz313.descend_to_byte(h331);
                                            let hp339 = [h331];
                                            for h332 in (rz313.child_mask()).iter() {
                                              rt.tick();
                                              rz313.descend_to_byte(h332);
                                              let s333 = rz313.make_map();
                                              let hp340 = [h332];
                                              let s2287 = f503(rt, &s333, &rz313.path()[13..19], &s395, &s429, &s463, &s497, &s499, &p361, q309);
                                              wz312.join_map_into(s2287);
                                              rz313.ascend_byte();
                                            }
                                            rz313.ascend_byte();
                                          }
                                          rz313.ascend_byte();
                                        }
                                        rz313.ascend_byte();
                                      }
                                      rz313.ascend_byte();
                                    }
                                    rz313.ascend_byte();
                                  }
                                  rz313.ascend_byte();
                                }
                                rz313.ascend_byte();
                              }
                              rz313.ascend_byte();
                            }
                            rz313.ascend_byte();
                          }
                          rz313.ascend_byte();
                        }
                        rz313.ascend_byte();
                      }
                      rz313.ascend_byte();
                    }
                    rz313.ascend_byte();
                  }
                  rz313.ascend_byte();
                }
                rz313.ascend_byte();
              }
              rz313.ascend_byte();
            }
            rz313.ascend_byte();
          }
          rz313.ascend_byte();
        }
      }
    }
    s311
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s50 = zp::Space::new();
    {
      let mut wz51 = s50.write_zipper();
      {
        let mut rz52 = L5.read_zipper();
        for h53 in (rz52.child_mask()).iter() {
          rt.tick();
          rz52.descend_to_byte(h53);
          let hp80 = [h53];
          for h54 in (rz52.child_mask()).iter() {
            rt.tick();
            rz52.descend_to_byte(h54);
            let hp81 = [h54];
            for h55 in (rz52.child_mask()).iter() {
              rt.tick();
              rz52.descend_to_byte(h55);
              let hp82 = [h55];
              for h56 in (rz52.child_mask()).iter() {
                rt.tick();
                rz52.descend_to_byte(h56);
                let hp83 = [h56];
                for h57 in (rz52.child_mask()).iter() {
                  rt.tick();
                  rz52.descend_to_byte(h57);
                  let hp84 = [h57];
                  for h58 in (rz52.child_mask()).iter() {
                    rt.tick();
                    rz52.descend_to_byte(h58);
                    let hp85 = [h58];
                    for h59 in (rz52.child_mask()).iter() {
                      rt.tick();
                      rz52.descend_to_byte(h59);
                      let hp86 = [h59];
                      for h60 in (rz52.child_mask()).iter() {
                        rt.tick();
                        rz52.descend_to_byte(h60);
                        let hp87 = [h60];
                        for h61 in (rz52.child_mask()).iter() {
                          rt.tick();
                          rz52.descend_to_byte(h61);
                          let hp88 = [h61];
                          for h62 in (rz52.child_mask()).iter() {
                            rt.tick();
                            rz52.descend_to_byte(h62);
                            let hp89 = [h62];
                            for h63 in (rz52.child_mask()).iter() {
                              rt.tick();
                              rz52.descend_to_byte(h63);
                              let hp90 = [h63];
                              for h64 in (rz52.child_mask()).iter() {
                                rt.tick();
                                rz52.descend_to_byte(h64);
                                let hp91 = [h64];
                                for h65 in (rz52.child_mask()).iter() {
                                  rt.tick();
                                  rz52.descend_to_byte(h65);
                                  let hp92 = [h65];
                                  for h66 in (rz52.child_mask()).iter() {
                                    rt.tick();
                                    rz52.descend_to_byte(h66);
                                    let hp93 = [h66];
                                    for h67 in (rz52.child_mask()).iter() {
                                      rt.tick();
                                      rz52.descend_to_byte(h67);
                                      let hp94 = [h67];
                                      for h68 in (rz52.child_mask()).iter() {
                                        rt.tick();
                                        rz52.descend_to_byte(h68);
                                        let hp95 = [h68];
                                        for h69 in (rz52.child_mask()).iter() {
                                          rt.tick();
                                          rz52.descend_to_byte(h69);
                                          let hp75 = [h69];
                                          for h70 in (rz52.child_mask()).iter() {
                                            rt.tick();
                                            rz52.descend_to_byte(h70);
                                            let hp76 = [h70];
                                            for h71 in (rz52.child_mask()).iter() {
                                              rt.tick();
                                              rz52.descend_to_byte(h71);
                                              let hp77 = [h71];
                                              for h72 in (rz52.child_mask()).iter() {
                                                rt.tick();
                                                rz52.descend_to_byte(h72);
                                                let s73 = rz52.make_map();
                                                let hp78 = [h72];
                                                let s308 = f97(rt, &s73, &rz52.path()[16..20], &rz52.path()[0..16]);
                                                wz51.join_map_into(s308);
                                                rz52.ascend_byte();
                                              }
                                              rz52.ascend_byte();
                                            }
                                            rz52.ascend_byte();
                                          }
                                          rz52.ascend_byte();
                                        }
                                        rz52.ascend_byte();
                                      }
                                      rz52.ascend_byte();
                                    }
                                    rz52.ascend_byte();
                                  }
                                  rz52.ascend_byte();
                                }
                                rz52.ascend_byte();
                              }
                              rz52.ascend_byte();
                            }
                            rz52.ascend_byte();
                          }
                          rz52.ascend_byte();
                        }
                        rz52.ascend_byte();
                      }
                      rz52.ascend_byte();
                    }
                    rz52.ascend_byte();
                  }
                  rz52.ascend_byte();
                }
                rz52.ascend_byte();
              }
              rz52.ascend_byte();
            }
            rz52.ascend_byte();
          }
          rz52.ascend_byte();
        }
      }
    }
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
              for h8 in (rz7.child_mask()).iter() {
                rt.tick();
                rz7.descend_to_byte(h8);
                let hp33 = [h8];
                for h9 in (rz7.child_mask()).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h9);
                  let hp34 = [h9];
                  for h10 in (rz7.child_mask()).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h10);
                    let hp35 = [h10];
                    for h11 in (rz7.child_mask()).iter() {
                      rt.tick();
                      rz7.descend_to_byte(h11);
                      let hp36 = [h11];
                      for h12 in (rz7.child_mask()).iter() {
                        rt.tick();
                        rz7.descend_to_byte(h12);
                        let hp37 = [h12];
                        for h13 in (rz7.child_mask()).iter() {
                          rt.tick();
                          rz7.descend_to_byte(h13);
                          let hp38 = [h13];
                          for h14 in (rz7.child_mask()).iter() {
                            rt.tick();
                            rz7.descend_to_byte(h14);
                            let hp39 = [h14];
                            for h15 in (rz7.child_mask()).iter() {
                              rt.tick();
                              rz7.descend_to_byte(h15);
                              let hp40 = [h15];
                              for h16 in (rz7.child_mask()).iter() {
                                rt.tick();
                                rz7.descend_to_byte(h16);
                                let hp41 = [h16];
                                for h17 in (rz7.child_mask()).iter() {
                                  rt.tick();
                                  rz7.descend_to_byte(h17);
                                  let hp42 = [h17];
                                  for h18 in (rz7.child_mask()).iter() {
                                    rt.tick();
                                    rz7.descend_to_byte(h18);
                                    let hp43 = [h18];
                                    for h19 in (rz7.child_mask()).iter() {
                                      rt.tick();
                                      rz7.descend_to_byte(h19);
                                      let hp44 = [h19];
                                      for h20 in (rz7.child_mask()).iter() {
                                        rt.tick();
                                        rz7.descend_to_byte(h20);
                                        let hp45 = [h20];
                                        for h21 in (rz7.child_mask()).iter() {
                                          rt.tick();
                                          rz7.descend_to_byte(h21);
                                          let hp46 = [h21];
                                          for h22 in (rz7.child_mask()).iter() {
                                            rt.tick();
                                            rz7.descend_to_byte(h22);
                                            let hp47 = [h22];
                                            for h23 in (rz7.child_mask()).iter() {
                                              rt.tick();
                                              rz7.descend_to_byte(h23);
                                              let hp48 = [h23];
                                              for h24 in (rz7.child_mask()).iter() {
                                                rt.tick();
                                                rz7.descend_to_byte(h24);
                                                let hp29 = [h24];
                                                for h25 in (rz7.child_mask()).iter() {
                                                rt.tick();
                                                rz7.descend_to_byte(h25);
                                                let hp30 = [h25];
                                                for h26 in (rz7.child_mask()).iter() {
                                                rt.tick();
                                                rz7.descend_to_byte(h26);
                                                let s27 = rz7.make_map();
                                                let hp31 = [h26];
                                                let s2288 = f310(rt, &s27, &rz7.path()[16..19], &rz7.path()[0..16], &s50);
                                                wz6.join_map_into(s2288);
                                                rz7.ascend_byte();
                                                }
                                                rz7.ascend_byte();
                                                }
                                                rz7.ascend_byte();
                                              }
                                              rz7.ascend_byte();
                                            }
                                            rz7.ascend_byte();
                                          }
                                          rz7.ascend_byte();
                                        }
                                        rz7.ascend_byte();
                                      }
                                      rz7.ascend_byte();
                                    }
                                    rz7.ascend_byte();
                                  }
                                  rz7.ascend_byte();
                                }
                                rz7.ascend_byte();
                              }
                              rz7.ascend_byte();
                            }
                            rz7.ascend_byte();
                          }
                          rz7.ascend_byte();
                        }
                        rz7.ascend_byte();
                      }
                      rz7.ascend_byte();
                    }
                    rz7.ascend_byte();
                  }
                  rz7.ascend_byte();
                }
                rz7.ascend_byte();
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
  zp::Program { key: "92b21900ce47eaabd835", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
