// cornerstone puzzle15: one BFS expansion of the 15-puzzle: n-ary iterations, `superpose`/`collapse` routines
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key f4a6f10e25993ae0f0cc
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"frontier", 1 paths
// value: 2 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x10\x00\x00\x00\x0f" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x10" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x11\x00\x00\x00\x0f" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x11" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x18\x00\x00\x00\x0f" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x18" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x19\x00\x00\x00\x0f" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x19" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1a\x00\x00\x00\x0f" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1a" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1b\x00\x00\x00\x0f" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1b" as &[u8]]));
static L12: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1c\x00\x00\x00\x0f" as &[u8]]));
static L13: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1c" as &[u8]]));
static L14: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1d\x00\x00\x00\x0f" as &[u8]]));
static L15: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1d" as &[u8]]));
static L16: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1e\x00\x00\x00\x0f" as &[u8]]));
static L17: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1e" as &[u8]]));
static L18: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1f\x00\x00\x00\x0f" as &[u8]]));
static L19: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x1f" as &[u8]]));
static L20: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x12\x00\x00\x00\x0f" as &[u8]]));
static L21: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x12" as &[u8]]));
static L22: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x13\x00\x00\x00\x0f" as &[u8]]));
static L23: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x13" as &[u8]]));
static L24: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x14\x00\x00\x00\x0f" as &[u8]]));
static L25: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x14" as &[u8]]));
static L26: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x15\x00\x00\x00\x0f" as &[u8]]));
static L27: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x15" as &[u8]]));
static L28: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x16\x00\x00\x00\x0f" as &[u8]]));
static L29: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x16" as &[u8]]));
static L30: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x17\x00\x00\x00\x0f" as &[u8]]));
static L31: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x17" as &[u8]]));
static L32: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x10\x00\x00\x00\x11\x00\x00\x00\x10\x00\x00\x00\x11" as &[u8], b"\x00\x00\x00\x10\x00\x00\x00\x11\x00\x00\x00\x11\x00\x00\x00\x10" as &[u8], b"\x00\x00\x00\x10\x00\x00\x00\x1a\x00\x00\x00\x10\x00\x00\x00\x1a" as &[u8], b"\x00\x00\x00\x10\x00\x00\x00\x1a\x00\x00\x00\x1a\x00\x00\x00\x10" as &[u8], b"\x00\x00\x00\x11\x00\x00\x00\x10\x00\x00\x00\x10\x00\x00\x00\x11" as &[u8], b"\x00\x00\x00\x11\x00\x00\x00\x10\x00\x00\x00\x11\x00\x00\x00\x10" as &[u8], b"\x00\x00\x00\x11\x00\x00\x00\x18\x00\x00\x00\x11\x00\x00\x00\x18" as &[u8], b"\x00\x00\x00\x11\x00\x00\x00\x18\x00\x00\x00\x18\x00\x00\x00\x11" as &[u8], b"\x00\x00\x00\x11\x00\x00\x00\x1b\x00\x00\x00\x11\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x11\x00\x00\x00\x1b\x00\x00\x00\x1b\x00\x00\x00\x11" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x13\x00\x00\x00\x12\x00\x00\x00\x13" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x13\x00\x00\x00\x13\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x16\x00\x00\x00\x12\x00\x00\x00\x16" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x16\x00\x00\x00\x16\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x1c\x00\x00\x00\x12\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x1c\x00\x00\x00\x1c\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x1f\x00\x00\x00\x12\x00\x00\x00\x1f" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x1f\x00\x00\x00\x1f\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x13\x00\x00\x00\x12\x00\x00\x00\x12\x00\x00\x00\x13" as &[u8], b"\x00\x00\x00\x13\x00\x00\x00\x12\x00\x00\x00\x13\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x13\x00\x00\x00\x17\x00\x00\x00\x13\x00\x00\x00\x17" as &[u8], b"\x00\x00\x00\x13\x00\x00\x00\x17\x00\x00\x00\x17\x00\x00\x00\x13" as &[u8], b"\x00\x00\x00\x13\x00\x00\x00\x1d\x00\x00\x00\x13\x00\x00\x00\x1d" as &[u8], b"\x00\x00\x00\x13\x00\x00\x00\x1d\x00\x00\x00\x1d\x00\x00\x00\x13" as &[u8], b"\x00\x00\x00\x14\x00\x00\x00\x15\x00\x00\x00\x14\x00\x00\x00\x15" as &[u8], b"\x00\x00\x00\x14\x00\x00\x00\x15\x00\x00\x00\x15\x00\x00\x00\x14" as &[u8], b"\x00\x00\x00\x14\x00\x00\x00\x1e\x00\x00\x00\x14\x00\x00\x00\x1e" as &[u8], b"\x00\x00\x00\x14\x00\x00\x00\x1e\x00\x00\x00\x1e\x00\x00\x00\x14" as &[u8], b"\x00\x00\x00\x15\x00\x00\x00\x14\x00\x00\x00\x14\x00\x00\x00\x15" as &[u8], b"\x00\x00\x00\x15\x00\x00\x00\x14\x00\x00\x00\x15\x00\x00\x00\x14" as &[u8], b"\x00\x00\x00\x15\x00\x00\x00\x16\x00\x00\x00\x15\x00\x00\x00\x16" as &[u8], b"\x00\x00\x00\x15\x00\x00\x00\x16\x00\x00\x00\x16\x00\x00\x00\x15" as &[u8], b"\x00\x00\x00\x15\x00\x00\x00\x1f\x00\x00\x00\x15\x00\x00\x00\x1f" as &[u8], b"\x00\x00\x00\x15\x00\x00\x00\x1f\x00\x00\x00\x1f\x00\x00\x00\x15" as &[u8], b"\x00\x00\x00\x16\x00\x00\x00\x12\x00\x00\x00\x12\x00\x00\x00\x16" as &[u8], b"\x00\x00\x00\x16\x00\x00\x00\x12\x00\x00\x00\x16\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x16\x00\x00\x00\x15\x00\x00\x00\x15\x00\x00\x00\x16" as &[u8], b"\x00\x00\x00\x16\x00\x00\x00\x15\x00\x00\x00\x16\x00\x00\x00\x15" as &[u8], b"\x00\x00\x00\x16\x00\x00\x00\x17\x00\x00\x00\x16\x00\x00\x00\x17" as &[u8], b"\x00\x00\x00\x16\x00\x00\x00\x17\x00\x00\x00\x17\x00\x00\x00\x16" as &[u8], b"\x00\x00\x00\x17\x00\x00\x00\x13\x00\x00\x00\x13\x00\x00\x00\x17" as &[u8], b"\x00\x00\x00\x17\x00\x00\x00\x13\x00\x00\x00\x17\x00\x00\x00\x13" as &[u8], b"\x00\x00\x00\x17\x00\x00\x00\x16\x00\x00\x00\x16\x00\x00\x00\x17" as &[u8], b"\x00\x00\x00\x17\x00\x00\x00\x16\x00\x00\x00\x17\x00\x00\x00\x16" as &[u8], b"\x00\x00\x00\x18\x00\x00\x00\x11\x00\x00\x00\x11\x00\x00\x00\x18" as &[u8], b"\x00\x00\x00\x18\x00\x00\x00\x11\x00\x00\x00\x18\x00\x00\x00\x11" as &[u8], b"\x00\x00\x00\x18\x00\x00\x00\x19\x00\x00\x00\x18\x00\x00\x00\x19" as &[u8], b"\x00\x00\x00\x18\x00\x00\x00\x19\x00\x00\x00\x19\x00\x00\x00\x18" as &[u8], b"\x00\x00\x00\x18\x00\x00\x00\x1c\x00\x00\x00\x18\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x18\x00\x00\x00\x1c\x00\x00\x00\x1c\x00\x00\x00\x18" as &[u8], b"\x00\x00\x00\x19\x00\x00\x00\x18\x00\x00\x00\x18\x00\x00\x00\x19" as &[u8], b"\x00\x00\x00\x19\x00\x00\x00\x18\x00\x00\x00\x19\x00\x00\x00\x18" as &[u8], b"\x00\x00\x00\x19\x00\x00\x00\x1d\x00\x00\x00\x19\x00\x00\x00\x1d" as &[u8], b"\x00\x00\x00\x19\x00\x00\x00\x1d\x00\x00\x00\x1d\x00\x00\x00\x19" as &[u8], b"\x00\x00\x00\x1a\x00\x00\x00\x10\x00\x00\x00\x10\x00\x00\x00\x1a" as &[u8], b"\x00\x00\x00\x1a\x00\x00\x00\x10\x00\x00\x00\x1a\x00\x00\x00\x10" as &[u8], b"\x00\x00\x00\x1a\x00\x00\x00\x1b\x00\x00\x00\x1a\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x1a\x00\x00\x00\x1b\x00\x00\x00\x1b\x00\x00\x00\x1a" as &[u8], b"\x00\x00\x00\x1a\x00\x00\x00\x1e\x00\x00\x00\x1a\x00\x00\x00\x1e" as &[u8], b"\x00\x00\x00\x1a\x00\x00\x00\x1e\x00\x00\x00\x1e\x00\x00\x00\x1a" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x11\x00\x00\x00\x11\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x11\x00\x00\x00\x1b\x00\x00\x00\x11" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x1a\x00\x00\x00\x1a\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x1a\x00\x00\x00\x1b\x00\x00\x00\x1a" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x1c\x00\x00\x00\x1b\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x1c\x00\x00\x00\x1c\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x1f\x00\x00\x00\x1b\x00\x00\x00\x1f" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x1f\x00\x00\x00\x1f\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x12\x00\x00\x00\x12\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x12\x00\x00\x00\x1c\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x18\x00\x00\x00\x18\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x18\x00\x00\x00\x1c\x00\x00\x00\x18" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x1b\x00\x00\x00\x1b\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x1b\x00\x00\x00\x1c\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x1d\x00\x00\x00\x1c\x00\x00\x00\x1d" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x1d\x00\x00\x00\x1d\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x1d\x00\x00\x00\x13\x00\x00\x00\x13\x00\x00\x00\x1d" as &[u8], b"\x00\x00\x00\x1d\x00\x00\x00\x13\x00\x00\x00\x1d\x00\x00\x00\x13" as &[u8], b"\x00\x00\x00\x1d\x00\x00\x00\x19\x00\x00\x00\x19\x00\x00\x00\x1d" as &[u8], b"\x00\x00\x00\x1d\x00\x00\x00\x19\x00\x00\x00\x1d\x00\x00\x00\x19" as &[u8], b"\x00\x00\x00\x1d\x00\x00\x00\x1c\x00\x00\x00\x1c\x00\x00\x00\x1d" as &[u8], b"\x00\x00\x00\x1d\x00\x00\x00\x1c\x00\x00\x00\x1d\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x1e\x00\x00\x00\x14\x00\x00\x00\x14\x00\x00\x00\x1e" as &[u8], b"\x00\x00\x00\x1e\x00\x00\x00\x14\x00\x00\x00\x1e\x00\x00\x00\x14" as &[u8], b"\x00\x00\x00\x1e\x00\x00\x00\x1a\x00\x00\x00\x1a\x00\x00\x00\x1e" as &[u8], b"\x00\x00\x00\x1e\x00\x00\x00\x1a\x00\x00\x00\x1e\x00\x00\x00\x1a" as &[u8], b"\x00\x00\x00\x1e\x00\x00\x00\x1f\x00\x00\x00\x1e\x00\x00\x00\x1f" as &[u8], b"\x00\x00\x00\x1e\x00\x00\x00\x1f\x00\x00\x00\x1f\x00\x00\x00\x1e" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x12\x00\x00\x00\x12\x00\x00\x00\x1f" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x12\x00\x00\x00\x1f\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x15\x00\x00\x00\x15\x00\x00\x00\x1f" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x15\x00\x00\x00\x1f\x00\x00\x00\x15" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x1b\x00\x00\x00\x1b\x00\x00\x00\x1f" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x1b\x00\x00\x00\x1f\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x1e\x00\x00\x00\x1e\x00\x00\x00\x1f" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x1e\x00\x00\x00\x1f\x00\x00\x00\x1e" as &[u8]]));
static L33: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x10\x00\x00\x00\x10" as &[u8], b"\x00\x00\x00\x11\x00\x00\x00\x11" as &[u8], b"\x00\x00\x00\x12\x00\x00\x00\x12" as &[u8], b"\x00\x00\x00\x13\x00\x00\x00\x13" as &[u8], b"\x00\x00\x00\x14\x00\x00\x00\x14" as &[u8], b"\x00\x00\x00\x15\x00\x00\x00\x15" as &[u8], b"\x00\x00\x00\x16\x00\x00\x00\x16" as &[u8], b"\x00\x00\x00\x17\x00\x00\x00\x17" as &[u8], b"\x00\x00\x00\x18\x00\x00\x00\x18" as &[u8], b"\x00\x00\x00\x19\x00\x00\x00\x19" as &[u8], b"\x00\x00\x00\x1a\x00\x00\x00\x1a" as &[u8], b"\x00\x00\x00\x1b\x00\x00\x00\x1b" as &[u8], b"\x00\x00\x00\x1c\x00\x00\x00\x1c" as &[u8], b"\x00\x00\x00\x1d\x00\x00\x00\x1d" as &[u8], b"\x00\x00\x00\x1e\x00\x00\x00\x1e" as &[u8], b"\x00\x00\x00\x1f\x00\x00\x00\x1f" as &[u8]]));

fn f499(rt: &mut zp::Rt, q465: &zp::Space, q469: &[u8], q498: &zp::Space) -> zp::Space {
    let mut s500 = zp::Space::new();
    {
      let mut wz501 = s500.write_zipper();
      {
        let mut rz502 = q465.read_zipper();
        for h503 in (rz502.child_mask()).iter() {
          rt.tick();
          rz502.descend_to_byte(h503);
          let hp525 = [h503];
          let p526 = zp::cat_path(q469, &hp525);
          let p527 = zp::cat_path(b"\x00\x00\x00\x15", &p526);
          let mut s523 = zp::Space::new();
          {
            let mut wz524 = s523.write_zipper();
            wz524.descend_to(&p527);
            wz524.set_val(());
            wz524.ascend((&p527).len());
            wz524.join_map_into(q498.clone());
          }
          for h504 in (rz502.child_mask()).iter() {
            rt.tick();
            rz502.descend_to_byte(h504);
            let hp518 = [h504];
            for h505 in (rz502.child_mask()).iter() {
              rt.tick();
              rz502.descend_to_byte(h505);
              let hp519 = [h505];
              for h506 in (rz502.child_mask()).iter() {
                rt.tick();
                rz502.descend_to_byte(h506);
                let hp520 = [h506];
                for h507 in (rz502.child_mask()).iter() {
                  rt.tick();
                  rz502.descend_to_byte(h507);
                  for h508 in (rz502.child_mask()).iter() {
                    rt.tick();
                    rz502.descend_to_byte(h508);
                    let hp512 = [h508];
                    for h509 in (rz502.child_mask()).iter() {
                      rt.tick();
                      rz502.descend_to_byte(h509);
                      let hp513 = [h509];
                      for h510 in (rz502.child_mask()).iter() {
                        rt.tick();
                        rz502.descend_to_byte(h510);
                        let hp514 = [h510];
                        for h511 in (rz502.child_mask()).iter() {
                          rt.tick();
                          let hp515 = [h511];
                          let p516 = [h508, h509, h510, h511];
                          let p517 = [0x00, 0x00, 0x00, 0x17, h508, h509, h510, h511];
                          wz501.descend_to(&p517);
                          wz501.set_val(());
                          wz501.ascend(8);
                        }
                        rz502.ascend_byte();
                      }
                      rz502.ascend_byte();
                    }
                    rz502.ascend_byte();
                  }
                  let hp521 = [h507];
                  if !(rz502.child_mask()).is_empty_mask() {
                    let p522 = [0x00, 0x00, 0x00, 0x16, h504, h505, h506, h507];
                    wz501.descend_to(&p522);
                    wz501.set_val(());
                    wz501.ascend(8);
                    wz501.join_map_into(s523.clone());
                  }
                  rz502.ascend_byte();
                }
                rz502.ascend_byte();
              }
              rz502.ascend_byte();
            }
            rz502.ascend_byte();
          }
          rz502.ascend_byte();
        }
      }
    }
    s500
}

fn f441(rt: &mut zp::Rt, q402: &zp::Space, q440: &zp::Space) -> zp::Space {
    let mut s442 = zp::Space::new();
    {
      let mut wz443 = s442.write_zipper();
      {
        let mut rz444 = q402.read_zipper();
        for h445 in (rz444.child_mask()).iter() {
          rt.tick();
          rz444.descend_to_byte(h445);
          let hp493 = [h445];
          for h446 in (rz444.child_mask()).iter() {
            rt.tick();
            rz444.descend_to_byte(h446);
            let hp494 = [h446];
            for h447 in (rz444.child_mask()).iter() {
              rt.tick();
              rz444.descend_to_byte(h447);
              let hp495 = [h447];
              for h448 in (rz444.child_mask()).iter() {
                rt.tick();
                rz444.descend_to_byte(h448);
                let hp496 = [h448];
                let p497 = [0x00, 0x00, 0x00, 0x1f, h445, h446, h447, h448];
                let mut s491 = zp::Space::new();
                {
                  let mut wz492 = s491.write_zipper();
                  wz492.descend_to(&p497);
                  wz492.set_val(());
                  wz492.ascend(8);
                  wz492.join_map_into(q440.clone());
                }
                for h449 in (rz444.child_mask()).iter() {
                  rt.tick();
                  rz444.descend_to_byte(h449);
                  let hp486 = [h449];
                  for h450 in (rz444.child_mask()).iter() {
                    rt.tick();
                    rz444.descend_to_byte(h450);
                    let hp487 = [h450];
                    for h451 in (rz444.child_mask()).iter() {
                      rt.tick();
                      rz444.descend_to_byte(h451);
                      let hp488 = [h451];
                      for h452 in (rz444.child_mask()).iter() {
                        rt.tick();
                        rz444.descend_to_byte(h452);
                        let hp489 = [h452];
                        let p490 = [0x00, 0x00, 0x00, 0x12, h449, h450, h451, h452];
                        let mut s484 = zp::Space::new();
                        {
                          let mut wz485 = s484.write_zipper();
                          wz485.descend_to(&p490);
                          wz485.set_val(());
                          wz485.ascend(8);
                          wz485.join_map_into(s491.clone());
                        }
                        for h453 in (rz444.child_mask()).iter() {
                          rt.tick();
                          rz444.descend_to_byte(h453);
                          let hp479 = [h453];
                          for h454 in (rz444.child_mask()).iter() {
                            rt.tick();
                            rz444.descend_to_byte(h454);
                            let hp480 = [h454];
                            for h455 in (rz444.child_mask()).iter() {
                              rt.tick();
                              rz444.descend_to_byte(h455);
                              let hp481 = [h455];
                              for h456 in (rz444.child_mask()).iter() {
                                rt.tick();
                                rz444.descend_to_byte(h456);
                                let hp482 = [h456];
                                let p483 = [0x00, 0x00, 0x00, 0x13, h453, h454, h455, h456];
                                let mut s477 = zp::Space::new();
                                {
                                  let mut wz478 = s477.write_zipper();
                                  wz478.descend_to(&p483);
                                  wz478.set_val(());
                                  wz478.ascend(8);
                                  wz478.join_map_into(s484.clone());
                                }
                                for h457 in (rz444.child_mask()).iter() {
                                  rt.tick();
                                  rz444.descend_to_byte(h457);
                                  let hp472 = [h457];
                                  for h458 in (rz444.child_mask()).iter() {
                                    rt.tick();
                                    rz444.descend_to_byte(h458);
                                    let hp473 = [h458];
                                    for h459 in (rz444.child_mask()).iter() {
                                      rt.tick();
                                      rz444.descend_to_byte(h459);
                                      let hp474 = [h459];
                                      for h460 in (rz444.child_mask()).iter() {
                                        rt.tick();
                                        rz444.descend_to_byte(h460);
                                        let hp475 = [h460];
                                        let p476 = [0x00, 0x00, 0x00, 0x14, h457, h458, h459, h460];
                                        let mut s470 = zp::Space::new();
                                        {
                                          let mut wz471 = s470.write_zipper();
                                          wz471.descend_to(&p476);
                                          wz471.set_val(());
                                          wz471.ascend(8);
                                          wz471.join_map_into(s477.clone());
                                        }
                                        for h461 in (rz444.child_mask()).iter() {
                                          rt.tick();
                                          rz444.descend_to_byte(h461);
                                          let hp466 = [h461];
                                          for h462 in (rz444.child_mask()).iter() {
                                            rt.tick();
                                            rz444.descend_to_byte(h462);
                                            let hp467 = [h462];
                                            for h463 in (rz444.child_mask()).iter() {
                                              rt.tick();
                                              rz444.descend_to_byte(h463);
                                              let s464 = rz444.make_map();
                                              let hp468 = [h463];
                                              let s528 = f499(rt, &s464, &rz444.path()[16..19], &s470);
                                              wz443.join_map_into(s528);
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
    s442
}

fn f378(rt: &mut zp::Rt, q353: &zp::Space, q355: &[u8], q377: &zp::Space) -> zp::Space {
    let mut s379 = zp::Space::new();
    {
      let mut wz380 = s379.write_zipper();
      {
        let mut rz381 = q353.read_zipper();
        for h382 in (rz381.child_mask()).iter() {
          rt.tick();
          rz381.descend_to_byte(h382);
          let hp433 = [h382];
          let p434 = zp::cat_path(q355, &hp433);
          for h383 in (rz381.child_mask()).iter() {
            rt.tick();
            rz381.descend_to_byte(h383);
            let hp435 = [h383];
            let p436 = zp::cat_path(&p434, &hp435);
            for h384 in (rz381.child_mask()).iter() {
              rt.tick();
              rz381.descend_to_byte(h384);
              let hp437 = [h384];
              let p438 = zp::cat_path(&p436, &hp437);
              let p439 = zp::cat_path(b"\x00\x00\x00\x1a", &p438);
              let mut s431 = zp::Space::new();
              {
                let mut wz432 = s431.write_zipper();
                wz432.descend_to(&p439);
                wz432.set_val(());
                wz432.ascend((&p439).len());
                wz432.join_map_into(q377.clone());
              }
              for h385 in (rz381.child_mask()).iter() {
                rt.tick();
                rz381.descend_to_byte(h385);
                let hp426 = [h385];
                for h386 in (rz381.child_mask()).iter() {
                  rt.tick();
                  rz381.descend_to_byte(h386);
                  let hp427 = [h386];
                  for h387 in (rz381.child_mask()).iter() {
                    rt.tick();
                    rz381.descend_to_byte(h387);
                    let hp428 = [h387];
                    for h388 in (rz381.child_mask()).iter() {
                      rt.tick();
                      rz381.descend_to_byte(h388);
                      let hp429 = [h388];
                      let p430 = [0x00, 0x00, 0x00, 0x1b, h385, h386, h387, h388];
                      let mut s424 = zp::Space::new();
                      {
                        let mut wz425 = s424.write_zipper();
                        wz425.descend_to(&p430);
                        wz425.set_val(());
                        wz425.ascend(8);
                        wz425.join_map_into(s431.clone());
                      }
                      for h389 in (rz381.child_mask()).iter() {
                        rt.tick();
                        rz381.descend_to_byte(h389);
                        let hp419 = [h389];
                        for h390 in (rz381.child_mask()).iter() {
                          rt.tick();
                          rz381.descend_to_byte(h390);
                          let hp420 = [h390];
                          for h391 in (rz381.child_mask()).iter() {
                            rt.tick();
                            rz381.descend_to_byte(h391);
                            let hp421 = [h391];
                            for h392 in (rz381.child_mask()).iter() {
                              rt.tick();
                              rz381.descend_to_byte(h392);
                              let hp422 = [h392];
                              let p423 = [0x00, 0x00, 0x00, 0x1c, h389, h390, h391, h392];
                              let mut s417 = zp::Space::new();
                              {
                                let mut wz418 = s417.write_zipper();
                                wz418.descend_to(&p423);
                                wz418.set_val(());
                                wz418.ascend(8);
                                wz418.join_map_into(s424.clone());
                              }
                              for h393 in (rz381.child_mask()).iter() {
                                rt.tick();
                                rz381.descend_to_byte(h393);
                                let hp412 = [h393];
                                for h394 in (rz381.child_mask()).iter() {
                                  rt.tick();
                                  rz381.descend_to_byte(h394);
                                  let hp413 = [h394];
                                  for h395 in (rz381.child_mask()).iter() {
                                    rt.tick();
                                    rz381.descend_to_byte(h395);
                                    let hp414 = [h395];
                                    for h396 in (rz381.child_mask()).iter() {
                                      rt.tick();
                                      rz381.descend_to_byte(h396);
                                      let hp415 = [h396];
                                      let p416 = [0x00, 0x00, 0x00, 0x1d, h393, h394, h395, h396];
                                      let mut s410 = zp::Space::new();
                                      {
                                        let mut wz411 = s410.write_zipper();
                                        wz411.descend_to(&p416);
                                        wz411.set_val(());
                                        wz411.ascend(8);
                                        wz411.join_map_into(s417.clone());
                                      }
                                      for h397 in (rz381.child_mask()).iter() {
                                        rt.tick();
                                        rz381.descend_to_byte(h397);
                                        let hp405 = [h397];
                                        for h398 in (rz381.child_mask()).iter() {
                                          rt.tick();
                                          rz381.descend_to_byte(h398);
                                          let hp406 = [h398];
                                          for h399 in (rz381.child_mask()).iter() {
                                            rt.tick();
                                            rz381.descend_to_byte(h399);
                                            let hp407 = [h399];
                                            for h400 in (rz381.child_mask()).iter() {
                                              rt.tick();
                                              rz381.descend_to_byte(h400);
                                              let s401 = rz381.make_map();
                                              let hp408 = [h400];
                                              let p409 = [0x00, 0x00, 0x00, 0x1e, h397, h398, h399, h400];
                                              let mut s403 = zp::Space::new();
                                              {
                                                let mut wz404 = s403.write_zipper();
                                                wz404.descend_to(&p409);
                                                wz404.set_val(());
                                                wz404.ascend(8);
                                                wz404.join_map_into(s410.clone());
                                              }
                                              let s529 = f441(rt, &s401, &s403);
                                              wz380.join_map_into(s529);
                                              rz381.ascend_byte();
                                            }
                                            rz381.ascend_byte();
                                          }
                                          rz381.ascend_byte();
                                        }
                                        rz381.ascend_byte();
                                      }
                                      rz381.ascend_byte();
                                    }
                                    rz381.ascend_byte();
                                  }
                                  rz381.ascend_byte();
                                }
                                rz381.ascend_byte();
                              }
                              rz381.ascend_byte();
                            }
                            rz381.ascend_byte();
                          }
                          rz381.ascend_byte();
                        }
                        rz381.ascend_byte();
                      }
                      rz381.ascend_byte();
                    }
                    rz381.ascend_byte();
                  }
                  rz381.ascend_byte();
                }
                rz381.ascend_byte();
              }
              rz381.ascend_byte();
            }
            rz381.ascend_byte();
          }
          rz381.ascend_byte();
        }
      }
    }
    s379
}

fn f695(rt: &mut zp::Rt, q661: &zp::Space, q665: &[u8], q694: &zp::Space) -> zp::Space {
    let mut s696 = zp::Space::new();
    {
      let mut wz697 = s696.write_zipper();
      {
        let mut rz698 = q661.read_zipper();
        for h699 in (rz698.child_mask()).iter() {
          rt.tick();
          rz698.descend_to_byte(h699);
          let hp721 = [h699];
          let p722 = zp::cat_path(q665, &hp721);
          let p723 = zp::cat_path(b"\x00\x00\x00\x15", &p722);
          let mut s719 = zp::Space::new();
          {
            let mut wz720 = s719.write_zipper();
            wz720.descend_to(&p723);
            wz720.set_val(());
            wz720.ascend((&p723).len());
            wz720.join_map_into(q694.clone());
          }
          for h700 in (rz698.child_mask()).iter() {
            rt.tick();
            rz698.descend_to_byte(h700);
            let hp714 = [h700];
            for h701 in (rz698.child_mask()).iter() {
              rt.tick();
              rz698.descend_to_byte(h701);
              let hp715 = [h701];
              for h702 in (rz698.child_mask()).iter() {
                rt.tick();
                rz698.descend_to_byte(h702);
                let hp716 = [h702];
                for h703 in (rz698.child_mask()).iter() {
                  rt.tick();
                  rz698.descend_to_byte(h703);
                  for h704 in (rz698.child_mask()).iter() {
                    rt.tick();
                    rz698.descend_to_byte(h704);
                    let hp708 = [h704];
                    for h705 in (rz698.child_mask()).iter() {
                      rt.tick();
                      rz698.descend_to_byte(h705);
                      let hp709 = [h705];
                      for h706 in (rz698.child_mask()).iter() {
                        rt.tick();
                        rz698.descend_to_byte(h706);
                        let hp710 = [h706];
                        for h707 in (rz698.child_mask()).iter() {
                          rt.tick();
                          let hp711 = [h707];
                          let p712 = [h704, h705, h706, h707];
                          let p713 = [0x00, 0x00, 0x00, 0x17, h704, h705, h706, h707];
                          wz697.descend_to(&p713);
                          wz697.set_val(());
                          wz697.ascend(8);
                        }
                        rz698.ascend_byte();
                      }
                      rz698.ascend_byte();
                    }
                    rz698.ascend_byte();
                  }
                  let hp717 = [h703];
                  if !(rz698.child_mask()).is_empty_mask() {
                    let p718 = [0x00, 0x00, 0x00, 0x16, h700, h701, h702, h703];
                    wz697.descend_to(&p718);
                    wz697.set_val(());
                    wz697.ascend(8);
                    wz697.join_map_into(s719.clone());
                  }
                  rz698.ascend_byte();
                }
                rz698.ascend_byte();
              }
              rz698.ascend_byte();
            }
            rz698.ascend_byte();
          }
          rz698.ascend_byte();
        }
      }
    }
    s696
}

fn f637(rt: &mut zp::Rt, q598: &zp::Space, q636: &zp::Space) -> zp::Space {
    let mut s638 = zp::Space::new();
    {
      let mut wz639 = s638.write_zipper();
      {
        let mut rz640 = q598.read_zipper();
        for h641 in (rz640.child_mask()).iter() {
          rt.tick();
          rz640.descend_to_byte(h641);
          let hp689 = [h641];
          for h642 in (rz640.child_mask()).iter() {
            rt.tick();
            rz640.descend_to_byte(h642);
            let hp690 = [h642];
            for h643 in (rz640.child_mask()).iter() {
              rt.tick();
              rz640.descend_to_byte(h643);
              let hp691 = [h643];
              for h644 in (rz640.child_mask()).iter() {
                rt.tick();
                rz640.descend_to_byte(h644);
                let hp692 = [h644];
                let p693 = [0x00, 0x00, 0x00, 0x1f, h641, h642, h643, h644];
                let mut s687 = zp::Space::new();
                {
                  let mut wz688 = s687.write_zipper();
                  wz688.descend_to(&p693);
                  wz688.set_val(());
                  wz688.ascend(8);
                  wz688.join_map_into(q636.clone());
                }
                for h645 in (rz640.child_mask()).iter() {
                  rt.tick();
                  rz640.descend_to_byte(h645);
                  let hp682 = [h645];
                  for h646 in (rz640.child_mask()).iter() {
                    rt.tick();
                    rz640.descend_to_byte(h646);
                    let hp683 = [h646];
                    for h647 in (rz640.child_mask()).iter() {
                      rt.tick();
                      rz640.descend_to_byte(h647);
                      let hp684 = [h647];
                      for h648 in (rz640.child_mask()).iter() {
                        rt.tick();
                        rz640.descend_to_byte(h648);
                        let hp685 = [h648];
                        let p686 = [0x00, 0x00, 0x00, 0x12, h645, h646, h647, h648];
                        let mut s680 = zp::Space::new();
                        {
                          let mut wz681 = s680.write_zipper();
                          wz681.descend_to(&p686);
                          wz681.set_val(());
                          wz681.ascend(8);
                          wz681.join_map_into(s687.clone());
                        }
                        for h649 in (rz640.child_mask()).iter() {
                          rt.tick();
                          rz640.descend_to_byte(h649);
                          let hp675 = [h649];
                          for h650 in (rz640.child_mask()).iter() {
                            rt.tick();
                            rz640.descend_to_byte(h650);
                            let hp676 = [h650];
                            for h651 in (rz640.child_mask()).iter() {
                              rt.tick();
                              rz640.descend_to_byte(h651);
                              let hp677 = [h651];
                              for h652 in (rz640.child_mask()).iter() {
                                rt.tick();
                                rz640.descend_to_byte(h652);
                                let hp678 = [h652];
                                let p679 = [0x00, 0x00, 0x00, 0x13, h649, h650, h651, h652];
                                let mut s673 = zp::Space::new();
                                {
                                  let mut wz674 = s673.write_zipper();
                                  wz674.descend_to(&p679);
                                  wz674.set_val(());
                                  wz674.ascend(8);
                                  wz674.join_map_into(s680.clone());
                                }
                                for h653 in (rz640.child_mask()).iter() {
                                  rt.tick();
                                  rz640.descend_to_byte(h653);
                                  let hp668 = [h653];
                                  for h654 in (rz640.child_mask()).iter() {
                                    rt.tick();
                                    rz640.descend_to_byte(h654);
                                    let hp669 = [h654];
                                    for h655 in (rz640.child_mask()).iter() {
                                      rt.tick();
                                      rz640.descend_to_byte(h655);
                                      let hp670 = [h655];
                                      for h656 in (rz640.child_mask()).iter() {
                                        rt.tick();
                                        rz640.descend_to_byte(h656);
                                        let hp671 = [h656];
                                        let p672 = [0x00, 0x00, 0x00, 0x14, h653, h654, h655, h656];
                                        let mut s666 = zp::Space::new();
                                        {
                                          let mut wz667 = s666.write_zipper();
                                          wz667.descend_to(&p672);
                                          wz667.set_val(());
                                          wz667.ascend(8);
                                          wz667.join_map_into(s673.clone());
                                        }
                                        for h657 in (rz640.child_mask()).iter() {
                                          rt.tick();
                                          rz640.descend_to_byte(h657);
                                          let hp662 = [h657];
                                          for h658 in (rz640.child_mask()).iter() {
                                            rt.tick();
                                            rz640.descend_to_byte(h658);
                                            let hp663 = [h658];
                                            for h659 in (rz640.child_mask()).iter() {
                                              rt.tick();
                                              rz640.descend_to_byte(h659);
                                              let s660 = rz640.make_map();
                                              let hp664 = [h659];
                                              let s724 = f695(rt, &s660, &rz640.path()[16..19], &s666);
                                              wz639.join_map_into(s724);
                                              rz640.ascend_byte();
                                            }
                                            rz640.ascend_byte();
                                          }
                                          rz640.ascend_byte();
                                        }
                                        rz640.ascend_byte();
                                      }
                                      rz640.ascend_byte();
                                    }
                                    rz640.ascend_byte();
                                  }
                                  rz640.ascend_byte();
                                }
                                rz640.ascend_byte();
                              }
                              rz640.ascend_byte();
                            }
                            rz640.ascend_byte();
                          }
                          rz640.ascend_byte();
                        }
                        rz640.ascend_byte();
                      }
                      rz640.ascend_byte();
                    }
                    rz640.ascend_byte();
                  }
                  rz640.ascend_byte();
                }
                rz640.ascend_byte();
              }
              rz640.ascend_byte();
            }
            rz640.ascend_byte();
          }
          rz640.ascend_byte();
        }
      }
    }
    s638
}

fn f574(rt: &mut zp::Rt, q549: &zp::Space, q551: &[u8], q573: &zp::Space) -> zp::Space {
    let mut s575 = zp::Space::new();
    {
      let mut wz576 = s575.write_zipper();
      {
        let mut rz577 = q549.read_zipper();
        for h578 in (rz577.child_mask()).iter() {
          rt.tick();
          rz577.descend_to_byte(h578);
          let hp629 = [h578];
          let p630 = zp::cat_path(q551, &hp629);
          for h579 in (rz577.child_mask()).iter() {
            rt.tick();
            rz577.descend_to_byte(h579);
            let hp631 = [h579];
            let p632 = zp::cat_path(&p630, &hp631);
            for h580 in (rz577.child_mask()).iter() {
              rt.tick();
              rz577.descend_to_byte(h580);
              let hp633 = [h580];
              let p634 = zp::cat_path(&p632, &hp633);
              let p635 = zp::cat_path(b"\x00\x00\x00\x1a", &p634);
              let mut s627 = zp::Space::new();
              {
                let mut wz628 = s627.write_zipper();
                wz628.descend_to(&p635);
                wz628.set_val(());
                wz628.ascend((&p635).len());
                wz628.join_map_into(q573.clone());
              }
              for h581 in (rz577.child_mask()).iter() {
                rt.tick();
                rz577.descend_to_byte(h581);
                let hp622 = [h581];
                for h582 in (rz577.child_mask()).iter() {
                  rt.tick();
                  rz577.descend_to_byte(h582);
                  let hp623 = [h582];
                  for h583 in (rz577.child_mask()).iter() {
                    rt.tick();
                    rz577.descend_to_byte(h583);
                    let hp624 = [h583];
                    for h584 in (rz577.child_mask()).iter() {
                      rt.tick();
                      rz577.descend_to_byte(h584);
                      let hp625 = [h584];
                      let p626 = [0x00, 0x00, 0x00, 0x1b, h581, h582, h583, h584];
                      let mut s620 = zp::Space::new();
                      {
                        let mut wz621 = s620.write_zipper();
                        wz621.descend_to(&p626);
                        wz621.set_val(());
                        wz621.ascend(8);
                        wz621.join_map_into(s627.clone());
                      }
                      for h585 in (rz577.child_mask()).iter() {
                        rt.tick();
                        rz577.descend_to_byte(h585);
                        let hp615 = [h585];
                        for h586 in (rz577.child_mask()).iter() {
                          rt.tick();
                          rz577.descend_to_byte(h586);
                          let hp616 = [h586];
                          for h587 in (rz577.child_mask()).iter() {
                            rt.tick();
                            rz577.descend_to_byte(h587);
                            let hp617 = [h587];
                            for h588 in (rz577.child_mask()).iter() {
                              rt.tick();
                              rz577.descend_to_byte(h588);
                              let hp618 = [h588];
                              let p619 = [0x00, 0x00, 0x00, 0x1c, h585, h586, h587, h588];
                              let mut s613 = zp::Space::new();
                              {
                                let mut wz614 = s613.write_zipper();
                                wz614.descend_to(&p619);
                                wz614.set_val(());
                                wz614.ascend(8);
                                wz614.join_map_into(s620.clone());
                              }
                              for h589 in (rz577.child_mask()).iter() {
                                rt.tick();
                                rz577.descend_to_byte(h589);
                                let hp608 = [h589];
                                for h590 in (rz577.child_mask()).iter() {
                                  rt.tick();
                                  rz577.descend_to_byte(h590);
                                  let hp609 = [h590];
                                  for h591 in (rz577.child_mask()).iter() {
                                    rt.tick();
                                    rz577.descend_to_byte(h591);
                                    let hp610 = [h591];
                                    for h592 in (rz577.child_mask()).iter() {
                                      rt.tick();
                                      rz577.descend_to_byte(h592);
                                      let hp611 = [h592];
                                      let p612 = [0x00, 0x00, 0x00, 0x1d, h589, h590, h591, h592];
                                      let mut s606 = zp::Space::new();
                                      {
                                        let mut wz607 = s606.write_zipper();
                                        wz607.descend_to(&p612);
                                        wz607.set_val(());
                                        wz607.ascend(8);
                                        wz607.join_map_into(s613.clone());
                                      }
                                      for h593 in (rz577.child_mask()).iter() {
                                        rt.tick();
                                        rz577.descend_to_byte(h593);
                                        let hp601 = [h593];
                                        for h594 in (rz577.child_mask()).iter() {
                                          rt.tick();
                                          rz577.descend_to_byte(h594);
                                          let hp602 = [h594];
                                          for h595 in (rz577.child_mask()).iter() {
                                            rt.tick();
                                            rz577.descend_to_byte(h595);
                                            let hp603 = [h595];
                                            for h596 in (rz577.child_mask()).iter() {
                                              rt.tick();
                                              rz577.descend_to_byte(h596);
                                              let s597 = rz577.make_map();
                                              let hp604 = [h596];
                                              let p605 = [0x00, 0x00, 0x00, 0x1e, h593, h594, h595, h596];
                                              let mut s599 = zp::Space::new();
                                              {
                                                let mut wz600 = s599.write_zipper();
                                                wz600.descend_to(&p605);
                                                wz600.set_val(());
                                                wz600.ascend(8);
                                                wz600.join_map_into(s606.clone());
                                              }
                                              let s725 = f637(rt, &s597, &s599);
                                              wz576.join_map_into(s725);
                                              rz577.ascend_byte();
                                            }
                                            rz577.ascend_byte();
                                          }
                                          rz577.ascend_byte();
                                        }
                                        rz577.ascend_byte();
                                      }
                                      rz577.ascend_byte();
                                    }
                                    rz577.ascend_byte();
                                  }
                                  rz577.ascend_byte();
                                }
                                rz577.ascend_byte();
                              }
                              rz577.ascend_byte();
                            }
                            rz577.ascend_byte();
                          }
                          rz577.ascend_byte();
                        }
                        rz577.ascend_byte();
                      }
                      rz577.ascend_byte();
                    }
                    rz577.ascend_byte();
                  }
                  rz577.ascend_byte();
                }
                rz577.ascend_byte();
              }
              rz577.ascend_byte();
            }
            rz577.ascend_byte();
          }
          rz577.ascend_byte();
        }
      }
    }
    s575
}

fn f891(rt: &mut zp::Rt, q857: &zp::Space, q861: &[u8], q890: &zp::Space) -> zp::Space {
    let mut s892 = zp::Space::new();
    {
      let mut wz893 = s892.write_zipper();
      {
        let mut rz894 = q857.read_zipper();
        for h895 in (rz894.child_mask()).iter() {
          rt.tick();
          rz894.descend_to_byte(h895);
          let hp917 = [h895];
          let p918 = zp::cat_path(q861, &hp917);
          let p919 = zp::cat_path(b"\x00\x00\x00\x15", &p918);
          let mut s915 = zp::Space::new();
          {
            let mut wz916 = s915.write_zipper();
            wz916.descend_to(&p919);
            wz916.set_val(());
            wz916.ascend((&p919).len());
            wz916.join_map_into(q890.clone());
          }
          for h896 in (rz894.child_mask()).iter() {
            rt.tick();
            rz894.descend_to_byte(h896);
            let hp910 = [h896];
            for h897 in (rz894.child_mask()).iter() {
              rt.tick();
              rz894.descend_to_byte(h897);
              let hp911 = [h897];
              for h898 in (rz894.child_mask()).iter() {
                rt.tick();
                rz894.descend_to_byte(h898);
                let hp912 = [h898];
                for h899 in (rz894.child_mask()).iter() {
                  rt.tick();
                  rz894.descend_to_byte(h899);
                  for h900 in (rz894.child_mask()).iter() {
                    rt.tick();
                    rz894.descend_to_byte(h900);
                    let hp904 = [h900];
                    for h901 in (rz894.child_mask()).iter() {
                      rt.tick();
                      rz894.descend_to_byte(h901);
                      let hp905 = [h901];
                      for h902 in (rz894.child_mask()).iter() {
                        rt.tick();
                        rz894.descend_to_byte(h902);
                        let hp906 = [h902];
                        for h903 in (rz894.child_mask()).iter() {
                          rt.tick();
                          let hp907 = [h903];
                          let p908 = [h900, h901, h902, h903];
                          let p909 = [0x00, 0x00, 0x00, 0x17, h900, h901, h902, h903];
                          wz893.descend_to(&p909);
                          wz893.set_val(());
                          wz893.ascend(8);
                        }
                        rz894.ascend_byte();
                      }
                      rz894.ascend_byte();
                    }
                    rz894.ascend_byte();
                  }
                  let hp913 = [h899];
                  if !(rz894.child_mask()).is_empty_mask() {
                    let p914 = [0x00, 0x00, 0x00, 0x16, h896, h897, h898, h899];
                    wz893.descend_to(&p914);
                    wz893.set_val(());
                    wz893.ascend(8);
                    wz893.join_map_into(s915.clone());
                  }
                  rz894.ascend_byte();
                }
                rz894.ascend_byte();
              }
              rz894.ascend_byte();
            }
            rz894.ascend_byte();
          }
          rz894.ascend_byte();
        }
      }
    }
    s892
}

fn f833(rt: &mut zp::Rt, q794: &zp::Space, q832: &zp::Space) -> zp::Space {
    let mut s834 = zp::Space::new();
    {
      let mut wz835 = s834.write_zipper();
      {
        let mut rz836 = q794.read_zipper();
        for h837 in (rz836.child_mask()).iter() {
          rt.tick();
          rz836.descend_to_byte(h837);
          let hp885 = [h837];
          for h838 in (rz836.child_mask()).iter() {
            rt.tick();
            rz836.descend_to_byte(h838);
            let hp886 = [h838];
            for h839 in (rz836.child_mask()).iter() {
              rt.tick();
              rz836.descend_to_byte(h839);
              let hp887 = [h839];
              for h840 in (rz836.child_mask()).iter() {
                rt.tick();
                rz836.descend_to_byte(h840);
                let hp888 = [h840];
                let p889 = [0x00, 0x00, 0x00, 0x1f, h837, h838, h839, h840];
                let mut s883 = zp::Space::new();
                {
                  let mut wz884 = s883.write_zipper();
                  wz884.descend_to(&p889);
                  wz884.set_val(());
                  wz884.ascend(8);
                  wz884.join_map_into(q832.clone());
                }
                for h841 in (rz836.child_mask()).iter() {
                  rt.tick();
                  rz836.descend_to_byte(h841);
                  let hp878 = [h841];
                  for h842 in (rz836.child_mask()).iter() {
                    rt.tick();
                    rz836.descend_to_byte(h842);
                    let hp879 = [h842];
                    for h843 in (rz836.child_mask()).iter() {
                      rt.tick();
                      rz836.descend_to_byte(h843);
                      let hp880 = [h843];
                      for h844 in (rz836.child_mask()).iter() {
                        rt.tick();
                        rz836.descend_to_byte(h844);
                        let hp881 = [h844];
                        let p882 = [0x00, 0x00, 0x00, 0x12, h841, h842, h843, h844];
                        let mut s876 = zp::Space::new();
                        {
                          let mut wz877 = s876.write_zipper();
                          wz877.descend_to(&p882);
                          wz877.set_val(());
                          wz877.ascend(8);
                          wz877.join_map_into(s883.clone());
                        }
                        for h845 in (rz836.child_mask()).iter() {
                          rt.tick();
                          rz836.descend_to_byte(h845);
                          let hp871 = [h845];
                          for h846 in (rz836.child_mask()).iter() {
                            rt.tick();
                            rz836.descend_to_byte(h846);
                            let hp872 = [h846];
                            for h847 in (rz836.child_mask()).iter() {
                              rt.tick();
                              rz836.descend_to_byte(h847);
                              let hp873 = [h847];
                              for h848 in (rz836.child_mask()).iter() {
                                rt.tick();
                                rz836.descend_to_byte(h848);
                                let hp874 = [h848];
                                let p875 = [0x00, 0x00, 0x00, 0x13, h845, h846, h847, h848];
                                let mut s869 = zp::Space::new();
                                {
                                  let mut wz870 = s869.write_zipper();
                                  wz870.descend_to(&p875);
                                  wz870.set_val(());
                                  wz870.ascend(8);
                                  wz870.join_map_into(s876.clone());
                                }
                                for h849 in (rz836.child_mask()).iter() {
                                  rt.tick();
                                  rz836.descend_to_byte(h849);
                                  let hp864 = [h849];
                                  for h850 in (rz836.child_mask()).iter() {
                                    rt.tick();
                                    rz836.descend_to_byte(h850);
                                    let hp865 = [h850];
                                    for h851 in (rz836.child_mask()).iter() {
                                      rt.tick();
                                      rz836.descend_to_byte(h851);
                                      let hp866 = [h851];
                                      for h852 in (rz836.child_mask()).iter() {
                                        rt.tick();
                                        rz836.descend_to_byte(h852);
                                        let hp867 = [h852];
                                        let p868 = [0x00, 0x00, 0x00, 0x14, h849, h850, h851, h852];
                                        let mut s862 = zp::Space::new();
                                        {
                                          let mut wz863 = s862.write_zipper();
                                          wz863.descend_to(&p868);
                                          wz863.set_val(());
                                          wz863.ascend(8);
                                          wz863.join_map_into(s869.clone());
                                        }
                                        for h853 in (rz836.child_mask()).iter() {
                                          rt.tick();
                                          rz836.descend_to_byte(h853);
                                          let hp858 = [h853];
                                          for h854 in (rz836.child_mask()).iter() {
                                            rt.tick();
                                            rz836.descend_to_byte(h854);
                                            let hp859 = [h854];
                                            for h855 in (rz836.child_mask()).iter() {
                                              rt.tick();
                                              rz836.descend_to_byte(h855);
                                              let s856 = rz836.make_map();
                                              let hp860 = [h855];
                                              let s920 = f891(rt, &s856, &rz836.path()[16..19], &s862);
                                              wz835.join_map_into(s920);
                                              rz836.ascend_byte();
                                            }
                                            rz836.ascend_byte();
                                          }
                                          rz836.ascend_byte();
                                        }
                                        rz836.ascend_byte();
                                      }
                                      rz836.ascend_byte();
                                    }
                                    rz836.ascend_byte();
                                  }
                                  rz836.ascend_byte();
                                }
                                rz836.ascend_byte();
                              }
                              rz836.ascend_byte();
                            }
                            rz836.ascend_byte();
                          }
                          rz836.ascend_byte();
                        }
                        rz836.ascend_byte();
                      }
                      rz836.ascend_byte();
                    }
                    rz836.ascend_byte();
                  }
                  rz836.ascend_byte();
                }
                rz836.ascend_byte();
              }
              rz836.ascend_byte();
            }
            rz836.ascend_byte();
          }
          rz836.ascend_byte();
        }
      }
    }
    s834
}

fn f770(rt: &mut zp::Rt, q745: &zp::Space, q747: &[u8], q769: &zp::Space) -> zp::Space {
    let mut s771 = zp::Space::new();
    {
      let mut wz772 = s771.write_zipper();
      {
        let mut rz773 = q745.read_zipper();
        for h774 in (rz773.child_mask()).iter() {
          rt.tick();
          rz773.descend_to_byte(h774);
          let hp825 = [h774];
          let p826 = zp::cat_path(q747, &hp825);
          for h775 in (rz773.child_mask()).iter() {
            rt.tick();
            rz773.descend_to_byte(h775);
            let hp827 = [h775];
            let p828 = zp::cat_path(&p826, &hp827);
            for h776 in (rz773.child_mask()).iter() {
              rt.tick();
              rz773.descend_to_byte(h776);
              let hp829 = [h776];
              let p830 = zp::cat_path(&p828, &hp829);
              let p831 = zp::cat_path(b"\x00\x00\x00\x1a", &p830);
              let mut s823 = zp::Space::new();
              {
                let mut wz824 = s823.write_zipper();
                wz824.descend_to(&p831);
                wz824.set_val(());
                wz824.ascend((&p831).len());
                wz824.join_map_into(q769.clone());
              }
              for h777 in (rz773.child_mask()).iter() {
                rt.tick();
                rz773.descend_to_byte(h777);
                let hp818 = [h777];
                for h778 in (rz773.child_mask()).iter() {
                  rt.tick();
                  rz773.descend_to_byte(h778);
                  let hp819 = [h778];
                  for h779 in (rz773.child_mask()).iter() {
                    rt.tick();
                    rz773.descend_to_byte(h779);
                    let hp820 = [h779];
                    for h780 in (rz773.child_mask()).iter() {
                      rt.tick();
                      rz773.descend_to_byte(h780);
                      let hp821 = [h780];
                      let p822 = [0x00, 0x00, 0x00, 0x1b, h777, h778, h779, h780];
                      let mut s816 = zp::Space::new();
                      {
                        let mut wz817 = s816.write_zipper();
                        wz817.descend_to(&p822);
                        wz817.set_val(());
                        wz817.ascend(8);
                        wz817.join_map_into(s823.clone());
                      }
                      for h781 in (rz773.child_mask()).iter() {
                        rt.tick();
                        rz773.descend_to_byte(h781);
                        let hp811 = [h781];
                        for h782 in (rz773.child_mask()).iter() {
                          rt.tick();
                          rz773.descend_to_byte(h782);
                          let hp812 = [h782];
                          for h783 in (rz773.child_mask()).iter() {
                            rt.tick();
                            rz773.descend_to_byte(h783);
                            let hp813 = [h783];
                            for h784 in (rz773.child_mask()).iter() {
                              rt.tick();
                              rz773.descend_to_byte(h784);
                              let hp814 = [h784];
                              let p815 = [0x00, 0x00, 0x00, 0x1c, h781, h782, h783, h784];
                              let mut s809 = zp::Space::new();
                              {
                                let mut wz810 = s809.write_zipper();
                                wz810.descend_to(&p815);
                                wz810.set_val(());
                                wz810.ascend(8);
                                wz810.join_map_into(s816.clone());
                              }
                              for h785 in (rz773.child_mask()).iter() {
                                rt.tick();
                                rz773.descend_to_byte(h785);
                                let hp804 = [h785];
                                for h786 in (rz773.child_mask()).iter() {
                                  rt.tick();
                                  rz773.descend_to_byte(h786);
                                  let hp805 = [h786];
                                  for h787 in (rz773.child_mask()).iter() {
                                    rt.tick();
                                    rz773.descend_to_byte(h787);
                                    let hp806 = [h787];
                                    for h788 in (rz773.child_mask()).iter() {
                                      rt.tick();
                                      rz773.descend_to_byte(h788);
                                      let hp807 = [h788];
                                      let p808 = [0x00, 0x00, 0x00, 0x1d, h785, h786, h787, h788];
                                      let mut s802 = zp::Space::new();
                                      {
                                        let mut wz803 = s802.write_zipper();
                                        wz803.descend_to(&p808);
                                        wz803.set_val(());
                                        wz803.ascend(8);
                                        wz803.join_map_into(s809.clone());
                                      }
                                      for h789 in (rz773.child_mask()).iter() {
                                        rt.tick();
                                        rz773.descend_to_byte(h789);
                                        let hp797 = [h789];
                                        for h790 in (rz773.child_mask()).iter() {
                                          rt.tick();
                                          rz773.descend_to_byte(h790);
                                          let hp798 = [h790];
                                          for h791 in (rz773.child_mask()).iter() {
                                            rt.tick();
                                            rz773.descend_to_byte(h791);
                                            let hp799 = [h791];
                                            for h792 in (rz773.child_mask()).iter() {
                                              rt.tick();
                                              rz773.descend_to_byte(h792);
                                              let s793 = rz773.make_map();
                                              let hp800 = [h792];
                                              let p801 = [0x00, 0x00, 0x00, 0x1e, h789, h790, h791, h792];
                                              let mut s795 = zp::Space::new();
                                              {
                                                let mut wz796 = s795.write_zipper();
                                                wz796.descend_to(&p801);
                                                wz796.set_val(());
                                                wz796.ascend(8);
                                                wz796.join_map_into(s802.clone());
                                              }
                                              let s921 = f833(rt, &s793, &s795);
                                              wz772.join_map_into(s921);
                                              rz773.ascend_byte();
                                            }
                                            rz773.ascend_byte();
                                          }
                                          rz773.ascend_byte();
                                        }
                                        rz773.ascend_byte();
                                      }
                                      rz773.ascend_byte();
                                    }
                                    rz773.ascend_byte();
                                  }
                                  rz773.ascend_byte();
                                }
                                rz773.ascend_byte();
                              }
                              rz773.ascend_byte();
                            }
                            rz773.ascend_byte();
                          }
                          rz773.ascend_byte();
                        }
                        rz773.ascend_byte();
                      }
                      rz773.ascend_byte();
                    }
                    rz773.ascend_byte();
                  }
                  rz773.ascend_byte();
                }
                rz773.ascend_byte();
              }
              rz773.ascend_byte();
            }
            rz773.ascend_byte();
          }
          rz773.ascend_byte();
        }
      }
    }
    s771
}

fn f1087(rt: &mut zp::Rt, q1053: &zp::Space, q1057: &[u8], q1086: &zp::Space) -> zp::Space {
    let mut s1088 = zp::Space::new();
    {
      let mut wz1089 = s1088.write_zipper();
      {
        let mut rz1090 = q1053.read_zipper();
        for h1091 in (rz1090.child_mask()).iter() {
          rt.tick();
          rz1090.descend_to_byte(h1091);
          let hp1113 = [h1091];
          let p1114 = zp::cat_path(q1057, &hp1113);
          let p1115 = zp::cat_path(b"\x00\x00\x00\x15", &p1114);
          let mut s1111 = zp::Space::new();
          {
            let mut wz1112 = s1111.write_zipper();
            wz1112.descend_to(&p1115);
            wz1112.set_val(());
            wz1112.ascend((&p1115).len());
            wz1112.join_map_into(q1086.clone());
          }
          for h1092 in (rz1090.child_mask()).iter() {
            rt.tick();
            rz1090.descend_to_byte(h1092);
            let hp1106 = [h1092];
            for h1093 in (rz1090.child_mask()).iter() {
              rt.tick();
              rz1090.descend_to_byte(h1093);
              let hp1107 = [h1093];
              for h1094 in (rz1090.child_mask()).iter() {
                rt.tick();
                rz1090.descend_to_byte(h1094);
                let hp1108 = [h1094];
                for h1095 in (rz1090.child_mask()).iter() {
                  rt.tick();
                  rz1090.descend_to_byte(h1095);
                  for h1096 in (rz1090.child_mask()).iter() {
                    rt.tick();
                    rz1090.descend_to_byte(h1096);
                    let hp1100 = [h1096];
                    for h1097 in (rz1090.child_mask()).iter() {
                      rt.tick();
                      rz1090.descend_to_byte(h1097);
                      let hp1101 = [h1097];
                      for h1098 in (rz1090.child_mask()).iter() {
                        rt.tick();
                        rz1090.descend_to_byte(h1098);
                        let hp1102 = [h1098];
                        for h1099 in (rz1090.child_mask()).iter() {
                          rt.tick();
                          let hp1103 = [h1099];
                          let p1104 = [h1096, h1097, h1098, h1099];
                          let p1105 = [0x00, 0x00, 0x00, 0x17, h1096, h1097, h1098, h1099];
                          wz1089.descend_to(&p1105);
                          wz1089.set_val(());
                          wz1089.ascend(8);
                        }
                        rz1090.ascend_byte();
                      }
                      rz1090.ascend_byte();
                    }
                    rz1090.ascend_byte();
                  }
                  let hp1109 = [h1095];
                  if !(rz1090.child_mask()).is_empty_mask() {
                    let p1110 = [0x00, 0x00, 0x00, 0x16, h1092, h1093, h1094, h1095];
                    wz1089.descend_to(&p1110);
                    wz1089.set_val(());
                    wz1089.ascend(8);
                    wz1089.join_map_into(s1111.clone());
                  }
                  rz1090.ascend_byte();
                }
                rz1090.ascend_byte();
              }
              rz1090.ascend_byte();
            }
            rz1090.ascend_byte();
          }
          rz1090.ascend_byte();
        }
      }
    }
    s1088
}

fn f1029(rt: &mut zp::Rt, q990: &zp::Space, q1028: &zp::Space) -> zp::Space {
    let mut s1030 = zp::Space::new();
    {
      let mut wz1031 = s1030.write_zipper();
      {
        let mut rz1032 = q990.read_zipper();
        for h1033 in (rz1032.child_mask()).iter() {
          rt.tick();
          rz1032.descend_to_byte(h1033);
          let hp1081 = [h1033];
          for h1034 in (rz1032.child_mask()).iter() {
            rt.tick();
            rz1032.descend_to_byte(h1034);
            let hp1082 = [h1034];
            for h1035 in (rz1032.child_mask()).iter() {
              rt.tick();
              rz1032.descend_to_byte(h1035);
              let hp1083 = [h1035];
              for h1036 in (rz1032.child_mask()).iter() {
                rt.tick();
                rz1032.descend_to_byte(h1036);
                let hp1084 = [h1036];
                let p1085 = [0x00, 0x00, 0x00, 0x1f, h1033, h1034, h1035, h1036];
                let mut s1079 = zp::Space::new();
                {
                  let mut wz1080 = s1079.write_zipper();
                  wz1080.descend_to(&p1085);
                  wz1080.set_val(());
                  wz1080.ascend(8);
                  wz1080.join_map_into(q1028.clone());
                }
                for h1037 in (rz1032.child_mask()).iter() {
                  rt.tick();
                  rz1032.descend_to_byte(h1037);
                  let hp1074 = [h1037];
                  for h1038 in (rz1032.child_mask()).iter() {
                    rt.tick();
                    rz1032.descend_to_byte(h1038);
                    let hp1075 = [h1038];
                    for h1039 in (rz1032.child_mask()).iter() {
                      rt.tick();
                      rz1032.descend_to_byte(h1039);
                      let hp1076 = [h1039];
                      for h1040 in (rz1032.child_mask()).iter() {
                        rt.tick();
                        rz1032.descend_to_byte(h1040);
                        let hp1077 = [h1040];
                        let p1078 = [0x00, 0x00, 0x00, 0x12, h1037, h1038, h1039, h1040];
                        let mut s1072 = zp::Space::new();
                        {
                          let mut wz1073 = s1072.write_zipper();
                          wz1073.descend_to(&p1078);
                          wz1073.set_val(());
                          wz1073.ascend(8);
                          wz1073.join_map_into(s1079.clone());
                        }
                        for h1041 in (rz1032.child_mask()).iter() {
                          rt.tick();
                          rz1032.descend_to_byte(h1041);
                          let hp1067 = [h1041];
                          for h1042 in (rz1032.child_mask()).iter() {
                            rt.tick();
                            rz1032.descend_to_byte(h1042);
                            let hp1068 = [h1042];
                            for h1043 in (rz1032.child_mask()).iter() {
                              rt.tick();
                              rz1032.descend_to_byte(h1043);
                              let hp1069 = [h1043];
                              for h1044 in (rz1032.child_mask()).iter() {
                                rt.tick();
                                rz1032.descend_to_byte(h1044);
                                let hp1070 = [h1044];
                                let p1071 = [0x00, 0x00, 0x00, 0x13, h1041, h1042, h1043, h1044];
                                let mut s1065 = zp::Space::new();
                                {
                                  let mut wz1066 = s1065.write_zipper();
                                  wz1066.descend_to(&p1071);
                                  wz1066.set_val(());
                                  wz1066.ascend(8);
                                  wz1066.join_map_into(s1072.clone());
                                }
                                for h1045 in (rz1032.child_mask()).iter() {
                                  rt.tick();
                                  rz1032.descend_to_byte(h1045);
                                  let hp1060 = [h1045];
                                  for h1046 in (rz1032.child_mask()).iter() {
                                    rt.tick();
                                    rz1032.descend_to_byte(h1046);
                                    let hp1061 = [h1046];
                                    for h1047 in (rz1032.child_mask()).iter() {
                                      rt.tick();
                                      rz1032.descend_to_byte(h1047);
                                      let hp1062 = [h1047];
                                      for h1048 in (rz1032.child_mask()).iter() {
                                        rt.tick();
                                        rz1032.descend_to_byte(h1048);
                                        let hp1063 = [h1048];
                                        let p1064 = [0x00, 0x00, 0x00, 0x14, h1045, h1046, h1047, h1048];
                                        let mut s1058 = zp::Space::new();
                                        {
                                          let mut wz1059 = s1058.write_zipper();
                                          wz1059.descend_to(&p1064);
                                          wz1059.set_val(());
                                          wz1059.ascend(8);
                                          wz1059.join_map_into(s1065.clone());
                                        }
                                        for h1049 in (rz1032.child_mask()).iter() {
                                          rt.tick();
                                          rz1032.descend_to_byte(h1049);
                                          let hp1054 = [h1049];
                                          for h1050 in (rz1032.child_mask()).iter() {
                                            rt.tick();
                                            rz1032.descend_to_byte(h1050);
                                            let hp1055 = [h1050];
                                            for h1051 in (rz1032.child_mask()).iter() {
                                              rt.tick();
                                              rz1032.descend_to_byte(h1051);
                                              let s1052 = rz1032.make_map();
                                              let hp1056 = [h1051];
                                              let s1116 = f1087(rt, &s1052, &rz1032.path()[16..19], &s1058);
                                              wz1031.join_map_into(s1116);
                                              rz1032.ascend_byte();
                                            }
                                            rz1032.ascend_byte();
                                          }
                                          rz1032.ascend_byte();
                                        }
                                        rz1032.ascend_byte();
                                      }
                                      rz1032.ascend_byte();
                                    }
                                    rz1032.ascend_byte();
                                  }
                                  rz1032.ascend_byte();
                                }
                                rz1032.ascend_byte();
                              }
                              rz1032.ascend_byte();
                            }
                            rz1032.ascend_byte();
                          }
                          rz1032.ascend_byte();
                        }
                        rz1032.ascend_byte();
                      }
                      rz1032.ascend_byte();
                    }
                    rz1032.ascend_byte();
                  }
                  rz1032.ascend_byte();
                }
                rz1032.ascend_byte();
              }
              rz1032.ascend_byte();
            }
            rz1032.ascend_byte();
          }
          rz1032.ascend_byte();
        }
      }
    }
    s1030
}

fn f966(rt: &mut zp::Rt, q941: &zp::Space, q943: &[u8], q965: &zp::Space) -> zp::Space {
    let mut s967 = zp::Space::new();
    {
      let mut wz968 = s967.write_zipper();
      {
        let mut rz969 = q941.read_zipper();
        for h970 in (rz969.child_mask()).iter() {
          rt.tick();
          rz969.descend_to_byte(h970);
          let hp1021 = [h970];
          let p1022 = zp::cat_path(q943, &hp1021);
          for h971 in (rz969.child_mask()).iter() {
            rt.tick();
            rz969.descend_to_byte(h971);
            let hp1023 = [h971];
            let p1024 = zp::cat_path(&p1022, &hp1023);
            for h972 in (rz969.child_mask()).iter() {
              rt.tick();
              rz969.descend_to_byte(h972);
              let hp1025 = [h972];
              let p1026 = zp::cat_path(&p1024, &hp1025);
              let p1027 = zp::cat_path(b"\x00\x00\x00\x1a", &p1026);
              let mut s1019 = zp::Space::new();
              {
                let mut wz1020 = s1019.write_zipper();
                wz1020.descend_to(&p1027);
                wz1020.set_val(());
                wz1020.ascend((&p1027).len());
                wz1020.join_map_into(q965.clone());
              }
              for h973 in (rz969.child_mask()).iter() {
                rt.tick();
                rz969.descend_to_byte(h973);
                let hp1014 = [h973];
                for h974 in (rz969.child_mask()).iter() {
                  rt.tick();
                  rz969.descend_to_byte(h974);
                  let hp1015 = [h974];
                  for h975 in (rz969.child_mask()).iter() {
                    rt.tick();
                    rz969.descend_to_byte(h975);
                    let hp1016 = [h975];
                    for h976 in (rz969.child_mask()).iter() {
                      rt.tick();
                      rz969.descend_to_byte(h976);
                      let hp1017 = [h976];
                      let p1018 = [0x00, 0x00, 0x00, 0x1b, h973, h974, h975, h976];
                      let mut s1012 = zp::Space::new();
                      {
                        let mut wz1013 = s1012.write_zipper();
                        wz1013.descend_to(&p1018);
                        wz1013.set_val(());
                        wz1013.ascend(8);
                        wz1013.join_map_into(s1019.clone());
                      }
                      for h977 in (rz969.child_mask()).iter() {
                        rt.tick();
                        rz969.descend_to_byte(h977);
                        let hp1007 = [h977];
                        for h978 in (rz969.child_mask()).iter() {
                          rt.tick();
                          rz969.descend_to_byte(h978);
                          let hp1008 = [h978];
                          for h979 in (rz969.child_mask()).iter() {
                            rt.tick();
                            rz969.descend_to_byte(h979);
                            let hp1009 = [h979];
                            for h980 in (rz969.child_mask()).iter() {
                              rt.tick();
                              rz969.descend_to_byte(h980);
                              let hp1010 = [h980];
                              let p1011 = [0x00, 0x00, 0x00, 0x1c, h977, h978, h979, h980];
                              let mut s1005 = zp::Space::new();
                              {
                                let mut wz1006 = s1005.write_zipper();
                                wz1006.descend_to(&p1011);
                                wz1006.set_val(());
                                wz1006.ascend(8);
                                wz1006.join_map_into(s1012.clone());
                              }
                              for h981 in (rz969.child_mask()).iter() {
                                rt.tick();
                                rz969.descend_to_byte(h981);
                                let hp1000 = [h981];
                                for h982 in (rz969.child_mask()).iter() {
                                  rt.tick();
                                  rz969.descend_to_byte(h982);
                                  let hp1001 = [h982];
                                  for h983 in (rz969.child_mask()).iter() {
                                    rt.tick();
                                    rz969.descend_to_byte(h983);
                                    let hp1002 = [h983];
                                    for h984 in (rz969.child_mask()).iter() {
                                      rt.tick();
                                      rz969.descend_to_byte(h984);
                                      let hp1003 = [h984];
                                      let p1004 = [0x00, 0x00, 0x00, 0x1d, h981, h982, h983, h984];
                                      let mut s998 = zp::Space::new();
                                      {
                                        let mut wz999 = s998.write_zipper();
                                        wz999.descend_to(&p1004);
                                        wz999.set_val(());
                                        wz999.ascend(8);
                                        wz999.join_map_into(s1005.clone());
                                      }
                                      for h985 in (rz969.child_mask()).iter() {
                                        rt.tick();
                                        rz969.descend_to_byte(h985);
                                        let hp993 = [h985];
                                        for h986 in (rz969.child_mask()).iter() {
                                          rt.tick();
                                          rz969.descend_to_byte(h986);
                                          let hp994 = [h986];
                                          for h987 in (rz969.child_mask()).iter() {
                                            rt.tick();
                                            rz969.descend_to_byte(h987);
                                            let hp995 = [h987];
                                            for h988 in (rz969.child_mask()).iter() {
                                              rt.tick();
                                              rz969.descend_to_byte(h988);
                                              let s989 = rz969.make_map();
                                              let hp996 = [h988];
                                              let p997 = [0x00, 0x00, 0x00, 0x1e, h985, h986, h987, h988];
                                              let mut s991 = zp::Space::new();
                                              {
                                                let mut wz992 = s991.write_zipper();
                                                wz992.descend_to(&p997);
                                                wz992.set_val(());
                                                wz992.ascend(8);
                                                wz992.join_map_into(s998.clone());
                                              }
                                              let s1117 = f1029(rt, &s989, &s991);
                                              wz968.join_map_into(s1117);
                                              rz969.ascend_byte();
                                            }
                                            rz969.ascend_byte();
                                          }
                                          rz969.ascend_byte();
                                        }
                                        rz969.ascend_byte();
                                      }
                                      rz969.ascend_byte();
                                    }
                                    rz969.ascend_byte();
                                  }
                                  rz969.ascend_byte();
                                }
                                rz969.ascend_byte();
                              }
                              rz969.ascend_byte();
                            }
                            rz969.ascend_byte();
                          }
                          rz969.ascend_byte();
                        }
                        rz969.ascend_byte();
                      }
                      rz969.ascend_byte();
                    }
                    rz969.ascend_byte();
                  }
                  rz969.ascend_byte();
                }
                rz969.ascend_byte();
              }
              rz969.ascend_byte();
            }
            rz969.ascend_byte();
          }
          rz969.ascend_byte();
        }
      }
    }
    s967
}

fn f1283(rt: &mut zp::Rt, q1249: &zp::Space, q1253: &[u8], q1282: &zp::Space) -> zp::Space {
    let mut s1284 = zp::Space::new();
    {
      let mut wz1285 = s1284.write_zipper();
      {
        let mut rz1286 = q1249.read_zipper();
        for h1287 in (rz1286.child_mask()).iter() {
          rt.tick();
          rz1286.descend_to_byte(h1287);
          let hp1309 = [h1287];
          let p1310 = zp::cat_path(q1253, &hp1309);
          let p1311 = zp::cat_path(b"\x00\x00\x00\x15", &p1310);
          let mut s1307 = zp::Space::new();
          {
            let mut wz1308 = s1307.write_zipper();
            wz1308.descend_to(&p1311);
            wz1308.set_val(());
            wz1308.ascend((&p1311).len());
            wz1308.join_map_into(q1282.clone());
          }
          for h1288 in (rz1286.child_mask()).iter() {
            rt.tick();
            rz1286.descend_to_byte(h1288);
            let hp1302 = [h1288];
            for h1289 in (rz1286.child_mask()).iter() {
              rt.tick();
              rz1286.descend_to_byte(h1289);
              let hp1303 = [h1289];
              for h1290 in (rz1286.child_mask()).iter() {
                rt.tick();
                rz1286.descend_to_byte(h1290);
                let hp1304 = [h1290];
                for h1291 in (rz1286.child_mask()).iter() {
                  rt.tick();
                  rz1286.descend_to_byte(h1291);
                  for h1292 in (rz1286.child_mask()).iter() {
                    rt.tick();
                    rz1286.descend_to_byte(h1292);
                    let hp1296 = [h1292];
                    for h1293 in (rz1286.child_mask()).iter() {
                      rt.tick();
                      rz1286.descend_to_byte(h1293);
                      let hp1297 = [h1293];
                      for h1294 in (rz1286.child_mask()).iter() {
                        rt.tick();
                        rz1286.descend_to_byte(h1294);
                        let hp1298 = [h1294];
                        for h1295 in (rz1286.child_mask()).iter() {
                          rt.tick();
                          let hp1299 = [h1295];
                          let p1300 = [h1292, h1293, h1294, h1295];
                          let p1301 = [0x00, 0x00, 0x00, 0x17, h1292, h1293, h1294, h1295];
                          wz1285.descend_to(&p1301);
                          wz1285.set_val(());
                          wz1285.ascend(8);
                        }
                        rz1286.ascend_byte();
                      }
                      rz1286.ascend_byte();
                    }
                    rz1286.ascend_byte();
                  }
                  let hp1305 = [h1291];
                  if !(rz1286.child_mask()).is_empty_mask() {
                    let p1306 = [0x00, 0x00, 0x00, 0x16, h1288, h1289, h1290, h1291];
                    wz1285.descend_to(&p1306);
                    wz1285.set_val(());
                    wz1285.ascend(8);
                    wz1285.join_map_into(s1307.clone());
                  }
                  rz1286.ascend_byte();
                }
                rz1286.ascend_byte();
              }
              rz1286.ascend_byte();
            }
            rz1286.ascend_byte();
          }
          rz1286.ascend_byte();
        }
      }
    }
    s1284
}

fn f1225(rt: &mut zp::Rt, q1186: &zp::Space, q1224: &zp::Space) -> zp::Space {
    let mut s1226 = zp::Space::new();
    {
      let mut wz1227 = s1226.write_zipper();
      {
        let mut rz1228 = q1186.read_zipper();
        for h1229 in (rz1228.child_mask()).iter() {
          rt.tick();
          rz1228.descend_to_byte(h1229);
          let hp1277 = [h1229];
          for h1230 in (rz1228.child_mask()).iter() {
            rt.tick();
            rz1228.descend_to_byte(h1230);
            let hp1278 = [h1230];
            for h1231 in (rz1228.child_mask()).iter() {
              rt.tick();
              rz1228.descend_to_byte(h1231);
              let hp1279 = [h1231];
              for h1232 in (rz1228.child_mask()).iter() {
                rt.tick();
                rz1228.descend_to_byte(h1232);
                let hp1280 = [h1232];
                let p1281 = [0x00, 0x00, 0x00, 0x1f, h1229, h1230, h1231, h1232];
                let mut s1275 = zp::Space::new();
                {
                  let mut wz1276 = s1275.write_zipper();
                  wz1276.descend_to(&p1281);
                  wz1276.set_val(());
                  wz1276.ascend(8);
                  wz1276.join_map_into(q1224.clone());
                }
                for h1233 in (rz1228.child_mask()).iter() {
                  rt.tick();
                  rz1228.descend_to_byte(h1233);
                  let hp1270 = [h1233];
                  for h1234 in (rz1228.child_mask()).iter() {
                    rt.tick();
                    rz1228.descend_to_byte(h1234);
                    let hp1271 = [h1234];
                    for h1235 in (rz1228.child_mask()).iter() {
                      rt.tick();
                      rz1228.descend_to_byte(h1235);
                      let hp1272 = [h1235];
                      for h1236 in (rz1228.child_mask()).iter() {
                        rt.tick();
                        rz1228.descend_to_byte(h1236);
                        let hp1273 = [h1236];
                        let p1274 = [0x00, 0x00, 0x00, 0x12, h1233, h1234, h1235, h1236];
                        let mut s1268 = zp::Space::new();
                        {
                          let mut wz1269 = s1268.write_zipper();
                          wz1269.descend_to(&p1274);
                          wz1269.set_val(());
                          wz1269.ascend(8);
                          wz1269.join_map_into(s1275.clone());
                        }
                        for h1237 in (rz1228.child_mask()).iter() {
                          rt.tick();
                          rz1228.descend_to_byte(h1237);
                          let hp1263 = [h1237];
                          for h1238 in (rz1228.child_mask()).iter() {
                            rt.tick();
                            rz1228.descend_to_byte(h1238);
                            let hp1264 = [h1238];
                            for h1239 in (rz1228.child_mask()).iter() {
                              rt.tick();
                              rz1228.descend_to_byte(h1239);
                              let hp1265 = [h1239];
                              for h1240 in (rz1228.child_mask()).iter() {
                                rt.tick();
                                rz1228.descend_to_byte(h1240);
                                let hp1266 = [h1240];
                                let p1267 = [0x00, 0x00, 0x00, 0x13, h1237, h1238, h1239, h1240];
                                let mut s1261 = zp::Space::new();
                                {
                                  let mut wz1262 = s1261.write_zipper();
                                  wz1262.descend_to(&p1267);
                                  wz1262.set_val(());
                                  wz1262.ascend(8);
                                  wz1262.join_map_into(s1268.clone());
                                }
                                for h1241 in (rz1228.child_mask()).iter() {
                                  rt.tick();
                                  rz1228.descend_to_byte(h1241);
                                  let hp1256 = [h1241];
                                  for h1242 in (rz1228.child_mask()).iter() {
                                    rt.tick();
                                    rz1228.descend_to_byte(h1242);
                                    let hp1257 = [h1242];
                                    for h1243 in (rz1228.child_mask()).iter() {
                                      rt.tick();
                                      rz1228.descend_to_byte(h1243);
                                      let hp1258 = [h1243];
                                      for h1244 in (rz1228.child_mask()).iter() {
                                        rt.tick();
                                        rz1228.descend_to_byte(h1244);
                                        let hp1259 = [h1244];
                                        let p1260 = [0x00, 0x00, 0x00, 0x14, h1241, h1242, h1243, h1244];
                                        let mut s1254 = zp::Space::new();
                                        {
                                          let mut wz1255 = s1254.write_zipper();
                                          wz1255.descend_to(&p1260);
                                          wz1255.set_val(());
                                          wz1255.ascend(8);
                                          wz1255.join_map_into(s1261.clone());
                                        }
                                        for h1245 in (rz1228.child_mask()).iter() {
                                          rt.tick();
                                          rz1228.descend_to_byte(h1245);
                                          let hp1250 = [h1245];
                                          for h1246 in (rz1228.child_mask()).iter() {
                                            rt.tick();
                                            rz1228.descend_to_byte(h1246);
                                            let hp1251 = [h1246];
                                            for h1247 in (rz1228.child_mask()).iter() {
                                              rt.tick();
                                              rz1228.descend_to_byte(h1247);
                                              let s1248 = rz1228.make_map();
                                              let hp1252 = [h1247];
                                              let s1312 = f1283(rt, &s1248, &rz1228.path()[16..19], &s1254);
                                              wz1227.join_map_into(s1312);
                                              rz1228.ascend_byte();
                                            }
                                            rz1228.ascend_byte();
                                          }
                                          rz1228.ascend_byte();
                                        }
                                        rz1228.ascend_byte();
                                      }
                                      rz1228.ascend_byte();
                                    }
                                    rz1228.ascend_byte();
                                  }
                                  rz1228.ascend_byte();
                                }
                                rz1228.ascend_byte();
                              }
                              rz1228.ascend_byte();
                            }
                            rz1228.ascend_byte();
                          }
                          rz1228.ascend_byte();
                        }
                        rz1228.ascend_byte();
                      }
                      rz1228.ascend_byte();
                    }
                    rz1228.ascend_byte();
                  }
                  rz1228.ascend_byte();
                }
                rz1228.ascend_byte();
              }
              rz1228.ascend_byte();
            }
            rz1228.ascend_byte();
          }
          rz1228.ascend_byte();
        }
      }
    }
    s1226
}

fn f1162(rt: &mut zp::Rt, q1137: &zp::Space, q1139: &[u8], q1161: &zp::Space) -> zp::Space {
    let mut s1163 = zp::Space::new();
    {
      let mut wz1164 = s1163.write_zipper();
      {
        let mut rz1165 = q1137.read_zipper();
        for h1166 in (rz1165.child_mask()).iter() {
          rt.tick();
          rz1165.descend_to_byte(h1166);
          let hp1217 = [h1166];
          let p1218 = zp::cat_path(q1139, &hp1217);
          for h1167 in (rz1165.child_mask()).iter() {
            rt.tick();
            rz1165.descend_to_byte(h1167);
            let hp1219 = [h1167];
            let p1220 = zp::cat_path(&p1218, &hp1219);
            for h1168 in (rz1165.child_mask()).iter() {
              rt.tick();
              rz1165.descend_to_byte(h1168);
              let hp1221 = [h1168];
              let p1222 = zp::cat_path(&p1220, &hp1221);
              let p1223 = zp::cat_path(b"\x00\x00\x00\x19", &p1222);
              let mut s1215 = zp::Space::new();
              {
                let mut wz1216 = s1215.write_zipper();
                wz1216.descend_to(&p1223);
                wz1216.set_val(());
                wz1216.ascend((&p1223).len());
                wz1216.join_map_into(q1161.clone());
              }
              for h1169 in (rz1165.child_mask()).iter() {
                rt.tick();
                rz1165.descend_to_byte(h1169);
                let hp1210 = [h1169];
                for h1170 in (rz1165.child_mask()).iter() {
                  rt.tick();
                  rz1165.descend_to_byte(h1170);
                  let hp1211 = [h1170];
                  for h1171 in (rz1165.child_mask()).iter() {
                    rt.tick();
                    rz1165.descend_to_byte(h1171);
                    let hp1212 = [h1171];
                    for h1172 in (rz1165.child_mask()).iter() {
                      rt.tick();
                      rz1165.descend_to_byte(h1172);
                      let hp1213 = [h1172];
                      let p1214 = [0x00, 0x00, 0x00, 0x1b, h1169, h1170, h1171, h1172];
                      let mut s1208 = zp::Space::new();
                      {
                        let mut wz1209 = s1208.write_zipper();
                        wz1209.descend_to(&p1214);
                        wz1209.set_val(());
                        wz1209.ascend(8);
                        wz1209.join_map_into(s1215.clone());
                      }
                      for h1173 in (rz1165.child_mask()).iter() {
                        rt.tick();
                        rz1165.descend_to_byte(h1173);
                        let hp1203 = [h1173];
                        for h1174 in (rz1165.child_mask()).iter() {
                          rt.tick();
                          rz1165.descend_to_byte(h1174);
                          let hp1204 = [h1174];
                          for h1175 in (rz1165.child_mask()).iter() {
                            rt.tick();
                            rz1165.descend_to_byte(h1175);
                            let hp1205 = [h1175];
                            for h1176 in (rz1165.child_mask()).iter() {
                              rt.tick();
                              rz1165.descend_to_byte(h1176);
                              let hp1206 = [h1176];
                              let p1207 = [0x00, 0x00, 0x00, 0x1c, h1173, h1174, h1175, h1176];
                              let mut s1201 = zp::Space::new();
                              {
                                let mut wz1202 = s1201.write_zipper();
                                wz1202.descend_to(&p1207);
                                wz1202.set_val(());
                                wz1202.ascend(8);
                                wz1202.join_map_into(s1208.clone());
                              }
                              for h1177 in (rz1165.child_mask()).iter() {
                                rt.tick();
                                rz1165.descend_to_byte(h1177);
                                let hp1196 = [h1177];
                                for h1178 in (rz1165.child_mask()).iter() {
                                  rt.tick();
                                  rz1165.descend_to_byte(h1178);
                                  let hp1197 = [h1178];
                                  for h1179 in (rz1165.child_mask()).iter() {
                                    rt.tick();
                                    rz1165.descend_to_byte(h1179);
                                    let hp1198 = [h1179];
                                    for h1180 in (rz1165.child_mask()).iter() {
                                      rt.tick();
                                      rz1165.descend_to_byte(h1180);
                                      let hp1199 = [h1180];
                                      let p1200 = [0x00, 0x00, 0x00, 0x1d, h1177, h1178, h1179, h1180];
                                      let mut s1194 = zp::Space::new();
                                      {
                                        let mut wz1195 = s1194.write_zipper();
                                        wz1195.descend_to(&p1200);
                                        wz1195.set_val(());
                                        wz1195.ascend(8);
                                        wz1195.join_map_into(s1201.clone());
                                      }
                                      for h1181 in (rz1165.child_mask()).iter() {
                                        rt.tick();
                                        rz1165.descend_to_byte(h1181);
                                        let hp1189 = [h1181];
                                        for h1182 in (rz1165.child_mask()).iter() {
                                          rt.tick();
                                          rz1165.descend_to_byte(h1182);
                                          let hp1190 = [h1182];
                                          for h1183 in (rz1165.child_mask()).iter() {
                                            rt.tick();
                                            rz1165.descend_to_byte(h1183);
                                            let hp1191 = [h1183];
                                            for h1184 in (rz1165.child_mask()).iter() {
                                              rt.tick();
                                              rz1165.descend_to_byte(h1184);
                                              let s1185 = rz1165.make_map();
                                              let hp1192 = [h1184];
                                              let p1193 = [0x00, 0x00, 0x00, 0x1e, h1181, h1182, h1183, h1184];
                                              let mut s1187 = zp::Space::new();
                                              {
                                                let mut wz1188 = s1187.write_zipper();
                                                wz1188.descend_to(&p1193);
                                                wz1188.set_val(());
                                                wz1188.ascend(8);
                                                wz1188.join_map_into(s1194.clone());
                                              }
                                              let s1313 = f1225(rt, &s1185, &s1187);
                                              wz1164.join_map_into(s1313);
                                              rz1165.ascend_byte();
                                            }
                                            rz1165.ascend_byte();
                                          }
                                          rz1165.ascend_byte();
                                        }
                                        rz1165.ascend_byte();
                                      }
                                      rz1165.ascend_byte();
                                    }
                                    rz1165.ascend_byte();
                                  }
                                  rz1165.ascend_byte();
                                }
                                rz1165.ascend_byte();
                              }
                              rz1165.ascend_byte();
                            }
                            rz1165.ascend_byte();
                          }
                          rz1165.ascend_byte();
                        }
                        rz1165.ascend_byte();
                      }
                      rz1165.ascend_byte();
                    }
                    rz1165.ascend_byte();
                  }
                  rz1165.ascend_byte();
                }
                rz1165.ascend_byte();
              }
              rz1165.ascend_byte();
            }
            rz1165.ascend_byte();
          }
          rz1165.ascend_byte();
        }
      }
    }
    s1163
}

fn f1479(rt: &mut zp::Rt, q1445: &zp::Space, q1449: &[u8], q1478: &zp::Space) -> zp::Space {
    let mut s1480 = zp::Space::new();
    {
      let mut wz1481 = s1480.write_zipper();
      {
        let mut rz1482 = q1445.read_zipper();
        for h1483 in (rz1482.child_mask()).iter() {
          rt.tick();
          rz1482.descend_to_byte(h1483);
          let hp1505 = [h1483];
          let p1506 = zp::cat_path(q1449, &hp1505);
          let p1507 = zp::cat_path(b"\x00\x00\x00\x15", &p1506);
          let mut s1503 = zp::Space::new();
          {
            let mut wz1504 = s1503.write_zipper();
            wz1504.descend_to(&p1507);
            wz1504.set_val(());
            wz1504.ascend((&p1507).len());
            wz1504.join_map_into(q1478.clone());
          }
          for h1484 in (rz1482.child_mask()).iter() {
            rt.tick();
            rz1482.descend_to_byte(h1484);
            let hp1498 = [h1484];
            for h1485 in (rz1482.child_mask()).iter() {
              rt.tick();
              rz1482.descend_to_byte(h1485);
              let hp1499 = [h1485];
              for h1486 in (rz1482.child_mask()).iter() {
                rt.tick();
                rz1482.descend_to_byte(h1486);
                let hp1500 = [h1486];
                for h1487 in (rz1482.child_mask()).iter() {
                  rt.tick();
                  rz1482.descend_to_byte(h1487);
                  for h1488 in (rz1482.child_mask()).iter() {
                    rt.tick();
                    rz1482.descend_to_byte(h1488);
                    let hp1492 = [h1488];
                    for h1489 in (rz1482.child_mask()).iter() {
                      rt.tick();
                      rz1482.descend_to_byte(h1489);
                      let hp1493 = [h1489];
                      for h1490 in (rz1482.child_mask()).iter() {
                        rt.tick();
                        rz1482.descend_to_byte(h1490);
                        let hp1494 = [h1490];
                        for h1491 in (rz1482.child_mask()).iter() {
                          rt.tick();
                          let hp1495 = [h1491];
                          let p1496 = [h1488, h1489, h1490, h1491];
                          let p1497 = [0x00, 0x00, 0x00, 0x17, h1488, h1489, h1490, h1491];
                          wz1481.descend_to(&p1497);
                          wz1481.set_val(());
                          wz1481.ascend(8);
                        }
                        rz1482.ascend_byte();
                      }
                      rz1482.ascend_byte();
                    }
                    rz1482.ascend_byte();
                  }
                  let hp1501 = [h1487];
                  if !(rz1482.child_mask()).is_empty_mask() {
                    let p1502 = [0x00, 0x00, 0x00, 0x16, h1484, h1485, h1486, h1487];
                    wz1481.descend_to(&p1502);
                    wz1481.set_val(());
                    wz1481.ascend(8);
                    wz1481.join_map_into(s1503.clone());
                  }
                  rz1482.ascend_byte();
                }
                rz1482.ascend_byte();
              }
              rz1482.ascend_byte();
            }
            rz1482.ascend_byte();
          }
          rz1482.ascend_byte();
        }
      }
    }
    s1480
}

fn f1421(rt: &mut zp::Rt, q1382: &zp::Space, q1420: &zp::Space) -> zp::Space {
    let mut s1422 = zp::Space::new();
    {
      let mut wz1423 = s1422.write_zipper();
      {
        let mut rz1424 = q1382.read_zipper();
        for h1425 in (rz1424.child_mask()).iter() {
          rt.tick();
          rz1424.descend_to_byte(h1425);
          let hp1473 = [h1425];
          for h1426 in (rz1424.child_mask()).iter() {
            rt.tick();
            rz1424.descend_to_byte(h1426);
            let hp1474 = [h1426];
            for h1427 in (rz1424.child_mask()).iter() {
              rt.tick();
              rz1424.descend_to_byte(h1427);
              let hp1475 = [h1427];
              for h1428 in (rz1424.child_mask()).iter() {
                rt.tick();
                rz1424.descend_to_byte(h1428);
                let hp1476 = [h1428];
                let p1477 = [0x00, 0x00, 0x00, 0x1f, h1425, h1426, h1427, h1428];
                let mut s1471 = zp::Space::new();
                {
                  let mut wz1472 = s1471.write_zipper();
                  wz1472.descend_to(&p1477);
                  wz1472.set_val(());
                  wz1472.ascend(8);
                  wz1472.join_map_into(q1420.clone());
                }
                for h1429 in (rz1424.child_mask()).iter() {
                  rt.tick();
                  rz1424.descend_to_byte(h1429);
                  let hp1466 = [h1429];
                  for h1430 in (rz1424.child_mask()).iter() {
                    rt.tick();
                    rz1424.descend_to_byte(h1430);
                    let hp1467 = [h1430];
                    for h1431 in (rz1424.child_mask()).iter() {
                      rt.tick();
                      rz1424.descend_to_byte(h1431);
                      let hp1468 = [h1431];
                      for h1432 in (rz1424.child_mask()).iter() {
                        rt.tick();
                        rz1424.descend_to_byte(h1432);
                        let hp1469 = [h1432];
                        let p1470 = [0x00, 0x00, 0x00, 0x12, h1429, h1430, h1431, h1432];
                        let mut s1464 = zp::Space::new();
                        {
                          let mut wz1465 = s1464.write_zipper();
                          wz1465.descend_to(&p1470);
                          wz1465.set_val(());
                          wz1465.ascend(8);
                          wz1465.join_map_into(s1471.clone());
                        }
                        for h1433 in (rz1424.child_mask()).iter() {
                          rt.tick();
                          rz1424.descend_to_byte(h1433);
                          let hp1459 = [h1433];
                          for h1434 in (rz1424.child_mask()).iter() {
                            rt.tick();
                            rz1424.descend_to_byte(h1434);
                            let hp1460 = [h1434];
                            for h1435 in (rz1424.child_mask()).iter() {
                              rt.tick();
                              rz1424.descend_to_byte(h1435);
                              let hp1461 = [h1435];
                              for h1436 in (rz1424.child_mask()).iter() {
                                rt.tick();
                                rz1424.descend_to_byte(h1436);
                                let hp1462 = [h1436];
                                let p1463 = [0x00, 0x00, 0x00, 0x13, h1433, h1434, h1435, h1436];
                                let mut s1457 = zp::Space::new();
                                {
                                  let mut wz1458 = s1457.write_zipper();
                                  wz1458.descend_to(&p1463);
                                  wz1458.set_val(());
                                  wz1458.ascend(8);
                                  wz1458.join_map_into(s1464.clone());
                                }
                                for h1437 in (rz1424.child_mask()).iter() {
                                  rt.tick();
                                  rz1424.descend_to_byte(h1437);
                                  let hp1452 = [h1437];
                                  for h1438 in (rz1424.child_mask()).iter() {
                                    rt.tick();
                                    rz1424.descend_to_byte(h1438);
                                    let hp1453 = [h1438];
                                    for h1439 in (rz1424.child_mask()).iter() {
                                      rt.tick();
                                      rz1424.descend_to_byte(h1439);
                                      let hp1454 = [h1439];
                                      for h1440 in (rz1424.child_mask()).iter() {
                                        rt.tick();
                                        rz1424.descend_to_byte(h1440);
                                        let hp1455 = [h1440];
                                        let p1456 = [0x00, 0x00, 0x00, 0x14, h1437, h1438, h1439, h1440];
                                        let mut s1450 = zp::Space::new();
                                        {
                                          let mut wz1451 = s1450.write_zipper();
                                          wz1451.descend_to(&p1456);
                                          wz1451.set_val(());
                                          wz1451.ascend(8);
                                          wz1451.join_map_into(s1457.clone());
                                        }
                                        for h1441 in (rz1424.child_mask()).iter() {
                                          rt.tick();
                                          rz1424.descend_to_byte(h1441);
                                          let hp1446 = [h1441];
                                          for h1442 in (rz1424.child_mask()).iter() {
                                            rt.tick();
                                            rz1424.descend_to_byte(h1442);
                                            let hp1447 = [h1442];
                                            for h1443 in (rz1424.child_mask()).iter() {
                                              rt.tick();
                                              rz1424.descend_to_byte(h1443);
                                              let s1444 = rz1424.make_map();
                                              let hp1448 = [h1443];
                                              let s1508 = f1479(rt, &s1444, &rz1424.path()[16..19], &s1450);
                                              wz1423.join_map_into(s1508);
                                              rz1424.ascend_byte();
                                            }
                                            rz1424.ascend_byte();
                                          }
                                          rz1424.ascend_byte();
                                        }
                                        rz1424.ascend_byte();
                                      }
                                      rz1424.ascend_byte();
                                    }
                                    rz1424.ascend_byte();
                                  }
                                  rz1424.ascend_byte();
                                }
                                rz1424.ascend_byte();
                              }
                              rz1424.ascend_byte();
                            }
                            rz1424.ascend_byte();
                          }
                          rz1424.ascend_byte();
                        }
                        rz1424.ascend_byte();
                      }
                      rz1424.ascend_byte();
                    }
                    rz1424.ascend_byte();
                  }
                  rz1424.ascend_byte();
                }
                rz1424.ascend_byte();
              }
              rz1424.ascend_byte();
            }
            rz1424.ascend_byte();
          }
          rz1424.ascend_byte();
        }
      }
    }
    s1422
}

fn f1358(rt: &mut zp::Rt, q1333: &zp::Space, q1335: &[u8], q1357: &zp::Space) -> zp::Space {
    let mut s1359 = zp::Space::new();
    {
      let mut wz1360 = s1359.write_zipper();
      {
        let mut rz1361 = q1333.read_zipper();
        for h1362 in (rz1361.child_mask()).iter() {
          rt.tick();
          rz1361.descend_to_byte(h1362);
          let hp1413 = [h1362];
          let p1414 = zp::cat_path(q1335, &hp1413);
          for h1363 in (rz1361.child_mask()).iter() {
            rt.tick();
            rz1361.descend_to_byte(h1363);
            let hp1415 = [h1363];
            let p1416 = zp::cat_path(&p1414, &hp1415);
            for h1364 in (rz1361.child_mask()).iter() {
              rt.tick();
              rz1361.descend_to_byte(h1364);
              let hp1417 = [h1364];
              let p1418 = zp::cat_path(&p1416, &hp1417);
              let p1419 = zp::cat_path(b"\x00\x00\x00\x19", &p1418);
              let mut s1411 = zp::Space::new();
              {
                let mut wz1412 = s1411.write_zipper();
                wz1412.descend_to(&p1419);
                wz1412.set_val(());
                wz1412.ascend((&p1419).len());
                wz1412.join_map_into(q1357.clone());
              }
              for h1365 in (rz1361.child_mask()).iter() {
                rt.tick();
                rz1361.descend_to_byte(h1365);
                let hp1406 = [h1365];
                for h1366 in (rz1361.child_mask()).iter() {
                  rt.tick();
                  rz1361.descend_to_byte(h1366);
                  let hp1407 = [h1366];
                  for h1367 in (rz1361.child_mask()).iter() {
                    rt.tick();
                    rz1361.descend_to_byte(h1367);
                    let hp1408 = [h1367];
                    for h1368 in (rz1361.child_mask()).iter() {
                      rt.tick();
                      rz1361.descend_to_byte(h1368);
                      let hp1409 = [h1368];
                      let p1410 = [0x00, 0x00, 0x00, 0x1a, h1365, h1366, h1367, h1368];
                      let mut s1404 = zp::Space::new();
                      {
                        let mut wz1405 = s1404.write_zipper();
                        wz1405.descend_to(&p1410);
                        wz1405.set_val(());
                        wz1405.ascend(8);
                        wz1405.join_map_into(s1411.clone());
                      }
                      for h1369 in (rz1361.child_mask()).iter() {
                        rt.tick();
                        rz1361.descend_to_byte(h1369);
                        let hp1399 = [h1369];
                        for h1370 in (rz1361.child_mask()).iter() {
                          rt.tick();
                          rz1361.descend_to_byte(h1370);
                          let hp1400 = [h1370];
                          for h1371 in (rz1361.child_mask()).iter() {
                            rt.tick();
                            rz1361.descend_to_byte(h1371);
                            let hp1401 = [h1371];
                            for h1372 in (rz1361.child_mask()).iter() {
                              rt.tick();
                              rz1361.descend_to_byte(h1372);
                              let hp1402 = [h1372];
                              let p1403 = [0x00, 0x00, 0x00, 0x1c, h1369, h1370, h1371, h1372];
                              let mut s1397 = zp::Space::new();
                              {
                                let mut wz1398 = s1397.write_zipper();
                                wz1398.descend_to(&p1403);
                                wz1398.set_val(());
                                wz1398.ascend(8);
                                wz1398.join_map_into(s1404.clone());
                              }
                              for h1373 in (rz1361.child_mask()).iter() {
                                rt.tick();
                                rz1361.descend_to_byte(h1373);
                                let hp1392 = [h1373];
                                for h1374 in (rz1361.child_mask()).iter() {
                                  rt.tick();
                                  rz1361.descend_to_byte(h1374);
                                  let hp1393 = [h1374];
                                  for h1375 in (rz1361.child_mask()).iter() {
                                    rt.tick();
                                    rz1361.descend_to_byte(h1375);
                                    let hp1394 = [h1375];
                                    for h1376 in (rz1361.child_mask()).iter() {
                                      rt.tick();
                                      rz1361.descend_to_byte(h1376);
                                      let hp1395 = [h1376];
                                      let p1396 = [0x00, 0x00, 0x00, 0x1d, h1373, h1374, h1375, h1376];
                                      let mut s1390 = zp::Space::new();
                                      {
                                        let mut wz1391 = s1390.write_zipper();
                                        wz1391.descend_to(&p1396);
                                        wz1391.set_val(());
                                        wz1391.ascend(8);
                                        wz1391.join_map_into(s1397.clone());
                                      }
                                      for h1377 in (rz1361.child_mask()).iter() {
                                        rt.tick();
                                        rz1361.descend_to_byte(h1377);
                                        let hp1385 = [h1377];
                                        for h1378 in (rz1361.child_mask()).iter() {
                                          rt.tick();
                                          rz1361.descend_to_byte(h1378);
                                          let hp1386 = [h1378];
                                          for h1379 in (rz1361.child_mask()).iter() {
                                            rt.tick();
                                            rz1361.descend_to_byte(h1379);
                                            let hp1387 = [h1379];
                                            for h1380 in (rz1361.child_mask()).iter() {
                                              rt.tick();
                                              rz1361.descend_to_byte(h1380);
                                              let s1381 = rz1361.make_map();
                                              let hp1388 = [h1380];
                                              let p1389 = [0x00, 0x00, 0x00, 0x1e, h1377, h1378, h1379, h1380];
                                              let mut s1383 = zp::Space::new();
                                              {
                                                let mut wz1384 = s1383.write_zipper();
                                                wz1384.descend_to(&p1389);
                                                wz1384.set_val(());
                                                wz1384.ascend(8);
                                                wz1384.join_map_into(s1390.clone());
                                              }
                                              let s1509 = f1421(rt, &s1381, &s1383);
                                              wz1360.join_map_into(s1509);
                                              rz1361.ascend_byte();
                                            }
                                            rz1361.ascend_byte();
                                          }
                                          rz1361.ascend_byte();
                                        }
                                        rz1361.ascend_byte();
                                      }
                                      rz1361.ascend_byte();
                                    }
                                    rz1361.ascend_byte();
                                  }
                                  rz1361.ascend_byte();
                                }
                                rz1361.ascend_byte();
                              }
                              rz1361.ascend_byte();
                            }
                            rz1361.ascend_byte();
                          }
                          rz1361.ascend_byte();
                        }
                        rz1361.ascend_byte();
                      }
                      rz1361.ascend_byte();
                    }
                    rz1361.ascend_byte();
                  }
                  rz1361.ascend_byte();
                }
                rz1361.ascend_byte();
              }
              rz1361.ascend_byte();
            }
            rz1361.ascend_byte();
          }
          rz1361.ascend_byte();
        }
      }
    }
    s1359
}

fn f1675(rt: &mut zp::Rt, q1641: &zp::Space, q1645: &[u8], q1674: &zp::Space) -> zp::Space {
    let mut s1676 = zp::Space::new();
    {
      let mut wz1677 = s1676.write_zipper();
      {
        let mut rz1678 = q1641.read_zipper();
        for h1679 in (rz1678.child_mask()).iter() {
          rt.tick();
          rz1678.descend_to_byte(h1679);
          let hp1701 = [h1679];
          let p1702 = zp::cat_path(q1645, &hp1701);
          let p1703 = zp::cat_path(b"\x00\x00\x00\x15", &p1702);
          let mut s1699 = zp::Space::new();
          {
            let mut wz1700 = s1699.write_zipper();
            wz1700.descend_to(&p1703);
            wz1700.set_val(());
            wz1700.ascend((&p1703).len());
            wz1700.join_map_into(q1674.clone());
          }
          for h1680 in (rz1678.child_mask()).iter() {
            rt.tick();
            rz1678.descend_to_byte(h1680);
            let hp1694 = [h1680];
            for h1681 in (rz1678.child_mask()).iter() {
              rt.tick();
              rz1678.descend_to_byte(h1681);
              let hp1695 = [h1681];
              for h1682 in (rz1678.child_mask()).iter() {
                rt.tick();
                rz1678.descend_to_byte(h1682);
                let hp1696 = [h1682];
                for h1683 in (rz1678.child_mask()).iter() {
                  rt.tick();
                  rz1678.descend_to_byte(h1683);
                  for h1684 in (rz1678.child_mask()).iter() {
                    rt.tick();
                    rz1678.descend_to_byte(h1684);
                    let hp1688 = [h1684];
                    for h1685 in (rz1678.child_mask()).iter() {
                      rt.tick();
                      rz1678.descend_to_byte(h1685);
                      let hp1689 = [h1685];
                      for h1686 in (rz1678.child_mask()).iter() {
                        rt.tick();
                        rz1678.descend_to_byte(h1686);
                        let hp1690 = [h1686];
                        for h1687 in (rz1678.child_mask()).iter() {
                          rt.tick();
                          let hp1691 = [h1687];
                          let p1692 = [h1684, h1685, h1686, h1687];
                          let p1693 = [0x00, 0x00, 0x00, 0x17, h1684, h1685, h1686, h1687];
                          wz1677.descend_to(&p1693);
                          wz1677.set_val(());
                          wz1677.ascend(8);
                        }
                        rz1678.ascend_byte();
                      }
                      rz1678.ascend_byte();
                    }
                    rz1678.ascend_byte();
                  }
                  let hp1697 = [h1683];
                  if !(rz1678.child_mask()).is_empty_mask() {
                    let p1698 = [0x00, 0x00, 0x00, 0x16, h1680, h1681, h1682, h1683];
                    wz1677.descend_to(&p1698);
                    wz1677.set_val(());
                    wz1677.ascend(8);
                    wz1677.join_map_into(s1699.clone());
                  }
                  rz1678.ascend_byte();
                }
                rz1678.ascend_byte();
              }
              rz1678.ascend_byte();
            }
            rz1678.ascend_byte();
          }
          rz1678.ascend_byte();
        }
      }
    }
    s1676
}

fn f1617(rt: &mut zp::Rt, q1578: &zp::Space, q1616: &zp::Space) -> zp::Space {
    let mut s1618 = zp::Space::new();
    {
      let mut wz1619 = s1618.write_zipper();
      {
        let mut rz1620 = q1578.read_zipper();
        for h1621 in (rz1620.child_mask()).iter() {
          rt.tick();
          rz1620.descend_to_byte(h1621);
          let hp1669 = [h1621];
          for h1622 in (rz1620.child_mask()).iter() {
            rt.tick();
            rz1620.descend_to_byte(h1622);
            let hp1670 = [h1622];
            for h1623 in (rz1620.child_mask()).iter() {
              rt.tick();
              rz1620.descend_to_byte(h1623);
              let hp1671 = [h1623];
              for h1624 in (rz1620.child_mask()).iter() {
                rt.tick();
                rz1620.descend_to_byte(h1624);
                let hp1672 = [h1624];
                let p1673 = [0x00, 0x00, 0x00, 0x1f, h1621, h1622, h1623, h1624];
                let mut s1667 = zp::Space::new();
                {
                  let mut wz1668 = s1667.write_zipper();
                  wz1668.descend_to(&p1673);
                  wz1668.set_val(());
                  wz1668.ascend(8);
                  wz1668.join_map_into(q1616.clone());
                }
                for h1625 in (rz1620.child_mask()).iter() {
                  rt.tick();
                  rz1620.descend_to_byte(h1625);
                  let hp1662 = [h1625];
                  for h1626 in (rz1620.child_mask()).iter() {
                    rt.tick();
                    rz1620.descend_to_byte(h1626);
                    let hp1663 = [h1626];
                    for h1627 in (rz1620.child_mask()).iter() {
                      rt.tick();
                      rz1620.descend_to_byte(h1627);
                      let hp1664 = [h1627];
                      for h1628 in (rz1620.child_mask()).iter() {
                        rt.tick();
                        rz1620.descend_to_byte(h1628);
                        let hp1665 = [h1628];
                        let p1666 = [0x00, 0x00, 0x00, 0x12, h1625, h1626, h1627, h1628];
                        let mut s1660 = zp::Space::new();
                        {
                          let mut wz1661 = s1660.write_zipper();
                          wz1661.descend_to(&p1666);
                          wz1661.set_val(());
                          wz1661.ascend(8);
                          wz1661.join_map_into(s1667.clone());
                        }
                        for h1629 in (rz1620.child_mask()).iter() {
                          rt.tick();
                          rz1620.descend_to_byte(h1629);
                          let hp1655 = [h1629];
                          for h1630 in (rz1620.child_mask()).iter() {
                            rt.tick();
                            rz1620.descend_to_byte(h1630);
                            let hp1656 = [h1630];
                            for h1631 in (rz1620.child_mask()).iter() {
                              rt.tick();
                              rz1620.descend_to_byte(h1631);
                              let hp1657 = [h1631];
                              for h1632 in (rz1620.child_mask()).iter() {
                                rt.tick();
                                rz1620.descend_to_byte(h1632);
                                let hp1658 = [h1632];
                                let p1659 = [0x00, 0x00, 0x00, 0x13, h1629, h1630, h1631, h1632];
                                let mut s1653 = zp::Space::new();
                                {
                                  let mut wz1654 = s1653.write_zipper();
                                  wz1654.descend_to(&p1659);
                                  wz1654.set_val(());
                                  wz1654.ascend(8);
                                  wz1654.join_map_into(s1660.clone());
                                }
                                for h1633 in (rz1620.child_mask()).iter() {
                                  rt.tick();
                                  rz1620.descend_to_byte(h1633);
                                  let hp1648 = [h1633];
                                  for h1634 in (rz1620.child_mask()).iter() {
                                    rt.tick();
                                    rz1620.descend_to_byte(h1634);
                                    let hp1649 = [h1634];
                                    for h1635 in (rz1620.child_mask()).iter() {
                                      rt.tick();
                                      rz1620.descend_to_byte(h1635);
                                      let hp1650 = [h1635];
                                      for h1636 in (rz1620.child_mask()).iter() {
                                        rt.tick();
                                        rz1620.descend_to_byte(h1636);
                                        let hp1651 = [h1636];
                                        let p1652 = [0x00, 0x00, 0x00, 0x14, h1633, h1634, h1635, h1636];
                                        let mut s1646 = zp::Space::new();
                                        {
                                          let mut wz1647 = s1646.write_zipper();
                                          wz1647.descend_to(&p1652);
                                          wz1647.set_val(());
                                          wz1647.ascend(8);
                                          wz1647.join_map_into(s1653.clone());
                                        }
                                        for h1637 in (rz1620.child_mask()).iter() {
                                          rt.tick();
                                          rz1620.descend_to_byte(h1637);
                                          let hp1642 = [h1637];
                                          for h1638 in (rz1620.child_mask()).iter() {
                                            rt.tick();
                                            rz1620.descend_to_byte(h1638);
                                            let hp1643 = [h1638];
                                            for h1639 in (rz1620.child_mask()).iter() {
                                              rt.tick();
                                              rz1620.descend_to_byte(h1639);
                                              let s1640 = rz1620.make_map();
                                              let hp1644 = [h1639];
                                              let s1704 = f1675(rt, &s1640, &rz1620.path()[16..19], &s1646);
                                              wz1619.join_map_into(s1704);
                                              rz1620.ascend_byte();
                                            }
                                            rz1620.ascend_byte();
                                          }
                                          rz1620.ascend_byte();
                                        }
                                        rz1620.ascend_byte();
                                      }
                                      rz1620.ascend_byte();
                                    }
                                    rz1620.ascend_byte();
                                  }
                                  rz1620.ascend_byte();
                                }
                                rz1620.ascend_byte();
                              }
                              rz1620.ascend_byte();
                            }
                            rz1620.ascend_byte();
                          }
                          rz1620.ascend_byte();
                        }
                        rz1620.ascend_byte();
                      }
                      rz1620.ascend_byte();
                    }
                    rz1620.ascend_byte();
                  }
                  rz1620.ascend_byte();
                }
                rz1620.ascend_byte();
              }
              rz1620.ascend_byte();
            }
            rz1620.ascend_byte();
          }
          rz1620.ascend_byte();
        }
      }
    }
    s1618
}

fn f1554(rt: &mut zp::Rt, q1529: &zp::Space, q1531: &[u8], q1553: &zp::Space) -> zp::Space {
    let mut s1555 = zp::Space::new();
    {
      let mut wz1556 = s1555.write_zipper();
      {
        let mut rz1557 = q1529.read_zipper();
        for h1558 in (rz1557.child_mask()).iter() {
          rt.tick();
          rz1557.descend_to_byte(h1558);
          let hp1609 = [h1558];
          let p1610 = zp::cat_path(q1531, &hp1609);
          for h1559 in (rz1557.child_mask()).iter() {
            rt.tick();
            rz1557.descend_to_byte(h1559);
            let hp1611 = [h1559];
            let p1612 = zp::cat_path(&p1610, &hp1611);
            for h1560 in (rz1557.child_mask()).iter() {
              rt.tick();
              rz1557.descend_to_byte(h1560);
              let hp1613 = [h1560];
              let p1614 = zp::cat_path(&p1612, &hp1613);
              let p1615 = zp::cat_path(b"\x00\x00\x00\x19", &p1614);
              let mut s1607 = zp::Space::new();
              {
                let mut wz1608 = s1607.write_zipper();
                wz1608.descend_to(&p1615);
                wz1608.set_val(());
                wz1608.ascend((&p1615).len());
                wz1608.join_map_into(q1553.clone());
              }
              for h1561 in (rz1557.child_mask()).iter() {
                rt.tick();
                rz1557.descend_to_byte(h1561);
                let hp1602 = [h1561];
                for h1562 in (rz1557.child_mask()).iter() {
                  rt.tick();
                  rz1557.descend_to_byte(h1562);
                  let hp1603 = [h1562];
                  for h1563 in (rz1557.child_mask()).iter() {
                    rt.tick();
                    rz1557.descend_to_byte(h1563);
                    let hp1604 = [h1563];
                    for h1564 in (rz1557.child_mask()).iter() {
                      rt.tick();
                      rz1557.descend_to_byte(h1564);
                      let hp1605 = [h1564];
                      let p1606 = [0x00, 0x00, 0x00, 0x1a, h1561, h1562, h1563, h1564];
                      let mut s1600 = zp::Space::new();
                      {
                        let mut wz1601 = s1600.write_zipper();
                        wz1601.descend_to(&p1606);
                        wz1601.set_val(());
                        wz1601.ascend(8);
                        wz1601.join_map_into(s1607.clone());
                      }
                      for h1565 in (rz1557.child_mask()).iter() {
                        rt.tick();
                        rz1557.descend_to_byte(h1565);
                        let hp1595 = [h1565];
                        for h1566 in (rz1557.child_mask()).iter() {
                          rt.tick();
                          rz1557.descend_to_byte(h1566);
                          let hp1596 = [h1566];
                          for h1567 in (rz1557.child_mask()).iter() {
                            rt.tick();
                            rz1557.descend_to_byte(h1567);
                            let hp1597 = [h1567];
                            for h1568 in (rz1557.child_mask()).iter() {
                              rt.tick();
                              rz1557.descend_to_byte(h1568);
                              let hp1598 = [h1568];
                              let p1599 = [0x00, 0x00, 0x00, 0x1b, h1565, h1566, h1567, h1568];
                              let mut s1593 = zp::Space::new();
                              {
                                let mut wz1594 = s1593.write_zipper();
                                wz1594.descend_to(&p1599);
                                wz1594.set_val(());
                                wz1594.ascend(8);
                                wz1594.join_map_into(s1600.clone());
                              }
                              for h1569 in (rz1557.child_mask()).iter() {
                                rt.tick();
                                rz1557.descend_to_byte(h1569);
                                let hp1588 = [h1569];
                                for h1570 in (rz1557.child_mask()).iter() {
                                  rt.tick();
                                  rz1557.descend_to_byte(h1570);
                                  let hp1589 = [h1570];
                                  for h1571 in (rz1557.child_mask()).iter() {
                                    rt.tick();
                                    rz1557.descend_to_byte(h1571);
                                    let hp1590 = [h1571];
                                    for h1572 in (rz1557.child_mask()).iter() {
                                      rt.tick();
                                      rz1557.descend_to_byte(h1572);
                                      let hp1591 = [h1572];
                                      let p1592 = [0x00, 0x00, 0x00, 0x1d, h1569, h1570, h1571, h1572];
                                      let mut s1586 = zp::Space::new();
                                      {
                                        let mut wz1587 = s1586.write_zipper();
                                        wz1587.descend_to(&p1592);
                                        wz1587.set_val(());
                                        wz1587.ascend(8);
                                        wz1587.join_map_into(s1593.clone());
                                      }
                                      for h1573 in (rz1557.child_mask()).iter() {
                                        rt.tick();
                                        rz1557.descend_to_byte(h1573);
                                        let hp1581 = [h1573];
                                        for h1574 in (rz1557.child_mask()).iter() {
                                          rt.tick();
                                          rz1557.descend_to_byte(h1574);
                                          let hp1582 = [h1574];
                                          for h1575 in (rz1557.child_mask()).iter() {
                                            rt.tick();
                                            rz1557.descend_to_byte(h1575);
                                            let hp1583 = [h1575];
                                            for h1576 in (rz1557.child_mask()).iter() {
                                              rt.tick();
                                              rz1557.descend_to_byte(h1576);
                                              let s1577 = rz1557.make_map();
                                              let hp1584 = [h1576];
                                              let p1585 = [0x00, 0x00, 0x00, 0x1e, h1573, h1574, h1575, h1576];
                                              let mut s1579 = zp::Space::new();
                                              {
                                                let mut wz1580 = s1579.write_zipper();
                                                wz1580.descend_to(&p1585);
                                                wz1580.set_val(());
                                                wz1580.ascend(8);
                                                wz1580.join_map_into(s1586.clone());
                                              }
                                              let s1705 = f1617(rt, &s1577, &s1579);
                                              wz1556.join_map_into(s1705);
                                              rz1557.ascend_byte();
                                            }
                                            rz1557.ascend_byte();
                                          }
                                          rz1557.ascend_byte();
                                        }
                                        rz1557.ascend_byte();
                                      }
                                      rz1557.ascend_byte();
                                    }
                                    rz1557.ascend_byte();
                                  }
                                  rz1557.ascend_byte();
                                }
                                rz1557.ascend_byte();
                              }
                              rz1557.ascend_byte();
                            }
                            rz1557.ascend_byte();
                          }
                          rz1557.ascend_byte();
                        }
                        rz1557.ascend_byte();
                      }
                      rz1557.ascend_byte();
                    }
                    rz1557.ascend_byte();
                  }
                  rz1557.ascend_byte();
                }
                rz1557.ascend_byte();
              }
              rz1557.ascend_byte();
            }
            rz1557.ascend_byte();
          }
          rz1557.ascend_byte();
        }
      }
    }
    s1555
}

fn f1871(rt: &mut zp::Rt, q1837: &zp::Space, q1841: &[u8], q1870: &zp::Space) -> zp::Space {
    let mut s1872 = zp::Space::new();
    {
      let mut wz1873 = s1872.write_zipper();
      {
        let mut rz1874 = q1837.read_zipper();
        for h1875 in (rz1874.child_mask()).iter() {
          rt.tick();
          rz1874.descend_to_byte(h1875);
          let hp1897 = [h1875];
          let p1898 = zp::cat_path(q1841, &hp1897);
          let p1899 = zp::cat_path(b"\x00\x00\x00\x15", &p1898);
          let mut s1895 = zp::Space::new();
          {
            let mut wz1896 = s1895.write_zipper();
            wz1896.descend_to(&p1899);
            wz1896.set_val(());
            wz1896.ascend((&p1899).len());
            wz1896.join_map_into(q1870.clone());
          }
          for h1876 in (rz1874.child_mask()).iter() {
            rt.tick();
            rz1874.descend_to_byte(h1876);
            let hp1890 = [h1876];
            for h1877 in (rz1874.child_mask()).iter() {
              rt.tick();
              rz1874.descend_to_byte(h1877);
              let hp1891 = [h1877];
              for h1878 in (rz1874.child_mask()).iter() {
                rt.tick();
                rz1874.descend_to_byte(h1878);
                let hp1892 = [h1878];
                for h1879 in (rz1874.child_mask()).iter() {
                  rt.tick();
                  rz1874.descend_to_byte(h1879);
                  for h1880 in (rz1874.child_mask()).iter() {
                    rt.tick();
                    rz1874.descend_to_byte(h1880);
                    let hp1884 = [h1880];
                    for h1881 in (rz1874.child_mask()).iter() {
                      rt.tick();
                      rz1874.descend_to_byte(h1881);
                      let hp1885 = [h1881];
                      for h1882 in (rz1874.child_mask()).iter() {
                        rt.tick();
                        rz1874.descend_to_byte(h1882);
                        let hp1886 = [h1882];
                        for h1883 in (rz1874.child_mask()).iter() {
                          rt.tick();
                          let hp1887 = [h1883];
                          let p1888 = [h1880, h1881, h1882, h1883];
                          let p1889 = [0x00, 0x00, 0x00, 0x17, h1880, h1881, h1882, h1883];
                          wz1873.descend_to(&p1889);
                          wz1873.set_val(());
                          wz1873.ascend(8);
                        }
                        rz1874.ascend_byte();
                      }
                      rz1874.ascend_byte();
                    }
                    rz1874.ascend_byte();
                  }
                  let hp1893 = [h1879];
                  if !(rz1874.child_mask()).is_empty_mask() {
                    let p1894 = [0x00, 0x00, 0x00, 0x16, h1876, h1877, h1878, h1879];
                    wz1873.descend_to(&p1894);
                    wz1873.set_val(());
                    wz1873.ascend(8);
                    wz1873.join_map_into(s1895.clone());
                  }
                  rz1874.ascend_byte();
                }
                rz1874.ascend_byte();
              }
              rz1874.ascend_byte();
            }
            rz1874.ascend_byte();
          }
          rz1874.ascend_byte();
        }
      }
    }
    s1872
}

fn f1813(rt: &mut zp::Rt, q1774: &zp::Space, q1812: &zp::Space) -> zp::Space {
    let mut s1814 = zp::Space::new();
    {
      let mut wz1815 = s1814.write_zipper();
      {
        let mut rz1816 = q1774.read_zipper();
        for h1817 in (rz1816.child_mask()).iter() {
          rt.tick();
          rz1816.descend_to_byte(h1817);
          let hp1865 = [h1817];
          for h1818 in (rz1816.child_mask()).iter() {
            rt.tick();
            rz1816.descend_to_byte(h1818);
            let hp1866 = [h1818];
            for h1819 in (rz1816.child_mask()).iter() {
              rt.tick();
              rz1816.descend_to_byte(h1819);
              let hp1867 = [h1819];
              for h1820 in (rz1816.child_mask()).iter() {
                rt.tick();
                rz1816.descend_to_byte(h1820);
                let hp1868 = [h1820];
                let p1869 = [0x00, 0x00, 0x00, 0x1f, h1817, h1818, h1819, h1820];
                let mut s1863 = zp::Space::new();
                {
                  let mut wz1864 = s1863.write_zipper();
                  wz1864.descend_to(&p1869);
                  wz1864.set_val(());
                  wz1864.ascend(8);
                  wz1864.join_map_into(q1812.clone());
                }
                for h1821 in (rz1816.child_mask()).iter() {
                  rt.tick();
                  rz1816.descend_to_byte(h1821);
                  let hp1858 = [h1821];
                  for h1822 in (rz1816.child_mask()).iter() {
                    rt.tick();
                    rz1816.descend_to_byte(h1822);
                    let hp1859 = [h1822];
                    for h1823 in (rz1816.child_mask()).iter() {
                      rt.tick();
                      rz1816.descend_to_byte(h1823);
                      let hp1860 = [h1823];
                      for h1824 in (rz1816.child_mask()).iter() {
                        rt.tick();
                        rz1816.descend_to_byte(h1824);
                        let hp1861 = [h1824];
                        let p1862 = [0x00, 0x00, 0x00, 0x12, h1821, h1822, h1823, h1824];
                        let mut s1856 = zp::Space::new();
                        {
                          let mut wz1857 = s1856.write_zipper();
                          wz1857.descend_to(&p1862);
                          wz1857.set_val(());
                          wz1857.ascend(8);
                          wz1857.join_map_into(s1863.clone());
                        }
                        for h1825 in (rz1816.child_mask()).iter() {
                          rt.tick();
                          rz1816.descend_to_byte(h1825);
                          let hp1851 = [h1825];
                          for h1826 in (rz1816.child_mask()).iter() {
                            rt.tick();
                            rz1816.descend_to_byte(h1826);
                            let hp1852 = [h1826];
                            for h1827 in (rz1816.child_mask()).iter() {
                              rt.tick();
                              rz1816.descend_to_byte(h1827);
                              let hp1853 = [h1827];
                              for h1828 in (rz1816.child_mask()).iter() {
                                rt.tick();
                                rz1816.descend_to_byte(h1828);
                                let hp1854 = [h1828];
                                let p1855 = [0x00, 0x00, 0x00, 0x13, h1825, h1826, h1827, h1828];
                                let mut s1849 = zp::Space::new();
                                {
                                  let mut wz1850 = s1849.write_zipper();
                                  wz1850.descend_to(&p1855);
                                  wz1850.set_val(());
                                  wz1850.ascend(8);
                                  wz1850.join_map_into(s1856.clone());
                                }
                                for h1829 in (rz1816.child_mask()).iter() {
                                  rt.tick();
                                  rz1816.descend_to_byte(h1829);
                                  let hp1844 = [h1829];
                                  for h1830 in (rz1816.child_mask()).iter() {
                                    rt.tick();
                                    rz1816.descend_to_byte(h1830);
                                    let hp1845 = [h1830];
                                    for h1831 in (rz1816.child_mask()).iter() {
                                      rt.tick();
                                      rz1816.descend_to_byte(h1831);
                                      let hp1846 = [h1831];
                                      for h1832 in (rz1816.child_mask()).iter() {
                                        rt.tick();
                                        rz1816.descend_to_byte(h1832);
                                        let hp1847 = [h1832];
                                        let p1848 = [0x00, 0x00, 0x00, 0x14, h1829, h1830, h1831, h1832];
                                        let mut s1842 = zp::Space::new();
                                        {
                                          let mut wz1843 = s1842.write_zipper();
                                          wz1843.descend_to(&p1848);
                                          wz1843.set_val(());
                                          wz1843.ascend(8);
                                          wz1843.join_map_into(s1849.clone());
                                        }
                                        for h1833 in (rz1816.child_mask()).iter() {
                                          rt.tick();
                                          rz1816.descend_to_byte(h1833);
                                          let hp1838 = [h1833];
                                          for h1834 in (rz1816.child_mask()).iter() {
                                            rt.tick();
                                            rz1816.descend_to_byte(h1834);
                                            let hp1839 = [h1834];
                                            for h1835 in (rz1816.child_mask()).iter() {
                                              rt.tick();
                                              rz1816.descend_to_byte(h1835);
                                              let s1836 = rz1816.make_map();
                                              let hp1840 = [h1835];
                                              let s1900 = f1871(rt, &s1836, &rz1816.path()[16..19], &s1842);
                                              wz1815.join_map_into(s1900);
                                              rz1816.ascend_byte();
                                            }
                                            rz1816.ascend_byte();
                                          }
                                          rz1816.ascend_byte();
                                        }
                                        rz1816.ascend_byte();
                                      }
                                      rz1816.ascend_byte();
                                    }
                                    rz1816.ascend_byte();
                                  }
                                  rz1816.ascend_byte();
                                }
                                rz1816.ascend_byte();
                              }
                              rz1816.ascend_byte();
                            }
                            rz1816.ascend_byte();
                          }
                          rz1816.ascend_byte();
                        }
                        rz1816.ascend_byte();
                      }
                      rz1816.ascend_byte();
                    }
                    rz1816.ascend_byte();
                  }
                  rz1816.ascend_byte();
                }
                rz1816.ascend_byte();
              }
              rz1816.ascend_byte();
            }
            rz1816.ascend_byte();
          }
          rz1816.ascend_byte();
        }
      }
    }
    s1814
}

fn f1750(rt: &mut zp::Rt, q1725: &zp::Space, q1727: &[u8], q1749: &zp::Space) -> zp::Space {
    let mut s1751 = zp::Space::new();
    {
      let mut wz1752 = s1751.write_zipper();
      {
        let mut rz1753 = q1725.read_zipper();
        for h1754 in (rz1753.child_mask()).iter() {
          rt.tick();
          rz1753.descend_to_byte(h1754);
          let hp1805 = [h1754];
          let p1806 = zp::cat_path(q1727, &hp1805);
          for h1755 in (rz1753.child_mask()).iter() {
            rt.tick();
            rz1753.descend_to_byte(h1755);
            let hp1807 = [h1755];
            let p1808 = zp::cat_path(&p1806, &hp1807);
            for h1756 in (rz1753.child_mask()).iter() {
              rt.tick();
              rz1753.descend_to_byte(h1756);
              let hp1809 = [h1756];
              let p1810 = zp::cat_path(&p1808, &hp1809);
              let p1811 = zp::cat_path(b"\x00\x00\x00\x19", &p1810);
              let mut s1803 = zp::Space::new();
              {
                let mut wz1804 = s1803.write_zipper();
                wz1804.descend_to(&p1811);
                wz1804.set_val(());
                wz1804.ascend((&p1811).len());
                wz1804.join_map_into(q1749.clone());
              }
              for h1757 in (rz1753.child_mask()).iter() {
                rt.tick();
                rz1753.descend_to_byte(h1757);
                let hp1798 = [h1757];
                for h1758 in (rz1753.child_mask()).iter() {
                  rt.tick();
                  rz1753.descend_to_byte(h1758);
                  let hp1799 = [h1758];
                  for h1759 in (rz1753.child_mask()).iter() {
                    rt.tick();
                    rz1753.descend_to_byte(h1759);
                    let hp1800 = [h1759];
                    for h1760 in (rz1753.child_mask()).iter() {
                      rt.tick();
                      rz1753.descend_to_byte(h1760);
                      let hp1801 = [h1760];
                      let p1802 = [0x00, 0x00, 0x00, 0x1a, h1757, h1758, h1759, h1760];
                      let mut s1796 = zp::Space::new();
                      {
                        let mut wz1797 = s1796.write_zipper();
                        wz1797.descend_to(&p1802);
                        wz1797.set_val(());
                        wz1797.ascend(8);
                        wz1797.join_map_into(s1803.clone());
                      }
                      for h1761 in (rz1753.child_mask()).iter() {
                        rt.tick();
                        rz1753.descend_to_byte(h1761);
                        let hp1791 = [h1761];
                        for h1762 in (rz1753.child_mask()).iter() {
                          rt.tick();
                          rz1753.descend_to_byte(h1762);
                          let hp1792 = [h1762];
                          for h1763 in (rz1753.child_mask()).iter() {
                            rt.tick();
                            rz1753.descend_to_byte(h1763);
                            let hp1793 = [h1763];
                            for h1764 in (rz1753.child_mask()).iter() {
                              rt.tick();
                              rz1753.descend_to_byte(h1764);
                              let hp1794 = [h1764];
                              let p1795 = [0x00, 0x00, 0x00, 0x1b, h1761, h1762, h1763, h1764];
                              let mut s1789 = zp::Space::new();
                              {
                                let mut wz1790 = s1789.write_zipper();
                                wz1790.descend_to(&p1795);
                                wz1790.set_val(());
                                wz1790.ascend(8);
                                wz1790.join_map_into(s1796.clone());
                              }
                              for h1765 in (rz1753.child_mask()).iter() {
                                rt.tick();
                                rz1753.descend_to_byte(h1765);
                                let hp1784 = [h1765];
                                for h1766 in (rz1753.child_mask()).iter() {
                                  rt.tick();
                                  rz1753.descend_to_byte(h1766);
                                  let hp1785 = [h1766];
                                  for h1767 in (rz1753.child_mask()).iter() {
                                    rt.tick();
                                    rz1753.descend_to_byte(h1767);
                                    let hp1786 = [h1767];
                                    for h1768 in (rz1753.child_mask()).iter() {
                                      rt.tick();
                                      rz1753.descend_to_byte(h1768);
                                      let hp1787 = [h1768];
                                      let p1788 = [0x00, 0x00, 0x00, 0x1c, h1765, h1766, h1767, h1768];
                                      let mut s1782 = zp::Space::new();
                                      {
                                        let mut wz1783 = s1782.write_zipper();
                                        wz1783.descend_to(&p1788);
                                        wz1783.set_val(());
                                        wz1783.ascend(8);
                                        wz1783.join_map_into(s1789.clone());
                                      }
                                      for h1769 in (rz1753.child_mask()).iter() {
                                        rt.tick();
                                        rz1753.descend_to_byte(h1769);
                                        let hp1777 = [h1769];
                                        for h1770 in (rz1753.child_mask()).iter() {
                                          rt.tick();
                                          rz1753.descend_to_byte(h1770);
                                          let hp1778 = [h1770];
                                          for h1771 in (rz1753.child_mask()).iter() {
                                            rt.tick();
                                            rz1753.descend_to_byte(h1771);
                                            let hp1779 = [h1771];
                                            for h1772 in (rz1753.child_mask()).iter() {
                                              rt.tick();
                                              rz1753.descend_to_byte(h1772);
                                              let s1773 = rz1753.make_map();
                                              let hp1780 = [h1772];
                                              let p1781 = [0x00, 0x00, 0x00, 0x1e, h1769, h1770, h1771, h1772];
                                              let mut s1775 = zp::Space::new();
                                              {
                                                let mut wz1776 = s1775.write_zipper();
                                                wz1776.descend_to(&p1781);
                                                wz1776.set_val(());
                                                wz1776.ascend(8);
                                                wz1776.join_map_into(s1782.clone());
                                              }
                                              let s1901 = f1813(rt, &s1773, &s1775);
                                              wz1752.join_map_into(s1901);
                                              rz1753.ascend_byte();
                                            }
                                            rz1753.ascend_byte();
                                          }
                                          rz1753.ascend_byte();
                                        }
                                        rz1753.ascend_byte();
                                      }
                                      rz1753.ascend_byte();
                                    }
                                    rz1753.ascend_byte();
                                  }
                                  rz1753.ascend_byte();
                                }
                                rz1753.ascend_byte();
                              }
                              rz1753.ascend_byte();
                            }
                            rz1753.ascend_byte();
                          }
                          rz1753.ascend_byte();
                        }
                        rz1753.ascend_byte();
                      }
                      rz1753.ascend_byte();
                    }
                    rz1753.ascend_byte();
                  }
                  rz1753.ascend_byte();
                }
                rz1753.ascend_byte();
              }
              rz1753.ascend_byte();
            }
            rz1753.ascend_byte();
          }
          rz1753.ascend_byte();
        }
      }
    }
    s1751
}

fn f2067(rt: &mut zp::Rt, q2033: &zp::Space, q2037: &[u8], q2066: &zp::Space) -> zp::Space {
    let mut s2068 = zp::Space::new();
    {
      let mut wz2069 = s2068.write_zipper();
      {
        let mut rz2070 = q2033.read_zipper();
        for h2071 in (rz2070.child_mask()).iter() {
          rt.tick();
          rz2070.descend_to_byte(h2071);
          let hp2093 = [h2071];
          let p2094 = zp::cat_path(q2037, &hp2093);
          let p2095 = zp::cat_path(b"\x00\x00\x00\x15", &p2094);
          let mut s2091 = zp::Space::new();
          {
            let mut wz2092 = s2091.write_zipper();
            wz2092.descend_to(&p2095);
            wz2092.set_val(());
            wz2092.ascend((&p2095).len());
            wz2092.join_map_into(q2066.clone());
          }
          for h2072 in (rz2070.child_mask()).iter() {
            rt.tick();
            rz2070.descend_to_byte(h2072);
            let hp2086 = [h2072];
            for h2073 in (rz2070.child_mask()).iter() {
              rt.tick();
              rz2070.descend_to_byte(h2073);
              let hp2087 = [h2073];
              for h2074 in (rz2070.child_mask()).iter() {
                rt.tick();
                rz2070.descend_to_byte(h2074);
                let hp2088 = [h2074];
                for h2075 in (rz2070.child_mask()).iter() {
                  rt.tick();
                  rz2070.descend_to_byte(h2075);
                  for h2076 in (rz2070.child_mask()).iter() {
                    rt.tick();
                    rz2070.descend_to_byte(h2076);
                    let hp2080 = [h2076];
                    for h2077 in (rz2070.child_mask()).iter() {
                      rt.tick();
                      rz2070.descend_to_byte(h2077);
                      let hp2081 = [h2077];
                      for h2078 in (rz2070.child_mask()).iter() {
                        rt.tick();
                        rz2070.descend_to_byte(h2078);
                        let hp2082 = [h2078];
                        for h2079 in (rz2070.child_mask()).iter() {
                          rt.tick();
                          let hp2083 = [h2079];
                          let p2084 = [h2076, h2077, h2078, h2079];
                          let p2085 = [0x00, 0x00, 0x00, 0x17, h2076, h2077, h2078, h2079];
                          wz2069.descend_to(&p2085);
                          wz2069.set_val(());
                          wz2069.ascend(8);
                        }
                        rz2070.ascend_byte();
                      }
                      rz2070.ascend_byte();
                    }
                    rz2070.ascend_byte();
                  }
                  let hp2089 = [h2075];
                  if !(rz2070.child_mask()).is_empty_mask() {
                    let p2090 = [0x00, 0x00, 0x00, 0x16, h2072, h2073, h2074, h2075];
                    wz2069.descend_to(&p2090);
                    wz2069.set_val(());
                    wz2069.ascend(8);
                    wz2069.join_map_into(s2091.clone());
                  }
                  rz2070.ascend_byte();
                }
                rz2070.ascend_byte();
              }
              rz2070.ascend_byte();
            }
            rz2070.ascend_byte();
          }
          rz2070.ascend_byte();
        }
      }
    }
    s2068
}

fn f2009(rt: &mut zp::Rt, q1970: &zp::Space, q2008: &zp::Space) -> zp::Space {
    let mut s2010 = zp::Space::new();
    {
      let mut wz2011 = s2010.write_zipper();
      {
        let mut rz2012 = q1970.read_zipper();
        for h2013 in (rz2012.child_mask()).iter() {
          rt.tick();
          rz2012.descend_to_byte(h2013);
          let hp2061 = [h2013];
          for h2014 in (rz2012.child_mask()).iter() {
            rt.tick();
            rz2012.descend_to_byte(h2014);
            let hp2062 = [h2014];
            for h2015 in (rz2012.child_mask()).iter() {
              rt.tick();
              rz2012.descend_to_byte(h2015);
              let hp2063 = [h2015];
              for h2016 in (rz2012.child_mask()).iter() {
                rt.tick();
                rz2012.descend_to_byte(h2016);
                let hp2064 = [h2016];
                let p2065 = [0x00, 0x00, 0x00, 0x1f, h2013, h2014, h2015, h2016];
                let mut s2059 = zp::Space::new();
                {
                  let mut wz2060 = s2059.write_zipper();
                  wz2060.descend_to(&p2065);
                  wz2060.set_val(());
                  wz2060.ascend(8);
                  wz2060.join_map_into(q2008.clone());
                }
                for h2017 in (rz2012.child_mask()).iter() {
                  rt.tick();
                  rz2012.descend_to_byte(h2017);
                  let hp2054 = [h2017];
                  for h2018 in (rz2012.child_mask()).iter() {
                    rt.tick();
                    rz2012.descend_to_byte(h2018);
                    let hp2055 = [h2018];
                    for h2019 in (rz2012.child_mask()).iter() {
                      rt.tick();
                      rz2012.descend_to_byte(h2019);
                      let hp2056 = [h2019];
                      for h2020 in (rz2012.child_mask()).iter() {
                        rt.tick();
                        rz2012.descend_to_byte(h2020);
                        let hp2057 = [h2020];
                        let p2058 = [0x00, 0x00, 0x00, 0x12, h2017, h2018, h2019, h2020];
                        let mut s2052 = zp::Space::new();
                        {
                          let mut wz2053 = s2052.write_zipper();
                          wz2053.descend_to(&p2058);
                          wz2053.set_val(());
                          wz2053.ascend(8);
                          wz2053.join_map_into(s2059.clone());
                        }
                        for h2021 in (rz2012.child_mask()).iter() {
                          rt.tick();
                          rz2012.descend_to_byte(h2021);
                          let hp2047 = [h2021];
                          for h2022 in (rz2012.child_mask()).iter() {
                            rt.tick();
                            rz2012.descend_to_byte(h2022);
                            let hp2048 = [h2022];
                            for h2023 in (rz2012.child_mask()).iter() {
                              rt.tick();
                              rz2012.descend_to_byte(h2023);
                              let hp2049 = [h2023];
                              for h2024 in (rz2012.child_mask()).iter() {
                                rt.tick();
                                rz2012.descend_to_byte(h2024);
                                let hp2050 = [h2024];
                                let p2051 = [0x00, 0x00, 0x00, 0x13, h2021, h2022, h2023, h2024];
                                let mut s2045 = zp::Space::new();
                                {
                                  let mut wz2046 = s2045.write_zipper();
                                  wz2046.descend_to(&p2051);
                                  wz2046.set_val(());
                                  wz2046.ascend(8);
                                  wz2046.join_map_into(s2052.clone());
                                }
                                for h2025 in (rz2012.child_mask()).iter() {
                                  rt.tick();
                                  rz2012.descend_to_byte(h2025);
                                  let hp2040 = [h2025];
                                  for h2026 in (rz2012.child_mask()).iter() {
                                    rt.tick();
                                    rz2012.descend_to_byte(h2026);
                                    let hp2041 = [h2026];
                                    for h2027 in (rz2012.child_mask()).iter() {
                                      rt.tick();
                                      rz2012.descend_to_byte(h2027);
                                      let hp2042 = [h2027];
                                      for h2028 in (rz2012.child_mask()).iter() {
                                        rt.tick();
                                        rz2012.descend_to_byte(h2028);
                                        let hp2043 = [h2028];
                                        let p2044 = [0x00, 0x00, 0x00, 0x14, h2025, h2026, h2027, h2028];
                                        let mut s2038 = zp::Space::new();
                                        {
                                          let mut wz2039 = s2038.write_zipper();
                                          wz2039.descend_to(&p2044);
                                          wz2039.set_val(());
                                          wz2039.ascend(8);
                                          wz2039.join_map_into(s2045.clone());
                                        }
                                        for h2029 in (rz2012.child_mask()).iter() {
                                          rt.tick();
                                          rz2012.descend_to_byte(h2029);
                                          let hp2034 = [h2029];
                                          for h2030 in (rz2012.child_mask()).iter() {
                                            rt.tick();
                                            rz2012.descend_to_byte(h2030);
                                            let hp2035 = [h2030];
                                            for h2031 in (rz2012.child_mask()).iter() {
                                              rt.tick();
                                              rz2012.descend_to_byte(h2031);
                                              let s2032 = rz2012.make_map();
                                              let hp2036 = [h2031];
                                              let s2096 = f2067(rt, &s2032, &rz2012.path()[16..19], &s2038);
                                              wz2011.join_map_into(s2096);
                                              rz2012.ascend_byte();
                                            }
                                            rz2012.ascend_byte();
                                          }
                                          rz2012.ascend_byte();
                                        }
                                        rz2012.ascend_byte();
                                      }
                                      rz2012.ascend_byte();
                                    }
                                    rz2012.ascend_byte();
                                  }
                                  rz2012.ascend_byte();
                                }
                                rz2012.ascend_byte();
                              }
                              rz2012.ascend_byte();
                            }
                            rz2012.ascend_byte();
                          }
                          rz2012.ascend_byte();
                        }
                        rz2012.ascend_byte();
                      }
                      rz2012.ascend_byte();
                    }
                    rz2012.ascend_byte();
                  }
                  rz2012.ascend_byte();
                }
                rz2012.ascend_byte();
              }
              rz2012.ascend_byte();
            }
            rz2012.ascend_byte();
          }
          rz2012.ascend_byte();
        }
      }
    }
    s2010
}

fn f1946(rt: &mut zp::Rt, q1921: &zp::Space, q1923: &[u8], q1945: &zp::Space) -> zp::Space {
    let mut s1947 = zp::Space::new();
    {
      let mut wz1948 = s1947.write_zipper();
      {
        let mut rz1949 = q1921.read_zipper();
        for h1950 in (rz1949.child_mask()).iter() {
          rt.tick();
          rz1949.descend_to_byte(h1950);
          let hp2001 = [h1950];
          let p2002 = zp::cat_path(q1923, &hp2001);
          for h1951 in (rz1949.child_mask()).iter() {
            rt.tick();
            rz1949.descend_to_byte(h1951);
            let hp2003 = [h1951];
            let p2004 = zp::cat_path(&p2002, &hp2003);
            for h1952 in (rz1949.child_mask()).iter() {
              rt.tick();
              rz1949.descend_to_byte(h1952);
              let hp2005 = [h1952];
              let p2006 = zp::cat_path(&p2004, &hp2005);
              let p2007 = zp::cat_path(b"\x00\x00\x00\x19", &p2006);
              let mut s1999 = zp::Space::new();
              {
                let mut wz2000 = s1999.write_zipper();
                wz2000.descend_to(&p2007);
                wz2000.set_val(());
                wz2000.ascend((&p2007).len());
                wz2000.join_map_into(q1945.clone());
              }
              for h1953 in (rz1949.child_mask()).iter() {
                rt.tick();
                rz1949.descend_to_byte(h1953);
                let hp1994 = [h1953];
                for h1954 in (rz1949.child_mask()).iter() {
                  rt.tick();
                  rz1949.descend_to_byte(h1954);
                  let hp1995 = [h1954];
                  for h1955 in (rz1949.child_mask()).iter() {
                    rt.tick();
                    rz1949.descend_to_byte(h1955);
                    let hp1996 = [h1955];
                    for h1956 in (rz1949.child_mask()).iter() {
                      rt.tick();
                      rz1949.descend_to_byte(h1956);
                      let hp1997 = [h1956];
                      let p1998 = [0x00, 0x00, 0x00, 0x1a, h1953, h1954, h1955, h1956];
                      let mut s1992 = zp::Space::new();
                      {
                        let mut wz1993 = s1992.write_zipper();
                        wz1993.descend_to(&p1998);
                        wz1993.set_val(());
                        wz1993.ascend(8);
                        wz1993.join_map_into(s1999.clone());
                      }
                      for h1957 in (rz1949.child_mask()).iter() {
                        rt.tick();
                        rz1949.descend_to_byte(h1957);
                        let hp1987 = [h1957];
                        for h1958 in (rz1949.child_mask()).iter() {
                          rt.tick();
                          rz1949.descend_to_byte(h1958);
                          let hp1988 = [h1958];
                          for h1959 in (rz1949.child_mask()).iter() {
                            rt.tick();
                            rz1949.descend_to_byte(h1959);
                            let hp1989 = [h1959];
                            for h1960 in (rz1949.child_mask()).iter() {
                              rt.tick();
                              rz1949.descend_to_byte(h1960);
                              let hp1990 = [h1960];
                              let p1991 = [0x00, 0x00, 0x00, 0x1b, h1957, h1958, h1959, h1960];
                              let mut s1985 = zp::Space::new();
                              {
                                let mut wz1986 = s1985.write_zipper();
                                wz1986.descend_to(&p1991);
                                wz1986.set_val(());
                                wz1986.ascend(8);
                                wz1986.join_map_into(s1992.clone());
                              }
                              for h1961 in (rz1949.child_mask()).iter() {
                                rt.tick();
                                rz1949.descend_to_byte(h1961);
                                let hp1980 = [h1961];
                                for h1962 in (rz1949.child_mask()).iter() {
                                  rt.tick();
                                  rz1949.descend_to_byte(h1962);
                                  let hp1981 = [h1962];
                                  for h1963 in (rz1949.child_mask()).iter() {
                                    rt.tick();
                                    rz1949.descend_to_byte(h1963);
                                    let hp1982 = [h1963];
                                    for h1964 in (rz1949.child_mask()).iter() {
                                      rt.tick();
                                      rz1949.descend_to_byte(h1964);
                                      let hp1983 = [h1964];
                                      let p1984 = [0x00, 0x00, 0x00, 0x1c, h1961, h1962, h1963, h1964];
                                      let mut s1978 = zp::Space::new();
                                      {
                                        let mut wz1979 = s1978.write_zipper();
                                        wz1979.descend_to(&p1984);
                                        wz1979.set_val(());
                                        wz1979.ascend(8);
                                        wz1979.join_map_into(s1985.clone());
                                      }
                                      for h1965 in (rz1949.child_mask()).iter() {
                                        rt.tick();
                                        rz1949.descend_to_byte(h1965);
                                        let hp1973 = [h1965];
                                        for h1966 in (rz1949.child_mask()).iter() {
                                          rt.tick();
                                          rz1949.descend_to_byte(h1966);
                                          let hp1974 = [h1966];
                                          for h1967 in (rz1949.child_mask()).iter() {
                                            rt.tick();
                                            rz1949.descend_to_byte(h1967);
                                            let hp1975 = [h1967];
                                            for h1968 in (rz1949.child_mask()).iter() {
                                              rt.tick();
                                              rz1949.descend_to_byte(h1968);
                                              let s1969 = rz1949.make_map();
                                              let hp1976 = [h1968];
                                              let p1977 = [0x00, 0x00, 0x00, 0x1d, h1965, h1966, h1967, h1968];
                                              let mut s1971 = zp::Space::new();
                                              {
                                                let mut wz1972 = s1971.write_zipper();
                                                wz1972.descend_to(&p1977);
                                                wz1972.set_val(());
                                                wz1972.ascend(8);
                                                wz1972.join_map_into(s1978.clone());
                                              }
                                              let s2097 = f2009(rt, &s1969, &s1971);
                                              wz1948.join_map_into(s2097);
                                              rz1949.ascend_byte();
                                            }
                                            rz1949.ascend_byte();
                                          }
                                          rz1949.ascend_byte();
                                        }
                                        rz1949.ascend_byte();
                                      }
                                      rz1949.ascend_byte();
                                    }
                                    rz1949.ascend_byte();
                                  }
                                  rz1949.ascend_byte();
                                }
                                rz1949.ascend_byte();
                              }
                              rz1949.ascend_byte();
                            }
                            rz1949.ascend_byte();
                          }
                          rz1949.ascend_byte();
                        }
                        rz1949.ascend_byte();
                      }
                      rz1949.ascend_byte();
                    }
                    rz1949.ascend_byte();
                  }
                  rz1949.ascend_byte();
                }
                rz1949.ascend_byte();
              }
              rz1949.ascend_byte();
            }
            rz1949.ascend_byte();
          }
          rz1949.ascend_byte();
        }
      }
    }
    s1947
}

fn f2263(rt: &mut zp::Rt, q2229: &zp::Space, q2233: &[u8], q2262: &zp::Space) -> zp::Space {
    let mut s2264 = zp::Space::new();
    {
      let mut wz2265 = s2264.write_zipper();
      {
        let mut rz2266 = q2229.read_zipper();
        for h2267 in (rz2266.child_mask()).iter() {
          rt.tick();
          rz2266.descend_to_byte(h2267);
          let hp2289 = [h2267];
          let p2290 = zp::cat_path(q2233, &hp2289);
          let p2291 = zp::cat_path(b"\x00\x00\x00\x15", &p2290);
          let mut s2287 = zp::Space::new();
          {
            let mut wz2288 = s2287.write_zipper();
            wz2288.descend_to(&p2291);
            wz2288.set_val(());
            wz2288.ascend((&p2291).len());
            wz2288.join_map_into(q2262.clone());
          }
          for h2268 in (rz2266.child_mask()).iter() {
            rt.tick();
            rz2266.descend_to_byte(h2268);
            let hp2282 = [h2268];
            for h2269 in (rz2266.child_mask()).iter() {
              rt.tick();
              rz2266.descend_to_byte(h2269);
              let hp2283 = [h2269];
              for h2270 in (rz2266.child_mask()).iter() {
                rt.tick();
                rz2266.descend_to_byte(h2270);
                let hp2284 = [h2270];
                for h2271 in (rz2266.child_mask()).iter() {
                  rt.tick();
                  rz2266.descend_to_byte(h2271);
                  for h2272 in (rz2266.child_mask()).iter() {
                    rt.tick();
                    rz2266.descend_to_byte(h2272);
                    let hp2276 = [h2272];
                    for h2273 in (rz2266.child_mask()).iter() {
                      rt.tick();
                      rz2266.descend_to_byte(h2273);
                      let hp2277 = [h2273];
                      for h2274 in (rz2266.child_mask()).iter() {
                        rt.tick();
                        rz2266.descend_to_byte(h2274);
                        let hp2278 = [h2274];
                        for h2275 in (rz2266.child_mask()).iter() {
                          rt.tick();
                          let hp2279 = [h2275];
                          let p2280 = [h2272, h2273, h2274, h2275];
                          let p2281 = [0x00, 0x00, 0x00, 0x17, h2272, h2273, h2274, h2275];
                          wz2265.descend_to(&p2281);
                          wz2265.set_val(());
                          wz2265.ascend(8);
                        }
                        rz2266.ascend_byte();
                      }
                      rz2266.ascend_byte();
                    }
                    rz2266.ascend_byte();
                  }
                  let hp2285 = [h2271];
                  if !(rz2266.child_mask()).is_empty_mask() {
                    let p2286 = [0x00, 0x00, 0x00, 0x16, h2268, h2269, h2270, h2271];
                    wz2265.descend_to(&p2286);
                    wz2265.set_val(());
                    wz2265.ascend(8);
                    wz2265.join_map_into(s2287.clone());
                  }
                  rz2266.ascend_byte();
                }
                rz2266.ascend_byte();
              }
              rz2266.ascend_byte();
            }
            rz2266.ascend_byte();
          }
          rz2266.ascend_byte();
        }
      }
    }
    s2264
}

fn f2205(rt: &mut zp::Rt, q2166: &zp::Space, q2204: &zp::Space) -> zp::Space {
    let mut s2206 = zp::Space::new();
    {
      let mut wz2207 = s2206.write_zipper();
      {
        let mut rz2208 = q2166.read_zipper();
        for h2209 in (rz2208.child_mask()).iter() {
          rt.tick();
          rz2208.descend_to_byte(h2209);
          let hp2257 = [h2209];
          for h2210 in (rz2208.child_mask()).iter() {
            rt.tick();
            rz2208.descend_to_byte(h2210);
            let hp2258 = [h2210];
            for h2211 in (rz2208.child_mask()).iter() {
              rt.tick();
              rz2208.descend_to_byte(h2211);
              let hp2259 = [h2211];
              for h2212 in (rz2208.child_mask()).iter() {
                rt.tick();
                rz2208.descend_to_byte(h2212);
                let hp2260 = [h2212];
                let p2261 = [0x00, 0x00, 0x00, 0x1e, h2209, h2210, h2211, h2212];
                let mut s2255 = zp::Space::new();
                {
                  let mut wz2256 = s2255.write_zipper();
                  wz2256.descend_to(&p2261);
                  wz2256.set_val(());
                  wz2256.ascend(8);
                  wz2256.join_map_into(q2204.clone());
                }
                for h2213 in (rz2208.child_mask()).iter() {
                  rt.tick();
                  rz2208.descend_to_byte(h2213);
                  let hp2250 = [h2213];
                  for h2214 in (rz2208.child_mask()).iter() {
                    rt.tick();
                    rz2208.descend_to_byte(h2214);
                    let hp2251 = [h2214];
                    for h2215 in (rz2208.child_mask()).iter() {
                      rt.tick();
                      rz2208.descend_to_byte(h2215);
                      let hp2252 = [h2215];
                      for h2216 in (rz2208.child_mask()).iter() {
                        rt.tick();
                        rz2208.descend_to_byte(h2216);
                        let hp2253 = [h2216];
                        let p2254 = [0x00, 0x00, 0x00, 0x12, h2213, h2214, h2215, h2216];
                        let mut s2248 = zp::Space::new();
                        {
                          let mut wz2249 = s2248.write_zipper();
                          wz2249.descend_to(&p2254);
                          wz2249.set_val(());
                          wz2249.ascend(8);
                          wz2249.join_map_into(s2255.clone());
                        }
                        for h2217 in (rz2208.child_mask()).iter() {
                          rt.tick();
                          rz2208.descend_to_byte(h2217);
                          let hp2243 = [h2217];
                          for h2218 in (rz2208.child_mask()).iter() {
                            rt.tick();
                            rz2208.descend_to_byte(h2218);
                            let hp2244 = [h2218];
                            for h2219 in (rz2208.child_mask()).iter() {
                              rt.tick();
                              rz2208.descend_to_byte(h2219);
                              let hp2245 = [h2219];
                              for h2220 in (rz2208.child_mask()).iter() {
                                rt.tick();
                                rz2208.descend_to_byte(h2220);
                                let hp2246 = [h2220];
                                let p2247 = [0x00, 0x00, 0x00, 0x13, h2217, h2218, h2219, h2220];
                                let mut s2241 = zp::Space::new();
                                {
                                  let mut wz2242 = s2241.write_zipper();
                                  wz2242.descend_to(&p2247);
                                  wz2242.set_val(());
                                  wz2242.ascend(8);
                                  wz2242.join_map_into(s2248.clone());
                                }
                                for h2221 in (rz2208.child_mask()).iter() {
                                  rt.tick();
                                  rz2208.descend_to_byte(h2221);
                                  let hp2236 = [h2221];
                                  for h2222 in (rz2208.child_mask()).iter() {
                                    rt.tick();
                                    rz2208.descend_to_byte(h2222);
                                    let hp2237 = [h2222];
                                    for h2223 in (rz2208.child_mask()).iter() {
                                      rt.tick();
                                      rz2208.descend_to_byte(h2223);
                                      let hp2238 = [h2223];
                                      for h2224 in (rz2208.child_mask()).iter() {
                                        rt.tick();
                                        rz2208.descend_to_byte(h2224);
                                        let hp2239 = [h2224];
                                        let p2240 = [0x00, 0x00, 0x00, 0x14, h2221, h2222, h2223, h2224];
                                        let mut s2234 = zp::Space::new();
                                        {
                                          let mut wz2235 = s2234.write_zipper();
                                          wz2235.descend_to(&p2240);
                                          wz2235.set_val(());
                                          wz2235.ascend(8);
                                          wz2235.join_map_into(s2241.clone());
                                        }
                                        for h2225 in (rz2208.child_mask()).iter() {
                                          rt.tick();
                                          rz2208.descend_to_byte(h2225);
                                          let hp2230 = [h2225];
                                          for h2226 in (rz2208.child_mask()).iter() {
                                            rt.tick();
                                            rz2208.descend_to_byte(h2226);
                                            let hp2231 = [h2226];
                                            for h2227 in (rz2208.child_mask()).iter() {
                                              rt.tick();
                                              rz2208.descend_to_byte(h2227);
                                              let s2228 = rz2208.make_map();
                                              let hp2232 = [h2227];
                                              let s2292 = f2263(rt, &s2228, &rz2208.path()[16..19], &s2234);
                                              wz2207.join_map_into(s2292);
                                              rz2208.ascend_byte();
                                            }
                                            rz2208.ascend_byte();
                                          }
                                          rz2208.ascend_byte();
                                        }
                                        rz2208.ascend_byte();
                                      }
                                      rz2208.ascend_byte();
                                    }
                                    rz2208.ascend_byte();
                                  }
                                  rz2208.ascend_byte();
                                }
                                rz2208.ascend_byte();
                              }
                              rz2208.ascend_byte();
                            }
                            rz2208.ascend_byte();
                          }
                          rz2208.ascend_byte();
                        }
                        rz2208.ascend_byte();
                      }
                      rz2208.ascend_byte();
                    }
                    rz2208.ascend_byte();
                  }
                  rz2208.ascend_byte();
                }
                rz2208.ascend_byte();
              }
              rz2208.ascend_byte();
            }
            rz2208.ascend_byte();
          }
          rz2208.ascend_byte();
        }
      }
    }
    s2206
}

fn f2142(rt: &mut zp::Rt, q2117: &zp::Space, q2119: &[u8], q2141: &zp::Space) -> zp::Space {
    let mut s2143 = zp::Space::new();
    {
      let mut wz2144 = s2143.write_zipper();
      {
        let mut rz2145 = q2117.read_zipper();
        for h2146 in (rz2145.child_mask()).iter() {
          rt.tick();
          rz2145.descend_to_byte(h2146);
          let hp2197 = [h2146];
          let p2198 = zp::cat_path(q2119, &hp2197);
          for h2147 in (rz2145.child_mask()).iter() {
            rt.tick();
            rz2145.descend_to_byte(h2147);
            let hp2199 = [h2147];
            let p2200 = zp::cat_path(&p2198, &hp2199);
            for h2148 in (rz2145.child_mask()).iter() {
              rt.tick();
              rz2145.descend_to_byte(h2148);
              let hp2201 = [h2148];
              let p2202 = zp::cat_path(&p2200, &hp2201);
              let p2203 = zp::cat_path(b"\x00\x00\x00\x19", &p2202);
              let mut s2195 = zp::Space::new();
              {
                let mut wz2196 = s2195.write_zipper();
                wz2196.descend_to(&p2203);
                wz2196.set_val(());
                wz2196.ascend((&p2203).len());
                wz2196.join_map_into(q2141.clone());
              }
              for h2149 in (rz2145.child_mask()).iter() {
                rt.tick();
                rz2145.descend_to_byte(h2149);
                let hp2190 = [h2149];
                for h2150 in (rz2145.child_mask()).iter() {
                  rt.tick();
                  rz2145.descend_to_byte(h2150);
                  let hp2191 = [h2150];
                  for h2151 in (rz2145.child_mask()).iter() {
                    rt.tick();
                    rz2145.descend_to_byte(h2151);
                    let hp2192 = [h2151];
                    for h2152 in (rz2145.child_mask()).iter() {
                      rt.tick();
                      rz2145.descend_to_byte(h2152);
                      let hp2193 = [h2152];
                      let p2194 = [0x00, 0x00, 0x00, 0x1a, h2149, h2150, h2151, h2152];
                      let mut s2188 = zp::Space::new();
                      {
                        let mut wz2189 = s2188.write_zipper();
                        wz2189.descend_to(&p2194);
                        wz2189.set_val(());
                        wz2189.ascend(8);
                        wz2189.join_map_into(s2195.clone());
                      }
                      for h2153 in (rz2145.child_mask()).iter() {
                        rt.tick();
                        rz2145.descend_to_byte(h2153);
                        let hp2183 = [h2153];
                        for h2154 in (rz2145.child_mask()).iter() {
                          rt.tick();
                          rz2145.descend_to_byte(h2154);
                          let hp2184 = [h2154];
                          for h2155 in (rz2145.child_mask()).iter() {
                            rt.tick();
                            rz2145.descend_to_byte(h2155);
                            let hp2185 = [h2155];
                            for h2156 in (rz2145.child_mask()).iter() {
                              rt.tick();
                              rz2145.descend_to_byte(h2156);
                              let hp2186 = [h2156];
                              let p2187 = [0x00, 0x00, 0x00, 0x1b, h2153, h2154, h2155, h2156];
                              let mut s2181 = zp::Space::new();
                              {
                                let mut wz2182 = s2181.write_zipper();
                                wz2182.descend_to(&p2187);
                                wz2182.set_val(());
                                wz2182.ascend(8);
                                wz2182.join_map_into(s2188.clone());
                              }
                              for h2157 in (rz2145.child_mask()).iter() {
                                rt.tick();
                                rz2145.descend_to_byte(h2157);
                                let hp2176 = [h2157];
                                for h2158 in (rz2145.child_mask()).iter() {
                                  rt.tick();
                                  rz2145.descend_to_byte(h2158);
                                  let hp2177 = [h2158];
                                  for h2159 in (rz2145.child_mask()).iter() {
                                    rt.tick();
                                    rz2145.descend_to_byte(h2159);
                                    let hp2178 = [h2159];
                                    for h2160 in (rz2145.child_mask()).iter() {
                                      rt.tick();
                                      rz2145.descend_to_byte(h2160);
                                      let hp2179 = [h2160];
                                      let p2180 = [0x00, 0x00, 0x00, 0x1c, h2157, h2158, h2159, h2160];
                                      let mut s2174 = zp::Space::new();
                                      {
                                        let mut wz2175 = s2174.write_zipper();
                                        wz2175.descend_to(&p2180);
                                        wz2175.set_val(());
                                        wz2175.ascend(8);
                                        wz2175.join_map_into(s2181.clone());
                                      }
                                      for h2161 in (rz2145.child_mask()).iter() {
                                        rt.tick();
                                        rz2145.descend_to_byte(h2161);
                                        let hp2169 = [h2161];
                                        for h2162 in (rz2145.child_mask()).iter() {
                                          rt.tick();
                                          rz2145.descend_to_byte(h2162);
                                          let hp2170 = [h2162];
                                          for h2163 in (rz2145.child_mask()).iter() {
                                            rt.tick();
                                            rz2145.descend_to_byte(h2163);
                                            let hp2171 = [h2163];
                                            for h2164 in (rz2145.child_mask()).iter() {
                                              rt.tick();
                                              rz2145.descend_to_byte(h2164);
                                              let s2165 = rz2145.make_map();
                                              let hp2172 = [h2164];
                                              let p2173 = [0x00, 0x00, 0x00, 0x1d, h2161, h2162, h2163, h2164];
                                              let mut s2167 = zp::Space::new();
                                              {
                                                let mut wz2168 = s2167.write_zipper();
                                                wz2168.descend_to(&p2173);
                                                wz2168.set_val(());
                                                wz2168.ascend(8);
                                                wz2168.join_map_into(s2174.clone());
                                              }
                                              let s2293 = f2205(rt, &s2165, &s2167);
                                              wz2144.join_map_into(s2293);
                                              rz2145.ascend_byte();
                                            }
                                            rz2145.ascend_byte();
                                          }
                                          rz2145.ascend_byte();
                                        }
                                        rz2145.ascend_byte();
                                      }
                                      rz2145.ascend_byte();
                                    }
                                    rz2145.ascend_byte();
                                  }
                                  rz2145.ascend_byte();
                                }
                                rz2145.ascend_byte();
                              }
                              rz2145.ascend_byte();
                            }
                            rz2145.ascend_byte();
                          }
                          rz2145.ascend_byte();
                        }
                        rz2145.ascend_byte();
                      }
                      rz2145.ascend_byte();
                    }
                    rz2145.ascend_byte();
                  }
                  rz2145.ascend_byte();
                }
                rz2145.ascend_byte();
              }
              rz2145.ascend_byte();
            }
            rz2145.ascend_byte();
          }
          rz2145.ascend_byte();
        }
      }
    }
    s2143
}

fn f2459(rt: &mut zp::Rt, q2425: &zp::Space, q2429: &[u8], q2458: &zp::Space) -> zp::Space {
    let mut s2460 = zp::Space::new();
    {
      let mut wz2461 = s2460.write_zipper();
      {
        let mut rz2462 = q2425.read_zipper();
        for h2463 in (rz2462.child_mask()).iter() {
          rt.tick();
          rz2462.descend_to_byte(h2463);
          let hp2485 = [h2463];
          let p2486 = zp::cat_path(q2429, &hp2485);
          let p2487 = zp::cat_path(b"\x00\x00\x00\x15", &p2486);
          let mut s2483 = zp::Space::new();
          {
            let mut wz2484 = s2483.write_zipper();
            wz2484.descend_to(&p2487);
            wz2484.set_val(());
            wz2484.ascend((&p2487).len());
            wz2484.join_map_into(q2458.clone());
          }
          for h2464 in (rz2462.child_mask()).iter() {
            rt.tick();
            rz2462.descend_to_byte(h2464);
            let hp2478 = [h2464];
            for h2465 in (rz2462.child_mask()).iter() {
              rt.tick();
              rz2462.descend_to_byte(h2465);
              let hp2479 = [h2465];
              for h2466 in (rz2462.child_mask()).iter() {
                rt.tick();
                rz2462.descend_to_byte(h2466);
                let hp2480 = [h2466];
                for h2467 in (rz2462.child_mask()).iter() {
                  rt.tick();
                  rz2462.descend_to_byte(h2467);
                  for h2468 in (rz2462.child_mask()).iter() {
                    rt.tick();
                    rz2462.descend_to_byte(h2468);
                    let hp2472 = [h2468];
                    for h2469 in (rz2462.child_mask()).iter() {
                      rt.tick();
                      rz2462.descend_to_byte(h2469);
                      let hp2473 = [h2469];
                      for h2470 in (rz2462.child_mask()).iter() {
                        rt.tick();
                        rz2462.descend_to_byte(h2470);
                        let hp2474 = [h2470];
                        for h2471 in (rz2462.child_mask()).iter() {
                          rt.tick();
                          let hp2475 = [h2471];
                          let p2476 = [h2468, h2469, h2470, h2471];
                          let p2477 = [0x00, 0x00, 0x00, 0x17, h2468, h2469, h2470, h2471];
                          wz2461.descend_to(&p2477);
                          wz2461.set_val(());
                          wz2461.ascend(8);
                        }
                        rz2462.ascend_byte();
                      }
                      rz2462.ascend_byte();
                    }
                    rz2462.ascend_byte();
                  }
                  let hp2481 = [h2467];
                  if !(rz2462.child_mask()).is_empty_mask() {
                    let p2482 = [0x00, 0x00, 0x00, 0x16, h2464, h2465, h2466, h2467];
                    wz2461.descend_to(&p2482);
                    wz2461.set_val(());
                    wz2461.ascend(8);
                    wz2461.join_map_into(s2483.clone());
                  }
                  rz2462.ascend_byte();
                }
                rz2462.ascend_byte();
              }
              rz2462.ascend_byte();
            }
            rz2462.ascend_byte();
          }
          rz2462.ascend_byte();
        }
      }
    }
    s2460
}

fn f2401(rt: &mut zp::Rt, q2362: &zp::Space, q2400: &zp::Space) -> zp::Space {
    let mut s2402 = zp::Space::new();
    {
      let mut wz2403 = s2402.write_zipper();
      {
        let mut rz2404 = q2362.read_zipper();
        for h2405 in (rz2404.child_mask()).iter() {
          rt.tick();
          rz2404.descend_to_byte(h2405);
          let hp2453 = [h2405];
          for h2406 in (rz2404.child_mask()).iter() {
            rt.tick();
            rz2404.descend_to_byte(h2406);
            let hp2454 = [h2406];
            for h2407 in (rz2404.child_mask()).iter() {
              rt.tick();
              rz2404.descend_to_byte(h2407);
              let hp2455 = [h2407];
              for h2408 in (rz2404.child_mask()).iter() {
                rt.tick();
                rz2404.descend_to_byte(h2408);
                let hp2456 = [h2408];
                let p2457 = [0x00, 0x00, 0x00, 0x1e, h2405, h2406, h2407, h2408];
                let mut s2451 = zp::Space::new();
                {
                  let mut wz2452 = s2451.write_zipper();
                  wz2452.descend_to(&p2457);
                  wz2452.set_val(());
                  wz2452.ascend(8);
                  wz2452.join_map_into(q2400.clone());
                }
                for h2409 in (rz2404.child_mask()).iter() {
                  rt.tick();
                  rz2404.descend_to_byte(h2409);
                  let hp2446 = [h2409];
                  for h2410 in (rz2404.child_mask()).iter() {
                    rt.tick();
                    rz2404.descend_to_byte(h2410);
                    let hp2447 = [h2410];
                    for h2411 in (rz2404.child_mask()).iter() {
                      rt.tick();
                      rz2404.descend_to_byte(h2411);
                      let hp2448 = [h2411];
                      for h2412 in (rz2404.child_mask()).iter() {
                        rt.tick();
                        rz2404.descend_to_byte(h2412);
                        let hp2449 = [h2412];
                        let p2450 = [0x00, 0x00, 0x00, 0x1f, h2409, h2410, h2411, h2412];
                        let mut s2444 = zp::Space::new();
                        {
                          let mut wz2445 = s2444.write_zipper();
                          wz2445.descend_to(&p2450);
                          wz2445.set_val(());
                          wz2445.ascend(8);
                          wz2445.join_map_into(s2451.clone());
                        }
                        for h2413 in (rz2404.child_mask()).iter() {
                          rt.tick();
                          rz2404.descend_to_byte(h2413);
                          let hp2439 = [h2413];
                          for h2414 in (rz2404.child_mask()).iter() {
                            rt.tick();
                            rz2404.descend_to_byte(h2414);
                            let hp2440 = [h2414];
                            for h2415 in (rz2404.child_mask()).iter() {
                              rt.tick();
                              rz2404.descend_to_byte(h2415);
                              let hp2441 = [h2415];
                              for h2416 in (rz2404.child_mask()).iter() {
                                rt.tick();
                                rz2404.descend_to_byte(h2416);
                                let hp2442 = [h2416];
                                let p2443 = [0x00, 0x00, 0x00, 0x13, h2413, h2414, h2415, h2416];
                                let mut s2437 = zp::Space::new();
                                {
                                  let mut wz2438 = s2437.write_zipper();
                                  wz2438.descend_to(&p2443);
                                  wz2438.set_val(());
                                  wz2438.ascend(8);
                                  wz2438.join_map_into(s2444.clone());
                                }
                                for h2417 in (rz2404.child_mask()).iter() {
                                  rt.tick();
                                  rz2404.descend_to_byte(h2417);
                                  let hp2432 = [h2417];
                                  for h2418 in (rz2404.child_mask()).iter() {
                                    rt.tick();
                                    rz2404.descend_to_byte(h2418);
                                    let hp2433 = [h2418];
                                    for h2419 in (rz2404.child_mask()).iter() {
                                      rt.tick();
                                      rz2404.descend_to_byte(h2419);
                                      let hp2434 = [h2419];
                                      for h2420 in (rz2404.child_mask()).iter() {
                                        rt.tick();
                                        rz2404.descend_to_byte(h2420);
                                        let hp2435 = [h2420];
                                        let p2436 = [0x00, 0x00, 0x00, 0x14, h2417, h2418, h2419, h2420];
                                        let mut s2430 = zp::Space::new();
                                        {
                                          let mut wz2431 = s2430.write_zipper();
                                          wz2431.descend_to(&p2436);
                                          wz2431.set_val(());
                                          wz2431.ascend(8);
                                          wz2431.join_map_into(s2437.clone());
                                        }
                                        for h2421 in (rz2404.child_mask()).iter() {
                                          rt.tick();
                                          rz2404.descend_to_byte(h2421);
                                          let hp2426 = [h2421];
                                          for h2422 in (rz2404.child_mask()).iter() {
                                            rt.tick();
                                            rz2404.descend_to_byte(h2422);
                                            let hp2427 = [h2422];
                                            for h2423 in (rz2404.child_mask()).iter() {
                                              rt.tick();
                                              rz2404.descend_to_byte(h2423);
                                              let s2424 = rz2404.make_map();
                                              let hp2428 = [h2423];
                                              let s2488 = f2459(rt, &s2424, &rz2404.path()[16..19], &s2430);
                                              wz2403.join_map_into(s2488);
                                              rz2404.ascend_byte();
                                            }
                                            rz2404.ascend_byte();
                                          }
                                          rz2404.ascend_byte();
                                        }
                                        rz2404.ascend_byte();
                                      }
                                      rz2404.ascend_byte();
                                    }
                                    rz2404.ascend_byte();
                                  }
                                  rz2404.ascend_byte();
                                }
                                rz2404.ascend_byte();
                              }
                              rz2404.ascend_byte();
                            }
                            rz2404.ascend_byte();
                          }
                          rz2404.ascend_byte();
                        }
                        rz2404.ascend_byte();
                      }
                      rz2404.ascend_byte();
                    }
                    rz2404.ascend_byte();
                  }
                  rz2404.ascend_byte();
                }
                rz2404.ascend_byte();
              }
              rz2404.ascend_byte();
            }
            rz2404.ascend_byte();
          }
          rz2404.ascend_byte();
        }
      }
    }
    s2402
}

fn f2338(rt: &mut zp::Rt, q2313: &zp::Space, q2315: &[u8], q2337: &zp::Space) -> zp::Space {
    let mut s2339 = zp::Space::new();
    {
      let mut wz2340 = s2339.write_zipper();
      {
        let mut rz2341 = q2313.read_zipper();
        for h2342 in (rz2341.child_mask()).iter() {
          rt.tick();
          rz2341.descend_to_byte(h2342);
          let hp2393 = [h2342];
          let p2394 = zp::cat_path(q2315, &hp2393);
          for h2343 in (rz2341.child_mask()).iter() {
            rt.tick();
            rz2341.descend_to_byte(h2343);
            let hp2395 = [h2343];
            let p2396 = zp::cat_path(&p2394, &hp2395);
            for h2344 in (rz2341.child_mask()).iter() {
              rt.tick();
              rz2341.descend_to_byte(h2344);
              let hp2397 = [h2344];
              let p2398 = zp::cat_path(&p2396, &hp2397);
              let p2399 = zp::cat_path(b"\x00\x00\x00\x19", &p2398);
              let mut s2391 = zp::Space::new();
              {
                let mut wz2392 = s2391.write_zipper();
                wz2392.descend_to(&p2399);
                wz2392.set_val(());
                wz2392.ascend((&p2399).len());
                wz2392.join_map_into(q2337.clone());
              }
              for h2345 in (rz2341.child_mask()).iter() {
                rt.tick();
                rz2341.descend_to_byte(h2345);
                let hp2386 = [h2345];
                for h2346 in (rz2341.child_mask()).iter() {
                  rt.tick();
                  rz2341.descend_to_byte(h2346);
                  let hp2387 = [h2346];
                  for h2347 in (rz2341.child_mask()).iter() {
                    rt.tick();
                    rz2341.descend_to_byte(h2347);
                    let hp2388 = [h2347];
                    for h2348 in (rz2341.child_mask()).iter() {
                      rt.tick();
                      rz2341.descend_to_byte(h2348);
                      let hp2389 = [h2348];
                      let p2390 = [0x00, 0x00, 0x00, 0x1a, h2345, h2346, h2347, h2348];
                      let mut s2384 = zp::Space::new();
                      {
                        let mut wz2385 = s2384.write_zipper();
                        wz2385.descend_to(&p2390);
                        wz2385.set_val(());
                        wz2385.ascend(8);
                        wz2385.join_map_into(s2391.clone());
                      }
                      for h2349 in (rz2341.child_mask()).iter() {
                        rt.tick();
                        rz2341.descend_to_byte(h2349);
                        let hp2379 = [h2349];
                        for h2350 in (rz2341.child_mask()).iter() {
                          rt.tick();
                          rz2341.descend_to_byte(h2350);
                          let hp2380 = [h2350];
                          for h2351 in (rz2341.child_mask()).iter() {
                            rt.tick();
                            rz2341.descend_to_byte(h2351);
                            let hp2381 = [h2351];
                            for h2352 in (rz2341.child_mask()).iter() {
                              rt.tick();
                              rz2341.descend_to_byte(h2352);
                              let hp2382 = [h2352];
                              let p2383 = [0x00, 0x00, 0x00, 0x1b, h2349, h2350, h2351, h2352];
                              let mut s2377 = zp::Space::new();
                              {
                                let mut wz2378 = s2377.write_zipper();
                                wz2378.descend_to(&p2383);
                                wz2378.set_val(());
                                wz2378.ascend(8);
                                wz2378.join_map_into(s2384.clone());
                              }
                              for h2353 in (rz2341.child_mask()).iter() {
                                rt.tick();
                                rz2341.descend_to_byte(h2353);
                                let hp2372 = [h2353];
                                for h2354 in (rz2341.child_mask()).iter() {
                                  rt.tick();
                                  rz2341.descend_to_byte(h2354);
                                  let hp2373 = [h2354];
                                  for h2355 in (rz2341.child_mask()).iter() {
                                    rt.tick();
                                    rz2341.descend_to_byte(h2355);
                                    let hp2374 = [h2355];
                                    for h2356 in (rz2341.child_mask()).iter() {
                                      rt.tick();
                                      rz2341.descend_to_byte(h2356);
                                      let hp2375 = [h2356];
                                      let p2376 = [0x00, 0x00, 0x00, 0x1c, h2353, h2354, h2355, h2356];
                                      let mut s2370 = zp::Space::new();
                                      {
                                        let mut wz2371 = s2370.write_zipper();
                                        wz2371.descend_to(&p2376);
                                        wz2371.set_val(());
                                        wz2371.ascend(8);
                                        wz2371.join_map_into(s2377.clone());
                                      }
                                      for h2357 in (rz2341.child_mask()).iter() {
                                        rt.tick();
                                        rz2341.descend_to_byte(h2357);
                                        let hp2365 = [h2357];
                                        for h2358 in (rz2341.child_mask()).iter() {
                                          rt.tick();
                                          rz2341.descend_to_byte(h2358);
                                          let hp2366 = [h2358];
                                          for h2359 in (rz2341.child_mask()).iter() {
                                            rt.tick();
                                            rz2341.descend_to_byte(h2359);
                                            let hp2367 = [h2359];
                                            for h2360 in (rz2341.child_mask()).iter() {
                                              rt.tick();
                                              rz2341.descend_to_byte(h2360);
                                              let s2361 = rz2341.make_map();
                                              let hp2368 = [h2360];
                                              let p2369 = [0x00, 0x00, 0x00, 0x1d, h2357, h2358, h2359, h2360];
                                              let mut s2363 = zp::Space::new();
                                              {
                                                let mut wz2364 = s2363.write_zipper();
                                                wz2364.descend_to(&p2369);
                                                wz2364.set_val(());
                                                wz2364.ascend(8);
                                                wz2364.join_map_into(s2370.clone());
                                              }
                                              let s2489 = f2401(rt, &s2361, &s2363);
                                              wz2340.join_map_into(s2489);
                                              rz2341.ascend_byte();
                                            }
                                            rz2341.ascend_byte();
                                          }
                                          rz2341.ascend_byte();
                                        }
                                        rz2341.ascend_byte();
                                      }
                                      rz2341.ascend_byte();
                                    }
                                    rz2341.ascend_byte();
                                  }
                                  rz2341.ascend_byte();
                                }
                                rz2341.ascend_byte();
                              }
                              rz2341.ascend_byte();
                            }
                            rz2341.ascend_byte();
                          }
                          rz2341.ascend_byte();
                        }
                        rz2341.ascend_byte();
                      }
                      rz2341.ascend_byte();
                    }
                    rz2341.ascend_byte();
                  }
                  rz2341.ascend_byte();
                }
                rz2341.ascend_byte();
              }
              rz2341.ascend_byte();
            }
            rz2341.ascend_byte();
          }
          rz2341.ascend_byte();
        }
      }
    }
    s2339
}

fn f2655(rt: &mut zp::Rt, q2621: &zp::Space, q2625: &[u8], q2654: &zp::Space) -> zp::Space {
    let mut s2656 = zp::Space::new();
    {
      let mut wz2657 = s2656.write_zipper();
      {
        let mut rz2658 = q2621.read_zipper();
        for h2659 in (rz2658.child_mask()).iter() {
          rt.tick();
          rz2658.descend_to_byte(h2659);
          let hp2681 = [h2659];
          let p2682 = zp::cat_path(q2625, &hp2681);
          let p2683 = zp::cat_path(b"\x00\x00\x00\x15", &p2682);
          let mut s2679 = zp::Space::new();
          {
            let mut wz2680 = s2679.write_zipper();
            wz2680.descend_to(&p2683);
            wz2680.set_val(());
            wz2680.ascend((&p2683).len());
            wz2680.join_map_into(q2654.clone());
          }
          for h2660 in (rz2658.child_mask()).iter() {
            rt.tick();
            rz2658.descend_to_byte(h2660);
            let hp2674 = [h2660];
            for h2661 in (rz2658.child_mask()).iter() {
              rt.tick();
              rz2658.descend_to_byte(h2661);
              let hp2675 = [h2661];
              for h2662 in (rz2658.child_mask()).iter() {
                rt.tick();
                rz2658.descend_to_byte(h2662);
                let hp2676 = [h2662];
                for h2663 in (rz2658.child_mask()).iter() {
                  rt.tick();
                  rz2658.descend_to_byte(h2663);
                  for h2664 in (rz2658.child_mask()).iter() {
                    rt.tick();
                    rz2658.descend_to_byte(h2664);
                    let hp2668 = [h2664];
                    for h2665 in (rz2658.child_mask()).iter() {
                      rt.tick();
                      rz2658.descend_to_byte(h2665);
                      let hp2669 = [h2665];
                      for h2666 in (rz2658.child_mask()).iter() {
                        rt.tick();
                        rz2658.descend_to_byte(h2666);
                        let hp2670 = [h2666];
                        for h2667 in (rz2658.child_mask()).iter() {
                          rt.tick();
                          let hp2671 = [h2667];
                          let p2672 = [h2664, h2665, h2666, h2667];
                          let p2673 = [0x00, 0x00, 0x00, 0x17, h2664, h2665, h2666, h2667];
                          wz2657.descend_to(&p2673);
                          wz2657.set_val(());
                          wz2657.ascend(8);
                        }
                        rz2658.ascend_byte();
                      }
                      rz2658.ascend_byte();
                    }
                    rz2658.ascend_byte();
                  }
                  let hp2677 = [h2663];
                  if !(rz2658.child_mask()).is_empty_mask() {
                    let p2678 = [0x00, 0x00, 0x00, 0x16, h2660, h2661, h2662, h2663];
                    wz2657.descend_to(&p2678);
                    wz2657.set_val(());
                    wz2657.ascend(8);
                    wz2657.join_map_into(s2679.clone());
                  }
                  rz2658.ascend_byte();
                }
                rz2658.ascend_byte();
              }
              rz2658.ascend_byte();
            }
            rz2658.ascend_byte();
          }
          rz2658.ascend_byte();
        }
      }
    }
    s2656
}

fn f2597(rt: &mut zp::Rt, q2558: &zp::Space, q2596: &zp::Space) -> zp::Space {
    let mut s2598 = zp::Space::new();
    {
      let mut wz2599 = s2598.write_zipper();
      {
        let mut rz2600 = q2558.read_zipper();
        for h2601 in (rz2600.child_mask()).iter() {
          rt.tick();
          rz2600.descend_to_byte(h2601);
          let hp2649 = [h2601];
          for h2602 in (rz2600.child_mask()).iter() {
            rt.tick();
            rz2600.descend_to_byte(h2602);
            let hp2650 = [h2602];
            for h2603 in (rz2600.child_mask()).iter() {
              rt.tick();
              rz2600.descend_to_byte(h2603);
              let hp2651 = [h2603];
              for h2604 in (rz2600.child_mask()).iter() {
                rt.tick();
                rz2600.descend_to_byte(h2604);
                let hp2652 = [h2604];
                let p2653 = [0x00, 0x00, 0x00, 0x1e, h2601, h2602, h2603, h2604];
                let mut s2647 = zp::Space::new();
                {
                  let mut wz2648 = s2647.write_zipper();
                  wz2648.descend_to(&p2653);
                  wz2648.set_val(());
                  wz2648.ascend(8);
                  wz2648.join_map_into(q2596.clone());
                }
                for h2605 in (rz2600.child_mask()).iter() {
                  rt.tick();
                  rz2600.descend_to_byte(h2605);
                  let hp2642 = [h2605];
                  for h2606 in (rz2600.child_mask()).iter() {
                    rt.tick();
                    rz2600.descend_to_byte(h2606);
                    let hp2643 = [h2606];
                    for h2607 in (rz2600.child_mask()).iter() {
                      rt.tick();
                      rz2600.descend_to_byte(h2607);
                      let hp2644 = [h2607];
                      for h2608 in (rz2600.child_mask()).iter() {
                        rt.tick();
                        rz2600.descend_to_byte(h2608);
                        let hp2645 = [h2608];
                        let p2646 = [0x00, 0x00, 0x00, 0x1f, h2605, h2606, h2607, h2608];
                        let mut s2640 = zp::Space::new();
                        {
                          let mut wz2641 = s2640.write_zipper();
                          wz2641.descend_to(&p2646);
                          wz2641.set_val(());
                          wz2641.ascend(8);
                          wz2641.join_map_into(s2647.clone());
                        }
                        for h2609 in (rz2600.child_mask()).iter() {
                          rt.tick();
                          rz2600.descend_to_byte(h2609);
                          let hp2635 = [h2609];
                          for h2610 in (rz2600.child_mask()).iter() {
                            rt.tick();
                            rz2600.descend_to_byte(h2610);
                            let hp2636 = [h2610];
                            for h2611 in (rz2600.child_mask()).iter() {
                              rt.tick();
                              rz2600.descend_to_byte(h2611);
                              let hp2637 = [h2611];
                              for h2612 in (rz2600.child_mask()).iter() {
                                rt.tick();
                                rz2600.descend_to_byte(h2612);
                                let hp2638 = [h2612];
                                let p2639 = [0x00, 0x00, 0x00, 0x12, h2609, h2610, h2611, h2612];
                                let mut s2633 = zp::Space::new();
                                {
                                  let mut wz2634 = s2633.write_zipper();
                                  wz2634.descend_to(&p2639);
                                  wz2634.set_val(());
                                  wz2634.ascend(8);
                                  wz2634.join_map_into(s2640.clone());
                                }
                                for h2613 in (rz2600.child_mask()).iter() {
                                  rt.tick();
                                  rz2600.descend_to_byte(h2613);
                                  let hp2628 = [h2613];
                                  for h2614 in (rz2600.child_mask()).iter() {
                                    rt.tick();
                                    rz2600.descend_to_byte(h2614);
                                    let hp2629 = [h2614];
                                    for h2615 in (rz2600.child_mask()).iter() {
                                      rt.tick();
                                      rz2600.descend_to_byte(h2615);
                                      let hp2630 = [h2615];
                                      for h2616 in (rz2600.child_mask()).iter() {
                                        rt.tick();
                                        rz2600.descend_to_byte(h2616);
                                        let hp2631 = [h2616];
                                        let p2632 = [0x00, 0x00, 0x00, 0x14, h2613, h2614, h2615, h2616];
                                        let mut s2626 = zp::Space::new();
                                        {
                                          let mut wz2627 = s2626.write_zipper();
                                          wz2627.descend_to(&p2632);
                                          wz2627.set_val(());
                                          wz2627.ascend(8);
                                          wz2627.join_map_into(s2633.clone());
                                        }
                                        for h2617 in (rz2600.child_mask()).iter() {
                                          rt.tick();
                                          rz2600.descend_to_byte(h2617);
                                          let hp2622 = [h2617];
                                          for h2618 in (rz2600.child_mask()).iter() {
                                            rt.tick();
                                            rz2600.descend_to_byte(h2618);
                                            let hp2623 = [h2618];
                                            for h2619 in (rz2600.child_mask()).iter() {
                                              rt.tick();
                                              rz2600.descend_to_byte(h2619);
                                              let s2620 = rz2600.make_map();
                                              let hp2624 = [h2619];
                                              let s2684 = f2655(rt, &s2620, &rz2600.path()[16..19], &s2626);
                                              wz2599.join_map_into(s2684);
                                              rz2600.ascend_byte();
                                            }
                                            rz2600.ascend_byte();
                                          }
                                          rz2600.ascend_byte();
                                        }
                                        rz2600.ascend_byte();
                                      }
                                      rz2600.ascend_byte();
                                    }
                                    rz2600.ascend_byte();
                                  }
                                  rz2600.ascend_byte();
                                }
                                rz2600.ascend_byte();
                              }
                              rz2600.ascend_byte();
                            }
                            rz2600.ascend_byte();
                          }
                          rz2600.ascend_byte();
                        }
                        rz2600.ascend_byte();
                      }
                      rz2600.ascend_byte();
                    }
                    rz2600.ascend_byte();
                  }
                  rz2600.ascend_byte();
                }
                rz2600.ascend_byte();
              }
              rz2600.ascend_byte();
            }
            rz2600.ascend_byte();
          }
          rz2600.ascend_byte();
        }
      }
    }
    s2598
}

fn f2534(rt: &mut zp::Rt, q2509: &zp::Space, q2511: &[u8], q2533: &zp::Space) -> zp::Space {
    let mut s2535 = zp::Space::new();
    {
      let mut wz2536 = s2535.write_zipper();
      {
        let mut rz2537 = q2509.read_zipper();
        for h2538 in (rz2537.child_mask()).iter() {
          rt.tick();
          rz2537.descend_to_byte(h2538);
          let hp2589 = [h2538];
          let p2590 = zp::cat_path(q2511, &hp2589);
          for h2539 in (rz2537.child_mask()).iter() {
            rt.tick();
            rz2537.descend_to_byte(h2539);
            let hp2591 = [h2539];
            let p2592 = zp::cat_path(&p2590, &hp2591);
            for h2540 in (rz2537.child_mask()).iter() {
              rt.tick();
              rz2537.descend_to_byte(h2540);
              let hp2593 = [h2540];
              let p2594 = zp::cat_path(&p2592, &hp2593);
              let p2595 = zp::cat_path(b"\x00\x00\x00\x19", &p2594);
              let mut s2587 = zp::Space::new();
              {
                let mut wz2588 = s2587.write_zipper();
                wz2588.descend_to(&p2595);
                wz2588.set_val(());
                wz2588.ascend((&p2595).len());
                wz2588.join_map_into(q2533.clone());
              }
              for h2541 in (rz2537.child_mask()).iter() {
                rt.tick();
                rz2537.descend_to_byte(h2541);
                let hp2582 = [h2541];
                for h2542 in (rz2537.child_mask()).iter() {
                  rt.tick();
                  rz2537.descend_to_byte(h2542);
                  let hp2583 = [h2542];
                  for h2543 in (rz2537.child_mask()).iter() {
                    rt.tick();
                    rz2537.descend_to_byte(h2543);
                    let hp2584 = [h2543];
                    for h2544 in (rz2537.child_mask()).iter() {
                      rt.tick();
                      rz2537.descend_to_byte(h2544);
                      let hp2585 = [h2544];
                      let p2586 = [0x00, 0x00, 0x00, 0x1a, h2541, h2542, h2543, h2544];
                      let mut s2580 = zp::Space::new();
                      {
                        let mut wz2581 = s2580.write_zipper();
                        wz2581.descend_to(&p2586);
                        wz2581.set_val(());
                        wz2581.ascend(8);
                        wz2581.join_map_into(s2587.clone());
                      }
                      for h2545 in (rz2537.child_mask()).iter() {
                        rt.tick();
                        rz2537.descend_to_byte(h2545);
                        let hp2575 = [h2545];
                        for h2546 in (rz2537.child_mask()).iter() {
                          rt.tick();
                          rz2537.descend_to_byte(h2546);
                          let hp2576 = [h2546];
                          for h2547 in (rz2537.child_mask()).iter() {
                            rt.tick();
                            rz2537.descend_to_byte(h2547);
                            let hp2577 = [h2547];
                            for h2548 in (rz2537.child_mask()).iter() {
                              rt.tick();
                              rz2537.descend_to_byte(h2548);
                              let hp2578 = [h2548];
                              let p2579 = [0x00, 0x00, 0x00, 0x1b, h2545, h2546, h2547, h2548];
                              let mut s2573 = zp::Space::new();
                              {
                                let mut wz2574 = s2573.write_zipper();
                                wz2574.descend_to(&p2579);
                                wz2574.set_val(());
                                wz2574.ascend(8);
                                wz2574.join_map_into(s2580.clone());
                              }
                              for h2549 in (rz2537.child_mask()).iter() {
                                rt.tick();
                                rz2537.descend_to_byte(h2549);
                                let hp2568 = [h2549];
                                for h2550 in (rz2537.child_mask()).iter() {
                                  rt.tick();
                                  rz2537.descend_to_byte(h2550);
                                  let hp2569 = [h2550];
                                  for h2551 in (rz2537.child_mask()).iter() {
                                    rt.tick();
                                    rz2537.descend_to_byte(h2551);
                                    let hp2570 = [h2551];
                                    for h2552 in (rz2537.child_mask()).iter() {
                                      rt.tick();
                                      rz2537.descend_to_byte(h2552);
                                      let hp2571 = [h2552];
                                      let p2572 = [0x00, 0x00, 0x00, 0x1c, h2549, h2550, h2551, h2552];
                                      let mut s2566 = zp::Space::new();
                                      {
                                        let mut wz2567 = s2566.write_zipper();
                                        wz2567.descend_to(&p2572);
                                        wz2567.set_val(());
                                        wz2567.ascend(8);
                                        wz2567.join_map_into(s2573.clone());
                                      }
                                      for h2553 in (rz2537.child_mask()).iter() {
                                        rt.tick();
                                        rz2537.descend_to_byte(h2553);
                                        let hp2561 = [h2553];
                                        for h2554 in (rz2537.child_mask()).iter() {
                                          rt.tick();
                                          rz2537.descend_to_byte(h2554);
                                          let hp2562 = [h2554];
                                          for h2555 in (rz2537.child_mask()).iter() {
                                            rt.tick();
                                            rz2537.descend_to_byte(h2555);
                                            let hp2563 = [h2555];
                                            for h2556 in (rz2537.child_mask()).iter() {
                                              rt.tick();
                                              rz2537.descend_to_byte(h2556);
                                              let s2557 = rz2537.make_map();
                                              let hp2564 = [h2556];
                                              let p2565 = [0x00, 0x00, 0x00, 0x1d, h2553, h2554, h2555, h2556];
                                              let mut s2559 = zp::Space::new();
                                              {
                                                let mut wz2560 = s2559.write_zipper();
                                                wz2560.descend_to(&p2565);
                                                wz2560.set_val(());
                                                wz2560.ascend(8);
                                                wz2560.join_map_into(s2566.clone());
                                              }
                                              let s2685 = f2597(rt, &s2557, &s2559);
                                              wz2536.join_map_into(s2685);
                                              rz2537.ascend_byte();
                                            }
                                            rz2537.ascend_byte();
                                          }
                                          rz2537.ascend_byte();
                                        }
                                        rz2537.ascend_byte();
                                      }
                                      rz2537.ascend_byte();
                                    }
                                    rz2537.ascend_byte();
                                  }
                                  rz2537.ascend_byte();
                                }
                                rz2537.ascend_byte();
                              }
                              rz2537.ascend_byte();
                            }
                            rz2537.ascend_byte();
                          }
                          rz2537.ascend_byte();
                        }
                        rz2537.ascend_byte();
                      }
                      rz2537.ascend_byte();
                    }
                    rz2537.ascend_byte();
                  }
                  rz2537.ascend_byte();
                }
                rz2537.ascend_byte();
              }
              rz2537.ascend_byte();
            }
            rz2537.ascend_byte();
          }
          rz2537.ascend_byte();
        }
      }
    }
    s2535
}

fn f2851(rt: &mut zp::Rt, q2817: &zp::Space, q2821: &[u8], q2850: &zp::Space) -> zp::Space {
    let mut s2852 = zp::Space::new();
    {
      let mut wz2853 = s2852.write_zipper();
      {
        let mut rz2854 = q2817.read_zipper();
        for h2855 in (rz2854.child_mask()).iter() {
          rt.tick();
          rz2854.descend_to_byte(h2855);
          let hp2877 = [h2855];
          let p2878 = zp::cat_path(q2821, &hp2877);
          let p2879 = zp::cat_path(b"\x00\x00\x00\x15", &p2878);
          let mut s2875 = zp::Space::new();
          {
            let mut wz2876 = s2875.write_zipper();
            wz2876.descend_to(&p2879);
            wz2876.set_val(());
            wz2876.ascend((&p2879).len());
            wz2876.join_map_into(q2850.clone());
          }
          for h2856 in (rz2854.child_mask()).iter() {
            rt.tick();
            rz2854.descend_to_byte(h2856);
            let hp2870 = [h2856];
            for h2857 in (rz2854.child_mask()).iter() {
              rt.tick();
              rz2854.descend_to_byte(h2857);
              let hp2871 = [h2857];
              for h2858 in (rz2854.child_mask()).iter() {
                rt.tick();
                rz2854.descend_to_byte(h2858);
                let hp2872 = [h2858];
                for h2859 in (rz2854.child_mask()).iter() {
                  rt.tick();
                  rz2854.descend_to_byte(h2859);
                  for h2860 in (rz2854.child_mask()).iter() {
                    rt.tick();
                    rz2854.descend_to_byte(h2860);
                    let hp2864 = [h2860];
                    for h2861 in (rz2854.child_mask()).iter() {
                      rt.tick();
                      rz2854.descend_to_byte(h2861);
                      let hp2865 = [h2861];
                      for h2862 in (rz2854.child_mask()).iter() {
                        rt.tick();
                        rz2854.descend_to_byte(h2862);
                        let hp2866 = [h2862];
                        for h2863 in (rz2854.child_mask()).iter() {
                          rt.tick();
                          let hp2867 = [h2863];
                          let p2868 = [h2860, h2861, h2862, h2863];
                          let p2869 = [0x00, 0x00, 0x00, 0x17, h2860, h2861, h2862, h2863];
                          wz2853.descend_to(&p2869);
                          wz2853.set_val(());
                          wz2853.ascend(8);
                        }
                        rz2854.ascend_byte();
                      }
                      rz2854.ascend_byte();
                    }
                    rz2854.ascend_byte();
                  }
                  let hp2873 = [h2859];
                  if !(rz2854.child_mask()).is_empty_mask() {
                    let p2874 = [0x00, 0x00, 0x00, 0x16, h2856, h2857, h2858, h2859];
                    wz2853.descend_to(&p2874);
                    wz2853.set_val(());
                    wz2853.ascend(8);
                    wz2853.join_map_into(s2875.clone());
                  }
                  rz2854.ascend_byte();
                }
                rz2854.ascend_byte();
              }
              rz2854.ascend_byte();
            }
            rz2854.ascend_byte();
          }
          rz2854.ascend_byte();
        }
      }
    }
    s2852
}

fn f2793(rt: &mut zp::Rt, q2754: &zp::Space, q2792: &zp::Space) -> zp::Space {
    let mut s2794 = zp::Space::new();
    {
      let mut wz2795 = s2794.write_zipper();
      {
        let mut rz2796 = q2754.read_zipper();
        for h2797 in (rz2796.child_mask()).iter() {
          rt.tick();
          rz2796.descend_to_byte(h2797);
          let hp2845 = [h2797];
          for h2798 in (rz2796.child_mask()).iter() {
            rt.tick();
            rz2796.descend_to_byte(h2798);
            let hp2846 = [h2798];
            for h2799 in (rz2796.child_mask()).iter() {
              rt.tick();
              rz2796.descend_to_byte(h2799);
              let hp2847 = [h2799];
              for h2800 in (rz2796.child_mask()).iter() {
                rt.tick();
                rz2796.descend_to_byte(h2800);
                let hp2848 = [h2800];
                let p2849 = [0x00, 0x00, 0x00, 0x1e, h2797, h2798, h2799, h2800];
                let mut s2843 = zp::Space::new();
                {
                  let mut wz2844 = s2843.write_zipper();
                  wz2844.descend_to(&p2849);
                  wz2844.set_val(());
                  wz2844.ascend(8);
                  wz2844.join_map_into(q2792.clone());
                }
                for h2801 in (rz2796.child_mask()).iter() {
                  rt.tick();
                  rz2796.descend_to_byte(h2801);
                  let hp2838 = [h2801];
                  for h2802 in (rz2796.child_mask()).iter() {
                    rt.tick();
                    rz2796.descend_to_byte(h2802);
                    let hp2839 = [h2802];
                    for h2803 in (rz2796.child_mask()).iter() {
                      rt.tick();
                      rz2796.descend_to_byte(h2803);
                      let hp2840 = [h2803];
                      for h2804 in (rz2796.child_mask()).iter() {
                        rt.tick();
                        rz2796.descend_to_byte(h2804);
                        let hp2841 = [h2804];
                        let p2842 = [0x00, 0x00, 0x00, 0x1f, h2801, h2802, h2803, h2804];
                        let mut s2836 = zp::Space::new();
                        {
                          let mut wz2837 = s2836.write_zipper();
                          wz2837.descend_to(&p2842);
                          wz2837.set_val(());
                          wz2837.ascend(8);
                          wz2837.join_map_into(s2843.clone());
                        }
                        for h2805 in (rz2796.child_mask()).iter() {
                          rt.tick();
                          rz2796.descend_to_byte(h2805);
                          let hp2831 = [h2805];
                          for h2806 in (rz2796.child_mask()).iter() {
                            rt.tick();
                            rz2796.descend_to_byte(h2806);
                            let hp2832 = [h2806];
                            for h2807 in (rz2796.child_mask()).iter() {
                              rt.tick();
                              rz2796.descend_to_byte(h2807);
                              let hp2833 = [h2807];
                              for h2808 in (rz2796.child_mask()).iter() {
                                rt.tick();
                                rz2796.descend_to_byte(h2808);
                                let hp2834 = [h2808];
                                let p2835 = [0x00, 0x00, 0x00, 0x12, h2805, h2806, h2807, h2808];
                                let mut s2829 = zp::Space::new();
                                {
                                  let mut wz2830 = s2829.write_zipper();
                                  wz2830.descend_to(&p2835);
                                  wz2830.set_val(());
                                  wz2830.ascend(8);
                                  wz2830.join_map_into(s2836.clone());
                                }
                                for h2809 in (rz2796.child_mask()).iter() {
                                  rt.tick();
                                  rz2796.descend_to_byte(h2809);
                                  let hp2824 = [h2809];
                                  for h2810 in (rz2796.child_mask()).iter() {
                                    rt.tick();
                                    rz2796.descend_to_byte(h2810);
                                    let hp2825 = [h2810];
                                    for h2811 in (rz2796.child_mask()).iter() {
                                      rt.tick();
                                      rz2796.descend_to_byte(h2811);
                                      let hp2826 = [h2811];
                                      for h2812 in (rz2796.child_mask()).iter() {
                                        rt.tick();
                                        rz2796.descend_to_byte(h2812);
                                        let hp2827 = [h2812];
                                        let p2828 = [0x00, 0x00, 0x00, 0x13, h2809, h2810, h2811, h2812];
                                        let mut s2822 = zp::Space::new();
                                        {
                                          let mut wz2823 = s2822.write_zipper();
                                          wz2823.descend_to(&p2828);
                                          wz2823.set_val(());
                                          wz2823.ascend(8);
                                          wz2823.join_map_into(s2829.clone());
                                        }
                                        for h2813 in (rz2796.child_mask()).iter() {
                                          rt.tick();
                                          rz2796.descend_to_byte(h2813);
                                          let hp2818 = [h2813];
                                          for h2814 in (rz2796.child_mask()).iter() {
                                            rt.tick();
                                            rz2796.descend_to_byte(h2814);
                                            let hp2819 = [h2814];
                                            for h2815 in (rz2796.child_mask()).iter() {
                                              rt.tick();
                                              rz2796.descend_to_byte(h2815);
                                              let s2816 = rz2796.make_map();
                                              let hp2820 = [h2815];
                                              let s2880 = f2851(rt, &s2816, &rz2796.path()[16..19], &s2822);
                                              wz2795.join_map_into(s2880);
                                              rz2796.ascend_byte();
                                            }
                                            rz2796.ascend_byte();
                                          }
                                          rz2796.ascend_byte();
                                        }
                                        rz2796.ascend_byte();
                                      }
                                      rz2796.ascend_byte();
                                    }
                                    rz2796.ascend_byte();
                                  }
                                  rz2796.ascend_byte();
                                }
                                rz2796.ascend_byte();
                              }
                              rz2796.ascend_byte();
                            }
                            rz2796.ascend_byte();
                          }
                          rz2796.ascend_byte();
                        }
                        rz2796.ascend_byte();
                      }
                      rz2796.ascend_byte();
                    }
                    rz2796.ascend_byte();
                  }
                  rz2796.ascend_byte();
                }
                rz2796.ascend_byte();
              }
              rz2796.ascend_byte();
            }
            rz2796.ascend_byte();
          }
          rz2796.ascend_byte();
        }
      }
    }
    s2794
}

fn f2730(rt: &mut zp::Rt, q2705: &zp::Space, q2707: &[u8], q2729: &zp::Space) -> zp::Space {
    let mut s2731 = zp::Space::new();
    {
      let mut wz2732 = s2731.write_zipper();
      {
        let mut rz2733 = q2705.read_zipper();
        for h2734 in (rz2733.child_mask()).iter() {
          rt.tick();
          rz2733.descend_to_byte(h2734);
          let hp2785 = [h2734];
          let p2786 = zp::cat_path(q2707, &hp2785);
          for h2735 in (rz2733.child_mask()).iter() {
            rt.tick();
            rz2733.descend_to_byte(h2735);
            let hp2787 = [h2735];
            let p2788 = zp::cat_path(&p2786, &hp2787);
            for h2736 in (rz2733.child_mask()).iter() {
              rt.tick();
              rz2733.descend_to_byte(h2736);
              let hp2789 = [h2736];
              let p2790 = zp::cat_path(&p2788, &hp2789);
              let p2791 = zp::cat_path(b"\x00\x00\x00\x19", &p2790);
              let mut s2783 = zp::Space::new();
              {
                let mut wz2784 = s2783.write_zipper();
                wz2784.descend_to(&p2791);
                wz2784.set_val(());
                wz2784.ascend((&p2791).len());
                wz2784.join_map_into(q2729.clone());
              }
              for h2737 in (rz2733.child_mask()).iter() {
                rt.tick();
                rz2733.descend_to_byte(h2737);
                let hp2778 = [h2737];
                for h2738 in (rz2733.child_mask()).iter() {
                  rt.tick();
                  rz2733.descend_to_byte(h2738);
                  let hp2779 = [h2738];
                  for h2739 in (rz2733.child_mask()).iter() {
                    rt.tick();
                    rz2733.descend_to_byte(h2739);
                    let hp2780 = [h2739];
                    for h2740 in (rz2733.child_mask()).iter() {
                      rt.tick();
                      rz2733.descend_to_byte(h2740);
                      let hp2781 = [h2740];
                      let p2782 = [0x00, 0x00, 0x00, 0x1a, h2737, h2738, h2739, h2740];
                      let mut s2776 = zp::Space::new();
                      {
                        let mut wz2777 = s2776.write_zipper();
                        wz2777.descend_to(&p2782);
                        wz2777.set_val(());
                        wz2777.ascend(8);
                        wz2777.join_map_into(s2783.clone());
                      }
                      for h2741 in (rz2733.child_mask()).iter() {
                        rt.tick();
                        rz2733.descend_to_byte(h2741);
                        let hp2771 = [h2741];
                        for h2742 in (rz2733.child_mask()).iter() {
                          rt.tick();
                          rz2733.descend_to_byte(h2742);
                          let hp2772 = [h2742];
                          for h2743 in (rz2733.child_mask()).iter() {
                            rt.tick();
                            rz2733.descend_to_byte(h2743);
                            let hp2773 = [h2743];
                            for h2744 in (rz2733.child_mask()).iter() {
                              rt.tick();
                              rz2733.descend_to_byte(h2744);
                              let hp2774 = [h2744];
                              let p2775 = [0x00, 0x00, 0x00, 0x1b, h2741, h2742, h2743, h2744];
                              let mut s2769 = zp::Space::new();
                              {
                                let mut wz2770 = s2769.write_zipper();
                                wz2770.descend_to(&p2775);
                                wz2770.set_val(());
                                wz2770.ascend(8);
                                wz2770.join_map_into(s2776.clone());
                              }
                              for h2745 in (rz2733.child_mask()).iter() {
                                rt.tick();
                                rz2733.descend_to_byte(h2745);
                                let hp2764 = [h2745];
                                for h2746 in (rz2733.child_mask()).iter() {
                                  rt.tick();
                                  rz2733.descend_to_byte(h2746);
                                  let hp2765 = [h2746];
                                  for h2747 in (rz2733.child_mask()).iter() {
                                    rt.tick();
                                    rz2733.descend_to_byte(h2747);
                                    let hp2766 = [h2747];
                                    for h2748 in (rz2733.child_mask()).iter() {
                                      rt.tick();
                                      rz2733.descend_to_byte(h2748);
                                      let hp2767 = [h2748];
                                      let p2768 = [0x00, 0x00, 0x00, 0x1c, h2745, h2746, h2747, h2748];
                                      let mut s2762 = zp::Space::new();
                                      {
                                        let mut wz2763 = s2762.write_zipper();
                                        wz2763.descend_to(&p2768);
                                        wz2763.set_val(());
                                        wz2763.ascend(8);
                                        wz2763.join_map_into(s2769.clone());
                                      }
                                      for h2749 in (rz2733.child_mask()).iter() {
                                        rt.tick();
                                        rz2733.descend_to_byte(h2749);
                                        let hp2757 = [h2749];
                                        for h2750 in (rz2733.child_mask()).iter() {
                                          rt.tick();
                                          rz2733.descend_to_byte(h2750);
                                          let hp2758 = [h2750];
                                          for h2751 in (rz2733.child_mask()).iter() {
                                            rt.tick();
                                            rz2733.descend_to_byte(h2751);
                                            let hp2759 = [h2751];
                                            for h2752 in (rz2733.child_mask()).iter() {
                                              rt.tick();
                                              rz2733.descend_to_byte(h2752);
                                              let s2753 = rz2733.make_map();
                                              let hp2760 = [h2752];
                                              let p2761 = [0x00, 0x00, 0x00, 0x1d, h2749, h2750, h2751, h2752];
                                              let mut s2755 = zp::Space::new();
                                              {
                                                let mut wz2756 = s2755.write_zipper();
                                                wz2756.descend_to(&p2761);
                                                wz2756.set_val(());
                                                wz2756.ascend(8);
                                                wz2756.join_map_into(s2762.clone());
                                              }
                                              let s2881 = f2793(rt, &s2753, &s2755);
                                              wz2732.join_map_into(s2881);
                                              rz2733.ascend_byte();
                                            }
                                            rz2733.ascend_byte();
                                          }
                                          rz2733.ascend_byte();
                                        }
                                        rz2733.ascend_byte();
                                      }
                                      rz2733.ascend_byte();
                                    }
                                    rz2733.ascend_byte();
                                  }
                                  rz2733.ascend_byte();
                                }
                                rz2733.ascend_byte();
                              }
                              rz2733.ascend_byte();
                            }
                            rz2733.ascend_byte();
                          }
                          rz2733.ascend_byte();
                        }
                        rz2733.ascend_byte();
                      }
                      rz2733.ascend_byte();
                    }
                    rz2733.ascend_byte();
                  }
                  rz2733.ascend_byte();
                }
                rz2733.ascend_byte();
              }
              rz2733.ascend_byte();
            }
            rz2733.ascend_byte();
          }
          rz2733.ascend_byte();
        }
      }
    }
    s2731
}

fn f3047(rt: &mut zp::Rt, q3013: &zp::Space, q3017: &[u8], q3046: &zp::Space) -> zp::Space {
    let mut s3048 = zp::Space::new();
    {
      let mut wz3049 = s3048.write_zipper();
      {
        let mut rz3050 = q3013.read_zipper();
        for h3051 in (rz3050.child_mask()).iter() {
          rt.tick();
          rz3050.descend_to_byte(h3051);
          let hp3073 = [h3051];
          let p3074 = zp::cat_path(q3017, &hp3073);
          let p3075 = zp::cat_path(b"\x00\x00\x00\x14", &p3074);
          let mut s3071 = zp::Space::new();
          {
            let mut wz3072 = s3071.write_zipper();
            wz3072.descend_to(&p3075);
            wz3072.set_val(());
            wz3072.ascend((&p3075).len());
            wz3072.join_map_into(q3046.clone());
          }
          for h3052 in (rz3050.child_mask()).iter() {
            rt.tick();
            rz3050.descend_to_byte(h3052);
            let hp3066 = [h3052];
            for h3053 in (rz3050.child_mask()).iter() {
              rt.tick();
              rz3050.descend_to_byte(h3053);
              let hp3067 = [h3053];
              for h3054 in (rz3050.child_mask()).iter() {
                rt.tick();
                rz3050.descend_to_byte(h3054);
                let hp3068 = [h3054];
                for h3055 in (rz3050.child_mask()).iter() {
                  rt.tick();
                  rz3050.descend_to_byte(h3055);
                  for h3056 in (rz3050.child_mask()).iter() {
                    rt.tick();
                    rz3050.descend_to_byte(h3056);
                    let hp3060 = [h3056];
                    for h3057 in (rz3050.child_mask()).iter() {
                      rt.tick();
                      rz3050.descend_to_byte(h3057);
                      let hp3061 = [h3057];
                      for h3058 in (rz3050.child_mask()).iter() {
                        rt.tick();
                        rz3050.descend_to_byte(h3058);
                        let hp3062 = [h3058];
                        for h3059 in (rz3050.child_mask()).iter() {
                          rt.tick();
                          let hp3063 = [h3059];
                          let p3064 = [h3056, h3057, h3058, h3059];
                          let p3065 = [0x00, 0x00, 0x00, 0x17, h3056, h3057, h3058, h3059];
                          wz3049.descend_to(&p3065);
                          wz3049.set_val(());
                          wz3049.ascend(8);
                        }
                        rz3050.ascend_byte();
                      }
                      rz3050.ascend_byte();
                    }
                    rz3050.ascend_byte();
                  }
                  let hp3069 = [h3055];
                  if !(rz3050.child_mask()).is_empty_mask() {
                    let p3070 = [0x00, 0x00, 0x00, 0x16, h3052, h3053, h3054, h3055];
                    wz3049.descend_to(&p3070);
                    wz3049.set_val(());
                    wz3049.ascend(8);
                    wz3049.join_map_into(s3071.clone());
                  }
                  rz3050.ascend_byte();
                }
                rz3050.ascend_byte();
              }
              rz3050.ascend_byte();
            }
            rz3050.ascend_byte();
          }
          rz3050.ascend_byte();
        }
      }
    }
    s3048
}

fn f2989(rt: &mut zp::Rt, q2950: &zp::Space, q2988: &zp::Space) -> zp::Space {
    let mut s2990 = zp::Space::new();
    {
      let mut wz2991 = s2990.write_zipper();
      {
        let mut rz2992 = q2950.read_zipper();
        for h2993 in (rz2992.child_mask()).iter() {
          rt.tick();
          rz2992.descend_to_byte(h2993);
          let hp3041 = [h2993];
          for h2994 in (rz2992.child_mask()).iter() {
            rt.tick();
            rz2992.descend_to_byte(h2994);
            let hp3042 = [h2994];
            for h2995 in (rz2992.child_mask()).iter() {
              rt.tick();
              rz2992.descend_to_byte(h2995);
              let hp3043 = [h2995];
              for h2996 in (rz2992.child_mask()).iter() {
                rt.tick();
                rz2992.descend_to_byte(h2996);
                let hp3044 = [h2996];
                let p3045 = [0x00, 0x00, 0x00, 0x1e, h2993, h2994, h2995, h2996];
                let mut s3039 = zp::Space::new();
                {
                  let mut wz3040 = s3039.write_zipper();
                  wz3040.descend_to(&p3045);
                  wz3040.set_val(());
                  wz3040.ascend(8);
                  wz3040.join_map_into(q2988.clone());
                }
                for h2997 in (rz2992.child_mask()).iter() {
                  rt.tick();
                  rz2992.descend_to_byte(h2997);
                  let hp3034 = [h2997];
                  for h2998 in (rz2992.child_mask()).iter() {
                    rt.tick();
                    rz2992.descend_to_byte(h2998);
                    let hp3035 = [h2998];
                    for h2999 in (rz2992.child_mask()).iter() {
                      rt.tick();
                      rz2992.descend_to_byte(h2999);
                      let hp3036 = [h2999];
                      for h3000 in (rz2992.child_mask()).iter() {
                        rt.tick();
                        rz2992.descend_to_byte(h3000);
                        let hp3037 = [h3000];
                        let p3038 = [0x00, 0x00, 0x00, 0x1f, h2997, h2998, h2999, h3000];
                        let mut s3032 = zp::Space::new();
                        {
                          let mut wz3033 = s3032.write_zipper();
                          wz3033.descend_to(&p3038);
                          wz3033.set_val(());
                          wz3033.ascend(8);
                          wz3033.join_map_into(s3039.clone());
                        }
                        for h3001 in (rz2992.child_mask()).iter() {
                          rt.tick();
                          rz2992.descend_to_byte(h3001);
                          let hp3027 = [h3001];
                          for h3002 in (rz2992.child_mask()).iter() {
                            rt.tick();
                            rz2992.descend_to_byte(h3002);
                            let hp3028 = [h3002];
                            for h3003 in (rz2992.child_mask()).iter() {
                              rt.tick();
                              rz2992.descend_to_byte(h3003);
                              let hp3029 = [h3003];
                              for h3004 in (rz2992.child_mask()).iter() {
                                rt.tick();
                                rz2992.descend_to_byte(h3004);
                                let hp3030 = [h3004];
                                let p3031 = [0x00, 0x00, 0x00, 0x12, h3001, h3002, h3003, h3004];
                                let mut s3025 = zp::Space::new();
                                {
                                  let mut wz3026 = s3025.write_zipper();
                                  wz3026.descend_to(&p3031);
                                  wz3026.set_val(());
                                  wz3026.ascend(8);
                                  wz3026.join_map_into(s3032.clone());
                                }
                                for h3005 in (rz2992.child_mask()).iter() {
                                  rt.tick();
                                  rz2992.descend_to_byte(h3005);
                                  let hp3020 = [h3005];
                                  for h3006 in (rz2992.child_mask()).iter() {
                                    rt.tick();
                                    rz2992.descend_to_byte(h3006);
                                    let hp3021 = [h3006];
                                    for h3007 in (rz2992.child_mask()).iter() {
                                      rt.tick();
                                      rz2992.descend_to_byte(h3007);
                                      let hp3022 = [h3007];
                                      for h3008 in (rz2992.child_mask()).iter() {
                                        rt.tick();
                                        rz2992.descend_to_byte(h3008);
                                        let hp3023 = [h3008];
                                        let p3024 = [0x00, 0x00, 0x00, 0x13, h3005, h3006, h3007, h3008];
                                        let mut s3018 = zp::Space::new();
                                        {
                                          let mut wz3019 = s3018.write_zipper();
                                          wz3019.descend_to(&p3024);
                                          wz3019.set_val(());
                                          wz3019.ascend(8);
                                          wz3019.join_map_into(s3025.clone());
                                        }
                                        for h3009 in (rz2992.child_mask()).iter() {
                                          rt.tick();
                                          rz2992.descend_to_byte(h3009);
                                          let hp3014 = [h3009];
                                          for h3010 in (rz2992.child_mask()).iter() {
                                            rt.tick();
                                            rz2992.descend_to_byte(h3010);
                                            let hp3015 = [h3010];
                                            for h3011 in (rz2992.child_mask()).iter() {
                                              rt.tick();
                                              rz2992.descend_to_byte(h3011);
                                              let s3012 = rz2992.make_map();
                                              let hp3016 = [h3011];
                                              let s3076 = f3047(rt, &s3012, &rz2992.path()[16..19], &s3018);
                                              wz2991.join_map_into(s3076);
                                              rz2992.ascend_byte();
                                            }
                                            rz2992.ascend_byte();
                                          }
                                          rz2992.ascend_byte();
                                        }
                                        rz2992.ascend_byte();
                                      }
                                      rz2992.ascend_byte();
                                    }
                                    rz2992.ascend_byte();
                                  }
                                  rz2992.ascend_byte();
                                }
                                rz2992.ascend_byte();
                              }
                              rz2992.ascend_byte();
                            }
                            rz2992.ascend_byte();
                          }
                          rz2992.ascend_byte();
                        }
                        rz2992.ascend_byte();
                      }
                      rz2992.ascend_byte();
                    }
                    rz2992.ascend_byte();
                  }
                  rz2992.ascend_byte();
                }
                rz2992.ascend_byte();
              }
              rz2992.ascend_byte();
            }
            rz2992.ascend_byte();
          }
          rz2992.ascend_byte();
        }
      }
    }
    s2990
}

fn f2926(rt: &mut zp::Rt, q2901: &zp::Space, q2903: &[u8], q2925: &zp::Space) -> zp::Space {
    let mut s2927 = zp::Space::new();
    {
      let mut wz2928 = s2927.write_zipper();
      {
        let mut rz2929 = q2901.read_zipper();
        for h2930 in (rz2929.child_mask()).iter() {
          rt.tick();
          rz2929.descend_to_byte(h2930);
          let hp2981 = [h2930];
          let p2982 = zp::cat_path(q2903, &hp2981);
          for h2931 in (rz2929.child_mask()).iter() {
            rt.tick();
            rz2929.descend_to_byte(h2931);
            let hp2983 = [h2931];
            let p2984 = zp::cat_path(&p2982, &hp2983);
            for h2932 in (rz2929.child_mask()).iter() {
              rt.tick();
              rz2929.descend_to_byte(h2932);
              let hp2985 = [h2932];
              let p2986 = zp::cat_path(&p2984, &hp2985);
              let p2987 = zp::cat_path(b"\x00\x00\x00\x19", &p2986);
              let mut s2979 = zp::Space::new();
              {
                let mut wz2980 = s2979.write_zipper();
                wz2980.descend_to(&p2987);
                wz2980.set_val(());
                wz2980.ascend((&p2987).len());
                wz2980.join_map_into(q2925.clone());
              }
              for h2933 in (rz2929.child_mask()).iter() {
                rt.tick();
                rz2929.descend_to_byte(h2933);
                let hp2974 = [h2933];
                for h2934 in (rz2929.child_mask()).iter() {
                  rt.tick();
                  rz2929.descend_to_byte(h2934);
                  let hp2975 = [h2934];
                  for h2935 in (rz2929.child_mask()).iter() {
                    rt.tick();
                    rz2929.descend_to_byte(h2935);
                    let hp2976 = [h2935];
                    for h2936 in (rz2929.child_mask()).iter() {
                      rt.tick();
                      rz2929.descend_to_byte(h2936);
                      let hp2977 = [h2936];
                      let p2978 = [0x00, 0x00, 0x00, 0x1a, h2933, h2934, h2935, h2936];
                      let mut s2972 = zp::Space::new();
                      {
                        let mut wz2973 = s2972.write_zipper();
                        wz2973.descend_to(&p2978);
                        wz2973.set_val(());
                        wz2973.ascend(8);
                        wz2973.join_map_into(s2979.clone());
                      }
                      for h2937 in (rz2929.child_mask()).iter() {
                        rt.tick();
                        rz2929.descend_to_byte(h2937);
                        let hp2967 = [h2937];
                        for h2938 in (rz2929.child_mask()).iter() {
                          rt.tick();
                          rz2929.descend_to_byte(h2938);
                          let hp2968 = [h2938];
                          for h2939 in (rz2929.child_mask()).iter() {
                            rt.tick();
                            rz2929.descend_to_byte(h2939);
                            let hp2969 = [h2939];
                            for h2940 in (rz2929.child_mask()).iter() {
                              rt.tick();
                              rz2929.descend_to_byte(h2940);
                              let hp2970 = [h2940];
                              let p2971 = [0x00, 0x00, 0x00, 0x1b, h2937, h2938, h2939, h2940];
                              let mut s2965 = zp::Space::new();
                              {
                                let mut wz2966 = s2965.write_zipper();
                                wz2966.descend_to(&p2971);
                                wz2966.set_val(());
                                wz2966.ascend(8);
                                wz2966.join_map_into(s2972.clone());
                              }
                              for h2941 in (rz2929.child_mask()).iter() {
                                rt.tick();
                                rz2929.descend_to_byte(h2941);
                                let hp2960 = [h2941];
                                for h2942 in (rz2929.child_mask()).iter() {
                                  rt.tick();
                                  rz2929.descend_to_byte(h2942);
                                  let hp2961 = [h2942];
                                  for h2943 in (rz2929.child_mask()).iter() {
                                    rt.tick();
                                    rz2929.descend_to_byte(h2943);
                                    let hp2962 = [h2943];
                                    for h2944 in (rz2929.child_mask()).iter() {
                                      rt.tick();
                                      rz2929.descend_to_byte(h2944);
                                      let hp2963 = [h2944];
                                      let p2964 = [0x00, 0x00, 0x00, 0x1c, h2941, h2942, h2943, h2944];
                                      let mut s2958 = zp::Space::new();
                                      {
                                        let mut wz2959 = s2958.write_zipper();
                                        wz2959.descend_to(&p2964);
                                        wz2959.set_val(());
                                        wz2959.ascend(8);
                                        wz2959.join_map_into(s2965.clone());
                                      }
                                      for h2945 in (rz2929.child_mask()).iter() {
                                        rt.tick();
                                        rz2929.descend_to_byte(h2945);
                                        let hp2953 = [h2945];
                                        for h2946 in (rz2929.child_mask()).iter() {
                                          rt.tick();
                                          rz2929.descend_to_byte(h2946);
                                          let hp2954 = [h2946];
                                          for h2947 in (rz2929.child_mask()).iter() {
                                            rt.tick();
                                            rz2929.descend_to_byte(h2947);
                                            let hp2955 = [h2947];
                                            for h2948 in (rz2929.child_mask()).iter() {
                                              rt.tick();
                                              rz2929.descend_to_byte(h2948);
                                              let s2949 = rz2929.make_map();
                                              let hp2956 = [h2948];
                                              let p2957 = [0x00, 0x00, 0x00, 0x1d, h2945, h2946, h2947, h2948];
                                              let mut s2951 = zp::Space::new();
                                              {
                                                let mut wz2952 = s2951.write_zipper();
                                                wz2952.descend_to(&p2957);
                                                wz2952.set_val(());
                                                wz2952.ascend(8);
                                                wz2952.join_map_into(s2958.clone());
                                              }
                                              let s3077 = f2989(rt, &s2949, &s2951);
                                              wz2928.join_map_into(s3077);
                                              rz2929.ascend_byte();
                                            }
                                            rz2929.ascend_byte();
                                          }
                                          rz2929.ascend_byte();
                                        }
                                        rz2929.ascend_byte();
                                      }
                                      rz2929.ascend_byte();
                                    }
                                    rz2929.ascend_byte();
                                  }
                                  rz2929.ascend_byte();
                                }
                                rz2929.ascend_byte();
                              }
                              rz2929.ascend_byte();
                            }
                            rz2929.ascend_byte();
                          }
                          rz2929.ascend_byte();
                        }
                        rz2929.ascend_byte();
                      }
                      rz2929.ascend_byte();
                    }
                    rz2929.ascend_byte();
                  }
                  rz2929.ascend_byte();
                }
                rz2929.ascend_byte();
              }
              rz2929.ascend_byte();
            }
            rz2929.ascend_byte();
          }
          rz2929.ascend_byte();
        }
      }
    }
    s2927
}

fn f3243(rt: &mut zp::Rt, q3209: &zp::Space, q3213: &[u8], q3242: &zp::Space) -> zp::Space {
    let mut s3244 = zp::Space::new();
    {
      let mut wz3245 = s3244.write_zipper();
      {
        let mut rz3246 = q3209.read_zipper();
        for h3247 in (rz3246.child_mask()).iter() {
          rt.tick();
          rz3246.descend_to_byte(h3247);
          let hp3269 = [h3247];
          let p3270 = zp::cat_path(q3213, &hp3269);
          let p3271 = zp::cat_path(b"\x00\x00\x00\x14", &p3270);
          let mut s3267 = zp::Space::new();
          {
            let mut wz3268 = s3267.write_zipper();
            wz3268.descend_to(&p3271);
            wz3268.set_val(());
            wz3268.ascend((&p3271).len());
            wz3268.join_map_into(q3242.clone());
          }
          for h3248 in (rz3246.child_mask()).iter() {
            rt.tick();
            rz3246.descend_to_byte(h3248);
            let hp3262 = [h3248];
            for h3249 in (rz3246.child_mask()).iter() {
              rt.tick();
              rz3246.descend_to_byte(h3249);
              let hp3263 = [h3249];
              for h3250 in (rz3246.child_mask()).iter() {
                rt.tick();
                rz3246.descend_to_byte(h3250);
                let hp3264 = [h3250];
                for h3251 in (rz3246.child_mask()).iter() {
                  rt.tick();
                  rz3246.descend_to_byte(h3251);
                  for h3252 in (rz3246.child_mask()).iter() {
                    rt.tick();
                    rz3246.descend_to_byte(h3252);
                    let hp3256 = [h3252];
                    for h3253 in (rz3246.child_mask()).iter() {
                      rt.tick();
                      rz3246.descend_to_byte(h3253);
                      let hp3257 = [h3253];
                      for h3254 in (rz3246.child_mask()).iter() {
                        rt.tick();
                        rz3246.descend_to_byte(h3254);
                        let hp3258 = [h3254];
                        for h3255 in (rz3246.child_mask()).iter() {
                          rt.tick();
                          let hp3259 = [h3255];
                          let p3260 = [h3252, h3253, h3254, h3255];
                          let p3261 = [0x00, 0x00, 0x00, 0x17, h3252, h3253, h3254, h3255];
                          wz3245.descend_to(&p3261);
                          wz3245.set_val(());
                          wz3245.ascend(8);
                        }
                        rz3246.ascend_byte();
                      }
                      rz3246.ascend_byte();
                    }
                    rz3246.ascend_byte();
                  }
                  let hp3265 = [h3251];
                  if !(rz3246.child_mask()).is_empty_mask() {
                    let p3266 = [0x00, 0x00, 0x00, 0x15, h3248, h3249, h3250, h3251];
                    wz3245.descend_to(&p3266);
                    wz3245.set_val(());
                    wz3245.ascend(8);
                    wz3245.join_map_into(s3267.clone());
                  }
                  rz3246.ascend_byte();
                }
                rz3246.ascend_byte();
              }
              rz3246.ascend_byte();
            }
            rz3246.ascend_byte();
          }
          rz3246.ascend_byte();
        }
      }
    }
    s3244
}

fn f3185(rt: &mut zp::Rt, q3146: &zp::Space, q3184: &zp::Space) -> zp::Space {
    let mut s3186 = zp::Space::new();
    {
      let mut wz3187 = s3186.write_zipper();
      {
        let mut rz3188 = q3146.read_zipper();
        for h3189 in (rz3188.child_mask()).iter() {
          rt.tick();
          rz3188.descend_to_byte(h3189);
          let hp3237 = [h3189];
          for h3190 in (rz3188.child_mask()).iter() {
            rt.tick();
            rz3188.descend_to_byte(h3190);
            let hp3238 = [h3190];
            for h3191 in (rz3188.child_mask()).iter() {
              rt.tick();
              rz3188.descend_to_byte(h3191);
              let hp3239 = [h3191];
              for h3192 in (rz3188.child_mask()).iter() {
                rt.tick();
                rz3188.descend_to_byte(h3192);
                let hp3240 = [h3192];
                let p3241 = [0x00, 0x00, 0x00, 0x1e, h3189, h3190, h3191, h3192];
                let mut s3235 = zp::Space::new();
                {
                  let mut wz3236 = s3235.write_zipper();
                  wz3236.descend_to(&p3241);
                  wz3236.set_val(());
                  wz3236.ascend(8);
                  wz3236.join_map_into(q3184.clone());
                }
                for h3193 in (rz3188.child_mask()).iter() {
                  rt.tick();
                  rz3188.descend_to_byte(h3193);
                  let hp3230 = [h3193];
                  for h3194 in (rz3188.child_mask()).iter() {
                    rt.tick();
                    rz3188.descend_to_byte(h3194);
                    let hp3231 = [h3194];
                    for h3195 in (rz3188.child_mask()).iter() {
                      rt.tick();
                      rz3188.descend_to_byte(h3195);
                      let hp3232 = [h3195];
                      for h3196 in (rz3188.child_mask()).iter() {
                        rt.tick();
                        rz3188.descend_to_byte(h3196);
                        let hp3233 = [h3196];
                        let p3234 = [0x00, 0x00, 0x00, 0x1f, h3193, h3194, h3195, h3196];
                        let mut s3228 = zp::Space::new();
                        {
                          let mut wz3229 = s3228.write_zipper();
                          wz3229.descend_to(&p3234);
                          wz3229.set_val(());
                          wz3229.ascend(8);
                          wz3229.join_map_into(s3235.clone());
                        }
                        for h3197 in (rz3188.child_mask()).iter() {
                          rt.tick();
                          rz3188.descend_to_byte(h3197);
                          let hp3223 = [h3197];
                          for h3198 in (rz3188.child_mask()).iter() {
                            rt.tick();
                            rz3188.descend_to_byte(h3198);
                            let hp3224 = [h3198];
                            for h3199 in (rz3188.child_mask()).iter() {
                              rt.tick();
                              rz3188.descend_to_byte(h3199);
                              let hp3225 = [h3199];
                              for h3200 in (rz3188.child_mask()).iter() {
                                rt.tick();
                                rz3188.descend_to_byte(h3200);
                                let hp3226 = [h3200];
                                let p3227 = [0x00, 0x00, 0x00, 0x12, h3197, h3198, h3199, h3200];
                                let mut s3221 = zp::Space::new();
                                {
                                  let mut wz3222 = s3221.write_zipper();
                                  wz3222.descend_to(&p3227);
                                  wz3222.set_val(());
                                  wz3222.ascend(8);
                                  wz3222.join_map_into(s3228.clone());
                                }
                                for h3201 in (rz3188.child_mask()).iter() {
                                  rt.tick();
                                  rz3188.descend_to_byte(h3201);
                                  let hp3216 = [h3201];
                                  for h3202 in (rz3188.child_mask()).iter() {
                                    rt.tick();
                                    rz3188.descend_to_byte(h3202);
                                    let hp3217 = [h3202];
                                    for h3203 in (rz3188.child_mask()).iter() {
                                      rt.tick();
                                      rz3188.descend_to_byte(h3203);
                                      let hp3218 = [h3203];
                                      for h3204 in (rz3188.child_mask()).iter() {
                                        rt.tick();
                                        rz3188.descend_to_byte(h3204);
                                        let hp3219 = [h3204];
                                        let p3220 = [0x00, 0x00, 0x00, 0x13, h3201, h3202, h3203, h3204];
                                        let mut s3214 = zp::Space::new();
                                        {
                                          let mut wz3215 = s3214.write_zipper();
                                          wz3215.descend_to(&p3220);
                                          wz3215.set_val(());
                                          wz3215.ascend(8);
                                          wz3215.join_map_into(s3221.clone());
                                        }
                                        for h3205 in (rz3188.child_mask()).iter() {
                                          rt.tick();
                                          rz3188.descend_to_byte(h3205);
                                          let hp3210 = [h3205];
                                          for h3206 in (rz3188.child_mask()).iter() {
                                            rt.tick();
                                            rz3188.descend_to_byte(h3206);
                                            let hp3211 = [h3206];
                                            for h3207 in (rz3188.child_mask()).iter() {
                                              rt.tick();
                                              rz3188.descend_to_byte(h3207);
                                              let s3208 = rz3188.make_map();
                                              let hp3212 = [h3207];
                                              let s3272 = f3243(rt, &s3208, &rz3188.path()[16..19], &s3214);
                                              wz3187.join_map_into(s3272);
                                              rz3188.ascend_byte();
                                            }
                                            rz3188.ascend_byte();
                                          }
                                          rz3188.ascend_byte();
                                        }
                                        rz3188.ascend_byte();
                                      }
                                      rz3188.ascend_byte();
                                    }
                                    rz3188.ascend_byte();
                                  }
                                  rz3188.ascend_byte();
                                }
                                rz3188.ascend_byte();
                              }
                              rz3188.ascend_byte();
                            }
                            rz3188.ascend_byte();
                          }
                          rz3188.ascend_byte();
                        }
                        rz3188.ascend_byte();
                      }
                      rz3188.ascend_byte();
                    }
                    rz3188.ascend_byte();
                  }
                  rz3188.ascend_byte();
                }
                rz3188.ascend_byte();
              }
              rz3188.ascend_byte();
            }
            rz3188.ascend_byte();
          }
          rz3188.ascend_byte();
        }
      }
    }
    s3186
}

fn f3122(rt: &mut zp::Rt, q3097: &zp::Space, q3099: &[u8], q3121: &zp::Space) -> zp::Space {
    let mut s3123 = zp::Space::new();
    {
      let mut wz3124 = s3123.write_zipper();
      {
        let mut rz3125 = q3097.read_zipper();
        for h3126 in (rz3125.child_mask()).iter() {
          rt.tick();
          rz3125.descend_to_byte(h3126);
          let hp3177 = [h3126];
          let p3178 = zp::cat_path(q3099, &hp3177);
          for h3127 in (rz3125.child_mask()).iter() {
            rt.tick();
            rz3125.descend_to_byte(h3127);
            let hp3179 = [h3127];
            let p3180 = zp::cat_path(&p3178, &hp3179);
            for h3128 in (rz3125.child_mask()).iter() {
              rt.tick();
              rz3125.descend_to_byte(h3128);
              let hp3181 = [h3128];
              let p3182 = zp::cat_path(&p3180, &hp3181);
              let p3183 = zp::cat_path(b"\x00\x00\x00\x19", &p3182);
              let mut s3175 = zp::Space::new();
              {
                let mut wz3176 = s3175.write_zipper();
                wz3176.descend_to(&p3183);
                wz3176.set_val(());
                wz3176.ascend((&p3183).len());
                wz3176.join_map_into(q3121.clone());
              }
              for h3129 in (rz3125.child_mask()).iter() {
                rt.tick();
                rz3125.descend_to_byte(h3129);
                let hp3170 = [h3129];
                for h3130 in (rz3125.child_mask()).iter() {
                  rt.tick();
                  rz3125.descend_to_byte(h3130);
                  let hp3171 = [h3130];
                  for h3131 in (rz3125.child_mask()).iter() {
                    rt.tick();
                    rz3125.descend_to_byte(h3131);
                    let hp3172 = [h3131];
                    for h3132 in (rz3125.child_mask()).iter() {
                      rt.tick();
                      rz3125.descend_to_byte(h3132);
                      let hp3173 = [h3132];
                      let p3174 = [0x00, 0x00, 0x00, 0x1a, h3129, h3130, h3131, h3132];
                      let mut s3168 = zp::Space::new();
                      {
                        let mut wz3169 = s3168.write_zipper();
                        wz3169.descend_to(&p3174);
                        wz3169.set_val(());
                        wz3169.ascend(8);
                        wz3169.join_map_into(s3175.clone());
                      }
                      for h3133 in (rz3125.child_mask()).iter() {
                        rt.tick();
                        rz3125.descend_to_byte(h3133);
                        let hp3163 = [h3133];
                        for h3134 in (rz3125.child_mask()).iter() {
                          rt.tick();
                          rz3125.descend_to_byte(h3134);
                          let hp3164 = [h3134];
                          for h3135 in (rz3125.child_mask()).iter() {
                            rt.tick();
                            rz3125.descend_to_byte(h3135);
                            let hp3165 = [h3135];
                            for h3136 in (rz3125.child_mask()).iter() {
                              rt.tick();
                              rz3125.descend_to_byte(h3136);
                              let hp3166 = [h3136];
                              let p3167 = [0x00, 0x00, 0x00, 0x1b, h3133, h3134, h3135, h3136];
                              let mut s3161 = zp::Space::new();
                              {
                                let mut wz3162 = s3161.write_zipper();
                                wz3162.descend_to(&p3167);
                                wz3162.set_val(());
                                wz3162.ascend(8);
                                wz3162.join_map_into(s3168.clone());
                              }
                              for h3137 in (rz3125.child_mask()).iter() {
                                rt.tick();
                                rz3125.descend_to_byte(h3137);
                                let hp3156 = [h3137];
                                for h3138 in (rz3125.child_mask()).iter() {
                                  rt.tick();
                                  rz3125.descend_to_byte(h3138);
                                  let hp3157 = [h3138];
                                  for h3139 in (rz3125.child_mask()).iter() {
                                    rt.tick();
                                    rz3125.descend_to_byte(h3139);
                                    let hp3158 = [h3139];
                                    for h3140 in (rz3125.child_mask()).iter() {
                                      rt.tick();
                                      rz3125.descend_to_byte(h3140);
                                      let hp3159 = [h3140];
                                      let p3160 = [0x00, 0x00, 0x00, 0x1c, h3137, h3138, h3139, h3140];
                                      let mut s3154 = zp::Space::new();
                                      {
                                        let mut wz3155 = s3154.write_zipper();
                                        wz3155.descend_to(&p3160);
                                        wz3155.set_val(());
                                        wz3155.ascend(8);
                                        wz3155.join_map_into(s3161.clone());
                                      }
                                      for h3141 in (rz3125.child_mask()).iter() {
                                        rt.tick();
                                        rz3125.descend_to_byte(h3141);
                                        let hp3149 = [h3141];
                                        for h3142 in (rz3125.child_mask()).iter() {
                                          rt.tick();
                                          rz3125.descend_to_byte(h3142);
                                          let hp3150 = [h3142];
                                          for h3143 in (rz3125.child_mask()).iter() {
                                            rt.tick();
                                            rz3125.descend_to_byte(h3143);
                                            let hp3151 = [h3143];
                                            for h3144 in (rz3125.child_mask()).iter() {
                                              rt.tick();
                                              rz3125.descend_to_byte(h3144);
                                              let s3145 = rz3125.make_map();
                                              let hp3152 = [h3144];
                                              let p3153 = [0x00, 0x00, 0x00, 0x1d, h3141, h3142, h3143, h3144];
                                              let mut s3147 = zp::Space::new();
                                              {
                                                let mut wz3148 = s3147.write_zipper();
                                                wz3148.descend_to(&p3153);
                                                wz3148.set_val(());
                                                wz3148.ascend(8);
                                                wz3148.join_map_into(s3154.clone());
                                              }
                                              let s3273 = f3185(rt, &s3145, &s3147);
                                              wz3124.join_map_into(s3273);
                                              rz3125.ascend_byte();
                                            }
                                            rz3125.ascend_byte();
                                          }
                                          rz3125.ascend_byte();
                                        }
                                        rz3125.ascend_byte();
                                      }
                                      rz3125.ascend_byte();
                                    }
                                    rz3125.ascend_byte();
                                  }
                                  rz3125.ascend_byte();
                                }
                                rz3125.ascend_byte();
                              }
                              rz3125.ascend_byte();
                            }
                            rz3125.ascend_byte();
                          }
                          rz3125.ascend_byte();
                        }
                        rz3125.ascend_byte();
                      }
                      rz3125.ascend_byte();
                    }
                    rz3125.ascend_byte();
                  }
                  rz3125.ascend_byte();
                }
                rz3125.ascend_byte();
              }
              rz3125.ascend_byte();
            }
            rz3125.ascend_byte();
          }
          rz3125.ascend_byte();
        }
      }
    }
    s3123
}

fn f3439(rt: &mut zp::Rt, q3405: &zp::Space, q3409: &[u8], q3438: &zp::Space) -> zp::Space {
    let mut s3440 = zp::Space::new();
    {
      let mut wz3441 = s3440.write_zipper();
      {
        let mut rz3442 = q3405.read_zipper();
        for h3443 in (rz3442.child_mask()).iter() {
          rt.tick();
          rz3442.descend_to_byte(h3443);
          let hp3465 = [h3443];
          let p3466 = zp::cat_path(q3409, &hp3465);
          let p3467 = zp::cat_path(b"\x00\x00\x00\x14", &p3466);
          let mut s3463 = zp::Space::new();
          {
            let mut wz3464 = s3463.write_zipper();
            wz3464.descend_to(&p3467);
            wz3464.set_val(());
            wz3464.ascend((&p3467).len());
            wz3464.join_map_into(q3438.clone());
          }
          for h3444 in (rz3442.child_mask()).iter() {
            rt.tick();
            rz3442.descend_to_byte(h3444);
            let hp3458 = [h3444];
            for h3445 in (rz3442.child_mask()).iter() {
              rt.tick();
              rz3442.descend_to_byte(h3445);
              let hp3459 = [h3445];
              for h3446 in (rz3442.child_mask()).iter() {
                rt.tick();
                rz3442.descend_to_byte(h3446);
                let hp3460 = [h3446];
                for h3447 in (rz3442.child_mask()).iter() {
                  rt.tick();
                  rz3442.descend_to_byte(h3447);
                  for h3448 in (rz3442.child_mask()).iter() {
                    rt.tick();
                    rz3442.descend_to_byte(h3448);
                    let hp3452 = [h3448];
                    for h3449 in (rz3442.child_mask()).iter() {
                      rt.tick();
                      rz3442.descend_to_byte(h3449);
                      let hp3453 = [h3449];
                      for h3450 in (rz3442.child_mask()).iter() {
                        rt.tick();
                        rz3442.descend_to_byte(h3450);
                        let hp3454 = [h3450];
                        for h3451 in (rz3442.child_mask()).iter() {
                          rt.tick();
                          let hp3455 = [h3451];
                          let p3456 = [h3448, h3449, h3450, h3451];
                          let p3457 = [0x00, 0x00, 0x00, 0x16, h3448, h3449, h3450, h3451];
                          wz3441.descend_to(&p3457);
                          wz3441.set_val(());
                          wz3441.ascend(8);
                        }
                        rz3442.ascend_byte();
                      }
                      rz3442.ascend_byte();
                    }
                    rz3442.ascend_byte();
                  }
                  let hp3461 = [h3447];
                  if !(rz3442.child_mask()).is_empty_mask() {
                    let p3462 = [0x00, 0x00, 0x00, 0x15, h3444, h3445, h3446, h3447];
                    wz3441.descend_to(&p3462);
                    wz3441.set_val(());
                    wz3441.ascend(8);
                    wz3441.join_map_into(s3463.clone());
                  }
                  rz3442.ascend_byte();
                }
                rz3442.ascend_byte();
              }
              rz3442.ascend_byte();
            }
            rz3442.ascend_byte();
          }
          rz3442.ascend_byte();
        }
      }
    }
    s3440
}

fn f3381(rt: &mut zp::Rt, q3342: &zp::Space, q3380: &zp::Space) -> zp::Space {
    let mut s3382 = zp::Space::new();
    {
      let mut wz3383 = s3382.write_zipper();
      {
        let mut rz3384 = q3342.read_zipper();
        for h3385 in (rz3384.child_mask()).iter() {
          rt.tick();
          rz3384.descend_to_byte(h3385);
          let hp3433 = [h3385];
          for h3386 in (rz3384.child_mask()).iter() {
            rt.tick();
            rz3384.descend_to_byte(h3386);
            let hp3434 = [h3386];
            for h3387 in (rz3384.child_mask()).iter() {
              rt.tick();
              rz3384.descend_to_byte(h3387);
              let hp3435 = [h3387];
              for h3388 in (rz3384.child_mask()).iter() {
                rt.tick();
                rz3384.descend_to_byte(h3388);
                let hp3436 = [h3388];
                let p3437 = [0x00, 0x00, 0x00, 0x1e, h3385, h3386, h3387, h3388];
                let mut s3431 = zp::Space::new();
                {
                  let mut wz3432 = s3431.write_zipper();
                  wz3432.descend_to(&p3437);
                  wz3432.set_val(());
                  wz3432.ascend(8);
                  wz3432.join_map_into(q3380.clone());
                }
                for h3389 in (rz3384.child_mask()).iter() {
                  rt.tick();
                  rz3384.descend_to_byte(h3389);
                  let hp3426 = [h3389];
                  for h3390 in (rz3384.child_mask()).iter() {
                    rt.tick();
                    rz3384.descend_to_byte(h3390);
                    let hp3427 = [h3390];
                    for h3391 in (rz3384.child_mask()).iter() {
                      rt.tick();
                      rz3384.descend_to_byte(h3391);
                      let hp3428 = [h3391];
                      for h3392 in (rz3384.child_mask()).iter() {
                        rt.tick();
                        rz3384.descend_to_byte(h3392);
                        let hp3429 = [h3392];
                        let p3430 = [0x00, 0x00, 0x00, 0x1f, h3389, h3390, h3391, h3392];
                        let mut s3424 = zp::Space::new();
                        {
                          let mut wz3425 = s3424.write_zipper();
                          wz3425.descend_to(&p3430);
                          wz3425.set_val(());
                          wz3425.ascend(8);
                          wz3425.join_map_into(s3431.clone());
                        }
                        for h3393 in (rz3384.child_mask()).iter() {
                          rt.tick();
                          rz3384.descend_to_byte(h3393);
                          let hp3419 = [h3393];
                          for h3394 in (rz3384.child_mask()).iter() {
                            rt.tick();
                            rz3384.descend_to_byte(h3394);
                            let hp3420 = [h3394];
                            for h3395 in (rz3384.child_mask()).iter() {
                              rt.tick();
                              rz3384.descend_to_byte(h3395);
                              let hp3421 = [h3395];
                              for h3396 in (rz3384.child_mask()).iter() {
                                rt.tick();
                                rz3384.descend_to_byte(h3396);
                                let hp3422 = [h3396];
                                let p3423 = [0x00, 0x00, 0x00, 0x12, h3393, h3394, h3395, h3396];
                                let mut s3417 = zp::Space::new();
                                {
                                  let mut wz3418 = s3417.write_zipper();
                                  wz3418.descend_to(&p3423);
                                  wz3418.set_val(());
                                  wz3418.ascend(8);
                                  wz3418.join_map_into(s3424.clone());
                                }
                                for h3397 in (rz3384.child_mask()).iter() {
                                  rt.tick();
                                  rz3384.descend_to_byte(h3397);
                                  let hp3412 = [h3397];
                                  for h3398 in (rz3384.child_mask()).iter() {
                                    rt.tick();
                                    rz3384.descend_to_byte(h3398);
                                    let hp3413 = [h3398];
                                    for h3399 in (rz3384.child_mask()).iter() {
                                      rt.tick();
                                      rz3384.descend_to_byte(h3399);
                                      let hp3414 = [h3399];
                                      for h3400 in (rz3384.child_mask()).iter() {
                                        rt.tick();
                                        rz3384.descend_to_byte(h3400);
                                        let hp3415 = [h3400];
                                        let p3416 = [0x00, 0x00, 0x00, 0x13, h3397, h3398, h3399, h3400];
                                        let mut s3410 = zp::Space::new();
                                        {
                                          let mut wz3411 = s3410.write_zipper();
                                          wz3411.descend_to(&p3416);
                                          wz3411.set_val(());
                                          wz3411.ascend(8);
                                          wz3411.join_map_into(s3417.clone());
                                        }
                                        for h3401 in (rz3384.child_mask()).iter() {
                                          rt.tick();
                                          rz3384.descend_to_byte(h3401);
                                          let hp3406 = [h3401];
                                          for h3402 in (rz3384.child_mask()).iter() {
                                            rt.tick();
                                            rz3384.descend_to_byte(h3402);
                                            let hp3407 = [h3402];
                                            for h3403 in (rz3384.child_mask()).iter() {
                                              rt.tick();
                                              rz3384.descend_to_byte(h3403);
                                              let s3404 = rz3384.make_map();
                                              let hp3408 = [h3403];
                                              let s3468 = f3439(rt, &s3404, &rz3384.path()[16..19], &s3410);
                                              wz3383.join_map_into(s3468);
                                              rz3384.ascend_byte();
                                            }
                                            rz3384.ascend_byte();
                                          }
                                          rz3384.ascend_byte();
                                        }
                                        rz3384.ascend_byte();
                                      }
                                      rz3384.ascend_byte();
                                    }
                                    rz3384.ascend_byte();
                                  }
                                  rz3384.ascend_byte();
                                }
                                rz3384.ascend_byte();
                              }
                              rz3384.ascend_byte();
                            }
                            rz3384.ascend_byte();
                          }
                          rz3384.ascend_byte();
                        }
                        rz3384.ascend_byte();
                      }
                      rz3384.ascend_byte();
                    }
                    rz3384.ascend_byte();
                  }
                  rz3384.ascend_byte();
                }
                rz3384.ascend_byte();
              }
              rz3384.ascend_byte();
            }
            rz3384.ascend_byte();
          }
          rz3384.ascend_byte();
        }
      }
    }
    s3382
}

fn f3318(rt: &mut zp::Rt, q3293: &zp::Space, q3295: &[u8], q3317: &zp::Space) -> zp::Space {
    let mut s3319 = zp::Space::new();
    {
      let mut wz3320 = s3319.write_zipper();
      {
        let mut rz3321 = q3293.read_zipper();
        for h3322 in (rz3321.child_mask()).iter() {
          rt.tick();
          rz3321.descend_to_byte(h3322);
          let hp3373 = [h3322];
          let p3374 = zp::cat_path(q3295, &hp3373);
          for h3323 in (rz3321.child_mask()).iter() {
            rt.tick();
            rz3321.descend_to_byte(h3323);
            let hp3375 = [h3323];
            let p3376 = zp::cat_path(&p3374, &hp3375);
            for h3324 in (rz3321.child_mask()).iter() {
              rt.tick();
              rz3321.descend_to_byte(h3324);
              let hp3377 = [h3324];
              let p3378 = zp::cat_path(&p3376, &hp3377);
              let p3379 = zp::cat_path(b"\x00\x00\x00\x19", &p3378);
              let mut s3371 = zp::Space::new();
              {
                let mut wz3372 = s3371.write_zipper();
                wz3372.descend_to(&p3379);
                wz3372.set_val(());
                wz3372.ascend((&p3379).len());
                wz3372.join_map_into(q3317.clone());
              }
              for h3325 in (rz3321.child_mask()).iter() {
                rt.tick();
                rz3321.descend_to_byte(h3325);
                let hp3366 = [h3325];
                for h3326 in (rz3321.child_mask()).iter() {
                  rt.tick();
                  rz3321.descend_to_byte(h3326);
                  let hp3367 = [h3326];
                  for h3327 in (rz3321.child_mask()).iter() {
                    rt.tick();
                    rz3321.descend_to_byte(h3327);
                    let hp3368 = [h3327];
                    for h3328 in (rz3321.child_mask()).iter() {
                      rt.tick();
                      rz3321.descend_to_byte(h3328);
                      let hp3369 = [h3328];
                      let p3370 = [0x00, 0x00, 0x00, 0x1a, h3325, h3326, h3327, h3328];
                      let mut s3364 = zp::Space::new();
                      {
                        let mut wz3365 = s3364.write_zipper();
                        wz3365.descend_to(&p3370);
                        wz3365.set_val(());
                        wz3365.ascend(8);
                        wz3365.join_map_into(s3371.clone());
                      }
                      for h3329 in (rz3321.child_mask()).iter() {
                        rt.tick();
                        rz3321.descend_to_byte(h3329);
                        let hp3359 = [h3329];
                        for h3330 in (rz3321.child_mask()).iter() {
                          rt.tick();
                          rz3321.descend_to_byte(h3330);
                          let hp3360 = [h3330];
                          for h3331 in (rz3321.child_mask()).iter() {
                            rt.tick();
                            rz3321.descend_to_byte(h3331);
                            let hp3361 = [h3331];
                            for h3332 in (rz3321.child_mask()).iter() {
                              rt.tick();
                              rz3321.descend_to_byte(h3332);
                              let hp3362 = [h3332];
                              let p3363 = [0x00, 0x00, 0x00, 0x1b, h3329, h3330, h3331, h3332];
                              let mut s3357 = zp::Space::new();
                              {
                                let mut wz3358 = s3357.write_zipper();
                                wz3358.descend_to(&p3363);
                                wz3358.set_val(());
                                wz3358.ascend(8);
                                wz3358.join_map_into(s3364.clone());
                              }
                              for h3333 in (rz3321.child_mask()).iter() {
                                rt.tick();
                                rz3321.descend_to_byte(h3333);
                                let hp3352 = [h3333];
                                for h3334 in (rz3321.child_mask()).iter() {
                                  rt.tick();
                                  rz3321.descend_to_byte(h3334);
                                  let hp3353 = [h3334];
                                  for h3335 in (rz3321.child_mask()).iter() {
                                    rt.tick();
                                    rz3321.descend_to_byte(h3335);
                                    let hp3354 = [h3335];
                                    for h3336 in (rz3321.child_mask()).iter() {
                                      rt.tick();
                                      rz3321.descend_to_byte(h3336);
                                      let hp3355 = [h3336];
                                      let p3356 = [0x00, 0x00, 0x00, 0x1c, h3333, h3334, h3335, h3336];
                                      let mut s3350 = zp::Space::new();
                                      {
                                        let mut wz3351 = s3350.write_zipper();
                                        wz3351.descend_to(&p3356);
                                        wz3351.set_val(());
                                        wz3351.ascend(8);
                                        wz3351.join_map_into(s3357.clone());
                                      }
                                      for h3337 in (rz3321.child_mask()).iter() {
                                        rt.tick();
                                        rz3321.descend_to_byte(h3337);
                                        let hp3345 = [h3337];
                                        for h3338 in (rz3321.child_mask()).iter() {
                                          rt.tick();
                                          rz3321.descend_to_byte(h3338);
                                          let hp3346 = [h3338];
                                          for h3339 in (rz3321.child_mask()).iter() {
                                            rt.tick();
                                            rz3321.descend_to_byte(h3339);
                                            let hp3347 = [h3339];
                                            for h3340 in (rz3321.child_mask()).iter() {
                                              rt.tick();
                                              rz3321.descend_to_byte(h3340);
                                              let s3341 = rz3321.make_map();
                                              let hp3348 = [h3340];
                                              let p3349 = [0x00, 0x00, 0x00, 0x1d, h3337, h3338, h3339, h3340];
                                              let mut s3343 = zp::Space::new();
                                              {
                                                let mut wz3344 = s3343.write_zipper();
                                                wz3344.descend_to(&p3349);
                                                wz3344.set_val(());
                                                wz3344.ascend(8);
                                                wz3344.join_map_into(s3350.clone());
                                              }
                                              let s3469 = f3381(rt, &s3341, &s3343);
                                              wz3320.join_map_into(s3469);
                                              rz3321.ascend_byte();
                                            }
                                            rz3321.ascend_byte();
                                          }
                                          rz3321.ascend_byte();
                                        }
                                        rz3321.ascend_byte();
                                      }
                                      rz3321.ascend_byte();
                                    }
                                    rz3321.ascend_byte();
                                  }
                                  rz3321.ascend_byte();
                                }
                                rz3321.ascend_byte();
                              }
                              rz3321.ascend_byte();
                            }
                            rz3321.ascend_byte();
                          }
                          rz3321.ascend_byte();
                        }
                        rz3321.ascend_byte();
                      }
                      rz3321.ascend_byte();
                    }
                    rz3321.ascend_byte();
                  }
                  rz3321.ascend_byte();
                }
                rz3321.ascend_byte();
              }
              rz3321.ascend_byte();
            }
            rz3321.ascend_byte();
          }
          rz3321.ascend_byte();
        }
      }
    }
    s3319
}

fn f312(rt: &mut zp::Rt, q265: &zp::Space, q268: &[u8], q292: &[u8], q293: &zp::Space, q294: &zp::Space, q295: &zp::Space, q296: &zp::Space, q297: &zp::Space, q298: &zp::Space, q299: &zp::Space, q300: &zp::Space, q301: &zp::Space, q302: &zp::Space, q303: &zp::Space, q304: &zp::Space, q305: &zp::Space, q306: &zp::Space, q307: &zp::Space, q308: &zp::Space, q309: &zp::Space, q310: &[u8], q311: &zp::Space) -> zp::Space {
    let mut s313 = zp::Space::new();
    {
      let mut wz314 = s313.write_zipper();
      {
        let mut rz315 = q265.read_zipper();
        for h316 in (rz315.child_mask()).iter() {
          rt.tick();
          rz315.descend_to_byte(h316);
          let hp326 = [h316];
          let p327 = zp::cat_path(q268, &hp326);
          for h317 in (rz315.child_mask()).iter() {
            rt.tick();
            rz315.descend_to_byte(h317);
            let hp328 = [h317];
            let p329 = zp::cat_path(&p327, &hp328);
            let p330 = zp::cat_path(q292, &p329);
            for h318 in (rz315.child_mask()).iter() {
              rt.tick();
              rz315.descend_to_byte(h318);
              let hp331 = [h318];
              for h319 in (rz315.child_mask()).iter() {
                rt.tick();
                rz315.descend_to_byte(h319);
                let hp332 = [h319];
                for h320 in (rz315.child_mask()).iter() {
                  rt.tick();
                  rz315.descend_to_byte(h320);
                  let hp333 = [h320];
                  for h321 in (rz315.child_mask()).iter() {
                    rt.tick();
                    let hp334 = [h321];
                    let p335 = [h318, h319, h320, h321];
                    let p336 = zp::cat_path(&p330, &p335);
                    let s337 = zp::single(&p336);
                    let mut s324 = zp::Space::new();
                    {
                      let mut wz325 = s324.write_zipper();
                      {
                        let mut rz338 = s337.read_zipper();
                        for h339 in (rz338.child_mask()).iter() {
                          rt.tick();
                          rz338.descend_to_byte(h339);
                          let hp372 = [h339];
                          for h340 in (rz338.child_mask()).iter() {
                            rt.tick();
                            rz338.descend_to_byte(h340);
                            let hp373 = [h340];
                            for h341 in (rz338.child_mask()).iter() {
                              rt.tick();
                              rz338.descend_to_byte(h341);
                              let hp374 = [h341];
                              for h342 in (rz338.child_mask()).iter() {
                                rt.tick();
                                rz338.descend_to_byte(h342);
                                let hp375 = [h342];
                                let p376 = [0x00, 0x00, 0x00, 0x11, h339, h340, h341, h342];
                                let mut s370 = zp::Space::new();
                                {
                                  let mut wz371 = s370.write_zipper();
                                  wz371.descend_to(&p376);
                                  wz371.set_val(());
                                  wz371.ascend(8);
                                  wz371.join_map_into(L0.clone());
                                }
                                for h343 in (rz338.child_mask()).iter() {
                                  rt.tick();
                                  rz338.descend_to_byte(h343);
                                  let hp365 = [h343];
                                  for h344 in (rz338.child_mask()).iter() {
                                    rt.tick();
                                    rz338.descend_to_byte(h344);
                                    let hp366 = [h344];
                                    for h345 in (rz338.child_mask()).iter() {
                                      rt.tick();
                                      rz338.descend_to_byte(h345);
                                      let hp367 = [h345];
                                      for h346 in (rz338.child_mask()).iter() {
                                        rt.tick();
                                        rz338.descend_to_byte(h346);
                                        let hp368 = [h346];
                                        let p369 = [0x00, 0x00, 0x00, 0x18, h343, h344, h345, h346];
                                        let mut s363 = zp::Space::new();
                                        {
                                          let mut wz364 = s363.write_zipper();
                                          wz364.descend_to(&p369);
                                          wz364.set_val(());
                                          wz364.ascend(8);
                                          wz364.join_map_into(s370.clone());
                                        }
                                        for h347 in (rz338.child_mask()).iter() {
                                          rt.tick();
                                          rz338.descend_to_byte(h347);
                                          let hp358 = [h347];
                                          for h348 in (rz338.child_mask()).iter() {
                                            rt.tick();
                                            rz338.descend_to_byte(h348);
                                            let hp359 = [h348];
                                            for h349 in (rz338.child_mask()).iter() {
                                              rt.tick();
                                              rz338.descend_to_byte(h349);
                                              let hp360 = [h349];
                                              for h350 in (rz338.child_mask()).iter() {
                                                rt.tick();
                                                rz338.descend_to_byte(h350);
                                                let hp361 = [h350];
                                                let p362 = [0x00, 0x00, 0x00, 0x19, h347, h348, h349, h350];
                                                let mut s356 = zp::Space::new();
                                                {
                                                  let mut wz357 = s356.write_zipper();
                                                wz357.descend_to(&p362);
                                                wz357.set_val(());
                                                wz357.ascend(8);
                                                wz357.join_map_into(s363.clone());
                                                }
                                                for h351 in (rz338.child_mask()).iter() {
                                                rt.tick();
                                                rz338.descend_to_byte(h351);
                                                let s352 = rz338.make_map();
                                                let hp354 = [h351];
                                                let s530 = f378(rt, &s352, &hp354, &s356);
                                                wz325.join_map_into(s530);
                                                rz338.ascend_byte();
                                                }
                                                rz338.ascend_byte();
                                              }
                                              rz338.ascend_byte();
                                            }
                                            rz338.ascend_byte();
                                          }
                                          rz338.ascend_byte();
                                        }
                                        rz338.ascend_byte();
                                      }
                                      rz338.ascend_byte();
                                    }
                                    rz338.ascend_byte();
                                  }
                                  rz338.ascend_byte();
                                }
                                rz338.ascend_byte();
                              }
                              rz338.ascend_byte();
                            }
                            rz338.ascend_byte();
                          }
                          rz338.ascend_byte();
                        }
                      }
                    }
                    let s531 = zp::cat(q293, &s324);
                    let mut s532 = zp::Space::new();
                    {
                      let mut wz533 = s532.write_zipper();
                      {
                        let mut rz534 = s337.read_zipper();
                        for h535 in (rz534.child_mask()).iter() {
                          rt.tick();
                          rz534.descend_to_byte(h535);
                          let hp568 = [h535];
                          for h536 in (rz534.child_mask()).iter() {
                            rt.tick();
                            rz534.descend_to_byte(h536);
                            let hp569 = [h536];
                            for h537 in (rz534.child_mask()).iter() {
                              rt.tick();
                              rz534.descend_to_byte(h537);
                              let hp570 = [h537];
                              for h538 in (rz534.child_mask()).iter() {
                                rt.tick();
                                rz534.descend_to_byte(h538);
                                let hp571 = [h538];
                                let p572 = [0x00, 0x00, 0x00, 0x10, h535, h536, h537, h538];
                                let mut s566 = zp::Space::new();
                                {
                                  let mut wz567 = s566.write_zipper();
                                  wz567.descend_to(&p572);
                                  wz567.set_val(());
                                  wz567.ascend(8);
                                  wz567.join_map_into(L2.clone());
                                }
                                for h539 in (rz534.child_mask()).iter() {
                                  rt.tick();
                                  rz534.descend_to_byte(h539);
                                  let hp561 = [h539];
                                  for h540 in (rz534.child_mask()).iter() {
                                    rt.tick();
                                    rz534.descend_to_byte(h540);
                                    let hp562 = [h540];
                                    for h541 in (rz534.child_mask()).iter() {
                                      rt.tick();
                                      rz534.descend_to_byte(h541);
                                      let hp563 = [h541];
                                      for h542 in (rz534.child_mask()).iter() {
                                        rt.tick();
                                        rz534.descend_to_byte(h542);
                                        let hp564 = [h542];
                                        let p565 = [0x00, 0x00, 0x00, 0x18, h539, h540, h541, h542];
                                        let mut s559 = zp::Space::new();
                                        {
                                          let mut wz560 = s559.write_zipper();
                                          wz560.descend_to(&p565);
                                          wz560.set_val(());
                                          wz560.ascend(8);
                                          wz560.join_map_into(s566.clone());
                                        }
                                        for h543 in (rz534.child_mask()).iter() {
                                          rt.tick();
                                          rz534.descend_to_byte(h543);
                                          let hp554 = [h543];
                                          for h544 in (rz534.child_mask()).iter() {
                                            rt.tick();
                                            rz534.descend_to_byte(h544);
                                            let hp555 = [h544];
                                            for h545 in (rz534.child_mask()).iter() {
                                              rt.tick();
                                              rz534.descend_to_byte(h545);
                                              let hp556 = [h545];
                                              for h546 in (rz534.child_mask()).iter() {
                                                rt.tick();
                                                rz534.descend_to_byte(h546);
                                                let hp557 = [h546];
                                                let p558 = [0x00, 0x00, 0x00, 0x19, h543, h544, h545, h546];
                                                let mut s552 = zp::Space::new();
                                                {
                                                  let mut wz553 = s552.write_zipper();
                                                wz553.descend_to(&p558);
                                                wz553.set_val(());
                                                wz553.ascend(8);
                                                wz553.join_map_into(s559.clone());
                                                }
                                                for h547 in (rz534.child_mask()).iter() {
                                                rt.tick();
                                                rz534.descend_to_byte(h547);
                                                let s548 = rz534.make_map();
                                                let hp550 = [h547];
                                                let s726 = f574(rt, &s548, &hp550, &s552);
                                                wz533.join_map_into(s726);
                                                rz534.ascend_byte();
                                                }
                                                rz534.ascend_byte();
                                              }
                                              rz534.ascend_byte();
                                            }
                                            rz534.ascend_byte();
                                          }
                                          rz534.ascend_byte();
                                        }
                                        rz534.ascend_byte();
                                      }
                                      rz534.ascend_byte();
                                    }
                                    rz534.ascend_byte();
                                  }
                                  rz534.ascend_byte();
                                }
                                rz534.ascend_byte();
                              }
                              rz534.ascend_byte();
                            }
                            rz534.ascend_byte();
                          }
                          rz534.ascend_byte();
                        }
                      }
                    }
                    let s727 = zp::cat(q294, &s532);
                    let mut s728 = zp::Space::new();
                    {
                      let mut wz729 = s728.write_zipper();
                      {
                        let mut rz730 = s337.read_zipper();
                        for h731 in (rz730.child_mask()).iter() {
                          rt.tick();
                          rz730.descend_to_byte(h731);
                          let hp764 = [h731];
                          for h732 in (rz730.child_mask()).iter() {
                            rt.tick();
                            rz730.descend_to_byte(h732);
                            let hp765 = [h732];
                            for h733 in (rz730.child_mask()).iter() {
                              rt.tick();
                              rz730.descend_to_byte(h733);
                              let hp766 = [h733];
                              for h734 in (rz730.child_mask()).iter() {
                                rt.tick();
                                rz730.descend_to_byte(h734);
                                let hp767 = [h734];
                                let p768 = [0x00, 0x00, 0x00, 0x10, h731, h732, h733, h734];
                                let mut s762 = zp::Space::new();
                                {
                                  let mut wz763 = s762.write_zipper();
                                  wz763.descend_to(&p768);
                                  wz763.set_val(());
                                  wz763.ascend(8);
                                  wz763.join_map_into(L4.clone());
                                }
                                for h735 in (rz730.child_mask()).iter() {
                                  rt.tick();
                                  rz730.descend_to_byte(h735);
                                  let hp757 = [h735];
                                  for h736 in (rz730.child_mask()).iter() {
                                    rt.tick();
                                    rz730.descend_to_byte(h736);
                                    let hp758 = [h736];
                                    for h737 in (rz730.child_mask()).iter() {
                                      rt.tick();
                                      rz730.descend_to_byte(h737);
                                      let hp759 = [h737];
                                      for h738 in (rz730.child_mask()).iter() {
                                        rt.tick();
                                        rz730.descend_to_byte(h738);
                                        let hp760 = [h738];
                                        let p761 = [0x00, 0x00, 0x00, 0x11, h735, h736, h737, h738];
                                        let mut s755 = zp::Space::new();
                                        {
                                          let mut wz756 = s755.write_zipper();
                                          wz756.descend_to(&p761);
                                          wz756.set_val(());
                                          wz756.ascend(8);
                                          wz756.join_map_into(s762.clone());
                                        }
                                        for h739 in (rz730.child_mask()).iter() {
                                          rt.tick();
                                          rz730.descend_to_byte(h739);
                                          let hp750 = [h739];
                                          for h740 in (rz730.child_mask()).iter() {
                                            rt.tick();
                                            rz730.descend_to_byte(h740);
                                            let hp751 = [h740];
                                            for h741 in (rz730.child_mask()).iter() {
                                              rt.tick();
                                              rz730.descend_to_byte(h741);
                                              let hp752 = [h741];
                                              for h742 in (rz730.child_mask()).iter() {
                                                rt.tick();
                                                rz730.descend_to_byte(h742);
                                                let hp753 = [h742];
                                                let p754 = [0x00, 0x00, 0x00, 0x19, h739, h740, h741, h742];
                                                let mut s748 = zp::Space::new();
                                                {
                                                  let mut wz749 = s748.write_zipper();
                                                wz749.descend_to(&p754);
                                                wz749.set_val(());
                                                wz749.ascend(8);
                                                wz749.join_map_into(s755.clone());
                                                }
                                                for h743 in (rz730.child_mask()).iter() {
                                                rt.tick();
                                                rz730.descend_to_byte(h743);
                                                let s744 = rz730.make_map();
                                                let hp746 = [h743];
                                                let s922 = f770(rt, &s744, &hp746, &s748);
                                                wz729.join_map_into(s922);
                                                rz730.ascend_byte();
                                                }
                                                rz730.ascend_byte();
                                              }
                                              rz730.ascend_byte();
                                            }
                                            rz730.ascend_byte();
                                          }
                                          rz730.ascend_byte();
                                        }
                                        rz730.ascend_byte();
                                      }
                                      rz730.ascend_byte();
                                    }
                                    rz730.ascend_byte();
                                  }
                                  rz730.ascend_byte();
                                }
                                rz730.ascend_byte();
                              }
                              rz730.ascend_byte();
                            }
                            rz730.ascend_byte();
                          }
                          rz730.ascend_byte();
                        }
                      }
                    }
                    let s923 = zp::cat(q295, &s728);
                    let mut s924 = zp::Space::new();
                    {
                      let mut wz925 = s924.write_zipper();
                      {
                        let mut rz926 = s337.read_zipper();
                        for h927 in (rz926.child_mask()).iter() {
                          rt.tick();
                          rz926.descend_to_byte(h927);
                          let hp960 = [h927];
                          for h928 in (rz926.child_mask()).iter() {
                            rt.tick();
                            rz926.descend_to_byte(h928);
                            let hp961 = [h928];
                            for h929 in (rz926.child_mask()).iter() {
                              rt.tick();
                              rz926.descend_to_byte(h929);
                              let hp962 = [h929];
                              for h930 in (rz926.child_mask()).iter() {
                                rt.tick();
                                rz926.descend_to_byte(h930);
                                let hp963 = [h930];
                                let p964 = [0x00, 0x00, 0x00, 0x10, h927, h928, h929, h930];
                                let mut s958 = zp::Space::new();
                                {
                                  let mut wz959 = s958.write_zipper();
                                  wz959.descend_to(&p964);
                                  wz959.set_val(());
                                  wz959.ascend(8);
                                  wz959.join_map_into(L6.clone());
                                }
                                for h931 in (rz926.child_mask()).iter() {
                                  rt.tick();
                                  rz926.descend_to_byte(h931);
                                  let hp953 = [h931];
                                  for h932 in (rz926.child_mask()).iter() {
                                    rt.tick();
                                    rz926.descend_to_byte(h932);
                                    let hp954 = [h932];
                                    for h933 in (rz926.child_mask()).iter() {
                                      rt.tick();
                                      rz926.descend_to_byte(h933);
                                      let hp955 = [h933];
                                      for h934 in (rz926.child_mask()).iter() {
                                        rt.tick();
                                        rz926.descend_to_byte(h934);
                                        let hp956 = [h934];
                                        let p957 = [0x00, 0x00, 0x00, 0x11, h931, h932, h933, h934];
                                        let mut s951 = zp::Space::new();
                                        {
                                          let mut wz952 = s951.write_zipper();
                                          wz952.descend_to(&p957);
                                          wz952.set_val(());
                                          wz952.ascend(8);
                                          wz952.join_map_into(s958.clone());
                                        }
                                        for h935 in (rz926.child_mask()).iter() {
                                          rt.tick();
                                          rz926.descend_to_byte(h935);
                                          let hp946 = [h935];
                                          for h936 in (rz926.child_mask()).iter() {
                                            rt.tick();
                                            rz926.descend_to_byte(h936);
                                            let hp947 = [h936];
                                            for h937 in (rz926.child_mask()).iter() {
                                              rt.tick();
                                              rz926.descend_to_byte(h937);
                                              let hp948 = [h937];
                                              for h938 in (rz926.child_mask()).iter() {
                                                rt.tick();
                                                rz926.descend_to_byte(h938);
                                                let hp949 = [h938];
                                                let p950 = [0x00, 0x00, 0x00, 0x18, h935, h936, h937, h938];
                                                let mut s944 = zp::Space::new();
                                                {
                                                  let mut wz945 = s944.write_zipper();
                                                wz945.descend_to(&p950);
                                                wz945.set_val(());
                                                wz945.ascend(8);
                                                wz945.join_map_into(s951.clone());
                                                }
                                                for h939 in (rz926.child_mask()).iter() {
                                                rt.tick();
                                                rz926.descend_to_byte(h939);
                                                let s940 = rz926.make_map();
                                                let hp942 = [h939];
                                                let s1118 = f966(rt, &s940, &hp942, &s944);
                                                wz925.join_map_into(s1118);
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
                    let s1119 = zp::cat(q296, &s924);
                    let mut s1120 = zp::Space::new();
                    {
                      let mut wz1121 = s1120.write_zipper();
                      {
                        let mut rz1122 = s337.read_zipper();
                        for h1123 in (rz1122.child_mask()).iter() {
                          rt.tick();
                          rz1122.descend_to_byte(h1123);
                          let hp1156 = [h1123];
                          for h1124 in (rz1122.child_mask()).iter() {
                            rt.tick();
                            rz1122.descend_to_byte(h1124);
                            let hp1157 = [h1124];
                            for h1125 in (rz1122.child_mask()).iter() {
                              rt.tick();
                              rz1122.descend_to_byte(h1125);
                              let hp1158 = [h1125];
                              for h1126 in (rz1122.child_mask()).iter() {
                                rt.tick();
                                rz1122.descend_to_byte(h1126);
                                let hp1159 = [h1126];
                                let p1160 = [0x00, 0x00, 0x00, 0x10, h1123, h1124, h1125, h1126];
                                let mut s1154 = zp::Space::new();
                                {
                                  let mut wz1155 = s1154.write_zipper();
                                  wz1155.descend_to(&p1160);
                                  wz1155.set_val(());
                                  wz1155.ascend(8);
                                  wz1155.join_map_into(L8.clone());
                                }
                                for h1127 in (rz1122.child_mask()).iter() {
                                  rt.tick();
                                  rz1122.descend_to_byte(h1127);
                                  let hp1149 = [h1127];
                                  for h1128 in (rz1122.child_mask()).iter() {
                                    rt.tick();
                                    rz1122.descend_to_byte(h1128);
                                    let hp1150 = [h1128];
                                    for h1129 in (rz1122.child_mask()).iter() {
                                      rt.tick();
                                      rz1122.descend_to_byte(h1129);
                                      let hp1151 = [h1129];
                                      for h1130 in (rz1122.child_mask()).iter() {
                                        rt.tick();
                                        rz1122.descend_to_byte(h1130);
                                        let hp1152 = [h1130];
                                        let p1153 = [0x00, 0x00, 0x00, 0x11, h1127, h1128, h1129, h1130];
                                        let mut s1147 = zp::Space::new();
                                        {
                                          let mut wz1148 = s1147.write_zipper();
                                          wz1148.descend_to(&p1153);
                                          wz1148.set_val(());
                                          wz1148.ascend(8);
                                          wz1148.join_map_into(s1154.clone());
                                        }
                                        for h1131 in (rz1122.child_mask()).iter() {
                                          rt.tick();
                                          rz1122.descend_to_byte(h1131);
                                          let hp1142 = [h1131];
                                          for h1132 in (rz1122.child_mask()).iter() {
                                            rt.tick();
                                            rz1122.descend_to_byte(h1132);
                                            let hp1143 = [h1132];
                                            for h1133 in (rz1122.child_mask()).iter() {
                                              rt.tick();
                                              rz1122.descend_to_byte(h1133);
                                              let hp1144 = [h1133];
                                              for h1134 in (rz1122.child_mask()).iter() {
                                                rt.tick();
                                                rz1122.descend_to_byte(h1134);
                                                let hp1145 = [h1134];
                                                let p1146 = [0x00, 0x00, 0x00, 0x18, h1131, h1132, h1133, h1134];
                                                let mut s1140 = zp::Space::new();
                                                {
                                                  let mut wz1141 = s1140.write_zipper();
                                                wz1141.descend_to(&p1146);
                                                wz1141.set_val(());
                                                wz1141.ascend(8);
                                                wz1141.join_map_into(s1147.clone());
                                                }
                                                for h1135 in (rz1122.child_mask()).iter() {
                                                rt.tick();
                                                rz1122.descend_to_byte(h1135);
                                                let s1136 = rz1122.make_map();
                                                let hp1138 = [h1135];
                                                let s1314 = f1162(rt, &s1136, &hp1138, &s1140);
                                                wz1121.join_map_into(s1314);
                                                rz1122.ascend_byte();
                                                }
                                                rz1122.ascend_byte();
                                              }
                                              rz1122.ascend_byte();
                                            }
                                            rz1122.ascend_byte();
                                          }
                                          rz1122.ascend_byte();
                                        }
                                        rz1122.ascend_byte();
                                      }
                                      rz1122.ascend_byte();
                                    }
                                    rz1122.ascend_byte();
                                  }
                                  rz1122.ascend_byte();
                                }
                                rz1122.ascend_byte();
                              }
                              rz1122.ascend_byte();
                            }
                            rz1122.ascend_byte();
                          }
                          rz1122.ascend_byte();
                        }
                      }
                    }
                    let s1315 = zp::cat(q297, &s1120);
                    let mut s1316 = zp::Space::new();
                    {
                      let mut wz1317 = s1316.write_zipper();
                      {
                        let mut rz1318 = s337.read_zipper();
                        for h1319 in (rz1318.child_mask()).iter() {
                          rt.tick();
                          rz1318.descend_to_byte(h1319);
                          let hp1352 = [h1319];
                          for h1320 in (rz1318.child_mask()).iter() {
                            rt.tick();
                            rz1318.descend_to_byte(h1320);
                            let hp1353 = [h1320];
                            for h1321 in (rz1318.child_mask()).iter() {
                              rt.tick();
                              rz1318.descend_to_byte(h1321);
                              let hp1354 = [h1321];
                              for h1322 in (rz1318.child_mask()).iter() {
                                rt.tick();
                                rz1318.descend_to_byte(h1322);
                                let hp1355 = [h1322];
                                let p1356 = [0x00, 0x00, 0x00, 0x10, h1319, h1320, h1321, h1322];
                                let mut s1350 = zp::Space::new();
                                {
                                  let mut wz1351 = s1350.write_zipper();
                                  wz1351.descend_to(&p1356);
                                  wz1351.set_val(());
                                  wz1351.ascend(8);
                                  wz1351.join_map_into(L10.clone());
                                }
                                for h1323 in (rz1318.child_mask()).iter() {
                                  rt.tick();
                                  rz1318.descend_to_byte(h1323);
                                  let hp1345 = [h1323];
                                  for h1324 in (rz1318.child_mask()).iter() {
                                    rt.tick();
                                    rz1318.descend_to_byte(h1324);
                                    let hp1346 = [h1324];
                                    for h1325 in (rz1318.child_mask()).iter() {
                                      rt.tick();
                                      rz1318.descend_to_byte(h1325);
                                      let hp1347 = [h1325];
                                      for h1326 in (rz1318.child_mask()).iter() {
                                        rt.tick();
                                        rz1318.descend_to_byte(h1326);
                                        let hp1348 = [h1326];
                                        let p1349 = [0x00, 0x00, 0x00, 0x11, h1323, h1324, h1325, h1326];
                                        let mut s1343 = zp::Space::new();
                                        {
                                          let mut wz1344 = s1343.write_zipper();
                                          wz1344.descend_to(&p1349);
                                          wz1344.set_val(());
                                          wz1344.ascend(8);
                                          wz1344.join_map_into(s1350.clone());
                                        }
                                        for h1327 in (rz1318.child_mask()).iter() {
                                          rt.tick();
                                          rz1318.descend_to_byte(h1327);
                                          let hp1338 = [h1327];
                                          for h1328 in (rz1318.child_mask()).iter() {
                                            rt.tick();
                                            rz1318.descend_to_byte(h1328);
                                            let hp1339 = [h1328];
                                            for h1329 in (rz1318.child_mask()).iter() {
                                              rt.tick();
                                              rz1318.descend_to_byte(h1329);
                                              let hp1340 = [h1329];
                                              for h1330 in (rz1318.child_mask()).iter() {
                                                rt.tick();
                                                rz1318.descend_to_byte(h1330);
                                                let hp1341 = [h1330];
                                                let p1342 = [0x00, 0x00, 0x00, 0x18, h1327, h1328, h1329, h1330];
                                                let mut s1336 = zp::Space::new();
                                                {
                                                  let mut wz1337 = s1336.write_zipper();
                                                wz1337.descend_to(&p1342);
                                                wz1337.set_val(());
                                                wz1337.ascend(8);
                                                wz1337.join_map_into(s1343.clone());
                                                }
                                                for h1331 in (rz1318.child_mask()).iter() {
                                                rt.tick();
                                                rz1318.descend_to_byte(h1331);
                                                let s1332 = rz1318.make_map();
                                                let hp1334 = [h1331];
                                                let s1510 = f1358(rt, &s1332, &hp1334, &s1336);
                                                wz1317.join_map_into(s1510);
                                                rz1318.ascend_byte();
                                                }
                                                rz1318.ascend_byte();
                                              }
                                              rz1318.ascend_byte();
                                            }
                                            rz1318.ascend_byte();
                                          }
                                          rz1318.ascend_byte();
                                        }
                                        rz1318.ascend_byte();
                                      }
                                      rz1318.ascend_byte();
                                    }
                                    rz1318.ascend_byte();
                                  }
                                  rz1318.ascend_byte();
                                }
                                rz1318.ascend_byte();
                              }
                              rz1318.ascend_byte();
                            }
                            rz1318.ascend_byte();
                          }
                          rz1318.ascend_byte();
                        }
                      }
                    }
                    let s1511 = zp::cat(q298, &s1316);
                    let mut s1512 = zp::Space::new();
                    {
                      let mut wz1513 = s1512.write_zipper();
                      {
                        let mut rz1514 = s337.read_zipper();
                        for h1515 in (rz1514.child_mask()).iter() {
                          rt.tick();
                          rz1514.descend_to_byte(h1515);
                          let hp1548 = [h1515];
                          for h1516 in (rz1514.child_mask()).iter() {
                            rt.tick();
                            rz1514.descend_to_byte(h1516);
                            let hp1549 = [h1516];
                            for h1517 in (rz1514.child_mask()).iter() {
                              rt.tick();
                              rz1514.descend_to_byte(h1517);
                              let hp1550 = [h1517];
                              for h1518 in (rz1514.child_mask()).iter() {
                                rt.tick();
                                rz1514.descend_to_byte(h1518);
                                let hp1551 = [h1518];
                                let p1552 = [0x00, 0x00, 0x00, 0x10, h1515, h1516, h1517, h1518];
                                let mut s1546 = zp::Space::new();
                                {
                                  let mut wz1547 = s1546.write_zipper();
                                  wz1547.descend_to(&p1552);
                                  wz1547.set_val(());
                                  wz1547.ascend(8);
                                  wz1547.join_map_into(L12.clone());
                                }
                                for h1519 in (rz1514.child_mask()).iter() {
                                  rt.tick();
                                  rz1514.descend_to_byte(h1519);
                                  let hp1541 = [h1519];
                                  for h1520 in (rz1514.child_mask()).iter() {
                                    rt.tick();
                                    rz1514.descend_to_byte(h1520);
                                    let hp1542 = [h1520];
                                    for h1521 in (rz1514.child_mask()).iter() {
                                      rt.tick();
                                      rz1514.descend_to_byte(h1521);
                                      let hp1543 = [h1521];
                                      for h1522 in (rz1514.child_mask()).iter() {
                                        rt.tick();
                                        rz1514.descend_to_byte(h1522);
                                        let hp1544 = [h1522];
                                        let p1545 = [0x00, 0x00, 0x00, 0x11, h1519, h1520, h1521, h1522];
                                        let mut s1539 = zp::Space::new();
                                        {
                                          let mut wz1540 = s1539.write_zipper();
                                          wz1540.descend_to(&p1545);
                                          wz1540.set_val(());
                                          wz1540.ascend(8);
                                          wz1540.join_map_into(s1546.clone());
                                        }
                                        for h1523 in (rz1514.child_mask()).iter() {
                                          rt.tick();
                                          rz1514.descend_to_byte(h1523);
                                          let hp1534 = [h1523];
                                          for h1524 in (rz1514.child_mask()).iter() {
                                            rt.tick();
                                            rz1514.descend_to_byte(h1524);
                                            let hp1535 = [h1524];
                                            for h1525 in (rz1514.child_mask()).iter() {
                                              rt.tick();
                                              rz1514.descend_to_byte(h1525);
                                              let hp1536 = [h1525];
                                              for h1526 in (rz1514.child_mask()).iter() {
                                                rt.tick();
                                                rz1514.descend_to_byte(h1526);
                                                let hp1537 = [h1526];
                                                let p1538 = [0x00, 0x00, 0x00, 0x18, h1523, h1524, h1525, h1526];
                                                let mut s1532 = zp::Space::new();
                                                {
                                                  let mut wz1533 = s1532.write_zipper();
                                                wz1533.descend_to(&p1538);
                                                wz1533.set_val(());
                                                wz1533.ascend(8);
                                                wz1533.join_map_into(s1539.clone());
                                                }
                                                for h1527 in (rz1514.child_mask()).iter() {
                                                rt.tick();
                                                rz1514.descend_to_byte(h1527);
                                                let s1528 = rz1514.make_map();
                                                let hp1530 = [h1527];
                                                let s1706 = f1554(rt, &s1528, &hp1530, &s1532);
                                                wz1513.join_map_into(s1706);
                                                rz1514.ascend_byte();
                                                }
                                                rz1514.ascend_byte();
                                              }
                                              rz1514.ascend_byte();
                                            }
                                            rz1514.ascend_byte();
                                          }
                                          rz1514.ascend_byte();
                                        }
                                        rz1514.ascend_byte();
                                      }
                                      rz1514.ascend_byte();
                                    }
                                    rz1514.ascend_byte();
                                  }
                                  rz1514.ascend_byte();
                                }
                                rz1514.ascend_byte();
                              }
                              rz1514.ascend_byte();
                            }
                            rz1514.ascend_byte();
                          }
                          rz1514.ascend_byte();
                        }
                      }
                    }
                    let s1707 = zp::cat(q299, &s1512);
                    let mut s1708 = zp::Space::new();
                    {
                      let mut wz1709 = s1708.write_zipper();
                      {
                        let mut rz1710 = s337.read_zipper();
                        for h1711 in (rz1710.child_mask()).iter() {
                          rt.tick();
                          rz1710.descend_to_byte(h1711);
                          let hp1744 = [h1711];
                          for h1712 in (rz1710.child_mask()).iter() {
                            rt.tick();
                            rz1710.descend_to_byte(h1712);
                            let hp1745 = [h1712];
                            for h1713 in (rz1710.child_mask()).iter() {
                              rt.tick();
                              rz1710.descend_to_byte(h1713);
                              let hp1746 = [h1713];
                              for h1714 in (rz1710.child_mask()).iter() {
                                rt.tick();
                                rz1710.descend_to_byte(h1714);
                                let hp1747 = [h1714];
                                let p1748 = [0x00, 0x00, 0x00, 0x10, h1711, h1712, h1713, h1714];
                                let mut s1742 = zp::Space::new();
                                {
                                  let mut wz1743 = s1742.write_zipper();
                                  wz1743.descend_to(&p1748);
                                  wz1743.set_val(());
                                  wz1743.ascend(8);
                                  wz1743.join_map_into(L14.clone());
                                }
                                for h1715 in (rz1710.child_mask()).iter() {
                                  rt.tick();
                                  rz1710.descend_to_byte(h1715);
                                  let hp1737 = [h1715];
                                  for h1716 in (rz1710.child_mask()).iter() {
                                    rt.tick();
                                    rz1710.descend_to_byte(h1716);
                                    let hp1738 = [h1716];
                                    for h1717 in (rz1710.child_mask()).iter() {
                                      rt.tick();
                                      rz1710.descend_to_byte(h1717);
                                      let hp1739 = [h1717];
                                      for h1718 in (rz1710.child_mask()).iter() {
                                        rt.tick();
                                        rz1710.descend_to_byte(h1718);
                                        let hp1740 = [h1718];
                                        let p1741 = [0x00, 0x00, 0x00, 0x11, h1715, h1716, h1717, h1718];
                                        let mut s1735 = zp::Space::new();
                                        {
                                          let mut wz1736 = s1735.write_zipper();
                                          wz1736.descend_to(&p1741);
                                          wz1736.set_val(());
                                          wz1736.ascend(8);
                                          wz1736.join_map_into(s1742.clone());
                                        }
                                        for h1719 in (rz1710.child_mask()).iter() {
                                          rt.tick();
                                          rz1710.descend_to_byte(h1719);
                                          let hp1730 = [h1719];
                                          for h1720 in (rz1710.child_mask()).iter() {
                                            rt.tick();
                                            rz1710.descend_to_byte(h1720);
                                            let hp1731 = [h1720];
                                            for h1721 in (rz1710.child_mask()).iter() {
                                              rt.tick();
                                              rz1710.descend_to_byte(h1721);
                                              let hp1732 = [h1721];
                                              for h1722 in (rz1710.child_mask()).iter() {
                                                rt.tick();
                                                rz1710.descend_to_byte(h1722);
                                                let hp1733 = [h1722];
                                                let p1734 = [0x00, 0x00, 0x00, 0x18, h1719, h1720, h1721, h1722];
                                                let mut s1728 = zp::Space::new();
                                                {
                                                  let mut wz1729 = s1728.write_zipper();
                                                wz1729.descend_to(&p1734);
                                                wz1729.set_val(());
                                                wz1729.ascend(8);
                                                wz1729.join_map_into(s1735.clone());
                                                }
                                                for h1723 in (rz1710.child_mask()).iter() {
                                                rt.tick();
                                                rz1710.descend_to_byte(h1723);
                                                let s1724 = rz1710.make_map();
                                                let hp1726 = [h1723];
                                                let s1902 = f1750(rt, &s1724, &hp1726, &s1728);
                                                wz1709.join_map_into(s1902);
                                                rz1710.ascend_byte();
                                                }
                                                rz1710.ascend_byte();
                                              }
                                              rz1710.ascend_byte();
                                            }
                                            rz1710.ascend_byte();
                                          }
                                          rz1710.ascend_byte();
                                        }
                                        rz1710.ascend_byte();
                                      }
                                      rz1710.ascend_byte();
                                    }
                                    rz1710.ascend_byte();
                                  }
                                  rz1710.ascend_byte();
                                }
                                rz1710.ascend_byte();
                              }
                              rz1710.ascend_byte();
                            }
                            rz1710.ascend_byte();
                          }
                          rz1710.ascend_byte();
                        }
                      }
                    }
                    let s1903 = zp::cat(q300, &s1708);
                    let mut s1904 = zp::Space::new();
                    {
                      let mut wz1905 = s1904.write_zipper();
                      {
                        let mut rz1906 = s337.read_zipper();
                        for h1907 in (rz1906.child_mask()).iter() {
                          rt.tick();
                          rz1906.descend_to_byte(h1907);
                          let hp1940 = [h1907];
                          for h1908 in (rz1906.child_mask()).iter() {
                            rt.tick();
                            rz1906.descend_to_byte(h1908);
                            let hp1941 = [h1908];
                            for h1909 in (rz1906.child_mask()).iter() {
                              rt.tick();
                              rz1906.descend_to_byte(h1909);
                              let hp1942 = [h1909];
                              for h1910 in (rz1906.child_mask()).iter() {
                                rt.tick();
                                rz1906.descend_to_byte(h1910);
                                let hp1943 = [h1910];
                                let p1944 = [0x00, 0x00, 0x00, 0x10, h1907, h1908, h1909, h1910];
                                let mut s1938 = zp::Space::new();
                                {
                                  let mut wz1939 = s1938.write_zipper();
                                  wz1939.descend_to(&p1944);
                                  wz1939.set_val(());
                                  wz1939.ascend(8);
                                  wz1939.join_map_into(L16.clone());
                                }
                                for h1911 in (rz1906.child_mask()).iter() {
                                  rt.tick();
                                  rz1906.descend_to_byte(h1911);
                                  let hp1933 = [h1911];
                                  for h1912 in (rz1906.child_mask()).iter() {
                                    rt.tick();
                                    rz1906.descend_to_byte(h1912);
                                    let hp1934 = [h1912];
                                    for h1913 in (rz1906.child_mask()).iter() {
                                      rt.tick();
                                      rz1906.descend_to_byte(h1913);
                                      let hp1935 = [h1913];
                                      for h1914 in (rz1906.child_mask()).iter() {
                                        rt.tick();
                                        rz1906.descend_to_byte(h1914);
                                        let hp1936 = [h1914];
                                        let p1937 = [0x00, 0x00, 0x00, 0x11, h1911, h1912, h1913, h1914];
                                        let mut s1931 = zp::Space::new();
                                        {
                                          let mut wz1932 = s1931.write_zipper();
                                          wz1932.descend_to(&p1937);
                                          wz1932.set_val(());
                                          wz1932.ascend(8);
                                          wz1932.join_map_into(s1938.clone());
                                        }
                                        for h1915 in (rz1906.child_mask()).iter() {
                                          rt.tick();
                                          rz1906.descend_to_byte(h1915);
                                          let hp1926 = [h1915];
                                          for h1916 in (rz1906.child_mask()).iter() {
                                            rt.tick();
                                            rz1906.descend_to_byte(h1916);
                                            let hp1927 = [h1916];
                                            for h1917 in (rz1906.child_mask()).iter() {
                                              rt.tick();
                                              rz1906.descend_to_byte(h1917);
                                              let hp1928 = [h1917];
                                              for h1918 in (rz1906.child_mask()).iter() {
                                                rt.tick();
                                                rz1906.descend_to_byte(h1918);
                                                let hp1929 = [h1918];
                                                let p1930 = [0x00, 0x00, 0x00, 0x18, h1915, h1916, h1917, h1918];
                                                let mut s1924 = zp::Space::new();
                                                {
                                                  let mut wz1925 = s1924.write_zipper();
                                                wz1925.descend_to(&p1930);
                                                wz1925.set_val(());
                                                wz1925.ascend(8);
                                                wz1925.join_map_into(s1931.clone());
                                                }
                                                for h1919 in (rz1906.child_mask()).iter() {
                                                rt.tick();
                                                rz1906.descend_to_byte(h1919);
                                                let s1920 = rz1906.make_map();
                                                let hp1922 = [h1919];
                                                let s2098 = f1946(rt, &s1920, &hp1922, &s1924);
                                                wz1905.join_map_into(s2098);
                                                rz1906.ascend_byte();
                                                }
                                                rz1906.ascend_byte();
                                              }
                                              rz1906.ascend_byte();
                                            }
                                            rz1906.ascend_byte();
                                          }
                                          rz1906.ascend_byte();
                                        }
                                        rz1906.ascend_byte();
                                      }
                                      rz1906.ascend_byte();
                                    }
                                    rz1906.ascend_byte();
                                  }
                                  rz1906.ascend_byte();
                                }
                                rz1906.ascend_byte();
                              }
                              rz1906.ascend_byte();
                            }
                            rz1906.ascend_byte();
                          }
                          rz1906.ascend_byte();
                        }
                      }
                    }
                    let s2099 = zp::cat(q301, &s1904);
                    let mut s2100 = zp::Space::new();
                    {
                      let mut wz2101 = s2100.write_zipper();
                      {
                        let mut rz2102 = s337.read_zipper();
                        for h2103 in (rz2102.child_mask()).iter() {
                          rt.tick();
                          rz2102.descend_to_byte(h2103);
                          let hp2136 = [h2103];
                          for h2104 in (rz2102.child_mask()).iter() {
                            rt.tick();
                            rz2102.descend_to_byte(h2104);
                            let hp2137 = [h2104];
                            for h2105 in (rz2102.child_mask()).iter() {
                              rt.tick();
                              rz2102.descend_to_byte(h2105);
                              let hp2138 = [h2105];
                              for h2106 in (rz2102.child_mask()).iter() {
                                rt.tick();
                                rz2102.descend_to_byte(h2106);
                                let hp2139 = [h2106];
                                let p2140 = [0x00, 0x00, 0x00, 0x10, h2103, h2104, h2105, h2106];
                                let mut s2134 = zp::Space::new();
                                {
                                  let mut wz2135 = s2134.write_zipper();
                                  wz2135.descend_to(&p2140);
                                  wz2135.set_val(());
                                  wz2135.ascend(8);
                                  wz2135.join_map_into(L18.clone());
                                }
                                for h2107 in (rz2102.child_mask()).iter() {
                                  rt.tick();
                                  rz2102.descend_to_byte(h2107);
                                  let hp2129 = [h2107];
                                  for h2108 in (rz2102.child_mask()).iter() {
                                    rt.tick();
                                    rz2102.descend_to_byte(h2108);
                                    let hp2130 = [h2108];
                                    for h2109 in (rz2102.child_mask()).iter() {
                                      rt.tick();
                                      rz2102.descend_to_byte(h2109);
                                      let hp2131 = [h2109];
                                      for h2110 in (rz2102.child_mask()).iter() {
                                        rt.tick();
                                        rz2102.descend_to_byte(h2110);
                                        let hp2132 = [h2110];
                                        let p2133 = [0x00, 0x00, 0x00, 0x11, h2107, h2108, h2109, h2110];
                                        let mut s2127 = zp::Space::new();
                                        {
                                          let mut wz2128 = s2127.write_zipper();
                                          wz2128.descend_to(&p2133);
                                          wz2128.set_val(());
                                          wz2128.ascend(8);
                                          wz2128.join_map_into(s2134.clone());
                                        }
                                        for h2111 in (rz2102.child_mask()).iter() {
                                          rt.tick();
                                          rz2102.descend_to_byte(h2111);
                                          let hp2122 = [h2111];
                                          for h2112 in (rz2102.child_mask()).iter() {
                                            rt.tick();
                                            rz2102.descend_to_byte(h2112);
                                            let hp2123 = [h2112];
                                            for h2113 in (rz2102.child_mask()).iter() {
                                              rt.tick();
                                              rz2102.descend_to_byte(h2113);
                                              let hp2124 = [h2113];
                                              for h2114 in (rz2102.child_mask()).iter() {
                                                rt.tick();
                                                rz2102.descend_to_byte(h2114);
                                                let hp2125 = [h2114];
                                                let p2126 = [0x00, 0x00, 0x00, 0x18, h2111, h2112, h2113, h2114];
                                                let mut s2120 = zp::Space::new();
                                                {
                                                  let mut wz2121 = s2120.write_zipper();
                                                wz2121.descend_to(&p2126);
                                                wz2121.set_val(());
                                                wz2121.ascend(8);
                                                wz2121.join_map_into(s2127.clone());
                                                }
                                                for h2115 in (rz2102.child_mask()).iter() {
                                                rt.tick();
                                                rz2102.descend_to_byte(h2115);
                                                let s2116 = rz2102.make_map();
                                                let hp2118 = [h2115];
                                                let s2294 = f2142(rt, &s2116, &hp2118, &s2120);
                                                wz2101.join_map_into(s2294);
                                                rz2102.ascend_byte();
                                                }
                                                rz2102.ascend_byte();
                                              }
                                              rz2102.ascend_byte();
                                            }
                                            rz2102.ascend_byte();
                                          }
                                          rz2102.ascend_byte();
                                        }
                                        rz2102.ascend_byte();
                                      }
                                      rz2102.ascend_byte();
                                    }
                                    rz2102.ascend_byte();
                                  }
                                  rz2102.ascend_byte();
                                }
                                rz2102.ascend_byte();
                              }
                              rz2102.ascend_byte();
                            }
                            rz2102.ascend_byte();
                          }
                          rz2102.ascend_byte();
                        }
                      }
                    }
                    let s2295 = zp::cat(q302, &s2100);
                    let mut s2296 = zp::Space::new();
                    {
                      let mut wz2297 = s2296.write_zipper();
                      {
                        let mut rz2298 = s337.read_zipper();
                        for h2299 in (rz2298.child_mask()).iter() {
                          rt.tick();
                          rz2298.descend_to_byte(h2299);
                          let hp2332 = [h2299];
                          for h2300 in (rz2298.child_mask()).iter() {
                            rt.tick();
                            rz2298.descend_to_byte(h2300);
                            let hp2333 = [h2300];
                            for h2301 in (rz2298.child_mask()).iter() {
                              rt.tick();
                              rz2298.descend_to_byte(h2301);
                              let hp2334 = [h2301];
                              for h2302 in (rz2298.child_mask()).iter() {
                                rt.tick();
                                rz2298.descend_to_byte(h2302);
                                let hp2335 = [h2302];
                                let p2336 = [0x00, 0x00, 0x00, 0x10, h2299, h2300, h2301, h2302];
                                let mut s2330 = zp::Space::new();
                                {
                                  let mut wz2331 = s2330.write_zipper();
                                  wz2331.descend_to(&p2336);
                                  wz2331.set_val(());
                                  wz2331.ascend(8);
                                  wz2331.join_map_into(L20.clone());
                                }
                                for h2303 in (rz2298.child_mask()).iter() {
                                  rt.tick();
                                  rz2298.descend_to_byte(h2303);
                                  let hp2325 = [h2303];
                                  for h2304 in (rz2298.child_mask()).iter() {
                                    rt.tick();
                                    rz2298.descend_to_byte(h2304);
                                    let hp2326 = [h2304];
                                    for h2305 in (rz2298.child_mask()).iter() {
                                      rt.tick();
                                      rz2298.descend_to_byte(h2305);
                                      let hp2327 = [h2305];
                                      for h2306 in (rz2298.child_mask()).iter() {
                                        rt.tick();
                                        rz2298.descend_to_byte(h2306);
                                        let hp2328 = [h2306];
                                        let p2329 = [0x00, 0x00, 0x00, 0x11, h2303, h2304, h2305, h2306];
                                        let mut s2323 = zp::Space::new();
                                        {
                                          let mut wz2324 = s2323.write_zipper();
                                          wz2324.descend_to(&p2329);
                                          wz2324.set_val(());
                                          wz2324.ascend(8);
                                          wz2324.join_map_into(s2330.clone());
                                        }
                                        for h2307 in (rz2298.child_mask()).iter() {
                                          rt.tick();
                                          rz2298.descend_to_byte(h2307);
                                          let hp2318 = [h2307];
                                          for h2308 in (rz2298.child_mask()).iter() {
                                            rt.tick();
                                            rz2298.descend_to_byte(h2308);
                                            let hp2319 = [h2308];
                                            for h2309 in (rz2298.child_mask()).iter() {
                                              rt.tick();
                                              rz2298.descend_to_byte(h2309);
                                              let hp2320 = [h2309];
                                              for h2310 in (rz2298.child_mask()).iter() {
                                                rt.tick();
                                                rz2298.descend_to_byte(h2310);
                                                let hp2321 = [h2310];
                                                let p2322 = [0x00, 0x00, 0x00, 0x18, h2307, h2308, h2309, h2310];
                                                let mut s2316 = zp::Space::new();
                                                {
                                                  let mut wz2317 = s2316.write_zipper();
                                                wz2317.descend_to(&p2322);
                                                wz2317.set_val(());
                                                wz2317.ascend(8);
                                                wz2317.join_map_into(s2323.clone());
                                                }
                                                for h2311 in (rz2298.child_mask()).iter() {
                                                rt.tick();
                                                rz2298.descend_to_byte(h2311);
                                                let s2312 = rz2298.make_map();
                                                let hp2314 = [h2311];
                                                let s2490 = f2338(rt, &s2312, &hp2314, &s2316);
                                                wz2297.join_map_into(s2490);
                                                rz2298.ascend_byte();
                                                }
                                                rz2298.ascend_byte();
                                              }
                                              rz2298.ascend_byte();
                                            }
                                            rz2298.ascend_byte();
                                          }
                                          rz2298.ascend_byte();
                                        }
                                        rz2298.ascend_byte();
                                      }
                                      rz2298.ascend_byte();
                                    }
                                    rz2298.ascend_byte();
                                  }
                                  rz2298.ascend_byte();
                                }
                                rz2298.ascend_byte();
                              }
                              rz2298.ascend_byte();
                            }
                            rz2298.ascend_byte();
                          }
                          rz2298.ascend_byte();
                        }
                      }
                    }
                    let s2491 = zp::cat(q303, &s2296);
                    let mut s2492 = zp::Space::new();
                    {
                      let mut wz2493 = s2492.write_zipper();
                      {
                        let mut rz2494 = s337.read_zipper();
                        for h2495 in (rz2494.child_mask()).iter() {
                          rt.tick();
                          rz2494.descend_to_byte(h2495);
                          let hp2528 = [h2495];
                          for h2496 in (rz2494.child_mask()).iter() {
                            rt.tick();
                            rz2494.descend_to_byte(h2496);
                            let hp2529 = [h2496];
                            for h2497 in (rz2494.child_mask()).iter() {
                              rt.tick();
                              rz2494.descend_to_byte(h2497);
                              let hp2530 = [h2497];
                              for h2498 in (rz2494.child_mask()).iter() {
                                rt.tick();
                                rz2494.descend_to_byte(h2498);
                                let hp2531 = [h2498];
                                let p2532 = [0x00, 0x00, 0x00, 0x10, h2495, h2496, h2497, h2498];
                                let mut s2526 = zp::Space::new();
                                {
                                  let mut wz2527 = s2526.write_zipper();
                                  wz2527.descend_to(&p2532);
                                  wz2527.set_val(());
                                  wz2527.ascend(8);
                                  wz2527.join_map_into(L22.clone());
                                }
                                for h2499 in (rz2494.child_mask()).iter() {
                                  rt.tick();
                                  rz2494.descend_to_byte(h2499);
                                  let hp2521 = [h2499];
                                  for h2500 in (rz2494.child_mask()).iter() {
                                    rt.tick();
                                    rz2494.descend_to_byte(h2500);
                                    let hp2522 = [h2500];
                                    for h2501 in (rz2494.child_mask()).iter() {
                                      rt.tick();
                                      rz2494.descend_to_byte(h2501);
                                      let hp2523 = [h2501];
                                      for h2502 in (rz2494.child_mask()).iter() {
                                        rt.tick();
                                        rz2494.descend_to_byte(h2502);
                                        let hp2524 = [h2502];
                                        let p2525 = [0x00, 0x00, 0x00, 0x11, h2499, h2500, h2501, h2502];
                                        let mut s2519 = zp::Space::new();
                                        {
                                          let mut wz2520 = s2519.write_zipper();
                                          wz2520.descend_to(&p2525);
                                          wz2520.set_val(());
                                          wz2520.ascend(8);
                                          wz2520.join_map_into(s2526.clone());
                                        }
                                        for h2503 in (rz2494.child_mask()).iter() {
                                          rt.tick();
                                          rz2494.descend_to_byte(h2503);
                                          let hp2514 = [h2503];
                                          for h2504 in (rz2494.child_mask()).iter() {
                                            rt.tick();
                                            rz2494.descend_to_byte(h2504);
                                            let hp2515 = [h2504];
                                            for h2505 in (rz2494.child_mask()).iter() {
                                              rt.tick();
                                              rz2494.descend_to_byte(h2505);
                                              let hp2516 = [h2505];
                                              for h2506 in (rz2494.child_mask()).iter() {
                                                rt.tick();
                                                rz2494.descend_to_byte(h2506);
                                                let hp2517 = [h2506];
                                                let p2518 = [0x00, 0x00, 0x00, 0x18, h2503, h2504, h2505, h2506];
                                                let mut s2512 = zp::Space::new();
                                                {
                                                  let mut wz2513 = s2512.write_zipper();
                                                wz2513.descend_to(&p2518);
                                                wz2513.set_val(());
                                                wz2513.ascend(8);
                                                wz2513.join_map_into(s2519.clone());
                                                }
                                                for h2507 in (rz2494.child_mask()).iter() {
                                                rt.tick();
                                                rz2494.descend_to_byte(h2507);
                                                let s2508 = rz2494.make_map();
                                                let hp2510 = [h2507];
                                                let s2686 = f2534(rt, &s2508, &hp2510, &s2512);
                                                wz2493.join_map_into(s2686);
                                                rz2494.ascend_byte();
                                                }
                                                rz2494.ascend_byte();
                                              }
                                              rz2494.ascend_byte();
                                            }
                                            rz2494.ascend_byte();
                                          }
                                          rz2494.ascend_byte();
                                        }
                                        rz2494.ascend_byte();
                                      }
                                      rz2494.ascend_byte();
                                    }
                                    rz2494.ascend_byte();
                                  }
                                  rz2494.ascend_byte();
                                }
                                rz2494.ascend_byte();
                              }
                              rz2494.ascend_byte();
                            }
                            rz2494.ascend_byte();
                          }
                          rz2494.ascend_byte();
                        }
                      }
                    }
                    let s2687 = zp::cat(q304, &s2492);
                    let mut s2688 = zp::Space::new();
                    {
                      let mut wz2689 = s2688.write_zipper();
                      {
                        let mut rz2690 = s337.read_zipper();
                        for h2691 in (rz2690.child_mask()).iter() {
                          rt.tick();
                          rz2690.descend_to_byte(h2691);
                          let hp2724 = [h2691];
                          for h2692 in (rz2690.child_mask()).iter() {
                            rt.tick();
                            rz2690.descend_to_byte(h2692);
                            let hp2725 = [h2692];
                            for h2693 in (rz2690.child_mask()).iter() {
                              rt.tick();
                              rz2690.descend_to_byte(h2693);
                              let hp2726 = [h2693];
                              for h2694 in (rz2690.child_mask()).iter() {
                                rt.tick();
                                rz2690.descend_to_byte(h2694);
                                let hp2727 = [h2694];
                                let p2728 = [0x00, 0x00, 0x00, 0x10, h2691, h2692, h2693, h2694];
                                let mut s2722 = zp::Space::new();
                                {
                                  let mut wz2723 = s2722.write_zipper();
                                  wz2723.descend_to(&p2728);
                                  wz2723.set_val(());
                                  wz2723.ascend(8);
                                  wz2723.join_map_into(L24.clone());
                                }
                                for h2695 in (rz2690.child_mask()).iter() {
                                  rt.tick();
                                  rz2690.descend_to_byte(h2695);
                                  let hp2717 = [h2695];
                                  for h2696 in (rz2690.child_mask()).iter() {
                                    rt.tick();
                                    rz2690.descend_to_byte(h2696);
                                    let hp2718 = [h2696];
                                    for h2697 in (rz2690.child_mask()).iter() {
                                      rt.tick();
                                      rz2690.descend_to_byte(h2697);
                                      let hp2719 = [h2697];
                                      for h2698 in (rz2690.child_mask()).iter() {
                                        rt.tick();
                                        rz2690.descend_to_byte(h2698);
                                        let hp2720 = [h2698];
                                        let p2721 = [0x00, 0x00, 0x00, 0x11, h2695, h2696, h2697, h2698];
                                        let mut s2715 = zp::Space::new();
                                        {
                                          let mut wz2716 = s2715.write_zipper();
                                          wz2716.descend_to(&p2721);
                                          wz2716.set_val(());
                                          wz2716.ascend(8);
                                          wz2716.join_map_into(s2722.clone());
                                        }
                                        for h2699 in (rz2690.child_mask()).iter() {
                                          rt.tick();
                                          rz2690.descend_to_byte(h2699);
                                          let hp2710 = [h2699];
                                          for h2700 in (rz2690.child_mask()).iter() {
                                            rt.tick();
                                            rz2690.descend_to_byte(h2700);
                                            let hp2711 = [h2700];
                                            for h2701 in (rz2690.child_mask()).iter() {
                                              rt.tick();
                                              rz2690.descend_to_byte(h2701);
                                              let hp2712 = [h2701];
                                              for h2702 in (rz2690.child_mask()).iter() {
                                                rt.tick();
                                                rz2690.descend_to_byte(h2702);
                                                let hp2713 = [h2702];
                                                let p2714 = [0x00, 0x00, 0x00, 0x18, h2699, h2700, h2701, h2702];
                                                let mut s2708 = zp::Space::new();
                                                {
                                                  let mut wz2709 = s2708.write_zipper();
                                                wz2709.descend_to(&p2714);
                                                wz2709.set_val(());
                                                wz2709.ascend(8);
                                                wz2709.join_map_into(s2715.clone());
                                                }
                                                for h2703 in (rz2690.child_mask()).iter() {
                                                rt.tick();
                                                rz2690.descend_to_byte(h2703);
                                                let s2704 = rz2690.make_map();
                                                let hp2706 = [h2703];
                                                let s2882 = f2730(rt, &s2704, &hp2706, &s2708);
                                                wz2689.join_map_into(s2882);
                                                rz2690.ascend_byte();
                                                }
                                                rz2690.ascend_byte();
                                              }
                                              rz2690.ascend_byte();
                                            }
                                            rz2690.ascend_byte();
                                          }
                                          rz2690.ascend_byte();
                                        }
                                        rz2690.ascend_byte();
                                      }
                                      rz2690.ascend_byte();
                                    }
                                    rz2690.ascend_byte();
                                  }
                                  rz2690.ascend_byte();
                                }
                                rz2690.ascend_byte();
                              }
                              rz2690.ascend_byte();
                            }
                            rz2690.ascend_byte();
                          }
                          rz2690.ascend_byte();
                        }
                      }
                    }
                    let s2883 = zp::cat(q305, &s2688);
                    let mut s2884 = zp::Space::new();
                    {
                      let mut wz2885 = s2884.write_zipper();
                      {
                        let mut rz2886 = s337.read_zipper();
                        for h2887 in (rz2886.child_mask()).iter() {
                          rt.tick();
                          rz2886.descend_to_byte(h2887);
                          let hp2920 = [h2887];
                          for h2888 in (rz2886.child_mask()).iter() {
                            rt.tick();
                            rz2886.descend_to_byte(h2888);
                            let hp2921 = [h2888];
                            for h2889 in (rz2886.child_mask()).iter() {
                              rt.tick();
                              rz2886.descend_to_byte(h2889);
                              let hp2922 = [h2889];
                              for h2890 in (rz2886.child_mask()).iter() {
                                rt.tick();
                                rz2886.descend_to_byte(h2890);
                                let hp2923 = [h2890];
                                let p2924 = [0x00, 0x00, 0x00, 0x10, h2887, h2888, h2889, h2890];
                                let mut s2918 = zp::Space::new();
                                {
                                  let mut wz2919 = s2918.write_zipper();
                                  wz2919.descend_to(&p2924);
                                  wz2919.set_val(());
                                  wz2919.ascend(8);
                                  wz2919.join_map_into(L26.clone());
                                }
                                for h2891 in (rz2886.child_mask()).iter() {
                                  rt.tick();
                                  rz2886.descend_to_byte(h2891);
                                  let hp2913 = [h2891];
                                  for h2892 in (rz2886.child_mask()).iter() {
                                    rt.tick();
                                    rz2886.descend_to_byte(h2892);
                                    let hp2914 = [h2892];
                                    for h2893 in (rz2886.child_mask()).iter() {
                                      rt.tick();
                                      rz2886.descend_to_byte(h2893);
                                      let hp2915 = [h2893];
                                      for h2894 in (rz2886.child_mask()).iter() {
                                        rt.tick();
                                        rz2886.descend_to_byte(h2894);
                                        let hp2916 = [h2894];
                                        let p2917 = [0x00, 0x00, 0x00, 0x11, h2891, h2892, h2893, h2894];
                                        let mut s2911 = zp::Space::new();
                                        {
                                          let mut wz2912 = s2911.write_zipper();
                                          wz2912.descend_to(&p2917);
                                          wz2912.set_val(());
                                          wz2912.ascend(8);
                                          wz2912.join_map_into(s2918.clone());
                                        }
                                        for h2895 in (rz2886.child_mask()).iter() {
                                          rt.tick();
                                          rz2886.descend_to_byte(h2895);
                                          let hp2906 = [h2895];
                                          for h2896 in (rz2886.child_mask()).iter() {
                                            rt.tick();
                                            rz2886.descend_to_byte(h2896);
                                            let hp2907 = [h2896];
                                            for h2897 in (rz2886.child_mask()).iter() {
                                              rt.tick();
                                              rz2886.descend_to_byte(h2897);
                                              let hp2908 = [h2897];
                                              for h2898 in (rz2886.child_mask()).iter() {
                                                rt.tick();
                                                rz2886.descend_to_byte(h2898);
                                                let hp2909 = [h2898];
                                                let p2910 = [0x00, 0x00, 0x00, 0x18, h2895, h2896, h2897, h2898];
                                                let mut s2904 = zp::Space::new();
                                                {
                                                  let mut wz2905 = s2904.write_zipper();
                                                wz2905.descend_to(&p2910);
                                                wz2905.set_val(());
                                                wz2905.ascend(8);
                                                wz2905.join_map_into(s2911.clone());
                                                }
                                                for h2899 in (rz2886.child_mask()).iter() {
                                                rt.tick();
                                                rz2886.descend_to_byte(h2899);
                                                let s2900 = rz2886.make_map();
                                                let hp2902 = [h2899];
                                                let s3078 = f2926(rt, &s2900, &hp2902, &s2904);
                                                wz2885.join_map_into(s3078);
                                                rz2886.ascend_byte();
                                                }
                                                rz2886.ascend_byte();
                                              }
                                              rz2886.ascend_byte();
                                            }
                                            rz2886.ascend_byte();
                                          }
                                          rz2886.ascend_byte();
                                        }
                                        rz2886.ascend_byte();
                                      }
                                      rz2886.ascend_byte();
                                    }
                                    rz2886.ascend_byte();
                                  }
                                  rz2886.ascend_byte();
                                }
                                rz2886.ascend_byte();
                              }
                              rz2886.ascend_byte();
                            }
                            rz2886.ascend_byte();
                          }
                          rz2886.ascend_byte();
                        }
                      }
                    }
                    let s3079 = zp::cat(q306, &s2884);
                    let mut s3080 = zp::Space::new();
                    {
                      let mut wz3081 = s3080.write_zipper();
                      {
                        let mut rz3082 = s337.read_zipper();
                        for h3083 in (rz3082.child_mask()).iter() {
                          rt.tick();
                          rz3082.descend_to_byte(h3083);
                          let hp3116 = [h3083];
                          for h3084 in (rz3082.child_mask()).iter() {
                            rt.tick();
                            rz3082.descend_to_byte(h3084);
                            let hp3117 = [h3084];
                            for h3085 in (rz3082.child_mask()).iter() {
                              rt.tick();
                              rz3082.descend_to_byte(h3085);
                              let hp3118 = [h3085];
                              for h3086 in (rz3082.child_mask()).iter() {
                                rt.tick();
                                rz3082.descend_to_byte(h3086);
                                let hp3119 = [h3086];
                                let p3120 = [0x00, 0x00, 0x00, 0x10, h3083, h3084, h3085, h3086];
                                let mut s3114 = zp::Space::new();
                                {
                                  let mut wz3115 = s3114.write_zipper();
                                  wz3115.descend_to(&p3120);
                                  wz3115.set_val(());
                                  wz3115.ascend(8);
                                  wz3115.join_map_into(L28.clone());
                                }
                                for h3087 in (rz3082.child_mask()).iter() {
                                  rt.tick();
                                  rz3082.descend_to_byte(h3087);
                                  let hp3109 = [h3087];
                                  for h3088 in (rz3082.child_mask()).iter() {
                                    rt.tick();
                                    rz3082.descend_to_byte(h3088);
                                    let hp3110 = [h3088];
                                    for h3089 in (rz3082.child_mask()).iter() {
                                      rt.tick();
                                      rz3082.descend_to_byte(h3089);
                                      let hp3111 = [h3089];
                                      for h3090 in (rz3082.child_mask()).iter() {
                                        rt.tick();
                                        rz3082.descend_to_byte(h3090);
                                        let hp3112 = [h3090];
                                        let p3113 = [0x00, 0x00, 0x00, 0x11, h3087, h3088, h3089, h3090];
                                        let mut s3107 = zp::Space::new();
                                        {
                                          let mut wz3108 = s3107.write_zipper();
                                          wz3108.descend_to(&p3113);
                                          wz3108.set_val(());
                                          wz3108.ascend(8);
                                          wz3108.join_map_into(s3114.clone());
                                        }
                                        for h3091 in (rz3082.child_mask()).iter() {
                                          rt.tick();
                                          rz3082.descend_to_byte(h3091);
                                          let hp3102 = [h3091];
                                          for h3092 in (rz3082.child_mask()).iter() {
                                            rt.tick();
                                            rz3082.descend_to_byte(h3092);
                                            let hp3103 = [h3092];
                                            for h3093 in (rz3082.child_mask()).iter() {
                                              rt.tick();
                                              rz3082.descend_to_byte(h3093);
                                              let hp3104 = [h3093];
                                              for h3094 in (rz3082.child_mask()).iter() {
                                                rt.tick();
                                                rz3082.descend_to_byte(h3094);
                                                let hp3105 = [h3094];
                                                let p3106 = [0x00, 0x00, 0x00, 0x18, h3091, h3092, h3093, h3094];
                                                let mut s3100 = zp::Space::new();
                                                {
                                                  let mut wz3101 = s3100.write_zipper();
                                                wz3101.descend_to(&p3106);
                                                wz3101.set_val(());
                                                wz3101.ascend(8);
                                                wz3101.join_map_into(s3107.clone());
                                                }
                                                for h3095 in (rz3082.child_mask()).iter() {
                                                rt.tick();
                                                rz3082.descend_to_byte(h3095);
                                                let s3096 = rz3082.make_map();
                                                let hp3098 = [h3095];
                                                let s3274 = f3122(rt, &s3096, &hp3098, &s3100);
                                                wz3081.join_map_into(s3274);
                                                rz3082.ascend_byte();
                                                }
                                                rz3082.ascend_byte();
                                              }
                                              rz3082.ascend_byte();
                                            }
                                            rz3082.ascend_byte();
                                          }
                                          rz3082.ascend_byte();
                                        }
                                        rz3082.ascend_byte();
                                      }
                                      rz3082.ascend_byte();
                                    }
                                    rz3082.ascend_byte();
                                  }
                                  rz3082.ascend_byte();
                                }
                                rz3082.ascend_byte();
                              }
                              rz3082.ascend_byte();
                            }
                            rz3082.ascend_byte();
                          }
                          rz3082.ascend_byte();
                        }
                      }
                    }
                    let s3275 = zp::cat(q307, &s3080);
                    let mut s3276 = zp::Space::new();
                    {
                      let mut wz3277 = s3276.write_zipper();
                      {
                        let mut rz3278 = s337.read_zipper();
                        for h3279 in (rz3278.child_mask()).iter() {
                          rt.tick();
                          rz3278.descend_to_byte(h3279);
                          let hp3312 = [h3279];
                          for h3280 in (rz3278.child_mask()).iter() {
                            rt.tick();
                            rz3278.descend_to_byte(h3280);
                            let hp3313 = [h3280];
                            for h3281 in (rz3278.child_mask()).iter() {
                              rt.tick();
                              rz3278.descend_to_byte(h3281);
                              let hp3314 = [h3281];
                              for h3282 in (rz3278.child_mask()).iter() {
                                rt.tick();
                                rz3278.descend_to_byte(h3282);
                                let hp3315 = [h3282];
                                let p3316 = [0x00, 0x00, 0x00, 0x10, h3279, h3280, h3281, h3282];
                                let mut s3310 = zp::Space::new();
                                {
                                  let mut wz3311 = s3310.write_zipper();
                                  wz3311.descend_to(&p3316);
                                  wz3311.set_val(());
                                  wz3311.ascend(8);
                                  wz3311.join_map_into(L30.clone());
                                }
                                for h3283 in (rz3278.child_mask()).iter() {
                                  rt.tick();
                                  rz3278.descend_to_byte(h3283);
                                  let hp3305 = [h3283];
                                  for h3284 in (rz3278.child_mask()).iter() {
                                    rt.tick();
                                    rz3278.descend_to_byte(h3284);
                                    let hp3306 = [h3284];
                                    for h3285 in (rz3278.child_mask()).iter() {
                                      rt.tick();
                                      rz3278.descend_to_byte(h3285);
                                      let hp3307 = [h3285];
                                      for h3286 in (rz3278.child_mask()).iter() {
                                        rt.tick();
                                        rz3278.descend_to_byte(h3286);
                                        let hp3308 = [h3286];
                                        let p3309 = [0x00, 0x00, 0x00, 0x11, h3283, h3284, h3285, h3286];
                                        let mut s3303 = zp::Space::new();
                                        {
                                          let mut wz3304 = s3303.write_zipper();
                                          wz3304.descend_to(&p3309);
                                          wz3304.set_val(());
                                          wz3304.ascend(8);
                                          wz3304.join_map_into(s3310.clone());
                                        }
                                        for h3287 in (rz3278.child_mask()).iter() {
                                          rt.tick();
                                          rz3278.descend_to_byte(h3287);
                                          let hp3298 = [h3287];
                                          for h3288 in (rz3278.child_mask()).iter() {
                                            rt.tick();
                                            rz3278.descend_to_byte(h3288);
                                            let hp3299 = [h3288];
                                            for h3289 in (rz3278.child_mask()).iter() {
                                              rt.tick();
                                              rz3278.descend_to_byte(h3289);
                                              let hp3300 = [h3289];
                                              for h3290 in (rz3278.child_mask()).iter() {
                                                rt.tick();
                                                rz3278.descend_to_byte(h3290);
                                                let hp3301 = [h3290];
                                                let p3302 = [0x00, 0x00, 0x00, 0x18, h3287, h3288, h3289, h3290];
                                                let mut s3296 = zp::Space::new();
                                                {
                                                  let mut wz3297 = s3296.write_zipper();
                                                wz3297.descend_to(&p3302);
                                                wz3297.set_val(());
                                                wz3297.ascend(8);
                                                wz3297.join_map_into(s3303.clone());
                                                }
                                                for h3291 in (rz3278.child_mask()).iter() {
                                                rt.tick();
                                                rz3278.descend_to_byte(h3291);
                                                let s3292 = rz3278.make_map();
                                                let hp3294 = [h3291];
                                                let s3470 = f3318(rt, &s3292, &hp3294, &s3296);
                                                wz3277.join_map_into(s3470);
                                                rz3278.ascend_byte();
                                                }
                                                rz3278.ascend_byte();
                                              }
                                              rz3278.ascend_byte();
                                            }
                                            rz3278.ascend_byte();
                                          }
                                          rz3278.ascend_byte();
                                        }
                                        rz3278.ascend_byte();
                                      }
                                      rz3278.ascend_byte();
                                    }
                                    rz3278.ascend_byte();
                                  }
                                  rz3278.ascend_byte();
                                }
                                rz3278.ascend_byte();
                              }
                              rz3278.ascend_byte();
                            }
                            rz3278.ascend_byte();
                          }
                          rz3278.ascend_byte();
                        }
                      }
                    }
                    let s3471 = zp::cat(q308, &s3276);
                    let mut s3472 = s531.clone();
                    zp::grow(&mut s3472, s727.clone());
                    zp::grow(&mut s3472, s923.clone());
                    zp::grow(&mut s3472, s1119.clone());
                    zp::grow(&mut s3472, s1315.clone());
                    zp::grow(&mut s3472, s1511.clone());
                    zp::grow(&mut s3472, s1707.clone());
                    zp::grow(&mut s3472, s1903.clone());
                    zp::grow(&mut s3472, s2099.clone());
                    zp::grow(&mut s3472, s2295.clone());
                    zp::grow(&mut s3472, s2491.clone());
                    zp::grow(&mut s3472, s2687.clone());
                    zp::grow(&mut s3472, s2883.clone());
                    zp::grow(&mut s3472, s3079.clone());
                    zp::grow(&mut s3472, s3275.clone());
                    zp::grow(&mut s3472, s3471.clone());
                    let mut s322 = zp::Space::new();
                    {
                      let mut wz323 = s322.write_zipper();
                      {
                        let mut rz3473 = s3472.read_zipper();
                        for h3474 in (rz3473.child_mask()).iter() {
                          rt.tick();
                          rz3473.descend_to_byte(h3474);
                          for h3475 in (rz3473.child_mask()).iter() {
                            rt.tick();
                            rz3473.descend_to_byte(h3475);
                            for h3476 in (rz3473.child_mask()).iter() {
                              rt.tick();
                              rz3473.descend_to_byte(h3476);
                              for h3477 in (rz3473.child_mask()).iter() {
                                rt.tick();
                                rz3473.descend_to_byte(h3477);
                                let mut s3478 = zp::Space::new();
                                {
                                  let mut wz3479 = s3478.write_zipper();
                                  {
                                    let mut rz3480 = q309.read_zipper();
                                    for h3481 in (rz3480.child_mask()).iter() {
                                      rt.tick();
                                      rz3480.descend_to_byte(h3481);
                                      for h3482 in (rz3480.child_mask()).iter() {
                                        rt.tick();
                                        rz3480.descend_to_byte(h3482);
                                        for h3483 in (rz3480.child_mask()).iter() {
                                          rt.tick();
                                          rz3480.descend_to_byte(h3483);
                                          for h3484 in (rz3480.child_mask()).iter() {
                                            rt.tick();
                                            rz3480.descend_to_byte(h3484);
                                            wz3479.descend_to(&rz3480.path()[0..4]);
                                            rz3480.descend_to(&rz3473.path()[0..4]);
                                            wz3479.join_into(&rz3480);
                                            rz3480.ascend(4);
                                            wz3479.ascend(4);
                                            rz3480.ascend_byte();
                                          }
                                          rz3480.ascend_byte();
                                        }
                                        rz3480.ascend_byte();
                                      }
                                      rz3480.ascend_byte();
                                    }
                                  }
                                }
                                let s3485 = rz3473.make_map();
                                zp::cat_into(&mut wz323, &s3478, &s3485);
                                rz3473.ascend_byte();
                              }
                              rz3473.ascend_byte();
                            }
                            rz3473.ascend_byte();
                          }
                          rz3473.ascend_byte();
                        }
                      }
                    }
                    {
                      let mut rz3486 = s322.read_zipper();
                      for h3487 in (rz3486.child_mask()).iter() {
                        rt.tick();
                        rz3486.descend_to_byte(h3487);
                        let hp3491 = [h3487];
                        for h3488 in (rz3486.child_mask()).iter() {
                          rt.tick();
                          rz3486.descend_to_byte(h3488);
                          let hp3492 = [h3488];
                          for h3489 in (rz3486.child_mask()).iter() {
                            rt.tick();
                            rz3486.descend_to_byte(h3489);
                            let hp3493 = [h3489];
                            for h3490 in (rz3486.child_mask()).iter() {
                              rt.tick();
                              rz3486.descend_to_byte(h3490);
                              let hp3494 = [h3490];
                              let p3495 = zp::cat_path(q310, &rz3486.path()[0..4]);
                              let p3496 = zp::cat_path(&p3495, q310);
                              rz3486.descend_to(b"\x00\x00\x00\x11");
                              let s3511 = rz3486.make_map();
                              rz3486.ascend(4);
                              rz3486.descend_to(b"\x00\x00\x00\x18");
                              let s3512 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3513 = zp::cat(&s3511, &s3512);
                              rz3486.descend_to(b"\x00\x00\x00\x19");
                              let s3514 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3515 = zp::cat(&s3513, &s3514);
                              rz3486.descend_to(b"\x00\x00\x00\x1a");
                              let s3516 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3517 = zp::cat(&s3515, &s3516);
                              rz3486.descend_to(b"\x00\x00\x00\x1b");
                              let s3518 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3519 = zp::cat(&s3517, &s3518);
                              rz3486.descend_to(b"\x00\x00\x00\x1c");
                              let s3520 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3521 = zp::cat(&s3519, &s3520);
                              rz3486.descend_to(b"\x00\x00\x00\x1d");
                              let s3522 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3523 = zp::cat(&s3521, &s3522);
                              rz3486.descend_to(b"\x00\x00\x00\x1e");
                              let s3524 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3525 = zp::cat(&s3523, &s3524);
                              rz3486.descend_to(b"\x00\x00\x00\x1f");
                              let s3526 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3527 = zp::cat(&s3525, &s3526);
                              rz3486.descend_to(b"\x00\x00\x00\x12");
                              let s3528 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3529 = zp::cat(&s3527, &s3528);
                              rz3486.descend_to(b"\x00\x00\x00\x13");
                              let s3530 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3531 = zp::cat(&s3529, &s3530);
                              rz3486.descend_to(b"\x00\x00\x00\x14");
                              let s3532 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3533 = zp::cat(&s3531, &s3532);
                              rz3486.descend_to(b"\x00\x00\x00\x15");
                              let s3534 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3535 = zp::cat(&s3533, &s3534);
                              rz3486.descend_to(b"\x00\x00\x00\x16");
                              let s3536 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3537 = zp::cat(&s3535, &s3536);
                              rz3486.descend_to(b"\x00\x00\x00\x17");
                              let s3538 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3539 = zp::cat(&s3537, &s3538);
                              rz3486.descend_to(b"\x00\x00\x00\x10");
                              let s3541 = rz3486.make_map();
                              rz3486.ascend(4);
                              let s3542 = zp::cat(&s3541, &s3512);
                              let s3543 = zp::cat(&s3542, &s3514);
                              let s3544 = zp::cat(&s3543, &s3516);
                              let s3545 = zp::cat(&s3544, &s3518);
                              let s3546 = zp::cat(&s3545, &s3520);
                              let s3547 = zp::cat(&s3546, &s3522);
                              let s3548 = zp::cat(&s3547, &s3524);
                              let s3549 = zp::cat(&s3548, &s3526);
                              let s3550 = zp::cat(&s3549, &s3528);
                              let s3551 = zp::cat(&s3550, &s3530);
                              let s3552 = zp::cat(&s3551, &s3532);
                              let s3553 = zp::cat(&s3552, &s3534);
                              let s3554 = zp::cat(&s3553, &s3536);
                              let s3555 = zp::cat(&s3554, &s3538);
                              let s3557 = zp::cat(&s3541, &s3511);
                              let s3558 = zp::cat(&s3557, &s3514);
                              let s3559 = zp::cat(&s3558, &s3516);
                              let s3560 = zp::cat(&s3559, &s3518);
                              let s3561 = zp::cat(&s3560, &s3520);
                              let s3562 = zp::cat(&s3561, &s3522);
                              let s3563 = zp::cat(&s3562, &s3524);
                              let s3564 = zp::cat(&s3563, &s3526);
                              let s3565 = zp::cat(&s3564, &s3528);
                              let s3566 = zp::cat(&s3565, &s3530);
                              let s3567 = zp::cat(&s3566, &s3532);
                              let s3568 = zp::cat(&s3567, &s3534);
                              let s3569 = zp::cat(&s3568, &s3536);
                              let s3570 = zp::cat(&s3569, &s3538);
                              let s3572 = zp::cat(&s3557, &s3512);
                              let s3573 = zp::cat(&s3572, &s3516);
                              let s3574 = zp::cat(&s3573, &s3518);
                              let s3575 = zp::cat(&s3574, &s3520);
                              let s3576 = zp::cat(&s3575, &s3522);
                              let s3577 = zp::cat(&s3576, &s3524);
                              let s3578 = zp::cat(&s3577, &s3526);
                              let s3579 = zp::cat(&s3578, &s3528);
                              let s3580 = zp::cat(&s3579, &s3530);
                              let s3581 = zp::cat(&s3580, &s3532);
                              let s3582 = zp::cat(&s3581, &s3534);
                              let s3583 = zp::cat(&s3582, &s3536);
                              let s3584 = zp::cat(&s3583, &s3538);
                              let s3586 = zp::cat(&s3572, &s3514);
                              let s3587 = zp::cat(&s3586, &s3518);
                              let s3588 = zp::cat(&s3587, &s3520);
                              let s3589 = zp::cat(&s3588, &s3522);
                              let s3590 = zp::cat(&s3589, &s3524);
                              let s3591 = zp::cat(&s3590, &s3526);
                              let s3592 = zp::cat(&s3591, &s3528);
                              let s3593 = zp::cat(&s3592, &s3530);
                              let s3594 = zp::cat(&s3593, &s3532);
                              let s3595 = zp::cat(&s3594, &s3534);
                              let s3596 = zp::cat(&s3595, &s3536);
                              let s3597 = zp::cat(&s3596, &s3538);
                              let s3599 = zp::cat(&s3586, &s3516);
                              let s3600 = zp::cat(&s3599, &s3520);
                              let s3601 = zp::cat(&s3600, &s3522);
                              let s3602 = zp::cat(&s3601, &s3524);
                              let s3603 = zp::cat(&s3602, &s3526);
                              let s3604 = zp::cat(&s3603, &s3528);
                              let s3605 = zp::cat(&s3604, &s3530);
                              let s3606 = zp::cat(&s3605, &s3532);
                              let s3607 = zp::cat(&s3606, &s3534);
                              let s3608 = zp::cat(&s3607, &s3536);
                              let s3609 = zp::cat(&s3608, &s3538);
                              let s3611 = zp::cat(&s3599, &s3518);
                              let s3612 = zp::cat(&s3611, &s3522);
                              let s3613 = zp::cat(&s3612, &s3524);
                              let s3614 = zp::cat(&s3613, &s3526);
                              let s3615 = zp::cat(&s3614, &s3528);
                              let s3616 = zp::cat(&s3615, &s3530);
                              let s3617 = zp::cat(&s3616, &s3532);
                              let s3618 = zp::cat(&s3617, &s3534);
                              let s3619 = zp::cat(&s3618, &s3536);
                              let s3620 = zp::cat(&s3619, &s3538);
                              let s3622 = zp::cat(&s3611, &s3520);
                              let s3623 = zp::cat(&s3622, &s3524);
                              let s3624 = zp::cat(&s3623, &s3526);
                              let s3625 = zp::cat(&s3624, &s3528);
                              let s3626 = zp::cat(&s3625, &s3530);
                              let s3627 = zp::cat(&s3626, &s3532);
                              let s3628 = zp::cat(&s3627, &s3534);
                              let s3629 = zp::cat(&s3628, &s3536);
                              let s3630 = zp::cat(&s3629, &s3538);
                              let s3632 = zp::cat(&s3622, &s3522);
                              let s3633 = zp::cat(&s3632, &s3526);
                              let s3634 = zp::cat(&s3633, &s3528);
                              let s3635 = zp::cat(&s3634, &s3530);
                              let s3636 = zp::cat(&s3635, &s3532);
                              let s3637 = zp::cat(&s3636, &s3534);
                              let s3638 = zp::cat(&s3637, &s3536);
                              let s3639 = zp::cat(&s3638, &s3538);
                              let s3641 = zp::cat(&s3632, &s3524);
                              let s3642 = zp::cat(&s3641, &s3528);
                              let s3643 = zp::cat(&s3642, &s3530);
                              let s3644 = zp::cat(&s3643, &s3532);
                              let s3645 = zp::cat(&s3644, &s3534);
                              let s3646 = zp::cat(&s3645, &s3536);
                              let s3647 = zp::cat(&s3646, &s3538);
                              let s3649 = zp::cat(&s3641, &s3526);
                              let s3650 = zp::cat(&s3649, &s3530);
                              let s3651 = zp::cat(&s3650, &s3532);
                              let s3652 = zp::cat(&s3651, &s3534);
                              let s3653 = zp::cat(&s3652, &s3536);
                              let s3654 = zp::cat(&s3653, &s3538);
                              let s3656 = zp::cat(&s3649, &s3528);
                              let s3657 = zp::cat(&s3656, &s3532);
                              let s3658 = zp::cat(&s3657, &s3534);
                              let s3659 = zp::cat(&s3658, &s3536);
                              let s3660 = zp::cat(&s3659, &s3538);
                              let s3662 = zp::cat(&s3656, &s3530);
                              let s3663 = zp::cat(&s3662, &s3534);
                              let s3664 = zp::cat(&s3663, &s3536);
                              let s3665 = zp::cat(&s3664, &s3538);
                              let s3667 = zp::cat(&s3662, &s3532);
                              let s3668 = zp::cat(&s3667, &s3536);
                              let s3669 = zp::cat(&s3668, &s3538);
                              let s3671 = zp::cat(&s3667, &s3534);
                              let s3672 = zp::cat(&s3671, &s3538);
                              let s3674 = zp::cat(&s3671, &s3536);
                              {
                                let mut rz3497 = q311.read_zipper();
                                rz3497.descend_to(&p3496);
                                for h3498 in (rz3497.child_mask()).iter() {
                                  rt.tick();
                                  rz3497.descend_to_byte(h3498);
                                  let hp3502 = [h3498];
                                  for h3499 in (rz3497.child_mask()).iter() {
                                    rt.tick();
                                    rz3497.descend_to_byte(h3499);
                                    let hp3503 = [h3499];
                                    let p3504 = [h3498, h3499];
                                    for h3500 in (rz3497.child_mask()).iter() {
                                      rt.tick();
                                      rz3497.descend_to_byte(h3500);
                                      let hp3505 = [h3500];
                                      let p3506 = [h3498, h3499, h3500];
                                      for h3501 in (rz3497.child_mask()).iter() {
                                        rt.tick();
                                        let hp3507 = [h3501];
                                        let p3508 = [h3498, h3499, h3500, h3501];
                                        let s3509 = zp::single(&p3508);
                                        let s3510 = zp::inter(&s3509, &L1);
                                        zp::cat_into(&mut wz314, &s3510, &s3539);
                                        let s3540 = zp::inter(&s3509, &L3);
                                        zp::cat_into(&mut wz314, &s3540, &s3555);
                                        let s3556 = zp::inter(&s3509, &L5);
                                        zp::cat_into(&mut wz314, &s3556, &s3570);
                                        let s3571 = zp::inter(&s3509, &L7);
                                        zp::cat_into(&mut wz314, &s3571, &s3584);
                                        let s3585 = zp::inter(&s3509, &L9);
                                        zp::cat_into(&mut wz314, &s3585, &s3597);
                                        let s3598 = zp::inter(&s3509, &L11);
                                        zp::cat_into(&mut wz314, &s3598, &s3609);
                                        let s3610 = zp::inter(&s3509, &L13);
                                        zp::cat_into(&mut wz314, &s3610, &s3620);
                                        let s3621 = zp::inter(&s3509, &L15);
                                        zp::cat_into(&mut wz314, &s3621, &s3630);
                                        let s3631 = zp::inter(&s3509, &L17);
                                        zp::cat_into(&mut wz314, &s3631, &s3639);
                                        let s3640 = zp::inter(&s3509, &L19);
                                        zp::cat_into(&mut wz314, &s3640, &s3647);
                                        let s3648 = zp::inter(&s3509, &L21);
                                        zp::cat_into(&mut wz314, &s3648, &s3654);
                                        let s3655 = zp::inter(&s3509, &L23);
                                        zp::cat_into(&mut wz314, &s3655, &s3660);
                                        let s3661 = zp::inter(&s3509, &L25);
                                        zp::cat_into(&mut wz314, &s3661, &s3665);
                                        let s3666 = zp::inter(&s3509, &L27);
                                        zp::cat_into(&mut wz314, &s3666, &s3669);
                                        let s3670 = zp::inter(&s3509, &L29);
                                        zp::cat_into(&mut wz314, &s3670, &s3672);
                                        let s3673 = zp::inter(&s3509, &L31);
                                        zp::cat_into(&mut wz314, &s3673, &s3674);
                                      }
                                      rz3497.ascend_byte();
                                    }
                                    rz3497.ascend_byte();
                                  }
                                  rz3497.ascend_byte();
                                }
                              }
                              rz3486.ascend_byte();
                            }
                            rz3486.ascend_byte();
                          }
                          rz3486.ascend_byte();
                        }
                        rz3486.ascend_byte();
                      }
                    }
                  }
                  rz315.ascend_byte();
                }
                rz315.ascend_byte();
              }
              rz315.ascend_byte();
            }
            rz315.ascend_byte();
          }
          rz315.ascend_byte();
        }
      }
    }
    s313
}

fn f241(rt: &mut zp::Rt, q196: &zp::Space, q200: &[u8], q221: &[u8], q222: &zp::Space, q223: &zp::Space, q224: &zp::Space, q225: &zp::Space, q226: &zp::Space, q227: &zp::Space, q228: &zp::Space, q229: &zp::Space, q230: &zp::Space, q231: &zp::Space, q232: &zp::Space, q233: &zp::Space, q234: &zp::Space, q235: &zp::Space, q236: &zp::Space, q237: &zp::Space, q238: &zp::Space, q239: &[u8], q240: &zp::Space) -> zp::Space {
    let mut s242 = zp::Space::new();
    {
      let mut wz243 = s242.write_zipper();
      {
        let mut rz244 = q196.read_zipper();
        for h245 in (rz244.child_mask()).iter() {
          rt.tick();
          rz244.descend_to_byte(h245);
          let hp269 = [h245];
          let p270 = zp::cat_path(q200, &hp269);
          let p271 = zp::cat_path(q221, &p270);
          for h246 in (rz244.child_mask()).iter() {
            rt.tick();
            rz244.descend_to_byte(h246);
            let hp272 = [h246];
            for h247 in (rz244.child_mask()).iter() {
              rt.tick();
              rz244.descend_to_byte(h247);
              let hp273 = [h247];
              for h248 in (rz244.child_mask()).iter() {
                rt.tick();
                rz244.descend_to_byte(h248);
                let hp274 = [h248];
                for h249 in (rz244.child_mask()).iter() {
                  rt.tick();
                  rz244.descend_to_byte(h249);
                  let hp275 = [h249];
                  let p276 = zp::cat_path(&p271, &rz244.path()[1..5]);
                  for h250 in (rz244.child_mask()).iter() {
                    rt.tick();
                    rz244.descend_to_byte(h250);
                    let hp277 = [h250];
                    for h251 in (rz244.child_mask()).iter() {
                      rt.tick();
                      rz244.descend_to_byte(h251);
                      let hp278 = [h251];
                      for h252 in (rz244.child_mask()).iter() {
                        rt.tick();
                        rz244.descend_to_byte(h252);
                        let hp279 = [h252];
                        for h253 in (rz244.child_mask()).iter() {
                          rt.tick();
                          rz244.descend_to_byte(h253);
                          let hp280 = [h253];
                          let p281 = zp::cat_path(&p276, &rz244.path()[5..9]);
                          for h254 in (rz244.child_mask()).iter() {
                            rt.tick();
                            rz244.descend_to_byte(h254);
                            let hp282 = [h254];
                            for h255 in (rz244.child_mask()).iter() {
                              rt.tick();
                              rz244.descend_to_byte(h255);
                              let hp283 = [h255];
                              for h256 in (rz244.child_mask()).iter() {
                                rt.tick();
                                rz244.descend_to_byte(h256);
                                let hp284 = [h256];
                                for h257 in (rz244.child_mask()).iter() {
                                  rt.tick();
                                  rz244.descend_to_byte(h257);
                                  let hp285 = [h257];
                                  let p286 = zp::cat_path(&p281, &rz244.path()[9..13]);
                                  for h258 in (rz244.child_mask()).iter() {
                                    rt.tick();
                                    rz244.descend_to_byte(h258);
                                    let hp287 = [h258];
                                    for h259 in (rz244.child_mask()).iter() {
                                      rt.tick();
                                      rz244.descend_to_byte(h259);
                                      let hp288 = [h259];
                                      for h260 in (rz244.child_mask()).iter() {
                                        rt.tick();
                                        rz244.descend_to_byte(h260);
                                        let hp289 = [h260];
                                        for h261 in (rz244.child_mask()).iter() {
                                          rt.tick();
                                          rz244.descend_to_byte(h261);
                                          let hp290 = [h261];
                                          let p291 = zp::cat_path(&p286, &rz244.path()[13..17]);
                                          for h262 in (rz244.child_mask()).iter() {
                                            rt.tick();
                                            rz244.descend_to_byte(h262);
                                            let hp266 = [h262];
                                            for h263 in (rz244.child_mask()).iter() {
                                              rt.tick();
                                              rz244.descend_to_byte(h263);
                                              let s264 = rz244.make_map();
                                              let hp267 = [h263];
                                              let s3675 = f312(rt, &s264, &rz244.path()[17..19], &p291, q222, q223, q224, q225, q226, q227, q228, q229, q230, q231, q232, q233, q234, q235, q236, q237, q238, q239, q240);
                                              wz243.join_map_into(s3675);
                                              rz244.ascend_byte();
                                            }
                                            rz244.ascend_byte();
                                          }
                                          rz244.ascend_byte();
                                        }
                                        rz244.ascend_byte();
                                      }
                                      rz244.ascend_byte();
                                    }
                                    rz244.ascend_byte();
                                  }
                                  rz244.ascend_byte();
                                }
                                rz244.ascend_byte();
                              }
                              rz244.ascend_byte();
                            }
                            rz244.ascend_byte();
                          }
                          rz244.ascend_byte();
                        }
                        rz244.ascend_byte();
                      }
                      rz244.ascend_byte();
                    }
                    rz244.ascend_byte();
                  }
                  rz244.ascend_byte();
                }
                rz244.ascend_byte();
              }
              rz244.ascend_byte();
            }
            rz244.ascend_byte();
          }
          rz244.ascend_byte();
        }
      }
    }
    s242
}

fn f172(rt: &mut zp::Rt, q25: &zp::Space, q42: &[u8], q53: &zp::Space, q59: &zp::Space, q65: &zp::Space, q71: &zp::Space, q77: &zp::Space, q83: &zp::Space, q89: &zp::Space, q95: &zp::Space, q101: &zp::Space, q107: &zp::Space, q113: &zp::Space, q119: &zp::Space, q125: &zp::Space, q131: &zp::Space, q137: &zp::Space, q143: &zp::Space, q169: &zp::Space, q170: &[u8], q171: &zp::Space) -> zp::Space {
    let mut s173 = zp::Space::new();
    {
      let mut wz174 = s173.write_zipper();
      {
        let mut rz175 = q25.read_zipper();
        for h176 in (rz175.child_mask()).iter() {
          rt.tick();
          rz175.descend_to_byte(h176);
          let hp201 = [h176];
          for h177 in (rz175.child_mask()).iter() {
            rt.tick();
            rz175.descend_to_byte(h177);
            let hp202 = [h177];
            for h178 in (rz175.child_mask()).iter() {
              rt.tick();
              rz175.descend_to_byte(h178);
              let hp203 = [h178];
              for h179 in (rz175.child_mask()).iter() {
                rt.tick();
                rz175.descend_to_byte(h179);
                let hp204 = [h179];
                let p205 = zp::cat_path(q42, &rz175.path()[0..4]);
                for h180 in (rz175.child_mask()).iter() {
                  rt.tick();
                  rz175.descend_to_byte(h180);
                  let hp206 = [h180];
                  for h181 in (rz175.child_mask()).iter() {
                    rt.tick();
                    rz175.descend_to_byte(h181);
                    let hp207 = [h181];
                    for h182 in (rz175.child_mask()).iter() {
                      rt.tick();
                      rz175.descend_to_byte(h182);
                      let hp208 = [h182];
                      for h183 in (rz175.child_mask()).iter() {
                        rt.tick();
                        rz175.descend_to_byte(h183);
                        let hp209 = [h183];
                        let p210 = zp::cat_path(&p205, &rz175.path()[4..8]);
                        for h184 in (rz175.child_mask()).iter() {
                          rt.tick();
                          rz175.descend_to_byte(h184);
                          let hp211 = [h184];
                          for h185 in (rz175.child_mask()).iter() {
                            rt.tick();
                            rz175.descend_to_byte(h185);
                            let hp212 = [h185];
                            for h186 in (rz175.child_mask()).iter() {
                              rt.tick();
                              rz175.descend_to_byte(h186);
                              let hp213 = [h186];
                              for h187 in (rz175.child_mask()).iter() {
                                rt.tick();
                                rz175.descend_to_byte(h187);
                                let hp214 = [h187];
                                let p215 = zp::cat_path(&p210, &rz175.path()[8..12]);
                                for h188 in (rz175.child_mask()).iter() {
                                  rt.tick();
                                  rz175.descend_to_byte(h188);
                                  let hp216 = [h188];
                                  for h189 in (rz175.child_mask()).iter() {
                                    rt.tick();
                                    rz175.descend_to_byte(h189);
                                    let hp217 = [h189];
                                    for h190 in (rz175.child_mask()).iter() {
                                      rt.tick();
                                      rz175.descend_to_byte(h190);
                                      let hp218 = [h190];
                                      for h191 in (rz175.child_mask()).iter() {
                                        rt.tick();
                                        rz175.descend_to_byte(h191);
                                        let hp219 = [h191];
                                        let p220 = zp::cat_path(&p215, &rz175.path()[12..16]);
                                        for h192 in (rz175.child_mask()).iter() {
                                          rt.tick();
                                          rz175.descend_to_byte(h192);
                                          let hp197 = [h192];
                                          for h193 in (rz175.child_mask()).iter() {
                                            rt.tick();
                                            rz175.descend_to_byte(h193);
                                            let hp198 = [h193];
                                            for h194 in (rz175.child_mask()).iter() {
                                              rt.tick();
                                              rz175.descend_to_byte(h194);
                                              let s195 = rz175.make_map();
                                              let hp199 = [h194];
                                              let s3676 = f241(rt, &s195, &rz175.path()[16..19], &p220, q53, q59, q65, q71, q77, q83, q89, q95, q101, q107, q113, q119, q125, q131, q137, q143, q169, q170, q171);
                                              wz174.join_map_into(s3676);
                                              rz175.ascend_byte();
                                            }
                                            rz175.ascend_byte();
                                          }
                                          rz175.ascend_byte();
                                        }
                                        rz175.ascend_byte();
                                      }
                                      rz175.ascend_byte();
                                    }
                                    rz175.ascend_byte();
                                  }
                                  rz175.ascend_byte();
                                }
                                rz175.ascend_byte();
                              }
                              rz175.ascend_byte();
                            }
                            rz175.ascend_byte();
                          }
                          rz175.ascend_byte();
                        }
                        rz175.ascend_byte();
                      }
                      rz175.ascend_byte();
                    }
                    rz175.ascend_byte();
                  }
                  rz175.ascend_byte();
                }
                rz175.ascend_byte();
              }
              rz175.ascend_byte();
            }
            rz175.ascend_byte();
          }
          rz175.ascend_byte();
        }
      }
    }
    s173
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); std::sync::LazyLock::force(&L12); std::sync::LazyLock::force(&L13); std::sync::LazyLock::force(&L14); std::sync::LazyLock::force(&L15); std::sync::LazyLock::force(&L16); std::sync::LazyLock::force(&L17); std::sync::LazyLock::force(&L18); std::sync::LazyLock::force(&L19); std::sync::LazyLock::force(&L20); std::sync::LazyLock::force(&L21); std::sync::LazyLock::force(&L22); std::sync::LazyLock::force(&L23); std::sync::LazyLock::force(&L24); std::sync::LazyLock::force(&L25); std::sync::LazyLock::force(&L26); std::sync::LazyLock::force(&L27); std::sync::LazyLock::force(&L28); std::sync::LazyLock::force(&L29); std::sync::LazyLock::force(&L30); std::sync::LazyLock::force(&L31); std::sync::LazyLock::force(&L32); std::sync::LazyLock::force(&L33); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s144 = zp::Space::new();
    {
      let mut wz145 = s144.write_zipper();
      {
        let mut rz146 = L32.read_zipper();
        for h147 in (rz146.child_mask()).iter() {
          rt.tick();
          rz146.descend_to_byte(h147);
          for h148 in (rz146.child_mask()).iter() {
            rt.tick();
            rz146.descend_to_byte(h148);
            for h149 in (rz146.child_mask()).iter() {
              rt.tick();
              rz146.descend_to_byte(h149);
              for h150 in (rz146.child_mask()).iter() {
                rt.tick();
                rz146.descend_to_byte(h150);
                for h151 in (rz146.child_mask()).iter() {
                  rt.tick();
                  rz146.descend_to_byte(h151);
                  for h152 in (rz146.child_mask()).iter() {
                    rt.tick();
                    rz146.descend_to_byte(h152);
                    for h153 in (rz146.child_mask()).iter() {
                      rt.tick();
                      rz146.descend_to_byte(h153);
                      for h154 in (rz146.child_mask()).iter() {
                        rt.tick();
                        rz146.descend_to_byte(h154);
                        wz145.descend_to(&rz146.path()[0..8]);
                        let mut s155 = zp::Space::new();
                        {
                          let mut wz156 = s155.write_zipper();
                          for h157 in (rz146.child_mask()).iter() {
                            rt.tick();
                            rz146.descend_to_byte(h157);
                            let hp161 = [h157];
                            for h158 in (rz146.child_mask()).iter() {
                              rt.tick();
                              rz146.descend_to_byte(h158);
                              let hp162 = [h158];
                              for h159 in (rz146.child_mask()).iter() {
                                rt.tick();
                                rz146.descend_to_byte(h159);
                                let hp163 = [h159];
                                for h160 in (rz146.child_mask()).iter() {
                                  rt.tick();
                                  let hp164 = [h160];
                                  let p165 = [h157, h158, h159, h160];
                                  wz156.descend_to(&p165);
                                  wz156.set_val(());
                                  wz156.ascend(4);
                                }
                                rz146.ascend_byte();
                              }
                              rz146.ascend_byte();
                            }
                            rz146.ascend_byte();
                          }
                        }
                        let s166 = zp::raf(&L33, &s155);
                        wz145.join_map_into(s166);
                        wz145.join_into(&rz146);
                        wz145.ascend(8);
                        rz146.ascend_byte();
                      }
                      rz146.ascend_byte();
                    }
                    rz146.ascend_byte();
                  }
                  rz146.ascend_byte();
                }
                rz146.ascend_byte();
              }
              rz146.ascend_byte();
            }
            rz146.ascend_byte();
          }
          rz146.ascend_byte();
        }
      }
    }
    let mut z167 = s144.read_zipper();
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        for h4 in (rz3.child_mask()).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          let hp43 = [h4];
          for h5 in (rz3.child_mask()).iter() {
            rt.tick();
            rz3.descend_to_byte(h5);
            let hp44 = [h5];
            for h6 in (rz3.child_mask()).iter() {
              rt.tick();
              rz3.descend_to_byte(h6);
              let hp45 = [h6];
              for h7 in (rz3.child_mask()).iter() {
                rt.tick();
                rz3.descend_to_byte(h7);
                let hp46 = [h7];
                let s47 = zp::single(&rz3.path()[0..4]);
                let s48 = zp::inter(&s47, &L1);
                let s49 = zp::tails_union(&s48);
                let s50 = zp::tails_union(&s49);
                let s51 = zp::tails_union(&s50);
                let s52 = zp::tails_union(&s51);
                let s54 = zp::inter(&s47, &L3);
                let s55 = zp::tails_union(&s54);
                let s56 = zp::tails_union(&s55);
                let s57 = zp::tails_union(&s56);
                let s58 = zp::tails_union(&s57);
                let s60 = zp::inter(&s47, &L5);
                let s61 = zp::tails_union(&s60);
                let s62 = zp::tails_union(&s61);
                let s63 = zp::tails_union(&s62);
                let s64 = zp::tails_union(&s63);
                let s66 = zp::inter(&s47, &L7);
                let s67 = zp::tails_union(&s66);
                let s68 = zp::tails_union(&s67);
                let s69 = zp::tails_union(&s68);
                let s70 = zp::tails_union(&s69);
                let s72 = zp::inter(&s47, &L9);
                let s73 = zp::tails_union(&s72);
                let s74 = zp::tails_union(&s73);
                let s75 = zp::tails_union(&s74);
                let s76 = zp::tails_union(&s75);
                let s78 = zp::inter(&s47, &L11);
                let s79 = zp::tails_union(&s78);
                let s80 = zp::tails_union(&s79);
                let s81 = zp::tails_union(&s80);
                let s82 = zp::tails_union(&s81);
                let s84 = zp::inter(&s47, &L13);
                let s85 = zp::tails_union(&s84);
                let s86 = zp::tails_union(&s85);
                let s87 = zp::tails_union(&s86);
                let s88 = zp::tails_union(&s87);
                let s90 = zp::inter(&s47, &L15);
                let s91 = zp::tails_union(&s90);
                let s92 = zp::tails_union(&s91);
                let s93 = zp::tails_union(&s92);
                let s94 = zp::tails_union(&s93);
                let s96 = zp::inter(&s47, &L17);
                let s97 = zp::tails_union(&s96);
                let s98 = zp::tails_union(&s97);
                let s99 = zp::tails_union(&s98);
                let s100 = zp::tails_union(&s99);
                let s102 = zp::inter(&s47, &L19);
                let s103 = zp::tails_union(&s102);
                let s104 = zp::tails_union(&s103);
                let s105 = zp::tails_union(&s104);
                let s106 = zp::tails_union(&s105);
                let s108 = zp::inter(&s47, &L21);
                let s109 = zp::tails_union(&s108);
                let s110 = zp::tails_union(&s109);
                let s111 = zp::tails_union(&s110);
                let s112 = zp::tails_union(&s111);
                let s114 = zp::inter(&s47, &L23);
                let s115 = zp::tails_union(&s114);
                let s116 = zp::tails_union(&s115);
                let s117 = zp::tails_union(&s116);
                let s118 = zp::tails_union(&s117);
                let s120 = zp::inter(&s47, &L25);
                let s121 = zp::tails_union(&s120);
                let s122 = zp::tails_union(&s121);
                let s123 = zp::tails_union(&s122);
                let s124 = zp::tails_union(&s123);
                let s126 = zp::inter(&s47, &L27);
                let s127 = zp::tails_union(&s126);
                let s128 = zp::tails_union(&s127);
                let s129 = zp::tails_union(&s128);
                let s130 = zp::tails_union(&s129);
                let s132 = zp::inter(&s47, &L29);
                let s133 = zp::tails_union(&s132);
                let s134 = zp::tails_union(&s133);
                let s135 = zp::tails_union(&s134);
                let s136 = zp::tails_union(&s135);
                let s138 = zp::inter(&s47, &L31);
                let s139 = zp::tails_union(&s138);
                let s140 = zp::tails_union(&s139);
                let s141 = zp::tails_union(&s140);
                let s142 = zp::tails_union(&s141);
                z167.descend_to(&rz3.path()[0..4]);
                let s168 = z167.make_map();
                z167.ascend(4);
                for h8 in (rz3.child_mask()).iter() {
                  rt.tick();
                  rz3.descend_to_byte(h8);
                  let hp26 = [h8];
                  for h9 in (rz3.child_mask()).iter() {
                    rt.tick();
                    rz3.descend_to_byte(h9);
                    let hp27 = [h9];
                    for h10 in (rz3.child_mask()).iter() {
                      rt.tick();
                      rz3.descend_to_byte(h10);
                      let hp28 = [h10];
                      for h11 in (rz3.child_mask()).iter() {
                        rt.tick();
                        rz3.descend_to_byte(h11);
                        let hp29 = [h11];
                        for h12 in (rz3.child_mask()).iter() {
                          rt.tick();
                          rz3.descend_to_byte(h12);
                          let hp30 = [h12];
                          for h13 in (rz3.child_mask()).iter() {
                            rt.tick();
                            rz3.descend_to_byte(h13);
                            let hp31 = [h13];
                            for h14 in (rz3.child_mask()).iter() {
                              rt.tick();
                              rz3.descend_to_byte(h14);
                              let hp32 = [h14];
                              for h15 in (rz3.child_mask()).iter() {
                                rt.tick();
                                rz3.descend_to_byte(h15);
                                let hp33 = [h15];
                                for h16 in (rz3.child_mask()).iter() {
                                  rt.tick();
                                  rz3.descend_to_byte(h16);
                                  let hp34 = [h16];
                                  for h17 in (rz3.child_mask()).iter() {
                                    rt.tick();
                                    rz3.descend_to_byte(h17);
                                    let hp35 = [h17];
                                    for h18 in (rz3.child_mask()).iter() {
                                      rt.tick();
                                      rz3.descend_to_byte(h18);
                                      let hp36 = [h18];
                                      for h19 in (rz3.child_mask()).iter() {
                                        rt.tick();
                                        rz3.descend_to_byte(h19);
                                        let hp37 = [h19];
                                        for h20 in (rz3.child_mask()).iter() {
                                          rt.tick();
                                          rz3.descend_to_byte(h20);
                                          let hp38 = [h20];
                                          for h21 in (rz3.child_mask()).iter() {
                                            rt.tick();
                                            rz3.descend_to_byte(h21);
                                            let hp39 = [h21];
                                            for h22 in (rz3.child_mask()).iter() {
                                              rt.tick();
                                              rz3.descend_to_byte(h22);
                                              let hp40 = [h22];
                                              for h23 in (rz3.child_mask()).iter() {
                                                rt.tick();
                                                rz3.descend_to_byte(h23);
                                                let s24 = rz3.make_map();
                                                let hp41 = [h23];
                                                let s3677 = f172(rt, &s24, &rz3.path()[4..20], &s52, &s58, &s64, &s70, &s76, &s82, &s88, &s94, &s100, &s106, &s112, &s118, &s124, &s130, &s136, &s142, &s168, &rz3.path()[0..4], &s144);
                                                wz2.join_map_into(s3677);
                                                rz3.ascend_byte();
                                              }
                                              rz3.ascend_byte();
                                            }
                                            rz3.ascend_byte();
                                          }
                                          rz3.ascend_byte();
                                        }
                                        rz3.ascend_byte();
                                      }
                                      rz3.ascend_byte();
                                    }
                                    rz3.ascend_byte();
                                  }
                                  rz3.ascend_byte();
                                }
                                rz3.ascend_byte();
                              }
                              rz3.ascend_byte();
                            }
                            rz3.ascend_byte();
                          }
                          rz3.ascend_byte();
                        }
                        rz3.ascend_byte();
                      }
                      rz3.ascend_byte();
                    }
                    rz3.ascend_byte();
                  }
                  rz3.ascend_byte();
                }
                rz3.ascend_byte();
              }
              rz3.ascend_byte();
            }
            rz3.ascend_byte();
          }
          rz3.ascend_byte();
        }
      }
    }
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f4a6f10e25993ae0f0cc", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
