// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key be239a1653adecdf00d3
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2};
static const zf::Path K1{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2};
static const zf::Path K2{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1};
static const zf::Path K3{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1};
static const zf::Label L0d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1};
static const uint32_t L0e[] = {128};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1};
static const uint32_t L1e[] = {32};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2};
static const uint32_t L2e[] = {32};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1};
static const uint32_t L3e[] = {32};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2};
static const uint32_t L4e[] = {32};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1};
static const uint32_t L5e[] = {128, 256, 384, 512, 640, 768, 896, 1024, 1152, 1280, 1408, 1536, 1664, 1792, 1920, 2048};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2};
static const uint32_t L6e[] = {64, 128, 192, 256};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2};
static const uint32_t L7e[] = {64};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2};
static const uint32_t L8e[] = {64};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2};
static const uint32_t L9e[] = {64};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2};
static const uint32_t L10e[] = {64};
static zf::S L10 = zf::kEmpty;
static zf::S f773(zf::Rt& rt, zf::S q746, const zf::Path& q756, const zf::Path& q772);
static zf::S f631(zf::Rt& rt, zf::S q590, const zf::Path& q594, const zf::Path& q629, const zf::Path& q630);
static zf::S f475(zf::Rt& rt, zf::S q434, const zf::Path& q448, const zf::Path& q474);
static zf::S f319(zf::Rt& rt, zf::S q278, const zf::Path& q286, const zf::Path& q318);
static zf::S f2546(zf::Rt& rt, zf::S q2511, const zf::Path& q2513, const zf::Path& q2545);
static zf::S f2396(zf::Rt& rt, zf::S q2354, const zf::Path& q2366, const zf::Path& q2394, zf::S q2395);
static zf::S f2239(zf::Rt& rt, zf::S q2197, const zf::Path& q2203, const zf::Path& q2219, zf::S q2238);
static zf::S f2082(zf::Rt& rt, zf::S q2042, const zf::Path& q2081);
static zf::S f1927(zf::Rt& rt, zf::S q1916, const zf::Path& q1926);
static zf::S f3341(zf::Rt& rt, zf::S q3306, const zf::Path& q3308, const zf::Path& q3340);
static zf::S f3191(zf::Rt& rt, zf::S q3149, const zf::Path& q3161, const zf::Path& q3189, zf::S q3190);
static zf::S f3034(zf::Rt& rt, zf::S q2992, const zf::Path& q2998, const zf::Path& q3014, zf::S q3033);
static zf::S f2877(zf::Rt& rt, zf::S q2837, const zf::Path& q2876);
static zf::S f2722(zf::Rt& rt, zf::S q2711, const zf::Path& q2721);
static zf::S f4136(zf::Rt& rt, zf::S q4101, const zf::Path& q4103, const zf::Path& q4135);
static zf::S f3986(zf::Rt& rt, zf::S q3944, const zf::Path& q3956, const zf::Path& q3984, zf::S q3985);
static zf::S f3829(zf::Rt& rt, zf::S q3787, const zf::Path& q3793, const zf::Path& q3809, zf::S q3828);
static zf::S f3672(zf::Rt& rt, zf::S q3632, const zf::Path& q3671);
static zf::S f3517(zf::Rt& rt, zf::S q3506, const zf::Path& q3516);
static zf::S f4931(zf::Rt& rt, zf::S q4896, const zf::Path& q4898, const zf::Path& q4930);
static zf::S f4781(zf::Rt& rt, zf::S q4739, const zf::Path& q4751, const zf::Path& q4779, zf::S q4780);
static zf::S f4624(zf::Rt& rt, zf::S q4582, const zf::Path& q4588, const zf::Path& q4604, zf::S q4623);
static zf::S f4467(zf::Rt& rt, zf::S q4427, const zf::Path& q4466);
static zf::S f4312(zf::Rt& rt, zf::S q4301, const zf::Path& q4311);
static zf::S f5576(zf::Rt& rt, zf::S q5534, const zf::Path& q5546, const zf::Path& q5547, const zf::Path& q5575);
static zf::S f5419(zf::Rt& rt, zf::S q5379, const zf::Path& q5385, const zf::Path& q5401, const zf::Path& q5418);
static zf::S f5264(zf::Rt& rt, zf::S q5223, const zf::Path& q5262, zf::S q5263);
static zf::S f5108(zf::Rt& rt, zf::S q5096, const zf::Path& q5106, zf::S q5107);
static zf::S f6128(zf::Rt& rt, zf::S q6083, const zf::Path& q6095, const zf::Path& q6123, zf::S q6124, zf::S q6125, zf::S q6126, zf::S q6127);
static zf::S f5968(zf::Rt& rt, zf::S q5932, const zf::Path& q5938, const zf::Path& q5954, zf::S q5959, zf::S q5962, zf::S q5965, zf::S q5967);
static zf::S f5798(zf::Rt& rt, zf::S q5756, const zf::Path& q5795, const zf::Path& q5796, zf::S q5797);
static zf::S f5641(zf::Rt& rt, zf::S q5628, const zf::Path& q5638, const zf::Path& q5639, zf::S q5640);
static zf::S f1768(zf::Rt& rt, zf::S q1719, const zf::Path& q1723, const zf::Path& q1755, const zf::Path& q1760, zf::S q1761, zf::S q1762, zf::S q1763, zf::S q1764, zf::S q1765, const zf::Path& q1766, zf::S q1767);
static zf::S f1604(zf::Rt& rt, zf::S q1555, const zf::Path& q1569, const zf::Path& q1595, const zf::Path& q1596, zf::S q1597, zf::S q1598, zf::S q1599, zf::S q1600, zf::S q1601, const zf::Path& q1602, zf::S q1603);
static zf::S f1440(zf::Rt& rt, zf::S q1392, const zf::Path& q1400, const zf::Path& q1416, const zf::Path& q1432, zf::S q1433, zf::S q1434, zf::S q1435, zf::S q1436, zf::S q1437, const zf::Path& q1438, zf::S q1439);
static zf::S f1277(zf::Rt& rt, zf::S q1230, const zf::Path& q1232, const zf::Path& q1269, zf::S q1270, zf::S q1271, zf::S q1272, zf::S q1273, zf::S q1274, const zf::Path& q1275, zf::S q1276);
static zf::S f1115(zf::Rt& rt, zf::S q1062, const zf::Path& q1074, zf::S q1104, zf::S q1106, zf::S q1108, zf::S q1110, zf::S q1112, const zf::Path& q1113, zf::S q1114);
static zf::S f947(zf::Rt& rt, zf::S q119, const zf::Path& q125, const zf::Path& q157, zf::S q946);
static zf::S f773(zf::Rt& rt, zf::S q746, const zf::Path& q756, const zf::Path& q772) {
  zf::Store& st = rt.st;
  zf::S s774;
  {
    zf::Acc acc778(st);
    for (zf::Arcs it775(st, q746); it775.next();) {
      rt.tick();
      const zf::Label h776 = it775.label;
      const zf::S t777 = it775.target;
      const zf::Path hp888 = zf::Path::one(h776);
      const zf::Path p889 = zf::Path::cat(q756, hp888);
      zf::S s780;
      {
        zf::Acc acc784(st);
        for (zf::Arcs it781(st, t777); it781.next();) {
          rt.tick();
          const zf::Label h782 = it781.label;
          const zf::S t783 = it781.target;
          const zf::Path hp890 = zf::Path::one(h782);
          const zf::Path p891 = zf::Path::cat(p889, hp890);
          zf::S s786;
          {
            zf::Acc acc790(st);
            for (zf::Arcs it787(st, t783); it787.next();) {
              rt.tick();
              const zf::Label h788 = it787.label;
              const zf::S t789 = it787.target;
              const zf::Path hp892 = zf::Path::one(h788);
              const zf::Path p893 = zf::Path::cat(p891, hp892);
              const zf::Path p894 = zf::Path::cat(q772, p893);
              zf::S s792;
              {
                zf::Acc acc796(st);
                for (zf::Arcs it793(st, t789); it793.next();) {
                  rt.tick();
                  const zf::Label h794 = it793.label;
                  const zf::S t795 = it793.target;
                  const zf::Path hp895 = zf::Path::one(h794);
                  zf::S s798;
                  {
                    zf::Acc acc802(st);
                    for (zf::Arcs it799(st, t795); it799.next();) {
                      rt.tick();
                      const zf::Label h800 = it799.label;
                      const zf::S t801 = it799.target;
                      const zf::Path hp896 = zf::Path::one(h800);
                      const zf::Path p897 = zf::Path::cat(hp895, hp896);
                      zf::S s804;
                      {
                        zf::Acc acc808(st);
                        for (zf::Arcs it805(st, t801); it805.next();) {
                          rt.tick();
                          const zf::Label h806 = it805.label;
                          const zf::S t807 = it805.target;
                          const zf::Path hp898 = zf::Path::one(h806);
                          const zf::Path p899 = zf::Path::cat(p897, hp898);
                          zf::S s810;
                          {
                            zf::Acc acc814(st);
                            for (zf::Arcs it811(st, t807); it811.next();) {
                              rt.tick();
                              const zf::Label h812 = it811.label;
                              const zf::S t813 = it811.target;
                              const zf::Path hp900 = zf::Path::one(h812);
                              const zf::Path p901 = zf::Path::cat(p899, hp900);
                              zf::S s816;
                              {
                                zf::Acc acc820(st);
                                for (zf::Arcs it817(st, t813); it817.next();) {
                                  rt.tick();
                                  const zf::Label h818 = it817.label;
                                  const zf::S t819 = it817.target;
                                  const zf::Path hp902 = zf::Path::one(h818);
                                  const zf::Path p903 = zf::Path::cat(p901, hp902);
                                  zf::S s822;
                                  {
                                    zf::Acc acc826(st);
                                    for (zf::Arcs it823(st, t819); it823.next();) {
                                      rt.tick();
                                      const zf::Label h824 = it823.label;
                                      const zf::S t825 = it823.target;
                                      const zf::Path hp904 = zf::Path::one(h824);
                                      const zf::Path p905 = zf::Path::cat(p903, hp904);
                                      zf::S s828;
                                      {
                                        zf::Acc acc832(st);
                                        for (zf::Arcs it829(st, t825); it829.next();) {
                                          rt.tick();
                                          const zf::Label h830 = it829.label;
                                          const zf::S t831 = it829.target;
                                          const zf::Path hp906 = zf::Path::one(h830);
                                          const zf::Path p907 = zf::Path::cat(p905, hp906);
                                          zf::S s834;
                                          {
                                            zf::Acc acc838(st);
                                            for (zf::Arcs it835(st, t831); it835.next();) {
                                              rt.tick();
                                              const zf::Label h836 = it835.label;
                                              const zf::S t837 = it835.target;
                                              const zf::Path hp908 = zf::Path::one(h836);
                                              const zf::Path p909 = zf::Path::cat(p907, hp908);
                                              const zf::Path p910 = zf::Path::cat(p894, p909);
                                              zf::S s840;
                                              {
                                                zf::Acc acc844(st);
                                                for (zf::Arcs it841(st, t837); it841.next();) {
                                                rt.tick();
                                                const zf::Label h842 = it841.label;
                                                const zf::S t843 = it841.target;
                                                const zf::Path hp911 = zf::Path::one(h842);
                                                zf::S s846;
                                                {
                                                zf::Acc acc850(st);
                                                for (zf::Arcs it847(st, t843); it847.next();) {
                                                rt.tick();
                                                const zf::Label h848 = it847.label;
                                                const zf::S t849 = it847.target;
                                                const zf::Path hp912 = zf::Path::one(h848);
                                                const zf::Path p913 = zf::Path::cat(hp911, hp912);
                                                zf::S s852;
                                                {
                                                zf::Acc acc856(st);
                                                for (zf::Arcs it853(st, t849); it853.next();) {
                                                rt.tick();
                                                const zf::Label h854 = it853.label;
                                                const zf::S t855 = it853.target;
                                                const zf::Path hp914 = zf::Path::one(h854);
                                                const zf::Path p915 = zf::Path::cat(p913, hp914);
                                                zf::S s858;
                                                {
                                                zf::Acc acc862(st);
                                                for (zf::Arcs it859(st, t855); it859.next();) {
                                                rt.tick();
                                                const zf::Label h860 = it859.label;
                                                const zf::S t861 = it859.target;
                                                const zf::Path hp916 = zf::Path::one(h860);
                                                const zf::Path p917 = zf::Path::cat(p915, hp916);
                                                zf::S s864;
                                                {
                                                zf::Acc acc868(st);
                                                for (zf::Arcs it865(st, t861); it865.next();) {
                                                rt.tick();
                                                const zf::Label h866 = it865.label;
                                                const zf::S t867 = it865.target;
                                                const zf::Path hp918 = zf::Path::one(h866);
                                                const zf::Path p919 = zf::Path::cat(p917, hp918);
                                                zf::S s870;
                                                {
                                                zf::Acc acc874(st);
                                                for (zf::Arcs it871(st, t867); it871.next();) {
                                                rt.tick();
                                                const zf::Label h872 = it871.label;
                                                const zf::S t873 = it871.target;
                                                const zf::Path hp920 = zf::Path::one(h872);
                                                const zf::Path p921 = zf::Path::cat(p919, hp920);
                                                zf::S s876;
                                                {
                                                zf::Acc acc880(st);
                                                for (zf::Arcs it877(st, t873); it877.next();) {
                                                rt.tick();
                                                const zf::Label h878 = it877.label;
                                                const zf::S t879 = it877.target;
                                                const zf::Path hp922 = zf::Path::one(h878);
                                                const zf::Path p923 = zf::Path::cat(p921, hp922);
                                                zf::S s882;
                                                {
                                                zf::Acc acc886(st);
                                                for (zf::Arcs it883(st, t879); it883.next();) {
                                                rt.tick();
                                                const zf::Label h884 = it883.label;
                                                const zf::S t885 = it883.target;
                                                const zf::Path hp924 = zf::Path::one(h884);
                                                const zf::Path p925 = zf::Path::cat(p923, hp924);
                                                const zf::Path p926 = zf::Path::cat(p910, p925);
                                                const zf::S r887 = zf::mat(st, zf::single(st, p926));
                                                acc886.add(r887);
                                                }
                                                s882 = acc886.done();
                                                }
                                                const zf::S r881 = s882;
                                                acc880.add(r881);
                                                }
                                                s876 = acc880.done();
                                                }
                                                const zf::S r875 = s876;
                                                acc874.add(r875);
                                                }
                                                s870 = acc874.done();
                                                }
                                                const zf::S r869 = s870;
                                                acc868.add(r869);
                                                }
                                                s864 = acc868.done();
                                                }
                                                const zf::S r863 = s864;
                                                acc862.add(r863);
                                                }
                                                s858 = acc862.done();
                                                }
                                                const zf::S r857 = s858;
                                                acc856.add(r857);
                                                }
                                                s852 = acc856.done();
                                                }
                                                const zf::S r851 = s852;
                                                acc850.add(r851);
                                                }
                                                s846 = acc850.done();
                                                }
                                                const zf::S r845 = s846;
                                                acc844.add(r845);
                                                }
                                                s840 = acc844.done();
                                              }
                                              const zf::S r839 = s840;
                                              acc838.add(r839);
                                            }
                                            s834 = acc838.done();
                                          }
                                          const zf::S r833 = s834;
                                          acc832.add(r833);
                                        }
                                        s828 = acc832.done();
                                      }
                                      const zf::S r827 = s828;
                                      acc826.add(r827);
                                    }
                                    s822 = acc826.done();
                                  }
                                  const zf::S r821 = s822;
                                  acc820.add(r821);
                                }
                                s816 = acc820.done();
                              }
                              const zf::S r815 = s816;
                              acc814.add(r815);
                            }
                            s810 = acc814.done();
                          }
                          const zf::S r809 = s810;
                          acc808.add(r809);
                        }
                        s804 = acc808.done();
                      }
                      const zf::S r803 = s804;
                      acc802.add(r803);
                    }
                    s798 = acc802.done();
                  }
                  const zf::S r797 = s798;
                  acc796.add(r797);
                }
                s792 = acc796.done();
              }
              const zf::S r791 = s792;
              acc790.add(r791);
            }
            s786 = acc790.done();
          }
          const zf::S r785 = s786;
          acc784.add(r785);
        }
        s780 = acc784.done();
      }
      const zf::S r779 = s780;
      acc778.add(r779);
    }
    s774 = acc778.done();
  }
  return s774;
}
static zf::S f631(zf::Rt& rt, zf::S q590, const zf::Path& q594, const zf::Path& q629, const zf::Path& q630) {
  zf::Store& st = rt.st;
  zf::S s632;
  {
    zf::Acc acc636(st);
    for (zf::Arcs it633(st, q590); it633.next();) {
      rt.tick();
      const zf::Label h634 = it633.label;
      const zf::S t635 = it633.target;
      const zf::Path hp929 = zf::Path::one(h634);
      const zf::Path p930 = zf::Path::cat(q594, hp929);
      zf::S s638;
      {
        zf::Acc acc642(st);
        for (zf::Arcs it639(st, t635); it639.next();) {
          rt.tick();
          const zf::Label h640 = it639.label;
          const zf::S t641 = it639.target;
          const zf::Path hp931 = zf::Path::one(h640);
          const zf::Path p932 = zf::Path::cat(p930, hp931);
          zf::S s644;
          {
            zf::Acc acc648(st);
            for (zf::Arcs it645(st, t641); it645.next();) {
              rt.tick();
              const zf::Label h646 = it645.label;
              const zf::S t647 = it645.target;
              const zf::Path hp933 = zf::Path::one(h646);
              const zf::Path p934 = zf::Path::cat(p932, hp933);
              zf::S s650;
              {
                zf::Acc acc654(st);
                for (zf::Arcs it651(st, t647); it651.next();) {
                  rt.tick();
                  const zf::Label h652 = it651.label;
                  const zf::S t653 = it651.target;
                  const zf::Path hp935 = zf::Path::one(h652);
                  const zf::Path p936 = zf::Path::cat(p934, hp935);
                  zf::S s656;
                  {
                    zf::Acc acc660(st);
                    for (zf::Arcs it657(st, t653); it657.next();) {
                      rt.tick();
                      const zf::Label h658 = it657.label;
                      const zf::S t659 = it657.target;
                      const zf::Path hp937 = zf::Path::one(h658);
                      const zf::Path p938 = zf::Path::cat(p936, hp937);
                      zf::S s662;
                      {
                        zf::Acc acc666(st);
                        for (zf::Arcs it663(st, t659); it663.next();) {
                          rt.tick();
                          const zf::Label h664 = it663.label;
                          const zf::S t665 = it663.target;
                          zf::S s668;
                          {
                            zf::Acc acc672(st);
                            for (zf::Arcs it669(st, t665); it669.next();) {
                              rt.tick();
                              const zf::Label h670 = it669.label;
                              const zf::S t671 = it669.target;
                              const zf::Path hp757 = zf::Path::one(h670);
                              zf::S s674;
                              {
                                zf::Acc acc678(st);
                                for (zf::Arcs it675(st, t671); it675.next();) {
                                  rt.tick();
                                  const zf::Label h676 = it675.label;
                                  const zf::S t677 = it675.target;
                                  const zf::Path hp758 = zf::Path::one(h676);
                                  const zf::Path p759 = zf::Path::cat(hp757, hp758);
                                  zf::S s680;
                                  {
                                    zf::Acc acc684(st);
                                    for (zf::Arcs it681(st, t677); it681.next();) {
                                      rt.tick();
                                      const zf::Label h682 = it681.label;
                                      const zf::S t683 = it681.target;
                                      const zf::Path hp760 = zf::Path::one(h682);
                                      const zf::Path p761 = zf::Path::cat(p759, hp760);
                                      zf::S s686;
                                      {
                                        zf::Acc acc690(st);
                                        for (zf::Arcs it687(st, t683); it687.next();) {
                                          rt.tick();
                                          const zf::Label h688 = it687.label;
                                          const zf::S t689 = it687.target;
                                          const zf::Path hp762 = zf::Path::one(h688);
                                          const zf::Path p763 = zf::Path::cat(p761, hp762);
                                          zf::S s692;
                                          {
                                            zf::Acc acc696(st);
                                            for (zf::Arcs it693(st, t689); it693.next();) {
                                              rt.tick();
                                              const zf::Label h694 = it693.label;
                                              const zf::S t695 = it693.target;
                                              const zf::Path hp764 = zf::Path::one(h694);
                                              const zf::Path p765 = zf::Path::cat(p763, hp764);
                                              zf::S s698;
                                              {
                                                zf::Acc acc702(st);
                                                for (zf::Arcs it699(st, t695); it699.next();) {
                                                rt.tick();
                                                const zf::Label h700 = it699.label;
                                                const zf::S t701 = it699.target;
                                                const zf::Path hp766 = zf::Path::one(h700);
                                                const zf::Path p767 = zf::Path::cat(p765, hp766);
                                                zf::S s704;
                                                {
                                                zf::Acc acc708(st);
                                                for (zf::Arcs it705(st, t701); it705.next();) {
                                                rt.tick();
                                                const zf::Label h706 = it705.label;
                                                const zf::S t707 = it705.target;
                                                const zf::Path hp768 = zf::Path::one(h706);
                                                const zf::Path p769 = zf::Path::cat(p767, hp768);
                                                zf::S s710;
                                                {
                                                zf::Acc acc714(st);
                                                for (zf::Arcs it711(st, t707); it711.next();) {
                                                rt.tick();
                                                const zf::Label h712 = it711.label;
                                                const zf::S t713 = it711.target;
                                                const zf::Path hp770 = zf::Path::one(h712);
                                                const zf::Path p771 = zf::Path::cat(p769, hp770);
                                                zf::S s716;
                                                {
                                                zf::Acc acc720(st);
                                                for (zf::Arcs it717(st, t713); it717.next();) {
                                                rt.tick();
                                                const zf::Label h718 = it717.label;
                                                const zf::S t719 = it717.target;
                                                const zf::Path hp747 = zf::Path::one(h718);
                                                zf::S s722;
                                                {
                                                zf::Acc acc726(st);
                                                for (zf::Arcs it723(st, t719); it723.next();) {
                                                rt.tick();
                                                const zf::Label h724 = it723.label;
                                                const zf::S t725 = it723.target;
                                                const zf::Path hp748 = zf::Path::one(h724);
                                                const zf::Path p749 = zf::Path::cat(hp747, hp748);
                                                zf::S s728;
                                                {
                                                zf::Acc acc732(st);
                                                for (zf::Arcs it729(st, t725); it729.next();) {
                                                rt.tick();
                                                const zf::Label h730 = it729.label;
                                                const zf::S t731 = it729.target;
                                                const zf::Path hp750 = zf::Path::one(h730);
                                                const zf::Path p751 = zf::Path::cat(p749, hp750);
                                                zf::S s734;
                                                {
                                                zf::Acc acc738(st);
                                                for (zf::Arcs it735(st, t731); it735.next();) {
                                                rt.tick();
                                                const zf::Label h736 = it735.label;
                                                const zf::S t737 = it735.target;
                                                const zf::Path hp752 = zf::Path::one(h736);
                                                const zf::Path p753 = zf::Path::cat(p751, hp752);
                                                zf::S s740;
                                                {
                                                zf::Acc acc744(st);
                                                for (zf::Arcs it741(st, t737); it741.next();) {
                                                rt.tick();
                                                const zf::Label h742 = it741.label;
                                                const zf::S t743 = it741.target;
                                                const zf::Path hp754 = zf::Path::one(h742);
                                                const zf::Path p755 = zf::Path::cat(p753, hp754);
                                                const zf::S s927 = f773(rt, t743, p755, p771);
                                                const zf::S r745 = s927;
                                                acc744.add(r745);
                                                }
                                                s740 = acc744.done();
                                                }
                                                const zf::S r739 = s740;
                                                acc738.add(r739);
                                                }
                                                s734 = acc738.done();
                                                }
                                                const zf::S r733 = s734;
                                                acc732.add(r733);
                                                }
                                                s728 = acc732.done();
                                                }
                                                const zf::S r727 = s728;
                                                acc726.add(r727);
                                                }
                                                s722 = acc726.done();
                                                }
                                                const zf::S r721 = s722;
                                                acc720.add(r721);
                                                }
                                                s716 = acc720.done();
                                                }
                                                const zf::S r715 = s716;
                                                acc714.add(r715);
                                                }
                                                s710 = acc714.done();
                                                }
                                                const zf::S r709 = s710;
                                                acc708.add(r709);
                                                }
                                                s704 = acc708.done();
                                                }
                                                const zf::S r703 = s704;
                                                acc702.add(r703);
                                                }
                                                s698 = acc702.done();
                                              }
                                              const zf::S r697 = s698;
                                              acc696.add(r697);
                                            }
                                            s692 = acc696.done();
                                          }
                                          const zf::S r691 = s692;
                                          acc690.add(r691);
                                        }
                                        s686 = acc690.done();
                                      }
                                      const zf::S r685 = s686;
                                      acc684.add(r685);
                                    }
                                    s680 = acc684.done();
                                  }
                                  const zf::S r679 = s680;
                                  acc678.add(r679);
                                }
                                s674 = acc678.done();
                              }
                              const zf::S r673 = s674;
                              acc672.add(r673);
                            }
                            s668 = acc672.done();
                          }
                          const zf::S s928 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L6), zf::base(s668)), zf::base(t665)));
                          const zf::Path hp939 = zf::Path::one(h664);
                          const zf::Path p940 = zf::Path::cat(p938, hp939);
                          const zf::Path p941 = zf::Path::cat(q629, p940);
                          const zf::Path p942 = zf::Path::cat(q630, p941);
                          const zf::S r667 = zf::mat(st, zf::wrap(zf::base(s928), p942));
                          acc666.add(r667);
                        }
                        s662 = acc666.done();
                      }
                      const zf::S r661 = s662;
                      acc660.add(r661);
                    }
                    s656 = acc660.done();
                  }
                  const zf::S r655 = s656;
                  acc654.add(r655);
                }
                s650 = acc654.done();
              }
              const zf::S r649 = s650;
              acc648.add(r649);
            }
            s644 = acc648.done();
          }
          const zf::S r643 = s644;
          acc642.add(r643);
        }
        s638 = acc642.done();
      }
      const zf::S r637 = s638;
      acc636.add(r637);
    }
    s632 = acc636.done();
  }
  return s632;
}
static zf::S f475(zf::Rt& rt, zf::S q434, const zf::Path& q448, const zf::Path& q474) {
  zf::Store& st = rt.st;
  zf::S s476;
  {
    zf::Acc acc480(st);
    for (zf::Arcs it477(st, q434); it477.next();) {
      rt.tick();
      const zf::Label h478 = it477.label;
      const zf::S t479 = it477.target;
      const zf::Path hp595 = zf::Path::one(h478);
      const zf::Path p596 = zf::Path::cat(q448, hp595);
      zf::S s482;
      {
        zf::Acc acc486(st);
        for (zf::Arcs it483(st, t479); it483.next();) {
          rt.tick();
          const zf::Label h484 = it483.label;
          const zf::S t485 = it483.target;
          const zf::Path hp597 = zf::Path::one(h484);
          zf::S s488;
          {
            zf::Acc acc492(st);
            for (zf::Arcs it489(st, t485); it489.next();) {
              rt.tick();
              const zf::Label h490 = it489.label;
              const zf::S t491 = it489.target;
              const zf::Path hp598 = zf::Path::one(h490);
              const zf::Path p599 = zf::Path::cat(hp597, hp598);
              zf::S s494;
              {
                zf::Acc acc498(st);
                for (zf::Arcs it495(st, t491); it495.next();) {
                  rt.tick();
                  const zf::Label h496 = it495.label;
                  const zf::S t497 = it495.target;
                  const zf::Path hp600 = zf::Path::one(h496);
                  const zf::Path p601 = zf::Path::cat(p599, hp600);
                  zf::S s500;
                  {
                    zf::Acc acc504(st);
                    for (zf::Arcs it501(st, t497); it501.next();) {
                      rt.tick();
                      const zf::Label h502 = it501.label;
                      const zf::S t503 = it501.target;
                      const zf::Path hp602 = zf::Path::one(h502);
                      const zf::Path p603 = zf::Path::cat(p601, hp602);
                      zf::S s506;
                      {
                        zf::Acc acc510(st);
                        for (zf::Arcs it507(st, t503); it507.next();) {
                          rt.tick();
                          const zf::Label h508 = it507.label;
                          const zf::S t509 = it507.target;
                          const zf::Path hp604 = zf::Path::one(h508);
                          const zf::Path p605 = zf::Path::cat(p603, hp604);
                          zf::S s512;
                          {
                            zf::Acc acc516(st);
                            for (zf::Arcs it513(st, t509); it513.next();) {
                              rt.tick();
                              const zf::Label h514 = it513.label;
                              const zf::S t515 = it513.target;
                              const zf::Path hp606 = zf::Path::one(h514);
                              const zf::Path p607 = zf::Path::cat(p605, hp606);
                              zf::S s518;
                              {
                                zf::Acc acc522(st);
                                for (zf::Arcs it519(st, t515); it519.next();) {
                                  rt.tick();
                                  const zf::Label h520 = it519.label;
                                  const zf::S t521 = it519.target;
                                  const zf::Path hp608 = zf::Path::one(h520);
                                  const zf::Path p609 = zf::Path::cat(p607, hp608);
                                  zf::S s524;
                                  {
                                    zf::Acc acc528(st);
                                    for (zf::Arcs it525(st, t521); it525.next();) {
                                      rt.tick();
                                      const zf::Label h526 = it525.label;
                                      const zf::S t527 = it525.target;
                                      const zf::Path hp610 = zf::Path::one(h526);
                                      const zf::Path p611 = zf::Path::cat(p609, hp610);
                                      const zf::Path p612 = zf::Path::cat(p596, p611);
                                      zf::S s530;
                                      {
                                        zf::Acc acc534(st);
                                        for (zf::Arcs it531(st, t527); it531.next();) {
                                          rt.tick();
                                          const zf::Label h532 = it531.label;
                                          const zf::S t533 = it531.target;
                                          const zf::Path hp613 = zf::Path::one(h532);
                                          zf::S s536;
                                          {
                                            zf::Acc acc540(st);
                                            for (zf::Arcs it537(st, t533); it537.next();) {
                                              rt.tick();
                                              const zf::Label h538 = it537.label;
                                              const zf::S t539 = it537.target;
                                              const zf::Path hp614 = zf::Path::one(h538);
                                              const zf::Path p615 = zf::Path::cat(hp613, hp614);
                                              zf::S s542;
                                              {
                                                zf::Acc acc546(st);
                                                for (zf::Arcs it543(st, t539); it543.next();) {
                                                rt.tick();
                                                const zf::Label h544 = it543.label;
                                                const zf::S t545 = it543.target;
                                                const zf::Path hp616 = zf::Path::one(h544);
                                                const zf::Path p617 = zf::Path::cat(p615, hp616);
                                                zf::S s548;
                                                {
                                                zf::Acc acc552(st);
                                                for (zf::Arcs it549(st, t545); it549.next();) {
                                                rt.tick();
                                                const zf::Label h550 = it549.label;
                                                const zf::S t551 = it549.target;
                                                const zf::Path hp618 = zf::Path::one(h550);
                                                const zf::Path p619 = zf::Path::cat(p617, hp618);
                                                zf::S s554;
                                                {
                                                zf::Acc acc558(st);
                                                for (zf::Arcs it555(st, t551); it555.next();) {
                                                rt.tick();
                                                const zf::Label h556 = it555.label;
                                                const zf::S t557 = it555.target;
                                                const zf::Path hp620 = zf::Path::one(h556);
                                                const zf::Path p621 = zf::Path::cat(p619, hp620);
                                                zf::S s560;
                                                {
                                                zf::Acc acc564(st);
                                                for (zf::Arcs it561(st, t557); it561.next();) {
                                                rt.tick();
                                                const zf::Label h562 = it561.label;
                                                const zf::S t563 = it561.target;
                                                const zf::Path hp622 = zf::Path::one(h562);
                                                const zf::Path p623 = zf::Path::cat(p621, hp622);
                                                zf::S s566;
                                                {
                                                zf::Acc acc570(st);
                                                for (zf::Arcs it567(st, t563); it567.next();) {
                                                rt.tick();
                                                const zf::Label h568 = it567.label;
                                                const zf::S t569 = it567.target;
                                                const zf::Path hp624 = zf::Path::one(h568);
                                                const zf::Path p625 = zf::Path::cat(p623, hp624);
                                                zf::S s572;
                                                {
                                                zf::Acc acc576(st);
                                                for (zf::Arcs it573(st, t569); it573.next();) {
                                                rt.tick();
                                                const zf::Label h574 = it573.label;
                                                const zf::S t575 = it573.target;
                                                const zf::Path hp626 = zf::Path::one(h574);
                                                const zf::Path p627 = zf::Path::cat(p625, hp626);
                                                const zf::Path p628 = zf::Path::cat(p612, p627);
                                                zf::S s578;
                                                {
                                                zf::Acc acc582(st);
                                                for (zf::Arcs it579(st, t575); it579.next();) {
                                                rt.tick();
                                                const zf::Label h580 = it579.label;
                                                const zf::S t581 = it579.target;
                                                const zf::Path hp591 = zf::Path::one(h580);
                                                zf::S s584;
                                                {
                                                zf::Acc acc588(st);
                                                for (zf::Arcs it585(st, t581); it585.next();) {
                                                rt.tick();
                                                const zf::Label h586 = it585.label;
                                                const zf::S t587 = it585.target;
                                                const zf::Path hp592 = zf::Path::one(h586);
                                                const zf::Path p593 = zf::Path::cat(hp591, hp592);
                                                const zf::S s943 = f631(rt, t587, p593, p628, q474);
                                                const zf::S r589 = s943;
                                                acc588.add(r589);
                                                }
                                                s584 = acc588.done();
                                                }
                                                const zf::S r583 = s584;
                                                acc582.add(r583);
                                                }
                                                s578 = acc582.done();
                                                }
                                                const zf::S r577 = s578;
                                                acc576.add(r577);
                                                }
                                                s572 = acc576.done();
                                                }
                                                const zf::S r571 = s572;
                                                acc570.add(r571);
                                                }
                                                s566 = acc570.done();
                                                }
                                                const zf::S r565 = s566;
                                                acc564.add(r565);
                                                }
                                                s560 = acc564.done();
                                                }
                                                const zf::S r559 = s560;
                                                acc558.add(r559);
                                                }
                                                s554 = acc558.done();
                                                }
                                                const zf::S r553 = s554;
                                                acc552.add(r553);
                                                }
                                                s548 = acc552.done();
                                                }
                                                const zf::S r547 = s548;
                                                acc546.add(r547);
                                                }
                                                s542 = acc546.done();
                                              }
                                              const zf::S r541 = s542;
                                              acc540.add(r541);
                                            }
                                            s536 = acc540.done();
                                          }
                                          const zf::S r535 = s536;
                                          acc534.add(r535);
                                        }
                                        s530 = acc534.done();
                                      }
                                      const zf::S r529 = s530;
                                      acc528.add(r529);
                                    }
                                    s524 = acc528.done();
                                  }
                                  const zf::S r523 = s524;
                                  acc522.add(r523);
                                }
                                s518 = acc522.done();
                              }
                              const zf::S r517 = s518;
                              acc516.add(r517);
                            }
                            s512 = acc516.done();
                          }
                          const zf::S r511 = s512;
                          acc510.add(r511);
                        }
                        s506 = acc510.done();
                      }
                      const zf::S r505 = s506;
                      acc504.add(r505);
                    }
                    s500 = acc504.done();
                  }
                  const zf::S r499 = s500;
                  acc498.add(r499);
                }
                s494 = acc498.done();
              }
              const zf::S r493 = s494;
              acc492.add(r493);
            }
            s488 = acc492.done();
          }
          const zf::S r487 = s488;
          acc486.add(r487);
        }
        s482 = acc486.done();
      }
      const zf::S r481 = s482;
      acc480.add(r481);
    }
    s476 = acc480.done();
  }
  return s476;
}
static zf::S f319(zf::Rt& rt, zf::S q278, const zf::Path& q286, const zf::Path& q318) {
  zf::Store& st = rt.st;
  zf::S s320;
  {
    zf::Acc acc324(st);
    for (zf::Arcs it321(st, q278); it321.next();) {
      rt.tick();
      const zf::Label h322 = it321.label;
      const zf::S t323 = it321.target;
      const zf::Path hp449 = zf::Path::one(h322);
      const zf::Path p450 = zf::Path::cat(q286, hp449);
      zf::S s326;
      {
        zf::Acc acc330(st);
        for (zf::Arcs it327(st, t323); it327.next();) {
          rt.tick();
          const zf::Label h328 = it327.label;
          const zf::S t329 = it327.target;
          const zf::Path hp451 = zf::Path::one(h328);
          const zf::Path p452 = zf::Path::cat(p450, hp451);
          zf::S s332;
          {
            zf::Acc acc336(st);
            for (zf::Arcs it333(st, t329); it333.next();) {
              rt.tick();
              const zf::Label h334 = it333.label;
              const zf::S t335 = it333.target;
              const zf::Path hp453 = zf::Path::one(h334);
              const zf::Path p454 = zf::Path::cat(p452, hp453);
              zf::S s338;
              {
                zf::Acc acc342(st);
                for (zf::Arcs it339(st, t335); it339.next();) {
                  rt.tick();
                  const zf::Label h340 = it339.label;
                  const zf::S t341 = it339.target;
                  const zf::Path hp455 = zf::Path::one(h340);
                  const zf::Path p456 = zf::Path::cat(p454, hp455);
                  const zf::Path p457 = zf::Path::cat(q318, p456);
                  zf::S s344;
                  {
                    zf::Acc acc348(st);
                    for (zf::Arcs it345(st, t341); it345.next();) {
                      rt.tick();
                      const zf::Label h346 = it345.label;
                      const zf::S t347 = it345.target;
                      const zf::Path hp458 = zf::Path::one(h346);
                      zf::S s350;
                      {
                        zf::Acc acc354(st);
                        for (zf::Arcs it351(st, t347); it351.next();) {
                          rt.tick();
                          const zf::Label h352 = it351.label;
                          const zf::S t353 = it351.target;
                          const zf::Path hp459 = zf::Path::one(h352);
                          const zf::Path p460 = zf::Path::cat(hp458, hp459);
                          zf::S s356;
                          {
                            zf::Acc acc360(st);
                            for (zf::Arcs it357(st, t353); it357.next();) {
                              rt.tick();
                              const zf::Label h358 = it357.label;
                              const zf::S t359 = it357.target;
                              const zf::Path hp461 = zf::Path::one(h358);
                              const zf::Path p462 = zf::Path::cat(p460, hp461);
                              zf::S s362;
                              {
                                zf::Acc acc366(st);
                                for (zf::Arcs it363(st, t359); it363.next();) {
                                  rt.tick();
                                  const zf::Label h364 = it363.label;
                                  const zf::S t365 = it363.target;
                                  const zf::Path hp463 = zf::Path::one(h364);
                                  const zf::Path p464 = zf::Path::cat(p462, hp463);
                                  zf::S s368;
                                  {
                                    zf::Acc acc372(st);
                                    for (zf::Arcs it369(st, t365); it369.next();) {
                                      rt.tick();
                                      const zf::Label h370 = it369.label;
                                      const zf::S t371 = it369.target;
                                      const zf::Path hp465 = zf::Path::one(h370);
                                      const zf::Path p466 = zf::Path::cat(p464, hp465);
                                      zf::S s374;
                                      {
                                        zf::Acc acc378(st);
                                        for (zf::Arcs it375(st, t371); it375.next();) {
                                          rt.tick();
                                          const zf::Label h376 = it375.label;
                                          const zf::S t377 = it375.target;
                                          const zf::Path hp467 = zf::Path::one(h376);
                                          const zf::Path p468 = zf::Path::cat(p466, hp467);
                                          zf::S s380;
                                          {
                                            zf::Acc acc384(st);
                                            for (zf::Arcs it381(st, t377); it381.next();) {
                                              rt.tick();
                                              const zf::Label h382 = it381.label;
                                              const zf::S t383 = it381.target;
                                              const zf::Path hp469 = zf::Path::one(h382);
                                              const zf::Path p470 = zf::Path::cat(p468, hp469);
                                              zf::S s386;
                                              {
                                                zf::Acc acc390(st);
                                                for (zf::Arcs it387(st, t383); it387.next();) {
                                                rt.tick();
                                                const zf::Label h388 = it387.label;
                                                const zf::S t389 = it387.target;
                                                const zf::Path hp471 = zf::Path::one(h388);
                                                const zf::Path p472 = zf::Path::cat(p470, hp471);
                                                const zf::Path p473 = zf::Path::cat(p457, p472);
                                                zf::S s392;
                                                {
                                                zf::Acc acc396(st);
                                                for (zf::Arcs it393(st, t389); it393.next();) {
                                                rt.tick();
                                                const zf::Label h394 = it393.label;
                                                const zf::S t395 = it393.target;
                                                const zf::Path hp435 = zf::Path::one(h394);
                                                zf::S s398;
                                                {
                                                zf::Acc acc402(st);
                                                for (zf::Arcs it399(st, t395); it399.next();) {
                                                rt.tick();
                                                const zf::Label h400 = it399.label;
                                                const zf::S t401 = it399.target;
                                                const zf::Path hp436 = zf::Path::one(h400);
                                                const zf::Path p437 = zf::Path::cat(hp435, hp436);
                                                zf::S s404;
                                                {
                                                zf::Acc acc408(st);
                                                for (zf::Arcs it405(st, t401); it405.next();) {
                                                rt.tick();
                                                const zf::Label h406 = it405.label;
                                                const zf::S t407 = it405.target;
                                                const zf::Path hp438 = zf::Path::one(h406);
                                                const zf::Path p439 = zf::Path::cat(p437, hp438);
                                                zf::S s410;
                                                {
                                                zf::Acc acc414(st);
                                                for (zf::Arcs it411(st, t407); it411.next();) {
                                                rt.tick();
                                                const zf::Label h412 = it411.label;
                                                const zf::S t413 = it411.target;
                                                const zf::Path hp440 = zf::Path::one(h412);
                                                const zf::Path p441 = zf::Path::cat(p439, hp440);
                                                zf::S s416;
                                                {
                                                zf::Acc acc420(st);
                                                for (zf::Arcs it417(st, t413); it417.next();) {
                                                rt.tick();
                                                const zf::Label h418 = it417.label;
                                                const zf::S t419 = it417.target;
                                                const zf::Path hp442 = zf::Path::one(h418);
                                                const zf::Path p443 = zf::Path::cat(p441, hp442);
                                                zf::S s422;
                                                {
                                                zf::Acc acc426(st);
                                                for (zf::Arcs it423(st, t419); it423.next();) {
                                                rt.tick();
                                                const zf::Label h424 = it423.label;
                                                const zf::S t425 = it423.target;
                                                const zf::Path hp444 = zf::Path::one(h424);
                                                const zf::Path p445 = zf::Path::cat(p443, hp444);
                                                zf::S s428;
                                                {
                                                zf::Acc acc432(st);
                                                for (zf::Arcs it429(st, t425); it429.next();) {
                                                rt.tick();
                                                const zf::Label h430 = it429.label;
                                                const zf::S t431 = it429.target;
                                                const zf::Path hp446 = zf::Path::one(h430);
                                                const zf::Path p447 = zf::Path::cat(p445, hp446);
                                                const zf::S s944 = f475(rt, t431, p447, p473);
                                                const zf::S r433 = s944;
                                                acc432.add(r433);
                                                }
                                                s428 = acc432.done();
                                                }
                                                const zf::S r427 = s428;
                                                acc426.add(r427);
                                                }
                                                s422 = acc426.done();
                                                }
                                                const zf::S r421 = s422;
                                                acc420.add(r421);
                                                }
                                                s416 = acc420.done();
                                                }
                                                const zf::S r415 = s416;
                                                acc414.add(r415);
                                                }
                                                s410 = acc414.done();
                                                }
                                                const zf::S r409 = s410;
                                                acc408.add(r409);
                                                }
                                                s404 = acc408.done();
                                                }
                                                const zf::S r403 = s404;
                                                acc402.add(r403);
                                                }
                                                s398 = acc402.done();
                                                }
                                                const zf::S r397 = s398;
                                                acc396.add(r397);
                                                }
                                                s392 = acc396.done();
                                                }
                                                const zf::S r391 = s392;
                                                acc390.add(r391);
                                                }
                                                s386 = acc390.done();
                                              }
                                              const zf::S r385 = s386;
                                              acc384.add(r385);
                                            }
                                            s380 = acc384.done();
                                          }
                                          const zf::S r379 = s380;
                                          acc378.add(r379);
                                        }
                                        s374 = acc378.done();
                                      }
                                      const zf::S r373 = s374;
                                      acc372.add(r373);
                                    }
                                    s368 = acc372.done();
                                  }
                                  const zf::S r367 = s368;
                                  acc366.add(r367);
                                }
                                s362 = acc366.done();
                              }
                              const zf::S r361 = s362;
                              acc360.add(r361);
                            }
                            s356 = acc360.done();
                          }
                          const zf::S r355 = s356;
                          acc354.add(r355);
                        }
                        s350 = acc354.done();
                      }
                      const zf::S r349 = s350;
                      acc348.add(r349);
                    }
                    s344 = acc348.done();
                  }
                  const zf::S r343 = s344;
                  acc342.add(r343);
                }
                s338 = acc342.done();
              }
              const zf::S r337 = s338;
              acc336.add(r337);
            }
            s332 = acc336.done();
          }
          const zf::S r331 = s332;
          acc330.add(r331);
        }
        s326 = acc330.done();
      }
      const zf::S r325 = s326;
      acc324.add(r325);
    }
    s320 = acc324.done();
  }
  return s320;
}
static zf::S f2546(zf::Rt& rt, zf::S q2511, const zf::Path& q2513, const zf::Path& q2545) {
  zf::Store& st = rt.st;
  zf::S s2547;
  {
    zf::Acc acc2551(st);
    for (zf::Arcs it2548(st, q2511); it2548.next();) {
      rt.tick();
      const zf::Label h2549 = it2548.label;
      const zf::S t2550 = it2548.target;
      const zf::Path hp2637 = zf::Path::one(h2549);
      const zf::Path p2638 = zf::Path::cat(q2513, hp2637);
      zf::S s2553;
      {
        zf::Acc acc2557(st);
        for (zf::Arcs it2554(st, t2550); it2554.next();) {
          rt.tick();
          const zf::Label h2555 = it2554.label;
          const zf::S t2556 = it2554.target;
          const zf::Path hp2639 = zf::Path::one(h2555);
          const zf::Path p2640 = zf::Path::cat(p2638, hp2639);
          zf::S s2559;
          {
            zf::Acc acc2563(st);
            for (zf::Arcs it2560(st, t2556); it2560.next();) {
              rt.tick();
              const zf::Label h2561 = it2560.label;
              const zf::S t2562 = it2560.target;
              const zf::Path hp2641 = zf::Path::one(h2561);
              const zf::Path p2642 = zf::Path::cat(p2640, hp2641);
              zf::S s2565;
              {
                zf::Acc acc2569(st);
                for (zf::Arcs it2566(st, t2562); it2566.next();) {
                  rt.tick();
                  const zf::Label h2567 = it2566.label;
                  const zf::S t2568 = it2566.target;
                  const zf::Path hp2643 = zf::Path::one(h2567);
                  const zf::Path p2644 = zf::Path::cat(p2642, hp2643);
                  zf::S s2571;
                  {
                    zf::Acc acc2575(st);
                    for (zf::Arcs it2572(st, t2568); it2572.next();) {
                      rt.tick();
                      const zf::Label h2573 = it2572.label;
                      const zf::S t2574 = it2572.target;
                      const zf::Path hp2645 = zf::Path::one(h2573);
                      const zf::Path p2646 = zf::Path::cat(p2644, hp2645);
                      zf::S s2577;
                      {
                        zf::Acc acc2581(st);
                        for (zf::Arcs it2578(st, t2574); it2578.next();) {
                          rt.tick();
                          const zf::Label h2579 = it2578.label;
                          const zf::S t2580 = it2578.target;
                          const zf::Path hp2647 = zf::Path::one(h2579);
                          const zf::Path p2648 = zf::Path::cat(p2646, hp2647);
                          zf::S s2583;
                          {
                            zf::Acc acc2587(st);
                            for (zf::Arcs it2584(st, t2580); it2584.next();) {
                              rt.tick();
                              const zf::Label h2585 = it2584.label;
                              const zf::S t2586 = it2584.target;
                              const zf::Path hp2649 = zf::Path::one(h2585);
                              const zf::Path p2650 = zf::Path::cat(p2648, hp2649);
                              const zf::Path p2651 = zf::Path::cat(q2545, p2650);
                              zf::S s2589;
                              {
                                zf::Acc acc2593(st);
                                for (zf::Arcs it2590(st, t2586); it2590.next();) {
                                  rt.tick();
                                  const zf::Label h2591 = it2590.label;
                                  const zf::S t2592 = it2590.target;
                                  const zf::Path hp2652 = zf::Path::one(h2591);
                                  zf::S s2595;
                                  {
                                    zf::Acc acc2599(st);
                                    for (zf::Arcs it2596(st, t2592); it2596.next();) {
                                      rt.tick();
                                      const zf::Label h2597 = it2596.label;
                                      const zf::S t2598 = it2596.target;
                                      const zf::Path hp2653 = zf::Path::one(h2597);
                                      const zf::Path p2654 = zf::Path::cat(hp2652, hp2653);
                                      zf::S s2601;
                                      {
                                        zf::Acc acc2605(st);
                                        for (zf::Arcs it2602(st, t2598); it2602.next();) {
                                          rt.tick();
                                          const zf::Label h2603 = it2602.label;
                                          const zf::S t2604 = it2602.target;
                                          const zf::Path hp2655 = zf::Path::one(h2603);
                                          const zf::Path p2656 = zf::Path::cat(p2654, hp2655);
                                          zf::S s2607;
                                          {
                                            zf::Acc acc2611(st);
                                            for (zf::Arcs it2608(st, t2604); it2608.next();) {
                                              rt.tick();
                                              const zf::Label h2609 = it2608.label;
                                              const zf::S t2610 = it2608.target;
                                              const zf::Path hp2657 = zf::Path::one(h2609);
                                              const zf::Path p2658 = zf::Path::cat(p2656, hp2657);
                                              zf::S s2613;
                                              {
                                                zf::Acc acc2617(st);
                                                for (zf::Arcs it2614(st, t2610); it2614.next();) {
                                                rt.tick();
                                                const zf::Label h2615 = it2614.label;
                                                const zf::S t2616 = it2614.target;
                                                const zf::Path hp2659 = zf::Path::one(h2615);
                                                const zf::Path p2660 = zf::Path::cat(p2658, hp2659);
                                                zf::S s2619;
                                                {
                                                zf::Acc acc2623(st);
                                                for (zf::Arcs it2620(st, t2616); it2620.next();) {
                                                rt.tick();
                                                const zf::Label h2621 = it2620.label;
                                                const zf::S t2622 = it2620.target;
                                                const zf::Path hp2661 = zf::Path::one(h2621);
                                                const zf::Path p2662 = zf::Path::cat(p2660, hp2661);
                                                zf::S s2625;
                                                {
                                                zf::Acc acc2629(st);
                                                for (zf::Arcs it2626(st, t2622); it2626.next();) {
                                                rt.tick();
                                                const zf::Label h2627 = it2626.label;
                                                const zf::S t2628 = it2626.target;
                                                const zf::Path hp2663 = zf::Path::one(h2627);
                                                const zf::Path p2664 = zf::Path::cat(p2662, hp2663);
                                                zf::S s2631;
                                                {
                                                zf::Acc acc2635(st);
                                                for (zf::Arcs it2632(st, t2628); it2632.next();) {
                                                rt.tick();
                                                const zf::Label h2633 = it2632.label;
                                                const zf::S t2634 = it2632.target;
                                                const zf::Path hp2665 = zf::Path::one(h2633);
                                                const zf::Path p2666 = zf::Path::cat(p2664, hp2665);
                                                const zf::Path p2667 = zf::Path::cat(p2651, p2666);
                                                const zf::Path p2668 = zf::Path::cat(K1, p2667);
                                                const zf::S r2636 = zf::mat(st, zf::single(st, p2668));
                                                acc2635.add(r2636);
                                                }
                                                s2631 = acc2635.done();
                                                }
                                                const zf::S r2630 = s2631;
                                                acc2629.add(r2630);
                                                }
                                                s2625 = acc2629.done();
                                                }
                                                const zf::S r2624 = s2625;
                                                acc2623.add(r2624);
                                                }
                                                s2619 = acc2623.done();
                                                }
                                                const zf::S r2618 = s2619;
                                                acc2617.add(r2618);
                                                }
                                                s2613 = acc2617.done();
                                              }
                                              const zf::S r2612 = s2613;
                                              acc2611.add(r2612);
                                            }
                                            s2607 = acc2611.done();
                                          }
                                          const zf::S r2606 = s2607;
                                          acc2605.add(r2606);
                                        }
                                        s2601 = acc2605.done();
                                      }
                                      const zf::S r2600 = s2601;
                                      acc2599.add(r2600);
                                    }
                                    s2595 = acc2599.done();
                                  }
                                  const zf::S r2594 = s2595;
                                  acc2593.add(r2594);
                                }
                                s2589 = acc2593.done();
                              }
                              const zf::S r2588 = s2589;
                              acc2587.add(r2588);
                            }
                            s2583 = acc2587.done();
                          }
                          const zf::S r2582 = s2583;
                          acc2581.add(r2582);
                        }
                        s2577 = acc2581.done();
                      }
                      const zf::S r2576 = s2577;
                      acc2575.add(r2576);
                    }
                    s2571 = acc2575.done();
                  }
                  const zf::S r2570 = s2571;
                  acc2569.add(r2570);
                }
                s2565 = acc2569.done();
              }
              const zf::S r2564 = s2565;
              acc2563.add(r2564);
            }
            s2559 = acc2563.done();
          }
          const zf::S r2558 = s2559;
          acc2557.add(r2558);
        }
        s2553 = acc2557.done();
      }
      const zf::S r2552 = s2553;
      acc2551.add(r2552);
    }
    s2547 = acc2551.done();
  }
  return s2547;
}
static zf::S f2396(zf::Rt& rt, zf::S q2354, const zf::Path& q2366, const zf::Path& q2394, zf::S q2395) {
  zf::Store& st = rt.st;
  zf::S s2397;
  {
    zf::Acc acc2401(st);
    for (zf::Arcs it2398(st, q2354); it2398.next();) {
      rt.tick();
      const zf::Label h2399 = it2398.label;
      const zf::S t2400 = it2398.target;
      const zf::Path hp2671 = zf::Path::one(h2399);
      const zf::Path p2672 = zf::Path::cat(q2366, hp2671);
      zf::S s2403;
      {
        zf::Acc acc2407(st);
        for (zf::Arcs it2404(st, t2400); it2404.next();) {
          rt.tick();
          const zf::Label h2405 = it2404.label;
          const zf::S t2406 = it2404.target;
          zf::S s2409;
          {
            zf::Acc acc2413(st);
            for (zf::Arcs it2410(st, t2406); it2410.next();) {
              rt.tick();
              const zf::Label h2411 = it2410.label;
              const zf::S t2412 = it2410.target;
              const zf::Path hp2514 = zf::Path::one(h2411);
              zf::S s2415;
              {
                zf::Acc acc2419(st);
                for (zf::Arcs it2416(st, t2412); it2416.next();) {
                  rt.tick();
                  const zf::Label h2417 = it2416.label;
                  const zf::S t2418 = it2416.target;
                  const zf::Path hp2515 = zf::Path::one(h2417);
                  const zf::Path p2516 = zf::Path::cat(hp2514, hp2515);
                  zf::S s2421;
                  {
                    zf::Acc acc2425(st);
                    for (zf::Arcs it2422(st, t2418); it2422.next();) {
                      rt.tick();
                      const zf::Label h2423 = it2422.label;
                      const zf::S t2424 = it2422.target;
                      const zf::Path hp2517 = zf::Path::one(h2423);
                      const zf::Path p2518 = zf::Path::cat(p2516, hp2517);
                      zf::S s2427;
                      {
                        zf::Acc acc2431(st);
                        for (zf::Arcs it2428(st, t2424); it2428.next();) {
                          rt.tick();
                          const zf::Label h2429 = it2428.label;
                          const zf::S t2430 = it2428.target;
                          const zf::Path hp2519 = zf::Path::one(h2429);
                          const zf::Path p2520 = zf::Path::cat(p2518, hp2519);
                          zf::S s2433;
                          {
                            zf::Acc acc2437(st);
                            for (zf::Arcs it2434(st, t2430); it2434.next();) {
                              rt.tick();
                              const zf::Label h2435 = it2434.label;
                              const zf::S t2436 = it2434.target;
                              const zf::Path hp2521 = zf::Path::one(h2435);
                              const zf::Path p2522 = zf::Path::cat(p2520, hp2521);
                              zf::S s2439;
                              {
                                zf::Acc acc2443(st);
                                for (zf::Arcs it2440(st, t2436); it2440.next();) {
                                  rt.tick();
                                  const zf::Label h2441 = it2440.label;
                                  const zf::S t2442 = it2440.target;
                                  const zf::Path hp2523 = zf::Path::one(h2441);
                                  const zf::Path p2524 = zf::Path::cat(p2522, hp2523);
                                  zf::S s2445;
                                  {
                                    zf::Acc acc2449(st);
                                    for (zf::Arcs it2446(st, t2442); it2446.next();) {
                                      rt.tick();
                                      const zf::Label h2447 = it2446.label;
                                      const zf::S t2448 = it2446.target;
                                      const zf::Path hp2525 = zf::Path::one(h2447);
                                      const zf::Path p2526 = zf::Path::cat(p2524, hp2525);
                                      zf::S s2451;
                                      {
                                        zf::Acc acc2455(st);
                                        for (zf::Arcs it2452(st, t2448); it2452.next();) {
                                          rt.tick();
                                          const zf::Label h2453 = it2452.label;
                                          const zf::S t2454 = it2452.target;
                                          const zf::Path hp2527 = zf::Path::one(h2453);
                                          const zf::Path p2528 = zf::Path::cat(p2526, hp2527);
                                          zf::S s2457;
                                          {
                                            zf::Acc acc2461(st);
                                            for (zf::Arcs it2458(st, t2454); it2458.next();) {
                                              rt.tick();
                                              const zf::Label h2459 = it2458.label;
                                              const zf::S t2460 = it2458.target;
                                              const zf::Path hp2529 = zf::Path::one(h2459);
                                              zf::S s2463;
                                              {
                                                zf::Acc acc2467(st);
                                                for (zf::Arcs it2464(st, t2460); it2464.next();) {
                                                rt.tick();
                                                const zf::Label h2465 = it2464.label;
                                                const zf::S t2466 = it2464.target;
                                                const zf::Path hp2530 = zf::Path::one(h2465);
                                                const zf::Path p2531 = zf::Path::cat(hp2529, hp2530);
                                                zf::S s2469;
                                                {
                                                zf::Acc acc2473(st);
                                                for (zf::Arcs it2470(st, t2466); it2470.next();) {
                                                rt.tick();
                                                const zf::Label h2471 = it2470.label;
                                                const zf::S t2472 = it2470.target;
                                                const zf::Path hp2532 = zf::Path::one(h2471);
                                                const zf::Path p2533 = zf::Path::cat(p2531, hp2532);
                                                zf::S s2475;
                                                {
                                                zf::Acc acc2479(st);
                                                for (zf::Arcs it2476(st, t2472); it2476.next();) {
                                                rt.tick();
                                                const zf::Label h2477 = it2476.label;
                                                const zf::S t2478 = it2476.target;
                                                const zf::Path hp2534 = zf::Path::one(h2477);
                                                const zf::Path p2535 = zf::Path::cat(p2533, hp2534);
                                                zf::S s2481;
                                                {
                                                zf::Acc acc2485(st);
                                                for (zf::Arcs it2482(st, t2478); it2482.next();) {
                                                rt.tick();
                                                const zf::Label h2483 = it2482.label;
                                                const zf::S t2484 = it2482.target;
                                                const zf::Path hp2536 = zf::Path::one(h2483);
                                                const zf::Path p2537 = zf::Path::cat(p2535, hp2536);
                                                zf::S s2487;
                                                {
                                                zf::Acc acc2491(st);
                                                for (zf::Arcs it2488(st, t2484); it2488.next();) {
                                                rt.tick();
                                                const zf::Label h2489 = it2488.label;
                                                const zf::S t2490 = it2488.target;
                                                const zf::Path hp2538 = zf::Path::one(h2489);
                                                const zf::Path p2539 = zf::Path::cat(p2537, hp2538);
                                                zf::S s2493;
                                                {
                                                zf::Acc acc2497(st);
                                                for (zf::Arcs it2494(st, t2490); it2494.next();) {
                                                rt.tick();
                                                const zf::Label h2495 = it2494.label;
                                                const zf::S t2496 = it2494.target;
                                                const zf::Path hp2540 = zf::Path::one(h2495);
                                                const zf::Path p2541 = zf::Path::cat(p2539, hp2540);
                                                zf::S s2499;
                                                {
                                                zf::Acc acc2503(st);
                                                for (zf::Arcs it2500(st, t2496); it2500.next();) {
                                                rt.tick();
                                                const zf::Label h2501 = it2500.label;
                                                const zf::S t2502 = it2500.target;
                                                const zf::Path hp2542 = zf::Path::one(h2501);
                                                const zf::Path p2543 = zf::Path::cat(p2541, hp2542);
                                                const zf::Path p2544 = zf::Path::cat(p2528, p2543);
                                                zf::S s2505;
                                                {
                                                zf::Acc acc2509(st);
                                                for (zf::Arcs it2506(st, t2502); it2506.next();) {
                                                rt.tick();
                                                const zf::Label h2507 = it2506.label;
                                                const zf::S t2508 = it2506.target;
                                                const zf::Path hp2512 = zf::Path::one(h2507);
                                                const zf::S s2669 = f2546(rt, t2508, hp2512, p2544);
                                                const zf::S r2510 = s2669;
                                                acc2509.add(r2510);
                                                }
                                                s2505 = acc2509.done();
                                                }
                                                const zf::S r2504 = s2505;
                                                acc2503.add(r2504);
                                                }
                                                s2499 = acc2503.done();
                                                }
                                                const zf::S r2498 = s2499;
                                                acc2497.add(r2498);
                                                }
                                                s2493 = acc2497.done();
                                                }
                                                const zf::S r2492 = s2493;
                                                acc2491.add(r2492);
                                                }
                                                s2487 = acc2491.done();
                                                }
                                                const zf::S r2486 = s2487;
                                                acc2485.add(r2486);
                                                }
                                                s2481 = acc2485.done();
                                                }
                                                const zf::S r2480 = s2481;
                                                acc2479.add(r2480);
                                                }
                                                s2475 = acc2479.done();
                                                }
                                                const zf::S r2474 = s2475;
                                                acc2473.add(r2474);
                                                }
                                                s2469 = acc2473.done();
                                                }
                                                const zf::S r2468 = s2469;
                                                acc2467.add(r2468);
                                                }
                                                s2463 = acc2467.done();
                                              }
                                              const zf::S r2462 = s2463;
                                              acc2461.add(r2462);
                                            }
                                            s2457 = acc2461.done();
                                          }
                                          const zf::S r2456 = s2457;
                                          acc2455.add(r2456);
                                        }
                                        s2451 = acc2455.done();
                                      }
                                      const zf::S r2450 = s2451;
                                      acc2449.add(r2450);
                                    }
                                    s2445 = acc2449.done();
                                  }
                                  const zf::S r2444 = s2445;
                                  acc2443.add(r2444);
                                }
                                s2439 = acc2443.done();
                              }
                              const zf::S r2438 = s2439;
                              acc2437.add(r2438);
                            }
                            s2433 = acc2437.done();
                          }
                          const zf::S r2432 = s2433;
                          acc2431.add(r2432);
                        }
                        s2427 = acc2431.done();
                      }
                      const zf::S r2426 = s2427;
                      acc2425.add(r2426);
                    }
                    s2421 = acc2425.done();
                  }
                  const zf::S r2420 = s2421;
                  acc2419.add(r2420);
                }
                s2415 = acc2419.done();
              }
              const zf::S r2414 = s2415;
              acc2413.add(r2414);
            }
            s2409 = acc2413.done();
          }
          const zf::Path hp2673 = zf::Path::one(h2405);
          zf::S s2670 = zf::kEmpty;
          if (zf::has_groups(st, t2406)) {
            const zf::Path p2674 = zf::Path::cat(p2672, hp2673);
            const zf::Path p2675 = zf::Path::cat(q2394, p2674);
            const zf::Path p2676 = zf::Path::cat(K2, p2675);
            s2670 = zf::mat(st, zf::uni(zf::base(q2395), zf::single(st, p2676)));
          }
          const zf::S r2408 = zf::mat(st, zf::uni(zf::base(s2409), zf::base(s2670)));
          acc2407.add(r2408);
        }
        s2403 = acc2407.done();
      }
      const zf::S r2402 = s2403;
      acc2401.add(r2402);
    }
    s2397 = acc2401.done();
  }
  return s2397;
}
static zf::S f2239(zf::Rt& rt, zf::S q2197, const zf::Path& q2203, const zf::Path& q2219, zf::S q2238) {
  zf::Store& st = rt.st;
  zf::S s2240;
  {
    zf::Acc acc2244(st);
    for (zf::Arcs it2241(st, q2197); it2241.next();) {
      rt.tick();
      const zf::Label h2242 = it2241.label;
      const zf::S t2243 = it2241.target;
      const zf::Path hp2367 = zf::Path::one(h2242);
      const zf::Path p2368 = zf::Path::cat(q2203, hp2367);
      zf::S s2246;
      {
        zf::Acc acc2250(st);
        for (zf::Arcs it2247(st, t2243); it2247.next();) {
          rt.tick();
          const zf::Label h2248 = it2247.label;
          const zf::S t2249 = it2247.target;
          const zf::Path hp2369 = zf::Path::one(h2248);
          const zf::Path p2370 = zf::Path::cat(p2368, hp2369);
          zf::S s2252;
          {
            zf::Acc acc2256(st);
            for (zf::Arcs it2253(st, t2249); it2253.next();) {
              rt.tick();
              const zf::Label h2254 = it2253.label;
              const zf::S t2255 = it2253.target;
              const zf::Path hp2371 = zf::Path::one(h2254);
              const zf::Path p2372 = zf::Path::cat(p2370, hp2371);
              zf::S s2258;
              {
                zf::Acc acc2262(st);
                for (zf::Arcs it2259(st, t2255); it2259.next();) {
                  rt.tick();
                  const zf::Label h2260 = it2259.label;
                  const zf::S t2261 = it2259.target;
                  const zf::Path hp2373 = zf::Path::one(h2260);
                  const zf::Path p2374 = zf::Path::cat(p2372, hp2373);
                  zf::S s2264;
                  {
                    zf::Acc acc2268(st);
                    for (zf::Arcs it2265(st, t2261); it2265.next();) {
                      rt.tick();
                      const zf::Label h2266 = it2265.label;
                      const zf::S t2267 = it2265.target;
                      const zf::Path hp2375 = zf::Path::one(h2266);
                      const zf::Path p2376 = zf::Path::cat(p2374, hp2375);
                      const zf::Path p2377 = zf::Path::cat(q2219, p2376);
                      zf::S s2270;
                      {
                        zf::Acc acc2274(st);
                        for (zf::Arcs it2271(st, t2267); it2271.next();) {
                          rt.tick();
                          const zf::Label h2272 = it2271.label;
                          const zf::S t2273 = it2271.target;
                          const zf::Path hp2378 = zf::Path::one(h2272);
                          zf::S s2276;
                          {
                            zf::Acc acc2280(st);
                            for (zf::Arcs it2277(st, t2273); it2277.next();) {
                              rt.tick();
                              const zf::Label h2278 = it2277.label;
                              const zf::S t2279 = it2277.target;
                              const zf::Path hp2379 = zf::Path::one(h2278);
                              const zf::Path p2380 = zf::Path::cat(hp2378, hp2379);
                              zf::S s2282;
                              {
                                zf::Acc acc2286(st);
                                for (zf::Arcs it2283(st, t2279); it2283.next();) {
                                  rt.tick();
                                  const zf::Label h2284 = it2283.label;
                                  const zf::S t2285 = it2283.target;
                                  const zf::Path hp2381 = zf::Path::one(h2284);
                                  const zf::Path p2382 = zf::Path::cat(p2380, hp2381);
                                  zf::S s2288;
                                  {
                                    zf::Acc acc2292(st);
                                    for (zf::Arcs it2289(st, t2285); it2289.next();) {
                                      rt.tick();
                                      const zf::Label h2290 = it2289.label;
                                      const zf::S t2291 = it2289.target;
                                      const zf::Path hp2383 = zf::Path::one(h2290);
                                      const zf::Path p2384 = zf::Path::cat(p2382, hp2383);
                                      zf::S s2294;
                                      {
                                        zf::Acc acc2298(st);
                                        for (zf::Arcs it2295(st, t2291); it2295.next();) {
                                          rt.tick();
                                          const zf::Label h2296 = it2295.label;
                                          const zf::S t2297 = it2295.target;
                                          const zf::Path hp2385 = zf::Path::one(h2296);
                                          const zf::Path p2386 = zf::Path::cat(p2384, hp2385);
                                          zf::S s2300;
                                          {
                                            zf::Acc acc2304(st);
                                            for (zf::Arcs it2301(st, t2297); it2301.next();) {
                                              rt.tick();
                                              const zf::Label h2302 = it2301.label;
                                              const zf::S t2303 = it2301.target;
                                              const zf::Path hp2387 = zf::Path::one(h2302);
                                              const zf::Path p2388 = zf::Path::cat(p2386, hp2387);
                                              zf::S s2306;
                                              {
                                                zf::Acc acc2310(st);
                                                for (zf::Arcs it2307(st, t2303); it2307.next();) {
                                                rt.tick();
                                                const zf::Label h2308 = it2307.label;
                                                const zf::S t2309 = it2307.target;
                                                const zf::Path hp2389 = zf::Path::one(h2308);
                                                const zf::Path p2390 = zf::Path::cat(p2388, hp2389);
                                                zf::S s2312;
                                                {
                                                zf::Acc acc2316(st);
                                                for (zf::Arcs it2313(st, t2309); it2313.next();) {
                                                rt.tick();
                                                const zf::Label h2314 = it2313.label;
                                                const zf::S t2315 = it2313.target;
                                                const zf::Path hp2391 = zf::Path::one(h2314);
                                                const zf::Path p2392 = zf::Path::cat(p2390, hp2391);
                                                const zf::Path p2393 = zf::Path::cat(p2377, p2392);
                                                zf::S s2318;
                                                {
                                                zf::Acc acc2322(st);
                                                for (zf::Arcs it2319(st, t2315); it2319.next();) {
                                                rt.tick();
                                                const zf::Label h2320 = it2319.label;
                                                const zf::S t2321 = it2319.target;
                                                const zf::Path hp2355 = zf::Path::one(h2320);
                                                zf::S s2324;
                                                {
                                                zf::Acc acc2328(st);
                                                for (zf::Arcs it2325(st, t2321); it2325.next();) {
                                                rt.tick();
                                                const zf::Label h2326 = it2325.label;
                                                const zf::S t2327 = it2325.target;
                                                const zf::Path hp2356 = zf::Path::one(h2326);
                                                const zf::Path p2357 = zf::Path::cat(hp2355, hp2356);
                                                zf::S s2330;
                                                {
                                                zf::Acc acc2334(st);
                                                for (zf::Arcs it2331(st, t2327); it2331.next();) {
                                                rt.tick();
                                                const zf::Label h2332 = it2331.label;
                                                const zf::S t2333 = it2331.target;
                                                const zf::Path hp2358 = zf::Path::one(h2332);
                                                const zf::Path p2359 = zf::Path::cat(p2357, hp2358);
                                                zf::S s2336;
                                                {
                                                zf::Acc acc2340(st);
                                                for (zf::Arcs it2337(st, t2333); it2337.next();) {
                                                rt.tick();
                                                const zf::Label h2338 = it2337.label;
                                                const zf::S t2339 = it2337.target;
                                                const zf::Path hp2360 = zf::Path::one(h2338);
                                                const zf::Path p2361 = zf::Path::cat(p2359, hp2360);
                                                zf::S s2342;
                                                {
                                                zf::Acc acc2346(st);
                                                for (zf::Arcs it2343(st, t2339); it2343.next();) {
                                                rt.tick();
                                                const zf::Label h2344 = it2343.label;
                                                const zf::S t2345 = it2343.target;
                                                const zf::Path hp2362 = zf::Path::one(h2344);
                                                const zf::Path p2363 = zf::Path::cat(p2361, hp2362);
                                                zf::S s2348;
                                                {
                                                zf::Acc acc2352(st);
                                                for (zf::Arcs it2349(st, t2345); it2349.next();) {
                                                rt.tick();
                                                const zf::Label h2350 = it2349.label;
                                                const zf::S t2351 = it2349.target;
                                                const zf::Path hp2364 = zf::Path::one(h2350);
                                                const zf::Path p2365 = zf::Path::cat(p2363, hp2364);
                                                const zf::S s2677 = f2396(rt, t2351, p2365, p2393, q2238);
                                                const zf::S r2353 = s2677;
                                                acc2352.add(r2353);
                                                }
                                                s2348 = acc2352.done();
                                                }
                                                const zf::S r2347 = s2348;
                                                acc2346.add(r2347);
                                                }
                                                s2342 = acc2346.done();
                                                }
                                                const zf::S r2341 = s2342;
                                                acc2340.add(r2341);
                                                }
                                                s2336 = acc2340.done();
                                                }
                                                const zf::S r2335 = s2336;
                                                acc2334.add(r2335);
                                                }
                                                s2330 = acc2334.done();
                                                }
                                                const zf::S r2329 = s2330;
                                                acc2328.add(r2329);
                                                }
                                                s2324 = acc2328.done();
                                                }
                                                const zf::S r2323 = s2324;
                                                acc2322.add(r2323);
                                                }
                                                s2318 = acc2322.done();
                                                }
                                                const zf::S r2317 = s2318;
                                                acc2316.add(r2317);
                                                }
                                                s2312 = acc2316.done();
                                                }
                                                const zf::S r2311 = s2312;
                                                acc2310.add(r2311);
                                                }
                                                s2306 = acc2310.done();
                                              }
                                              const zf::S r2305 = s2306;
                                              acc2304.add(r2305);
                                            }
                                            s2300 = acc2304.done();
                                          }
                                          const zf::S r2299 = s2300;
                                          acc2298.add(r2299);
                                        }
                                        s2294 = acc2298.done();
                                      }
                                      const zf::S r2293 = s2294;
                                      acc2292.add(r2293);
                                    }
                                    s2288 = acc2292.done();
                                  }
                                  const zf::S r2287 = s2288;
                                  acc2286.add(r2287);
                                }
                                s2282 = acc2286.done();
                              }
                              const zf::S r2281 = s2282;
                              acc2280.add(r2281);
                            }
                            s2276 = acc2280.done();
                          }
                          const zf::S r2275 = s2276;
                          acc2274.add(r2275);
                        }
                        s2270 = acc2274.done();
                      }
                      const zf::S r2269 = s2270;
                      acc2268.add(r2269);
                    }
                    s2264 = acc2268.done();
                  }
                  const zf::S r2263 = s2264;
                  acc2262.add(r2263);
                }
                s2258 = acc2262.done();
              }
              const zf::S r2257 = s2258;
              acc2256.add(r2257);
            }
            s2252 = acc2256.done();
          }
          const zf::S r2251 = s2252;
          acc2250.add(r2251);
        }
        s2246 = acc2250.done();
      }
      const zf::S r2245 = s2246;
      acc2244.add(r2245);
    }
    s2240 = acc2244.done();
  }
  return s2240;
}
static zf::S f2082(zf::Rt& rt, zf::S q2042, const zf::Path& q2081) {
  zf::Store& st = rt.st;
  zf::S s2083;
  {
    zf::Acc acc2087(st);
    for (zf::Arcs it2084(st, q2042); it2084.next();) {
      rt.tick();
      const zf::Label h2085 = it2084.label;
      const zf::S t2086 = it2084.target;
      const zf::Path hp2220 = zf::Path::one(h2085);
      zf::S s2089;
      {
        zf::Acc acc2093(st);
        for (zf::Arcs it2090(st, t2086); it2090.next();) {
          rt.tick();
          const zf::Label h2091 = it2090.label;
          const zf::S t2092 = it2090.target;
          const zf::Path hp2221 = zf::Path::one(h2091);
          const zf::Path p2222 = zf::Path::cat(hp2220, hp2221);
          zf::S s2095;
          {
            zf::Acc acc2099(st);
            for (zf::Arcs it2096(st, t2092); it2096.next();) {
              rt.tick();
              const zf::Label h2097 = it2096.label;
              const zf::S t2098 = it2096.target;
              const zf::Path hp2223 = zf::Path::one(h2097);
              const zf::Path p2224 = zf::Path::cat(p2222, hp2223);
              zf::S s2101;
              {
                zf::Acc acc2105(st);
                for (zf::Arcs it2102(st, t2098); it2102.next();) {
                  rt.tick();
                  const zf::Label h2103 = it2102.label;
                  const zf::S t2104 = it2102.target;
                  const zf::Path hp2225 = zf::Path::one(h2103);
                  const zf::Path p2226 = zf::Path::cat(p2224, hp2225);
                  zf::S s2107;
                  {
                    zf::Acc acc2111(st);
                    for (zf::Arcs it2108(st, t2104); it2108.next();) {
                      rt.tick();
                      const zf::Label h2109 = it2108.label;
                      const zf::S t2110 = it2108.target;
                      const zf::Path hp2227 = zf::Path::one(h2109);
                      const zf::Path p2228 = zf::Path::cat(p2226, hp2227);
                      zf::S s2113;
                      {
                        zf::Acc acc2117(st);
                        for (zf::Arcs it2114(st, t2110); it2114.next();) {
                          rt.tick();
                          const zf::Label h2115 = it2114.label;
                          const zf::S t2116 = it2114.target;
                          const zf::Path hp2229 = zf::Path::one(h2115);
                          const zf::Path p2230 = zf::Path::cat(p2228, hp2229);
                          zf::S s2119;
                          {
                            zf::Acc acc2123(st);
                            for (zf::Arcs it2120(st, t2116); it2120.next();) {
                              rt.tick();
                              const zf::Label h2121 = it2120.label;
                              const zf::S t2122 = it2120.target;
                              const zf::Path hp2231 = zf::Path::one(h2121);
                              const zf::Path p2232 = zf::Path::cat(p2230, hp2231);
                              zf::S s2125;
                              {
                                zf::Acc acc2129(st);
                                for (zf::Arcs it2126(st, t2122); it2126.next();) {
                                  rt.tick();
                                  const zf::Label h2127 = it2126.label;
                                  const zf::S t2128 = it2126.target;
                                  const zf::Path hp2233 = zf::Path::one(h2127);
                                  const zf::Path p2234 = zf::Path::cat(p2232, hp2233);
                                  const zf::Path p2235 = zf::Path::cat(q2081, p2234);
                                  const zf::Path p2236 = zf::Path::cat(K0, p2235);
                                  const zf::S s2237 = zf::mat(st, zf::uni(zf::base(L7), zf::single(st, p2236)));
                                  zf::S s2131;
                                  {
                                    zf::Acc acc2135(st);
                                    for (zf::Arcs it2132(st, t2128); it2132.next();) {
                                      rt.tick();
                                      const zf::Label h2133 = it2132.label;
                                      const zf::S t2134 = it2132.target;
                                      const zf::Path hp2204 = zf::Path::one(h2133);
                                      zf::S s2137;
                                      {
                                        zf::Acc acc2141(st);
                                        for (zf::Arcs it2138(st, t2134); it2138.next();) {
                                          rt.tick();
                                          const zf::Label h2139 = it2138.label;
                                          const zf::S t2140 = it2138.target;
                                          const zf::Path hp2205 = zf::Path::one(h2139);
                                          const zf::Path p2206 = zf::Path::cat(hp2204, hp2205);
                                          zf::S s2143;
                                          {
                                            zf::Acc acc2147(st);
                                            for (zf::Arcs it2144(st, t2140); it2144.next();) {
                                              rt.tick();
                                              const zf::Label h2145 = it2144.label;
                                              const zf::S t2146 = it2144.target;
                                              const zf::Path hp2207 = zf::Path::one(h2145);
                                              const zf::Path p2208 = zf::Path::cat(p2206, hp2207);
                                              zf::S s2149;
                                              {
                                                zf::Acc acc2153(st);
                                                for (zf::Arcs it2150(st, t2146); it2150.next();) {
                                                rt.tick();
                                                const zf::Label h2151 = it2150.label;
                                                const zf::S t2152 = it2150.target;
                                                const zf::Path hp2209 = zf::Path::one(h2151);
                                                const zf::Path p2210 = zf::Path::cat(p2208, hp2209);
                                                zf::S s2155;
                                                {
                                                zf::Acc acc2159(st);
                                                for (zf::Arcs it2156(st, t2152); it2156.next();) {
                                                rt.tick();
                                                const zf::Label h2157 = it2156.label;
                                                const zf::S t2158 = it2156.target;
                                                const zf::Path hp2211 = zf::Path::one(h2157);
                                                const zf::Path p2212 = zf::Path::cat(p2210, hp2211);
                                                zf::S s2161;
                                                {
                                                zf::Acc acc2165(st);
                                                for (zf::Arcs it2162(st, t2158); it2162.next();) {
                                                rt.tick();
                                                const zf::Label h2163 = it2162.label;
                                                const zf::S t2164 = it2162.target;
                                                const zf::Path hp2213 = zf::Path::one(h2163);
                                                const zf::Path p2214 = zf::Path::cat(p2212, hp2213);
                                                zf::S s2167;
                                                {
                                                zf::Acc acc2171(st);
                                                for (zf::Arcs it2168(st, t2164); it2168.next();) {
                                                rt.tick();
                                                const zf::Label h2169 = it2168.label;
                                                const zf::S t2170 = it2168.target;
                                                const zf::Path hp2215 = zf::Path::one(h2169);
                                                const zf::Path p2216 = zf::Path::cat(p2214, hp2215);
                                                zf::S s2173;
                                                {
                                                zf::Acc acc2177(st);
                                                for (zf::Arcs it2174(st, t2170); it2174.next();) {
                                                rt.tick();
                                                const zf::Label h2175 = it2174.label;
                                                const zf::S t2176 = it2174.target;
                                                const zf::Path hp2217 = zf::Path::one(h2175);
                                                const zf::Path p2218 = zf::Path::cat(p2216, hp2217);
                                                zf::S s2179;
                                                {
                                                zf::Acc acc2183(st);
                                                for (zf::Arcs it2180(st, t2176); it2180.next();) {
                                                rt.tick();
                                                const zf::Label h2181 = it2180.label;
                                                const zf::S t2182 = it2180.target;
                                                const zf::Path hp2198 = zf::Path::one(h2181);
                                                zf::S s2185;
                                                {
                                                zf::Acc acc2189(st);
                                                for (zf::Arcs it2186(st, t2182); it2186.next();) {
                                                rt.tick();
                                                const zf::Label h2187 = it2186.label;
                                                const zf::S t2188 = it2186.target;
                                                const zf::Path hp2199 = zf::Path::one(h2187);
                                                const zf::Path p2200 = zf::Path::cat(hp2198, hp2199);
                                                zf::S s2191;
                                                {
                                                zf::Acc acc2195(st);
                                                for (zf::Arcs it2192(st, t2188); it2192.next();) {
                                                rt.tick();
                                                const zf::Label h2193 = it2192.label;
                                                const zf::S t2194 = it2192.target;
                                                const zf::Path hp2201 = zf::Path::one(h2193);
                                                const zf::Path p2202 = zf::Path::cat(p2200, hp2201);
                                                const zf::S s2678 = f2239(rt, t2194, p2202, p2218, s2237);
                                                const zf::S r2196 = s2678;
                                                acc2195.add(r2196);
                                                }
                                                s2191 = acc2195.done();
                                                }
                                                const zf::S r2190 = s2191;
                                                acc2189.add(r2190);
                                                }
                                                s2185 = acc2189.done();
                                                }
                                                const zf::S r2184 = s2185;
                                                acc2183.add(r2184);
                                                }
                                                s2179 = acc2183.done();
                                                }
                                                const zf::S r2178 = s2179;
                                                acc2177.add(r2178);
                                                }
                                                s2173 = acc2177.done();
                                                }
                                                const zf::S r2172 = s2173;
                                                acc2171.add(r2172);
                                                }
                                                s2167 = acc2171.done();
                                                }
                                                const zf::S r2166 = s2167;
                                                acc2165.add(r2166);
                                                }
                                                s2161 = acc2165.done();
                                                }
                                                const zf::S r2160 = s2161;
                                                acc2159.add(r2160);
                                                }
                                                s2155 = acc2159.done();
                                                }
                                                const zf::S r2154 = s2155;
                                                acc2153.add(r2154);
                                                }
                                                s2149 = acc2153.done();
                                              }
                                              const zf::S r2148 = s2149;
                                              acc2147.add(r2148);
                                            }
                                            s2143 = acc2147.done();
                                          }
                                          const zf::S r2142 = s2143;
                                          acc2141.add(r2142);
                                        }
                                        s2137 = acc2141.done();
                                      }
                                      const zf::S r2136 = s2137;
                                      acc2135.add(r2136);
                                    }
                                    s2131 = acc2135.done();
                                  }
                                  const zf::S r2130 = s2131;
                                  acc2129.add(r2130);
                                }
                                s2125 = acc2129.done();
                              }
                              const zf::S r2124 = s2125;
                              acc2123.add(r2124);
                            }
                            s2119 = acc2123.done();
                          }
                          const zf::S r2118 = s2119;
                          acc2117.add(r2118);
                        }
                        s2113 = acc2117.done();
                      }
                      const zf::S r2112 = s2113;
                      acc2111.add(r2112);
                    }
                    s2107 = acc2111.done();
                  }
                  const zf::S r2106 = s2107;
                  acc2105.add(r2106);
                }
                s2101 = acc2105.done();
              }
              const zf::S r2100 = s2101;
              acc2099.add(r2100);
            }
            s2095 = acc2099.done();
          }
          const zf::S r2094 = s2095;
          acc2093.add(r2094);
        }
        s2089 = acc2093.done();
      }
      const zf::S r2088 = s2089;
      acc2087.add(r2088);
    }
    s2083 = acc2087.done();
  }
  return s2083;
}
static zf::S f1927(zf::Rt& rt, zf::S q1916, const zf::Path& q1926) {
  zf::Store& st = rt.st;
  zf::S s1928;
  {
    zf::Acc acc1932(st);
    for (zf::Arcs it1929(st, q1916); it1929.next();) {
      rt.tick();
      const zf::Label h1930 = it1929.label;
      const zf::S t1931 = it1929.target;
      const zf::Path hp2043 = zf::Path::one(h1930);
      const zf::Path p2044 = zf::Path::cat(q1926, hp2043);
      zf::S s1934;
      {
        zf::Acc acc1938(st);
        for (zf::Arcs it1935(st, t1931); it1935.next();) {
          rt.tick();
          const zf::Label h1936 = it1935.label;
          const zf::S t1937 = it1935.target;
          const zf::Path hp2045 = zf::Path::one(h1936);
          const zf::Path p2046 = zf::Path::cat(p2044, hp2045);
          zf::S s1940;
          {
            zf::Acc acc1944(st);
            for (zf::Arcs it1941(st, t1937); it1941.next();) {
              rt.tick();
              const zf::Label h1942 = it1941.label;
              const zf::S t1943 = it1941.target;
              const zf::Path hp2047 = zf::Path::one(h1942);
              const zf::Path p2048 = zf::Path::cat(p2046, hp2047);
              zf::S s1946;
              {
                zf::Acc acc1950(st);
                for (zf::Arcs it1947(st, t1943); it1947.next();) {
                  rt.tick();
                  const zf::Label h1948 = it1947.label;
                  const zf::S t1949 = it1947.target;
                  const zf::Path hp2049 = zf::Path::one(h1948);
                  zf::S s1952;
                  {
                    zf::Acc acc1956(st);
                    for (zf::Arcs it1953(st, t1949); it1953.next();) {
                      rt.tick();
                      const zf::Label h1954 = it1953.label;
                      const zf::S t1955 = it1953.target;
                      const zf::Path hp2050 = zf::Path::one(h1954);
                      const zf::Path p2051 = zf::Path::cat(hp2049, hp2050);
                      zf::S s1958;
                      {
                        zf::Acc acc1962(st);
                        for (zf::Arcs it1959(st, t1955); it1959.next();) {
                          rt.tick();
                          const zf::Label h1960 = it1959.label;
                          const zf::S t1961 = it1959.target;
                          const zf::Path hp2052 = zf::Path::one(h1960);
                          const zf::Path p2053 = zf::Path::cat(p2051, hp2052);
                          zf::S s1964;
                          {
                            zf::Acc acc1968(st);
                            for (zf::Arcs it1965(st, t1961); it1965.next();) {
                              rt.tick();
                              const zf::Label h1966 = it1965.label;
                              const zf::S t1967 = it1965.target;
                              const zf::Path hp2054 = zf::Path::one(h1966);
                              const zf::Path p2055 = zf::Path::cat(p2053, hp2054);
                              zf::S s1970;
                              {
                                zf::Acc acc1974(st);
                                for (zf::Arcs it1971(st, t1967); it1971.next();) {
                                  rt.tick();
                                  const zf::Label h1972 = it1971.label;
                                  const zf::S t1973 = it1971.target;
                                  const zf::Path hp2056 = zf::Path::one(h1972);
                                  const zf::Path p2057 = zf::Path::cat(p2055, hp2056);
                                  zf::S s1976;
                                  {
                                    zf::Acc acc1980(st);
                                    for (zf::Arcs it1977(st, t1973); it1977.next();) {
                                      rt.tick();
                                      const zf::Label h1978 = it1977.label;
                                      const zf::S t1979 = it1977.target;
                                      const zf::Path hp2058 = zf::Path::one(h1978);
                                      const zf::Path p2059 = zf::Path::cat(p2057, hp2058);
                                      zf::S s1982;
                                      {
                                        zf::Acc acc1986(st);
                                        for (zf::Arcs it1983(st, t1979); it1983.next();) {
                                          rt.tick();
                                          const zf::Label h1984 = it1983.label;
                                          const zf::S t1985 = it1983.target;
                                          const zf::Path hp2060 = zf::Path::one(h1984);
                                          const zf::Path p2061 = zf::Path::cat(p2059, hp2060);
                                          zf::S s1988;
                                          {
                                            zf::Acc acc1992(st);
                                            for (zf::Arcs it1989(st, t1985); it1989.next();) {
                                              rt.tick();
                                              const zf::Label h1990 = it1989.label;
                                              const zf::S t1991 = it1989.target;
                                              const zf::Path hp2062 = zf::Path::one(h1990);
                                              const zf::Path p2063 = zf::Path::cat(p2061, hp2062);
                                              const zf::Path p2064 = zf::Path::cat(p2048, p2063);
                                              zf::S s1994;
                                              {
                                                zf::Acc acc1998(st);
                                                for (zf::Arcs it1995(st, t1991); it1995.next();) {
                                                rt.tick();
                                                const zf::Label h1996 = it1995.label;
                                                const zf::S t1997 = it1995.target;
                                                const zf::Path hp2065 = zf::Path::one(h1996);
                                                zf::S s2000;
                                                {
                                                zf::Acc acc2004(st);
                                                for (zf::Arcs it2001(st, t1997); it2001.next();) {
                                                rt.tick();
                                                const zf::Label h2002 = it2001.label;
                                                const zf::S t2003 = it2001.target;
                                                const zf::Path hp2066 = zf::Path::one(h2002);
                                                const zf::Path p2067 = zf::Path::cat(hp2065, hp2066);
                                                zf::S s2006;
                                                {
                                                zf::Acc acc2010(st);
                                                for (zf::Arcs it2007(st, t2003); it2007.next();) {
                                                rt.tick();
                                                const zf::Label h2008 = it2007.label;
                                                const zf::S t2009 = it2007.target;
                                                const zf::Path hp2068 = zf::Path::one(h2008);
                                                const zf::Path p2069 = zf::Path::cat(p2067, hp2068);
                                                zf::S s2012;
                                                {
                                                zf::Acc acc2016(st);
                                                for (zf::Arcs it2013(st, t2009); it2013.next();) {
                                                rt.tick();
                                                const zf::Label h2014 = it2013.label;
                                                const zf::S t2015 = it2013.target;
                                                const zf::Path hp2070 = zf::Path::one(h2014);
                                                const zf::Path p2071 = zf::Path::cat(p2069, hp2070);
                                                zf::S s2018;
                                                {
                                                zf::Acc acc2022(st);
                                                for (zf::Arcs it2019(st, t2015); it2019.next();) {
                                                rt.tick();
                                                const zf::Label h2020 = it2019.label;
                                                const zf::S t2021 = it2019.target;
                                                const zf::Path hp2072 = zf::Path::one(h2020);
                                                const zf::Path p2073 = zf::Path::cat(p2071, hp2072);
                                                zf::S s2024;
                                                {
                                                zf::Acc acc2028(st);
                                                for (zf::Arcs it2025(st, t2021); it2025.next();) {
                                                rt.tick();
                                                const zf::Label h2026 = it2025.label;
                                                const zf::S t2027 = it2025.target;
                                                const zf::Path hp2074 = zf::Path::one(h2026);
                                                const zf::Path p2075 = zf::Path::cat(p2073, hp2074);
                                                zf::S s2030;
                                                {
                                                zf::Acc acc2034(st);
                                                for (zf::Arcs it2031(st, t2027); it2031.next();) {
                                                rt.tick();
                                                const zf::Label h2032 = it2031.label;
                                                const zf::S t2033 = it2031.target;
                                                const zf::Path hp2076 = zf::Path::one(h2032);
                                                const zf::Path p2077 = zf::Path::cat(p2075, hp2076);
                                                zf::S s2036;
                                                {
                                                zf::Acc acc2040(st);
                                                for (zf::Arcs it2037(st, t2033); it2037.next();) {
                                                rt.tick();
                                                const zf::Label h2038 = it2037.label;
                                                const zf::S t2039 = it2037.target;
                                                const zf::Path hp2078 = zf::Path::one(h2038);
                                                const zf::Path p2079 = zf::Path::cat(p2077, hp2078);
                                                const zf::Path p2080 = zf::Path::cat(p2064, p2079);
                                                const zf::S s2679 = f2082(rt, t2039, p2080);
                                                const zf::S r2041 = s2679;
                                                acc2040.add(r2041);
                                                }
                                                s2036 = acc2040.done();
                                                }
                                                const zf::S r2035 = s2036;
                                                acc2034.add(r2035);
                                                }
                                                s2030 = acc2034.done();
                                                }
                                                const zf::S r2029 = s2030;
                                                acc2028.add(r2029);
                                                }
                                                s2024 = acc2028.done();
                                                }
                                                const zf::S r2023 = s2024;
                                                acc2022.add(r2023);
                                                }
                                                s2018 = acc2022.done();
                                                }
                                                const zf::S r2017 = s2018;
                                                acc2016.add(r2017);
                                                }
                                                s2012 = acc2016.done();
                                                }
                                                const zf::S r2011 = s2012;
                                                acc2010.add(r2011);
                                                }
                                                s2006 = acc2010.done();
                                                }
                                                const zf::S r2005 = s2006;
                                                acc2004.add(r2005);
                                                }
                                                s2000 = acc2004.done();
                                                }
                                                const zf::S r1999 = s2000;
                                                acc1998.add(r1999);
                                                }
                                                s1994 = acc1998.done();
                                              }
                                              const zf::S r1993 = s1994;
                                              acc1992.add(r1993);
                                            }
                                            s1988 = acc1992.done();
                                          }
                                          const zf::S r1987 = s1988;
                                          acc1986.add(r1987);
                                        }
                                        s1982 = acc1986.done();
                                      }
                                      const zf::S r1981 = s1982;
                                      acc1980.add(r1981);
                                    }
                                    s1976 = acc1980.done();
                                  }
                                  const zf::S r1975 = s1976;
                                  acc1974.add(r1975);
                                }
                                s1970 = acc1974.done();
                              }
                              const zf::S r1969 = s1970;
                              acc1968.add(r1969);
                            }
                            s1964 = acc1968.done();
                          }
                          const zf::S r1963 = s1964;
                          acc1962.add(r1963);
                        }
                        s1958 = acc1962.done();
                      }
                      const zf::S r1957 = s1958;
                      acc1956.add(r1957);
                    }
                    s1952 = acc1956.done();
                  }
                  const zf::S r1951 = s1952;
                  acc1950.add(r1951);
                }
                s1946 = acc1950.done();
              }
              const zf::S r1945 = s1946;
              acc1944.add(r1945);
            }
            s1940 = acc1944.done();
          }
          const zf::S r1939 = s1940;
          acc1938.add(r1939);
        }
        s1934 = acc1938.done();
      }
      const zf::S r1933 = s1934;
      acc1932.add(r1933);
    }
    s1928 = acc1932.done();
  }
  return s1928;
}
static zf::S f3341(zf::Rt& rt, zf::S q3306, const zf::Path& q3308, const zf::Path& q3340) {
  zf::Store& st = rt.st;
  zf::S s3342;
  {
    zf::Acc acc3346(st);
    for (zf::Arcs it3343(st, q3306); it3343.next();) {
      rt.tick();
      const zf::Label h3344 = it3343.label;
      const zf::S t3345 = it3343.target;
      const zf::Path hp3432 = zf::Path::one(h3344);
      const zf::Path p3433 = zf::Path::cat(q3308, hp3432);
      zf::S s3348;
      {
        zf::Acc acc3352(st);
        for (zf::Arcs it3349(st, t3345); it3349.next();) {
          rt.tick();
          const zf::Label h3350 = it3349.label;
          const zf::S t3351 = it3349.target;
          const zf::Path hp3434 = zf::Path::one(h3350);
          const zf::Path p3435 = zf::Path::cat(p3433, hp3434);
          zf::S s3354;
          {
            zf::Acc acc3358(st);
            for (zf::Arcs it3355(st, t3351); it3355.next();) {
              rt.tick();
              const zf::Label h3356 = it3355.label;
              const zf::S t3357 = it3355.target;
              const zf::Path hp3436 = zf::Path::one(h3356);
              const zf::Path p3437 = zf::Path::cat(p3435, hp3436);
              zf::S s3360;
              {
                zf::Acc acc3364(st);
                for (zf::Arcs it3361(st, t3357); it3361.next();) {
                  rt.tick();
                  const zf::Label h3362 = it3361.label;
                  const zf::S t3363 = it3361.target;
                  const zf::Path hp3438 = zf::Path::one(h3362);
                  const zf::Path p3439 = zf::Path::cat(p3437, hp3438);
                  zf::S s3366;
                  {
                    zf::Acc acc3370(st);
                    for (zf::Arcs it3367(st, t3363); it3367.next();) {
                      rt.tick();
                      const zf::Label h3368 = it3367.label;
                      const zf::S t3369 = it3367.target;
                      const zf::Path hp3440 = zf::Path::one(h3368);
                      const zf::Path p3441 = zf::Path::cat(p3439, hp3440);
                      zf::S s3372;
                      {
                        zf::Acc acc3376(st);
                        for (zf::Arcs it3373(st, t3369); it3373.next();) {
                          rt.tick();
                          const zf::Label h3374 = it3373.label;
                          const zf::S t3375 = it3373.target;
                          const zf::Path hp3442 = zf::Path::one(h3374);
                          const zf::Path p3443 = zf::Path::cat(p3441, hp3442);
                          zf::S s3378;
                          {
                            zf::Acc acc3382(st);
                            for (zf::Arcs it3379(st, t3375); it3379.next();) {
                              rt.tick();
                              const zf::Label h3380 = it3379.label;
                              const zf::S t3381 = it3379.target;
                              const zf::Path hp3444 = zf::Path::one(h3380);
                              const zf::Path p3445 = zf::Path::cat(p3443, hp3444);
                              const zf::Path p3446 = zf::Path::cat(q3340, p3445);
                              zf::S s3384;
                              {
                                zf::Acc acc3388(st);
                                for (zf::Arcs it3385(st, t3381); it3385.next();) {
                                  rt.tick();
                                  const zf::Label h3386 = it3385.label;
                                  const zf::S t3387 = it3385.target;
                                  const zf::Path hp3447 = zf::Path::one(h3386);
                                  zf::S s3390;
                                  {
                                    zf::Acc acc3394(st);
                                    for (zf::Arcs it3391(st, t3387); it3391.next();) {
                                      rt.tick();
                                      const zf::Label h3392 = it3391.label;
                                      const zf::S t3393 = it3391.target;
                                      const zf::Path hp3448 = zf::Path::one(h3392);
                                      const zf::Path p3449 = zf::Path::cat(hp3447, hp3448);
                                      zf::S s3396;
                                      {
                                        zf::Acc acc3400(st);
                                        for (zf::Arcs it3397(st, t3393); it3397.next();) {
                                          rt.tick();
                                          const zf::Label h3398 = it3397.label;
                                          const zf::S t3399 = it3397.target;
                                          const zf::Path hp3450 = zf::Path::one(h3398);
                                          const zf::Path p3451 = zf::Path::cat(p3449, hp3450);
                                          zf::S s3402;
                                          {
                                            zf::Acc acc3406(st);
                                            for (zf::Arcs it3403(st, t3399); it3403.next();) {
                                              rt.tick();
                                              const zf::Label h3404 = it3403.label;
                                              const zf::S t3405 = it3403.target;
                                              const zf::Path hp3452 = zf::Path::one(h3404);
                                              const zf::Path p3453 = zf::Path::cat(p3451, hp3452);
                                              zf::S s3408;
                                              {
                                                zf::Acc acc3412(st);
                                                for (zf::Arcs it3409(st, t3405); it3409.next();) {
                                                rt.tick();
                                                const zf::Label h3410 = it3409.label;
                                                const zf::S t3411 = it3409.target;
                                                const zf::Path hp3454 = zf::Path::one(h3410);
                                                const zf::Path p3455 = zf::Path::cat(p3453, hp3454);
                                                zf::S s3414;
                                                {
                                                zf::Acc acc3418(st);
                                                for (zf::Arcs it3415(st, t3411); it3415.next();) {
                                                rt.tick();
                                                const zf::Label h3416 = it3415.label;
                                                const zf::S t3417 = it3415.target;
                                                const zf::Path hp3456 = zf::Path::one(h3416);
                                                const zf::Path p3457 = zf::Path::cat(p3455, hp3456);
                                                zf::S s3420;
                                                {
                                                zf::Acc acc3424(st);
                                                for (zf::Arcs it3421(st, t3417); it3421.next();) {
                                                rt.tick();
                                                const zf::Label h3422 = it3421.label;
                                                const zf::S t3423 = it3421.target;
                                                const zf::Path hp3458 = zf::Path::one(h3422);
                                                const zf::Path p3459 = zf::Path::cat(p3457, hp3458);
                                                zf::S s3426;
                                                {
                                                zf::Acc acc3430(st);
                                                for (zf::Arcs it3427(st, t3423); it3427.next();) {
                                                rt.tick();
                                                const zf::Label h3428 = it3427.label;
                                                const zf::S t3429 = it3427.target;
                                                const zf::Path hp3460 = zf::Path::one(h3428);
                                                const zf::Path p3461 = zf::Path::cat(p3459, hp3460);
                                                const zf::Path p3462 = zf::Path::cat(p3446, p3461);
                                                const zf::Path p3463 = zf::Path::cat(K1, p3462);
                                                const zf::S r3431 = zf::mat(st, zf::single(st, p3463));
                                                acc3430.add(r3431);
                                                }
                                                s3426 = acc3430.done();
                                                }
                                                const zf::S r3425 = s3426;
                                                acc3424.add(r3425);
                                                }
                                                s3420 = acc3424.done();
                                                }
                                                const zf::S r3419 = s3420;
                                                acc3418.add(r3419);
                                                }
                                                s3414 = acc3418.done();
                                                }
                                                const zf::S r3413 = s3414;
                                                acc3412.add(r3413);
                                                }
                                                s3408 = acc3412.done();
                                              }
                                              const zf::S r3407 = s3408;
                                              acc3406.add(r3407);
                                            }
                                            s3402 = acc3406.done();
                                          }
                                          const zf::S r3401 = s3402;
                                          acc3400.add(r3401);
                                        }
                                        s3396 = acc3400.done();
                                      }
                                      const zf::S r3395 = s3396;
                                      acc3394.add(r3395);
                                    }
                                    s3390 = acc3394.done();
                                  }
                                  const zf::S r3389 = s3390;
                                  acc3388.add(r3389);
                                }
                                s3384 = acc3388.done();
                              }
                              const zf::S r3383 = s3384;
                              acc3382.add(r3383);
                            }
                            s3378 = acc3382.done();
                          }
                          const zf::S r3377 = s3378;
                          acc3376.add(r3377);
                        }
                        s3372 = acc3376.done();
                      }
                      const zf::S r3371 = s3372;
                      acc3370.add(r3371);
                    }
                    s3366 = acc3370.done();
                  }
                  const zf::S r3365 = s3366;
                  acc3364.add(r3365);
                }
                s3360 = acc3364.done();
              }
              const zf::S r3359 = s3360;
              acc3358.add(r3359);
            }
            s3354 = acc3358.done();
          }
          const zf::S r3353 = s3354;
          acc3352.add(r3353);
        }
        s3348 = acc3352.done();
      }
      const zf::S r3347 = s3348;
      acc3346.add(r3347);
    }
    s3342 = acc3346.done();
  }
  return s3342;
}
static zf::S f3191(zf::Rt& rt, zf::S q3149, const zf::Path& q3161, const zf::Path& q3189, zf::S q3190) {
  zf::Store& st = rt.st;
  zf::S s3192;
  {
    zf::Acc acc3196(st);
    for (zf::Arcs it3193(st, q3149); it3193.next();) {
      rt.tick();
      const zf::Label h3194 = it3193.label;
      const zf::S t3195 = it3193.target;
      const zf::Path hp3466 = zf::Path::one(h3194);
      const zf::Path p3467 = zf::Path::cat(q3161, hp3466);
      zf::S s3198;
      {
        zf::Acc acc3202(st);
        for (zf::Arcs it3199(st, t3195); it3199.next();) {
          rt.tick();
          const zf::Label h3200 = it3199.label;
          const zf::S t3201 = it3199.target;
          zf::S s3204;
          {
            zf::Acc acc3208(st);
            for (zf::Arcs it3205(st, t3201); it3205.next();) {
              rt.tick();
              const zf::Label h3206 = it3205.label;
              const zf::S t3207 = it3205.target;
              const zf::Path hp3309 = zf::Path::one(h3206);
              zf::S s3210;
              {
                zf::Acc acc3214(st);
                for (zf::Arcs it3211(st, t3207); it3211.next();) {
                  rt.tick();
                  const zf::Label h3212 = it3211.label;
                  const zf::S t3213 = it3211.target;
                  const zf::Path hp3310 = zf::Path::one(h3212);
                  const zf::Path p3311 = zf::Path::cat(hp3309, hp3310);
                  zf::S s3216;
                  {
                    zf::Acc acc3220(st);
                    for (zf::Arcs it3217(st, t3213); it3217.next();) {
                      rt.tick();
                      const zf::Label h3218 = it3217.label;
                      const zf::S t3219 = it3217.target;
                      const zf::Path hp3312 = zf::Path::one(h3218);
                      const zf::Path p3313 = zf::Path::cat(p3311, hp3312);
                      zf::S s3222;
                      {
                        zf::Acc acc3226(st);
                        for (zf::Arcs it3223(st, t3219); it3223.next();) {
                          rt.tick();
                          const zf::Label h3224 = it3223.label;
                          const zf::S t3225 = it3223.target;
                          const zf::Path hp3314 = zf::Path::one(h3224);
                          const zf::Path p3315 = zf::Path::cat(p3313, hp3314);
                          zf::S s3228;
                          {
                            zf::Acc acc3232(st);
                            for (zf::Arcs it3229(st, t3225); it3229.next();) {
                              rt.tick();
                              const zf::Label h3230 = it3229.label;
                              const zf::S t3231 = it3229.target;
                              const zf::Path hp3316 = zf::Path::one(h3230);
                              const zf::Path p3317 = zf::Path::cat(p3315, hp3316);
                              zf::S s3234;
                              {
                                zf::Acc acc3238(st);
                                for (zf::Arcs it3235(st, t3231); it3235.next();) {
                                  rt.tick();
                                  const zf::Label h3236 = it3235.label;
                                  const zf::S t3237 = it3235.target;
                                  const zf::Path hp3318 = zf::Path::one(h3236);
                                  const zf::Path p3319 = zf::Path::cat(p3317, hp3318);
                                  zf::S s3240;
                                  {
                                    zf::Acc acc3244(st);
                                    for (zf::Arcs it3241(st, t3237); it3241.next();) {
                                      rt.tick();
                                      const zf::Label h3242 = it3241.label;
                                      const zf::S t3243 = it3241.target;
                                      const zf::Path hp3320 = zf::Path::one(h3242);
                                      const zf::Path p3321 = zf::Path::cat(p3319, hp3320);
                                      zf::S s3246;
                                      {
                                        zf::Acc acc3250(st);
                                        for (zf::Arcs it3247(st, t3243); it3247.next();) {
                                          rt.tick();
                                          const zf::Label h3248 = it3247.label;
                                          const zf::S t3249 = it3247.target;
                                          const zf::Path hp3322 = zf::Path::one(h3248);
                                          const zf::Path p3323 = zf::Path::cat(p3321, hp3322);
                                          zf::S s3252;
                                          {
                                            zf::Acc acc3256(st);
                                            for (zf::Arcs it3253(st, t3249); it3253.next();) {
                                              rt.tick();
                                              const zf::Label h3254 = it3253.label;
                                              const zf::S t3255 = it3253.target;
                                              const zf::Path hp3324 = zf::Path::one(h3254);
                                              zf::S s3258;
                                              {
                                                zf::Acc acc3262(st);
                                                for (zf::Arcs it3259(st, t3255); it3259.next();) {
                                                rt.tick();
                                                const zf::Label h3260 = it3259.label;
                                                const zf::S t3261 = it3259.target;
                                                const zf::Path hp3325 = zf::Path::one(h3260);
                                                const zf::Path p3326 = zf::Path::cat(hp3324, hp3325);
                                                zf::S s3264;
                                                {
                                                zf::Acc acc3268(st);
                                                for (zf::Arcs it3265(st, t3261); it3265.next();) {
                                                rt.tick();
                                                const zf::Label h3266 = it3265.label;
                                                const zf::S t3267 = it3265.target;
                                                const zf::Path hp3327 = zf::Path::one(h3266);
                                                const zf::Path p3328 = zf::Path::cat(p3326, hp3327);
                                                zf::S s3270;
                                                {
                                                zf::Acc acc3274(st);
                                                for (zf::Arcs it3271(st, t3267); it3271.next();) {
                                                rt.tick();
                                                const zf::Label h3272 = it3271.label;
                                                const zf::S t3273 = it3271.target;
                                                const zf::Path hp3329 = zf::Path::one(h3272);
                                                const zf::Path p3330 = zf::Path::cat(p3328, hp3329);
                                                zf::S s3276;
                                                {
                                                zf::Acc acc3280(st);
                                                for (zf::Arcs it3277(st, t3273); it3277.next();) {
                                                rt.tick();
                                                const zf::Label h3278 = it3277.label;
                                                const zf::S t3279 = it3277.target;
                                                const zf::Path hp3331 = zf::Path::one(h3278);
                                                const zf::Path p3332 = zf::Path::cat(p3330, hp3331);
                                                zf::S s3282;
                                                {
                                                zf::Acc acc3286(st);
                                                for (zf::Arcs it3283(st, t3279); it3283.next();) {
                                                rt.tick();
                                                const zf::Label h3284 = it3283.label;
                                                const zf::S t3285 = it3283.target;
                                                const zf::Path hp3333 = zf::Path::one(h3284);
                                                const zf::Path p3334 = zf::Path::cat(p3332, hp3333);
                                                zf::S s3288;
                                                {
                                                zf::Acc acc3292(st);
                                                for (zf::Arcs it3289(st, t3285); it3289.next();) {
                                                rt.tick();
                                                const zf::Label h3290 = it3289.label;
                                                const zf::S t3291 = it3289.target;
                                                const zf::Path hp3335 = zf::Path::one(h3290);
                                                const zf::Path p3336 = zf::Path::cat(p3334, hp3335);
                                                zf::S s3294;
                                                {
                                                zf::Acc acc3298(st);
                                                for (zf::Arcs it3295(st, t3291); it3295.next();) {
                                                rt.tick();
                                                const zf::Label h3296 = it3295.label;
                                                const zf::S t3297 = it3295.target;
                                                const zf::Path hp3337 = zf::Path::one(h3296);
                                                const zf::Path p3338 = zf::Path::cat(p3336, hp3337);
                                                const zf::Path p3339 = zf::Path::cat(p3323, p3338);
                                                zf::S s3300;
                                                {
                                                zf::Acc acc3304(st);
                                                for (zf::Arcs it3301(st, t3297); it3301.next();) {
                                                rt.tick();
                                                const zf::Label h3302 = it3301.label;
                                                const zf::S t3303 = it3301.target;
                                                const zf::Path hp3307 = zf::Path::one(h3302);
                                                const zf::S s3464 = f3341(rt, t3303, hp3307, p3339);
                                                const zf::S r3305 = s3464;
                                                acc3304.add(r3305);
                                                }
                                                s3300 = acc3304.done();
                                                }
                                                const zf::S r3299 = s3300;
                                                acc3298.add(r3299);
                                                }
                                                s3294 = acc3298.done();
                                                }
                                                const zf::S r3293 = s3294;
                                                acc3292.add(r3293);
                                                }
                                                s3288 = acc3292.done();
                                                }
                                                const zf::S r3287 = s3288;
                                                acc3286.add(r3287);
                                                }
                                                s3282 = acc3286.done();
                                                }
                                                const zf::S r3281 = s3282;
                                                acc3280.add(r3281);
                                                }
                                                s3276 = acc3280.done();
                                                }
                                                const zf::S r3275 = s3276;
                                                acc3274.add(r3275);
                                                }
                                                s3270 = acc3274.done();
                                                }
                                                const zf::S r3269 = s3270;
                                                acc3268.add(r3269);
                                                }
                                                s3264 = acc3268.done();
                                                }
                                                const zf::S r3263 = s3264;
                                                acc3262.add(r3263);
                                                }
                                                s3258 = acc3262.done();
                                              }
                                              const zf::S r3257 = s3258;
                                              acc3256.add(r3257);
                                            }
                                            s3252 = acc3256.done();
                                          }
                                          const zf::S r3251 = s3252;
                                          acc3250.add(r3251);
                                        }
                                        s3246 = acc3250.done();
                                      }
                                      const zf::S r3245 = s3246;
                                      acc3244.add(r3245);
                                    }
                                    s3240 = acc3244.done();
                                  }
                                  const zf::S r3239 = s3240;
                                  acc3238.add(r3239);
                                }
                                s3234 = acc3238.done();
                              }
                              const zf::S r3233 = s3234;
                              acc3232.add(r3233);
                            }
                            s3228 = acc3232.done();
                          }
                          const zf::S r3227 = s3228;
                          acc3226.add(r3227);
                        }
                        s3222 = acc3226.done();
                      }
                      const zf::S r3221 = s3222;
                      acc3220.add(r3221);
                    }
                    s3216 = acc3220.done();
                  }
                  const zf::S r3215 = s3216;
                  acc3214.add(r3215);
                }
                s3210 = acc3214.done();
              }
              const zf::S r3209 = s3210;
              acc3208.add(r3209);
            }
            s3204 = acc3208.done();
          }
          const zf::Path hp3468 = zf::Path::one(h3200);
          zf::S s3465 = zf::kEmpty;
          if (zf::has_groups(st, t3201)) {
            const zf::Path p3469 = zf::Path::cat(p3467, hp3468);
            const zf::Path p3470 = zf::Path::cat(q3189, p3469);
            const zf::Path p3471 = zf::Path::cat(K2, p3470);
            s3465 = zf::mat(st, zf::uni(zf::base(q3190), zf::single(st, p3471)));
          }
          const zf::S r3203 = zf::mat(st, zf::uni(zf::base(s3204), zf::base(s3465)));
          acc3202.add(r3203);
        }
        s3198 = acc3202.done();
      }
      const zf::S r3197 = s3198;
      acc3196.add(r3197);
    }
    s3192 = acc3196.done();
  }
  return s3192;
}
static zf::S f3034(zf::Rt& rt, zf::S q2992, const zf::Path& q2998, const zf::Path& q3014, zf::S q3033) {
  zf::Store& st = rt.st;
  zf::S s3035;
  {
    zf::Acc acc3039(st);
    for (zf::Arcs it3036(st, q2992); it3036.next();) {
      rt.tick();
      const zf::Label h3037 = it3036.label;
      const zf::S t3038 = it3036.target;
      const zf::Path hp3162 = zf::Path::one(h3037);
      const zf::Path p3163 = zf::Path::cat(q2998, hp3162);
      zf::S s3041;
      {
        zf::Acc acc3045(st);
        for (zf::Arcs it3042(st, t3038); it3042.next();) {
          rt.tick();
          const zf::Label h3043 = it3042.label;
          const zf::S t3044 = it3042.target;
          const zf::Path hp3164 = zf::Path::one(h3043);
          const zf::Path p3165 = zf::Path::cat(p3163, hp3164);
          zf::S s3047;
          {
            zf::Acc acc3051(st);
            for (zf::Arcs it3048(st, t3044); it3048.next();) {
              rt.tick();
              const zf::Label h3049 = it3048.label;
              const zf::S t3050 = it3048.target;
              const zf::Path hp3166 = zf::Path::one(h3049);
              const zf::Path p3167 = zf::Path::cat(p3165, hp3166);
              zf::S s3053;
              {
                zf::Acc acc3057(st);
                for (zf::Arcs it3054(st, t3050); it3054.next();) {
                  rt.tick();
                  const zf::Label h3055 = it3054.label;
                  const zf::S t3056 = it3054.target;
                  const zf::Path hp3168 = zf::Path::one(h3055);
                  const zf::Path p3169 = zf::Path::cat(p3167, hp3168);
                  zf::S s3059;
                  {
                    zf::Acc acc3063(st);
                    for (zf::Arcs it3060(st, t3056); it3060.next();) {
                      rt.tick();
                      const zf::Label h3061 = it3060.label;
                      const zf::S t3062 = it3060.target;
                      const zf::Path hp3170 = zf::Path::one(h3061);
                      const zf::Path p3171 = zf::Path::cat(p3169, hp3170);
                      const zf::Path p3172 = zf::Path::cat(q3014, p3171);
                      zf::S s3065;
                      {
                        zf::Acc acc3069(st);
                        for (zf::Arcs it3066(st, t3062); it3066.next();) {
                          rt.tick();
                          const zf::Label h3067 = it3066.label;
                          const zf::S t3068 = it3066.target;
                          const zf::Path hp3173 = zf::Path::one(h3067);
                          zf::S s3071;
                          {
                            zf::Acc acc3075(st);
                            for (zf::Arcs it3072(st, t3068); it3072.next();) {
                              rt.tick();
                              const zf::Label h3073 = it3072.label;
                              const zf::S t3074 = it3072.target;
                              const zf::Path hp3174 = zf::Path::one(h3073);
                              const zf::Path p3175 = zf::Path::cat(hp3173, hp3174);
                              zf::S s3077;
                              {
                                zf::Acc acc3081(st);
                                for (zf::Arcs it3078(st, t3074); it3078.next();) {
                                  rt.tick();
                                  const zf::Label h3079 = it3078.label;
                                  const zf::S t3080 = it3078.target;
                                  const zf::Path hp3176 = zf::Path::one(h3079);
                                  const zf::Path p3177 = zf::Path::cat(p3175, hp3176);
                                  zf::S s3083;
                                  {
                                    zf::Acc acc3087(st);
                                    for (zf::Arcs it3084(st, t3080); it3084.next();) {
                                      rt.tick();
                                      const zf::Label h3085 = it3084.label;
                                      const zf::S t3086 = it3084.target;
                                      const zf::Path hp3178 = zf::Path::one(h3085);
                                      const zf::Path p3179 = zf::Path::cat(p3177, hp3178);
                                      zf::S s3089;
                                      {
                                        zf::Acc acc3093(st);
                                        for (zf::Arcs it3090(st, t3086); it3090.next();) {
                                          rt.tick();
                                          const zf::Label h3091 = it3090.label;
                                          const zf::S t3092 = it3090.target;
                                          const zf::Path hp3180 = zf::Path::one(h3091);
                                          const zf::Path p3181 = zf::Path::cat(p3179, hp3180);
                                          zf::S s3095;
                                          {
                                            zf::Acc acc3099(st);
                                            for (zf::Arcs it3096(st, t3092); it3096.next();) {
                                              rt.tick();
                                              const zf::Label h3097 = it3096.label;
                                              const zf::S t3098 = it3096.target;
                                              const zf::Path hp3182 = zf::Path::one(h3097);
                                              const zf::Path p3183 = zf::Path::cat(p3181, hp3182);
                                              zf::S s3101;
                                              {
                                                zf::Acc acc3105(st);
                                                for (zf::Arcs it3102(st, t3098); it3102.next();) {
                                                rt.tick();
                                                const zf::Label h3103 = it3102.label;
                                                const zf::S t3104 = it3102.target;
                                                const zf::Path hp3184 = zf::Path::one(h3103);
                                                const zf::Path p3185 = zf::Path::cat(p3183, hp3184);
                                                zf::S s3107;
                                                {
                                                zf::Acc acc3111(st);
                                                for (zf::Arcs it3108(st, t3104); it3108.next();) {
                                                rt.tick();
                                                const zf::Label h3109 = it3108.label;
                                                const zf::S t3110 = it3108.target;
                                                const zf::Path hp3186 = zf::Path::one(h3109);
                                                const zf::Path p3187 = zf::Path::cat(p3185, hp3186);
                                                const zf::Path p3188 = zf::Path::cat(p3172, p3187);
                                                zf::S s3113;
                                                {
                                                zf::Acc acc3117(st);
                                                for (zf::Arcs it3114(st, t3110); it3114.next();) {
                                                rt.tick();
                                                const zf::Label h3115 = it3114.label;
                                                const zf::S t3116 = it3114.target;
                                                const zf::Path hp3150 = zf::Path::one(h3115);
                                                zf::S s3119;
                                                {
                                                zf::Acc acc3123(st);
                                                for (zf::Arcs it3120(st, t3116); it3120.next();) {
                                                rt.tick();
                                                const zf::Label h3121 = it3120.label;
                                                const zf::S t3122 = it3120.target;
                                                const zf::Path hp3151 = zf::Path::one(h3121);
                                                const zf::Path p3152 = zf::Path::cat(hp3150, hp3151);
                                                zf::S s3125;
                                                {
                                                zf::Acc acc3129(st);
                                                for (zf::Arcs it3126(st, t3122); it3126.next();) {
                                                rt.tick();
                                                const zf::Label h3127 = it3126.label;
                                                const zf::S t3128 = it3126.target;
                                                const zf::Path hp3153 = zf::Path::one(h3127);
                                                const zf::Path p3154 = zf::Path::cat(p3152, hp3153);
                                                zf::S s3131;
                                                {
                                                zf::Acc acc3135(st);
                                                for (zf::Arcs it3132(st, t3128); it3132.next();) {
                                                rt.tick();
                                                const zf::Label h3133 = it3132.label;
                                                const zf::S t3134 = it3132.target;
                                                const zf::Path hp3155 = zf::Path::one(h3133);
                                                const zf::Path p3156 = zf::Path::cat(p3154, hp3155);
                                                zf::S s3137;
                                                {
                                                zf::Acc acc3141(st);
                                                for (zf::Arcs it3138(st, t3134); it3138.next();) {
                                                rt.tick();
                                                const zf::Label h3139 = it3138.label;
                                                const zf::S t3140 = it3138.target;
                                                const zf::Path hp3157 = zf::Path::one(h3139);
                                                const zf::Path p3158 = zf::Path::cat(p3156, hp3157);
                                                zf::S s3143;
                                                {
                                                zf::Acc acc3147(st);
                                                for (zf::Arcs it3144(st, t3140); it3144.next();) {
                                                rt.tick();
                                                const zf::Label h3145 = it3144.label;
                                                const zf::S t3146 = it3144.target;
                                                const zf::Path hp3159 = zf::Path::one(h3145);
                                                const zf::Path p3160 = zf::Path::cat(p3158, hp3159);
                                                const zf::S s3472 = f3191(rt, t3146, p3160, p3188, q3033);
                                                const zf::S r3148 = s3472;
                                                acc3147.add(r3148);
                                                }
                                                s3143 = acc3147.done();
                                                }
                                                const zf::S r3142 = s3143;
                                                acc3141.add(r3142);
                                                }
                                                s3137 = acc3141.done();
                                                }
                                                const zf::S r3136 = s3137;
                                                acc3135.add(r3136);
                                                }
                                                s3131 = acc3135.done();
                                                }
                                                const zf::S r3130 = s3131;
                                                acc3129.add(r3130);
                                                }
                                                s3125 = acc3129.done();
                                                }
                                                const zf::S r3124 = s3125;
                                                acc3123.add(r3124);
                                                }
                                                s3119 = acc3123.done();
                                                }
                                                const zf::S r3118 = s3119;
                                                acc3117.add(r3118);
                                                }
                                                s3113 = acc3117.done();
                                                }
                                                const zf::S r3112 = s3113;
                                                acc3111.add(r3112);
                                                }
                                                s3107 = acc3111.done();
                                                }
                                                const zf::S r3106 = s3107;
                                                acc3105.add(r3106);
                                                }
                                                s3101 = acc3105.done();
                                              }
                                              const zf::S r3100 = s3101;
                                              acc3099.add(r3100);
                                            }
                                            s3095 = acc3099.done();
                                          }
                                          const zf::S r3094 = s3095;
                                          acc3093.add(r3094);
                                        }
                                        s3089 = acc3093.done();
                                      }
                                      const zf::S r3088 = s3089;
                                      acc3087.add(r3088);
                                    }
                                    s3083 = acc3087.done();
                                  }
                                  const zf::S r3082 = s3083;
                                  acc3081.add(r3082);
                                }
                                s3077 = acc3081.done();
                              }
                              const zf::S r3076 = s3077;
                              acc3075.add(r3076);
                            }
                            s3071 = acc3075.done();
                          }
                          const zf::S r3070 = s3071;
                          acc3069.add(r3070);
                        }
                        s3065 = acc3069.done();
                      }
                      const zf::S r3064 = s3065;
                      acc3063.add(r3064);
                    }
                    s3059 = acc3063.done();
                  }
                  const zf::S r3058 = s3059;
                  acc3057.add(r3058);
                }
                s3053 = acc3057.done();
              }
              const zf::S r3052 = s3053;
              acc3051.add(r3052);
            }
            s3047 = acc3051.done();
          }
          const zf::S r3046 = s3047;
          acc3045.add(r3046);
        }
        s3041 = acc3045.done();
      }
      const zf::S r3040 = s3041;
      acc3039.add(r3040);
    }
    s3035 = acc3039.done();
  }
  return s3035;
}
static zf::S f2877(zf::Rt& rt, zf::S q2837, const zf::Path& q2876) {
  zf::Store& st = rt.st;
  zf::S s2878;
  {
    zf::Acc acc2882(st);
    for (zf::Arcs it2879(st, q2837); it2879.next();) {
      rt.tick();
      const zf::Label h2880 = it2879.label;
      const zf::S t2881 = it2879.target;
      const zf::Path hp3015 = zf::Path::one(h2880);
      zf::S s2884;
      {
        zf::Acc acc2888(st);
        for (zf::Arcs it2885(st, t2881); it2885.next();) {
          rt.tick();
          const zf::Label h2886 = it2885.label;
          const zf::S t2887 = it2885.target;
          const zf::Path hp3016 = zf::Path::one(h2886);
          const zf::Path p3017 = zf::Path::cat(hp3015, hp3016);
          zf::S s2890;
          {
            zf::Acc acc2894(st);
            for (zf::Arcs it2891(st, t2887); it2891.next();) {
              rt.tick();
              const zf::Label h2892 = it2891.label;
              const zf::S t2893 = it2891.target;
              const zf::Path hp3018 = zf::Path::one(h2892);
              const zf::Path p3019 = zf::Path::cat(p3017, hp3018);
              zf::S s2896;
              {
                zf::Acc acc2900(st);
                for (zf::Arcs it2897(st, t2893); it2897.next();) {
                  rt.tick();
                  const zf::Label h2898 = it2897.label;
                  const zf::S t2899 = it2897.target;
                  const zf::Path hp3020 = zf::Path::one(h2898);
                  const zf::Path p3021 = zf::Path::cat(p3019, hp3020);
                  zf::S s2902;
                  {
                    zf::Acc acc2906(st);
                    for (zf::Arcs it2903(st, t2899); it2903.next();) {
                      rt.tick();
                      const zf::Label h2904 = it2903.label;
                      const zf::S t2905 = it2903.target;
                      const zf::Path hp3022 = zf::Path::one(h2904);
                      const zf::Path p3023 = zf::Path::cat(p3021, hp3022);
                      zf::S s2908;
                      {
                        zf::Acc acc2912(st);
                        for (zf::Arcs it2909(st, t2905); it2909.next();) {
                          rt.tick();
                          const zf::Label h2910 = it2909.label;
                          const zf::S t2911 = it2909.target;
                          const zf::Path hp3024 = zf::Path::one(h2910);
                          const zf::Path p3025 = zf::Path::cat(p3023, hp3024);
                          zf::S s2914;
                          {
                            zf::Acc acc2918(st);
                            for (zf::Arcs it2915(st, t2911); it2915.next();) {
                              rt.tick();
                              const zf::Label h2916 = it2915.label;
                              const zf::S t2917 = it2915.target;
                              const zf::Path hp3026 = zf::Path::one(h2916);
                              const zf::Path p3027 = zf::Path::cat(p3025, hp3026);
                              zf::S s2920;
                              {
                                zf::Acc acc2924(st);
                                for (zf::Arcs it2921(st, t2917); it2921.next();) {
                                  rt.tick();
                                  const zf::Label h2922 = it2921.label;
                                  const zf::S t2923 = it2921.target;
                                  const zf::Path hp3028 = zf::Path::one(h2922);
                                  const zf::Path p3029 = zf::Path::cat(p3027, hp3028);
                                  const zf::Path p3030 = zf::Path::cat(q2876, p3029);
                                  const zf::Path p3031 = zf::Path::cat(K3, p3030);
                                  const zf::S s3032 = zf::mat(st, zf::uni(zf::base(L8), zf::single(st, p3031)));
                                  zf::S s2926;
                                  {
                                    zf::Acc acc2930(st);
                                    for (zf::Arcs it2927(st, t2923); it2927.next();) {
                                      rt.tick();
                                      const zf::Label h2928 = it2927.label;
                                      const zf::S t2929 = it2927.target;
                                      const zf::Path hp2999 = zf::Path::one(h2928);
                                      zf::S s2932;
                                      {
                                        zf::Acc acc2936(st);
                                        for (zf::Arcs it2933(st, t2929); it2933.next();) {
                                          rt.tick();
                                          const zf::Label h2934 = it2933.label;
                                          const zf::S t2935 = it2933.target;
                                          const zf::Path hp3000 = zf::Path::one(h2934);
                                          const zf::Path p3001 = zf::Path::cat(hp2999, hp3000);
                                          zf::S s2938;
                                          {
                                            zf::Acc acc2942(st);
                                            for (zf::Arcs it2939(st, t2935); it2939.next();) {
                                              rt.tick();
                                              const zf::Label h2940 = it2939.label;
                                              const zf::S t2941 = it2939.target;
                                              const zf::Path hp3002 = zf::Path::one(h2940);
                                              const zf::Path p3003 = zf::Path::cat(p3001, hp3002);
                                              zf::S s2944;
                                              {
                                                zf::Acc acc2948(st);
                                                for (zf::Arcs it2945(st, t2941); it2945.next();) {
                                                rt.tick();
                                                const zf::Label h2946 = it2945.label;
                                                const zf::S t2947 = it2945.target;
                                                const zf::Path hp3004 = zf::Path::one(h2946);
                                                const zf::Path p3005 = zf::Path::cat(p3003, hp3004);
                                                zf::S s2950;
                                                {
                                                zf::Acc acc2954(st);
                                                for (zf::Arcs it2951(st, t2947); it2951.next();) {
                                                rt.tick();
                                                const zf::Label h2952 = it2951.label;
                                                const zf::S t2953 = it2951.target;
                                                const zf::Path hp3006 = zf::Path::one(h2952);
                                                const zf::Path p3007 = zf::Path::cat(p3005, hp3006);
                                                zf::S s2956;
                                                {
                                                zf::Acc acc2960(st);
                                                for (zf::Arcs it2957(st, t2953); it2957.next();) {
                                                rt.tick();
                                                const zf::Label h2958 = it2957.label;
                                                const zf::S t2959 = it2957.target;
                                                const zf::Path hp3008 = zf::Path::one(h2958);
                                                const zf::Path p3009 = zf::Path::cat(p3007, hp3008);
                                                zf::S s2962;
                                                {
                                                zf::Acc acc2966(st);
                                                for (zf::Arcs it2963(st, t2959); it2963.next();) {
                                                rt.tick();
                                                const zf::Label h2964 = it2963.label;
                                                const zf::S t2965 = it2963.target;
                                                const zf::Path hp3010 = zf::Path::one(h2964);
                                                const zf::Path p3011 = zf::Path::cat(p3009, hp3010);
                                                zf::S s2968;
                                                {
                                                zf::Acc acc2972(st);
                                                for (zf::Arcs it2969(st, t2965); it2969.next();) {
                                                rt.tick();
                                                const zf::Label h2970 = it2969.label;
                                                const zf::S t2971 = it2969.target;
                                                const zf::Path hp3012 = zf::Path::one(h2970);
                                                const zf::Path p3013 = zf::Path::cat(p3011, hp3012);
                                                zf::S s2974;
                                                {
                                                zf::Acc acc2978(st);
                                                for (zf::Arcs it2975(st, t2971); it2975.next();) {
                                                rt.tick();
                                                const zf::Label h2976 = it2975.label;
                                                const zf::S t2977 = it2975.target;
                                                const zf::Path hp2993 = zf::Path::one(h2976);
                                                zf::S s2980;
                                                {
                                                zf::Acc acc2984(st);
                                                for (zf::Arcs it2981(st, t2977); it2981.next();) {
                                                rt.tick();
                                                const zf::Label h2982 = it2981.label;
                                                const zf::S t2983 = it2981.target;
                                                const zf::Path hp2994 = zf::Path::one(h2982);
                                                const zf::Path p2995 = zf::Path::cat(hp2993, hp2994);
                                                zf::S s2986;
                                                {
                                                zf::Acc acc2990(st);
                                                for (zf::Arcs it2987(st, t2983); it2987.next();) {
                                                rt.tick();
                                                const zf::Label h2988 = it2987.label;
                                                const zf::S t2989 = it2987.target;
                                                const zf::Path hp2996 = zf::Path::one(h2988);
                                                const zf::Path p2997 = zf::Path::cat(p2995, hp2996);
                                                const zf::S s3473 = f3034(rt, t2989, p2997, p3013, s3032);
                                                const zf::S r2991 = s3473;
                                                acc2990.add(r2991);
                                                }
                                                s2986 = acc2990.done();
                                                }
                                                const zf::S r2985 = s2986;
                                                acc2984.add(r2985);
                                                }
                                                s2980 = acc2984.done();
                                                }
                                                const zf::S r2979 = s2980;
                                                acc2978.add(r2979);
                                                }
                                                s2974 = acc2978.done();
                                                }
                                                const zf::S r2973 = s2974;
                                                acc2972.add(r2973);
                                                }
                                                s2968 = acc2972.done();
                                                }
                                                const zf::S r2967 = s2968;
                                                acc2966.add(r2967);
                                                }
                                                s2962 = acc2966.done();
                                                }
                                                const zf::S r2961 = s2962;
                                                acc2960.add(r2961);
                                                }
                                                s2956 = acc2960.done();
                                                }
                                                const zf::S r2955 = s2956;
                                                acc2954.add(r2955);
                                                }
                                                s2950 = acc2954.done();
                                                }
                                                const zf::S r2949 = s2950;
                                                acc2948.add(r2949);
                                                }
                                                s2944 = acc2948.done();
                                              }
                                              const zf::S r2943 = s2944;
                                              acc2942.add(r2943);
                                            }
                                            s2938 = acc2942.done();
                                          }
                                          const zf::S r2937 = s2938;
                                          acc2936.add(r2937);
                                        }
                                        s2932 = acc2936.done();
                                      }
                                      const zf::S r2931 = s2932;
                                      acc2930.add(r2931);
                                    }
                                    s2926 = acc2930.done();
                                  }
                                  const zf::S r2925 = s2926;
                                  acc2924.add(r2925);
                                }
                                s2920 = acc2924.done();
                              }
                              const zf::S r2919 = s2920;
                              acc2918.add(r2919);
                            }
                            s2914 = acc2918.done();
                          }
                          const zf::S r2913 = s2914;
                          acc2912.add(r2913);
                        }
                        s2908 = acc2912.done();
                      }
                      const zf::S r2907 = s2908;
                      acc2906.add(r2907);
                    }
                    s2902 = acc2906.done();
                  }
                  const zf::S r2901 = s2902;
                  acc2900.add(r2901);
                }
                s2896 = acc2900.done();
              }
              const zf::S r2895 = s2896;
              acc2894.add(r2895);
            }
            s2890 = acc2894.done();
          }
          const zf::S r2889 = s2890;
          acc2888.add(r2889);
        }
        s2884 = acc2888.done();
      }
      const zf::S r2883 = s2884;
      acc2882.add(r2883);
    }
    s2878 = acc2882.done();
  }
  return s2878;
}
static zf::S f2722(zf::Rt& rt, zf::S q2711, const zf::Path& q2721) {
  zf::Store& st = rt.st;
  zf::S s2723;
  {
    zf::Acc acc2727(st);
    for (zf::Arcs it2724(st, q2711); it2724.next();) {
      rt.tick();
      const zf::Label h2725 = it2724.label;
      const zf::S t2726 = it2724.target;
      const zf::Path hp2838 = zf::Path::one(h2725);
      const zf::Path p2839 = zf::Path::cat(q2721, hp2838);
      zf::S s2729;
      {
        zf::Acc acc2733(st);
        for (zf::Arcs it2730(st, t2726); it2730.next();) {
          rt.tick();
          const zf::Label h2731 = it2730.label;
          const zf::S t2732 = it2730.target;
          const zf::Path hp2840 = zf::Path::one(h2731);
          const zf::Path p2841 = zf::Path::cat(p2839, hp2840);
          zf::S s2735;
          {
            zf::Acc acc2739(st);
            for (zf::Arcs it2736(st, t2732); it2736.next();) {
              rt.tick();
              const zf::Label h2737 = it2736.label;
              const zf::S t2738 = it2736.target;
              const zf::Path hp2842 = zf::Path::one(h2737);
              const zf::Path p2843 = zf::Path::cat(p2841, hp2842);
              zf::S s2741;
              {
                zf::Acc acc2745(st);
                for (zf::Arcs it2742(st, t2738); it2742.next();) {
                  rt.tick();
                  const zf::Label h2743 = it2742.label;
                  const zf::S t2744 = it2742.target;
                  const zf::Path hp2844 = zf::Path::one(h2743);
                  zf::S s2747;
                  {
                    zf::Acc acc2751(st);
                    for (zf::Arcs it2748(st, t2744); it2748.next();) {
                      rt.tick();
                      const zf::Label h2749 = it2748.label;
                      const zf::S t2750 = it2748.target;
                      const zf::Path hp2845 = zf::Path::one(h2749);
                      const zf::Path p2846 = zf::Path::cat(hp2844, hp2845);
                      zf::S s2753;
                      {
                        zf::Acc acc2757(st);
                        for (zf::Arcs it2754(st, t2750); it2754.next();) {
                          rt.tick();
                          const zf::Label h2755 = it2754.label;
                          const zf::S t2756 = it2754.target;
                          const zf::Path hp2847 = zf::Path::one(h2755);
                          const zf::Path p2848 = zf::Path::cat(p2846, hp2847);
                          zf::S s2759;
                          {
                            zf::Acc acc2763(st);
                            for (zf::Arcs it2760(st, t2756); it2760.next();) {
                              rt.tick();
                              const zf::Label h2761 = it2760.label;
                              const zf::S t2762 = it2760.target;
                              const zf::Path hp2849 = zf::Path::one(h2761);
                              const zf::Path p2850 = zf::Path::cat(p2848, hp2849);
                              zf::S s2765;
                              {
                                zf::Acc acc2769(st);
                                for (zf::Arcs it2766(st, t2762); it2766.next();) {
                                  rt.tick();
                                  const zf::Label h2767 = it2766.label;
                                  const zf::S t2768 = it2766.target;
                                  const zf::Path hp2851 = zf::Path::one(h2767);
                                  const zf::Path p2852 = zf::Path::cat(p2850, hp2851);
                                  zf::S s2771;
                                  {
                                    zf::Acc acc2775(st);
                                    for (zf::Arcs it2772(st, t2768); it2772.next();) {
                                      rt.tick();
                                      const zf::Label h2773 = it2772.label;
                                      const zf::S t2774 = it2772.target;
                                      const zf::Path hp2853 = zf::Path::one(h2773);
                                      const zf::Path p2854 = zf::Path::cat(p2852, hp2853);
                                      zf::S s2777;
                                      {
                                        zf::Acc acc2781(st);
                                        for (zf::Arcs it2778(st, t2774); it2778.next();) {
                                          rt.tick();
                                          const zf::Label h2779 = it2778.label;
                                          const zf::S t2780 = it2778.target;
                                          const zf::Path hp2855 = zf::Path::one(h2779);
                                          const zf::Path p2856 = zf::Path::cat(p2854, hp2855);
                                          zf::S s2783;
                                          {
                                            zf::Acc acc2787(st);
                                            for (zf::Arcs it2784(st, t2780); it2784.next();) {
                                              rt.tick();
                                              const zf::Label h2785 = it2784.label;
                                              const zf::S t2786 = it2784.target;
                                              const zf::Path hp2857 = zf::Path::one(h2785);
                                              const zf::Path p2858 = zf::Path::cat(p2856, hp2857);
                                              const zf::Path p2859 = zf::Path::cat(p2843, p2858);
                                              zf::S s2789;
                                              {
                                                zf::Acc acc2793(st);
                                                for (zf::Arcs it2790(st, t2786); it2790.next();) {
                                                rt.tick();
                                                const zf::Label h2791 = it2790.label;
                                                const zf::S t2792 = it2790.target;
                                                const zf::Path hp2860 = zf::Path::one(h2791);
                                                zf::S s2795;
                                                {
                                                zf::Acc acc2799(st);
                                                for (zf::Arcs it2796(st, t2792); it2796.next();) {
                                                rt.tick();
                                                const zf::Label h2797 = it2796.label;
                                                const zf::S t2798 = it2796.target;
                                                const zf::Path hp2861 = zf::Path::one(h2797);
                                                const zf::Path p2862 = zf::Path::cat(hp2860, hp2861);
                                                zf::S s2801;
                                                {
                                                zf::Acc acc2805(st);
                                                for (zf::Arcs it2802(st, t2798); it2802.next();) {
                                                rt.tick();
                                                const zf::Label h2803 = it2802.label;
                                                const zf::S t2804 = it2802.target;
                                                const zf::Path hp2863 = zf::Path::one(h2803);
                                                const zf::Path p2864 = zf::Path::cat(p2862, hp2863);
                                                zf::S s2807;
                                                {
                                                zf::Acc acc2811(st);
                                                for (zf::Arcs it2808(st, t2804); it2808.next();) {
                                                rt.tick();
                                                const zf::Label h2809 = it2808.label;
                                                const zf::S t2810 = it2808.target;
                                                const zf::Path hp2865 = zf::Path::one(h2809);
                                                const zf::Path p2866 = zf::Path::cat(p2864, hp2865);
                                                zf::S s2813;
                                                {
                                                zf::Acc acc2817(st);
                                                for (zf::Arcs it2814(st, t2810); it2814.next();) {
                                                rt.tick();
                                                const zf::Label h2815 = it2814.label;
                                                const zf::S t2816 = it2814.target;
                                                const zf::Path hp2867 = zf::Path::one(h2815);
                                                const zf::Path p2868 = zf::Path::cat(p2866, hp2867);
                                                zf::S s2819;
                                                {
                                                zf::Acc acc2823(st);
                                                for (zf::Arcs it2820(st, t2816); it2820.next();) {
                                                rt.tick();
                                                const zf::Label h2821 = it2820.label;
                                                const zf::S t2822 = it2820.target;
                                                const zf::Path hp2869 = zf::Path::one(h2821);
                                                const zf::Path p2870 = zf::Path::cat(p2868, hp2869);
                                                zf::S s2825;
                                                {
                                                zf::Acc acc2829(st);
                                                for (zf::Arcs it2826(st, t2822); it2826.next();) {
                                                rt.tick();
                                                const zf::Label h2827 = it2826.label;
                                                const zf::S t2828 = it2826.target;
                                                const zf::Path hp2871 = zf::Path::one(h2827);
                                                const zf::Path p2872 = zf::Path::cat(p2870, hp2871);
                                                zf::S s2831;
                                                {
                                                zf::Acc acc2835(st);
                                                for (zf::Arcs it2832(st, t2828); it2832.next();) {
                                                rt.tick();
                                                const zf::Label h2833 = it2832.label;
                                                const zf::S t2834 = it2832.target;
                                                const zf::Path hp2873 = zf::Path::one(h2833);
                                                const zf::Path p2874 = zf::Path::cat(p2872, hp2873);
                                                const zf::Path p2875 = zf::Path::cat(p2859, p2874);
                                                const zf::S s3474 = f2877(rt, t2834, p2875);
                                                const zf::S r2836 = s3474;
                                                acc2835.add(r2836);
                                                }
                                                s2831 = acc2835.done();
                                                }
                                                const zf::S r2830 = s2831;
                                                acc2829.add(r2830);
                                                }
                                                s2825 = acc2829.done();
                                                }
                                                const zf::S r2824 = s2825;
                                                acc2823.add(r2824);
                                                }
                                                s2819 = acc2823.done();
                                                }
                                                const zf::S r2818 = s2819;
                                                acc2817.add(r2818);
                                                }
                                                s2813 = acc2817.done();
                                                }
                                                const zf::S r2812 = s2813;
                                                acc2811.add(r2812);
                                                }
                                                s2807 = acc2811.done();
                                                }
                                                const zf::S r2806 = s2807;
                                                acc2805.add(r2806);
                                                }
                                                s2801 = acc2805.done();
                                                }
                                                const zf::S r2800 = s2801;
                                                acc2799.add(r2800);
                                                }
                                                s2795 = acc2799.done();
                                                }
                                                const zf::S r2794 = s2795;
                                                acc2793.add(r2794);
                                                }
                                                s2789 = acc2793.done();
                                              }
                                              const zf::S r2788 = s2789;
                                              acc2787.add(r2788);
                                            }
                                            s2783 = acc2787.done();
                                          }
                                          const zf::S r2782 = s2783;
                                          acc2781.add(r2782);
                                        }
                                        s2777 = acc2781.done();
                                      }
                                      const zf::S r2776 = s2777;
                                      acc2775.add(r2776);
                                    }
                                    s2771 = acc2775.done();
                                  }
                                  const zf::S r2770 = s2771;
                                  acc2769.add(r2770);
                                }
                                s2765 = acc2769.done();
                              }
                              const zf::S r2764 = s2765;
                              acc2763.add(r2764);
                            }
                            s2759 = acc2763.done();
                          }
                          const zf::S r2758 = s2759;
                          acc2757.add(r2758);
                        }
                        s2753 = acc2757.done();
                      }
                      const zf::S r2752 = s2753;
                      acc2751.add(r2752);
                    }
                    s2747 = acc2751.done();
                  }
                  const zf::S r2746 = s2747;
                  acc2745.add(r2746);
                }
                s2741 = acc2745.done();
              }
              const zf::S r2740 = s2741;
              acc2739.add(r2740);
            }
            s2735 = acc2739.done();
          }
          const zf::S r2734 = s2735;
          acc2733.add(r2734);
        }
        s2729 = acc2733.done();
      }
      const zf::S r2728 = s2729;
      acc2727.add(r2728);
    }
    s2723 = acc2727.done();
  }
  return s2723;
}
static zf::S f4136(zf::Rt& rt, zf::S q4101, const zf::Path& q4103, const zf::Path& q4135) {
  zf::Store& st = rt.st;
  zf::S s4137;
  {
    zf::Acc acc4141(st);
    for (zf::Arcs it4138(st, q4101); it4138.next();) {
      rt.tick();
      const zf::Label h4139 = it4138.label;
      const zf::S t4140 = it4138.target;
      const zf::Path hp4227 = zf::Path::one(h4139);
      const zf::Path p4228 = zf::Path::cat(q4103, hp4227);
      zf::S s4143;
      {
        zf::Acc acc4147(st);
        for (zf::Arcs it4144(st, t4140); it4144.next();) {
          rt.tick();
          const zf::Label h4145 = it4144.label;
          const zf::S t4146 = it4144.target;
          const zf::Path hp4229 = zf::Path::one(h4145);
          const zf::Path p4230 = zf::Path::cat(p4228, hp4229);
          zf::S s4149;
          {
            zf::Acc acc4153(st);
            for (zf::Arcs it4150(st, t4146); it4150.next();) {
              rt.tick();
              const zf::Label h4151 = it4150.label;
              const zf::S t4152 = it4150.target;
              const zf::Path hp4231 = zf::Path::one(h4151);
              const zf::Path p4232 = zf::Path::cat(p4230, hp4231);
              zf::S s4155;
              {
                zf::Acc acc4159(st);
                for (zf::Arcs it4156(st, t4152); it4156.next();) {
                  rt.tick();
                  const zf::Label h4157 = it4156.label;
                  const zf::S t4158 = it4156.target;
                  const zf::Path hp4233 = zf::Path::one(h4157);
                  const zf::Path p4234 = zf::Path::cat(p4232, hp4233);
                  zf::S s4161;
                  {
                    zf::Acc acc4165(st);
                    for (zf::Arcs it4162(st, t4158); it4162.next();) {
                      rt.tick();
                      const zf::Label h4163 = it4162.label;
                      const zf::S t4164 = it4162.target;
                      const zf::Path hp4235 = zf::Path::one(h4163);
                      const zf::Path p4236 = zf::Path::cat(p4234, hp4235);
                      zf::S s4167;
                      {
                        zf::Acc acc4171(st);
                        for (zf::Arcs it4168(st, t4164); it4168.next();) {
                          rt.tick();
                          const zf::Label h4169 = it4168.label;
                          const zf::S t4170 = it4168.target;
                          const zf::Path hp4237 = zf::Path::one(h4169);
                          const zf::Path p4238 = zf::Path::cat(p4236, hp4237);
                          zf::S s4173;
                          {
                            zf::Acc acc4177(st);
                            for (zf::Arcs it4174(st, t4170); it4174.next();) {
                              rt.tick();
                              const zf::Label h4175 = it4174.label;
                              const zf::S t4176 = it4174.target;
                              const zf::Path hp4239 = zf::Path::one(h4175);
                              const zf::Path p4240 = zf::Path::cat(p4238, hp4239);
                              const zf::Path p4241 = zf::Path::cat(q4135, p4240);
                              zf::S s4179;
                              {
                                zf::Acc acc4183(st);
                                for (zf::Arcs it4180(st, t4176); it4180.next();) {
                                  rt.tick();
                                  const zf::Label h4181 = it4180.label;
                                  const zf::S t4182 = it4180.target;
                                  const zf::Path hp4242 = zf::Path::one(h4181);
                                  zf::S s4185;
                                  {
                                    zf::Acc acc4189(st);
                                    for (zf::Arcs it4186(st, t4182); it4186.next();) {
                                      rt.tick();
                                      const zf::Label h4187 = it4186.label;
                                      const zf::S t4188 = it4186.target;
                                      const zf::Path hp4243 = zf::Path::one(h4187);
                                      const zf::Path p4244 = zf::Path::cat(hp4242, hp4243);
                                      zf::S s4191;
                                      {
                                        zf::Acc acc4195(st);
                                        for (zf::Arcs it4192(st, t4188); it4192.next();) {
                                          rt.tick();
                                          const zf::Label h4193 = it4192.label;
                                          const zf::S t4194 = it4192.target;
                                          const zf::Path hp4245 = zf::Path::one(h4193);
                                          const zf::Path p4246 = zf::Path::cat(p4244, hp4245);
                                          zf::S s4197;
                                          {
                                            zf::Acc acc4201(st);
                                            for (zf::Arcs it4198(st, t4194); it4198.next();) {
                                              rt.tick();
                                              const zf::Label h4199 = it4198.label;
                                              const zf::S t4200 = it4198.target;
                                              const zf::Path hp4247 = zf::Path::one(h4199);
                                              const zf::Path p4248 = zf::Path::cat(p4246, hp4247);
                                              zf::S s4203;
                                              {
                                                zf::Acc acc4207(st);
                                                for (zf::Arcs it4204(st, t4200); it4204.next();) {
                                                rt.tick();
                                                const zf::Label h4205 = it4204.label;
                                                const zf::S t4206 = it4204.target;
                                                const zf::Path hp4249 = zf::Path::one(h4205);
                                                const zf::Path p4250 = zf::Path::cat(p4248, hp4249);
                                                zf::S s4209;
                                                {
                                                zf::Acc acc4213(st);
                                                for (zf::Arcs it4210(st, t4206); it4210.next();) {
                                                rt.tick();
                                                const zf::Label h4211 = it4210.label;
                                                const zf::S t4212 = it4210.target;
                                                const zf::Path hp4251 = zf::Path::one(h4211);
                                                const zf::Path p4252 = zf::Path::cat(p4250, hp4251);
                                                zf::S s4215;
                                                {
                                                zf::Acc acc4219(st);
                                                for (zf::Arcs it4216(st, t4212); it4216.next();) {
                                                rt.tick();
                                                const zf::Label h4217 = it4216.label;
                                                const zf::S t4218 = it4216.target;
                                                const zf::Path hp4253 = zf::Path::one(h4217);
                                                const zf::Path p4254 = zf::Path::cat(p4252, hp4253);
                                                zf::S s4221;
                                                {
                                                zf::Acc acc4225(st);
                                                for (zf::Arcs it4222(st, t4218); it4222.next();) {
                                                rt.tick();
                                                const zf::Label h4223 = it4222.label;
                                                const zf::S t4224 = it4222.target;
                                                const zf::Path hp4255 = zf::Path::one(h4223);
                                                const zf::Path p4256 = zf::Path::cat(p4254, hp4255);
                                                const zf::Path p4257 = zf::Path::cat(p4241, p4256);
                                                const zf::Path p4258 = zf::Path::cat(K1, p4257);
                                                const zf::S r4226 = zf::mat(st, zf::single(st, p4258));
                                                acc4225.add(r4226);
                                                }
                                                s4221 = acc4225.done();
                                                }
                                                const zf::S r4220 = s4221;
                                                acc4219.add(r4220);
                                                }
                                                s4215 = acc4219.done();
                                                }
                                                const zf::S r4214 = s4215;
                                                acc4213.add(r4214);
                                                }
                                                s4209 = acc4213.done();
                                                }
                                                const zf::S r4208 = s4209;
                                                acc4207.add(r4208);
                                                }
                                                s4203 = acc4207.done();
                                              }
                                              const zf::S r4202 = s4203;
                                              acc4201.add(r4202);
                                            }
                                            s4197 = acc4201.done();
                                          }
                                          const zf::S r4196 = s4197;
                                          acc4195.add(r4196);
                                        }
                                        s4191 = acc4195.done();
                                      }
                                      const zf::S r4190 = s4191;
                                      acc4189.add(r4190);
                                    }
                                    s4185 = acc4189.done();
                                  }
                                  const zf::S r4184 = s4185;
                                  acc4183.add(r4184);
                                }
                                s4179 = acc4183.done();
                              }
                              const zf::S r4178 = s4179;
                              acc4177.add(r4178);
                            }
                            s4173 = acc4177.done();
                          }
                          const zf::S r4172 = s4173;
                          acc4171.add(r4172);
                        }
                        s4167 = acc4171.done();
                      }
                      const zf::S r4166 = s4167;
                      acc4165.add(r4166);
                    }
                    s4161 = acc4165.done();
                  }
                  const zf::S r4160 = s4161;
                  acc4159.add(r4160);
                }
                s4155 = acc4159.done();
              }
              const zf::S r4154 = s4155;
              acc4153.add(r4154);
            }
            s4149 = acc4153.done();
          }
          const zf::S r4148 = s4149;
          acc4147.add(r4148);
        }
        s4143 = acc4147.done();
      }
      const zf::S r4142 = s4143;
      acc4141.add(r4142);
    }
    s4137 = acc4141.done();
  }
  return s4137;
}
static zf::S f3986(zf::Rt& rt, zf::S q3944, const zf::Path& q3956, const zf::Path& q3984, zf::S q3985) {
  zf::Store& st = rt.st;
  zf::S s3987;
  {
    zf::Acc acc3991(st);
    for (zf::Arcs it3988(st, q3944); it3988.next();) {
      rt.tick();
      const zf::Label h3989 = it3988.label;
      const zf::S t3990 = it3988.target;
      const zf::Path hp4261 = zf::Path::one(h3989);
      const zf::Path p4262 = zf::Path::cat(q3956, hp4261);
      zf::S s3993;
      {
        zf::Acc acc3997(st);
        for (zf::Arcs it3994(st, t3990); it3994.next();) {
          rt.tick();
          const zf::Label h3995 = it3994.label;
          const zf::S t3996 = it3994.target;
          zf::S s3999;
          {
            zf::Acc acc4003(st);
            for (zf::Arcs it4000(st, t3996); it4000.next();) {
              rt.tick();
              const zf::Label h4001 = it4000.label;
              const zf::S t4002 = it4000.target;
              const zf::Path hp4104 = zf::Path::one(h4001);
              zf::S s4005;
              {
                zf::Acc acc4009(st);
                for (zf::Arcs it4006(st, t4002); it4006.next();) {
                  rt.tick();
                  const zf::Label h4007 = it4006.label;
                  const zf::S t4008 = it4006.target;
                  const zf::Path hp4105 = zf::Path::one(h4007);
                  const zf::Path p4106 = zf::Path::cat(hp4104, hp4105);
                  zf::S s4011;
                  {
                    zf::Acc acc4015(st);
                    for (zf::Arcs it4012(st, t4008); it4012.next();) {
                      rt.tick();
                      const zf::Label h4013 = it4012.label;
                      const zf::S t4014 = it4012.target;
                      const zf::Path hp4107 = zf::Path::one(h4013);
                      const zf::Path p4108 = zf::Path::cat(p4106, hp4107);
                      zf::S s4017;
                      {
                        zf::Acc acc4021(st);
                        for (zf::Arcs it4018(st, t4014); it4018.next();) {
                          rt.tick();
                          const zf::Label h4019 = it4018.label;
                          const zf::S t4020 = it4018.target;
                          const zf::Path hp4109 = zf::Path::one(h4019);
                          const zf::Path p4110 = zf::Path::cat(p4108, hp4109);
                          zf::S s4023;
                          {
                            zf::Acc acc4027(st);
                            for (zf::Arcs it4024(st, t4020); it4024.next();) {
                              rt.tick();
                              const zf::Label h4025 = it4024.label;
                              const zf::S t4026 = it4024.target;
                              const zf::Path hp4111 = zf::Path::one(h4025);
                              const zf::Path p4112 = zf::Path::cat(p4110, hp4111);
                              zf::S s4029;
                              {
                                zf::Acc acc4033(st);
                                for (zf::Arcs it4030(st, t4026); it4030.next();) {
                                  rt.tick();
                                  const zf::Label h4031 = it4030.label;
                                  const zf::S t4032 = it4030.target;
                                  const zf::Path hp4113 = zf::Path::one(h4031);
                                  const zf::Path p4114 = zf::Path::cat(p4112, hp4113);
                                  zf::S s4035;
                                  {
                                    zf::Acc acc4039(st);
                                    for (zf::Arcs it4036(st, t4032); it4036.next();) {
                                      rt.tick();
                                      const zf::Label h4037 = it4036.label;
                                      const zf::S t4038 = it4036.target;
                                      const zf::Path hp4115 = zf::Path::one(h4037);
                                      const zf::Path p4116 = zf::Path::cat(p4114, hp4115);
                                      zf::S s4041;
                                      {
                                        zf::Acc acc4045(st);
                                        for (zf::Arcs it4042(st, t4038); it4042.next();) {
                                          rt.tick();
                                          const zf::Label h4043 = it4042.label;
                                          const zf::S t4044 = it4042.target;
                                          const zf::Path hp4117 = zf::Path::one(h4043);
                                          const zf::Path p4118 = zf::Path::cat(p4116, hp4117);
                                          zf::S s4047;
                                          {
                                            zf::Acc acc4051(st);
                                            for (zf::Arcs it4048(st, t4044); it4048.next();) {
                                              rt.tick();
                                              const zf::Label h4049 = it4048.label;
                                              const zf::S t4050 = it4048.target;
                                              const zf::Path hp4119 = zf::Path::one(h4049);
                                              zf::S s4053;
                                              {
                                                zf::Acc acc4057(st);
                                                for (zf::Arcs it4054(st, t4050); it4054.next();) {
                                                rt.tick();
                                                const zf::Label h4055 = it4054.label;
                                                const zf::S t4056 = it4054.target;
                                                const zf::Path hp4120 = zf::Path::one(h4055);
                                                const zf::Path p4121 = zf::Path::cat(hp4119, hp4120);
                                                zf::S s4059;
                                                {
                                                zf::Acc acc4063(st);
                                                for (zf::Arcs it4060(st, t4056); it4060.next();) {
                                                rt.tick();
                                                const zf::Label h4061 = it4060.label;
                                                const zf::S t4062 = it4060.target;
                                                const zf::Path hp4122 = zf::Path::one(h4061);
                                                const zf::Path p4123 = zf::Path::cat(p4121, hp4122);
                                                zf::S s4065;
                                                {
                                                zf::Acc acc4069(st);
                                                for (zf::Arcs it4066(st, t4062); it4066.next();) {
                                                rt.tick();
                                                const zf::Label h4067 = it4066.label;
                                                const zf::S t4068 = it4066.target;
                                                const zf::Path hp4124 = zf::Path::one(h4067);
                                                const zf::Path p4125 = zf::Path::cat(p4123, hp4124);
                                                zf::S s4071;
                                                {
                                                zf::Acc acc4075(st);
                                                for (zf::Arcs it4072(st, t4068); it4072.next();) {
                                                rt.tick();
                                                const zf::Label h4073 = it4072.label;
                                                const zf::S t4074 = it4072.target;
                                                const zf::Path hp4126 = zf::Path::one(h4073);
                                                const zf::Path p4127 = zf::Path::cat(p4125, hp4126);
                                                zf::S s4077;
                                                {
                                                zf::Acc acc4081(st);
                                                for (zf::Arcs it4078(st, t4074); it4078.next();) {
                                                rt.tick();
                                                const zf::Label h4079 = it4078.label;
                                                const zf::S t4080 = it4078.target;
                                                const zf::Path hp4128 = zf::Path::one(h4079);
                                                const zf::Path p4129 = zf::Path::cat(p4127, hp4128);
                                                zf::S s4083;
                                                {
                                                zf::Acc acc4087(st);
                                                for (zf::Arcs it4084(st, t4080); it4084.next();) {
                                                rt.tick();
                                                const zf::Label h4085 = it4084.label;
                                                const zf::S t4086 = it4084.target;
                                                const zf::Path hp4130 = zf::Path::one(h4085);
                                                const zf::Path p4131 = zf::Path::cat(p4129, hp4130);
                                                zf::S s4089;
                                                {
                                                zf::Acc acc4093(st);
                                                for (zf::Arcs it4090(st, t4086); it4090.next();) {
                                                rt.tick();
                                                const zf::Label h4091 = it4090.label;
                                                const zf::S t4092 = it4090.target;
                                                const zf::Path hp4132 = zf::Path::one(h4091);
                                                const zf::Path p4133 = zf::Path::cat(p4131, hp4132);
                                                const zf::Path p4134 = zf::Path::cat(p4118, p4133);
                                                zf::S s4095;
                                                {
                                                zf::Acc acc4099(st);
                                                for (zf::Arcs it4096(st, t4092); it4096.next();) {
                                                rt.tick();
                                                const zf::Label h4097 = it4096.label;
                                                const zf::S t4098 = it4096.target;
                                                const zf::Path hp4102 = zf::Path::one(h4097);
                                                const zf::S s4259 = f4136(rt, t4098, hp4102, p4134);
                                                const zf::S r4100 = s4259;
                                                acc4099.add(r4100);
                                                }
                                                s4095 = acc4099.done();
                                                }
                                                const zf::S r4094 = s4095;
                                                acc4093.add(r4094);
                                                }
                                                s4089 = acc4093.done();
                                                }
                                                const zf::S r4088 = s4089;
                                                acc4087.add(r4088);
                                                }
                                                s4083 = acc4087.done();
                                                }
                                                const zf::S r4082 = s4083;
                                                acc4081.add(r4082);
                                                }
                                                s4077 = acc4081.done();
                                                }
                                                const zf::S r4076 = s4077;
                                                acc4075.add(r4076);
                                                }
                                                s4071 = acc4075.done();
                                                }
                                                const zf::S r4070 = s4071;
                                                acc4069.add(r4070);
                                                }
                                                s4065 = acc4069.done();
                                                }
                                                const zf::S r4064 = s4065;
                                                acc4063.add(r4064);
                                                }
                                                s4059 = acc4063.done();
                                                }
                                                const zf::S r4058 = s4059;
                                                acc4057.add(r4058);
                                                }
                                                s4053 = acc4057.done();
                                              }
                                              const zf::S r4052 = s4053;
                                              acc4051.add(r4052);
                                            }
                                            s4047 = acc4051.done();
                                          }
                                          const zf::S r4046 = s4047;
                                          acc4045.add(r4046);
                                        }
                                        s4041 = acc4045.done();
                                      }
                                      const zf::S r4040 = s4041;
                                      acc4039.add(r4040);
                                    }
                                    s4035 = acc4039.done();
                                  }
                                  const zf::S r4034 = s4035;
                                  acc4033.add(r4034);
                                }
                                s4029 = acc4033.done();
                              }
                              const zf::S r4028 = s4029;
                              acc4027.add(r4028);
                            }
                            s4023 = acc4027.done();
                          }
                          const zf::S r4022 = s4023;
                          acc4021.add(r4022);
                        }
                        s4017 = acc4021.done();
                      }
                      const zf::S r4016 = s4017;
                      acc4015.add(r4016);
                    }
                    s4011 = acc4015.done();
                  }
                  const zf::S r4010 = s4011;
                  acc4009.add(r4010);
                }
                s4005 = acc4009.done();
              }
              const zf::S r4004 = s4005;
              acc4003.add(r4004);
            }
            s3999 = acc4003.done();
          }
          const zf::Path hp4263 = zf::Path::one(h3995);
          zf::S s4260 = zf::kEmpty;
          if (zf::has_groups(st, t3996)) {
            const zf::Path p4264 = zf::Path::cat(p4262, hp4263);
            const zf::Path p4265 = zf::Path::cat(q3984, p4264);
            const zf::Path p4266 = zf::Path::cat(K0, p4265);
            s4260 = zf::mat(st, zf::uni(zf::base(q3985), zf::single(st, p4266)));
          }
          const zf::S r3998 = zf::mat(st, zf::uni(zf::base(s3999), zf::base(s4260)));
          acc3997.add(r3998);
        }
        s3993 = acc3997.done();
      }
      const zf::S r3992 = s3993;
      acc3991.add(r3992);
    }
    s3987 = acc3991.done();
  }
  return s3987;
}
static zf::S f3829(zf::Rt& rt, zf::S q3787, const zf::Path& q3793, const zf::Path& q3809, zf::S q3828) {
  zf::Store& st = rt.st;
  zf::S s3830;
  {
    zf::Acc acc3834(st);
    for (zf::Arcs it3831(st, q3787); it3831.next();) {
      rt.tick();
      const zf::Label h3832 = it3831.label;
      const zf::S t3833 = it3831.target;
      const zf::Path hp3957 = zf::Path::one(h3832);
      const zf::Path p3958 = zf::Path::cat(q3793, hp3957);
      zf::S s3836;
      {
        zf::Acc acc3840(st);
        for (zf::Arcs it3837(st, t3833); it3837.next();) {
          rt.tick();
          const zf::Label h3838 = it3837.label;
          const zf::S t3839 = it3837.target;
          const zf::Path hp3959 = zf::Path::one(h3838);
          const zf::Path p3960 = zf::Path::cat(p3958, hp3959);
          zf::S s3842;
          {
            zf::Acc acc3846(st);
            for (zf::Arcs it3843(st, t3839); it3843.next();) {
              rt.tick();
              const zf::Label h3844 = it3843.label;
              const zf::S t3845 = it3843.target;
              const zf::Path hp3961 = zf::Path::one(h3844);
              const zf::Path p3962 = zf::Path::cat(p3960, hp3961);
              zf::S s3848;
              {
                zf::Acc acc3852(st);
                for (zf::Arcs it3849(st, t3845); it3849.next();) {
                  rt.tick();
                  const zf::Label h3850 = it3849.label;
                  const zf::S t3851 = it3849.target;
                  const zf::Path hp3963 = zf::Path::one(h3850);
                  const zf::Path p3964 = zf::Path::cat(p3962, hp3963);
                  zf::S s3854;
                  {
                    zf::Acc acc3858(st);
                    for (zf::Arcs it3855(st, t3851); it3855.next();) {
                      rt.tick();
                      const zf::Label h3856 = it3855.label;
                      const zf::S t3857 = it3855.target;
                      const zf::Path hp3965 = zf::Path::one(h3856);
                      const zf::Path p3966 = zf::Path::cat(p3964, hp3965);
                      const zf::Path p3967 = zf::Path::cat(q3809, p3966);
                      zf::S s3860;
                      {
                        zf::Acc acc3864(st);
                        for (zf::Arcs it3861(st, t3857); it3861.next();) {
                          rt.tick();
                          const zf::Label h3862 = it3861.label;
                          const zf::S t3863 = it3861.target;
                          const zf::Path hp3968 = zf::Path::one(h3862);
                          zf::S s3866;
                          {
                            zf::Acc acc3870(st);
                            for (zf::Arcs it3867(st, t3863); it3867.next();) {
                              rt.tick();
                              const zf::Label h3868 = it3867.label;
                              const zf::S t3869 = it3867.target;
                              const zf::Path hp3969 = zf::Path::one(h3868);
                              const zf::Path p3970 = zf::Path::cat(hp3968, hp3969);
                              zf::S s3872;
                              {
                                zf::Acc acc3876(st);
                                for (zf::Arcs it3873(st, t3869); it3873.next();) {
                                  rt.tick();
                                  const zf::Label h3874 = it3873.label;
                                  const zf::S t3875 = it3873.target;
                                  const zf::Path hp3971 = zf::Path::one(h3874);
                                  const zf::Path p3972 = zf::Path::cat(p3970, hp3971);
                                  zf::S s3878;
                                  {
                                    zf::Acc acc3882(st);
                                    for (zf::Arcs it3879(st, t3875); it3879.next();) {
                                      rt.tick();
                                      const zf::Label h3880 = it3879.label;
                                      const zf::S t3881 = it3879.target;
                                      const zf::Path hp3973 = zf::Path::one(h3880);
                                      const zf::Path p3974 = zf::Path::cat(p3972, hp3973);
                                      zf::S s3884;
                                      {
                                        zf::Acc acc3888(st);
                                        for (zf::Arcs it3885(st, t3881); it3885.next();) {
                                          rt.tick();
                                          const zf::Label h3886 = it3885.label;
                                          const zf::S t3887 = it3885.target;
                                          const zf::Path hp3975 = zf::Path::one(h3886);
                                          const zf::Path p3976 = zf::Path::cat(p3974, hp3975);
                                          zf::S s3890;
                                          {
                                            zf::Acc acc3894(st);
                                            for (zf::Arcs it3891(st, t3887); it3891.next();) {
                                              rt.tick();
                                              const zf::Label h3892 = it3891.label;
                                              const zf::S t3893 = it3891.target;
                                              const zf::Path hp3977 = zf::Path::one(h3892);
                                              const zf::Path p3978 = zf::Path::cat(p3976, hp3977);
                                              zf::S s3896;
                                              {
                                                zf::Acc acc3900(st);
                                                for (zf::Arcs it3897(st, t3893); it3897.next();) {
                                                rt.tick();
                                                const zf::Label h3898 = it3897.label;
                                                const zf::S t3899 = it3897.target;
                                                const zf::Path hp3979 = zf::Path::one(h3898);
                                                const zf::Path p3980 = zf::Path::cat(p3978, hp3979);
                                                zf::S s3902;
                                                {
                                                zf::Acc acc3906(st);
                                                for (zf::Arcs it3903(st, t3899); it3903.next();) {
                                                rt.tick();
                                                const zf::Label h3904 = it3903.label;
                                                const zf::S t3905 = it3903.target;
                                                const zf::Path hp3981 = zf::Path::one(h3904);
                                                const zf::Path p3982 = zf::Path::cat(p3980, hp3981);
                                                const zf::Path p3983 = zf::Path::cat(p3967, p3982);
                                                zf::S s3908;
                                                {
                                                zf::Acc acc3912(st);
                                                for (zf::Arcs it3909(st, t3905); it3909.next();) {
                                                rt.tick();
                                                const zf::Label h3910 = it3909.label;
                                                const zf::S t3911 = it3909.target;
                                                const zf::Path hp3945 = zf::Path::one(h3910);
                                                zf::S s3914;
                                                {
                                                zf::Acc acc3918(st);
                                                for (zf::Arcs it3915(st, t3911); it3915.next();) {
                                                rt.tick();
                                                const zf::Label h3916 = it3915.label;
                                                const zf::S t3917 = it3915.target;
                                                const zf::Path hp3946 = zf::Path::one(h3916);
                                                const zf::Path p3947 = zf::Path::cat(hp3945, hp3946);
                                                zf::S s3920;
                                                {
                                                zf::Acc acc3924(st);
                                                for (zf::Arcs it3921(st, t3917); it3921.next();) {
                                                rt.tick();
                                                const zf::Label h3922 = it3921.label;
                                                const zf::S t3923 = it3921.target;
                                                const zf::Path hp3948 = zf::Path::one(h3922);
                                                const zf::Path p3949 = zf::Path::cat(p3947, hp3948);
                                                zf::S s3926;
                                                {
                                                zf::Acc acc3930(st);
                                                for (zf::Arcs it3927(st, t3923); it3927.next();) {
                                                rt.tick();
                                                const zf::Label h3928 = it3927.label;
                                                const zf::S t3929 = it3927.target;
                                                const zf::Path hp3950 = zf::Path::one(h3928);
                                                const zf::Path p3951 = zf::Path::cat(p3949, hp3950);
                                                zf::S s3932;
                                                {
                                                zf::Acc acc3936(st);
                                                for (zf::Arcs it3933(st, t3929); it3933.next();) {
                                                rt.tick();
                                                const zf::Label h3934 = it3933.label;
                                                const zf::S t3935 = it3933.target;
                                                const zf::Path hp3952 = zf::Path::one(h3934);
                                                const zf::Path p3953 = zf::Path::cat(p3951, hp3952);
                                                zf::S s3938;
                                                {
                                                zf::Acc acc3942(st);
                                                for (zf::Arcs it3939(st, t3935); it3939.next();) {
                                                rt.tick();
                                                const zf::Label h3940 = it3939.label;
                                                const zf::S t3941 = it3939.target;
                                                const zf::Path hp3954 = zf::Path::one(h3940);
                                                const zf::Path p3955 = zf::Path::cat(p3953, hp3954);
                                                const zf::S s4267 = f3986(rt, t3941, p3955, p3983, q3828);
                                                const zf::S r3943 = s4267;
                                                acc3942.add(r3943);
                                                }
                                                s3938 = acc3942.done();
                                                }
                                                const zf::S r3937 = s3938;
                                                acc3936.add(r3937);
                                                }
                                                s3932 = acc3936.done();
                                                }
                                                const zf::S r3931 = s3932;
                                                acc3930.add(r3931);
                                                }
                                                s3926 = acc3930.done();
                                                }
                                                const zf::S r3925 = s3926;
                                                acc3924.add(r3925);
                                                }
                                                s3920 = acc3924.done();
                                                }
                                                const zf::S r3919 = s3920;
                                                acc3918.add(r3919);
                                                }
                                                s3914 = acc3918.done();
                                                }
                                                const zf::S r3913 = s3914;
                                                acc3912.add(r3913);
                                                }
                                                s3908 = acc3912.done();
                                                }
                                                const zf::S r3907 = s3908;
                                                acc3906.add(r3907);
                                                }
                                                s3902 = acc3906.done();
                                                }
                                                const zf::S r3901 = s3902;
                                                acc3900.add(r3901);
                                                }
                                                s3896 = acc3900.done();
                                              }
                                              const zf::S r3895 = s3896;
                                              acc3894.add(r3895);
                                            }
                                            s3890 = acc3894.done();
                                          }
                                          const zf::S r3889 = s3890;
                                          acc3888.add(r3889);
                                        }
                                        s3884 = acc3888.done();
                                      }
                                      const zf::S r3883 = s3884;
                                      acc3882.add(r3883);
                                    }
                                    s3878 = acc3882.done();
                                  }
                                  const zf::S r3877 = s3878;
                                  acc3876.add(r3877);
                                }
                                s3872 = acc3876.done();
                              }
                              const zf::S r3871 = s3872;
                              acc3870.add(r3871);
                            }
                            s3866 = acc3870.done();
                          }
                          const zf::S r3865 = s3866;
                          acc3864.add(r3865);
                        }
                        s3860 = acc3864.done();
                      }
                      const zf::S r3859 = s3860;
                      acc3858.add(r3859);
                    }
                    s3854 = acc3858.done();
                  }
                  const zf::S r3853 = s3854;
                  acc3852.add(r3853);
                }
                s3848 = acc3852.done();
              }
              const zf::S r3847 = s3848;
              acc3846.add(r3847);
            }
            s3842 = acc3846.done();
          }
          const zf::S r3841 = s3842;
          acc3840.add(r3841);
        }
        s3836 = acc3840.done();
      }
      const zf::S r3835 = s3836;
      acc3834.add(r3835);
    }
    s3830 = acc3834.done();
  }
  return s3830;
}
static zf::S f3672(zf::Rt& rt, zf::S q3632, const zf::Path& q3671) {
  zf::Store& st = rt.st;
  zf::S s3673;
  {
    zf::Acc acc3677(st);
    for (zf::Arcs it3674(st, q3632); it3674.next();) {
      rt.tick();
      const zf::Label h3675 = it3674.label;
      const zf::S t3676 = it3674.target;
      const zf::Path hp3810 = zf::Path::one(h3675);
      zf::S s3679;
      {
        zf::Acc acc3683(st);
        for (zf::Arcs it3680(st, t3676); it3680.next();) {
          rt.tick();
          const zf::Label h3681 = it3680.label;
          const zf::S t3682 = it3680.target;
          const zf::Path hp3811 = zf::Path::one(h3681);
          const zf::Path p3812 = zf::Path::cat(hp3810, hp3811);
          zf::S s3685;
          {
            zf::Acc acc3689(st);
            for (zf::Arcs it3686(st, t3682); it3686.next();) {
              rt.tick();
              const zf::Label h3687 = it3686.label;
              const zf::S t3688 = it3686.target;
              const zf::Path hp3813 = zf::Path::one(h3687);
              const zf::Path p3814 = zf::Path::cat(p3812, hp3813);
              zf::S s3691;
              {
                zf::Acc acc3695(st);
                for (zf::Arcs it3692(st, t3688); it3692.next();) {
                  rt.tick();
                  const zf::Label h3693 = it3692.label;
                  const zf::S t3694 = it3692.target;
                  const zf::Path hp3815 = zf::Path::one(h3693);
                  const zf::Path p3816 = zf::Path::cat(p3814, hp3815);
                  zf::S s3697;
                  {
                    zf::Acc acc3701(st);
                    for (zf::Arcs it3698(st, t3694); it3698.next();) {
                      rt.tick();
                      const zf::Label h3699 = it3698.label;
                      const zf::S t3700 = it3698.target;
                      const zf::Path hp3817 = zf::Path::one(h3699);
                      const zf::Path p3818 = zf::Path::cat(p3816, hp3817);
                      zf::S s3703;
                      {
                        zf::Acc acc3707(st);
                        for (zf::Arcs it3704(st, t3700); it3704.next();) {
                          rt.tick();
                          const zf::Label h3705 = it3704.label;
                          const zf::S t3706 = it3704.target;
                          const zf::Path hp3819 = zf::Path::one(h3705);
                          const zf::Path p3820 = zf::Path::cat(p3818, hp3819);
                          zf::S s3709;
                          {
                            zf::Acc acc3713(st);
                            for (zf::Arcs it3710(st, t3706); it3710.next();) {
                              rt.tick();
                              const zf::Label h3711 = it3710.label;
                              const zf::S t3712 = it3710.target;
                              const zf::Path hp3821 = zf::Path::one(h3711);
                              const zf::Path p3822 = zf::Path::cat(p3820, hp3821);
                              zf::S s3715;
                              {
                                zf::Acc acc3719(st);
                                for (zf::Arcs it3716(st, t3712); it3716.next();) {
                                  rt.tick();
                                  const zf::Label h3717 = it3716.label;
                                  const zf::S t3718 = it3716.target;
                                  const zf::Path hp3823 = zf::Path::one(h3717);
                                  const zf::Path p3824 = zf::Path::cat(p3822, hp3823);
                                  const zf::Path p3825 = zf::Path::cat(q3671, p3824);
                                  const zf::Path p3826 = zf::Path::cat(K3, p3825);
                                  const zf::S s3827 = zf::mat(st, zf::uni(zf::base(L9), zf::single(st, p3826)));
                                  zf::S s3721;
                                  {
                                    zf::Acc acc3725(st);
                                    for (zf::Arcs it3722(st, t3718); it3722.next();) {
                                      rt.tick();
                                      const zf::Label h3723 = it3722.label;
                                      const zf::S t3724 = it3722.target;
                                      const zf::Path hp3794 = zf::Path::one(h3723);
                                      zf::S s3727;
                                      {
                                        zf::Acc acc3731(st);
                                        for (zf::Arcs it3728(st, t3724); it3728.next();) {
                                          rt.tick();
                                          const zf::Label h3729 = it3728.label;
                                          const zf::S t3730 = it3728.target;
                                          const zf::Path hp3795 = zf::Path::one(h3729);
                                          const zf::Path p3796 = zf::Path::cat(hp3794, hp3795);
                                          zf::S s3733;
                                          {
                                            zf::Acc acc3737(st);
                                            for (zf::Arcs it3734(st, t3730); it3734.next();) {
                                              rt.tick();
                                              const zf::Label h3735 = it3734.label;
                                              const zf::S t3736 = it3734.target;
                                              const zf::Path hp3797 = zf::Path::one(h3735);
                                              const zf::Path p3798 = zf::Path::cat(p3796, hp3797);
                                              zf::S s3739;
                                              {
                                                zf::Acc acc3743(st);
                                                for (zf::Arcs it3740(st, t3736); it3740.next();) {
                                                rt.tick();
                                                const zf::Label h3741 = it3740.label;
                                                const zf::S t3742 = it3740.target;
                                                const zf::Path hp3799 = zf::Path::one(h3741);
                                                const zf::Path p3800 = zf::Path::cat(p3798, hp3799);
                                                zf::S s3745;
                                                {
                                                zf::Acc acc3749(st);
                                                for (zf::Arcs it3746(st, t3742); it3746.next();) {
                                                rt.tick();
                                                const zf::Label h3747 = it3746.label;
                                                const zf::S t3748 = it3746.target;
                                                const zf::Path hp3801 = zf::Path::one(h3747);
                                                const zf::Path p3802 = zf::Path::cat(p3800, hp3801);
                                                zf::S s3751;
                                                {
                                                zf::Acc acc3755(st);
                                                for (zf::Arcs it3752(st, t3748); it3752.next();) {
                                                rt.tick();
                                                const zf::Label h3753 = it3752.label;
                                                const zf::S t3754 = it3752.target;
                                                const zf::Path hp3803 = zf::Path::one(h3753);
                                                const zf::Path p3804 = zf::Path::cat(p3802, hp3803);
                                                zf::S s3757;
                                                {
                                                zf::Acc acc3761(st);
                                                for (zf::Arcs it3758(st, t3754); it3758.next();) {
                                                rt.tick();
                                                const zf::Label h3759 = it3758.label;
                                                const zf::S t3760 = it3758.target;
                                                const zf::Path hp3805 = zf::Path::one(h3759);
                                                const zf::Path p3806 = zf::Path::cat(p3804, hp3805);
                                                zf::S s3763;
                                                {
                                                zf::Acc acc3767(st);
                                                for (zf::Arcs it3764(st, t3760); it3764.next();) {
                                                rt.tick();
                                                const zf::Label h3765 = it3764.label;
                                                const zf::S t3766 = it3764.target;
                                                const zf::Path hp3807 = zf::Path::one(h3765);
                                                const zf::Path p3808 = zf::Path::cat(p3806, hp3807);
                                                zf::S s3769;
                                                {
                                                zf::Acc acc3773(st);
                                                for (zf::Arcs it3770(st, t3766); it3770.next();) {
                                                rt.tick();
                                                const zf::Label h3771 = it3770.label;
                                                const zf::S t3772 = it3770.target;
                                                const zf::Path hp3788 = zf::Path::one(h3771);
                                                zf::S s3775;
                                                {
                                                zf::Acc acc3779(st);
                                                for (zf::Arcs it3776(st, t3772); it3776.next();) {
                                                rt.tick();
                                                const zf::Label h3777 = it3776.label;
                                                const zf::S t3778 = it3776.target;
                                                const zf::Path hp3789 = zf::Path::one(h3777);
                                                const zf::Path p3790 = zf::Path::cat(hp3788, hp3789);
                                                zf::S s3781;
                                                {
                                                zf::Acc acc3785(st);
                                                for (zf::Arcs it3782(st, t3778); it3782.next();) {
                                                rt.tick();
                                                const zf::Label h3783 = it3782.label;
                                                const zf::S t3784 = it3782.target;
                                                const zf::Path hp3791 = zf::Path::one(h3783);
                                                const zf::Path p3792 = zf::Path::cat(p3790, hp3791);
                                                const zf::S s4268 = f3829(rt, t3784, p3792, p3808, s3827);
                                                const zf::S r3786 = s4268;
                                                acc3785.add(r3786);
                                                }
                                                s3781 = acc3785.done();
                                                }
                                                const zf::S r3780 = s3781;
                                                acc3779.add(r3780);
                                                }
                                                s3775 = acc3779.done();
                                                }
                                                const zf::S r3774 = s3775;
                                                acc3773.add(r3774);
                                                }
                                                s3769 = acc3773.done();
                                                }
                                                const zf::S r3768 = s3769;
                                                acc3767.add(r3768);
                                                }
                                                s3763 = acc3767.done();
                                                }
                                                const zf::S r3762 = s3763;
                                                acc3761.add(r3762);
                                                }
                                                s3757 = acc3761.done();
                                                }
                                                const zf::S r3756 = s3757;
                                                acc3755.add(r3756);
                                                }
                                                s3751 = acc3755.done();
                                                }
                                                const zf::S r3750 = s3751;
                                                acc3749.add(r3750);
                                                }
                                                s3745 = acc3749.done();
                                                }
                                                const zf::S r3744 = s3745;
                                                acc3743.add(r3744);
                                                }
                                                s3739 = acc3743.done();
                                              }
                                              const zf::S r3738 = s3739;
                                              acc3737.add(r3738);
                                            }
                                            s3733 = acc3737.done();
                                          }
                                          const zf::S r3732 = s3733;
                                          acc3731.add(r3732);
                                        }
                                        s3727 = acc3731.done();
                                      }
                                      const zf::S r3726 = s3727;
                                      acc3725.add(r3726);
                                    }
                                    s3721 = acc3725.done();
                                  }
                                  const zf::S r3720 = s3721;
                                  acc3719.add(r3720);
                                }
                                s3715 = acc3719.done();
                              }
                              const zf::S r3714 = s3715;
                              acc3713.add(r3714);
                            }
                            s3709 = acc3713.done();
                          }
                          const zf::S r3708 = s3709;
                          acc3707.add(r3708);
                        }
                        s3703 = acc3707.done();
                      }
                      const zf::S r3702 = s3703;
                      acc3701.add(r3702);
                    }
                    s3697 = acc3701.done();
                  }
                  const zf::S r3696 = s3697;
                  acc3695.add(r3696);
                }
                s3691 = acc3695.done();
              }
              const zf::S r3690 = s3691;
              acc3689.add(r3690);
            }
            s3685 = acc3689.done();
          }
          const zf::S r3684 = s3685;
          acc3683.add(r3684);
        }
        s3679 = acc3683.done();
      }
      const zf::S r3678 = s3679;
      acc3677.add(r3678);
    }
    s3673 = acc3677.done();
  }
  return s3673;
}
static zf::S f3517(zf::Rt& rt, zf::S q3506, const zf::Path& q3516) {
  zf::Store& st = rt.st;
  zf::S s3518;
  {
    zf::Acc acc3522(st);
    for (zf::Arcs it3519(st, q3506); it3519.next();) {
      rt.tick();
      const zf::Label h3520 = it3519.label;
      const zf::S t3521 = it3519.target;
      const zf::Path hp3633 = zf::Path::one(h3520);
      const zf::Path p3634 = zf::Path::cat(q3516, hp3633);
      zf::S s3524;
      {
        zf::Acc acc3528(st);
        for (zf::Arcs it3525(st, t3521); it3525.next();) {
          rt.tick();
          const zf::Label h3526 = it3525.label;
          const zf::S t3527 = it3525.target;
          const zf::Path hp3635 = zf::Path::one(h3526);
          const zf::Path p3636 = zf::Path::cat(p3634, hp3635);
          zf::S s3530;
          {
            zf::Acc acc3534(st);
            for (zf::Arcs it3531(st, t3527); it3531.next();) {
              rt.tick();
              const zf::Label h3532 = it3531.label;
              const zf::S t3533 = it3531.target;
              const zf::Path hp3637 = zf::Path::one(h3532);
              const zf::Path p3638 = zf::Path::cat(p3636, hp3637);
              zf::S s3536;
              {
                zf::Acc acc3540(st);
                for (zf::Arcs it3537(st, t3533); it3537.next();) {
                  rt.tick();
                  const zf::Label h3538 = it3537.label;
                  const zf::S t3539 = it3537.target;
                  const zf::Path hp3639 = zf::Path::one(h3538);
                  zf::S s3542;
                  {
                    zf::Acc acc3546(st);
                    for (zf::Arcs it3543(st, t3539); it3543.next();) {
                      rt.tick();
                      const zf::Label h3544 = it3543.label;
                      const zf::S t3545 = it3543.target;
                      const zf::Path hp3640 = zf::Path::one(h3544);
                      const zf::Path p3641 = zf::Path::cat(hp3639, hp3640);
                      zf::S s3548;
                      {
                        zf::Acc acc3552(st);
                        for (zf::Arcs it3549(st, t3545); it3549.next();) {
                          rt.tick();
                          const zf::Label h3550 = it3549.label;
                          const zf::S t3551 = it3549.target;
                          const zf::Path hp3642 = zf::Path::one(h3550);
                          const zf::Path p3643 = zf::Path::cat(p3641, hp3642);
                          zf::S s3554;
                          {
                            zf::Acc acc3558(st);
                            for (zf::Arcs it3555(st, t3551); it3555.next();) {
                              rt.tick();
                              const zf::Label h3556 = it3555.label;
                              const zf::S t3557 = it3555.target;
                              const zf::Path hp3644 = zf::Path::one(h3556);
                              const zf::Path p3645 = zf::Path::cat(p3643, hp3644);
                              zf::S s3560;
                              {
                                zf::Acc acc3564(st);
                                for (zf::Arcs it3561(st, t3557); it3561.next();) {
                                  rt.tick();
                                  const zf::Label h3562 = it3561.label;
                                  const zf::S t3563 = it3561.target;
                                  const zf::Path hp3646 = zf::Path::one(h3562);
                                  const zf::Path p3647 = zf::Path::cat(p3645, hp3646);
                                  zf::S s3566;
                                  {
                                    zf::Acc acc3570(st);
                                    for (zf::Arcs it3567(st, t3563); it3567.next();) {
                                      rt.tick();
                                      const zf::Label h3568 = it3567.label;
                                      const zf::S t3569 = it3567.target;
                                      const zf::Path hp3648 = zf::Path::one(h3568);
                                      const zf::Path p3649 = zf::Path::cat(p3647, hp3648);
                                      zf::S s3572;
                                      {
                                        zf::Acc acc3576(st);
                                        for (zf::Arcs it3573(st, t3569); it3573.next();) {
                                          rt.tick();
                                          const zf::Label h3574 = it3573.label;
                                          const zf::S t3575 = it3573.target;
                                          const zf::Path hp3650 = zf::Path::one(h3574);
                                          const zf::Path p3651 = zf::Path::cat(p3649, hp3650);
                                          zf::S s3578;
                                          {
                                            zf::Acc acc3582(st);
                                            for (zf::Arcs it3579(st, t3575); it3579.next();) {
                                              rt.tick();
                                              const zf::Label h3580 = it3579.label;
                                              const zf::S t3581 = it3579.target;
                                              const zf::Path hp3652 = zf::Path::one(h3580);
                                              const zf::Path p3653 = zf::Path::cat(p3651, hp3652);
                                              const zf::Path p3654 = zf::Path::cat(p3638, p3653);
                                              zf::S s3584;
                                              {
                                                zf::Acc acc3588(st);
                                                for (zf::Arcs it3585(st, t3581); it3585.next();) {
                                                rt.tick();
                                                const zf::Label h3586 = it3585.label;
                                                const zf::S t3587 = it3585.target;
                                                const zf::Path hp3655 = zf::Path::one(h3586);
                                                zf::S s3590;
                                                {
                                                zf::Acc acc3594(st);
                                                for (zf::Arcs it3591(st, t3587); it3591.next();) {
                                                rt.tick();
                                                const zf::Label h3592 = it3591.label;
                                                const zf::S t3593 = it3591.target;
                                                const zf::Path hp3656 = zf::Path::one(h3592);
                                                const zf::Path p3657 = zf::Path::cat(hp3655, hp3656);
                                                zf::S s3596;
                                                {
                                                zf::Acc acc3600(st);
                                                for (zf::Arcs it3597(st, t3593); it3597.next();) {
                                                rt.tick();
                                                const zf::Label h3598 = it3597.label;
                                                const zf::S t3599 = it3597.target;
                                                const zf::Path hp3658 = zf::Path::one(h3598);
                                                const zf::Path p3659 = zf::Path::cat(p3657, hp3658);
                                                zf::S s3602;
                                                {
                                                zf::Acc acc3606(st);
                                                for (zf::Arcs it3603(st, t3599); it3603.next();) {
                                                rt.tick();
                                                const zf::Label h3604 = it3603.label;
                                                const zf::S t3605 = it3603.target;
                                                const zf::Path hp3660 = zf::Path::one(h3604);
                                                const zf::Path p3661 = zf::Path::cat(p3659, hp3660);
                                                zf::S s3608;
                                                {
                                                zf::Acc acc3612(st);
                                                for (zf::Arcs it3609(st, t3605); it3609.next();) {
                                                rt.tick();
                                                const zf::Label h3610 = it3609.label;
                                                const zf::S t3611 = it3609.target;
                                                const zf::Path hp3662 = zf::Path::one(h3610);
                                                const zf::Path p3663 = zf::Path::cat(p3661, hp3662);
                                                zf::S s3614;
                                                {
                                                zf::Acc acc3618(st);
                                                for (zf::Arcs it3615(st, t3611); it3615.next();) {
                                                rt.tick();
                                                const zf::Label h3616 = it3615.label;
                                                const zf::S t3617 = it3615.target;
                                                const zf::Path hp3664 = zf::Path::one(h3616);
                                                const zf::Path p3665 = zf::Path::cat(p3663, hp3664);
                                                zf::S s3620;
                                                {
                                                zf::Acc acc3624(st);
                                                for (zf::Arcs it3621(st, t3617); it3621.next();) {
                                                rt.tick();
                                                const zf::Label h3622 = it3621.label;
                                                const zf::S t3623 = it3621.target;
                                                const zf::Path hp3666 = zf::Path::one(h3622);
                                                const zf::Path p3667 = zf::Path::cat(p3665, hp3666);
                                                zf::S s3626;
                                                {
                                                zf::Acc acc3630(st);
                                                for (zf::Arcs it3627(st, t3623); it3627.next();) {
                                                rt.tick();
                                                const zf::Label h3628 = it3627.label;
                                                const zf::S t3629 = it3627.target;
                                                const zf::Path hp3668 = zf::Path::one(h3628);
                                                const zf::Path p3669 = zf::Path::cat(p3667, hp3668);
                                                const zf::Path p3670 = zf::Path::cat(p3654, p3669);
                                                const zf::S s4269 = f3672(rt, t3629, p3670);
                                                const zf::S r3631 = s4269;
                                                acc3630.add(r3631);
                                                }
                                                s3626 = acc3630.done();
                                                }
                                                const zf::S r3625 = s3626;
                                                acc3624.add(r3625);
                                                }
                                                s3620 = acc3624.done();
                                                }
                                                const zf::S r3619 = s3620;
                                                acc3618.add(r3619);
                                                }
                                                s3614 = acc3618.done();
                                                }
                                                const zf::S r3613 = s3614;
                                                acc3612.add(r3613);
                                                }
                                                s3608 = acc3612.done();
                                                }
                                                const zf::S r3607 = s3608;
                                                acc3606.add(r3607);
                                                }
                                                s3602 = acc3606.done();
                                                }
                                                const zf::S r3601 = s3602;
                                                acc3600.add(r3601);
                                                }
                                                s3596 = acc3600.done();
                                                }
                                                const zf::S r3595 = s3596;
                                                acc3594.add(r3595);
                                                }
                                                s3590 = acc3594.done();
                                                }
                                                const zf::S r3589 = s3590;
                                                acc3588.add(r3589);
                                                }
                                                s3584 = acc3588.done();
                                              }
                                              const zf::S r3583 = s3584;
                                              acc3582.add(r3583);
                                            }
                                            s3578 = acc3582.done();
                                          }
                                          const zf::S r3577 = s3578;
                                          acc3576.add(r3577);
                                        }
                                        s3572 = acc3576.done();
                                      }
                                      const zf::S r3571 = s3572;
                                      acc3570.add(r3571);
                                    }
                                    s3566 = acc3570.done();
                                  }
                                  const zf::S r3565 = s3566;
                                  acc3564.add(r3565);
                                }
                                s3560 = acc3564.done();
                              }
                              const zf::S r3559 = s3560;
                              acc3558.add(r3559);
                            }
                            s3554 = acc3558.done();
                          }
                          const zf::S r3553 = s3554;
                          acc3552.add(r3553);
                        }
                        s3548 = acc3552.done();
                      }
                      const zf::S r3547 = s3548;
                      acc3546.add(r3547);
                    }
                    s3542 = acc3546.done();
                  }
                  const zf::S r3541 = s3542;
                  acc3540.add(r3541);
                }
                s3536 = acc3540.done();
              }
              const zf::S r3535 = s3536;
              acc3534.add(r3535);
            }
            s3530 = acc3534.done();
          }
          const zf::S r3529 = s3530;
          acc3528.add(r3529);
        }
        s3524 = acc3528.done();
      }
      const zf::S r3523 = s3524;
      acc3522.add(r3523);
    }
    s3518 = acc3522.done();
  }
  return s3518;
}
static zf::S f4931(zf::Rt& rt, zf::S q4896, const zf::Path& q4898, const zf::Path& q4930) {
  zf::Store& st = rt.st;
  zf::S s4932;
  {
    zf::Acc acc4936(st);
    for (zf::Arcs it4933(st, q4896); it4933.next();) {
      rt.tick();
      const zf::Label h4934 = it4933.label;
      const zf::S t4935 = it4933.target;
      const zf::Path hp5022 = zf::Path::one(h4934);
      const zf::Path p5023 = zf::Path::cat(q4898, hp5022);
      zf::S s4938;
      {
        zf::Acc acc4942(st);
        for (zf::Arcs it4939(st, t4935); it4939.next();) {
          rt.tick();
          const zf::Label h4940 = it4939.label;
          const zf::S t4941 = it4939.target;
          const zf::Path hp5024 = zf::Path::one(h4940);
          const zf::Path p5025 = zf::Path::cat(p5023, hp5024);
          zf::S s4944;
          {
            zf::Acc acc4948(st);
            for (zf::Arcs it4945(st, t4941); it4945.next();) {
              rt.tick();
              const zf::Label h4946 = it4945.label;
              const zf::S t4947 = it4945.target;
              const zf::Path hp5026 = zf::Path::one(h4946);
              const zf::Path p5027 = zf::Path::cat(p5025, hp5026);
              zf::S s4950;
              {
                zf::Acc acc4954(st);
                for (zf::Arcs it4951(st, t4947); it4951.next();) {
                  rt.tick();
                  const zf::Label h4952 = it4951.label;
                  const zf::S t4953 = it4951.target;
                  const zf::Path hp5028 = zf::Path::one(h4952);
                  const zf::Path p5029 = zf::Path::cat(p5027, hp5028);
                  zf::S s4956;
                  {
                    zf::Acc acc4960(st);
                    for (zf::Arcs it4957(st, t4953); it4957.next();) {
                      rt.tick();
                      const zf::Label h4958 = it4957.label;
                      const zf::S t4959 = it4957.target;
                      const zf::Path hp5030 = zf::Path::one(h4958);
                      const zf::Path p5031 = zf::Path::cat(p5029, hp5030);
                      zf::S s4962;
                      {
                        zf::Acc acc4966(st);
                        for (zf::Arcs it4963(st, t4959); it4963.next();) {
                          rt.tick();
                          const zf::Label h4964 = it4963.label;
                          const zf::S t4965 = it4963.target;
                          const zf::Path hp5032 = zf::Path::one(h4964);
                          const zf::Path p5033 = zf::Path::cat(p5031, hp5032);
                          zf::S s4968;
                          {
                            zf::Acc acc4972(st);
                            for (zf::Arcs it4969(st, t4965); it4969.next();) {
                              rt.tick();
                              const zf::Label h4970 = it4969.label;
                              const zf::S t4971 = it4969.target;
                              const zf::Path hp5034 = zf::Path::one(h4970);
                              const zf::Path p5035 = zf::Path::cat(p5033, hp5034);
                              const zf::Path p5036 = zf::Path::cat(q4930, p5035);
                              zf::S s4974;
                              {
                                zf::Acc acc4978(st);
                                for (zf::Arcs it4975(st, t4971); it4975.next();) {
                                  rt.tick();
                                  const zf::Label h4976 = it4975.label;
                                  const zf::S t4977 = it4975.target;
                                  const zf::Path hp5037 = zf::Path::one(h4976);
                                  zf::S s4980;
                                  {
                                    zf::Acc acc4984(st);
                                    for (zf::Arcs it4981(st, t4977); it4981.next();) {
                                      rt.tick();
                                      const zf::Label h4982 = it4981.label;
                                      const zf::S t4983 = it4981.target;
                                      const zf::Path hp5038 = zf::Path::one(h4982);
                                      const zf::Path p5039 = zf::Path::cat(hp5037, hp5038);
                                      zf::S s4986;
                                      {
                                        zf::Acc acc4990(st);
                                        for (zf::Arcs it4987(st, t4983); it4987.next();) {
                                          rt.tick();
                                          const zf::Label h4988 = it4987.label;
                                          const zf::S t4989 = it4987.target;
                                          const zf::Path hp5040 = zf::Path::one(h4988);
                                          const zf::Path p5041 = zf::Path::cat(p5039, hp5040);
                                          zf::S s4992;
                                          {
                                            zf::Acc acc4996(st);
                                            for (zf::Arcs it4993(st, t4989); it4993.next();) {
                                              rt.tick();
                                              const zf::Label h4994 = it4993.label;
                                              const zf::S t4995 = it4993.target;
                                              const zf::Path hp5042 = zf::Path::one(h4994);
                                              const zf::Path p5043 = zf::Path::cat(p5041, hp5042);
                                              zf::S s4998;
                                              {
                                                zf::Acc acc5002(st);
                                                for (zf::Arcs it4999(st, t4995); it4999.next();) {
                                                rt.tick();
                                                const zf::Label h5000 = it4999.label;
                                                const zf::S t5001 = it4999.target;
                                                const zf::Path hp5044 = zf::Path::one(h5000);
                                                const zf::Path p5045 = zf::Path::cat(p5043, hp5044);
                                                zf::S s5004;
                                                {
                                                zf::Acc acc5008(st);
                                                for (zf::Arcs it5005(st, t5001); it5005.next();) {
                                                rt.tick();
                                                const zf::Label h5006 = it5005.label;
                                                const zf::S t5007 = it5005.target;
                                                const zf::Path hp5046 = zf::Path::one(h5006);
                                                const zf::Path p5047 = zf::Path::cat(p5045, hp5046);
                                                zf::S s5010;
                                                {
                                                zf::Acc acc5014(st);
                                                for (zf::Arcs it5011(st, t5007); it5011.next();) {
                                                rt.tick();
                                                const zf::Label h5012 = it5011.label;
                                                const zf::S t5013 = it5011.target;
                                                const zf::Path hp5048 = zf::Path::one(h5012);
                                                const zf::Path p5049 = zf::Path::cat(p5047, hp5048);
                                                zf::S s5016;
                                                {
                                                zf::Acc acc5020(st);
                                                for (zf::Arcs it5017(st, t5013); it5017.next();) {
                                                rt.tick();
                                                const zf::Label h5018 = it5017.label;
                                                const zf::S t5019 = it5017.target;
                                                const zf::Path hp5050 = zf::Path::one(h5018);
                                                const zf::Path p5051 = zf::Path::cat(p5049, hp5050);
                                                const zf::Path p5052 = zf::Path::cat(p5036, p5051);
                                                const zf::Path p5053 = zf::Path::cat(K2, p5052);
                                                const zf::S r5021 = zf::mat(st, zf::single(st, p5053));
                                                acc5020.add(r5021);
                                                }
                                                s5016 = acc5020.done();
                                                }
                                                const zf::S r5015 = s5016;
                                                acc5014.add(r5015);
                                                }
                                                s5010 = acc5014.done();
                                                }
                                                const zf::S r5009 = s5010;
                                                acc5008.add(r5009);
                                                }
                                                s5004 = acc5008.done();
                                                }
                                                const zf::S r5003 = s5004;
                                                acc5002.add(r5003);
                                                }
                                                s4998 = acc5002.done();
                                              }
                                              const zf::S r4997 = s4998;
                                              acc4996.add(r4997);
                                            }
                                            s4992 = acc4996.done();
                                          }
                                          const zf::S r4991 = s4992;
                                          acc4990.add(r4991);
                                        }
                                        s4986 = acc4990.done();
                                      }
                                      const zf::S r4985 = s4986;
                                      acc4984.add(r4985);
                                    }
                                    s4980 = acc4984.done();
                                  }
                                  const zf::S r4979 = s4980;
                                  acc4978.add(r4979);
                                }
                                s4974 = acc4978.done();
                              }
                              const zf::S r4973 = s4974;
                              acc4972.add(r4973);
                            }
                            s4968 = acc4972.done();
                          }
                          const zf::S r4967 = s4968;
                          acc4966.add(r4967);
                        }
                        s4962 = acc4966.done();
                      }
                      const zf::S r4961 = s4962;
                      acc4960.add(r4961);
                    }
                    s4956 = acc4960.done();
                  }
                  const zf::S r4955 = s4956;
                  acc4954.add(r4955);
                }
                s4950 = acc4954.done();
              }
              const zf::S r4949 = s4950;
              acc4948.add(r4949);
            }
            s4944 = acc4948.done();
          }
          const zf::S r4943 = s4944;
          acc4942.add(r4943);
        }
        s4938 = acc4942.done();
      }
      const zf::S r4937 = s4938;
      acc4936.add(r4937);
    }
    s4932 = acc4936.done();
  }
  return s4932;
}
static zf::S f4781(zf::Rt& rt, zf::S q4739, const zf::Path& q4751, const zf::Path& q4779, zf::S q4780) {
  zf::Store& st = rt.st;
  zf::S s4782;
  {
    zf::Acc acc4786(st);
    for (zf::Arcs it4783(st, q4739); it4783.next();) {
      rt.tick();
      const zf::Label h4784 = it4783.label;
      const zf::S t4785 = it4783.target;
      const zf::Path hp5056 = zf::Path::one(h4784);
      const zf::Path p5057 = zf::Path::cat(q4751, hp5056);
      zf::S s4788;
      {
        zf::Acc acc4792(st);
        for (zf::Arcs it4789(st, t4785); it4789.next();) {
          rt.tick();
          const zf::Label h4790 = it4789.label;
          const zf::S t4791 = it4789.target;
          zf::S s4794;
          {
            zf::Acc acc4798(st);
            for (zf::Arcs it4795(st, t4791); it4795.next();) {
              rt.tick();
              const zf::Label h4796 = it4795.label;
              const zf::S t4797 = it4795.target;
              const zf::Path hp4899 = zf::Path::one(h4796);
              zf::S s4800;
              {
                zf::Acc acc4804(st);
                for (zf::Arcs it4801(st, t4797); it4801.next();) {
                  rt.tick();
                  const zf::Label h4802 = it4801.label;
                  const zf::S t4803 = it4801.target;
                  const zf::Path hp4900 = zf::Path::one(h4802);
                  const zf::Path p4901 = zf::Path::cat(hp4899, hp4900);
                  zf::S s4806;
                  {
                    zf::Acc acc4810(st);
                    for (zf::Arcs it4807(st, t4803); it4807.next();) {
                      rt.tick();
                      const zf::Label h4808 = it4807.label;
                      const zf::S t4809 = it4807.target;
                      const zf::Path hp4902 = zf::Path::one(h4808);
                      const zf::Path p4903 = zf::Path::cat(p4901, hp4902);
                      zf::S s4812;
                      {
                        zf::Acc acc4816(st);
                        for (zf::Arcs it4813(st, t4809); it4813.next();) {
                          rt.tick();
                          const zf::Label h4814 = it4813.label;
                          const zf::S t4815 = it4813.target;
                          const zf::Path hp4904 = zf::Path::one(h4814);
                          const zf::Path p4905 = zf::Path::cat(p4903, hp4904);
                          zf::S s4818;
                          {
                            zf::Acc acc4822(st);
                            for (zf::Arcs it4819(st, t4815); it4819.next();) {
                              rt.tick();
                              const zf::Label h4820 = it4819.label;
                              const zf::S t4821 = it4819.target;
                              const zf::Path hp4906 = zf::Path::one(h4820);
                              const zf::Path p4907 = zf::Path::cat(p4905, hp4906);
                              zf::S s4824;
                              {
                                zf::Acc acc4828(st);
                                for (zf::Arcs it4825(st, t4821); it4825.next();) {
                                  rt.tick();
                                  const zf::Label h4826 = it4825.label;
                                  const zf::S t4827 = it4825.target;
                                  const zf::Path hp4908 = zf::Path::one(h4826);
                                  const zf::Path p4909 = zf::Path::cat(p4907, hp4908);
                                  zf::S s4830;
                                  {
                                    zf::Acc acc4834(st);
                                    for (zf::Arcs it4831(st, t4827); it4831.next();) {
                                      rt.tick();
                                      const zf::Label h4832 = it4831.label;
                                      const zf::S t4833 = it4831.target;
                                      const zf::Path hp4910 = zf::Path::one(h4832);
                                      const zf::Path p4911 = zf::Path::cat(p4909, hp4910);
                                      zf::S s4836;
                                      {
                                        zf::Acc acc4840(st);
                                        for (zf::Arcs it4837(st, t4833); it4837.next();) {
                                          rt.tick();
                                          const zf::Label h4838 = it4837.label;
                                          const zf::S t4839 = it4837.target;
                                          const zf::Path hp4912 = zf::Path::one(h4838);
                                          const zf::Path p4913 = zf::Path::cat(p4911, hp4912);
                                          zf::S s4842;
                                          {
                                            zf::Acc acc4846(st);
                                            for (zf::Arcs it4843(st, t4839); it4843.next();) {
                                              rt.tick();
                                              const zf::Label h4844 = it4843.label;
                                              const zf::S t4845 = it4843.target;
                                              const zf::Path hp4914 = zf::Path::one(h4844);
                                              zf::S s4848;
                                              {
                                                zf::Acc acc4852(st);
                                                for (zf::Arcs it4849(st, t4845); it4849.next();) {
                                                rt.tick();
                                                const zf::Label h4850 = it4849.label;
                                                const zf::S t4851 = it4849.target;
                                                const zf::Path hp4915 = zf::Path::one(h4850);
                                                const zf::Path p4916 = zf::Path::cat(hp4914, hp4915);
                                                zf::S s4854;
                                                {
                                                zf::Acc acc4858(st);
                                                for (zf::Arcs it4855(st, t4851); it4855.next();) {
                                                rt.tick();
                                                const zf::Label h4856 = it4855.label;
                                                const zf::S t4857 = it4855.target;
                                                const zf::Path hp4917 = zf::Path::one(h4856);
                                                const zf::Path p4918 = zf::Path::cat(p4916, hp4917);
                                                zf::S s4860;
                                                {
                                                zf::Acc acc4864(st);
                                                for (zf::Arcs it4861(st, t4857); it4861.next();) {
                                                rt.tick();
                                                const zf::Label h4862 = it4861.label;
                                                const zf::S t4863 = it4861.target;
                                                const zf::Path hp4919 = zf::Path::one(h4862);
                                                const zf::Path p4920 = zf::Path::cat(p4918, hp4919);
                                                zf::S s4866;
                                                {
                                                zf::Acc acc4870(st);
                                                for (zf::Arcs it4867(st, t4863); it4867.next();) {
                                                rt.tick();
                                                const zf::Label h4868 = it4867.label;
                                                const zf::S t4869 = it4867.target;
                                                const zf::Path hp4921 = zf::Path::one(h4868);
                                                const zf::Path p4922 = zf::Path::cat(p4920, hp4921);
                                                zf::S s4872;
                                                {
                                                zf::Acc acc4876(st);
                                                for (zf::Arcs it4873(st, t4869); it4873.next();) {
                                                rt.tick();
                                                const zf::Label h4874 = it4873.label;
                                                const zf::S t4875 = it4873.target;
                                                const zf::Path hp4923 = zf::Path::one(h4874);
                                                const zf::Path p4924 = zf::Path::cat(p4922, hp4923);
                                                zf::S s4878;
                                                {
                                                zf::Acc acc4882(st);
                                                for (zf::Arcs it4879(st, t4875); it4879.next();) {
                                                rt.tick();
                                                const zf::Label h4880 = it4879.label;
                                                const zf::S t4881 = it4879.target;
                                                const zf::Path hp4925 = zf::Path::one(h4880);
                                                const zf::Path p4926 = zf::Path::cat(p4924, hp4925);
                                                zf::S s4884;
                                                {
                                                zf::Acc acc4888(st);
                                                for (zf::Arcs it4885(st, t4881); it4885.next();) {
                                                rt.tick();
                                                const zf::Label h4886 = it4885.label;
                                                const zf::S t4887 = it4885.target;
                                                const zf::Path hp4927 = zf::Path::one(h4886);
                                                const zf::Path p4928 = zf::Path::cat(p4926, hp4927);
                                                const zf::Path p4929 = zf::Path::cat(p4913, p4928);
                                                zf::S s4890;
                                                {
                                                zf::Acc acc4894(st);
                                                for (zf::Arcs it4891(st, t4887); it4891.next();) {
                                                rt.tick();
                                                const zf::Label h4892 = it4891.label;
                                                const zf::S t4893 = it4891.target;
                                                const zf::Path hp4897 = zf::Path::one(h4892);
                                                const zf::S s5054 = f4931(rt, t4893, hp4897, p4929);
                                                const zf::S r4895 = s5054;
                                                acc4894.add(r4895);
                                                }
                                                s4890 = acc4894.done();
                                                }
                                                const zf::S r4889 = s4890;
                                                acc4888.add(r4889);
                                                }
                                                s4884 = acc4888.done();
                                                }
                                                const zf::S r4883 = s4884;
                                                acc4882.add(r4883);
                                                }
                                                s4878 = acc4882.done();
                                                }
                                                const zf::S r4877 = s4878;
                                                acc4876.add(r4877);
                                                }
                                                s4872 = acc4876.done();
                                                }
                                                const zf::S r4871 = s4872;
                                                acc4870.add(r4871);
                                                }
                                                s4866 = acc4870.done();
                                                }
                                                const zf::S r4865 = s4866;
                                                acc4864.add(r4865);
                                                }
                                                s4860 = acc4864.done();
                                                }
                                                const zf::S r4859 = s4860;
                                                acc4858.add(r4859);
                                                }
                                                s4854 = acc4858.done();
                                                }
                                                const zf::S r4853 = s4854;
                                                acc4852.add(r4853);
                                                }
                                                s4848 = acc4852.done();
                                              }
                                              const zf::S r4847 = s4848;
                                              acc4846.add(r4847);
                                            }
                                            s4842 = acc4846.done();
                                          }
                                          const zf::S r4841 = s4842;
                                          acc4840.add(r4841);
                                        }
                                        s4836 = acc4840.done();
                                      }
                                      const zf::S r4835 = s4836;
                                      acc4834.add(r4835);
                                    }
                                    s4830 = acc4834.done();
                                  }
                                  const zf::S r4829 = s4830;
                                  acc4828.add(r4829);
                                }
                                s4824 = acc4828.done();
                              }
                              const zf::S r4823 = s4824;
                              acc4822.add(r4823);
                            }
                            s4818 = acc4822.done();
                          }
                          const zf::S r4817 = s4818;
                          acc4816.add(r4817);
                        }
                        s4812 = acc4816.done();
                      }
                      const zf::S r4811 = s4812;
                      acc4810.add(r4811);
                    }
                    s4806 = acc4810.done();
                  }
                  const zf::S r4805 = s4806;
                  acc4804.add(r4805);
                }
                s4800 = acc4804.done();
              }
              const zf::S r4799 = s4800;
              acc4798.add(r4799);
            }
            s4794 = acc4798.done();
          }
          const zf::Path hp5058 = zf::Path::one(h4790);
          zf::S s5055 = zf::kEmpty;
          if (zf::has_groups(st, t4791)) {
            const zf::Path p5059 = zf::Path::cat(p5057, hp5058);
            const zf::Path p5060 = zf::Path::cat(q4779, p5059);
            const zf::Path p5061 = zf::Path::cat(K0, p5060);
            s5055 = zf::mat(st, zf::uni(zf::base(q4780), zf::single(st, p5061)));
          }
          const zf::S r4793 = zf::mat(st, zf::uni(zf::base(s4794), zf::base(s5055)));
          acc4792.add(r4793);
        }
        s4788 = acc4792.done();
      }
      const zf::S r4787 = s4788;
      acc4786.add(r4787);
    }
    s4782 = acc4786.done();
  }
  return s4782;
}
static zf::S f4624(zf::Rt& rt, zf::S q4582, const zf::Path& q4588, const zf::Path& q4604, zf::S q4623) {
  zf::Store& st = rt.st;
  zf::S s4625;
  {
    zf::Acc acc4629(st);
    for (zf::Arcs it4626(st, q4582); it4626.next();) {
      rt.tick();
      const zf::Label h4627 = it4626.label;
      const zf::S t4628 = it4626.target;
      const zf::Path hp4752 = zf::Path::one(h4627);
      const zf::Path p4753 = zf::Path::cat(q4588, hp4752);
      zf::S s4631;
      {
        zf::Acc acc4635(st);
        for (zf::Arcs it4632(st, t4628); it4632.next();) {
          rt.tick();
          const zf::Label h4633 = it4632.label;
          const zf::S t4634 = it4632.target;
          const zf::Path hp4754 = zf::Path::one(h4633);
          const zf::Path p4755 = zf::Path::cat(p4753, hp4754);
          zf::S s4637;
          {
            zf::Acc acc4641(st);
            for (zf::Arcs it4638(st, t4634); it4638.next();) {
              rt.tick();
              const zf::Label h4639 = it4638.label;
              const zf::S t4640 = it4638.target;
              const zf::Path hp4756 = zf::Path::one(h4639);
              const zf::Path p4757 = zf::Path::cat(p4755, hp4756);
              zf::S s4643;
              {
                zf::Acc acc4647(st);
                for (zf::Arcs it4644(st, t4640); it4644.next();) {
                  rt.tick();
                  const zf::Label h4645 = it4644.label;
                  const zf::S t4646 = it4644.target;
                  const zf::Path hp4758 = zf::Path::one(h4645);
                  const zf::Path p4759 = zf::Path::cat(p4757, hp4758);
                  zf::S s4649;
                  {
                    zf::Acc acc4653(st);
                    for (zf::Arcs it4650(st, t4646); it4650.next();) {
                      rt.tick();
                      const zf::Label h4651 = it4650.label;
                      const zf::S t4652 = it4650.target;
                      const zf::Path hp4760 = zf::Path::one(h4651);
                      const zf::Path p4761 = zf::Path::cat(p4759, hp4760);
                      const zf::Path p4762 = zf::Path::cat(q4604, p4761);
                      zf::S s4655;
                      {
                        zf::Acc acc4659(st);
                        for (zf::Arcs it4656(st, t4652); it4656.next();) {
                          rt.tick();
                          const zf::Label h4657 = it4656.label;
                          const zf::S t4658 = it4656.target;
                          const zf::Path hp4763 = zf::Path::one(h4657);
                          zf::S s4661;
                          {
                            zf::Acc acc4665(st);
                            for (zf::Arcs it4662(st, t4658); it4662.next();) {
                              rt.tick();
                              const zf::Label h4663 = it4662.label;
                              const zf::S t4664 = it4662.target;
                              const zf::Path hp4764 = zf::Path::one(h4663);
                              const zf::Path p4765 = zf::Path::cat(hp4763, hp4764);
                              zf::S s4667;
                              {
                                zf::Acc acc4671(st);
                                for (zf::Arcs it4668(st, t4664); it4668.next();) {
                                  rt.tick();
                                  const zf::Label h4669 = it4668.label;
                                  const zf::S t4670 = it4668.target;
                                  const zf::Path hp4766 = zf::Path::one(h4669);
                                  const zf::Path p4767 = zf::Path::cat(p4765, hp4766);
                                  zf::S s4673;
                                  {
                                    zf::Acc acc4677(st);
                                    for (zf::Arcs it4674(st, t4670); it4674.next();) {
                                      rt.tick();
                                      const zf::Label h4675 = it4674.label;
                                      const zf::S t4676 = it4674.target;
                                      const zf::Path hp4768 = zf::Path::one(h4675);
                                      const zf::Path p4769 = zf::Path::cat(p4767, hp4768);
                                      zf::S s4679;
                                      {
                                        zf::Acc acc4683(st);
                                        for (zf::Arcs it4680(st, t4676); it4680.next();) {
                                          rt.tick();
                                          const zf::Label h4681 = it4680.label;
                                          const zf::S t4682 = it4680.target;
                                          const zf::Path hp4770 = zf::Path::one(h4681);
                                          const zf::Path p4771 = zf::Path::cat(p4769, hp4770);
                                          zf::S s4685;
                                          {
                                            zf::Acc acc4689(st);
                                            for (zf::Arcs it4686(st, t4682); it4686.next();) {
                                              rt.tick();
                                              const zf::Label h4687 = it4686.label;
                                              const zf::S t4688 = it4686.target;
                                              const zf::Path hp4772 = zf::Path::one(h4687);
                                              const zf::Path p4773 = zf::Path::cat(p4771, hp4772);
                                              zf::S s4691;
                                              {
                                                zf::Acc acc4695(st);
                                                for (zf::Arcs it4692(st, t4688); it4692.next();) {
                                                rt.tick();
                                                const zf::Label h4693 = it4692.label;
                                                const zf::S t4694 = it4692.target;
                                                const zf::Path hp4774 = zf::Path::one(h4693);
                                                const zf::Path p4775 = zf::Path::cat(p4773, hp4774);
                                                zf::S s4697;
                                                {
                                                zf::Acc acc4701(st);
                                                for (zf::Arcs it4698(st, t4694); it4698.next();) {
                                                rt.tick();
                                                const zf::Label h4699 = it4698.label;
                                                const zf::S t4700 = it4698.target;
                                                const zf::Path hp4776 = zf::Path::one(h4699);
                                                const zf::Path p4777 = zf::Path::cat(p4775, hp4776);
                                                const zf::Path p4778 = zf::Path::cat(p4762, p4777);
                                                zf::S s4703;
                                                {
                                                zf::Acc acc4707(st);
                                                for (zf::Arcs it4704(st, t4700); it4704.next();) {
                                                rt.tick();
                                                const zf::Label h4705 = it4704.label;
                                                const zf::S t4706 = it4704.target;
                                                const zf::Path hp4740 = zf::Path::one(h4705);
                                                zf::S s4709;
                                                {
                                                zf::Acc acc4713(st);
                                                for (zf::Arcs it4710(st, t4706); it4710.next();) {
                                                rt.tick();
                                                const zf::Label h4711 = it4710.label;
                                                const zf::S t4712 = it4710.target;
                                                const zf::Path hp4741 = zf::Path::one(h4711);
                                                const zf::Path p4742 = zf::Path::cat(hp4740, hp4741);
                                                zf::S s4715;
                                                {
                                                zf::Acc acc4719(st);
                                                for (zf::Arcs it4716(st, t4712); it4716.next();) {
                                                rt.tick();
                                                const zf::Label h4717 = it4716.label;
                                                const zf::S t4718 = it4716.target;
                                                const zf::Path hp4743 = zf::Path::one(h4717);
                                                const zf::Path p4744 = zf::Path::cat(p4742, hp4743);
                                                zf::S s4721;
                                                {
                                                zf::Acc acc4725(st);
                                                for (zf::Arcs it4722(st, t4718); it4722.next();) {
                                                rt.tick();
                                                const zf::Label h4723 = it4722.label;
                                                const zf::S t4724 = it4722.target;
                                                const zf::Path hp4745 = zf::Path::one(h4723);
                                                const zf::Path p4746 = zf::Path::cat(p4744, hp4745);
                                                zf::S s4727;
                                                {
                                                zf::Acc acc4731(st);
                                                for (zf::Arcs it4728(st, t4724); it4728.next();) {
                                                rt.tick();
                                                const zf::Label h4729 = it4728.label;
                                                const zf::S t4730 = it4728.target;
                                                const zf::Path hp4747 = zf::Path::one(h4729);
                                                const zf::Path p4748 = zf::Path::cat(p4746, hp4747);
                                                zf::S s4733;
                                                {
                                                zf::Acc acc4737(st);
                                                for (zf::Arcs it4734(st, t4730); it4734.next();) {
                                                rt.tick();
                                                const zf::Label h4735 = it4734.label;
                                                const zf::S t4736 = it4734.target;
                                                const zf::Path hp4749 = zf::Path::one(h4735);
                                                const zf::Path p4750 = zf::Path::cat(p4748, hp4749);
                                                const zf::S s5062 = f4781(rt, t4736, p4750, p4778, q4623);
                                                const zf::S r4738 = s5062;
                                                acc4737.add(r4738);
                                                }
                                                s4733 = acc4737.done();
                                                }
                                                const zf::S r4732 = s4733;
                                                acc4731.add(r4732);
                                                }
                                                s4727 = acc4731.done();
                                                }
                                                const zf::S r4726 = s4727;
                                                acc4725.add(r4726);
                                                }
                                                s4721 = acc4725.done();
                                                }
                                                const zf::S r4720 = s4721;
                                                acc4719.add(r4720);
                                                }
                                                s4715 = acc4719.done();
                                                }
                                                const zf::S r4714 = s4715;
                                                acc4713.add(r4714);
                                                }
                                                s4709 = acc4713.done();
                                                }
                                                const zf::S r4708 = s4709;
                                                acc4707.add(r4708);
                                                }
                                                s4703 = acc4707.done();
                                                }
                                                const zf::S r4702 = s4703;
                                                acc4701.add(r4702);
                                                }
                                                s4697 = acc4701.done();
                                                }
                                                const zf::S r4696 = s4697;
                                                acc4695.add(r4696);
                                                }
                                                s4691 = acc4695.done();
                                              }
                                              const zf::S r4690 = s4691;
                                              acc4689.add(r4690);
                                            }
                                            s4685 = acc4689.done();
                                          }
                                          const zf::S r4684 = s4685;
                                          acc4683.add(r4684);
                                        }
                                        s4679 = acc4683.done();
                                      }
                                      const zf::S r4678 = s4679;
                                      acc4677.add(r4678);
                                    }
                                    s4673 = acc4677.done();
                                  }
                                  const zf::S r4672 = s4673;
                                  acc4671.add(r4672);
                                }
                                s4667 = acc4671.done();
                              }
                              const zf::S r4666 = s4667;
                              acc4665.add(r4666);
                            }
                            s4661 = acc4665.done();
                          }
                          const zf::S r4660 = s4661;
                          acc4659.add(r4660);
                        }
                        s4655 = acc4659.done();
                      }
                      const zf::S r4654 = s4655;
                      acc4653.add(r4654);
                    }
                    s4649 = acc4653.done();
                  }
                  const zf::S r4648 = s4649;
                  acc4647.add(r4648);
                }
                s4643 = acc4647.done();
              }
              const zf::S r4642 = s4643;
              acc4641.add(r4642);
            }
            s4637 = acc4641.done();
          }
          const zf::S r4636 = s4637;
          acc4635.add(r4636);
        }
        s4631 = acc4635.done();
      }
      const zf::S r4630 = s4631;
      acc4629.add(r4630);
    }
    s4625 = acc4629.done();
  }
  return s4625;
}
static zf::S f4467(zf::Rt& rt, zf::S q4427, const zf::Path& q4466) {
  zf::Store& st = rt.st;
  zf::S s4468;
  {
    zf::Acc acc4472(st);
    for (zf::Arcs it4469(st, q4427); it4469.next();) {
      rt.tick();
      const zf::Label h4470 = it4469.label;
      const zf::S t4471 = it4469.target;
      const zf::Path hp4605 = zf::Path::one(h4470);
      zf::S s4474;
      {
        zf::Acc acc4478(st);
        for (zf::Arcs it4475(st, t4471); it4475.next();) {
          rt.tick();
          const zf::Label h4476 = it4475.label;
          const zf::S t4477 = it4475.target;
          const zf::Path hp4606 = zf::Path::one(h4476);
          const zf::Path p4607 = zf::Path::cat(hp4605, hp4606);
          zf::S s4480;
          {
            zf::Acc acc4484(st);
            for (zf::Arcs it4481(st, t4477); it4481.next();) {
              rt.tick();
              const zf::Label h4482 = it4481.label;
              const zf::S t4483 = it4481.target;
              const zf::Path hp4608 = zf::Path::one(h4482);
              const zf::Path p4609 = zf::Path::cat(p4607, hp4608);
              zf::S s4486;
              {
                zf::Acc acc4490(st);
                for (zf::Arcs it4487(st, t4483); it4487.next();) {
                  rt.tick();
                  const zf::Label h4488 = it4487.label;
                  const zf::S t4489 = it4487.target;
                  const zf::Path hp4610 = zf::Path::one(h4488);
                  const zf::Path p4611 = zf::Path::cat(p4609, hp4610);
                  zf::S s4492;
                  {
                    zf::Acc acc4496(st);
                    for (zf::Arcs it4493(st, t4489); it4493.next();) {
                      rt.tick();
                      const zf::Label h4494 = it4493.label;
                      const zf::S t4495 = it4493.target;
                      const zf::Path hp4612 = zf::Path::one(h4494);
                      const zf::Path p4613 = zf::Path::cat(p4611, hp4612);
                      zf::S s4498;
                      {
                        zf::Acc acc4502(st);
                        for (zf::Arcs it4499(st, t4495); it4499.next();) {
                          rt.tick();
                          const zf::Label h4500 = it4499.label;
                          const zf::S t4501 = it4499.target;
                          const zf::Path hp4614 = zf::Path::one(h4500);
                          const zf::Path p4615 = zf::Path::cat(p4613, hp4614);
                          zf::S s4504;
                          {
                            zf::Acc acc4508(st);
                            for (zf::Arcs it4505(st, t4501); it4505.next();) {
                              rt.tick();
                              const zf::Label h4506 = it4505.label;
                              const zf::S t4507 = it4505.target;
                              const zf::Path hp4616 = zf::Path::one(h4506);
                              const zf::Path p4617 = zf::Path::cat(p4615, hp4616);
                              zf::S s4510;
                              {
                                zf::Acc acc4514(st);
                                for (zf::Arcs it4511(st, t4507); it4511.next();) {
                                  rt.tick();
                                  const zf::Label h4512 = it4511.label;
                                  const zf::S t4513 = it4511.target;
                                  const zf::Path hp4618 = zf::Path::one(h4512);
                                  const zf::Path p4619 = zf::Path::cat(p4617, hp4618);
                                  const zf::Path p4620 = zf::Path::cat(q4466, p4619);
                                  const zf::Path p4621 = zf::Path::cat(K3, p4620);
                                  const zf::S s4622 = zf::mat(st, zf::uni(zf::base(L10), zf::single(st, p4621)));
                                  zf::S s4516;
                                  {
                                    zf::Acc acc4520(st);
                                    for (zf::Arcs it4517(st, t4513); it4517.next();) {
                                      rt.tick();
                                      const zf::Label h4518 = it4517.label;
                                      const zf::S t4519 = it4517.target;
                                      const zf::Path hp4589 = zf::Path::one(h4518);
                                      zf::S s4522;
                                      {
                                        zf::Acc acc4526(st);
                                        for (zf::Arcs it4523(st, t4519); it4523.next();) {
                                          rt.tick();
                                          const zf::Label h4524 = it4523.label;
                                          const zf::S t4525 = it4523.target;
                                          const zf::Path hp4590 = zf::Path::one(h4524);
                                          const zf::Path p4591 = zf::Path::cat(hp4589, hp4590);
                                          zf::S s4528;
                                          {
                                            zf::Acc acc4532(st);
                                            for (zf::Arcs it4529(st, t4525); it4529.next();) {
                                              rt.tick();
                                              const zf::Label h4530 = it4529.label;
                                              const zf::S t4531 = it4529.target;
                                              const zf::Path hp4592 = zf::Path::one(h4530);
                                              const zf::Path p4593 = zf::Path::cat(p4591, hp4592);
                                              zf::S s4534;
                                              {
                                                zf::Acc acc4538(st);
                                                for (zf::Arcs it4535(st, t4531); it4535.next();) {
                                                rt.tick();
                                                const zf::Label h4536 = it4535.label;
                                                const zf::S t4537 = it4535.target;
                                                const zf::Path hp4594 = zf::Path::one(h4536);
                                                const zf::Path p4595 = zf::Path::cat(p4593, hp4594);
                                                zf::S s4540;
                                                {
                                                zf::Acc acc4544(st);
                                                for (zf::Arcs it4541(st, t4537); it4541.next();) {
                                                rt.tick();
                                                const zf::Label h4542 = it4541.label;
                                                const zf::S t4543 = it4541.target;
                                                const zf::Path hp4596 = zf::Path::one(h4542);
                                                const zf::Path p4597 = zf::Path::cat(p4595, hp4596);
                                                zf::S s4546;
                                                {
                                                zf::Acc acc4550(st);
                                                for (zf::Arcs it4547(st, t4543); it4547.next();) {
                                                rt.tick();
                                                const zf::Label h4548 = it4547.label;
                                                const zf::S t4549 = it4547.target;
                                                const zf::Path hp4598 = zf::Path::one(h4548);
                                                const zf::Path p4599 = zf::Path::cat(p4597, hp4598);
                                                zf::S s4552;
                                                {
                                                zf::Acc acc4556(st);
                                                for (zf::Arcs it4553(st, t4549); it4553.next();) {
                                                rt.tick();
                                                const zf::Label h4554 = it4553.label;
                                                const zf::S t4555 = it4553.target;
                                                const zf::Path hp4600 = zf::Path::one(h4554);
                                                const zf::Path p4601 = zf::Path::cat(p4599, hp4600);
                                                zf::S s4558;
                                                {
                                                zf::Acc acc4562(st);
                                                for (zf::Arcs it4559(st, t4555); it4559.next();) {
                                                rt.tick();
                                                const zf::Label h4560 = it4559.label;
                                                const zf::S t4561 = it4559.target;
                                                const zf::Path hp4602 = zf::Path::one(h4560);
                                                const zf::Path p4603 = zf::Path::cat(p4601, hp4602);
                                                zf::S s4564;
                                                {
                                                zf::Acc acc4568(st);
                                                for (zf::Arcs it4565(st, t4561); it4565.next();) {
                                                rt.tick();
                                                const zf::Label h4566 = it4565.label;
                                                const zf::S t4567 = it4565.target;
                                                const zf::Path hp4583 = zf::Path::one(h4566);
                                                zf::S s4570;
                                                {
                                                zf::Acc acc4574(st);
                                                for (zf::Arcs it4571(st, t4567); it4571.next();) {
                                                rt.tick();
                                                const zf::Label h4572 = it4571.label;
                                                const zf::S t4573 = it4571.target;
                                                const zf::Path hp4584 = zf::Path::one(h4572);
                                                const zf::Path p4585 = zf::Path::cat(hp4583, hp4584);
                                                zf::S s4576;
                                                {
                                                zf::Acc acc4580(st);
                                                for (zf::Arcs it4577(st, t4573); it4577.next();) {
                                                rt.tick();
                                                const zf::Label h4578 = it4577.label;
                                                const zf::S t4579 = it4577.target;
                                                const zf::Path hp4586 = zf::Path::one(h4578);
                                                const zf::Path p4587 = zf::Path::cat(p4585, hp4586);
                                                const zf::S s5063 = f4624(rt, t4579, p4587, p4603, s4622);
                                                const zf::S r4581 = s5063;
                                                acc4580.add(r4581);
                                                }
                                                s4576 = acc4580.done();
                                                }
                                                const zf::S r4575 = s4576;
                                                acc4574.add(r4575);
                                                }
                                                s4570 = acc4574.done();
                                                }
                                                const zf::S r4569 = s4570;
                                                acc4568.add(r4569);
                                                }
                                                s4564 = acc4568.done();
                                                }
                                                const zf::S r4563 = s4564;
                                                acc4562.add(r4563);
                                                }
                                                s4558 = acc4562.done();
                                                }
                                                const zf::S r4557 = s4558;
                                                acc4556.add(r4557);
                                                }
                                                s4552 = acc4556.done();
                                                }
                                                const zf::S r4551 = s4552;
                                                acc4550.add(r4551);
                                                }
                                                s4546 = acc4550.done();
                                                }
                                                const zf::S r4545 = s4546;
                                                acc4544.add(r4545);
                                                }
                                                s4540 = acc4544.done();
                                                }
                                                const zf::S r4539 = s4540;
                                                acc4538.add(r4539);
                                                }
                                                s4534 = acc4538.done();
                                              }
                                              const zf::S r4533 = s4534;
                                              acc4532.add(r4533);
                                            }
                                            s4528 = acc4532.done();
                                          }
                                          const zf::S r4527 = s4528;
                                          acc4526.add(r4527);
                                        }
                                        s4522 = acc4526.done();
                                      }
                                      const zf::S r4521 = s4522;
                                      acc4520.add(r4521);
                                    }
                                    s4516 = acc4520.done();
                                  }
                                  const zf::S r4515 = s4516;
                                  acc4514.add(r4515);
                                }
                                s4510 = acc4514.done();
                              }
                              const zf::S r4509 = s4510;
                              acc4508.add(r4509);
                            }
                            s4504 = acc4508.done();
                          }
                          const zf::S r4503 = s4504;
                          acc4502.add(r4503);
                        }
                        s4498 = acc4502.done();
                      }
                      const zf::S r4497 = s4498;
                      acc4496.add(r4497);
                    }
                    s4492 = acc4496.done();
                  }
                  const zf::S r4491 = s4492;
                  acc4490.add(r4491);
                }
                s4486 = acc4490.done();
              }
              const zf::S r4485 = s4486;
              acc4484.add(r4485);
            }
            s4480 = acc4484.done();
          }
          const zf::S r4479 = s4480;
          acc4478.add(r4479);
        }
        s4474 = acc4478.done();
      }
      const zf::S r4473 = s4474;
      acc4472.add(r4473);
    }
    s4468 = acc4472.done();
  }
  return s4468;
}
static zf::S f4312(zf::Rt& rt, zf::S q4301, const zf::Path& q4311) {
  zf::Store& st = rt.st;
  zf::S s4313;
  {
    zf::Acc acc4317(st);
    for (zf::Arcs it4314(st, q4301); it4314.next();) {
      rt.tick();
      const zf::Label h4315 = it4314.label;
      const zf::S t4316 = it4314.target;
      const zf::Path hp4428 = zf::Path::one(h4315);
      const zf::Path p4429 = zf::Path::cat(q4311, hp4428);
      zf::S s4319;
      {
        zf::Acc acc4323(st);
        for (zf::Arcs it4320(st, t4316); it4320.next();) {
          rt.tick();
          const zf::Label h4321 = it4320.label;
          const zf::S t4322 = it4320.target;
          const zf::Path hp4430 = zf::Path::one(h4321);
          const zf::Path p4431 = zf::Path::cat(p4429, hp4430);
          zf::S s4325;
          {
            zf::Acc acc4329(st);
            for (zf::Arcs it4326(st, t4322); it4326.next();) {
              rt.tick();
              const zf::Label h4327 = it4326.label;
              const zf::S t4328 = it4326.target;
              const zf::Path hp4432 = zf::Path::one(h4327);
              const zf::Path p4433 = zf::Path::cat(p4431, hp4432);
              zf::S s4331;
              {
                zf::Acc acc4335(st);
                for (zf::Arcs it4332(st, t4328); it4332.next();) {
                  rt.tick();
                  const zf::Label h4333 = it4332.label;
                  const zf::S t4334 = it4332.target;
                  const zf::Path hp4434 = zf::Path::one(h4333);
                  zf::S s4337;
                  {
                    zf::Acc acc4341(st);
                    for (zf::Arcs it4338(st, t4334); it4338.next();) {
                      rt.tick();
                      const zf::Label h4339 = it4338.label;
                      const zf::S t4340 = it4338.target;
                      const zf::Path hp4435 = zf::Path::one(h4339);
                      const zf::Path p4436 = zf::Path::cat(hp4434, hp4435);
                      zf::S s4343;
                      {
                        zf::Acc acc4347(st);
                        for (zf::Arcs it4344(st, t4340); it4344.next();) {
                          rt.tick();
                          const zf::Label h4345 = it4344.label;
                          const zf::S t4346 = it4344.target;
                          const zf::Path hp4437 = zf::Path::one(h4345);
                          const zf::Path p4438 = zf::Path::cat(p4436, hp4437);
                          zf::S s4349;
                          {
                            zf::Acc acc4353(st);
                            for (zf::Arcs it4350(st, t4346); it4350.next();) {
                              rt.tick();
                              const zf::Label h4351 = it4350.label;
                              const zf::S t4352 = it4350.target;
                              const zf::Path hp4439 = zf::Path::one(h4351);
                              const zf::Path p4440 = zf::Path::cat(p4438, hp4439);
                              zf::S s4355;
                              {
                                zf::Acc acc4359(st);
                                for (zf::Arcs it4356(st, t4352); it4356.next();) {
                                  rt.tick();
                                  const zf::Label h4357 = it4356.label;
                                  const zf::S t4358 = it4356.target;
                                  const zf::Path hp4441 = zf::Path::one(h4357);
                                  const zf::Path p4442 = zf::Path::cat(p4440, hp4441);
                                  zf::S s4361;
                                  {
                                    zf::Acc acc4365(st);
                                    for (zf::Arcs it4362(st, t4358); it4362.next();) {
                                      rt.tick();
                                      const zf::Label h4363 = it4362.label;
                                      const zf::S t4364 = it4362.target;
                                      const zf::Path hp4443 = zf::Path::one(h4363);
                                      const zf::Path p4444 = zf::Path::cat(p4442, hp4443);
                                      zf::S s4367;
                                      {
                                        zf::Acc acc4371(st);
                                        for (zf::Arcs it4368(st, t4364); it4368.next();) {
                                          rt.tick();
                                          const zf::Label h4369 = it4368.label;
                                          const zf::S t4370 = it4368.target;
                                          const zf::Path hp4445 = zf::Path::one(h4369);
                                          const zf::Path p4446 = zf::Path::cat(p4444, hp4445);
                                          zf::S s4373;
                                          {
                                            zf::Acc acc4377(st);
                                            for (zf::Arcs it4374(st, t4370); it4374.next();) {
                                              rt.tick();
                                              const zf::Label h4375 = it4374.label;
                                              const zf::S t4376 = it4374.target;
                                              const zf::Path hp4447 = zf::Path::one(h4375);
                                              const zf::Path p4448 = zf::Path::cat(p4446, hp4447);
                                              const zf::Path p4449 = zf::Path::cat(p4433, p4448);
                                              zf::S s4379;
                                              {
                                                zf::Acc acc4383(st);
                                                for (zf::Arcs it4380(st, t4376); it4380.next();) {
                                                rt.tick();
                                                const zf::Label h4381 = it4380.label;
                                                const zf::S t4382 = it4380.target;
                                                const zf::Path hp4450 = zf::Path::one(h4381);
                                                zf::S s4385;
                                                {
                                                zf::Acc acc4389(st);
                                                for (zf::Arcs it4386(st, t4382); it4386.next();) {
                                                rt.tick();
                                                const zf::Label h4387 = it4386.label;
                                                const zf::S t4388 = it4386.target;
                                                const zf::Path hp4451 = zf::Path::one(h4387);
                                                const zf::Path p4452 = zf::Path::cat(hp4450, hp4451);
                                                zf::S s4391;
                                                {
                                                zf::Acc acc4395(st);
                                                for (zf::Arcs it4392(st, t4388); it4392.next();) {
                                                rt.tick();
                                                const zf::Label h4393 = it4392.label;
                                                const zf::S t4394 = it4392.target;
                                                const zf::Path hp4453 = zf::Path::one(h4393);
                                                const zf::Path p4454 = zf::Path::cat(p4452, hp4453);
                                                zf::S s4397;
                                                {
                                                zf::Acc acc4401(st);
                                                for (zf::Arcs it4398(st, t4394); it4398.next();) {
                                                rt.tick();
                                                const zf::Label h4399 = it4398.label;
                                                const zf::S t4400 = it4398.target;
                                                const zf::Path hp4455 = zf::Path::one(h4399);
                                                const zf::Path p4456 = zf::Path::cat(p4454, hp4455);
                                                zf::S s4403;
                                                {
                                                zf::Acc acc4407(st);
                                                for (zf::Arcs it4404(st, t4400); it4404.next();) {
                                                rt.tick();
                                                const zf::Label h4405 = it4404.label;
                                                const zf::S t4406 = it4404.target;
                                                const zf::Path hp4457 = zf::Path::one(h4405);
                                                const zf::Path p4458 = zf::Path::cat(p4456, hp4457);
                                                zf::S s4409;
                                                {
                                                zf::Acc acc4413(st);
                                                for (zf::Arcs it4410(st, t4406); it4410.next();) {
                                                rt.tick();
                                                const zf::Label h4411 = it4410.label;
                                                const zf::S t4412 = it4410.target;
                                                const zf::Path hp4459 = zf::Path::one(h4411);
                                                const zf::Path p4460 = zf::Path::cat(p4458, hp4459);
                                                zf::S s4415;
                                                {
                                                zf::Acc acc4419(st);
                                                for (zf::Arcs it4416(st, t4412); it4416.next();) {
                                                rt.tick();
                                                const zf::Label h4417 = it4416.label;
                                                const zf::S t4418 = it4416.target;
                                                const zf::Path hp4461 = zf::Path::one(h4417);
                                                const zf::Path p4462 = zf::Path::cat(p4460, hp4461);
                                                zf::S s4421;
                                                {
                                                zf::Acc acc4425(st);
                                                for (zf::Arcs it4422(st, t4418); it4422.next();) {
                                                rt.tick();
                                                const zf::Label h4423 = it4422.label;
                                                const zf::S t4424 = it4422.target;
                                                const zf::Path hp4463 = zf::Path::one(h4423);
                                                const zf::Path p4464 = zf::Path::cat(p4462, hp4463);
                                                const zf::Path p4465 = zf::Path::cat(p4449, p4464);
                                                const zf::S s5064 = f4467(rt, t4424, p4465);
                                                const zf::S r4426 = s5064;
                                                acc4425.add(r4426);
                                                }
                                                s4421 = acc4425.done();
                                                }
                                                const zf::S r4420 = s4421;
                                                acc4419.add(r4420);
                                                }
                                                s4415 = acc4419.done();
                                                }
                                                const zf::S r4414 = s4415;
                                                acc4413.add(r4414);
                                                }
                                                s4409 = acc4413.done();
                                                }
                                                const zf::S r4408 = s4409;
                                                acc4407.add(r4408);
                                                }
                                                s4403 = acc4407.done();
                                                }
                                                const zf::S r4402 = s4403;
                                                acc4401.add(r4402);
                                                }
                                                s4397 = acc4401.done();
                                                }
                                                const zf::S r4396 = s4397;
                                                acc4395.add(r4396);
                                                }
                                                s4391 = acc4395.done();
                                                }
                                                const zf::S r4390 = s4391;
                                                acc4389.add(r4390);
                                                }
                                                s4385 = acc4389.done();
                                                }
                                                const zf::S r4384 = s4385;
                                                acc4383.add(r4384);
                                                }
                                                s4379 = acc4383.done();
                                              }
                                              const zf::S r4378 = s4379;
                                              acc4377.add(r4378);
                                            }
                                            s4373 = acc4377.done();
                                          }
                                          const zf::S r4372 = s4373;
                                          acc4371.add(r4372);
                                        }
                                        s4367 = acc4371.done();
                                      }
                                      const zf::S r4366 = s4367;
                                      acc4365.add(r4366);
                                    }
                                    s4361 = acc4365.done();
                                  }
                                  const zf::S r4360 = s4361;
                                  acc4359.add(r4360);
                                }
                                s4355 = acc4359.done();
                              }
                              const zf::S r4354 = s4355;
                              acc4353.add(r4354);
                            }
                            s4349 = acc4353.done();
                          }
                          const zf::S r4348 = s4349;
                          acc4347.add(r4348);
                        }
                        s4343 = acc4347.done();
                      }
                      const zf::S r4342 = s4343;
                      acc4341.add(r4342);
                    }
                    s4337 = acc4341.done();
                  }
                  const zf::S r4336 = s4337;
                  acc4335.add(r4336);
                }
                s4331 = acc4335.done();
              }
              const zf::S r4330 = s4331;
              acc4329.add(r4330);
            }
            s4325 = acc4329.done();
          }
          const zf::S r4324 = s4325;
          acc4323.add(r4324);
        }
        s4319 = acc4323.done();
      }
      const zf::S r4318 = s4319;
      acc4317.add(r4318);
    }
    s4313 = acc4317.done();
  }
  return s4313;
}
static zf::S f5576(zf::Rt& rt, zf::S q5534, const zf::Path& q5546, const zf::Path& q5547, const zf::Path& q5575) {
  zf::Store& st = rt.st;
  zf::S s5577;
  {
    zf::Acc acc5581(st);
    for (zf::Arcs it5578(st, q5534); it5578.next();) {
      rt.tick();
      const zf::Label h5579 = it5578.label;
      const zf::S t5580 = it5578.target;
      const zf::Path hp5590 = zf::Path::one(h5579);
      const zf::Path p5591 = zf::Path::cat(q5546, hp5590);
      zf::S s5583;
      {
        zf::Acc acc5587(st);
        for (zf::Arcs it5584(st, t5580); it5584.next();) {
          rt.tick();
          const zf::Label h5585 = it5584.label;
          const zf::S t5586 = it5584.target;
          const zf::S s5589 = st.unwrap(t5586, q5547);
          const zf::Path hp5592 = zf::Path::one(h5585);
          const zf::Path p5593 = zf::Path::cat(p5591, hp5592);
          const zf::Path p5594 = zf::Path::cat(q5575, p5593);
          const zf::S r5588 = zf::mat(st, zf::wrap(zf::base(s5589), p5594));
          acc5587.add(r5588);
        }
        s5583 = acc5587.done();
      }
      const zf::S r5582 = s5583;
      acc5581.add(r5582);
    }
    s5577 = acc5581.done();
  }
  return s5577;
}
static zf::S f5419(zf::Rt& rt, zf::S q5379, const zf::Path& q5385, const zf::Path& q5401, const zf::Path& q5418) {
  zf::Store& st = rt.st;
  zf::S s5420;
  {
    zf::Acc acc5424(st);
    for (zf::Arcs it5421(st, q5379); it5421.next();) {
      rt.tick();
      const zf::Label h5422 = it5421.label;
      const zf::S t5423 = it5421.target;
      const zf::Path hp5548 = zf::Path::one(h5422);
      const zf::Path p5549 = zf::Path::cat(q5385, hp5548);
      zf::S s5426;
      {
        zf::Acc acc5430(st);
        for (zf::Arcs it5427(st, t5423); it5427.next();) {
          rt.tick();
          const zf::Label h5428 = it5427.label;
          const zf::S t5429 = it5427.target;
          const zf::Path hp5550 = zf::Path::one(h5428);
          const zf::Path p5551 = zf::Path::cat(p5549, hp5550);
          zf::S s5432;
          {
            zf::Acc acc5436(st);
            for (zf::Arcs it5433(st, t5429); it5433.next();) {
              rt.tick();
              const zf::Label h5434 = it5433.label;
              const zf::S t5435 = it5433.target;
              const zf::Path hp5552 = zf::Path::one(h5434);
              const zf::Path p5553 = zf::Path::cat(p5551, hp5552);
              zf::S s5438;
              {
                zf::Acc acc5442(st);
                for (zf::Arcs it5439(st, t5435); it5439.next();) {
                  rt.tick();
                  const zf::Label h5440 = it5439.label;
                  const zf::S t5441 = it5439.target;
                  const zf::Path hp5554 = zf::Path::one(h5440);
                  const zf::Path p5555 = zf::Path::cat(p5553, hp5554);
                  zf::S s5444;
                  {
                    zf::Acc acc5448(st);
                    for (zf::Arcs it5445(st, t5441); it5445.next();) {
                      rt.tick();
                      const zf::Label h5446 = it5445.label;
                      const zf::S t5447 = it5445.target;
                      const zf::Path hp5556 = zf::Path::one(h5446);
                      const zf::Path p5557 = zf::Path::cat(p5555, hp5556);
                      const zf::Path p5558 = zf::Path::cat(q5401, p5557);
                      zf::S s5450;
                      {
                        zf::Acc acc5454(st);
                        for (zf::Arcs it5451(st, t5447); it5451.next();) {
                          rt.tick();
                          const zf::Label h5452 = it5451.label;
                          const zf::S t5453 = it5451.target;
                          const zf::Path hp5559 = zf::Path::one(h5452);
                          zf::S s5456;
                          {
                            zf::Acc acc5460(st);
                            for (zf::Arcs it5457(st, t5453); it5457.next();) {
                              rt.tick();
                              const zf::Label h5458 = it5457.label;
                              const zf::S t5459 = it5457.target;
                              const zf::Path hp5560 = zf::Path::one(h5458);
                              const zf::Path p5561 = zf::Path::cat(hp5559, hp5560);
                              zf::S s5462;
                              {
                                zf::Acc acc5466(st);
                                for (zf::Arcs it5463(st, t5459); it5463.next();) {
                                  rt.tick();
                                  const zf::Label h5464 = it5463.label;
                                  const zf::S t5465 = it5463.target;
                                  const zf::Path hp5562 = zf::Path::one(h5464);
                                  const zf::Path p5563 = zf::Path::cat(p5561, hp5562);
                                  zf::S s5468;
                                  {
                                    zf::Acc acc5472(st);
                                    for (zf::Arcs it5469(st, t5465); it5469.next();) {
                                      rt.tick();
                                      const zf::Label h5470 = it5469.label;
                                      const zf::S t5471 = it5469.target;
                                      const zf::Path hp5564 = zf::Path::one(h5470);
                                      const zf::Path p5565 = zf::Path::cat(p5563, hp5564);
                                      zf::S s5474;
                                      {
                                        zf::Acc acc5478(st);
                                        for (zf::Arcs it5475(st, t5471); it5475.next();) {
                                          rt.tick();
                                          const zf::Label h5476 = it5475.label;
                                          const zf::S t5477 = it5475.target;
                                          const zf::Path hp5566 = zf::Path::one(h5476);
                                          const zf::Path p5567 = zf::Path::cat(p5565, hp5566);
                                          zf::S s5480;
                                          {
                                            zf::Acc acc5484(st);
                                            for (zf::Arcs it5481(st, t5477); it5481.next();) {
                                              rt.tick();
                                              const zf::Label h5482 = it5481.label;
                                              const zf::S t5483 = it5481.target;
                                              const zf::Path hp5568 = zf::Path::one(h5482);
                                              const zf::Path p5569 = zf::Path::cat(p5567, hp5568);
                                              zf::S s5486;
                                              {
                                                zf::Acc acc5490(st);
                                                for (zf::Arcs it5487(st, t5483); it5487.next();) {
                                                rt.tick();
                                                const zf::Label h5488 = it5487.label;
                                                const zf::S t5489 = it5487.target;
                                                const zf::Path hp5570 = zf::Path::one(h5488);
                                                const zf::Path p5571 = zf::Path::cat(p5569, hp5570);
                                                zf::S s5492;
                                                {
                                                zf::Acc acc5496(st);
                                                for (zf::Arcs it5493(st, t5489); it5493.next();) {
                                                rt.tick();
                                                const zf::Label h5494 = it5493.label;
                                                const zf::S t5495 = it5493.target;
                                                const zf::Path hp5572 = zf::Path::one(h5494);
                                                const zf::Path p5573 = zf::Path::cat(p5571, hp5572);
                                                const zf::Path p5574 = zf::Path::cat(p5558, p5573);
                                                zf::S s5498;
                                                {
                                                zf::Acc acc5502(st);
                                                for (zf::Arcs it5499(st, t5495); it5499.next();) {
                                                rt.tick();
                                                const zf::Label h5500 = it5499.label;
                                                const zf::S t5501 = it5499.target;
                                                const zf::Path hp5535 = zf::Path::one(h5500);
                                                zf::S s5504;
                                                {
                                                zf::Acc acc5508(st);
                                                for (zf::Arcs it5505(st, t5501); it5505.next();) {
                                                rt.tick();
                                                const zf::Label h5506 = it5505.label;
                                                const zf::S t5507 = it5505.target;
                                                const zf::Path hp5536 = zf::Path::one(h5506);
                                                const zf::Path p5537 = zf::Path::cat(hp5535, hp5536);
                                                zf::S s5510;
                                                {
                                                zf::Acc acc5514(st);
                                                for (zf::Arcs it5511(st, t5507); it5511.next();) {
                                                rt.tick();
                                                const zf::Label h5512 = it5511.label;
                                                const zf::S t5513 = it5511.target;
                                                const zf::Path hp5538 = zf::Path::one(h5512);
                                                const zf::Path p5539 = zf::Path::cat(p5537, hp5538);
                                                zf::S s5516;
                                                {
                                                zf::Acc acc5520(st);
                                                for (zf::Arcs it5517(st, t5513); it5517.next();) {
                                                rt.tick();
                                                const zf::Label h5518 = it5517.label;
                                                const zf::S t5519 = it5517.target;
                                                const zf::Path hp5540 = zf::Path::one(h5518);
                                                const zf::Path p5541 = zf::Path::cat(p5539, hp5540);
                                                zf::S s5522;
                                                {
                                                zf::Acc acc5526(st);
                                                for (zf::Arcs it5523(st, t5519); it5523.next();) {
                                                rt.tick();
                                                const zf::Label h5524 = it5523.label;
                                                const zf::S t5525 = it5523.target;
                                                const zf::Path hp5542 = zf::Path::one(h5524);
                                                const zf::Path p5543 = zf::Path::cat(p5541, hp5542);
                                                zf::S s5528;
                                                {
                                                zf::Acc acc5532(st);
                                                for (zf::Arcs it5529(st, t5525); it5529.next();) {
                                                rt.tick();
                                                const zf::Label h5530 = it5529.label;
                                                const zf::S t5531 = it5529.target;
                                                const zf::Path hp5544 = zf::Path::one(h5530);
                                                const zf::Path p5545 = zf::Path::cat(p5543, hp5544);
                                                const zf::S s5595 = f5576(rt, t5531, p5545, q5418, p5574);
                                                const zf::S r5533 = s5595;
                                                acc5532.add(r5533);
                                                }
                                                s5528 = acc5532.done();
                                                }
                                                const zf::S r5527 = s5528;
                                                acc5526.add(r5527);
                                                }
                                                s5522 = acc5526.done();
                                                }
                                                const zf::S r5521 = s5522;
                                                acc5520.add(r5521);
                                                }
                                                s5516 = acc5520.done();
                                                }
                                                const zf::S r5515 = s5516;
                                                acc5514.add(r5515);
                                                }
                                                s5510 = acc5514.done();
                                                }
                                                const zf::S r5509 = s5510;
                                                acc5508.add(r5509);
                                                }
                                                s5504 = acc5508.done();
                                                }
                                                const zf::S r5503 = s5504;
                                                acc5502.add(r5503);
                                                }
                                                s5498 = acc5502.done();
                                                }
                                                const zf::S r5497 = s5498;
                                                acc5496.add(r5497);
                                                }
                                                s5492 = acc5496.done();
                                                }
                                                const zf::S r5491 = s5492;
                                                acc5490.add(r5491);
                                                }
                                                s5486 = acc5490.done();
                                              }
                                              const zf::S r5485 = s5486;
                                              acc5484.add(r5485);
                                            }
                                            s5480 = acc5484.done();
                                          }
                                          const zf::S r5479 = s5480;
                                          acc5478.add(r5479);
                                        }
                                        s5474 = acc5478.done();
                                      }
                                      const zf::S r5473 = s5474;
                                      acc5472.add(r5473);
                                    }
                                    s5468 = acc5472.done();
                                  }
                                  const zf::S r5467 = s5468;
                                  acc5466.add(r5467);
                                }
                                s5462 = acc5466.done();
                              }
                              const zf::S r5461 = s5462;
                              acc5460.add(r5461);
                            }
                            s5456 = acc5460.done();
                          }
                          const zf::S r5455 = s5456;
                          acc5454.add(r5455);
                        }
                        s5450 = acc5454.done();
                      }
                      const zf::S r5449 = s5450;
                      acc5448.add(r5449);
                    }
                    s5444 = acc5448.done();
                  }
                  const zf::S r5443 = s5444;
                  acc5442.add(r5443);
                }
                s5438 = acc5442.done();
              }
              const zf::S r5437 = s5438;
              acc5436.add(r5437);
            }
            s5432 = acc5436.done();
          }
          const zf::S r5431 = s5432;
          acc5430.add(r5431);
        }
        s5426 = acc5430.done();
      }
      const zf::S r5425 = s5426;
      acc5424.add(r5425);
    }
    s5420 = acc5424.done();
  }
  return s5420;
}
static zf::S f5264(zf::Rt& rt, zf::S q5223, const zf::Path& q5262, zf::S q5263) {
  zf::Store& st = rt.st;
  zf::S s5265;
  {
    zf::Acc acc5269(st);
    for (zf::Arcs it5266(st, q5223); it5266.next();) {
      rt.tick();
      const zf::Label h5267 = it5266.label;
      const zf::S t5268 = it5266.target;
      const zf::Path hp5402 = zf::Path::one(h5267);
      zf::S s5271;
      {
        zf::Acc acc5275(st);
        for (zf::Arcs it5272(st, t5268); it5272.next();) {
          rt.tick();
          const zf::Label h5273 = it5272.label;
          const zf::S t5274 = it5272.target;
          const zf::Path hp5403 = zf::Path::one(h5273);
          const zf::Path p5404 = zf::Path::cat(hp5402, hp5403);
          zf::S s5277;
          {
            zf::Acc acc5281(st);
            for (zf::Arcs it5278(st, t5274); it5278.next();) {
              rt.tick();
              const zf::Label h5279 = it5278.label;
              const zf::S t5280 = it5278.target;
              const zf::Path hp5405 = zf::Path::one(h5279);
              const zf::Path p5406 = zf::Path::cat(p5404, hp5405);
              zf::S s5283;
              {
                zf::Acc acc5287(st);
                for (zf::Arcs it5284(st, t5280); it5284.next();) {
                  rt.tick();
                  const zf::Label h5285 = it5284.label;
                  const zf::S t5286 = it5284.target;
                  const zf::Path hp5407 = zf::Path::one(h5285);
                  const zf::Path p5408 = zf::Path::cat(p5406, hp5407);
                  zf::S s5289;
                  {
                    zf::Acc acc5293(st);
                    for (zf::Arcs it5290(st, t5286); it5290.next();) {
                      rt.tick();
                      const zf::Label h5291 = it5290.label;
                      const zf::S t5292 = it5290.target;
                      const zf::Path hp5409 = zf::Path::one(h5291);
                      const zf::Path p5410 = zf::Path::cat(p5408, hp5409);
                      zf::S s5295;
                      {
                        zf::Acc acc5299(st);
                        for (zf::Arcs it5296(st, t5292); it5296.next();) {
                          rt.tick();
                          const zf::Label h5297 = it5296.label;
                          const zf::S t5298 = it5296.target;
                          const zf::Path hp5411 = zf::Path::one(h5297);
                          const zf::Path p5412 = zf::Path::cat(p5410, hp5411);
                          zf::S s5301;
                          {
                            zf::Acc acc5305(st);
                            for (zf::Arcs it5302(st, t5298); it5302.next();) {
                              rt.tick();
                              const zf::Label h5303 = it5302.label;
                              const zf::S t5304 = it5302.target;
                              const zf::Path hp5413 = zf::Path::one(h5303);
                              const zf::Path p5414 = zf::Path::cat(p5412, hp5413);
                              zf::S s5307;
                              {
                                zf::Acc acc5311(st);
                                for (zf::Arcs it5308(st, t5304); it5308.next();) {
                                  rt.tick();
                                  const zf::Label h5309 = it5308.label;
                                  const zf::S t5310 = it5308.target;
                                  const zf::Path hp5415 = zf::Path::one(h5309);
                                  const zf::Path p5416 = zf::Path::cat(p5414, hp5415);
                                  const zf::Path p5417 = zf::Path::cat(q5262, p5416);
                                  zf::S s5313;
                                  {
                                    zf::Acc acc5317(st);
                                    for (zf::Arcs it5314(st, q5263); it5314.next();) {
                                      rt.tick();
                                      const zf::Label h5315 = it5314.label;
                                      const zf::S t5316 = it5314.target;
                                      const zf::Path hp5386 = zf::Path::one(h5315);
                                      zf::S s5319;
                                      {
                                        zf::Acc acc5323(st);
                                        for (zf::Arcs it5320(st, t5316); it5320.next();) {
                                          rt.tick();
                                          const zf::Label h5321 = it5320.label;
                                          const zf::S t5322 = it5320.target;
                                          const zf::Path hp5387 = zf::Path::one(h5321);
                                          const zf::Path p5388 = zf::Path::cat(hp5386, hp5387);
                                          zf::S s5325;
                                          {
                                            zf::Acc acc5329(st);
                                            for (zf::Arcs it5326(st, t5322); it5326.next();) {
                                              rt.tick();
                                              const zf::Label h5327 = it5326.label;
                                              const zf::S t5328 = it5326.target;
                                              const zf::Path hp5389 = zf::Path::one(h5327);
                                              const zf::Path p5390 = zf::Path::cat(p5388, hp5389);
                                              zf::S s5331;
                                              {
                                                zf::Acc acc5335(st);
                                                for (zf::Arcs it5332(st, t5328); it5332.next();) {
                                                rt.tick();
                                                const zf::Label h5333 = it5332.label;
                                                const zf::S t5334 = it5332.target;
                                                const zf::Path hp5391 = zf::Path::one(h5333);
                                                const zf::Path p5392 = zf::Path::cat(p5390, hp5391);
                                                zf::S s5337;
                                                {
                                                zf::Acc acc5341(st);
                                                for (zf::Arcs it5338(st, t5334); it5338.next();) {
                                                rt.tick();
                                                const zf::Label h5339 = it5338.label;
                                                const zf::S t5340 = it5338.target;
                                                const zf::Path hp5393 = zf::Path::one(h5339);
                                                const zf::Path p5394 = zf::Path::cat(p5392, hp5393);
                                                zf::S s5343;
                                                {
                                                zf::Acc acc5347(st);
                                                for (zf::Arcs it5344(st, t5340); it5344.next();) {
                                                rt.tick();
                                                const zf::Label h5345 = it5344.label;
                                                const zf::S t5346 = it5344.target;
                                                const zf::Path hp5395 = zf::Path::one(h5345);
                                                const zf::Path p5396 = zf::Path::cat(p5394, hp5395);
                                                zf::S s5349;
                                                {
                                                zf::Acc acc5353(st);
                                                for (zf::Arcs it5350(st, t5346); it5350.next();) {
                                                rt.tick();
                                                const zf::Label h5351 = it5350.label;
                                                const zf::S t5352 = it5350.target;
                                                const zf::Path hp5397 = zf::Path::one(h5351);
                                                const zf::Path p5398 = zf::Path::cat(p5396, hp5397);
                                                zf::S s5355;
                                                {
                                                zf::Acc acc5359(st);
                                                for (zf::Arcs it5356(st, t5352); it5356.next();) {
                                                rt.tick();
                                                const zf::Label h5357 = it5356.label;
                                                const zf::S t5358 = it5356.target;
                                                const zf::Path hp5399 = zf::Path::one(h5357);
                                                const zf::Path p5400 = zf::Path::cat(p5398, hp5399);
                                                zf::S s5361;
                                                {
                                                zf::Acc acc5365(st);
                                                for (zf::Arcs it5362(st, t5358); it5362.next();) {
                                                rt.tick();
                                                const zf::Label h5363 = it5362.label;
                                                const zf::S t5364 = it5362.target;
                                                const zf::Path hp5380 = zf::Path::one(h5363);
                                                zf::S s5367;
                                                {
                                                zf::Acc acc5371(st);
                                                for (zf::Arcs it5368(st, t5364); it5368.next();) {
                                                rt.tick();
                                                const zf::Label h5369 = it5368.label;
                                                const zf::S t5370 = it5368.target;
                                                const zf::Path hp5381 = zf::Path::one(h5369);
                                                const zf::Path p5382 = zf::Path::cat(hp5380, hp5381);
                                                zf::S s5373;
                                                {
                                                zf::Acc acc5377(st);
                                                for (zf::Arcs it5374(st, t5370); it5374.next();) {
                                                rt.tick();
                                                const zf::Label h5375 = it5374.label;
                                                const zf::S t5376 = it5374.target;
                                                const zf::Path hp5383 = zf::Path::one(h5375);
                                                const zf::Path p5384 = zf::Path::cat(p5382, hp5383);
                                                const zf::S s5596 = f5419(rt, t5376, p5384, p5400, p5417);
                                                const zf::S r5378 = s5596;
                                                acc5377.add(r5378);
                                                }
                                                s5373 = acc5377.done();
                                                }
                                                const zf::S r5372 = s5373;
                                                acc5371.add(r5372);
                                                }
                                                s5367 = acc5371.done();
                                                }
                                                const zf::S r5366 = s5367;
                                                acc5365.add(r5366);
                                                }
                                                s5361 = acc5365.done();
                                                }
                                                const zf::S r5360 = s5361;
                                                acc5359.add(r5360);
                                                }
                                                s5355 = acc5359.done();
                                                }
                                                const zf::S r5354 = s5355;
                                                acc5353.add(r5354);
                                                }
                                                s5349 = acc5353.done();
                                                }
                                                const zf::S r5348 = s5349;
                                                acc5347.add(r5348);
                                                }
                                                s5343 = acc5347.done();
                                                }
                                                const zf::S r5342 = s5343;
                                                acc5341.add(r5342);
                                                }
                                                s5337 = acc5341.done();
                                                }
                                                const zf::S r5336 = s5337;
                                                acc5335.add(r5336);
                                                }
                                                s5331 = acc5335.done();
                                              }
                                              const zf::S r5330 = s5331;
                                              acc5329.add(r5330);
                                            }
                                            s5325 = acc5329.done();
                                          }
                                          const zf::S r5324 = s5325;
                                          acc5323.add(r5324);
                                        }
                                        s5319 = acc5323.done();
                                      }
                                      const zf::S r5318 = s5319;
                                      acc5317.add(r5318);
                                    }
                                    s5313 = acc5317.done();
                                  }
                                  const zf::S r5312 = zf::mat(st, zf::cat(zf::base(s5313), t5310));
                                  acc5311.add(r5312);
                                }
                                s5307 = acc5311.done();
                              }
                              const zf::S r5306 = s5307;
                              acc5305.add(r5306);
                            }
                            s5301 = acc5305.done();
                          }
                          const zf::S r5300 = s5301;
                          acc5299.add(r5300);
                        }
                        s5295 = acc5299.done();
                      }
                      const zf::S r5294 = s5295;
                      acc5293.add(r5294);
                    }
                    s5289 = acc5293.done();
                  }
                  const zf::S r5288 = s5289;
                  acc5287.add(r5288);
                }
                s5283 = acc5287.done();
              }
              const zf::S r5282 = s5283;
              acc5281.add(r5282);
            }
            s5277 = acc5281.done();
          }
          const zf::S r5276 = s5277;
          acc5275.add(r5276);
        }
        s5271 = acc5275.done();
      }
      const zf::S r5270 = s5271;
      acc5269.add(r5270);
    }
    s5265 = acc5269.done();
  }
  return s5265;
}
static zf::S f5108(zf::Rt& rt, zf::S q5096, const zf::Path& q5106, zf::S q5107) {
  zf::Store& st = rt.st;
  zf::S s5109;
  {
    zf::Acc acc5113(st);
    for (zf::Arcs it5110(st, q5096); it5110.next();) {
      rt.tick();
      const zf::Label h5111 = it5110.label;
      const zf::S t5112 = it5110.target;
      const zf::Path hp5224 = zf::Path::one(h5111);
      const zf::Path p5225 = zf::Path::cat(q5106, hp5224);
      zf::S s5115;
      {
        zf::Acc acc5119(st);
        for (zf::Arcs it5116(st, t5112); it5116.next();) {
          rt.tick();
          const zf::Label h5117 = it5116.label;
          const zf::S t5118 = it5116.target;
          const zf::Path hp5226 = zf::Path::one(h5117);
          const zf::Path p5227 = zf::Path::cat(p5225, hp5226);
          zf::S s5121;
          {
            zf::Acc acc5125(st);
            for (zf::Arcs it5122(st, t5118); it5122.next();) {
              rt.tick();
              const zf::Label h5123 = it5122.label;
              const zf::S t5124 = it5122.target;
              const zf::Path hp5228 = zf::Path::one(h5123);
              const zf::Path p5229 = zf::Path::cat(p5227, hp5228);
              zf::S s5127;
              {
                zf::Acc acc5131(st);
                for (zf::Arcs it5128(st, t5124); it5128.next();) {
                  rt.tick();
                  const zf::Label h5129 = it5128.label;
                  const zf::S t5130 = it5128.target;
                  const zf::Path hp5230 = zf::Path::one(h5129);
                  zf::S s5133;
                  {
                    zf::Acc acc5137(st);
                    for (zf::Arcs it5134(st, t5130); it5134.next();) {
                      rt.tick();
                      const zf::Label h5135 = it5134.label;
                      const zf::S t5136 = it5134.target;
                      const zf::Path hp5231 = zf::Path::one(h5135);
                      const zf::Path p5232 = zf::Path::cat(hp5230, hp5231);
                      zf::S s5139;
                      {
                        zf::Acc acc5143(st);
                        for (zf::Arcs it5140(st, t5136); it5140.next();) {
                          rt.tick();
                          const zf::Label h5141 = it5140.label;
                          const zf::S t5142 = it5140.target;
                          const zf::Path hp5233 = zf::Path::one(h5141);
                          const zf::Path p5234 = zf::Path::cat(p5232, hp5233);
                          zf::S s5145;
                          {
                            zf::Acc acc5149(st);
                            for (zf::Arcs it5146(st, t5142); it5146.next();) {
                              rt.tick();
                              const zf::Label h5147 = it5146.label;
                              const zf::S t5148 = it5146.target;
                              const zf::Path hp5235 = zf::Path::one(h5147);
                              const zf::Path p5236 = zf::Path::cat(p5234, hp5235);
                              zf::S s5151;
                              {
                                zf::Acc acc5155(st);
                                for (zf::Arcs it5152(st, t5148); it5152.next();) {
                                  rt.tick();
                                  const zf::Label h5153 = it5152.label;
                                  const zf::S t5154 = it5152.target;
                                  const zf::Path hp5237 = zf::Path::one(h5153);
                                  const zf::Path p5238 = zf::Path::cat(p5236, hp5237);
                                  zf::S s5157;
                                  {
                                    zf::Acc acc5161(st);
                                    for (zf::Arcs it5158(st, t5154); it5158.next();) {
                                      rt.tick();
                                      const zf::Label h5159 = it5158.label;
                                      const zf::S t5160 = it5158.target;
                                      const zf::Path hp5239 = zf::Path::one(h5159);
                                      const zf::Path p5240 = zf::Path::cat(p5238, hp5239);
                                      zf::S s5163;
                                      {
                                        zf::Acc acc5167(st);
                                        for (zf::Arcs it5164(st, t5160); it5164.next();) {
                                          rt.tick();
                                          const zf::Label h5165 = it5164.label;
                                          const zf::S t5166 = it5164.target;
                                          const zf::Path hp5241 = zf::Path::one(h5165);
                                          const zf::Path p5242 = zf::Path::cat(p5240, hp5241);
                                          zf::S s5169;
                                          {
                                            zf::Acc acc5173(st);
                                            for (zf::Arcs it5170(st, t5166); it5170.next();) {
                                              rt.tick();
                                              const zf::Label h5171 = it5170.label;
                                              const zf::S t5172 = it5170.target;
                                              const zf::Path hp5243 = zf::Path::one(h5171);
                                              const zf::Path p5244 = zf::Path::cat(p5242, hp5243);
                                              const zf::Path p5245 = zf::Path::cat(p5229, p5244);
                                              zf::S s5175;
                                              {
                                                zf::Acc acc5179(st);
                                                for (zf::Arcs it5176(st, t5172); it5176.next();) {
                                                rt.tick();
                                                const zf::Label h5177 = it5176.label;
                                                const zf::S t5178 = it5176.target;
                                                const zf::Path hp5246 = zf::Path::one(h5177);
                                                zf::S s5181;
                                                {
                                                zf::Acc acc5185(st);
                                                for (zf::Arcs it5182(st, t5178); it5182.next();) {
                                                rt.tick();
                                                const zf::Label h5183 = it5182.label;
                                                const zf::S t5184 = it5182.target;
                                                const zf::Path hp5247 = zf::Path::one(h5183);
                                                const zf::Path p5248 = zf::Path::cat(hp5246, hp5247);
                                                zf::S s5187;
                                                {
                                                zf::Acc acc5191(st);
                                                for (zf::Arcs it5188(st, t5184); it5188.next();) {
                                                rt.tick();
                                                const zf::Label h5189 = it5188.label;
                                                const zf::S t5190 = it5188.target;
                                                const zf::Path hp5249 = zf::Path::one(h5189);
                                                const zf::Path p5250 = zf::Path::cat(p5248, hp5249);
                                                zf::S s5193;
                                                {
                                                zf::Acc acc5197(st);
                                                for (zf::Arcs it5194(st, t5190); it5194.next();) {
                                                rt.tick();
                                                const zf::Label h5195 = it5194.label;
                                                const zf::S t5196 = it5194.target;
                                                const zf::Path hp5251 = zf::Path::one(h5195);
                                                const zf::Path p5252 = zf::Path::cat(p5250, hp5251);
                                                zf::S s5199;
                                                {
                                                zf::Acc acc5203(st);
                                                for (zf::Arcs it5200(st, t5196); it5200.next();) {
                                                rt.tick();
                                                const zf::Label h5201 = it5200.label;
                                                const zf::S t5202 = it5200.target;
                                                const zf::Path hp5253 = zf::Path::one(h5201);
                                                const zf::Path p5254 = zf::Path::cat(p5252, hp5253);
                                                zf::S s5205;
                                                {
                                                zf::Acc acc5209(st);
                                                for (zf::Arcs it5206(st, t5202); it5206.next();) {
                                                rt.tick();
                                                const zf::Label h5207 = it5206.label;
                                                const zf::S t5208 = it5206.target;
                                                const zf::Path hp5255 = zf::Path::one(h5207);
                                                const zf::Path p5256 = zf::Path::cat(p5254, hp5255);
                                                zf::S s5211;
                                                {
                                                zf::Acc acc5215(st);
                                                for (zf::Arcs it5212(st, t5208); it5212.next();) {
                                                rt.tick();
                                                const zf::Label h5213 = it5212.label;
                                                const zf::S t5214 = it5212.target;
                                                const zf::Path hp5257 = zf::Path::one(h5213);
                                                const zf::Path p5258 = zf::Path::cat(p5256, hp5257);
                                                zf::S s5217;
                                                {
                                                zf::Acc acc5221(st);
                                                for (zf::Arcs it5218(st, t5214); it5218.next();) {
                                                rt.tick();
                                                const zf::Label h5219 = it5218.label;
                                                const zf::S t5220 = it5218.target;
                                                const zf::Path hp5259 = zf::Path::one(h5219);
                                                const zf::Path p5260 = zf::Path::cat(p5258, hp5259);
                                                const zf::Path p5261 = zf::Path::cat(p5245, p5260);
                                                const zf::S s5597 = f5264(rt, t5220, p5261, q5107);
                                                const zf::S r5222 = s5597;
                                                acc5221.add(r5222);
                                                }
                                                s5217 = acc5221.done();
                                                }
                                                const zf::S r5216 = s5217;
                                                acc5215.add(r5216);
                                                }
                                                s5211 = acc5215.done();
                                                }
                                                const zf::S r5210 = s5211;
                                                acc5209.add(r5210);
                                                }
                                                s5205 = acc5209.done();
                                                }
                                                const zf::S r5204 = s5205;
                                                acc5203.add(r5204);
                                                }
                                                s5199 = acc5203.done();
                                                }
                                                const zf::S r5198 = s5199;
                                                acc5197.add(r5198);
                                                }
                                                s5193 = acc5197.done();
                                                }
                                                const zf::S r5192 = s5193;
                                                acc5191.add(r5192);
                                                }
                                                s5187 = acc5191.done();
                                                }
                                                const zf::S r5186 = s5187;
                                                acc5185.add(r5186);
                                                }
                                                s5181 = acc5185.done();
                                                }
                                                const zf::S r5180 = s5181;
                                                acc5179.add(r5180);
                                                }
                                                s5175 = acc5179.done();
                                              }
                                              const zf::S r5174 = s5175;
                                              acc5173.add(r5174);
                                            }
                                            s5169 = acc5173.done();
                                          }
                                          const zf::S r5168 = s5169;
                                          acc5167.add(r5168);
                                        }
                                        s5163 = acc5167.done();
                                      }
                                      const zf::S r5162 = s5163;
                                      acc5161.add(r5162);
                                    }
                                    s5157 = acc5161.done();
                                  }
                                  const zf::S r5156 = s5157;
                                  acc5155.add(r5156);
                                }
                                s5151 = acc5155.done();
                              }
                              const zf::S r5150 = s5151;
                              acc5149.add(r5150);
                            }
                            s5145 = acc5149.done();
                          }
                          const zf::S r5144 = s5145;
                          acc5143.add(r5144);
                        }
                        s5139 = acc5143.done();
                      }
                      const zf::S r5138 = s5139;
                      acc5137.add(r5138);
                    }
                    s5133 = acc5137.done();
                  }
                  const zf::S r5132 = s5133;
                  acc5131.add(r5132);
                }
                s5127 = acc5131.done();
              }
              const zf::S r5126 = s5127;
              acc5125.add(r5126);
            }
            s5121 = acc5125.done();
          }
          const zf::S r5120 = s5121;
          acc5119.add(r5120);
        }
        s5115 = acc5119.done();
      }
      const zf::S r5114 = s5115;
      acc5113.add(r5114);
    }
    s5109 = acc5113.done();
  }
  return s5109;
}
static zf::S f6128(zf::Rt& rt, zf::S q6083, const zf::Path& q6095, const zf::Path& q6123, zf::S q6124, zf::S q6125, zf::S q6126, zf::S q6127) {
  zf::Store& st = rt.st;
  zf::S s6129;
  {
    zf::Acc acc6133(st);
    for (zf::Arcs it6130(st, q6083); it6130.next();) {
      rt.tick();
      const zf::Label h6131 = it6130.label;
      const zf::S t6132 = it6130.target;
      const zf::Path hp6141 = zf::Path::one(h6131);
      const zf::Path p6142 = zf::Path::cat(q6095, hp6141);
      zf::S s6135;
      {
        zf::Acc acc6139(st);
        for (zf::Arcs it6136(st, t6132); it6136.next();) {
          rt.tick();
          const zf::Label h6137 = it6136.label;
          const zf::S t6138 = it6136.target;
          const zf::Path hp6143 = zf::Path::one(h6137);
          const zf::Path p6144 = zf::Path::cat(p6142, hp6143);
          const zf::Path p6145 = zf::Path::cat(q6123, p6144);
          const zf::S s6146 = zf::mat(st, zf::single(st, p6145));
          const zf::S r6140 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s6146), zf::base(L1)), q6124)), zf::mat(st, zf::cat(zf::inter(zf::base(s6146), zf::base(L2)), q6125)), zf::mat(st, zf::cat(zf::inter(zf::base(s6146), zf::base(L3)), q6126)), zf::mat(st, zf::cat(zf::inter(zf::base(s6146), zf::base(L4)), q6127))}));
          acc6139.add(r6140);
        }
        s6135 = acc6139.done();
      }
      const zf::S r6134 = s6135;
      acc6133.add(r6134);
    }
    s6129 = acc6133.done();
  }
  return s6129;
}
static zf::S f5968(zf::Rt& rt, zf::S q5932, const zf::Path& q5938, const zf::Path& q5954, zf::S q5959, zf::S q5962, zf::S q5965, zf::S q5967) {
  zf::Store& st = rt.st;
  zf::S s5969;
  {
    zf::Acc acc5973(st);
    for (zf::Arcs it5970(st, q5932); it5970.next();) {
      rt.tick();
      const zf::Label h5971 = it5970.label;
      const zf::S t5972 = it5970.target;
      const zf::Path hp6096 = zf::Path::one(h5971);
      const zf::Path p6097 = zf::Path::cat(q5938, hp6096);
      zf::S s5975;
      {
        zf::Acc acc5979(st);
        for (zf::Arcs it5976(st, t5972); it5976.next();) {
          rt.tick();
          const zf::Label h5977 = it5976.label;
          const zf::S t5978 = it5976.target;
          const zf::Path hp6098 = zf::Path::one(h5977);
          const zf::Path p6099 = zf::Path::cat(p6097, hp6098);
          zf::S s5981;
          {
            zf::Acc acc5985(st);
            for (zf::Arcs it5982(st, t5978); it5982.next();) {
              rt.tick();
              const zf::Label h5983 = it5982.label;
              const zf::S t5984 = it5982.target;
              const zf::Path hp6100 = zf::Path::one(h5983);
              const zf::Path p6101 = zf::Path::cat(p6099, hp6100);
              zf::S s5987;
              {
                zf::Acc acc5991(st);
                for (zf::Arcs it5988(st, t5984); it5988.next();) {
                  rt.tick();
                  const zf::Label h5989 = it5988.label;
                  const zf::S t5990 = it5988.target;
                  const zf::Path hp6102 = zf::Path::one(h5989);
                  const zf::Path p6103 = zf::Path::cat(p6101, hp6102);
                  zf::S s5993;
                  {
                    zf::Acc acc5997(st);
                    for (zf::Arcs it5994(st, t5990); it5994.next();) {
                      rt.tick();
                      const zf::Label h5995 = it5994.label;
                      const zf::S t5996 = it5994.target;
                      const zf::Path hp6104 = zf::Path::one(h5995);
                      const zf::Path p6105 = zf::Path::cat(p6103, hp6104);
                      const zf::Path p6106 = zf::Path::cat(q5954, p6105);
                      zf::S s5999;
                      {
                        zf::Acc acc6003(st);
                        for (zf::Arcs it6000(st, t5996); it6000.next();) {
                          rt.tick();
                          const zf::Label h6001 = it6000.label;
                          const zf::S t6002 = it6000.target;
                          const zf::Path hp6107 = zf::Path::one(h6001);
                          zf::S s6005;
                          {
                            zf::Acc acc6009(st);
                            for (zf::Arcs it6006(st, t6002); it6006.next();) {
                              rt.tick();
                              const zf::Label h6007 = it6006.label;
                              const zf::S t6008 = it6006.target;
                              const zf::Path hp6108 = zf::Path::one(h6007);
                              const zf::Path p6109 = zf::Path::cat(hp6107, hp6108);
                              zf::S s6011;
                              {
                                zf::Acc acc6015(st);
                                for (zf::Arcs it6012(st, t6008); it6012.next();) {
                                  rt.tick();
                                  const zf::Label h6013 = it6012.label;
                                  const zf::S t6014 = it6012.target;
                                  const zf::Path hp6110 = zf::Path::one(h6013);
                                  const zf::Path p6111 = zf::Path::cat(p6109, hp6110);
                                  zf::S s6017;
                                  {
                                    zf::Acc acc6021(st);
                                    for (zf::Arcs it6018(st, t6014); it6018.next();) {
                                      rt.tick();
                                      const zf::Label h6019 = it6018.label;
                                      const zf::S t6020 = it6018.target;
                                      const zf::Path hp6112 = zf::Path::one(h6019);
                                      const zf::Path p6113 = zf::Path::cat(p6111, hp6112);
                                      zf::S s6023;
                                      {
                                        zf::Acc acc6027(st);
                                        for (zf::Arcs it6024(st, t6020); it6024.next();) {
                                          rt.tick();
                                          const zf::Label h6025 = it6024.label;
                                          const zf::S t6026 = it6024.target;
                                          const zf::Path hp6114 = zf::Path::one(h6025);
                                          const zf::Path p6115 = zf::Path::cat(p6113, hp6114);
                                          zf::S s6029;
                                          {
                                            zf::Acc acc6033(st);
                                            for (zf::Arcs it6030(st, t6026); it6030.next();) {
                                              rt.tick();
                                              const zf::Label h6031 = it6030.label;
                                              const zf::S t6032 = it6030.target;
                                              const zf::Path hp6116 = zf::Path::one(h6031);
                                              const zf::Path p6117 = zf::Path::cat(p6115, hp6116);
                                              zf::S s6035;
                                              {
                                                zf::Acc acc6039(st);
                                                for (zf::Arcs it6036(st, t6032); it6036.next();) {
                                                rt.tick();
                                                const zf::Label h6037 = it6036.label;
                                                const zf::S t6038 = it6036.target;
                                                const zf::Path hp6118 = zf::Path::one(h6037);
                                                const zf::Path p6119 = zf::Path::cat(p6117, hp6118);
                                                zf::S s6041;
                                                {
                                                zf::Acc acc6045(st);
                                                for (zf::Arcs it6042(st, t6038); it6042.next();) {
                                                rt.tick();
                                                const zf::Label h6043 = it6042.label;
                                                const zf::S t6044 = it6042.target;
                                                const zf::Path hp6120 = zf::Path::one(h6043);
                                                const zf::Path p6121 = zf::Path::cat(p6119, hp6120);
                                                const zf::Path p6122 = zf::Path::cat(p6106, p6121);
                                                zf::S s6047;
                                                {
                                                zf::Acc acc6051(st);
                                                for (zf::Arcs it6048(st, t6044); it6048.next();) {
                                                rt.tick();
                                                const zf::Label h6049 = it6048.label;
                                                const zf::S t6050 = it6048.target;
                                                const zf::Path hp6084 = zf::Path::one(h6049);
                                                zf::S s6053;
                                                {
                                                zf::Acc acc6057(st);
                                                for (zf::Arcs it6054(st, t6050); it6054.next();) {
                                                rt.tick();
                                                const zf::Label h6055 = it6054.label;
                                                const zf::S t6056 = it6054.target;
                                                const zf::Path hp6085 = zf::Path::one(h6055);
                                                const zf::Path p6086 = zf::Path::cat(hp6084, hp6085);
                                                zf::S s6059;
                                                {
                                                zf::Acc acc6063(st);
                                                for (zf::Arcs it6060(st, t6056); it6060.next();) {
                                                rt.tick();
                                                const zf::Label h6061 = it6060.label;
                                                const zf::S t6062 = it6060.target;
                                                const zf::Path hp6087 = zf::Path::one(h6061);
                                                const zf::Path p6088 = zf::Path::cat(p6086, hp6087);
                                                zf::S s6065;
                                                {
                                                zf::Acc acc6069(st);
                                                for (zf::Arcs it6066(st, t6062); it6066.next();) {
                                                rt.tick();
                                                const zf::Label h6067 = it6066.label;
                                                const zf::S t6068 = it6066.target;
                                                const zf::Path hp6089 = zf::Path::one(h6067);
                                                const zf::Path p6090 = zf::Path::cat(p6088, hp6089);
                                                zf::S s6071;
                                                {
                                                zf::Acc acc6075(st);
                                                for (zf::Arcs it6072(st, t6068); it6072.next();) {
                                                rt.tick();
                                                const zf::Label h6073 = it6072.label;
                                                const zf::S t6074 = it6072.target;
                                                const zf::Path hp6091 = zf::Path::one(h6073);
                                                const zf::Path p6092 = zf::Path::cat(p6090, hp6091);
                                                zf::S s6077;
                                                {
                                                zf::Acc acc6081(st);
                                                for (zf::Arcs it6078(st, t6074); it6078.next();) {
                                                rt.tick();
                                                const zf::Label h6079 = it6078.label;
                                                const zf::S t6080 = it6078.target;
                                                const zf::Path hp6093 = zf::Path::one(h6079);
                                                const zf::Path p6094 = zf::Path::cat(p6092, hp6093);
                                                const zf::S s6147 = f6128(rt, t6080, p6094, p6122, q5959, q5962, q5965, q5967);
                                                const zf::S r6082 = s6147;
                                                acc6081.add(r6082);
                                                }
                                                s6077 = acc6081.done();
                                                }
                                                const zf::S r6076 = s6077;
                                                acc6075.add(r6076);
                                                }
                                                s6071 = acc6075.done();
                                                }
                                                const zf::S r6070 = s6071;
                                                acc6069.add(r6070);
                                                }
                                                s6065 = acc6069.done();
                                                }
                                                const zf::S r6064 = s6065;
                                                acc6063.add(r6064);
                                                }
                                                s6059 = acc6063.done();
                                                }
                                                const zf::S r6058 = s6059;
                                                acc6057.add(r6058);
                                                }
                                                s6053 = acc6057.done();
                                                }
                                                const zf::S r6052 = s6053;
                                                acc6051.add(r6052);
                                                }
                                                s6047 = acc6051.done();
                                                }
                                                const zf::S r6046 = s6047;
                                                acc6045.add(r6046);
                                                }
                                                s6041 = acc6045.done();
                                                }
                                                const zf::S r6040 = s6041;
                                                acc6039.add(r6040);
                                                }
                                                s6035 = acc6039.done();
                                              }
                                              const zf::S r6034 = s6035;
                                              acc6033.add(r6034);
                                            }
                                            s6029 = acc6033.done();
                                          }
                                          const zf::S r6028 = s6029;
                                          acc6027.add(r6028);
                                        }
                                        s6023 = acc6027.done();
                                      }
                                      const zf::S r6022 = s6023;
                                      acc6021.add(r6022);
                                    }
                                    s6017 = acc6021.done();
                                  }
                                  const zf::S r6016 = s6017;
                                  acc6015.add(r6016);
                                }
                                s6011 = acc6015.done();
                              }
                              const zf::S r6010 = s6011;
                              acc6009.add(r6010);
                            }
                            s6005 = acc6009.done();
                          }
                          const zf::S r6004 = s6005;
                          acc6003.add(r6004);
                        }
                        s5999 = acc6003.done();
                      }
                      const zf::S r5998 = s5999;
                      acc5997.add(r5998);
                    }
                    s5993 = acc5997.done();
                  }
                  const zf::S r5992 = s5993;
                  acc5991.add(r5992);
                }
                s5987 = acc5991.done();
              }
              const zf::S r5986 = s5987;
              acc5985.add(r5986);
            }
            s5981 = acc5985.done();
          }
          const zf::S r5980 = s5981;
          acc5979.add(r5980);
        }
        s5975 = acc5979.done();
      }
      const zf::S r5974 = s5975;
      acc5973.add(r5974);
    }
    s5969 = acc5973.done();
  }
  return s5969;
}
static zf::S f5798(zf::Rt& rt, zf::S q5756, const zf::Path& q5795, const zf::Path& q5796, zf::S q5797) {
  zf::Store& st = rt.st;
  zf::S s5799;
  {
    zf::Acc acc5803(st);
    for (zf::Arcs it5800(st, q5756); it5800.next();) {
      rt.tick();
      const zf::Label h5801 = it5800.label;
      const zf::S t5802 = it5800.target;
      const zf::Path hp5848 = zf::Path::one(h5801);
      zf::S s5805;
      {
        zf::Acc acc5809(st);
        for (zf::Arcs it5806(st, t5802); it5806.next();) {
          rt.tick();
          const zf::Label h5807 = it5806.label;
          const zf::S t5808 = it5806.target;
          const zf::Path hp5849 = zf::Path::one(h5807);
          const zf::Path p5850 = zf::Path::cat(hp5848, hp5849);
          zf::S s5811;
          {
            zf::Acc acc5815(st);
            for (zf::Arcs it5812(st, t5808); it5812.next();) {
              rt.tick();
              const zf::Label h5813 = it5812.label;
              const zf::S t5814 = it5812.target;
              const zf::Path hp5851 = zf::Path::one(h5813);
              const zf::Path p5852 = zf::Path::cat(p5850, hp5851);
              zf::S s5817;
              {
                zf::Acc acc5821(st);
                for (zf::Arcs it5818(st, t5814); it5818.next();) {
                  rt.tick();
                  const zf::Label h5819 = it5818.label;
                  const zf::S t5820 = it5818.target;
                  const zf::Path hp5853 = zf::Path::one(h5819);
                  const zf::Path p5854 = zf::Path::cat(p5852, hp5853);
                  zf::S s5823;
                  {
                    zf::Acc acc5827(st);
                    for (zf::Arcs it5824(st, t5820); it5824.next();) {
                      rt.tick();
                      const zf::Label h5825 = it5824.label;
                      const zf::S t5826 = it5824.target;
                      const zf::Path hp5855 = zf::Path::one(h5825);
                      const zf::Path p5856 = zf::Path::cat(p5854, hp5855);
                      zf::S s5829;
                      {
                        zf::Acc acc5833(st);
                        for (zf::Arcs it5830(st, t5826); it5830.next();) {
                          rt.tick();
                          const zf::Label h5831 = it5830.label;
                          const zf::S t5832 = it5830.target;
                          const zf::Path hp5857 = zf::Path::one(h5831);
                          const zf::Path p5858 = zf::Path::cat(p5856, hp5857);
                          zf::S s5835;
                          {
                            zf::Acc acc5839(st);
                            for (zf::Arcs it5836(st, t5832); it5836.next();) {
                              rt.tick();
                              const zf::Label h5837 = it5836.label;
                              const zf::S t5838 = it5836.target;
                              const zf::Path hp5859 = zf::Path::one(h5837);
                              const zf::Path p5860 = zf::Path::cat(p5858, hp5859);
                              zf::S s5841;
                              {
                                zf::Acc acc5845(st);
                                for (zf::Arcs it5842(st, t5838); it5842.next();) {
                                  rt.tick();
                                  const zf::Label h5843 = it5842.label;
                                  const zf::S t5844 = it5842.target;
                                  const zf::Path hp5861 = zf::Path::one(h5843);
                                  const zf::Path p5862 = zf::Path::cat(p5860, hp5861);
                                  const zf::Path p5863 = zf::Path::cat(q5795, p5862);
                                  const zf::Path p5864 = zf::Path::cat(q5796, p5863);
                                  const zf::Path p5865 = zf::Path::cat(p5864, q5796);
                                  const zf::S s5866 = st.unwrap(q5797, p5865);
                                  const zf::S s5955 = st.unwrap(t5844, K0);
                                  const zf::S s5956 = st.unwrap(t5844, K2);
                                  const zf::S s5957 = st.unwrap(t5844, K1);
                                  const zf::S s5958 = zf::mat(st, zf::cat(zf::cat(zf::base(s5955), s5956), s5957));
                                  const zf::S s5960 = st.unwrap(t5844, K3);
                                  const zf::S s5961 = zf::mat(st, zf::cat(zf::cat(zf::base(s5960), s5956), s5957));
                                  const zf::S s5963 = zf::mat(st, zf::cat(zf::base(s5960), s5955));
                                  const zf::S s5964 = zf::mat(st, zf::cat(zf::base(s5963), s5957));
                                  const zf::S s5966 = zf::mat(st, zf::cat(zf::base(s5963), s5956));
                                  zf::S s5847;
                                  {
                                    zf::Acc acc5870(st);
                                    for (zf::Arcs it5867(st, s5866); it5867.next();) {
                                      rt.tick();
                                      const zf::Label h5868 = it5867.label;
                                      const zf::S t5869 = it5867.target;
                                      const zf::Path hp5939 = zf::Path::one(h5868);
                                      zf::S s5872;
                                      {
                                        zf::Acc acc5876(st);
                                        for (zf::Arcs it5873(st, t5869); it5873.next();) {
                                          rt.tick();
                                          const zf::Label h5874 = it5873.label;
                                          const zf::S t5875 = it5873.target;
                                          const zf::Path hp5940 = zf::Path::one(h5874);
                                          const zf::Path p5941 = zf::Path::cat(hp5939, hp5940);
                                          zf::S s5878;
                                          {
                                            zf::Acc acc5882(st);
                                            for (zf::Arcs it5879(st, t5875); it5879.next();) {
                                              rt.tick();
                                              const zf::Label h5880 = it5879.label;
                                              const zf::S t5881 = it5879.target;
                                              const zf::Path hp5942 = zf::Path::one(h5880);
                                              const zf::Path p5943 = zf::Path::cat(p5941, hp5942);
                                              zf::S s5884;
                                              {
                                                zf::Acc acc5888(st);
                                                for (zf::Arcs it5885(st, t5881); it5885.next();) {
                                                rt.tick();
                                                const zf::Label h5886 = it5885.label;
                                                const zf::S t5887 = it5885.target;
                                                const zf::Path hp5944 = zf::Path::one(h5886);
                                                const zf::Path p5945 = zf::Path::cat(p5943, hp5944);
                                                zf::S s5890;
                                                {
                                                zf::Acc acc5894(st);
                                                for (zf::Arcs it5891(st, t5887); it5891.next();) {
                                                rt.tick();
                                                const zf::Label h5892 = it5891.label;
                                                const zf::S t5893 = it5891.target;
                                                const zf::Path hp5946 = zf::Path::one(h5892);
                                                const zf::Path p5947 = zf::Path::cat(p5945, hp5946);
                                                zf::S s5896;
                                                {
                                                zf::Acc acc5900(st);
                                                for (zf::Arcs it5897(st, t5893); it5897.next();) {
                                                rt.tick();
                                                const zf::Label h5898 = it5897.label;
                                                const zf::S t5899 = it5897.target;
                                                const zf::Path hp5948 = zf::Path::one(h5898);
                                                const zf::Path p5949 = zf::Path::cat(p5947, hp5948);
                                                zf::S s5902;
                                                {
                                                zf::Acc acc5906(st);
                                                for (zf::Arcs it5903(st, t5899); it5903.next();) {
                                                rt.tick();
                                                const zf::Label h5904 = it5903.label;
                                                const zf::S t5905 = it5903.target;
                                                const zf::Path hp5950 = zf::Path::one(h5904);
                                                const zf::Path p5951 = zf::Path::cat(p5949, hp5950);
                                                zf::S s5908;
                                                {
                                                zf::Acc acc5912(st);
                                                for (zf::Arcs it5909(st, t5905); it5909.next();) {
                                                rt.tick();
                                                const zf::Label h5910 = it5909.label;
                                                const zf::S t5911 = it5909.target;
                                                const zf::Path hp5952 = zf::Path::one(h5910);
                                                const zf::Path p5953 = zf::Path::cat(p5951, hp5952);
                                                zf::S s5914;
                                                {
                                                zf::Acc acc5918(st);
                                                for (zf::Arcs it5915(st, t5911); it5915.next();) {
                                                rt.tick();
                                                const zf::Label h5916 = it5915.label;
                                                const zf::S t5917 = it5915.target;
                                                const zf::Path hp5933 = zf::Path::one(h5916);
                                                zf::S s5920;
                                                {
                                                zf::Acc acc5924(st);
                                                for (zf::Arcs it5921(st, t5917); it5921.next();) {
                                                rt.tick();
                                                const zf::Label h5922 = it5921.label;
                                                const zf::S t5923 = it5921.target;
                                                const zf::Path hp5934 = zf::Path::one(h5922);
                                                const zf::Path p5935 = zf::Path::cat(hp5933, hp5934);
                                                zf::S s5926;
                                                {
                                                zf::Acc acc5930(st);
                                                for (zf::Arcs it5927(st, t5923); it5927.next();) {
                                                rt.tick();
                                                const zf::Label h5928 = it5927.label;
                                                const zf::S t5929 = it5927.target;
                                                const zf::Path hp5936 = zf::Path::one(h5928);
                                                const zf::Path p5937 = zf::Path::cat(p5935, hp5936);
                                                const zf::S s6148 = f5968(rt, t5929, p5937, p5953, s5958, s5961, s5964, s5966);
                                                const zf::S r5931 = s6148;
                                                acc5930.add(r5931);
                                                }
                                                s5926 = acc5930.done();
                                                }
                                                const zf::S r5925 = s5926;
                                                acc5924.add(r5925);
                                                }
                                                s5920 = acc5924.done();
                                                }
                                                const zf::S r5919 = s5920;
                                                acc5918.add(r5919);
                                                }
                                                s5914 = acc5918.done();
                                                }
                                                const zf::S r5913 = s5914;
                                                acc5912.add(r5913);
                                                }
                                                s5908 = acc5912.done();
                                                }
                                                const zf::S r5907 = s5908;
                                                acc5906.add(r5907);
                                                }
                                                s5902 = acc5906.done();
                                                }
                                                const zf::S r5901 = s5902;
                                                acc5900.add(r5901);
                                                }
                                                s5896 = acc5900.done();
                                                }
                                                const zf::S r5895 = s5896;
                                                acc5894.add(r5895);
                                                }
                                                s5890 = acc5894.done();
                                                }
                                                const zf::S r5889 = s5890;
                                                acc5888.add(r5889);
                                                }
                                                s5884 = acc5888.done();
                                              }
                                              const zf::S r5883 = s5884;
                                              acc5882.add(r5883);
                                            }
                                            s5878 = acc5882.done();
                                          }
                                          const zf::S r5877 = s5878;
                                          acc5876.add(r5877);
                                        }
                                        s5872 = acc5876.done();
                                      }
                                      const zf::S r5871 = s5872;
                                      acc5870.add(r5871);
                                    }
                                    s5847 = acc5870.done();
                                  }
                                  const zf::S r5846 = s5847;
                                  acc5845.add(r5846);
                                }
                                s5841 = acc5845.done();
                              }
                              const zf::S r5840 = s5841;
                              acc5839.add(r5840);
                            }
                            s5835 = acc5839.done();
                          }
                          const zf::S r5834 = s5835;
                          acc5833.add(r5834);
                        }
                        s5829 = acc5833.done();
                      }
                      const zf::S r5828 = s5829;
                      acc5827.add(r5828);
                    }
                    s5823 = acc5827.done();
                  }
                  const zf::S r5822 = s5823;
                  acc5821.add(r5822);
                }
                s5817 = acc5821.done();
              }
              const zf::S r5816 = s5817;
              acc5815.add(r5816);
            }
            s5811 = acc5815.done();
          }
          const zf::S r5810 = s5811;
          acc5809.add(r5810);
        }
        s5805 = acc5809.done();
      }
      const zf::S r5804 = s5805;
      acc5803.add(r5804);
    }
    s5799 = acc5803.done();
  }
  return s5799;
}
static zf::S f5641(zf::Rt& rt, zf::S q5628, const zf::Path& q5638, const zf::Path& q5639, zf::S q5640) {
  zf::Store& st = rt.st;
  zf::S s5642;
  {
    zf::Acc acc5646(st);
    for (zf::Arcs it5643(st, q5628); it5643.next();) {
      rt.tick();
      const zf::Label h5644 = it5643.label;
      const zf::S t5645 = it5643.target;
      const zf::Path hp5757 = zf::Path::one(h5644);
      const zf::Path p5758 = zf::Path::cat(q5638, hp5757);
      zf::S s5648;
      {
        zf::Acc acc5652(st);
        for (zf::Arcs it5649(st, t5645); it5649.next();) {
          rt.tick();
          const zf::Label h5650 = it5649.label;
          const zf::S t5651 = it5649.target;
          const zf::Path hp5759 = zf::Path::one(h5650);
          const zf::Path p5760 = zf::Path::cat(p5758, hp5759);
          zf::S s5654;
          {
            zf::Acc acc5658(st);
            for (zf::Arcs it5655(st, t5651); it5655.next();) {
              rt.tick();
              const zf::Label h5656 = it5655.label;
              const zf::S t5657 = it5655.target;
              const zf::Path hp5761 = zf::Path::one(h5656);
              const zf::Path p5762 = zf::Path::cat(p5760, hp5761);
              zf::S s5660;
              {
                zf::Acc acc5664(st);
                for (zf::Arcs it5661(st, t5657); it5661.next();) {
                  rt.tick();
                  const zf::Label h5662 = it5661.label;
                  const zf::S t5663 = it5661.target;
                  const zf::Path hp5763 = zf::Path::one(h5662);
                  zf::S s5666;
                  {
                    zf::Acc acc5670(st);
                    for (zf::Arcs it5667(st, t5663); it5667.next();) {
                      rt.tick();
                      const zf::Label h5668 = it5667.label;
                      const zf::S t5669 = it5667.target;
                      const zf::Path hp5764 = zf::Path::one(h5668);
                      const zf::Path p5765 = zf::Path::cat(hp5763, hp5764);
                      zf::S s5672;
                      {
                        zf::Acc acc5676(st);
                        for (zf::Arcs it5673(st, t5669); it5673.next();) {
                          rt.tick();
                          const zf::Label h5674 = it5673.label;
                          const zf::S t5675 = it5673.target;
                          const zf::Path hp5766 = zf::Path::one(h5674);
                          const zf::Path p5767 = zf::Path::cat(p5765, hp5766);
                          zf::S s5678;
                          {
                            zf::Acc acc5682(st);
                            for (zf::Arcs it5679(st, t5675); it5679.next();) {
                              rt.tick();
                              const zf::Label h5680 = it5679.label;
                              const zf::S t5681 = it5679.target;
                              const zf::Path hp5768 = zf::Path::one(h5680);
                              const zf::Path p5769 = zf::Path::cat(p5767, hp5768);
                              zf::S s5684;
                              {
                                zf::Acc acc5688(st);
                                for (zf::Arcs it5685(st, t5681); it5685.next();) {
                                  rt.tick();
                                  const zf::Label h5686 = it5685.label;
                                  const zf::S t5687 = it5685.target;
                                  const zf::Path hp5770 = zf::Path::one(h5686);
                                  const zf::Path p5771 = zf::Path::cat(p5769, hp5770);
                                  zf::S s5690;
                                  {
                                    zf::Acc acc5694(st);
                                    for (zf::Arcs it5691(st, t5687); it5691.next();) {
                                      rt.tick();
                                      const zf::Label h5692 = it5691.label;
                                      const zf::S t5693 = it5691.target;
                                      const zf::Path hp5772 = zf::Path::one(h5692);
                                      const zf::Path p5773 = zf::Path::cat(p5771, hp5772);
                                      zf::S s5696;
                                      {
                                        zf::Acc acc5700(st);
                                        for (zf::Arcs it5697(st, t5693); it5697.next();) {
                                          rt.tick();
                                          const zf::Label h5698 = it5697.label;
                                          const zf::S t5699 = it5697.target;
                                          const zf::Path hp5774 = zf::Path::one(h5698);
                                          const zf::Path p5775 = zf::Path::cat(p5773, hp5774);
                                          zf::S s5702;
                                          {
                                            zf::Acc acc5706(st);
                                            for (zf::Arcs it5703(st, t5699); it5703.next();) {
                                              rt.tick();
                                              const zf::Label h5704 = it5703.label;
                                              const zf::S t5705 = it5703.target;
                                              const zf::Path hp5776 = zf::Path::one(h5704);
                                              const zf::Path p5777 = zf::Path::cat(p5775, hp5776);
                                              const zf::Path p5778 = zf::Path::cat(p5762, p5777);
                                              zf::S s5708;
                                              {
                                                zf::Acc acc5712(st);
                                                for (zf::Arcs it5709(st, t5705); it5709.next();) {
                                                rt.tick();
                                                const zf::Label h5710 = it5709.label;
                                                const zf::S t5711 = it5709.target;
                                                const zf::Path hp5779 = zf::Path::one(h5710);
                                                zf::S s5714;
                                                {
                                                zf::Acc acc5718(st);
                                                for (zf::Arcs it5715(st, t5711); it5715.next();) {
                                                rt.tick();
                                                const zf::Label h5716 = it5715.label;
                                                const zf::S t5717 = it5715.target;
                                                const zf::Path hp5780 = zf::Path::one(h5716);
                                                const zf::Path p5781 = zf::Path::cat(hp5779, hp5780);
                                                zf::S s5720;
                                                {
                                                zf::Acc acc5724(st);
                                                for (zf::Arcs it5721(st, t5717); it5721.next();) {
                                                rt.tick();
                                                const zf::Label h5722 = it5721.label;
                                                const zf::S t5723 = it5721.target;
                                                const zf::Path hp5782 = zf::Path::one(h5722);
                                                const zf::Path p5783 = zf::Path::cat(p5781, hp5782);
                                                zf::S s5726;
                                                {
                                                zf::Acc acc5730(st);
                                                for (zf::Arcs it5727(st, t5723); it5727.next();) {
                                                rt.tick();
                                                const zf::Label h5728 = it5727.label;
                                                const zf::S t5729 = it5727.target;
                                                const zf::Path hp5784 = zf::Path::one(h5728);
                                                const zf::Path p5785 = zf::Path::cat(p5783, hp5784);
                                                zf::S s5732;
                                                {
                                                zf::Acc acc5736(st);
                                                for (zf::Arcs it5733(st, t5729); it5733.next();) {
                                                rt.tick();
                                                const zf::Label h5734 = it5733.label;
                                                const zf::S t5735 = it5733.target;
                                                const zf::Path hp5786 = zf::Path::one(h5734);
                                                const zf::Path p5787 = zf::Path::cat(p5785, hp5786);
                                                zf::S s5738;
                                                {
                                                zf::Acc acc5742(st);
                                                for (zf::Arcs it5739(st, t5735); it5739.next();) {
                                                rt.tick();
                                                const zf::Label h5740 = it5739.label;
                                                const zf::S t5741 = it5739.target;
                                                const zf::Path hp5788 = zf::Path::one(h5740);
                                                const zf::Path p5789 = zf::Path::cat(p5787, hp5788);
                                                zf::S s5744;
                                                {
                                                zf::Acc acc5748(st);
                                                for (zf::Arcs it5745(st, t5741); it5745.next();) {
                                                rt.tick();
                                                const zf::Label h5746 = it5745.label;
                                                const zf::S t5747 = it5745.target;
                                                const zf::Path hp5790 = zf::Path::one(h5746);
                                                const zf::Path p5791 = zf::Path::cat(p5789, hp5790);
                                                zf::S s5750;
                                                {
                                                zf::Acc acc5754(st);
                                                for (zf::Arcs it5751(st, t5747); it5751.next();) {
                                                rt.tick();
                                                const zf::Label h5752 = it5751.label;
                                                const zf::S t5753 = it5751.target;
                                                const zf::Path hp5792 = zf::Path::one(h5752);
                                                const zf::Path p5793 = zf::Path::cat(p5791, hp5792);
                                                const zf::Path p5794 = zf::Path::cat(p5778, p5793);
                                                const zf::S s6149 = f5798(rt, t5753, p5794, q5639, q5640);
                                                const zf::S r5755 = s6149;
                                                acc5754.add(r5755);
                                                }
                                                s5750 = acc5754.done();
                                                }
                                                const zf::S r5749 = s5750;
                                                acc5748.add(r5749);
                                                }
                                                s5744 = acc5748.done();
                                                }
                                                const zf::S r5743 = s5744;
                                                acc5742.add(r5743);
                                                }
                                                s5738 = acc5742.done();
                                                }
                                                const zf::S r5737 = s5738;
                                                acc5736.add(r5737);
                                                }
                                                s5732 = acc5736.done();
                                                }
                                                const zf::S r5731 = s5732;
                                                acc5730.add(r5731);
                                                }
                                                s5726 = acc5730.done();
                                                }
                                                const zf::S r5725 = s5726;
                                                acc5724.add(r5725);
                                                }
                                                s5720 = acc5724.done();
                                                }
                                                const zf::S r5719 = s5720;
                                                acc5718.add(r5719);
                                                }
                                                s5714 = acc5718.done();
                                                }
                                                const zf::S r5713 = s5714;
                                                acc5712.add(r5713);
                                                }
                                                s5708 = acc5712.done();
                                              }
                                              const zf::S r5707 = s5708;
                                              acc5706.add(r5707);
                                            }
                                            s5702 = acc5706.done();
                                          }
                                          const zf::S r5701 = s5702;
                                          acc5700.add(r5701);
                                        }
                                        s5696 = acc5700.done();
                                      }
                                      const zf::S r5695 = s5696;
                                      acc5694.add(r5695);
                                    }
                                    s5690 = acc5694.done();
                                  }
                                  const zf::S r5689 = s5690;
                                  acc5688.add(r5689);
                                }
                                s5684 = acc5688.done();
                              }
                              const zf::S r5683 = s5684;
                              acc5682.add(r5683);
                            }
                            s5678 = acc5682.done();
                          }
                          const zf::S r5677 = s5678;
                          acc5676.add(r5677);
                        }
                        s5672 = acc5676.done();
                      }
                      const zf::S r5671 = s5672;
                      acc5670.add(r5671);
                    }
                    s5666 = acc5670.done();
                  }
                  const zf::S r5665 = s5666;
                  acc5664.add(r5665);
                }
                s5660 = acc5664.done();
              }
              const zf::S r5659 = s5660;
              acc5658.add(r5659);
            }
            s5654 = acc5658.done();
          }
          const zf::S r5653 = s5654;
          acc5652.add(r5653);
        }
        s5648 = acc5652.done();
      }
      const zf::S r5647 = s5648;
      acc5646.add(r5647);
    }
    s5642 = acc5646.done();
  }
  return s5642;
}
static zf::S f1768(zf::Rt& rt, zf::S q1719, const zf::Path& q1723, const zf::Path& q1755, const zf::Path& q1760, zf::S q1761, zf::S q1762, zf::S q1763, zf::S q1764, zf::S q1765, const zf::Path& q1766, zf::S q1767) {
  zf::Store& st = rt.st;
  zf::S s1769;
  {
    zf::Acc acc1773(st);
    for (zf::Arcs it1770(st, q1719); it1770.next();) {
      rt.tick();
      const zf::Label h1771 = it1770.label;
      const zf::S t1772 = it1770.target;
      const zf::Path hp1856 = zf::Path::one(h1771);
      const zf::Path p1857 = zf::Path::cat(q1723, hp1856);
      zf::S s1775;
      {
        zf::Acc acc1779(st);
        for (zf::Arcs it1776(st, t1772); it1776.next();) {
          rt.tick();
          const zf::Label h1777 = it1776.label;
          const zf::S t1778 = it1776.target;
          const zf::Path hp1858 = zf::Path::one(h1777);
          const zf::Path p1859 = zf::Path::cat(p1857, hp1858);
          zf::S s1781;
          {
            zf::Acc acc1785(st);
            for (zf::Arcs it1782(st, t1778); it1782.next();) {
              rt.tick();
              const zf::Label h1783 = it1782.label;
              const zf::S t1784 = it1782.target;
              const zf::Path hp1860 = zf::Path::one(h1783);
              const zf::Path p1861 = zf::Path::cat(p1859, hp1860);
              zf::S s1787;
              {
                zf::Acc acc1791(st);
                for (zf::Arcs it1788(st, t1784); it1788.next();) {
                  rt.tick();
                  const zf::Label h1789 = it1788.label;
                  const zf::S t1790 = it1788.target;
                  const zf::Path hp1862 = zf::Path::one(h1789);
                  const zf::Path p1863 = zf::Path::cat(p1861, hp1862);
                  zf::S s1793;
                  {
                    zf::Acc acc1797(st);
                    for (zf::Arcs it1794(st, t1790); it1794.next();) {
                      rt.tick();
                      const zf::Label h1795 = it1794.label;
                      const zf::S t1796 = it1794.target;
                      const zf::Path hp1864 = zf::Path::one(h1795);
                      const zf::Path p1865 = zf::Path::cat(p1863, hp1864);
                      zf::S s1799;
                      {
                        zf::Acc acc1803(st);
                        for (zf::Arcs it1800(st, t1796); it1800.next();) {
                          rt.tick();
                          const zf::Label h1801 = it1800.label;
                          const zf::S t1802 = it1800.target;
                          const zf::Path hp1866 = zf::Path::one(h1801);
                          const zf::Path p1867 = zf::Path::cat(p1865, hp1866);
                          const zf::Path p1868 = zf::Path::cat(q1755, p1867);
                          zf::S s1805;
                          {
                            zf::Acc acc1809(st);
                            for (zf::Arcs it1806(st, t1802); it1806.next();) {
                              rt.tick();
                              const zf::Label h1807 = it1806.label;
                              const zf::S t1808 = it1806.target;
                              const zf::Path hp1869 = zf::Path::one(h1807);
                              zf::S s1811;
                              {
                                zf::Acc acc1815(st);
                                for (zf::Arcs it1812(st, t1808); it1812.next();) {
                                  rt.tick();
                                  const zf::Label h1813 = it1812.label;
                                  const zf::S t1814 = it1812.target;
                                  const zf::Path hp1870 = zf::Path::one(h1813);
                                  const zf::Path p1871 = zf::Path::cat(hp1869, hp1870);
                                  zf::S s1817;
                                  {
                                    zf::Acc acc1821(st);
                                    for (zf::Arcs it1818(st, t1814); it1818.next();) {
                                      rt.tick();
                                      const zf::Label h1819 = it1818.label;
                                      const zf::S t1820 = it1818.target;
                                      const zf::Path hp1872 = zf::Path::one(h1819);
                                      const zf::Path p1873 = zf::Path::cat(p1871, hp1872);
                                      zf::S s1823;
                                      {
                                        zf::Acc acc1827(st);
                                        for (zf::Arcs it1824(st, t1820); it1824.next();) {
                                          rt.tick();
                                          const zf::Label h1825 = it1824.label;
                                          const zf::S t1826 = it1824.target;
                                          const zf::Path hp1874 = zf::Path::one(h1825);
                                          const zf::Path p1875 = zf::Path::cat(p1873, hp1874);
                                          zf::S s1829;
                                          {
                                            zf::Acc acc1833(st);
                                            for (zf::Arcs it1830(st, t1826); it1830.next();) {
                                              rt.tick();
                                              const zf::Label h1831 = it1830.label;
                                              const zf::S t1832 = it1830.target;
                                              const zf::Path hp1876 = zf::Path::one(h1831);
                                              const zf::Path p1877 = zf::Path::cat(p1875, hp1876);
                                              zf::S s1835;
                                              {
                                                zf::Acc acc1839(st);
                                                for (zf::Arcs it1836(st, t1832); it1836.next();) {
                                                rt.tick();
                                                const zf::Label h1837 = it1836.label;
                                                const zf::S t1838 = it1836.target;
                                                const zf::Path hp1878 = zf::Path::one(h1837);
                                                const zf::Path p1879 = zf::Path::cat(p1877, hp1878);
                                                zf::S s1841;
                                                {
                                                zf::Acc acc1845(st);
                                                for (zf::Arcs it1842(st, t1838); it1842.next();) {
                                                rt.tick();
                                                const zf::Label h1843 = it1842.label;
                                                const zf::S t1844 = it1842.target;
                                                const zf::Path hp1880 = zf::Path::one(h1843);
                                                const zf::Path p1881 = zf::Path::cat(p1879, hp1880);
                                                zf::S s1847;
                                                {
                                                zf::Acc acc1851(st);
                                                for (zf::Arcs it1848(st, t1844); it1848.next();) {
                                                rt.tick();
                                                const zf::Label h1849 = it1848.label;
                                                const zf::S t1850 = it1848.target;
                                                const zf::Path hp1882 = zf::Path::one(h1849);
                                                const zf::Path p1883 = zf::Path::cat(p1881, hp1882);
                                                const zf::Path p1884 = zf::Path::cat(p1868, p1883);
                                                const zf::Path p1885 = zf::Path::cat(q1760, p1884);
                                                const zf::S s1886 = zf::mat(st, zf::single(st, p1885));
                                                zf::S s1855;
                                                {
                                                zf::Acc acc1890(st);
                                                for (zf::Arcs it1887(st, s1886); it1887.next();) {
                                                rt.tick();
                                                const zf::Label h1888 = it1887.label;
                                                const zf::S t1889 = it1887.target;
                                                const zf::Path hp1917 = zf::Path::one(h1888);
                                                zf::S s1892;
                                                {
                                                zf::Acc acc1896(st);
                                                for (zf::Arcs it1893(st, t1889); it1893.next();) {
                                                rt.tick();
                                                const zf::Label h1894 = it1893.label;
                                                const zf::S t1895 = it1893.target;
                                                const zf::Path hp1918 = zf::Path::one(h1894);
                                                const zf::Path p1919 = zf::Path::cat(hp1917, hp1918);
                                                zf::S s1898;
                                                {
                                                zf::Acc acc1902(st);
                                                for (zf::Arcs it1899(st, t1895); it1899.next();) {
                                                rt.tick();
                                                const zf::Label h1900 = it1899.label;
                                                const zf::S t1901 = it1899.target;
                                                const zf::Path hp1920 = zf::Path::one(h1900);
                                                const zf::Path p1921 = zf::Path::cat(p1919, hp1920);
                                                zf::S s1904;
                                                {
                                                zf::Acc acc1908(st);
                                                for (zf::Arcs it1905(st, t1901); it1905.next();) {
                                                rt.tick();
                                                const zf::Label h1906 = it1905.label;
                                                const zf::S t1907 = it1905.target;
                                                const zf::Path hp1922 = zf::Path::one(h1906);
                                                const zf::Path p1923 = zf::Path::cat(p1921, hp1922);
                                                zf::S s1910;
                                                {
                                                zf::Acc acc1914(st);
                                                for (zf::Arcs it1911(st, t1907); it1911.next();) {
                                                rt.tick();
                                                const zf::Label h1912 = it1911.label;
                                                const zf::S t1913 = it1911.target;
                                                const zf::Path hp1924 = zf::Path::one(h1912);
                                                const zf::Path p1925 = zf::Path::cat(p1923, hp1924);
                                                const zf::S s2680 = f1927(rt, t1913, p1925);
                                                const zf::S r1915 = s2680;
                                                acc1914.add(r1915);
                                                }
                                                s1910 = acc1914.done();
                                                }
                                                const zf::S r1909 = s1910;
                                                acc1908.add(r1909);
                                                }
                                                s1904 = acc1908.done();
                                                }
                                                const zf::S r1903 = s1904;
                                                acc1902.add(r1903);
                                                }
                                                s1898 = acc1902.done();
                                                }
                                                const zf::S r1897 = s1898;
                                                acc1896.add(r1897);
                                                }
                                                s1892 = acc1896.done();
                                                }
                                                const zf::S r1891 = s1892;
                                                acc1890.add(r1891);
                                                }
                                                s1855 = acc1890.done();
                                                }
                                                zf::S s2681;
                                                {
                                                zf::Acc acc2685(st);
                                                for (zf::Arcs it2682(st, s1886); it2682.next();) {
                                                rt.tick();
                                                const zf::Label h2683 = it2682.label;
                                                const zf::S t2684 = it2682.target;
                                                const zf::Path hp2712 = zf::Path::one(h2683);
                                                zf::S s2687;
                                                {
                                                zf::Acc acc2691(st);
                                                for (zf::Arcs it2688(st, t2684); it2688.next();) {
                                                rt.tick();
                                                const zf::Label h2689 = it2688.label;
                                                const zf::S t2690 = it2688.target;
                                                const zf::Path hp2713 = zf::Path::one(h2689);
                                                const zf::Path p2714 = zf::Path::cat(hp2712, hp2713);
                                                zf::S s2693;
                                                {
                                                zf::Acc acc2697(st);
                                                for (zf::Arcs it2694(st, t2690); it2694.next();) {
                                                rt.tick();
                                                const zf::Label h2695 = it2694.label;
                                                const zf::S t2696 = it2694.target;
                                                const zf::Path hp2715 = zf::Path::one(h2695);
                                                const zf::Path p2716 = zf::Path::cat(p2714, hp2715);
                                                zf::S s2699;
                                                {
                                                zf::Acc acc2703(st);
                                                for (zf::Arcs it2700(st, t2696); it2700.next();) {
                                                rt.tick();
                                                const zf::Label h2701 = it2700.label;
                                                const zf::S t2702 = it2700.target;
                                                const zf::Path hp2717 = zf::Path::one(h2701);
                                                const zf::Path p2718 = zf::Path::cat(p2716, hp2717);
                                                zf::S s2705;
                                                {
                                                zf::Acc acc2709(st);
                                                for (zf::Arcs it2706(st, t2702); it2706.next();) {
                                                rt.tick();
                                                const zf::Label h2707 = it2706.label;
                                                const zf::S t2708 = it2706.target;
                                                const zf::Path hp2719 = zf::Path::one(h2707);
                                                const zf::Path p2720 = zf::Path::cat(p2718, hp2719);
                                                const zf::S s3475 = f2722(rt, t2708, p2720);
                                                const zf::S r2710 = s3475;
                                                acc2709.add(r2710);
                                                }
                                                s2705 = acc2709.done();
                                                }
                                                const zf::S r2704 = s2705;
                                                acc2703.add(r2704);
                                                }
                                                s2699 = acc2703.done();
                                                }
                                                const zf::S r2698 = s2699;
                                                acc2697.add(r2698);
                                                }
                                                s2693 = acc2697.done();
                                                }
                                                const zf::S r2692 = s2693;
                                                acc2691.add(r2692);
                                                }
                                                s2687 = acc2691.done();
                                                }
                                                const zf::S r2686 = s2687;
                                                acc2685.add(r2686);
                                                }
                                                s2681 = acc2685.done();
                                                }
                                                zf::S s3476;
                                                {
                                                zf::Acc acc3480(st);
                                                for (zf::Arcs it3477(st, s1886); it3477.next();) {
                                                rt.tick();
                                                const zf::Label h3478 = it3477.label;
                                                const zf::S t3479 = it3477.target;
                                                const zf::Path hp3507 = zf::Path::one(h3478);
                                                zf::S s3482;
                                                {
                                                zf::Acc acc3486(st);
                                                for (zf::Arcs it3483(st, t3479); it3483.next();) {
                                                rt.tick();
                                                const zf::Label h3484 = it3483.label;
                                                const zf::S t3485 = it3483.target;
                                                const zf::Path hp3508 = zf::Path::one(h3484);
                                                const zf::Path p3509 = zf::Path::cat(hp3507, hp3508);
                                                zf::S s3488;
                                                {
                                                zf::Acc acc3492(st);
                                                for (zf::Arcs it3489(st, t3485); it3489.next();) {
                                                rt.tick();
                                                const zf::Label h3490 = it3489.label;
                                                const zf::S t3491 = it3489.target;
                                                const zf::Path hp3510 = zf::Path::one(h3490);
                                                const zf::Path p3511 = zf::Path::cat(p3509, hp3510);
                                                zf::S s3494;
                                                {
                                                zf::Acc acc3498(st);
                                                for (zf::Arcs it3495(st, t3491); it3495.next();) {
                                                rt.tick();
                                                const zf::Label h3496 = it3495.label;
                                                const zf::S t3497 = it3495.target;
                                                const zf::Path hp3512 = zf::Path::one(h3496);
                                                const zf::Path p3513 = zf::Path::cat(p3511, hp3512);
                                                zf::S s3500;
                                                {
                                                zf::Acc acc3504(st);
                                                for (zf::Arcs it3501(st, t3497); it3501.next();) {
                                                rt.tick();
                                                const zf::Label h3502 = it3501.label;
                                                const zf::S t3503 = it3501.target;
                                                const zf::Path hp3514 = zf::Path::one(h3502);
                                                const zf::Path p3515 = zf::Path::cat(p3513, hp3514);
                                                const zf::S s4270 = f3517(rt, t3503, p3515);
                                                const zf::S r3505 = s4270;
                                                acc3504.add(r3505);
                                                }
                                                s3500 = acc3504.done();
                                                }
                                                const zf::S r3499 = s3500;
                                                acc3498.add(r3499);
                                                }
                                                s3494 = acc3498.done();
                                                }
                                                const zf::S r3493 = s3494;
                                                acc3492.add(r3493);
                                                }
                                                s3488 = acc3492.done();
                                                }
                                                const zf::S r3487 = s3488;
                                                acc3486.add(r3487);
                                                }
                                                s3482 = acc3486.done();
                                                }
                                                const zf::S r3481 = s3482;
                                                acc3480.add(r3481);
                                                }
                                                s3476 = acc3480.done();
                                                }
                                                zf::S s4271;
                                                {
                                                zf::Acc acc4275(st);
                                                for (zf::Arcs it4272(st, s1886); it4272.next();) {
                                                rt.tick();
                                                const zf::Label h4273 = it4272.label;
                                                const zf::S t4274 = it4272.target;
                                                const zf::Path hp4302 = zf::Path::one(h4273);
                                                zf::S s4277;
                                                {
                                                zf::Acc acc4281(st);
                                                for (zf::Arcs it4278(st, t4274); it4278.next();) {
                                                rt.tick();
                                                const zf::Label h4279 = it4278.label;
                                                const zf::S t4280 = it4278.target;
                                                const zf::Path hp4303 = zf::Path::one(h4279);
                                                const zf::Path p4304 = zf::Path::cat(hp4302, hp4303);
                                                zf::S s4283;
                                                {
                                                zf::Acc acc4287(st);
                                                for (zf::Arcs it4284(st, t4280); it4284.next();) {
                                                rt.tick();
                                                const zf::Label h4285 = it4284.label;
                                                const zf::S t4286 = it4284.target;
                                                const zf::Path hp4305 = zf::Path::one(h4285);
                                                const zf::Path p4306 = zf::Path::cat(p4304, hp4305);
                                                zf::S s4289;
                                                {
                                                zf::Acc acc4293(st);
                                                for (zf::Arcs it4290(st, t4286); it4290.next();) {
                                                rt.tick();
                                                const zf::Label h4291 = it4290.label;
                                                const zf::S t4292 = it4290.target;
                                                const zf::Path hp4307 = zf::Path::one(h4291);
                                                const zf::Path p4308 = zf::Path::cat(p4306, hp4307);
                                                zf::S s4295;
                                                {
                                                zf::Acc acc4299(st);
                                                for (zf::Arcs it4296(st, t4292); it4296.next();) {
                                                rt.tick();
                                                const zf::Label h4297 = it4296.label;
                                                const zf::S t4298 = it4296.target;
                                                const zf::Path hp4309 = zf::Path::one(h4297);
                                                const zf::Path p4310 = zf::Path::cat(p4308, hp4309);
                                                const zf::S s5065 = f4312(rt, t4298, p4310);
                                                const zf::S r4300 = s5065;
                                                acc4299.add(r4300);
                                                }
                                                s4295 = acc4299.done();
                                                }
                                                const zf::S r4294 = s4295;
                                                acc4293.add(r4294);
                                                }
                                                s4289 = acc4293.done();
                                                }
                                                const zf::S r4288 = s4289;
                                                acc4287.add(r4288);
                                                }
                                                s4283 = acc4287.done();
                                                }
                                                const zf::S r4282 = s4283;
                                                acc4281.add(r4282);
                                                }
                                                s4277 = acc4281.done();
                                                }
                                                const zf::S r4276 = s4277;
                                                acc4275.add(r4276);
                                                }
                                                s4271 = acc4275.done();
                                                }
                                                const zf::S s5066 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(q1761), s1855)), zf::mat(st, zf::cat(zf::base(q1762), s2681)), zf::mat(st, zf::cat(zf::base(q1763), s3476)), zf::mat(st, zf::cat(zf::base(q1764), s4271))}));
                                                zf::S s1854;
                                                {
                                                zf::Acc acc5070(st);
                                                for (zf::Arcs it5067(st, s5066); it5067.next();) {
                                                rt.tick();
                                                const zf::Label h5068 = it5067.label;
                                                const zf::S t5069 = it5067.target;
                                                const zf::Path hp5097 = zf::Path::one(h5068);
                                                zf::S s5072;
                                                {
                                                zf::Acc acc5076(st);
                                                for (zf::Arcs it5073(st, t5069); it5073.next();) {
                                                rt.tick();
                                                const zf::Label h5074 = it5073.label;
                                                const zf::S t5075 = it5073.target;
                                                const zf::Path hp5098 = zf::Path::one(h5074);
                                                const zf::Path p5099 = zf::Path::cat(hp5097, hp5098);
                                                zf::S s5078;
                                                {
                                                zf::Acc acc5082(st);
                                                for (zf::Arcs it5079(st, t5075); it5079.next();) {
                                                rt.tick();
                                                const zf::Label h5080 = it5079.label;
                                                const zf::S t5081 = it5079.target;
                                                const zf::Path hp5100 = zf::Path::one(h5080);
                                                const zf::Path p5101 = zf::Path::cat(p5099, hp5100);
                                                zf::S s5084;
                                                {
                                                zf::Acc acc5088(st);
                                                for (zf::Arcs it5085(st, t5081); it5085.next();) {
                                                rt.tick();
                                                const zf::Label h5086 = it5085.label;
                                                const zf::S t5087 = it5085.target;
                                                const zf::Path hp5102 = zf::Path::one(h5086);
                                                const zf::Path p5103 = zf::Path::cat(p5101, hp5102);
                                                zf::S s5090;
                                                {
                                                zf::Acc acc5094(st);
                                                for (zf::Arcs it5091(st, t5087); it5091.next();) {
                                                rt.tick();
                                                const zf::Label h5092 = it5091.label;
                                                const zf::S t5093 = it5091.target;
                                                const zf::Path hp5104 = zf::Path::one(h5092);
                                                const zf::Path p5105 = zf::Path::cat(p5103, hp5104);
                                                const zf::S s5598 = f5108(rt, t5093, p5105, q1765);
                                                const zf::S r5095 = s5598;
                                                acc5094.add(r5095);
                                                }
                                                s5090 = acc5094.done();
                                                }
                                                const zf::S r5089 = s5090;
                                                acc5088.add(r5089);
                                                }
                                                s5084 = acc5088.done();
                                                }
                                                const zf::S r5083 = s5084;
                                                acc5082.add(r5083);
                                                }
                                                s5078 = acc5082.done();
                                                }
                                                const zf::S r5077 = s5078;
                                                acc5076.add(r5077);
                                                }
                                                s5072 = acc5076.done();
                                                }
                                                const zf::S r5071 = s5072;
                                                acc5070.add(r5071);
                                                }
                                                s1854 = acc5070.done();
                                                }
                                                zf::S s1853;
                                                {
                                                zf::Acc acc5602(st);
                                                for (zf::Arcs it5599(st, s1854); it5599.next();) {
                                                rt.tick();
                                                const zf::Label h5600 = it5599.label;
                                                const zf::S t5601 = it5599.target;
                                                const zf::Path hp5629 = zf::Path::one(h5600);
                                                zf::S s5604;
                                                {
                                                zf::Acc acc5608(st);
                                                for (zf::Arcs it5605(st, t5601); it5605.next();) {
                                                rt.tick();
                                                const zf::Label h5606 = it5605.label;
                                                const zf::S t5607 = it5605.target;
                                                const zf::Path hp5630 = zf::Path::one(h5606);
                                                const zf::Path p5631 = zf::Path::cat(hp5629, hp5630);
                                                zf::S s5610;
                                                {
                                                zf::Acc acc5614(st);
                                                for (zf::Arcs it5611(st, t5607); it5611.next();) {
                                                rt.tick();
                                                const zf::Label h5612 = it5611.label;
                                                const zf::S t5613 = it5611.target;
                                                const zf::Path hp5632 = zf::Path::one(h5612);
                                                const zf::Path p5633 = zf::Path::cat(p5631, hp5632);
                                                zf::S s5616;
                                                {
                                                zf::Acc acc5620(st);
                                                for (zf::Arcs it5617(st, t5613); it5617.next();) {
                                                rt.tick();
                                                const zf::Label h5618 = it5617.label;
                                                const zf::S t5619 = it5617.target;
                                                const zf::Path hp5634 = zf::Path::one(h5618);
                                                const zf::Path p5635 = zf::Path::cat(p5633, hp5634);
                                                zf::S s5622;
                                                {
                                                zf::Acc acc5626(st);
                                                for (zf::Arcs it5623(st, t5619); it5623.next();) {
                                                rt.tick();
                                                const zf::Label h5624 = it5623.label;
                                                const zf::S t5625 = it5623.target;
                                                const zf::Path hp5636 = zf::Path::one(h5624);
                                                const zf::Path p5637 = zf::Path::cat(p5635, hp5636);
                                                const zf::S s6150 = f5641(rt, t5625, p5637, q1766, q1767);
                                                const zf::S r5627 = s6150;
                                                acc5626.add(r5627);
                                                }
                                                s5622 = acc5626.done();
                                                }
                                                const zf::S r5621 = s5622;
                                                acc5620.add(r5621);
                                                }
                                                s5616 = acc5620.done();
                                                }
                                                const zf::S r5615 = s5616;
                                                acc5614.add(r5615);
                                                }
                                                s5610 = acc5614.done();
                                                }
                                                const zf::S r5609 = s5610;
                                                acc5608.add(r5609);
                                                }
                                                s5604 = acc5608.done();
                                                }
                                                const zf::S r5603 = s5604;
                                                acc5602.add(r5603);
                                                }
                                                s1853 = acc5602.done();
                                                }
                                                const zf::S r1852 = s1853;
                                                acc1851.add(r1852);
                                                }
                                                s1847 = acc1851.done();
                                                }
                                                const zf::S r1846 = s1847;
                                                acc1845.add(r1846);
                                                }
                                                s1841 = acc1845.done();
                                                }
                                                const zf::S r1840 = s1841;
                                                acc1839.add(r1840);
                                                }
                                                s1835 = acc1839.done();
                                              }
                                              const zf::S r1834 = s1835;
                                              acc1833.add(r1834);
                                            }
                                            s1829 = acc1833.done();
                                          }
                                          const zf::S r1828 = s1829;
                                          acc1827.add(r1828);
                                        }
                                        s1823 = acc1827.done();
                                      }
                                      const zf::S r1822 = s1823;
                                      acc1821.add(r1822);
                                    }
                                    s1817 = acc1821.done();
                                  }
                                  const zf::S r1816 = s1817;
                                  acc1815.add(r1816);
                                }
                                s1811 = acc1815.done();
                              }
                              const zf::S r1810 = s1811;
                              acc1809.add(r1810);
                            }
                            s1805 = acc1809.done();
                          }
                          const zf::S r1804 = s1805;
                          acc1803.add(r1804);
                        }
                        s1799 = acc1803.done();
                      }
                      const zf::S r1798 = s1799;
                      acc1797.add(r1798);
                    }
                    s1793 = acc1797.done();
                  }
                  const zf::S r1792 = s1793;
                  acc1791.add(r1792);
                }
                s1787 = acc1791.done();
              }
              const zf::S r1786 = s1787;
              acc1785.add(r1786);
            }
            s1781 = acc1785.done();
          }
          const zf::S r1780 = s1781;
          acc1779.add(r1780);
        }
        s1775 = acc1779.done();
      }
      const zf::S r1774 = s1775;
      acc1773.add(r1774);
    }
    s1769 = acc1773.done();
  }
  return s1769;
}
static zf::S f1604(zf::Rt& rt, zf::S q1555, const zf::Path& q1569, const zf::Path& q1595, const zf::Path& q1596, zf::S q1597, zf::S q1598, zf::S q1599, zf::S q1600, zf::S q1601, const zf::Path& q1602, zf::S q1603) {
  zf::Store& st = rt.st;
  zf::S s1605;
  {
    zf::Acc acc1609(st);
    for (zf::Arcs it1606(st, q1555); it1606.next();) {
      rt.tick();
      const zf::Label h1607 = it1606.label;
      const zf::S t1608 = it1606.target;
      const zf::Path hp1756 = zf::Path::one(h1607);
      const zf::Path p1757 = zf::Path::cat(q1569, hp1756);
      const zf::Path p1758 = zf::Path::cat(q1595, p1757);
      const zf::Path p1759 = zf::Path::cat(q1596, p1758);
      zf::S s1611;
      {
        zf::Acc acc1615(st);
        for (zf::Arcs it1612(st, t1608); it1612.next();) {
          rt.tick();
          const zf::Label h1613 = it1612.label;
          const zf::S t1614 = it1612.target;
          const zf::Path hp1724 = zf::Path::one(h1613);
          zf::S s1617;
          {
            zf::Acc acc1621(st);
            for (zf::Arcs it1618(st, t1614); it1618.next();) {
              rt.tick();
              const zf::Label h1619 = it1618.label;
              const zf::S t1620 = it1618.target;
              const zf::Path hp1725 = zf::Path::one(h1619);
              const zf::Path p1726 = zf::Path::cat(hp1724, hp1725);
              zf::S s1623;
              {
                zf::Acc acc1627(st);
                for (zf::Arcs it1624(st, t1620); it1624.next();) {
                  rt.tick();
                  const zf::Label h1625 = it1624.label;
                  const zf::S t1626 = it1624.target;
                  const zf::Path hp1727 = zf::Path::one(h1625);
                  const zf::Path p1728 = zf::Path::cat(p1726, hp1727);
                  zf::S s1629;
                  {
                    zf::Acc acc1633(st);
                    for (zf::Arcs it1630(st, t1626); it1630.next();) {
                      rt.tick();
                      const zf::Label h1631 = it1630.label;
                      const zf::S t1632 = it1630.target;
                      const zf::Path hp1729 = zf::Path::one(h1631);
                      const zf::Path p1730 = zf::Path::cat(p1728, hp1729);
                      zf::S s1635;
                      {
                        zf::Acc acc1639(st);
                        for (zf::Arcs it1636(st, t1632); it1636.next();) {
                          rt.tick();
                          const zf::Label h1637 = it1636.label;
                          const zf::S t1638 = it1636.target;
                          const zf::Path hp1731 = zf::Path::one(h1637);
                          const zf::Path p1732 = zf::Path::cat(p1730, hp1731);
                          zf::S s1641;
                          {
                            zf::Acc acc1645(st);
                            for (zf::Arcs it1642(st, t1638); it1642.next();) {
                              rt.tick();
                              const zf::Label h1643 = it1642.label;
                              const zf::S t1644 = it1642.target;
                              const zf::Path hp1733 = zf::Path::one(h1643);
                              const zf::Path p1734 = zf::Path::cat(p1732, hp1733);
                              zf::S s1647;
                              {
                                zf::Acc acc1651(st);
                                for (zf::Arcs it1648(st, t1644); it1648.next();) {
                                  rt.tick();
                                  const zf::Label h1649 = it1648.label;
                                  const zf::S t1650 = it1648.target;
                                  const zf::Path hp1735 = zf::Path::one(h1649);
                                  const zf::Path p1736 = zf::Path::cat(p1734, hp1735);
                                  zf::S s1653;
                                  {
                                    zf::Acc acc1657(st);
                                    for (zf::Arcs it1654(st, t1650); it1654.next();) {
                                      rt.tick();
                                      const zf::Label h1655 = it1654.label;
                                      const zf::S t1656 = it1654.target;
                                      const zf::Path hp1737 = zf::Path::one(h1655);
                                      const zf::Path p1738 = zf::Path::cat(p1736, hp1737);
                                      zf::S s1659;
                                      {
                                        zf::Acc acc1663(st);
                                        for (zf::Arcs it1660(st, t1656); it1660.next();) {
                                          rt.tick();
                                          const zf::Label h1661 = it1660.label;
                                          const zf::S t1662 = it1660.target;
                                          const zf::Path hp1739 = zf::Path::one(h1661);
                                          zf::S s1665;
                                          {
                                            zf::Acc acc1669(st);
                                            for (zf::Arcs it1666(st, t1662); it1666.next();) {
                                              rt.tick();
                                              const zf::Label h1667 = it1666.label;
                                              const zf::S t1668 = it1666.target;
                                              const zf::Path hp1740 = zf::Path::one(h1667);
                                              const zf::Path p1741 = zf::Path::cat(hp1739, hp1740);
                                              zf::S s1671;
                                              {
                                                zf::Acc acc1675(st);
                                                for (zf::Arcs it1672(st, t1668); it1672.next();) {
                                                rt.tick();
                                                const zf::Label h1673 = it1672.label;
                                                const zf::S t1674 = it1672.target;
                                                const zf::Path hp1742 = zf::Path::one(h1673);
                                                const zf::Path p1743 = zf::Path::cat(p1741, hp1742);
                                                zf::S s1677;
                                                {
                                                zf::Acc acc1681(st);
                                                for (zf::Arcs it1678(st, t1674); it1678.next();) {
                                                rt.tick();
                                                const zf::Label h1679 = it1678.label;
                                                const zf::S t1680 = it1678.target;
                                                const zf::Path hp1744 = zf::Path::one(h1679);
                                                const zf::Path p1745 = zf::Path::cat(p1743, hp1744);
                                                zf::S s1683;
                                                {
                                                zf::Acc acc1687(st);
                                                for (zf::Arcs it1684(st, t1680); it1684.next();) {
                                                rt.tick();
                                                const zf::Label h1685 = it1684.label;
                                                const zf::S t1686 = it1684.target;
                                                const zf::Path hp1746 = zf::Path::one(h1685);
                                                const zf::Path p1747 = zf::Path::cat(p1745, hp1746);
                                                zf::S s1689;
                                                {
                                                zf::Acc acc1693(st);
                                                for (zf::Arcs it1690(st, t1686); it1690.next();) {
                                                rt.tick();
                                                const zf::Label h1691 = it1690.label;
                                                const zf::S t1692 = it1690.target;
                                                const zf::Path hp1748 = zf::Path::one(h1691);
                                                const zf::Path p1749 = zf::Path::cat(p1747, hp1748);
                                                zf::S s1695;
                                                {
                                                zf::Acc acc1699(st);
                                                for (zf::Arcs it1696(st, t1692); it1696.next();) {
                                                rt.tick();
                                                const zf::Label h1697 = it1696.label;
                                                const zf::S t1698 = it1696.target;
                                                const zf::Path hp1750 = zf::Path::one(h1697);
                                                const zf::Path p1751 = zf::Path::cat(p1749, hp1750);
                                                zf::S s1701;
                                                {
                                                zf::Acc acc1705(st);
                                                for (zf::Arcs it1702(st, t1698); it1702.next();) {
                                                rt.tick();
                                                const zf::Label h1703 = it1702.label;
                                                const zf::S t1704 = it1702.target;
                                                const zf::Path hp1752 = zf::Path::one(h1703);
                                                const zf::Path p1753 = zf::Path::cat(p1751, hp1752);
                                                const zf::Path p1754 = zf::Path::cat(p1738, p1753);
                                                zf::S s1707;
                                                {
                                                zf::Acc acc1711(st);
                                                for (zf::Arcs it1708(st, t1704); it1708.next();) {
                                                rt.tick();
                                                const zf::Label h1709 = it1708.label;
                                                const zf::S t1710 = it1708.target;
                                                const zf::Path hp1720 = zf::Path::one(h1709);
                                                zf::S s1713;
                                                {
                                                zf::Acc acc1717(st);
                                                for (zf::Arcs it1714(st, t1710); it1714.next();) {
                                                rt.tick();
                                                const zf::Label h1715 = it1714.label;
                                                const zf::S t1716 = it1714.target;
                                                const zf::Path hp1721 = zf::Path::one(h1715);
                                                const zf::Path p1722 = zf::Path::cat(hp1720, hp1721);
                                                const zf::S s6151 = f1768(rt, t1716, p1722, p1754, p1759, q1597, q1598, q1599, q1600, q1601, q1602, q1603);
                                                const zf::S r1718 = s6151;
                                                acc1717.add(r1718);
                                                }
                                                s1713 = acc1717.done();
                                                }
                                                const zf::S r1712 = s1713;
                                                acc1711.add(r1712);
                                                }
                                                s1707 = acc1711.done();
                                                }
                                                const zf::S r1706 = s1707;
                                                acc1705.add(r1706);
                                                }
                                                s1701 = acc1705.done();
                                                }
                                                const zf::S r1700 = s1701;
                                                acc1699.add(r1700);
                                                }
                                                s1695 = acc1699.done();
                                                }
                                                const zf::S r1694 = s1695;
                                                acc1693.add(r1694);
                                                }
                                                s1689 = acc1693.done();
                                                }
                                                const zf::S r1688 = s1689;
                                                acc1687.add(r1688);
                                                }
                                                s1683 = acc1687.done();
                                                }
                                                const zf::S r1682 = s1683;
                                                acc1681.add(r1682);
                                                }
                                                s1677 = acc1681.done();
                                                }
                                                const zf::S r1676 = s1677;
                                                acc1675.add(r1676);
                                                }
                                                s1671 = acc1675.done();
                                              }
                                              const zf::S r1670 = s1671;
                                              acc1669.add(r1670);
                                            }
                                            s1665 = acc1669.done();
                                          }
                                          const zf::S r1664 = s1665;
                                          acc1663.add(r1664);
                                        }
                                        s1659 = acc1663.done();
                                      }
                                      const zf::S r1658 = s1659;
                                      acc1657.add(r1658);
                                    }
                                    s1653 = acc1657.done();
                                  }
                                  const zf::S r1652 = s1653;
                                  acc1651.add(r1652);
                                }
                                s1647 = acc1651.done();
                              }
                              const zf::S r1646 = s1647;
                              acc1645.add(r1646);
                            }
                            s1641 = acc1645.done();
                          }
                          const zf::S r1640 = s1641;
                          acc1639.add(r1640);
                        }
                        s1635 = acc1639.done();
                      }
                      const zf::S r1634 = s1635;
                      acc1633.add(r1634);
                    }
                    s1629 = acc1633.done();
                  }
                  const zf::S r1628 = s1629;
                  acc1627.add(r1628);
                }
                s1623 = acc1627.done();
              }
              const zf::S r1622 = s1623;
              acc1621.add(r1622);
            }
            s1617 = acc1621.done();
          }
          const zf::S r1616 = s1617;
          acc1615.add(r1616);
        }
        s1611 = acc1615.done();
      }
      const zf::S r1610 = s1611;
      acc1609.add(r1610);
    }
    s1605 = acc1609.done();
  }
  return s1605;
}
static zf::S f1440(zf::Rt& rt, zf::S q1392, const zf::Path& q1400, const zf::Path& q1416, const zf::Path& q1432, zf::S q1433, zf::S q1434, zf::S q1435, zf::S q1436, zf::S q1437, const zf::Path& q1438, zf::S q1439) {
  zf::Store& st = rt.st;
  zf::S s1441;
  {
    zf::Acc acc1445(st);
    for (zf::Arcs it1442(st, q1392); it1442.next();) {
      rt.tick();
      const zf::Label h1443 = it1442.label;
      const zf::S t1444 = it1442.target;
      const zf::Path hp1570 = zf::Path::one(h1443);
      const zf::Path p1571 = zf::Path::cat(q1400, hp1570);
      zf::S s1447;
      {
        zf::Acc acc1451(st);
        for (zf::Arcs it1448(st, t1444); it1448.next();) {
          rt.tick();
          const zf::Label h1449 = it1448.label;
          const zf::S t1450 = it1448.target;
          const zf::Path hp1572 = zf::Path::one(h1449);
          const zf::Path p1573 = zf::Path::cat(p1571, hp1572);
          zf::S s1453;
          {
            zf::Acc acc1457(st);
            for (zf::Arcs it1454(st, t1450); it1454.next();) {
              rt.tick();
              const zf::Label h1455 = it1454.label;
              const zf::S t1456 = it1454.target;
              const zf::Path hp1574 = zf::Path::one(h1455);
              const zf::Path p1575 = zf::Path::cat(p1573, hp1574);
              zf::S s1459;
              {
                zf::Acc acc1463(st);
                for (zf::Arcs it1460(st, t1456); it1460.next();) {
                  rt.tick();
                  const zf::Label h1461 = it1460.label;
                  const zf::S t1462 = it1460.target;
                  const zf::Path hp1576 = zf::Path::one(h1461);
                  const zf::Path p1577 = zf::Path::cat(p1575, hp1576);
                  const zf::Path p1578 = zf::Path::cat(q1416, p1577);
                  zf::S s1465;
                  {
                    zf::Acc acc1469(st);
                    for (zf::Arcs it1466(st, t1462); it1466.next();) {
                      rt.tick();
                      const zf::Label h1467 = it1466.label;
                      const zf::S t1468 = it1466.target;
                      const zf::Path hp1579 = zf::Path::one(h1467);
                      zf::S s1471;
                      {
                        zf::Acc acc1475(st);
                        for (zf::Arcs it1472(st, t1468); it1472.next();) {
                          rt.tick();
                          const zf::Label h1473 = it1472.label;
                          const zf::S t1474 = it1472.target;
                          const zf::Path hp1580 = zf::Path::one(h1473);
                          const zf::Path p1581 = zf::Path::cat(hp1579, hp1580);
                          zf::S s1477;
                          {
                            zf::Acc acc1481(st);
                            for (zf::Arcs it1478(st, t1474); it1478.next();) {
                              rt.tick();
                              const zf::Label h1479 = it1478.label;
                              const zf::S t1480 = it1478.target;
                              const zf::Path hp1582 = zf::Path::one(h1479);
                              const zf::Path p1583 = zf::Path::cat(p1581, hp1582);
                              zf::S s1483;
                              {
                                zf::Acc acc1487(st);
                                for (zf::Arcs it1484(st, t1480); it1484.next();) {
                                  rt.tick();
                                  const zf::Label h1485 = it1484.label;
                                  const zf::S t1486 = it1484.target;
                                  const zf::Path hp1584 = zf::Path::one(h1485);
                                  const zf::Path p1585 = zf::Path::cat(p1583, hp1584);
                                  zf::S s1489;
                                  {
                                    zf::Acc acc1493(st);
                                    for (zf::Arcs it1490(st, t1486); it1490.next();) {
                                      rt.tick();
                                      const zf::Label h1491 = it1490.label;
                                      const zf::S t1492 = it1490.target;
                                      const zf::Path hp1586 = zf::Path::one(h1491);
                                      const zf::Path p1587 = zf::Path::cat(p1585, hp1586);
                                      zf::S s1495;
                                      {
                                        zf::Acc acc1499(st);
                                        for (zf::Arcs it1496(st, t1492); it1496.next();) {
                                          rt.tick();
                                          const zf::Label h1497 = it1496.label;
                                          const zf::S t1498 = it1496.target;
                                          const zf::Path hp1588 = zf::Path::one(h1497);
                                          const zf::Path p1589 = zf::Path::cat(p1587, hp1588);
                                          zf::S s1501;
                                          {
                                            zf::Acc acc1505(st);
                                            for (zf::Arcs it1502(st, t1498); it1502.next();) {
                                              rt.tick();
                                              const zf::Label h1503 = it1502.label;
                                              const zf::S t1504 = it1502.target;
                                              const zf::Path hp1590 = zf::Path::one(h1503);
                                              const zf::Path p1591 = zf::Path::cat(p1589, hp1590);
                                              zf::S s1507;
                                              {
                                                zf::Acc acc1511(st);
                                                for (zf::Arcs it1508(st, t1504); it1508.next();) {
                                                rt.tick();
                                                const zf::Label h1509 = it1508.label;
                                                const zf::S t1510 = it1508.target;
                                                const zf::Path hp1592 = zf::Path::one(h1509);
                                                const zf::Path p1593 = zf::Path::cat(p1591, hp1592);
                                                const zf::Path p1594 = zf::Path::cat(p1578, p1593);
                                                zf::S s1513;
                                                {
                                                zf::Acc acc1517(st);
                                                for (zf::Arcs it1514(st, t1510); it1514.next();) {
                                                rt.tick();
                                                const zf::Label h1515 = it1514.label;
                                                const zf::S t1516 = it1514.target;
                                                const zf::Path hp1556 = zf::Path::one(h1515);
                                                zf::S s1519;
                                                {
                                                zf::Acc acc1523(st);
                                                for (zf::Arcs it1520(st, t1516); it1520.next();) {
                                                rt.tick();
                                                const zf::Label h1521 = it1520.label;
                                                const zf::S t1522 = it1520.target;
                                                const zf::Path hp1557 = zf::Path::one(h1521);
                                                const zf::Path p1558 = zf::Path::cat(hp1556, hp1557);
                                                zf::S s1525;
                                                {
                                                zf::Acc acc1529(st);
                                                for (zf::Arcs it1526(st, t1522); it1526.next();) {
                                                rt.tick();
                                                const zf::Label h1527 = it1526.label;
                                                const zf::S t1528 = it1526.target;
                                                const zf::Path hp1559 = zf::Path::one(h1527);
                                                const zf::Path p1560 = zf::Path::cat(p1558, hp1559);
                                                zf::S s1531;
                                                {
                                                zf::Acc acc1535(st);
                                                for (zf::Arcs it1532(st, t1528); it1532.next();) {
                                                rt.tick();
                                                const zf::Label h1533 = it1532.label;
                                                const zf::S t1534 = it1532.target;
                                                const zf::Path hp1561 = zf::Path::one(h1533);
                                                const zf::Path p1562 = zf::Path::cat(p1560, hp1561);
                                                zf::S s1537;
                                                {
                                                zf::Acc acc1541(st);
                                                for (zf::Arcs it1538(st, t1534); it1538.next();) {
                                                rt.tick();
                                                const zf::Label h1539 = it1538.label;
                                                const zf::S t1540 = it1538.target;
                                                const zf::Path hp1563 = zf::Path::one(h1539);
                                                const zf::Path p1564 = zf::Path::cat(p1562, hp1563);
                                                zf::S s1543;
                                                {
                                                zf::Acc acc1547(st);
                                                for (zf::Arcs it1544(st, t1540); it1544.next();) {
                                                rt.tick();
                                                const zf::Label h1545 = it1544.label;
                                                const zf::S t1546 = it1544.target;
                                                const zf::Path hp1565 = zf::Path::one(h1545);
                                                const zf::Path p1566 = zf::Path::cat(p1564, hp1565);
                                                zf::S s1549;
                                                {
                                                zf::Acc acc1553(st);
                                                for (zf::Arcs it1550(st, t1546); it1550.next();) {
                                                rt.tick();
                                                const zf::Label h1551 = it1550.label;
                                                const zf::S t1552 = it1550.target;
                                                const zf::Path hp1567 = zf::Path::one(h1551);
                                                const zf::Path p1568 = zf::Path::cat(p1566, hp1567);
                                                const zf::S s6152 = f1604(rt, t1552, p1568, p1594, q1432, q1433, q1434, q1435, q1436, q1437, q1438, q1439);
                                                const zf::S r1554 = s6152;
                                                acc1553.add(r1554);
                                                }
                                                s1549 = acc1553.done();
                                                }
                                                const zf::S r1548 = s1549;
                                                acc1547.add(r1548);
                                                }
                                                s1543 = acc1547.done();
                                                }
                                                const zf::S r1542 = s1543;
                                                acc1541.add(r1542);
                                                }
                                                s1537 = acc1541.done();
                                                }
                                                const zf::S r1536 = s1537;
                                                acc1535.add(r1536);
                                                }
                                                s1531 = acc1535.done();
                                                }
                                                const zf::S r1530 = s1531;
                                                acc1529.add(r1530);
                                                }
                                                s1525 = acc1529.done();
                                                }
                                                const zf::S r1524 = s1525;
                                                acc1523.add(r1524);
                                                }
                                                s1519 = acc1523.done();
                                                }
                                                const zf::S r1518 = s1519;
                                                acc1517.add(r1518);
                                                }
                                                s1513 = acc1517.done();
                                                }
                                                const zf::S r1512 = s1513;
                                                acc1511.add(r1512);
                                                }
                                                s1507 = acc1511.done();
                                              }
                                              const zf::S r1506 = s1507;
                                              acc1505.add(r1506);
                                            }
                                            s1501 = acc1505.done();
                                          }
                                          const zf::S r1500 = s1501;
                                          acc1499.add(r1500);
                                        }
                                        s1495 = acc1499.done();
                                      }
                                      const zf::S r1494 = s1495;
                                      acc1493.add(r1494);
                                    }
                                    s1489 = acc1493.done();
                                  }
                                  const zf::S r1488 = s1489;
                                  acc1487.add(r1488);
                                }
                                s1483 = acc1487.done();
                              }
                              const zf::S r1482 = s1483;
                              acc1481.add(r1482);
                            }
                            s1477 = acc1481.done();
                          }
                          const zf::S r1476 = s1477;
                          acc1475.add(r1476);
                        }
                        s1471 = acc1475.done();
                      }
                      const zf::S r1470 = s1471;
                      acc1469.add(r1470);
                    }
                    s1465 = acc1469.done();
                  }
                  const zf::S r1464 = s1465;
                  acc1463.add(r1464);
                }
                s1459 = acc1463.done();
              }
              const zf::S r1458 = s1459;
              acc1457.add(r1458);
            }
            s1453 = acc1457.done();
          }
          const zf::S r1452 = s1453;
          acc1451.add(r1452);
        }
        s1447 = acc1451.done();
      }
      const zf::S r1446 = s1447;
      acc1445.add(r1446);
    }
    s1441 = acc1445.done();
  }
  return s1441;
}
static zf::S f1277(zf::Rt& rt, zf::S q1230, const zf::Path& q1232, const zf::Path& q1269, zf::S q1270, zf::S q1271, zf::S q1272, zf::S q1273, zf::S q1274, const zf::Path& q1275, zf::S q1276) {
  zf::Store& st = rt.st;
  zf::S s1278;
  {
    zf::Acc acc1282(st);
    for (zf::Arcs it1279(st, q1230); it1279.next();) {
      rt.tick();
      const zf::Label h1280 = it1279.label;
      const zf::S t1281 = it1279.target;
      const zf::Path hp1417 = zf::Path::one(h1280);
      const zf::Path p1418 = zf::Path::cat(q1232, hp1417);
      zf::S s1284;
      {
        zf::Acc acc1288(st);
        for (zf::Arcs it1285(st, t1281); it1285.next();) {
          rt.tick();
          const zf::Label h1286 = it1285.label;
          const zf::S t1287 = it1285.target;
          const zf::Path hp1419 = zf::Path::one(h1286);
          const zf::Path p1420 = zf::Path::cat(p1418, hp1419);
          zf::S s1290;
          {
            zf::Acc acc1294(st);
            for (zf::Arcs it1291(st, t1287); it1291.next();) {
              rt.tick();
              const zf::Label h1292 = it1291.label;
              const zf::S t1293 = it1291.target;
              const zf::Path hp1421 = zf::Path::one(h1292);
              const zf::Path p1422 = zf::Path::cat(p1420, hp1421);
              zf::S s1296;
              {
                zf::Acc acc1300(st);
                for (zf::Arcs it1297(st, t1293); it1297.next();) {
                  rt.tick();
                  const zf::Label h1298 = it1297.label;
                  const zf::S t1299 = it1297.target;
                  const zf::Path hp1423 = zf::Path::one(h1298);
                  const zf::Path p1424 = zf::Path::cat(p1422, hp1423);
                  zf::S s1302;
                  {
                    zf::Acc acc1306(st);
                    for (zf::Arcs it1303(st, t1299); it1303.next();) {
                      rt.tick();
                      const zf::Label h1304 = it1303.label;
                      const zf::S t1305 = it1303.target;
                      const zf::Path hp1425 = zf::Path::one(h1304);
                      const zf::Path p1426 = zf::Path::cat(p1424, hp1425);
                      zf::S s1308;
                      {
                        zf::Acc acc1312(st);
                        for (zf::Arcs it1309(st, t1305); it1309.next();) {
                          rt.tick();
                          const zf::Label h1310 = it1309.label;
                          const zf::S t1311 = it1309.target;
                          const zf::Path hp1427 = zf::Path::one(h1310);
                          const zf::Path p1428 = zf::Path::cat(p1426, hp1427);
                          zf::S s1314;
                          {
                            zf::Acc acc1318(st);
                            for (zf::Arcs it1315(st, t1311); it1315.next();) {
                              rt.tick();
                              const zf::Label h1316 = it1315.label;
                              const zf::S t1317 = it1315.target;
                              const zf::Path hp1429 = zf::Path::one(h1316);
                              const zf::Path p1430 = zf::Path::cat(p1428, hp1429);
                              const zf::Path p1431 = zf::Path::cat(q1269, p1430);
                              zf::S s1320;
                              {
                                zf::Acc acc1324(st);
                                for (zf::Arcs it1321(st, t1317); it1321.next();) {
                                  rt.tick();
                                  const zf::Label h1322 = it1321.label;
                                  const zf::S t1323 = it1321.target;
                                  const zf::Path hp1401 = zf::Path::one(h1322);
                                  zf::S s1326;
                                  {
                                    zf::Acc acc1330(st);
                                    for (zf::Arcs it1327(st, t1323); it1327.next();) {
                                      rt.tick();
                                      const zf::Label h1328 = it1327.label;
                                      const zf::S t1329 = it1327.target;
                                      const zf::Path hp1402 = zf::Path::one(h1328);
                                      const zf::Path p1403 = zf::Path::cat(hp1401, hp1402);
                                      zf::S s1332;
                                      {
                                        zf::Acc acc1336(st);
                                        for (zf::Arcs it1333(st, t1329); it1333.next();) {
                                          rt.tick();
                                          const zf::Label h1334 = it1333.label;
                                          const zf::S t1335 = it1333.target;
                                          const zf::Path hp1404 = zf::Path::one(h1334);
                                          const zf::Path p1405 = zf::Path::cat(p1403, hp1404);
                                          zf::S s1338;
                                          {
                                            zf::Acc acc1342(st);
                                            for (zf::Arcs it1339(st, t1335); it1339.next();) {
                                              rt.tick();
                                              const zf::Label h1340 = it1339.label;
                                              const zf::S t1341 = it1339.target;
                                              const zf::Path hp1406 = zf::Path::one(h1340);
                                              const zf::Path p1407 = zf::Path::cat(p1405, hp1406);
                                              zf::S s1344;
                                              {
                                                zf::Acc acc1348(st);
                                                for (zf::Arcs it1345(st, t1341); it1345.next();) {
                                                rt.tick();
                                                const zf::Label h1346 = it1345.label;
                                                const zf::S t1347 = it1345.target;
                                                const zf::Path hp1408 = zf::Path::one(h1346);
                                                const zf::Path p1409 = zf::Path::cat(p1407, hp1408);
                                                zf::S s1350;
                                                {
                                                zf::Acc acc1354(st);
                                                for (zf::Arcs it1351(st, t1347); it1351.next();) {
                                                rt.tick();
                                                const zf::Label h1352 = it1351.label;
                                                const zf::S t1353 = it1351.target;
                                                const zf::Path hp1410 = zf::Path::one(h1352);
                                                const zf::Path p1411 = zf::Path::cat(p1409, hp1410);
                                                zf::S s1356;
                                                {
                                                zf::Acc acc1360(st);
                                                for (zf::Arcs it1357(st, t1353); it1357.next();) {
                                                rt.tick();
                                                const zf::Label h1358 = it1357.label;
                                                const zf::S t1359 = it1357.target;
                                                const zf::Path hp1412 = zf::Path::one(h1358);
                                                const zf::Path p1413 = zf::Path::cat(p1411, hp1412);
                                                zf::S s1362;
                                                {
                                                zf::Acc acc1366(st);
                                                for (zf::Arcs it1363(st, t1359); it1363.next();) {
                                                rt.tick();
                                                const zf::Label h1364 = it1363.label;
                                                const zf::S t1365 = it1363.target;
                                                const zf::Path hp1414 = zf::Path::one(h1364);
                                                const zf::Path p1415 = zf::Path::cat(p1413, hp1414);
                                                zf::S s1368;
                                                {
                                                zf::Acc acc1372(st);
                                                for (zf::Arcs it1369(st, t1365); it1369.next();) {
                                                rt.tick();
                                                const zf::Label h1370 = it1369.label;
                                                const zf::S t1371 = it1369.target;
                                                const zf::Path hp1393 = zf::Path::one(h1370);
                                                zf::S s1374;
                                                {
                                                zf::Acc acc1378(st);
                                                for (zf::Arcs it1375(st, t1371); it1375.next();) {
                                                rt.tick();
                                                const zf::Label h1376 = it1375.label;
                                                const zf::S t1377 = it1375.target;
                                                const zf::Path hp1394 = zf::Path::one(h1376);
                                                const zf::Path p1395 = zf::Path::cat(hp1393, hp1394);
                                                zf::S s1380;
                                                {
                                                zf::Acc acc1384(st);
                                                for (zf::Arcs it1381(st, t1377); it1381.next();) {
                                                rt.tick();
                                                const zf::Label h1382 = it1381.label;
                                                const zf::S t1383 = it1381.target;
                                                const zf::Path hp1396 = zf::Path::one(h1382);
                                                const zf::Path p1397 = zf::Path::cat(p1395, hp1396);
                                                zf::S s1386;
                                                {
                                                zf::Acc acc1390(st);
                                                for (zf::Arcs it1387(st, t1383); it1387.next();) {
                                                rt.tick();
                                                const zf::Label h1388 = it1387.label;
                                                const zf::S t1389 = it1387.target;
                                                const zf::Path hp1398 = zf::Path::one(h1388);
                                                const zf::Path p1399 = zf::Path::cat(p1397, hp1398);
                                                const zf::S s6153 = f1440(rt, t1389, p1399, p1415, p1431, q1270, q1271, q1272, q1273, q1274, q1275, q1276);
                                                const zf::S r1391 = s6153;
                                                acc1390.add(r1391);
                                                }
                                                s1386 = acc1390.done();
                                                }
                                                const zf::S r1385 = s1386;
                                                acc1384.add(r1385);
                                                }
                                                s1380 = acc1384.done();
                                                }
                                                const zf::S r1379 = s1380;
                                                acc1378.add(r1379);
                                                }
                                                s1374 = acc1378.done();
                                                }
                                                const zf::S r1373 = s1374;
                                                acc1372.add(r1373);
                                                }
                                                s1368 = acc1372.done();
                                                }
                                                const zf::S r1367 = s1368;
                                                acc1366.add(r1367);
                                                }
                                                s1362 = acc1366.done();
                                                }
                                                const zf::S r1361 = s1362;
                                                acc1360.add(r1361);
                                                }
                                                s1356 = acc1360.done();
                                                }
                                                const zf::S r1355 = s1356;
                                                acc1354.add(r1355);
                                                }
                                                s1350 = acc1354.done();
                                                }
                                                const zf::S r1349 = s1350;
                                                acc1348.add(r1349);
                                                }
                                                s1344 = acc1348.done();
                                              }
                                              const zf::S r1343 = s1344;
                                              acc1342.add(r1343);
                                            }
                                            s1338 = acc1342.done();
                                          }
                                          const zf::S r1337 = s1338;
                                          acc1336.add(r1337);
                                        }
                                        s1332 = acc1336.done();
                                      }
                                      const zf::S r1331 = s1332;
                                      acc1330.add(r1331);
                                    }
                                    s1326 = acc1330.done();
                                  }
                                  const zf::S r1325 = s1326;
                                  acc1324.add(r1325);
                                }
                                s1320 = acc1324.done();
                              }
                              const zf::S r1319 = s1320;
                              acc1318.add(r1319);
                            }
                            s1314 = acc1318.done();
                          }
                          const zf::S r1313 = s1314;
                          acc1312.add(r1313);
                        }
                        s1308 = acc1312.done();
                      }
                      const zf::S r1307 = s1308;
                      acc1306.add(r1307);
                    }
                    s1302 = acc1306.done();
                  }
                  const zf::S r1301 = s1302;
                  acc1300.add(r1301);
                }
                s1296 = acc1300.done();
              }
              const zf::S r1295 = s1296;
              acc1294.add(r1295);
            }
            s1290 = acc1294.done();
          }
          const zf::S r1289 = s1290;
          acc1288.add(r1289);
        }
        s1284 = acc1288.done();
      }
      const zf::S r1283 = s1284;
      acc1282.add(r1283);
    }
    s1278 = acc1282.done();
  }
  return s1278;
}
static zf::S f1115(zf::Rt& rt, zf::S q1062, const zf::Path& q1074, zf::S q1104, zf::S q1106, zf::S q1108, zf::S q1110, zf::S q1112, const zf::Path& q1113, zf::S q1114) {
  zf::Store& st = rt.st;
  zf::S s1116;
  {
    zf::Acc acc1120(st);
    for (zf::Arcs it1117(st, q1062); it1117.next();) {
      rt.tick();
      const zf::Label h1118 = it1117.label;
      const zf::S t1119 = it1117.target;
      const zf::Path hp1233 = zf::Path::one(h1118);
      const zf::Path p1234 = zf::Path::cat(q1074, hp1233);
      zf::S s1122;
      {
        zf::Acc acc1126(st);
        for (zf::Arcs it1123(st, t1119); it1123.next();) {
          rt.tick();
          const zf::Label h1124 = it1123.label;
          const zf::S t1125 = it1123.target;
          const zf::Path hp1235 = zf::Path::one(h1124);
          const zf::Path p1236 = zf::Path::cat(p1234, hp1235);
          zf::S s1128;
          {
            zf::Acc acc1132(st);
            for (zf::Arcs it1129(st, t1125); it1129.next();) {
              rt.tick();
              const zf::Label h1130 = it1129.label;
              const zf::S t1131 = it1129.target;
              const zf::Path hp1237 = zf::Path::one(h1130);
              zf::S s1134;
              {
                zf::Acc acc1138(st);
                for (zf::Arcs it1135(st, t1131); it1135.next();) {
                  rt.tick();
                  const zf::Label h1136 = it1135.label;
                  const zf::S t1137 = it1135.target;
                  const zf::Path hp1238 = zf::Path::one(h1136);
                  const zf::Path p1239 = zf::Path::cat(hp1237, hp1238);
                  zf::S s1140;
                  {
                    zf::Acc acc1144(st);
                    for (zf::Arcs it1141(st, t1137); it1141.next();) {
                      rt.tick();
                      const zf::Label h1142 = it1141.label;
                      const zf::S t1143 = it1141.target;
                      const zf::Path hp1240 = zf::Path::one(h1142);
                      const zf::Path p1241 = zf::Path::cat(p1239, hp1240);
                      zf::S s1146;
                      {
                        zf::Acc acc1150(st);
                        for (zf::Arcs it1147(st, t1143); it1147.next();) {
                          rt.tick();
                          const zf::Label h1148 = it1147.label;
                          const zf::S t1149 = it1147.target;
                          const zf::Path hp1242 = zf::Path::one(h1148);
                          const zf::Path p1243 = zf::Path::cat(p1241, hp1242);
                          zf::S s1152;
                          {
                            zf::Acc acc1156(st);
                            for (zf::Arcs it1153(st, t1149); it1153.next();) {
                              rt.tick();
                              const zf::Label h1154 = it1153.label;
                              const zf::S t1155 = it1153.target;
                              const zf::Path hp1244 = zf::Path::one(h1154);
                              const zf::Path p1245 = zf::Path::cat(p1243, hp1244);
                              zf::S s1158;
                              {
                                zf::Acc acc1162(st);
                                for (zf::Arcs it1159(st, t1155); it1159.next();) {
                                  rt.tick();
                                  const zf::Label h1160 = it1159.label;
                                  const zf::S t1161 = it1159.target;
                                  const zf::Path hp1246 = zf::Path::one(h1160);
                                  const zf::Path p1247 = zf::Path::cat(p1245, hp1246);
                                  zf::S s1164;
                                  {
                                    zf::Acc acc1168(st);
                                    for (zf::Arcs it1165(st, t1161); it1165.next();) {
                                      rt.tick();
                                      const zf::Label h1166 = it1165.label;
                                      const zf::S t1167 = it1165.target;
                                      const zf::Path hp1248 = zf::Path::one(h1166);
                                      const zf::Path p1249 = zf::Path::cat(p1247, hp1248);
                                      zf::S s1170;
                                      {
                                        zf::Acc acc1174(st);
                                        for (zf::Arcs it1171(st, t1167); it1171.next();) {
                                          rt.tick();
                                          const zf::Label h1172 = it1171.label;
                                          const zf::S t1173 = it1171.target;
                                          const zf::Path hp1250 = zf::Path::one(h1172);
                                          const zf::Path p1251 = zf::Path::cat(p1249, hp1250);
                                          const zf::Path p1252 = zf::Path::cat(p1236, p1251);
                                          zf::S s1176;
                                          {
                                            zf::Acc acc1180(st);
                                            for (zf::Arcs it1177(st, t1173); it1177.next();) {
                                              rt.tick();
                                              const zf::Label h1178 = it1177.label;
                                              const zf::S t1179 = it1177.target;
                                              const zf::Path hp1253 = zf::Path::one(h1178);
                                              zf::S s1182;
                                              {
                                                zf::Acc acc1186(st);
                                                for (zf::Arcs it1183(st, t1179); it1183.next();) {
                                                rt.tick();
                                                const zf::Label h1184 = it1183.label;
                                                const zf::S t1185 = it1183.target;
                                                const zf::Path hp1254 = zf::Path::one(h1184);
                                                const zf::Path p1255 = zf::Path::cat(hp1253, hp1254);
                                                zf::S s1188;
                                                {
                                                zf::Acc acc1192(st);
                                                for (zf::Arcs it1189(st, t1185); it1189.next();) {
                                                rt.tick();
                                                const zf::Label h1190 = it1189.label;
                                                const zf::S t1191 = it1189.target;
                                                const zf::Path hp1256 = zf::Path::one(h1190);
                                                const zf::Path p1257 = zf::Path::cat(p1255, hp1256);
                                                zf::S s1194;
                                                {
                                                zf::Acc acc1198(st);
                                                for (zf::Arcs it1195(st, t1191); it1195.next();) {
                                                rt.tick();
                                                const zf::Label h1196 = it1195.label;
                                                const zf::S t1197 = it1195.target;
                                                const zf::Path hp1258 = zf::Path::one(h1196);
                                                const zf::Path p1259 = zf::Path::cat(p1257, hp1258);
                                                zf::S s1200;
                                                {
                                                zf::Acc acc1204(st);
                                                for (zf::Arcs it1201(st, t1197); it1201.next();) {
                                                rt.tick();
                                                const zf::Label h1202 = it1201.label;
                                                const zf::S t1203 = it1201.target;
                                                const zf::Path hp1260 = zf::Path::one(h1202);
                                                const zf::Path p1261 = zf::Path::cat(p1259, hp1260);
                                                zf::S s1206;
                                                {
                                                zf::Acc acc1210(st);
                                                for (zf::Arcs it1207(st, t1203); it1207.next();) {
                                                rt.tick();
                                                const zf::Label h1208 = it1207.label;
                                                const zf::S t1209 = it1207.target;
                                                const zf::Path hp1262 = zf::Path::one(h1208);
                                                const zf::Path p1263 = zf::Path::cat(p1261, hp1262);
                                                zf::S s1212;
                                                {
                                                zf::Acc acc1216(st);
                                                for (zf::Arcs it1213(st, t1209); it1213.next();) {
                                                rt.tick();
                                                const zf::Label h1214 = it1213.label;
                                                const zf::S t1215 = it1213.target;
                                                const zf::Path hp1264 = zf::Path::one(h1214);
                                                const zf::Path p1265 = zf::Path::cat(p1263, hp1264);
                                                zf::S s1218;
                                                {
                                                zf::Acc acc1222(st);
                                                for (zf::Arcs it1219(st, t1215); it1219.next();) {
                                                rt.tick();
                                                const zf::Label h1220 = it1219.label;
                                                const zf::S t1221 = it1219.target;
                                                const zf::Path hp1266 = zf::Path::one(h1220);
                                                const zf::Path p1267 = zf::Path::cat(p1265, hp1266);
                                                const zf::Path p1268 = zf::Path::cat(p1252, p1267);
                                                zf::S s1224;
                                                {
                                                zf::Acc acc1228(st);
                                                for (zf::Arcs it1225(st, t1221); it1225.next();) {
                                                rt.tick();
                                                const zf::Label h1226 = it1225.label;
                                                const zf::S t1227 = it1225.target;
                                                const zf::Path hp1231 = zf::Path::one(h1226);
                                                const zf::S s6154 = f1277(rt, t1227, hp1231, p1268, q1104, q1106, q1108, q1110, q1112, q1113, q1114);
                                                const zf::S r1229 = s6154;
                                                acc1228.add(r1229);
                                                }
                                                s1224 = acc1228.done();
                                                }
                                                const zf::S r1223 = s1224;
                                                acc1222.add(r1223);
                                                }
                                                s1218 = acc1222.done();
                                                }
                                                const zf::S r1217 = s1218;
                                                acc1216.add(r1217);
                                                }
                                                s1212 = acc1216.done();
                                                }
                                                const zf::S r1211 = s1212;
                                                acc1210.add(r1211);
                                                }
                                                s1206 = acc1210.done();
                                                }
                                                const zf::S r1205 = s1206;
                                                acc1204.add(r1205);
                                                }
                                                s1200 = acc1204.done();
                                                }
                                                const zf::S r1199 = s1200;
                                                acc1198.add(r1199);
                                                }
                                                s1194 = acc1198.done();
                                                }
                                                const zf::S r1193 = s1194;
                                                acc1192.add(r1193);
                                                }
                                                s1188 = acc1192.done();
                                                }
                                                const zf::S r1187 = s1188;
                                                acc1186.add(r1187);
                                                }
                                                s1182 = acc1186.done();
                                              }
                                              const zf::S r1181 = s1182;
                                              acc1180.add(r1181);
                                            }
                                            s1176 = acc1180.done();
                                          }
                                          const zf::S r1175 = s1176;
                                          acc1174.add(r1175);
                                        }
                                        s1170 = acc1174.done();
                                      }
                                      const zf::S r1169 = s1170;
                                      acc1168.add(r1169);
                                    }
                                    s1164 = acc1168.done();
                                  }
                                  const zf::S r1163 = s1164;
                                  acc1162.add(r1163);
                                }
                                s1158 = acc1162.done();
                              }
                              const zf::S r1157 = s1158;
                              acc1156.add(r1157);
                            }
                            s1152 = acc1156.done();
                          }
                          const zf::S r1151 = s1152;
                          acc1150.add(r1151);
                        }
                        s1146 = acc1150.done();
                      }
                      const zf::S r1145 = s1146;
                      acc1144.add(r1145);
                    }
                    s1140 = acc1144.done();
                  }
                  const zf::S r1139 = s1140;
                  acc1138.add(r1139);
                }
                s1134 = acc1138.done();
              }
              const zf::S r1133 = s1134;
              acc1132.add(r1133);
            }
            s1128 = acc1132.done();
          }
          const zf::S r1127 = s1128;
          acc1126.add(r1127);
        }
        s1122 = acc1126.done();
      }
      const zf::S r1121 = s1122;
      acc1120.add(r1121);
    }
    s1116 = acc1120.done();
  }
  return s1116;
}
static zf::S f947(zf::Rt& rt, zf::S q119, const zf::Path& q125, const zf::Path& q157, zf::S q946) {
  zf::Store& st = rt.st;
  zf::S s948;
  {
    zf::Acc acc952(st);
    for (zf::Arcs it949(st, q119); it949.next();) {
      rt.tick();
      const zf::Label h950 = it949.label;
      const zf::S t951 = it949.target;
      const zf::Path hp1075 = zf::Path::one(h950);
      const zf::Path p1076 = zf::Path::cat(q125, hp1075);
      zf::S s954;
      {
        zf::Acc acc958(st);
        for (zf::Arcs it955(st, t951); it955.next();) {
          rt.tick();
          const zf::Label h956 = it955.label;
          const zf::S t957 = it955.target;
          const zf::Path hp1077 = zf::Path::one(h956);
          const zf::Path p1078 = zf::Path::cat(p1076, hp1077);
          zf::S s960;
          {
            zf::Acc acc964(st);
            for (zf::Arcs it961(st, t957); it961.next();) {
              rt.tick();
              const zf::Label h962 = it961.label;
              const zf::S t963 = it961.target;
              const zf::Path hp1079 = zf::Path::one(h962);
              const zf::Path p1080 = zf::Path::cat(p1078, hp1079);
              zf::S s966;
              {
                zf::Acc acc970(st);
                for (zf::Arcs it967(st, t963); it967.next();) {
                  rt.tick();
                  const zf::Label h968 = it967.label;
                  const zf::S t969 = it967.target;
                  const zf::Path hp1081 = zf::Path::one(h968);
                  const zf::Path p1082 = zf::Path::cat(p1080, hp1081);
                  zf::S s972;
                  {
                    zf::Acc acc976(st);
                    for (zf::Arcs it973(st, t969); it973.next();) {
                      rt.tick();
                      const zf::Label h974 = it973.label;
                      const zf::S t975 = it973.target;
                      const zf::Path hp1083 = zf::Path::one(h974);
                      const zf::Path p1084 = zf::Path::cat(p1082, hp1083);
                      const zf::Path p1085 = zf::Path::cat(q157, p1084);
                      zf::S s978;
                      {
                        zf::Acc acc982(st);
                        for (zf::Arcs it979(st, t975); it979.next();) {
                          rt.tick();
                          const zf::Label h980 = it979.label;
                          const zf::S t981 = it979.target;
                          const zf::Path hp1086 = zf::Path::one(h980);
                          zf::S s984;
                          {
                            zf::Acc acc988(st);
                            for (zf::Arcs it985(st, t981); it985.next();) {
                              rt.tick();
                              const zf::Label h986 = it985.label;
                              const zf::S t987 = it985.target;
                              const zf::Path hp1087 = zf::Path::one(h986);
                              const zf::Path p1088 = zf::Path::cat(hp1086, hp1087);
                              zf::S s990;
                              {
                                zf::Acc acc994(st);
                                for (zf::Arcs it991(st, t987); it991.next();) {
                                  rt.tick();
                                  const zf::Label h992 = it991.label;
                                  const zf::S t993 = it991.target;
                                  const zf::Path hp1089 = zf::Path::one(h992);
                                  const zf::Path p1090 = zf::Path::cat(p1088, hp1089);
                                  zf::S s996;
                                  {
                                    zf::Acc acc1000(st);
                                    for (zf::Arcs it997(st, t993); it997.next();) {
                                      rt.tick();
                                      const zf::Label h998 = it997.label;
                                      const zf::S t999 = it997.target;
                                      const zf::Path hp1091 = zf::Path::one(h998);
                                      const zf::Path p1092 = zf::Path::cat(p1090, hp1091);
                                      zf::S s1002;
                                      {
                                        zf::Acc acc1006(st);
                                        for (zf::Arcs it1003(st, t999); it1003.next();) {
                                          rt.tick();
                                          const zf::Label h1004 = it1003.label;
                                          const zf::S t1005 = it1003.target;
                                          const zf::Path hp1093 = zf::Path::one(h1004);
                                          const zf::Path p1094 = zf::Path::cat(p1092, hp1093);
                                          zf::S s1008;
                                          {
                                            zf::Acc acc1012(st);
                                            for (zf::Arcs it1009(st, t1005); it1009.next();) {
                                              rt.tick();
                                              const zf::Label h1010 = it1009.label;
                                              const zf::S t1011 = it1009.target;
                                              const zf::Path hp1095 = zf::Path::one(h1010);
                                              const zf::Path p1096 = zf::Path::cat(p1094, hp1095);
                                              zf::S s1014;
                                              {
                                                zf::Acc acc1018(st);
                                                for (zf::Arcs it1015(st, t1011); it1015.next();) {
                                                rt.tick();
                                                const zf::Label h1016 = it1015.label;
                                                const zf::S t1017 = it1015.target;
                                                const zf::Path hp1097 = zf::Path::one(h1016);
                                                const zf::Path p1098 = zf::Path::cat(p1096, hp1097);
                                                zf::S s1020;
                                                {
                                                zf::Acc acc1024(st);
                                                for (zf::Arcs it1021(st, t1017); it1021.next();) {
                                                rt.tick();
                                                const zf::Label h1022 = it1021.label;
                                                const zf::S t1023 = it1021.target;
                                                const zf::Path hp1099 = zf::Path::one(h1022);
                                                const zf::Path p1100 = zf::Path::cat(p1098, hp1099);
                                                const zf::Path p1101 = zf::Path::cat(p1085, p1100);
                                                const zf::S s1102 = zf::mat(st, zf::single(st, p1101));
                                                const zf::S s1103 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s1102), zf::base(L1)))))))))))))))))))))))))))))))))));
                                                const zf::S s1105 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s1102), zf::base(L2)))))))))))))))))))))))))))))))))));
                                                const zf::S s1107 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s1102), zf::base(L3)))))))))))))))))))))))))))))))))));
                                                const zf::S s1109 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s1102), zf::base(L4)))))))))))))))))))))))))))))))))));
                                                const zf::S s1111 = st.unwrap(q946, p1101);
                                                zf::S s1026;
                                                {
                                                zf::Acc acc1030(st);
                                                for (zf::Arcs it1027(st, t1023); it1027.next();) {
                                                rt.tick();
                                                const zf::Label h1028 = it1027.label;
                                                const zf::S t1029 = it1027.target;
                                                const zf::Path hp1063 = zf::Path::one(h1028);
                                                zf::S s1032;
                                                {
                                                zf::Acc acc1036(st);
                                                for (zf::Arcs it1033(st, t1029); it1033.next();) {
                                                rt.tick();
                                                const zf::Label h1034 = it1033.label;
                                                const zf::S t1035 = it1033.target;
                                                const zf::Path hp1064 = zf::Path::one(h1034);
                                                const zf::Path p1065 = zf::Path::cat(hp1063, hp1064);
                                                zf::S s1038;
                                                {
                                                zf::Acc acc1042(st);
                                                for (zf::Arcs it1039(st, t1035); it1039.next();) {
                                                rt.tick();
                                                const zf::Label h1040 = it1039.label;
                                                const zf::S t1041 = it1039.target;
                                                const zf::Path hp1066 = zf::Path::one(h1040);
                                                const zf::Path p1067 = zf::Path::cat(p1065, hp1066);
                                                zf::S s1044;
                                                {
                                                zf::Acc acc1048(st);
                                                for (zf::Arcs it1045(st, t1041); it1045.next();) {
                                                rt.tick();
                                                const zf::Label h1046 = it1045.label;
                                                const zf::S t1047 = it1045.target;
                                                const zf::Path hp1068 = zf::Path::one(h1046);
                                                const zf::Path p1069 = zf::Path::cat(p1067, hp1068);
                                                zf::S s1050;
                                                {
                                                zf::Acc acc1054(st);
                                                for (zf::Arcs it1051(st, t1047); it1051.next();) {
                                                rt.tick();
                                                const zf::Label h1052 = it1051.label;
                                                const zf::S t1053 = it1051.target;
                                                const zf::Path hp1070 = zf::Path::one(h1052);
                                                const zf::Path p1071 = zf::Path::cat(p1069, hp1070);
                                                zf::S s1056;
                                                {
                                                zf::Acc acc1060(st);
                                                for (zf::Arcs it1057(st, t1053); it1057.next();) {
                                                rt.tick();
                                                const zf::Label h1058 = it1057.label;
                                                const zf::S t1059 = it1057.target;
                                                const zf::Path hp1072 = zf::Path::one(h1058);
                                                const zf::Path p1073 = zf::Path::cat(p1071, hp1072);
                                                const zf::S s6155 = f1115(rt, t1059, p1073, s1103, s1105, s1107, s1109, s1111, p1101, q946);
                                                const zf::S r1061 = s6155;
                                                acc1060.add(r1061);
                                                }
                                                s1056 = acc1060.done();
                                                }
                                                const zf::S r1055 = s1056;
                                                acc1054.add(r1055);
                                                }
                                                s1050 = acc1054.done();
                                                }
                                                const zf::S r1049 = s1050;
                                                acc1048.add(r1049);
                                                }
                                                s1044 = acc1048.done();
                                                }
                                                const zf::S r1043 = s1044;
                                                acc1042.add(r1043);
                                                }
                                                s1038 = acc1042.done();
                                                }
                                                const zf::S r1037 = s1038;
                                                acc1036.add(r1037);
                                                }
                                                s1032 = acc1036.done();
                                                }
                                                const zf::S r1031 = s1032;
                                                acc1030.add(r1031);
                                                }
                                                s1026 = acc1030.done();
                                                }
                                                const zf::S r1025 = s1026;
                                                acc1024.add(r1025);
                                                }
                                                s1020 = acc1024.done();
                                                }
                                                const zf::S r1019 = s1020;
                                                acc1018.add(r1019);
                                                }
                                                s1014 = acc1018.done();
                                              }
                                              const zf::S r1013 = s1014;
                                              acc1012.add(r1013);
                                            }
                                            s1008 = acc1012.done();
                                          }
                                          const zf::S r1007 = s1008;
                                          acc1006.add(r1007);
                                        }
                                        s1002 = acc1006.done();
                                      }
                                      const zf::S r1001 = s1002;
                                      acc1000.add(r1001);
                                    }
                                    s996 = acc1000.done();
                                  }
                                  const zf::S r995 = s996;
                                  acc994.add(r995);
                                }
                                s990 = acc994.done();
                              }
                              const zf::S r989 = s990;
                              acc988.add(r989);
                            }
                            s984 = acc988.done();
                          }
                          const zf::S r983 = s984;
                          acc982.add(r983);
                        }
                        s978 = acc982.done();
                      }
                      const zf::S r977 = s978;
                      acc976.add(r977);
                    }
                    s972 = acc976.done();
                  }
                  const zf::S r971 = s972;
                  acc970.add(r971);
                }
                s966 = acc970.done();
              }
              const zf::S r965 = s966;
              acc964.add(r965);
            }
            s960 = acc964.done();
          }
          const zf::S r959 = s960;
          acc958.add(r959);
        }
        s954 = acc958.done();
      }
      const zf::S r953 = s954;
      acc952.add(r953);
    }
    s948 = acc952.done();
  }
  return s948;
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 1);
  L2 = rt.st.lit(L2d, L2e, 1);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 1);
  L5 = rt.st.lit(L5d, L5e, 16);
  L6 = rt.st.lit(L6d, L6e, 4);
  L7 = rt.st.lit(L7d, L7e, 1);
  L8 = rt.st.lit(L8d, L8e, 1);
  L9 = rt.st.lit(L9d, L9e, 1);
  L10 = rt.st.lit(L10d, L10e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s158;
  {
    zf::Acc acc162(st);
    for (zf::Arcs it159(st, L5); it159.next();) {
      rt.tick();
      const zf::Label h160 = it159.label;
      const zf::S t161 = it159.target;
      const zf::Path hp287 = zf::Path::one(h160);
      zf::S s164;
      {
        zf::Acc acc168(st);
        for (zf::Arcs it165(st, t161); it165.next();) {
          rt.tick();
          const zf::Label h166 = it165.label;
          const zf::S t167 = it165.target;
          const zf::Path hp288 = zf::Path::one(h166);
          const zf::Path p289 = zf::Path::cat(hp287, hp288);
          zf::S s170;
          {
            zf::Acc acc174(st);
            for (zf::Arcs it171(st, t167); it171.next();) {
              rt.tick();
              const zf::Label h172 = it171.label;
              const zf::S t173 = it171.target;
              const zf::Path hp290 = zf::Path::one(h172);
              const zf::Path p291 = zf::Path::cat(p289, hp290);
              zf::S s176;
              {
                zf::Acc acc180(st);
                for (zf::Arcs it177(st, t173); it177.next();) {
                  rt.tick();
                  const zf::Label h178 = it177.label;
                  const zf::S t179 = it177.target;
                  const zf::Path hp292 = zf::Path::one(h178);
                  const zf::Path p293 = zf::Path::cat(p291, hp292);
                  zf::S s182;
                  {
                    zf::Acc acc186(st);
                    for (zf::Arcs it183(st, t179); it183.next();) {
                      rt.tick();
                      const zf::Label h184 = it183.label;
                      const zf::S t185 = it183.target;
                      const zf::Path hp294 = zf::Path::one(h184);
                      const zf::Path p295 = zf::Path::cat(p293, hp294);
                      zf::S s188;
                      {
                        zf::Acc acc192(st);
                        for (zf::Arcs it189(st, t185); it189.next();) {
                          rt.tick();
                          const zf::Label h190 = it189.label;
                          const zf::S t191 = it189.target;
                          const zf::Path hp296 = zf::Path::one(h190);
                          const zf::Path p297 = zf::Path::cat(p295, hp296);
                          zf::S s194;
                          {
                            zf::Acc acc198(st);
                            for (zf::Arcs it195(st, t191); it195.next();) {
                              rt.tick();
                              const zf::Label h196 = it195.label;
                              const zf::S t197 = it195.target;
                              const zf::Path hp298 = zf::Path::one(h196);
                              const zf::Path p299 = zf::Path::cat(p297, hp298);
                              zf::S s200;
                              {
                                zf::Acc acc204(st);
                                for (zf::Arcs it201(st, t197); it201.next();) {
                                  rt.tick();
                                  const zf::Label h202 = it201.label;
                                  const zf::S t203 = it201.target;
                                  const zf::Path hp300 = zf::Path::one(h202);
                                  const zf::Path p301 = zf::Path::cat(p299, hp300);
                                  zf::S s206;
                                  {
                                    zf::Acc acc210(st);
                                    for (zf::Arcs it207(st, t203); it207.next();) {
                                      rt.tick();
                                      const zf::Label h208 = it207.label;
                                      const zf::S t209 = it207.target;
                                      const zf::Path hp302 = zf::Path::one(h208);
                                      zf::S s212;
                                      {
                                        zf::Acc acc216(st);
                                        for (zf::Arcs it213(st, t209); it213.next();) {
                                          rt.tick();
                                          const zf::Label h214 = it213.label;
                                          const zf::S t215 = it213.target;
                                          const zf::Path hp303 = zf::Path::one(h214);
                                          const zf::Path p304 = zf::Path::cat(hp302, hp303);
                                          zf::S s218;
                                          {
                                            zf::Acc acc222(st);
                                            for (zf::Arcs it219(st, t215); it219.next();) {
                                              rt.tick();
                                              const zf::Label h220 = it219.label;
                                              const zf::S t221 = it219.target;
                                              const zf::Path hp305 = zf::Path::one(h220);
                                              const zf::Path p306 = zf::Path::cat(p304, hp305);
                                              zf::S s224;
                                              {
                                                zf::Acc acc228(st);
                                                for (zf::Arcs it225(st, t221); it225.next();) {
                                                rt.tick();
                                                const zf::Label h226 = it225.label;
                                                const zf::S t227 = it225.target;
                                                const zf::Path hp307 = zf::Path::one(h226);
                                                const zf::Path p308 = zf::Path::cat(p306, hp307);
                                                zf::S s230;
                                                {
                                                zf::Acc acc234(st);
                                                for (zf::Arcs it231(st, t227); it231.next();) {
                                                rt.tick();
                                                const zf::Label h232 = it231.label;
                                                const zf::S t233 = it231.target;
                                                const zf::Path hp309 = zf::Path::one(h232);
                                                const zf::Path p310 = zf::Path::cat(p308, hp309);
                                                zf::S s236;
                                                {
                                                zf::Acc acc240(st);
                                                for (zf::Arcs it237(st, t233); it237.next();) {
                                                rt.tick();
                                                const zf::Label h238 = it237.label;
                                                const zf::S t239 = it237.target;
                                                const zf::Path hp311 = zf::Path::one(h238);
                                                const zf::Path p312 = zf::Path::cat(p310, hp311);
                                                zf::S s242;
                                                {
                                                zf::Acc acc246(st);
                                                for (zf::Arcs it243(st, t239); it243.next();) {
                                                rt.tick();
                                                const zf::Label h244 = it243.label;
                                                const zf::S t245 = it243.target;
                                                const zf::Path hp313 = zf::Path::one(h244);
                                                const zf::Path p314 = zf::Path::cat(p312, hp313);
                                                zf::S s248;
                                                {
                                                zf::Acc acc252(st);
                                                for (zf::Arcs it249(st, t245); it249.next();) {
                                                rt.tick();
                                                const zf::Label h250 = it249.label;
                                                const zf::S t251 = it249.target;
                                                const zf::Path hp315 = zf::Path::one(h250);
                                                const zf::Path p316 = zf::Path::cat(p314, hp315);
                                                const zf::Path p317 = zf::Path::cat(p301, p316);
                                                zf::S s254;
                                                {
                                                zf::Acc acc258(st);
                                                for (zf::Arcs it255(st, t251); it255.next();) {
                                                rt.tick();
                                                const zf::Label h256 = it255.label;
                                                const zf::S t257 = it255.target;
                                                const zf::Path hp279 = zf::Path::one(h256);
                                                zf::S s260;
                                                {
                                                zf::Acc acc264(st);
                                                for (zf::Arcs it261(st, t257); it261.next();) {
                                                rt.tick();
                                                const zf::Label h262 = it261.label;
                                                const zf::S t263 = it261.target;
                                                const zf::Path hp280 = zf::Path::one(h262);
                                                const zf::Path p281 = zf::Path::cat(hp279, hp280);
                                                zf::S s266;
                                                {
                                                zf::Acc acc270(st);
                                                for (zf::Arcs it267(st, t263); it267.next();) {
                                                rt.tick();
                                                const zf::Label h268 = it267.label;
                                                const zf::S t269 = it267.target;
                                                const zf::Path hp282 = zf::Path::one(h268);
                                                const zf::Path p283 = zf::Path::cat(p281, hp282);
                                                zf::S s272;
                                                {
                                                zf::Acc acc276(st);
                                                for (zf::Arcs it273(st, t269); it273.next();) {
                                                rt.tick();
                                                const zf::Label h274 = it273.label;
                                                const zf::S t275 = it273.target;
                                                const zf::Path hp284 = zf::Path::one(h274);
                                                const zf::Path p285 = zf::Path::cat(p283, hp284);
                                                const zf::S s945 = f319(rt, t275, p285, p317);
                                                const zf::S r277 = s945;
                                                acc276.add(r277);
                                                }
                                                s272 = acc276.done();
                                                }
                                                const zf::S r271 = s272;
                                                acc270.add(r271);
                                                }
                                                s266 = acc270.done();
                                                }
                                                const zf::S r265 = s266;
                                                acc264.add(r265);
                                                }
                                                s260 = acc264.done();
                                                }
                                                const zf::S r259 = s260;
                                                acc258.add(r259);
                                                }
                                                s254 = acc258.done();
                                                }
                                                const zf::S r253 = s254;
                                                acc252.add(r253);
                                                }
                                                s248 = acc252.done();
                                                }
                                                const zf::S r247 = s248;
                                                acc246.add(r247);
                                                }
                                                s242 = acc246.done();
                                                }
                                                const zf::S r241 = s242;
                                                acc240.add(r241);
                                                }
                                                s236 = acc240.done();
                                                }
                                                const zf::S r235 = s236;
                                                acc234.add(r235);
                                                }
                                                s230 = acc234.done();
                                                }
                                                const zf::S r229 = s230;
                                                acc228.add(r229);
                                                }
                                                s224 = acc228.done();
                                              }
                                              const zf::S r223 = s224;
                                              acc222.add(r223);
                                            }
                                            s218 = acc222.done();
                                          }
                                          const zf::S r217 = s218;
                                          acc216.add(r217);
                                        }
                                        s212 = acc216.done();
                                      }
                                      const zf::S r211 = s212;
                                      acc210.add(r211);
                                    }
                                    s206 = acc210.done();
                                  }
                                  const zf::S r205 = s206;
                                  acc204.add(r205);
                                }
                                s200 = acc204.done();
                              }
                              const zf::S r199 = s200;
                              acc198.add(r199);
                            }
                            s194 = acc198.done();
                          }
                          const zf::S r193 = s194;
                          acc192.add(r193);
                        }
                        s188 = acc192.done();
                      }
                      const zf::S r187 = s188;
                      acc186.add(r187);
                    }
                    s182 = acc186.done();
                  }
                  const zf::S r181 = s182;
                  acc180.add(r181);
                }
                s176 = acc180.done();
              }
              const zf::S r175 = s176;
              acc174.add(r175);
            }
            s170 = acc174.done();
          }
          const zf::S r169 = s170;
          acc168.add(r169);
        }
        s164 = acc168.done();
      }
      const zf::S r163 = s164;
      acc162.add(r163);
    }
    s158 = acc162.done();
  }
  zf::S s1;
  {
    zf::S cur2 = L0;
    zf::S delta3 = L0;
    for (;;) {
      rt.tick();
      zf::S s5;
      {
        zf::Acc acc9(st);
        for (zf::Arcs it6(st, delta3); it6.next();) {
          rt.tick();
          const zf::Label h7 = it6.label;
          const zf::S t8 = it6.target;
          const zf::Path hp126 = zf::Path::one(h7);
          zf::S s11;
          {
            zf::Acc acc15(st);
            for (zf::Arcs it12(st, t8); it12.next();) {
              rt.tick();
              const zf::Label h13 = it12.label;
              const zf::S t14 = it12.target;
              const zf::Path hp127 = zf::Path::one(h13);
              const zf::Path p128 = zf::Path::cat(hp126, hp127);
              zf::S s17;
              {
                zf::Acc acc21(st);
                for (zf::Arcs it18(st, t14); it18.next();) {
                  rt.tick();
                  const zf::Label h19 = it18.label;
                  const zf::S t20 = it18.target;
                  const zf::Path hp129 = zf::Path::one(h19);
                  const zf::Path p130 = zf::Path::cat(p128, hp129);
                  zf::S s23;
                  {
                    zf::Acc acc27(st);
                    for (zf::Arcs it24(st, t20); it24.next();) {
                      rt.tick();
                      const zf::Label h25 = it24.label;
                      const zf::S t26 = it24.target;
                      const zf::Path hp131 = zf::Path::one(h25);
                      const zf::Path p132 = zf::Path::cat(p130, hp131);
                      zf::S s29;
                      {
                        zf::Acc acc33(st);
                        for (zf::Arcs it30(st, t26); it30.next();) {
                          rt.tick();
                          const zf::Label h31 = it30.label;
                          const zf::S t32 = it30.target;
                          const zf::Path hp133 = zf::Path::one(h31);
                          const zf::Path p134 = zf::Path::cat(p132, hp133);
                          zf::S s35;
                          {
                            zf::Acc acc39(st);
                            for (zf::Arcs it36(st, t32); it36.next();) {
                              rt.tick();
                              const zf::Label h37 = it36.label;
                              const zf::S t38 = it36.target;
                              const zf::Path hp135 = zf::Path::one(h37);
                              const zf::Path p136 = zf::Path::cat(p134, hp135);
                              zf::S s41;
                              {
                                zf::Acc acc45(st);
                                for (zf::Arcs it42(st, t38); it42.next();) {
                                  rt.tick();
                                  const zf::Label h43 = it42.label;
                                  const zf::S t44 = it42.target;
                                  const zf::Path hp137 = zf::Path::one(h43);
                                  const zf::Path p138 = zf::Path::cat(p136, hp137);
                                  zf::S s47;
                                  {
                                    zf::Acc acc51(st);
                                    for (zf::Arcs it48(st, t44); it48.next();) {
                                      rt.tick();
                                      const zf::Label h49 = it48.label;
                                      const zf::S t50 = it48.target;
                                      const zf::Path hp139 = zf::Path::one(h49);
                                      const zf::Path p140 = zf::Path::cat(p138, hp139);
                                      zf::S s53;
                                      {
                                        zf::Acc acc57(st);
                                        for (zf::Arcs it54(st, t50); it54.next();) {
                                          rt.tick();
                                          const zf::Label h55 = it54.label;
                                          const zf::S t56 = it54.target;
                                          const zf::Path hp141 = zf::Path::one(h55);
                                          zf::S s59;
                                          {
                                            zf::Acc acc63(st);
                                            for (zf::Arcs it60(st, t56); it60.next();) {
                                              rt.tick();
                                              const zf::Label h61 = it60.label;
                                              const zf::S t62 = it60.target;
                                              const zf::Path hp142 = zf::Path::one(h61);
                                              const zf::Path p143 = zf::Path::cat(hp141, hp142);
                                              zf::S s65;
                                              {
                                                zf::Acc acc69(st);
                                                for (zf::Arcs it66(st, t62); it66.next();) {
                                                rt.tick();
                                                const zf::Label h67 = it66.label;
                                                const zf::S t68 = it66.target;
                                                const zf::Path hp144 = zf::Path::one(h67);
                                                const zf::Path p145 = zf::Path::cat(p143, hp144);
                                                zf::S s71;
                                                {
                                                zf::Acc acc75(st);
                                                for (zf::Arcs it72(st, t68); it72.next();) {
                                                rt.tick();
                                                const zf::Label h73 = it72.label;
                                                const zf::S t74 = it72.target;
                                                const zf::Path hp146 = zf::Path::one(h73);
                                                const zf::Path p147 = zf::Path::cat(p145, hp146);
                                                zf::S s77;
                                                {
                                                zf::Acc acc81(st);
                                                for (zf::Arcs it78(st, t74); it78.next();) {
                                                rt.tick();
                                                const zf::Label h79 = it78.label;
                                                const zf::S t80 = it78.target;
                                                const zf::Path hp148 = zf::Path::one(h79);
                                                const zf::Path p149 = zf::Path::cat(p147, hp148);
                                                zf::S s83;
                                                {
                                                zf::Acc acc87(st);
                                                for (zf::Arcs it84(st, t80); it84.next();) {
                                                rt.tick();
                                                const zf::Label h85 = it84.label;
                                                const zf::S t86 = it84.target;
                                                const zf::Path hp150 = zf::Path::one(h85);
                                                const zf::Path p151 = zf::Path::cat(p149, hp150);
                                                zf::S s89;
                                                {
                                                zf::Acc acc93(st);
                                                for (zf::Arcs it90(st, t86); it90.next();) {
                                                rt.tick();
                                                const zf::Label h91 = it90.label;
                                                const zf::S t92 = it90.target;
                                                const zf::Path hp152 = zf::Path::one(h91);
                                                const zf::Path p153 = zf::Path::cat(p151, hp152);
                                                zf::S s95;
                                                {
                                                zf::Acc acc99(st);
                                                for (zf::Arcs it96(st, t92); it96.next();) {
                                                rt.tick();
                                                const zf::Label h97 = it96.label;
                                                const zf::S t98 = it96.target;
                                                const zf::Path hp154 = zf::Path::one(h97);
                                                const zf::Path p155 = zf::Path::cat(p153, hp154);
                                                const zf::Path p156 = zf::Path::cat(p140, p155);
                                                zf::S s101;
                                                {
                                                zf::Acc acc105(st);
                                                for (zf::Arcs it102(st, t98); it102.next();) {
                                                rt.tick();
                                                const zf::Label h103 = it102.label;
                                                const zf::S t104 = it102.target;
                                                const zf::Path hp120 = zf::Path::one(h103);
                                                zf::S s107;
                                                {
                                                zf::Acc acc111(st);
                                                for (zf::Arcs it108(st, t104); it108.next();) {
                                                rt.tick();
                                                const zf::Label h109 = it108.label;
                                                const zf::S t110 = it108.target;
                                                const zf::Path hp121 = zf::Path::one(h109);
                                                const zf::Path p122 = zf::Path::cat(hp120, hp121);
                                                zf::S s113;
                                                {
                                                zf::Acc acc117(st);
                                                for (zf::Arcs it114(st, t110); it114.next();) {
                                                rt.tick();
                                                const zf::Label h115 = it114.label;
                                                const zf::S t116 = it114.target;
                                                const zf::Path hp123 = zf::Path::one(h115);
                                                const zf::Path p124 = zf::Path::cat(p122, hp123);
                                                const zf::S s6156 = f947(rt, t116, p124, p156, s158);
                                                const zf::S r118 = s6156;
                                                acc117.add(r118);
                                                }
                                                s113 = acc117.done();
                                                }
                                                const zf::S r112 = s113;
                                                acc111.add(r112);
                                                }
                                                s107 = acc111.done();
                                                }
                                                const zf::S r106 = s107;
                                                acc105.add(r106);
                                                }
                                                s101 = acc105.done();
                                                }
                                                const zf::S r100 = s101;
                                                acc99.add(r100);
                                                }
                                                s95 = acc99.done();
                                                }
                                                const zf::S r94 = s95;
                                                acc93.add(r94);
                                                }
                                                s89 = acc93.done();
                                                }
                                                const zf::S r88 = s89;
                                                acc87.add(r88);
                                                }
                                                s83 = acc87.done();
                                                }
                                                const zf::S r82 = s83;
                                                acc81.add(r82);
                                                }
                                                s77 = acc81.done();
                                                }
                                                const zf::S r76 = s77;
                                                acc75.add(r76);
                                                }
                                                s71 = acc75.done();
                                                }
                                                const zf::S r70 = s71;
                                                acc69.add(r70);
                                                }
                                                s65 = acc69.done();
                                              }
                                              const zf::S r64 = s65;
                                              acc63.add(r64);
                                            }
                                            s59 = acc63.done();
                                          }
                                          const zf::S r58 = s59;
                                          acc57.add(r58);
                                        }
                                        s53 = acc57.done();
                                      }
                                      const zf::S r52 = s53;
                                      acc51.add(r52);
                                    }
                                    s47 = acc51.done();
                                  }
                                  const zf::S r46 = s47;
                                  acc45.add(r46);
                                }
                                s41 = acc45.done();
                              }
                              const zf::S r40 = s41;
                              acc39.add(r40);
                            }
                            s35 = acc39.done();
                          }
                          const zf::S r34 = s35;
                          acc33.add(r34);
                        }
                        s29 = acc33.done();
                      }
                      const zf::S r28 = s29;
                      acc27.add(r28);
                    }
                    s23 = acc27.done();
                  }
                  const zf::S r22 = s23;
                  acc21.add(r22);
                }
                s17 = acc21.done();
              }
              const zf::S r16 = s17;
              acc15.add(r16);
            }
            s11 = acc15.done();
          }
          const zf::S r10 = s11;
          acc9.add(r10);
        }
        s5 = acc9.done();
      }
      const zf::S step4 = zf::mat(st, zf::uni(zf::base(delta3), zf::base(s5)));
      delta3 = st.sub(step4, cur2);
      if (delta3 == zf::kEmpty) break;
      cur2 = st.uni(cur2, delta3);
    }
    s1 = cur2;
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"be239a1653adecdf00d3", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
