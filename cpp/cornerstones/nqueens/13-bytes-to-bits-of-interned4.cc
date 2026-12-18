// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 34e0feee93e4bbc2e828
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2};
static const zf::Path K1{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1};
static const zf::Path K2{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1};
static const zf::Path K3{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2};
static const zf::Label L0d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1};
static const uint32_t L0e[] = {32, 64, 96, 128};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1};
static const uint32_t L1e[] = {64, 128, 192, 256, 320, 384, 448, 512, 576, 640};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1};
static const uint32_t L2e[] = {96, 192, 288, 384, 480, 576, 672, 768, 864, 960, 1056, 1152, 1248, 1344, 1440, 1536};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L3e[] = {96, 192, 288, 384, 480, 576, 672, 768, 864, 960};
static zf::S L3 = zf::kEmpty;
static zf::S f165(zf::Rt& rt, zf::S q124, const zf::Path& q132, const zf::Path& q164);
static zf::S f599(zf::Rt& rt, zf::S q545, const zf::Path& q553, const zf::Path& q589, const zf::Path& q598);
static zf::S f1049(zf::Rt& rt, zf::S q987, const zf::Path& q1026, const zf::Path& q1028, zf::S q1029, zf::S q1030, const zf::Path& q1047, const zf::Path& q1048);
static zf::S f872(zf::Rt& rt, zf::S q829, const zf::Path& q843, zf::S q844, zf::S q845, const zf::Path& q871);
static zf::S f712(zf::Rt& rt, zf::S q384, const zf::Path& q392, const zf::Path& q424, zf::S q711);
static zf::S f1445(zf::Rt& rt, zf::S q1391, const zf::Path& q1399, const zf::Path& q1435, const zf::Path& q1444);
static zf::S f2039(zf::Rt& rt, zf::S q1989, const zf::Path& q2015, const zf::Path& q2020, const zf::Path& q2021, zf::S q2022, zf::S q2023, const zf::Path& q2038);
static zf::S f1872(zf::Rt& rt, zf::S q1830, const zf::Path& q1834, const zf::Path& q1869, const zf::Path& q1870, zf::S q1871);
static zf::S f1715(zf::Rt& rt, zf::S q1673, const zf::Path& q1687, const zf::Path& q1713, zf::S q1714);
static zf::S f1558(zf::Rt& rt, zf::S q1230, const zf::Path& q1238, const zf::Path& q1270, zf::S q1557);
static zf::S f2553(zf::Rt& rt, zf::S q2499, const zf::Path& q2507, const zf::Path& q2543, const zf::Path& q2552);
static zf::S f3467(zf::Rt& rt, zf::S q3413, const zf::Path& q3451, const zf::Path& q3454, const zf::Path& q3463, zf::S q3464, zf::S q3465, const zf::Path& q3466);
static zf::S f3298(zf::Rt& rt, zf::S q3254, zf::S q3255, zf::S q3256, const zf::Path& q3297);
static zf::S f3138(zf::Rt& rt, zf::S q3095, const zf::Path& q3105, const zf::Path& q3121, const zf::Path& q3136, zf::S q3137);
static zf::S f2980(zf::Rt& rt, zf::S q2938, const zf::Path& q2942, const zf::Path& q2977, const zf::Path& q2978, zf::S q2979);
static zf::S f2823(zf::Rt& rt, zf::S q2781, const zf::Path& q2795, const zf::Path& q2821, zf::S q2822);
static zf::S f2666(zf::Rt& rt, zf::S q2338, const zf::Path& q2346, const zf::Path& q2378, zf::S q2665);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S f3772(zf::Rt& rt, zf::S q3716, const zf::Path& q3724, const zf::Path& q3756, const zf::Path& q3757, zf::S q3759, zf::S q3761, zf::S q3763, zf::S q3765, zf::S q3767, const zf::Path& q3768, const zf::Path& q3769, const zf::Path& q3770, const zf::Path& q3771);
static zf::S f165(zf::Rt& rt, zf::S q124, const zf::Path& q132, const zf::Path& q164) {
  zf::Store& st = rt.st;
  zf::S s166;
  {
    zf::Acc acc170(st);
    for (zf::Arcs it167(st, q124); it167.next();) {
      rt.tick();
      const zf::Label h168 = it167.label;
      const zf::S t169 = it167.target;
      const zf::Path hp238 = zf::Path::one(h168);
      const zf::Path p239 = zf::Path::cat(q132, hp238);
      zf::S s172;
      {
        zf::Acc acc176(st);
        for (zf::Arcs it173(st, t169); it173.next();) {
          rt.tick();
          const zf::Label h174 = it173.label;
          const zf::S t175 = it173.target;
          const zf::Path hp240 = zf::Path::one(h174);
          const zf::Path p241 = zf::Path::cat(p239, hp240);
          zf::S s178;
          {
            zf::Acc acc182(st);
            for (zf::Arcs it179(st, t175); it179.next();) {
              rt.tick();
              const zf::Label h180 = it179.label;
              const zf::S t181 = it179.target;
              const zf::Path hp242 = zf::Path::one(h180);
              const zf::Path p243 = zf::Path::cat(p241, hp242);
              zf::S s184;
              {
                zf::Acc acc188(st);
                for (zf::Arcs it185(st, t181); it185.next();) {
                  rt.tick();
                  const zf::Label h186 = it185.label;
                  const zf::S t187 = it185.target;
                  const zf::Path hp244 = zf::Path::one(h186);
                  const zf::Path p245 = zf::Path::cat(p243, hp244);
                  const zf::Path p246 = zf::Path::cat(q164, p245);
                  zf::S s190;
                  {
                    zf::Acc acc194(st);
                    for (zf::Arcs it191(st, t187); it191.next();) {
                      rt.tick();
                      const zf::Label h192 = it191.label;
                      const zf::S t193 = it191.target;
                      const zf::Path hp247 = zf::Path::one(h192);
                      zf::S s196;
                      {
                        zf::Acc acc200(st);
                        for (zf::Arcs it197(st, t193); it197.next();) {
                          rt.tick();
                          const zf::Label h198 = it197.label;
                          const zf::S t199 = it197.target;
                          const zf::Path hp248 = zf::Path::one(h198);
                          const zf::Path p249 = zf::Path::cat(hp247, hp248);
                          zf::S s202;
                          {
                            zf::Acc acc206(st);
                            for (zf::Arcs it203(st, t199); it203.next();) {
                              rt.tick();
                              const zf::Label h204 = it203.label;
                              const zf::S t205 = it203.target;
                              const zf::Path hp250 = zf::Path::one(h204);
                              const zf::Path p251 = zf::Path::cat(p249, hp250);
                              zf::S s208;
                              {
                                zf::Acc acc212(st);
                                for (zf::Arcs it209(st, t205); it209.next();) {
                                  rt.tick();
                                  const zf::Label h210 = it209.label;
                                  const zf::S t211 = it209.target;
                                  const zf::Path hp252 = zf::Path::one(h210);
                                  const zf::Path p253 = zf::Path::cat(p251, hp252);
                                  zf::S s214;
                                  {
                                    zf::Acc acc218(st);
                                    for (zf::Arcs it215(st, t211); it215.next();) {
                                      rt.tick();
                                      const zf::Label h216 = it215.label;
                                      const zf::S t217 = it215.target;
                                      const zf::Path hp254 = zf::Path::one(h216);
                                      const zf::Path p255 = zf::Path::cat(p253, hp254);
                                      zf::S s220;
                                      {
                                        zf::Acc acc224(st);
                                        for (zf::Arcs it221(st, t217); it221.next();) {
                                          rt.tick();
                                          const zf::Label h222 = it221.label;
                                          const zf::S t223 = it221.target;
                                          const zf::Path hp256 = zf::Path::one(h222);
                                          const zf::Path p257 = zf::Path::cat(p255, hp256);
                                          zf::S s226;
                                          {
                                            zf::Acc acc230(st);
                                            for (zf::Arcs it227(st, t223); it227.next();) {
                                              rt.tick();
                                              const zf::Label h228 = it227.label;
                                              const zf::S t229 = it227.target;
                                              const zf::Path hp258 = zf::Path::one(h228);
                                              const zf::Path p259 = zf::Path::cat(p257, hp258);
                                              zf::S s232;
                                              {
                                                zf::Acc acc236(st);
                                                for (zf::Arcs it233(st, t229); it233.next();) {
                                                rt.tick();
                                                const zf::Label h234 = it233.label;
                                                const zf::S t235 = it233.target;
                                                const zf::Path hp260 = zf::Path::one(h234);
                                                const zf::Path p261 = zf::Path::cat(p259, hp260);
                                                const zf::Path p262 = zf::Path::cat(p246, p261);
                                                const zf::S s263 = r0(rt, p262, K0, K1);
                                                const zf::S r237 = zf::mat(st, zf::wrap(zf::base(s263), p262));
                                                acc236.add(r237);
                                                }
                                                s232 = acc236.done();
                                              }
                                              const zf::S r231 = s232;
                                              acc230.add(r231);
                                            }
                                            s226 = acc230.done();
                                          }
                                          const zf::S r225 = s226;
                                          acc224.add(r225);
                                        }
                                        s220 = acc224.done();
                                      }
                                      const zf::S r219 = s220;
                                      acc218.add(r219);
                                    }
                                    s214 = acc218.done();
                                  }
                                  const zf::S r213 = s214;
                                  acc212.add(r213);
                                }
                                s208 = acc212.done();
                              }
                              const zf::S r207 = s208;
                              acc206.add(r207);
                            }
                            s202 = acc206.done();
                          }
                          const zf::S r201 = s202;
                          acc200.add(r201);
                        }
                        s196 = acc200.done();
                      }
                      const zf::S r195 = s196;
                      acc194.add(r195);
                    }
                    s190 = acc194.done();
                  }
                  const zf::S r189 = s190;
                  acc188.add(r189);
                }
                s184 = acc188.done();
              }
              const zf::S r183 = s184;
              acc182.add(r183);
            }
            s178 = acc182.done();
          }
          const zf::S r177 = s178;
          acc176.add(r177);
        }
        s172 = acc176.done();
      }
      const zf::S r171 = s172;
      acc170.add(r171);
    }
    s166 = acc170.done();
  }
  return s166;
}
static zf::S f599(zf::Rt& rt, zf::S q545, const zf::Path& q553, const zf::Path& q589, const zf::Path& q598) {
  zf::Store& st = rt.st;
  zf::S s600;
  {
    zf::Acc acc604(st);
    for (zf::Arcs it601(st, q545); it601.next();) {
      rt.tick();
      const zf::Label h602 = it601.label;
      const zf::S t603 = it601.target;
      const zf::Path hp672 = zf::Path::one(h602);
      const zf::Path p673 = zf::Path::cat(q553, hp672);
      const zf::Path p698 = zf::Path::cat(q589, hp672);
      zf::S s606;
      {
        zf::Acc acc610(st);
        for (zf::Arcs it607(st, t603); it607.next();) {
          rt.tick();
          const zf::Label h608 = it607.label;
          const zf::S t609 = it607.target;
          const zf::Path hp674 = zf::Path::one(h608);
          const zf::Path p675 = zf::Path::cat(p673, hp674);
          const zf::Path p699 = zf::Path::cat(p698, hp674);
          zf::S s612;
          {
            zf::Acc acc616(st);
            for (zf::Arcs it613(st, t609); it613.next();) {
              rt.tick();
              const zf::Label h614 = it613.label;
              const zf::S t615 = it613.target;
              const zf::Path hp676 = zf::Path::one(h614);
              const zf::Path p677 = zf::Path::cat(p675, hp676);
              const zf::Path p700 = zf::Path::cat(p699, hp676);
              zf::S s618;
              {
                zf::Acc acc622(st);
                for (zf::Arcs it619(st, t615); it619.next();) {
                  rt.tick();
                  const zf::Label h620 = it619.label;
                  const zf::S t621 = it619.target;
                  const zf::Path hp678 = zf::Path::one(h620);
                  const zf::Path p679 = zf::Path::cat(p677, hp678);
                  const zf::Path p680 = zf::Path::cat(q598, p679);
                  const zf::Path p701 = zf::Path::cat(p700, hp678);
                  zf::S s624;
                  {
                    zf::Acc acc628(st);
                    for (zf::Arcs it625(st, t621); it625.next();) {
                      rt.tick();
                      const zf::Label h626 = it625.label;
                      const zf::S t627 = it625.target;
                      const zf::Path hp681 = zf::Path::one(h626);
                      const zf::Path p702 = zf::Path::cat(p701, hp681);
                      zf::S s630;
                      {
                        zf::Acc acc634(st);
                        for (zf::Arcs it631(st, t627); it631.next();) {
                          rt.tick();
                          const zf::Label h632 = it631.label;
                          const zf::S t633 = it631.target;
                          const zf::Path hp682 = zf::Path::one(h632);
                          const zf::Path p683 = zf::Path::cat(hp681, hp682);
                          const zf::Path p703 = zf::Path::cat(p702, hp682);
                          zf::S s636;
                          {
                            zf::Acc acc640(st);
                            for (zf::Arcs it637(st, t633); it637.next();) {
                              rt.tick();
                              const zf::Label h638 = it637.label;
                              const zf::S t639 = it637.target;
                              const zf::Path hp684 = zf::Path::one(h638);
                              const zf::Path p685 = zf::Path::cat(p683, hp684);
                              const zf::Path p704 = zf::Path::cat(p703, hp684);
                              zf::S s642;
                              {
                                zf::Acc acc646(st);
                                for (zf::Arcs it643(st, t639); it643.next();) {
                                  rt.tick();
                                  const zf::Label h644 = it643.label;
                                  const zf::S t645 = it643.target;
                                  const zf::Path hp686 = zf::Path::one(h644);
                                  const zf::Path p687 = zf::Path::cat(p685, hp686);
                                  const zf::Path p705 = zf::Path::cat(p704, hp686);
                                  zf::S s648;
                                  {
                                    zf::Acc acc652(st);
                                    for (zf::Arcs it649(st, t645); it649.next();) {
                                      rt.tick();
                                      const zf::Label h650 = it649.label;
                                      const zf::S t651 = it649.target;
                                      const zf::Path hp688 = zf::Path::one(h650);
                                      const zf::Path p689 = zf::Path::cat(p687, hp688);
                                      const zf::Path p706 = zf::Path::cat(p705, hp688);
                                      zf::S s654;
                                      {
                                        zf::Acc acc658(st);
                                        for (zf::Arcs it655(st, t651); it655.next();) {
                                          rt.tick();
                                          const zf::Label h656 = it655.label;
                                          const zf::S t657 = it655.target;
                                          const zf::Path hp690 = zf::Path::one(h656);
                                          const zf::Path p691 = zf::Path::cat(p689, hp690);
                                          const zf::Path p707 = zf::Path::cat(p706, hp690);
                                          zf::S s660;
                                          {
                                            zf::Acc acc664(st);
                                            for (zf::Arcs it661(st, t657); it661.next();) {
                                              rt.tick();
                                              const zf::Label h662 = it661.label;
                                              const zf::S t663 = it661.target;
                                              const zf::Path hp692 = zf::Path::one(h662);
                                              const zf::Path p693 = zf::Path::cat(p691, hp692);
                                              const zf::Path p708 = zf::Path::cat(p707, hp692);
                                              zf::S s666;
                                              {
                                                zf::Acc acc670(st);
                                                for (zf::Arcs it667(st, t663); it667.next();) {
                                                rt.tick();
                                                const zf::Label h668 = it667.label;
                                                const zf::S t669 = it667.target;
                                                const zf::Path hp694 = zf::Path::one(h668);
                                                const zf::Path p695 = zf::Path::cat(p693, hp694);
                                                const zf::Path p696 = zf::Path::cat(p680, p695);
                                                const zf::S s697 = r0(rt, p696, K2, K1);
                                                const zf::Path p709 = zf::Path::cat(p708, hp694);
                                                const zf::S r671 = zf::mat(st, zf::wrap(zf::base(s697), p709));
                                                acc670.add(r671);
                                                }
                                                s666 = acc670.done();
                                              }
                                              const zf::S r665 = s666;
                                              acc664.add(r665);
                                            }
                                            s660 = acc664.done();
                                          }
                                          const zf::S r659 = s660;
                                          acc658.add(r659);
                                        }
                                        s654 = acc658.done();
                                      }
                                      const zf::S r653 = s654;
                                      acc652.add(r653);
                                    }
                                    s648 = acc652.done();
                                  }
                                  const zf::S r647 = s648;
                                  acc646.add(r647);
                                }
                                s642 = acc646.done();
                              }
                              const zf::S r641 = s642;
                              acc640.add(r641);
                            }
                            s636 = acc640.done();
                          }
                          const zf::S r635 = s636;
                          acc634.add(r635);
                        }
                        s630 = acc634.done();
                      }
                      const zf::S r629 = s630;
                      acc628.add(r629);
                    }
                    s624 = acc628.done();
                  }
                  const zf::S r623 = s624;
                  acc622.add(r623);
                }
                s618 = acc622.done();
              }
              const zf::S r617 = s618;
              acc616.add(r617);
            }
            s612 = acc616.done();
          }
          const zf::S r611 = s612;
          acc610.add(r611);
        }
        s606 = acc610.done();
      }
      const zf::S r605 = s606;
      acc604.add(r605);
    }
    s600 = acc604.done();
  }
  return s600;
}
static zf::S f1049(zf::Rt& rt, zf::S q987, const zf::Path& q1026, const zf::Path& q1028, zf::S q1029, zf::S q1030, const zf::Path& q1047, const zf::Path& q1048) {
  zf::Store& st = rt.st;
  zf::S s1050;
  {
    zf::Acc acc1054(st);
    for (zf::Arcs it1051(st, q987); it1051.next();) {
      rt.tick();
      const zf::Label h1052 = it1051.label;
      const zf::S t1053 = it1051.target;
      const zf::Path hp1086 = zf::Path::one(h1052);
      const zf::Path p1087 = zf::Path::cat(q1026, hp1086);
      const zf::Path p1100 = zf::Path::cat(q1028, hp1086);
      zf::S s1056;
      {
        zf::Acc acc1060(st);
        for (zf::Arcs it1057(st, t1053); it1057.next();) {
          rt.tick();
          const zf::Label h1058 = it1057.label;
          const zf::S t1059 = it1057.target;
          const zf::Path hp1088 = zf::Path::one(h1058);
          const zf::Path p1089 = zf::Path::cat(p1087, hp1088);
          const zf::Path p1101 = zf::Path::cat(p1100, hp1088);
          zf::S s1062;
          {
            zf::Acc acc1066(st);
            for (zf::Arcs it1063(st, t1059); it1063.next();) {
              rt.tick();
              const zf::Label h1064 = it1063.label;
              const zf::S t1065 = it1063.target;
              const zf::Path hp1090 = zf::Path::one(h1064);
              const zf::Path p1091 = zf::Path::cat(p1089, hp1090);
              const zf::Path p1102 = zf::Path::cat(p1101, hp1090);
              zf::S s1068;
              {
                zf::Acc acc1072(st);
                for (zf::Arcs it1069(st, t1065); it1069.next();) {
                  rt.tick();
                  const zf::Label h1070 = it1069.label;
                  const zf::S t1071 = it1069.target;
                  const zf::Path hp1092 = zf::Path::one(h1070);
                  const zf::Path p1093 = zf::Path::cat(p1091, hp1092);
                  const zf::Path p1103 = zf::Path::cat(p1102, hp1092);
                  zf::S s1074;
                  {
                    zf::Acc acc1078(st);
                    for (zf::Arcs it1075(st, t1071); it1075.next();) {
                      rt.tick();
                      const zf::Label h1076 = it1075.label;
                      const zf::S t1077 = it1075.target;
                      const zf::Path hp1094 = zf::Path::one(h1076);
                      const zf::Path p1095 = zf::Path::cat(p1093, hp1094);
                      const zf::Path p1104 = zf::Path::cat(p1103, hp1094);
                      zf::S s1080;
                      {
                        zf::Acc acc1084(st);
                        for (zf::Arcs it1081(st, t1077); it1081.next();) {
                          rt.tick();
                          const zf::Label h1082 = it1081.label;
                          const zf::S t1083 = it1081.target;
                          const zf::Path hp1096 = zf::Path::one(h1082);
                          const zf::Path p1097 = zf::Path::cat(p1095, hp1096);
                          const zf::S s1098 = st.unwrap(q1029, p1097);
                          const zf::S s1099 = zf::mat(st, zf::uni(zf::base(s1098), zf::base(q1030)));
                          const zf::Path p1105 = zf::Path::cat(p1104, hp1096);
                          const zf::Path p1106 = zf::Path::cat(q1047, p1105);
                          const zf::Path p1107 = zf::Path::cat(p1106, q1048);
                          const zf::S r1085 = zf::mat(st, zf::wrap(zf::base(s1099), p1107));
                          acc1084.add(r1085);
                        }
                        s1080 = acc1084.done();
                      }
                      const zf::S r1079 = s1080;
                      acc1078.add(r1079);
                    }
                    s1074 = acc1078.done();
                  }
                  const zf::S r1073 = s1074;
                  acc1072.add(r1073);
                }
                s1068 = acc1072.done();
              }
              const zf::S r1067 = s1068;
              acc1066.add(r1067);
            }
            s1062 = acc1066.done();
          }
          const zf::S r1061 = s1062;
          acc1060.add(r1061);
        }
        s1056 = acc1060.done();
      }
      const zf::S r1055 = s1056;
      acc1054.add(r1055);
    }
    s1050 = acc1054.done();
  }
  return s1050;
}
static zf::S f872(zf::Rt& rt, zf::S q829, const zf::Path& q843, zf::S q844, zf::S q845, const zf::Path& q871) {
  zf::Store& st = rt.st;
  zf::S s873;
  {
    zf::Acc acc877(st);
    for (zf::Arcs it874(st, q829); it874.next();) {
      rt.tick();
      const zf::Label h875 = it874.label;
      const zf::S t876 = it874.target;
      const zf::Path hp988 = zf::Path::one(h875);
      const zf::Path p989 = zf::Path::cat(q843, hp988);
      zf::S s879;
      {
        zf::Acc acc883(st);
        for (zf::Arcs it880(st, t876); it880.next();) {
          rt.tick();
          const zf::Label h881 = it880.label;
          const zf::S t882 = it880.target;
          const zf::Path hp990 = zf::Path::one(h881);
          const zf::Path p991 = zf::Path::cat(p989, hp990);
          zf::S s885;
          {
            zf::Acc acc889(st);
            for (zf::Arcs it886(st, t882); it886.next();) {
              rt.tick();
              const zf::Label h887 = it886.label;
              const zf::S t888 = it886.target;
              const zf::Path hp992 = zf::Path::one(h887);
              const zf::Path p993 = zf::Path::cat(p991, hp992);
              const zf::Path p1031 = zf::Path::cat(hp990, hp992);
              zf::S s891;
              {
                zf::Acc acc895(st);
                for (zf::Arcs it892(st, t888); it892.next();) {
                  rt.tick();
                  const zf::Label h893 = it892.label;
                  const zf::S t894 = it892.target;
                  const zf::Path hp994 = zf::Path::one(h893);
                  const zf::Path p995 = zf::Path::cat(p993, hp994);
                  const zf::Path p1032 = zf::Path::cat(p1031, hp994);
                  zf::S s897;
                  {
                    zf::Acc acc901(st);
                    for (zf::Arcs it898(st, t894); it898.next();) {
                      rt.tick();
                      const zf::Label h899 = it898.label;
                      const zf::S t900 = it898.target;
                      const zf::Path hp996 = zf::Path::one(h899);
                      const zf::Path p997 = zf::Path::cat(p995, hp996);
                      const zf::Path p1033 = zf::Path::cat(p1032, hp996);
                      zf::S s903;
                      {
                        zf::Acc acc907(st);
                        for (zf::Arcs it904(st, t900); it904.next();) {
                          rt.tick();
                          const zf::Label h905 = it904.label;
                          const zf::S t906 = it904.target;
                          const zf::Path hp998 = zf::Path::one(h905);
                          const zf::Path p999 = zf::Path::cat(p997, hp998);
                          const zf::Path p1034 = zf::Path::cat(p1033, hp998);
                          zf::S s909;
                          {
                            zf::Acc acc913(st);
                            for (zf::Arcs it910(st, t906); it910.next();) {
                              rt.tick();
                              const zf::Label h911 = it910.label;
                              const zf::S t912 = it910.target;
                              const zf::Path hp1000 = zf::Path::one(h911);
                              const zf::Path p1001 = zf::Path::cat(p999, hp1000);
                              const zf::Path p1035 = zf::Path::cat(p1034, hp1000);
                              zf::S s915;
                              {
                                zf::Acc acc919(st);
                                for (zf::Arcs it916(st, t912); it916.next();) {
                                  rt.tick();
                                  const zf::Label h917 = it916.label;
                                  const zf::S t918 = it916.target;
                                  const zf::Path hp1002 = zf::Path::one(h917);
                                  const zf::Path p1003 = zf::Path::cat(p1001, hp1002);
                                  const zf::Path p1036 = zf::Path::cat(p1035, hp1002);
                                  zf::S s921;
                                  {
                                    zf::Acc acc925(st);
                                    for (zf::Arcs it922(st, t918); it922.next();) {
                                      rt.tick();
                                      const zf::Label h923 = it922.label;
                                      const zf::S t924 = it922.target;
                                      const zf::Path hp1004 = zf::Path::one(h923);
                                      const zf::Path p1005 = zf::Path::cat(p1003, hp1004);
                                      const zf::Path p1037 = zf::Path::cat(p1036, hp1004);
                                      const zf::Path p1038 = zf::Path::cat(p989, p1037);
                                      zf::S s927;
                                      {
                                        zf::Acc acc931(st);
                                        for (zf::Arcs it928(st, t924); it928.next();) {
                                          rt.tick();
                                          const zf::Label h929 = it928.label;
                                          const zf::S t930 = it928.target;
                                          const zf::Path hp1006 = zf::Path::one(h929);
                                          const zf::Path p1007 = zf::Path::cat(p1005, hp1006);
                                          zf::S s933;
                                          {
                                            zf::Acc acc937(st);
                                            for (zf::Arcs it934(st, t930); it934.next();) {
                                              rt.tick();
                                              const zf::Label h935 = it934.label;
                                              const zf::S t936 = it934.target;
                                              const zf::Path hp1008 = zf::Path::one(h935);
                                              const zf::Path p1009 = zf::Path::cat(p1007, hp1008);
                                              const zf::Path p1039 = zf::Path::cat(hp1006, hp1008);
                                              zf::S s939;
                                              {
                                                zf::Acc acc943(st);
                                                for (zf::Arcs it940(st, t936); it940.next();) {
                                                rt.tick();
                                                const zf::Label h941 = it940.label;
                                                const zf::S t942 = it940.target;
                                                const zf::Path hp1010 = zf::Path::one(h941);
                                                const zf::Path p1011 = zf::Path::cat(p1009, hp1010);
                                                const zf::Path p1040 = zf::Path::cat(p1039, hp1010);
                                                zf::S s945;
                                                {
                                                zf::Acc acc949(st);
                                                for (zf::Arcs it946(st, t942); it946.next();) {
                                                rt.tick();
                                                const zf::Label h947 = it946.label;
                                                const zf::S t948 = it946.target;
                                                const zf::Path hp1012 = zf::Path::one(h947);
                                                const zf::Path p1013 = zf::Path::cat(p1011, hp1012);
                                                const zf::Path p1041 = zf::Path::cat(p1040, hp1012);
                                                zf::S s951;
                                                {
                                                zf::Acc acc955(st);
                                                for (zf::Arcs it952(st, t948); it952.next();) {
                                                rt.tick();
                                                const zf::Label h953 = it952.label;
                                                const zf::S t954 = it952.target;
                                                const zf::Path hp1014 = zf::Path::one(h953);
                                                const zf::Path p1015 = zf::Path::cat(p1013, hp1014);
                                                const zf::Path p1042 = zf::Path::cat(p1041, hp1014);
                                                zf::S s957;
                                                {
                                                zf::Acc acc961(st);
                                                for (zf::Arcs it958(st, t954); it958.next();) {
                                                rt.tick();
                                                const zf::Label h959 = it958.label;
                                                const zf::S t960 = it958.target;
                                                const zf::Path hp1016 = zf::Path::one(h959);
                                                const zf::Path p1017 = zf::Path::cat(p1015, hp1016);
                                                const zf::Path p1043 = zf::Path::cat(p1042, hp1016);
                                                zf::S s963;
                                                {
                                                zf::Acc acc967(st);
                                                for (zf::Arcs it964(st, t960); it964.next();) {
                                                rt.tick();
                                                const zf::Label h965 = it964.label;
                                                const zf::S t966 = it964.target;
                                                const zf::Path hp1018 = zf::Path::one(h965);
                                                const zf::Path p1019 = zf::Path::cat(p1017, hp1018);
                                                const zf::Path p1044 = zf::Path::cat(p1043, hp1018);
                                                zf::S s969;
                                                {
                                                zf::Acc acc973(st);
                                                for (zf::Arcs it970(st, t966); it970.next();) {
                                                rt.tick();
                                                const zf::Label h971 = it970.label;
                                                const zf::S t972 = it970.target;
                                                const zf::Path hp1020 = zf::Path::one(h971);
                                                const zf::Path p1021 = zf::Path::cat(p1019, hp1020);
                                                const zf::Path p1045 = zf::Path::cat(p1044, hp1020);
                                                const zf::Path p1046 = zf::Path::cat(p1038, p1045);
                                                zf::S s975;
                                                {
                                                zf::Acc acc979(st);
                                                for (zf::Arcs it976(st, t972); it976.next();) {
                                                rt.tick();
                                                const zf::Label h977 = it976.label;
                                                const zf::S t978 = it976.target;
                                                const zf::Path hp1022 = zf::Path::one(h977);
                                                const zf::Path p1023 = zf::Path::cat(p1021, hp1022);
                                                zf::S s981;
                                                {
                                                zf::Acc acc985(st);
                                                for (zf::Arcs it982(st, t978); it982.next();) {
                                                rt.tick();
                                                const zf::Label h983 = it982.label;
                                                const zf::S t984 = it982.target;
                                                const zf::Path hp1024 = zf::Path::one(h983);
                                                const zf::Path p1025 = zf::Path::cat(p1023, hp1024);
                                                const zf::Path p1027 = zf::Path::cat(hp1022, hp1024);
                                                const zf::S s1108 = f1049(rt, t984, p1025, p1027, q844, q845, p1046, q871);
                                                const zf::S r986 = s1108;
                                                acc985.add(r986);
                                                }
                                                s981 = acc985.done();
                                                }
                                                const zf::S r980 = s981;
                                                acc979.add(r980);
                                                }
                                                s975 = acc979.done();
                                                }
                                                const zf::S r974 = s975;
                                                acc973.add(r974);
                                                }
                                                s969 = acc973.done();
                                                }
                                                const zf::S r968 = s969;
                                                acc967.add(r968);
                                                }
                                                s963 = acc967.done();
                                                }
                                                const zf::S r962 = s963;
                                                acc961.add(r962);
                                                }
                                                s957 = acc961.done();
                                                }
                                                const zf::S r956 = s957;
                                                acc955.add(r956);
                                                }
                                                s951 = acc955.done();
                                                }
                                                const zf::S r950 = s951;
                                                acc949.add(r950);
                                                }
                                                s945 = acc949.done();
                                                }
                                                const zf::S r944 = s945;
                                                acc943.add(r944);
                                                }
                                                s939 = acc943.done();
                                              }
                                              const zf::S r938 = s939;
                                              acc937.add(r938);
                                            }
                                            s933 = acc937.done();
                                          }
                                          const zf::S r932 = s933;
                                          acc931.add(r932);
                                        }
                                        s927 = acc931.done();
                                      }
                                      const zf::S r926 = s927;
                                      acc925.add(r926);
                                    }
                                    s921 = acc925.done();
                                  }
                                  const zf::S r920 = s921;
                                  acc919.add(r920);
                                }
                                s915 = acc919.done();
                              }
                              const zf::S r914 = s915;
                              acc913.add(r914);
                            }
                            s909 = acc913.done();
                          }
                          const zf::S r908 = s909;
                          acc907.add(r908);
                        }
                        s903 = acc907.done();
                      }
                      const zf::S r902 = s903;
                      acc901.add(r902);
                    }
                    s897 = acc901.done();
                  }
                  const zf::S r896 = s897;
                  acc895.add(r896);
                }
                s891 = acc895.done();
              }
              const zf::S r890 = s891;
              acc889.add(r890);
            }
            s885 = acc889.done();
          }
          const zf::S r884 = s885;
          acc883.add(r884);
        }
        s879 = acc883.done();
      }
      const zf::S r878 = s879;
      acc877.add(r878);
    }
    s873 = acc877.done();
  }
  return s873;
}
static zf::S f712(zf::Rt& rt, zf::S q384, const zf::Path& q392, const zf::Path& q424, zf::S q711) {
  zf::Store& st = rt.st;
  zf::S s713;
  {
    zf::Acc acc717(st);
    for (zf::Arcs it714(st, q384); it714.next();) {
      rt.tick();
      const zf::Label h715 = it714.label;
      const zf::S t716 = it714.target;
      const zf::Path hp846 = zf::Path::one(h715);
      const zf::Path p847 = zf::Path::cat(q392, hp846);
      zf::S s719;
      {
        zf::Acc acc723(st);
        for (zf::Arcs it720(st, t716); it720.next();) {
          rt.tick();
          const zf::Label h721 = it720.label;
          const zf::S t722 = it720.target;
          const zf::Path hp848 = zf::Path::one(h721);
          const zf::Path p849 = zf::Path::cat(p847, hp848);
          zf::S s725;
          {
            zf::Acc acc729(st);
            for (zf::Arcs it726(st, t722); it726.next();) {
              rt.tick();
              const zf::Label h727 = it726.label;
              const zf::S t728 = it726.target;
              const zf::Path hp850 = zf::Path::one(h727);
              const zf::Path p851 = zf::Path::cat(p849, hp850);
              zf::S s731;
              {
                zf::Acc acc735(st);
                for (zf::Arcs it732(st, t728); it732.next();) {
                  rt.tick();
                  const zf::Label h733 = it732.label;
                  const zf::S t734 = it732.target;
                  const zf::Path hp852 = zf::Path::one(h733);
                  const zf::Path p853 = zf::Path::cat(p851, hp852);
                  const zf::Path p854 = zf::Path::cat(q424, p853);
                  zf::S s737;
                  {
                    zf::Acc acc741(st);
                    for (zf::Arcs it738(st, t734); it738.next();) {
                      rt.tick();
                      const zf::Label h739 = it738.label;
                      const zf::S t740 = it738.target;
                      const zf::Path hp855 = zf::Path::one(h739);
                      zf::S s743;
                      {
                        zf::Acc acc747(st);
                        for (zf::Arcs it744(st, t740); it744.next();) {
                          rt.tick();
                          const zf::Label h745 = it744.label;
                          const zf::S t746 = it744.target;
                          const zf::Path hp856 = zf::Path::one(h745);
                          const zf::Path p857 = zf::Path::cat(hp855, hp856);
                          zf::S s749;
                          {
                            zf::Acc acc753(st);
                            for (zf::Arcs it750(st, t746); it750.next();) {
                              rt.tick();
                              const zf::Label h751 = it750.label;
                              const zf::S t752 = it750.target;
                              const zf::Path hp858 = zf::Path::one(h751);
                              const zf::Path p859 = zf::Path::cat(p857, hp858);
                              zf::S s755;
                              {
                                zf::Acc acc759(st);
                                for (zf::Arcs it756(st, t752); it756.next();) {
                                  rt.tick();
                                  const zf::Label h757 = it756.label;
                                  const zf::S t758 = it756.target;
                                  const zf::Path hp860 = zf::Path::one(h757);
                                  const zf::Path p861 = zf::Path::cat(p859, hp860);
                                  zf::S s761;
                                  {
                                    zf::Acc acc765(st);
                                    for (zf::Arcs it762(st, t758); it762.next();) {
                                      rt.tick();
                                      const zf::Label h763 = it762.label;
                                      const zf::S t764 = it762.target;
                                      const zf::Path hp862 = zf::Path::one(h763);
                                      const zf::Path p863 = zf::Path::cat(p861, hp862);
                                      zf::S s767;
                                      {
                                        zf::Acc acc771(st);
                                        for (zf::Arcs it768(st, t764); it768.next();) {
                                          rt.tick();
                                          const zf::Label h769 = it768.label;
                                          const zf::S t770 = it768.target;
                                          const zf::Path hp864 = zf::Path::one(h769);
                                          const zf::Path p865 = zf::Path::cat(p863, hp864);
                                          zf::S s773;
                                          {
                                            zf::Acc acc777(st);
                                            for (zf::Arcs it774(st, t770); it774.next();) {
                                              rt.tick();
                                              const zf::Label h775 = it774.label;
                                              const zf::S t776 = it774.target;
                                              const zf::Path hp866 = zf::Path::one(h775);
                                              const zf::Path p867 = zf::Path::cat(p865, hp866);
                                              zf::S s779;
                                              {
                                                zf::Acc acc783(st);
                                                for (zf::Arcs it780(st, t776); it780.next();) {
                                                rt.tick();
                                                const zf::Label h781 = it780.label;
                                                const zf::S t782 = it780.target;
                                                const zf::S s786 = st.unwrap(t782, K2);
                                                const zf::S s787 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s786)));
                                                const zf::Path hp868 = zf::Path::one(h781);
                                                const zf::Path p869 = zf::Path::cat(p867, hp868);
                                                const zf::Path p870 = zf::Path::cat(p854, p869);
                                                zf::S s785;
                                                {
                                                zf::Acc acc791(st);
                                                for (zf::Arcs it788(st, s787); it788.next();) {
                                                rt.tick();
                                                const zf::Label h789 = it788.label;
                                                const zf::S t790 = it788.target;
                                                const zf::Path hp830 = zf::Path::one(h789);
                                                zf::S s793;
                                                {
                                                zf::Acc acc797(st);
                                                for (zf::Arcs it794(st, t790); it794.next();) {
                                                rt.tick();
                                                const zf::Label h795 = it794.label;
                                                const zf::S t796 = it794.target;
                                                const zf::Path hp831 = zf::Path::one(h795);
                                                const zf::Path p832 = zf::Path::cat(hp830, hp831);
                                                zf::S s799;
                                                {
                                                zf::Acc acc803(st);
                                                for (zf::Arcs it800(st, t796); it800.next();) {
                                                rt.tick();
                                                const zf::Label h801 = it800.label;
                                                const zf::S t802 = it800.target;
                                                const zf::Path hp833 = zf::Path::one(h801);
                                                const zf::Path p834 = zf::Path::cat(p832, hp833);
                                                zf::S s805;
                                                {
                                                zf::Acc acc809(st);
                                                for (zf::Arcs it806(st, t802); it806.next();) {
                                                rt.tick();
                                                const zf::Label h807 = it806.label;
                                                const zf::S t808 = it806.target;
                                                const zf::Path hp835 = zf::Path::one(h807);
                                                const zf::Path p836 = zf::Path::cat(p834, hp835);
                                                zf::S s811;
                                                {
                                                zf::Acc acc815(st);
                                                for (zf::Arcs it812(st, t808); it812.next();) {
                                                rt.tick();
                                                const zf::Label h813 = it812.label;
                                                const zf::S t814 = it812.target;
                                                const zf::Path hp837 = zf::Path::one(h813);
                                                const zf::Path p838 = zf::Path::cat(p836, hp837);
                                                zf::S s817;
                                                {
                                                zf::Acc acc821(st);
                                                for (zf::Arcs it818(st, t814); it818.next();) {
                                                rt.tick();
                                                const zf::Label h819 = it818.label;
                                                const zf::S t820 = it818.target;
                                                const zf::Path hp839 = zf::Path::one(h819);
                                                const zf::Path p840 = zf::Path::cat(p838, hp839);
                                                zf::S s823;
                                                {
                                                zf::Acc acc827(st);
                                                for (zf::Arcs it824(st, t820); it824.next();) {
                                                rt.tick();
                                                const zf::Label h825 = it824.label;
                                                const zf::S t826 = it824.target;
                                                const zf::Path hp841 = zf::Path::one(h825);
                                                const zf::Path p842 = zf::Path::cat(p840, hp841);
                                                const zf::S s1109 = f872(rt, t826, p842, q711, t782, p870);
                                                const zf::S r828 = s1109;
                                                acc827.add(r828);
                                                }
                                                s823 = acc827.done();
                                                }
                                                const zf::S r822 = s823;
                                                acc821.add(r822);
                                                }
                                                s817 = acc821.done();
                                                }
                                                const zf::S r816 = s817;
                                                acc815.add(r816);
                                                }
                                                s811 = acc815.done();
                                                }
                                                const zf::S r810 = s811;
                                                acc809.add(r810);
                                                }
                                                s805 = acc809.done();
                                                }
                                                const zf::S r804 = s805;
                                                acc803.add(r804);
                                                }
                                                s799 = acc803.done();
                                                }
                                                const zf::S r798 = s799;
                                                acc797.add(r798);
                                                }
                                                s793 = acc797.done();
                                                }
                                                const zf::S r792 = s793;
                                                acc791.add(r792);
                                                }
                                                s785 = acc791.done();
                                                }
                                                const zf::S r784 = s785;
                                                acc783.add(r784);
                                                }
                                                s779 = acc783.done();
                                              }
                                              const zf::S r778 = s779;
                                              acc777.add(r778);
                                            }
                                            s773 = acc777.done();
                                          }
                                          const zf::S r772 = s773;
                                          acc771.add(r772);
                                        }
                                        s767 = acc771.done();
                                      }
                                      const zf::S r766 = s767;
                                      acc765.add(r766);
                                    }
                                    s761 = acc765.done();
                                  }
                                  const zf::S r760 = s761;
                                  acc759.add(r760);
                                }
                                s755 = acc759.done();
                              }
                              const zf::S r754 = s755;
                              acc753.add(r754);
                            }
                            s749 = acc753.done();
                          }
                          const zf::S r748 = s749;
                          acc747.add(r748);
                        }
                        s743 = acc747.done();
                      }
                      const zf::S r742 = s743;
                      acc741.add(r742);
                    }
                    s737 = acc741.done();
                  }
                  const zf::S r736 = s737;
                  acc735.add(r736);
                }
                s731 = acc735.done();
              }
              const zf::S r730 = s731;
              acc729.add(r730);
            }
            s725 = acc729.done();
          }
          const zf::S r724 = s725;
          acc723.add(r724);
        }
        s719 = acc723.done();
      }
      const zf::S r718 = s719;
      acc717.add(r718);
    }
    s713 = acc717.done();
  }
  return s713;
}
static zf::S f1445(zf::Rt& rt, zf::S q1391, const zf::Path& q1399, const zf::Path& q1435, const zf::Path& q1444) {
  zf::Store& st = rt.st;
  zf::S s1446;
  {
    zf::Acc acc1450(st);
    for (zf::Arcs it1447(st, q1391); it1447.next();) {
      rt.tick();
      const zf::Label h1448 = it1447.label;
      const zf::S t1449 = it1447.target;
      const zf::Path hp1518 = zf::Path::one(h1448);
      const zf::Path p1519 = zf::Path::cat(q1399, hp1518);
      const zf::Path p1544 = zf::Path::cat(q1435, hp1518);
      zf::S s1452;
      {
        zf::Acc acc1456(st);
        for (zf::Arcs it1453(st, t1449); it1453.next();) {
          rt.tick();
          const zf::Label h1454 = it1453.label;
          const zf::S t1455 = it1453.target;
          const zf::Path hp1520 = zf::Path::one(h1454);
          const zf::Path p1521 = zf::Path::cat(p1519, hp1520);
          const zf::Path p1545 = zf::Path::cat(p1544, hp1520);
          zf::S s1458;
          {
            zf::Acc acc1462(st);
            for (zf::Arcs it1459(st, t1455); it1459.next();) {
              rt.tick();
              const zf::Label h1460 = it1459.label;
              const zf::S t1461 = it1459.target;
              const zf::Path hp1522 = zf::Path::one(h1460);
              const zf::Path p1523 = zf::Path::cat(p1521, hp1522);
              const zf::Path p1546 = zf::Path::cat(p1545, hp1522);
              zf::S s1464;
              {
                zf::Acc acc1468(st);
                for (zf::Arcs it1465(st, t1461); it1465.next();) {
                  rt.tick();
                  const zf::Label h1466 = it1465.label;
                  const zf::S t1467 = it1465.target;
                  const zf::Path hp1524 = zf::Path::one(h1466);
                  const zf::Path p1525 = zf::Path::cat(p1523, hp1524);
                  const zf::Path p1526 = zf::Path::cat(q1444, p1525);
                  const zf::Path p1547 = zf::Path::cat(p1546, hp1524);
                  zf::S s1470;
                  {
                    zf::Acc acc1474(st);
                    for (zf::Arcs it1471(st, t1467); it1471.next();) {
                      rt.tick();
                      const zf::Label h1472 = it1471.label;
                      const zf::S t1473 = it1471.target;
                      const zf::Path hp1527 = zf::Path::one(h1472);
                      const zf::Path p1548 = zf::Path::cat(p1547, hp1527);
                      zf::S s1476;
                      {
                        zf::Acc acc1480(st);
                        for (zf::Arcs it1477(st, t1473); it1477.next();) {
                          rt.tick();
                          const zf::Label h1478 = it1477.label;
                          const zf::S t1479 = it1477.target;
                          const zf::Path hp1528 = zf::Path::one(h1478);
                          const zf::Path p1529 = zf::Path::cat(hp1527, hp1528);
                          const zf::Path p1549 = zf::Path::cat(p1548, hp1528);
                          zf::S s1482;
                          {
                            zf::Acc acc1486(st);
                            for (zf::Arcs it1483(st, t1479); it1483.next();) {
                              rt.tick();
                              const zf::Label h1484 = it1483.label;
                              const zf::S t1485 = it1483.target;
                              const zf::Path hp1530 = zf::Path::one(h1484);
                              const zf::Path p1531 = zf::Path::cat(p1529, hp1530);
                              const zf::Path p1550 = zf::Path::cat(p1549, hp1530);
                              zf::S s1488;
                              {
                                zf::Acc acc1492(st);
                                for (zf::Arcs it1489(st, t1485); it1489.next();) {
                                  rt.tick();
                                  const zf::Label h1490 = it1489.label;
                                  const zf::S t1491 = it1489.target;
                                  const zf::Path hp1532 = zf::Path::one(h1490);
                                  const zf::Path p1533 = zf::Path::cat(p1531, hp1532);
                                  const zf::Path p1551 = zf::Path::cat(p1550, hp1532);
                                  zf::S s1494;
                                  {
                                    zf::Acc acc1498(st);
                                    for (zf::Arcs it1495(st, t1491); it1495.next();) {
                                      rt.tick();
                                      const zf::Label h1496 = it1495.label;
                                      const zf::S t1497 = it1495.target;
                                      const zf::Path hp1534 = zf::Path::one(h1496);
                                      const zf::Path p1535 = zf::Path::cat(p1533, hp1534);
                                      const zf::Path p1552 = zf::Path::cat(p1551, hp1534);
                                      zf::S s1500;
                                      {
                                        zf::Acc acc1504(st);
                                        for (zf::Arcs it1501(st, t1497); it1501.next();) {
                                          rt.tick();
                                          const zf::Label h1502 = it1501.label;
                                          const zf::S t1503 = it1501.target;
                                          const zf::Path hp1536 = zf::Path::one(h1502);
                                          const zf::Path p1537 = zf::Path::cat(p1535, hp1536);
                                          const zf::Path p1553 = zf::Path::cat(p1552, hp1536);
                                          zf::S s1506;
                                          {
                                            zf::Acc acc1510(st);
                                            for (zf::Arcs it1507(st, t1503); it1507.next();) {
                                              rt.tick();
                                              const zf::Label h1508 = it1507.label;
                                              const zf::S t1509 = it1507.target;
                                              const zf::Path hp1538 = zf::Path::one(h1508);
                                              const zf::Path p1539 = zf::Path::cat(p1537, hp1538);
                                              const zf::Path p1554 = zf::Path::cat(p1553, hp1538);
                                              zf::S s1512;
                                              {
                                                zf::Acc acc1516(st);
                                                for (zf::Arcs it1513(st, t1509); it1513.next();) {
                                                rt.tick();
                                                const zf::Label h1514 = it1513.label;
                                                const zf::S t1515 = it1513.target;
                                                const zf::Path hp1540 = zf::Path::one(h1514);
                                                const zf::Path p1541 = zf::Path::cat(p1539, hp1540);
                                                const zf::Path p1542 = zf::Path::cat(p1526, p1541);
                                                const zf::S s1543 = r0(rt, p1542, K3, K1);
                                                const zf::Path p1555 = zf::Path::cat(p1554, hp1540);
                                                const zf::S r1517 = zf::mat(st, zf::wrap(zf::base(s1543), p1555));
                                                acc1516.add(r1517);
                                                }
                                                s1512 = acc1516.done();
                                              }
                                              const zf::S r1511 = s1512;
                                              acc1510.add(r1511);
                                            }
                                            s1506 = acc1510.done();
                                          }
                                          const zf::S r1505 = s1506;
                                          acc1504.add(r1505);
                                        }
                                        s1500 = acc1504.done();
                                      }
                                      const zf::S r1499 = s1500;
                                      acc1498.add(r1499);
                                    }
                                    s1494 = acc1498.done();
                                  }
                                  const zf::S r1493 = s1494;
                                  acc1492.add(r1493);
                                }
                                s1488 = acc1492.done();
                              }
                              const zf::S r1487 = s1488;
                              acc1486.add(r1487);
                            }
                            s1482 = acc1486.done();
                          }
                          const zf::S r1481 = s1482;
                          acc1480.add(r1481);
                        }
                        s1476 = acc1480.done();
                      }
                      const zf::S r1475 = s1476;
                      acc1474.add(r1475);
                    }
                    s1470 = acc1474.done();
                  }
                  const zf::S r1469 = s1470;
                  acc1468.add(r1469);
                }
                s1464 = acc1468.done();
              }
              const zf::S r1463 = s1464;
              acc1462.add(r1463);
            }
            s1458 = acc1462.done();
          }
          const zf::S r1457 = s1458;
          acc1456.add(r1457);
        }
        s1452 = acc1456.done();
      }
      const zf::S r1451 = s1452;
      acc1450.add(r1451);
    }
    s1446 = acc1450.done();
  }
  return s1446;
}
static zf::S f2039(zf::Rt& rt, zf::S q1989, const zf::Path& q2015, const zf::Path& q2020, const zf::Path& q2021, zf::S q2022, zf::S q2023, const zf::Path& q2038) {
  zf::Store& st = rt.st;
  zf::S s2040;
  {
    zf::Acc acc2044(st);
    for (zf::Arcs it2041(st, q1989); it2041.next();) {
      rt.tick();
      const zf::Label h2042 = it2041.label;
      const zf::S t2043 = it2041.target;
      const zf::Path hp2154 = zf::Path::one(h2042);
      const zf::Path p2155 = zf::Path::cat(q2015, hp2154);
      const zf::Path p2194 = zf::Path::cat(q2020, hp2154);
      zf::S s2046;
      {
        zf::Acc acc2050(st);
        for (zf::Arcs it2047(st, t2043); it2047.next();) {
          rt.tick();
          const zf::Label h2048 = it2047.label;
          const zf::S t2049 = it2047.target;
          const zf::Path hp2156 = zf::Path::one(h2048);
          const zf::Path p2157 = zf::Path::cat(p2155, hp2156);
          const zf::Path p2195 = zf::Path::cat(p2194, hp2156);
          zf::S s2052;
          {
            zf::Acc acc2056(st);
            for (zf::Arcs it2053(st, t2049); it2053.next();) {
              rt.tick();
              const zf::Label h2054 = it2053.label;
              const zf::S t2055 = it2053.target;
              const zf::Path hp2158 = zf::Path::one(h2054);
              const zf::Path p2159 = zf::Path::cat(p2157, hp2158);
              const zf::Path p2196 = zf::Path::cat(p2195, hp2158);
              const zf::Path p2197 = zf::Path::cat(q2021, p2196);
              zf::S s2058;
              {
                zf::Acc acc2062(st);
                for (zf::Arcs it2059(st, t2055); it2059.next();) {
                  rt.tick();
                  const zf::Label h2060 = it2059.label;
                  const zf::S t2061 = it2059.target;
                  const zf::Path hp2160 = zf::Path::one(h2060);
                  const zf::Path p2161 = zf::Path::cat(p2159, hp2160);
                  zf::S s2064;
                  {
                    zf::Acc acc2068(st);
                    for (zf::Arcs it2065(st, t2061); it2065.next();) {
                      rt.tick();
                      const zf::Label h2066 = it2065.label;
                      const zf::S t2067 = it2065.target;
                      const zf::Path hp2162 = zf::Path::one(h2066);
                      const zf::Path p2163 = zf::Path::cat(p2161, hp2162);
                      const zf::Path p2198 = zf::Path::cat(hp2160, hp2162);
                      zf::S s2070;
                      {
                        zf::Acc acc2074(st);
                        for (zf::Arcs it2071(st, t2067); it2071.next();) {
                          rt.tick();
                          const zf::Label h2072 = it2071.label;
                          const zf::S t2073 = it2071.target;
                          const zf::Path hp2164 = zf::Path::one(h2072);
                          const zf::Path p2165 = zf::Path::cat(p2163, hp2164);
                          const zf::Path p2199 = zf::Path::cat(p2198, hp2164);
                          zf::S s2076;
                          {
                            zf::Acc acc2080(st);
                            for (zf::Arcs it2077(st, t2073); it2077.next();) {
                              rt.tick();
                              const zf::Label h2078 = it2077.label;
                              const zf::S t2079 = it2077.target;
                              const zf::Path hp2166 = zf::Path::one(h2078);
                              const zf::Path p2167 = zf::Path::cat(p2165, hp2166);
                              const zf::Path p2200 = zf::Path::cat(p2199, hp2166);
                              zf::S s2082;
                              {
                                zf::Acc acc2086(st);
                                for (zf::Arcs it2083(st, t2079); it2083.next();) {
                                  rt.tick();
                                  const zf::Label h2084 = it2083.label;
                                  const zf::S t2085 = it2083.target;
                                  const zf::Path hp2168 = zf::Path::one(h2084);
                                  const zf::Path p2169 = zf::Path::cat(p2167, hp2168);
                                  const zf::Path p2201 = zf::Path::cat(p2200, hp2168);
                                  zf::S s2088;
                                  {
                                    zf::Acc acc2092(st);
                                    for (zf::Arcs it2089(st, t2085); it2089.next();) {
                                      rt.tick();
                                      const zf::Label h2090 = it2089.label;
                                      const zf::S t2091 = it2089.target;
                                      const zf::Path hp2170 = zf::Path::one(h2090);
                                      const zf::Path p2171 = zf::Path::cat(p2169, hp2170);
                                      const zf::Path p2202 = zf::Path::cat(p2201, hp2170);
                                      zf::S s2094;
                                      {
                                        zf::Acc acc2098(st);
                                        for (zf::Arcs it2095(st, t2091); it2095.next();) {
                                          rt.tick();
                                          const zf::Label h2096 = it2095.label;
                                          const zf::S t2097 = it2095.target;
                                          const zf::Path hp2172 = zf::Path::one(h2096);
                                          const zf::Path p2173 = zf::Path::cat(p2171, hp2172);
                                          const zf::Path p2203 = zf::Path::cat(p2202, hp2172);
                                          zf::S s2100;
                                          {
                                            zf::Acc acc2104(st);
                                            for (zf::Arcs it2101(st, t2097); it2101.next();) {
                                              rt.tick();
                                              const zf::Label h2102 = it2101.label;
                                              const zf::S t2103 = it2101.target;
                                              const zf::Path hp2174 = zf::Path::one(h2102);
                                              const zf::Path p2175 = zf::Path::cat(p2173, hp2174);
                                              const zf::Path p2204 = zf::Path::cat(p2203, hp2174);
                                              const zf::Path p2205 = zf::Path::cat(p2197, p2204);
                                              zf::S s2106;
                                              {
                                                zf::Acc acc2110(st);
                                                for (zf::Arcs it2107(st, t2103); it2107.next();) {
                                                rt.tick();
                                                const zf::Label h2108 = it2107.label;
                                                const zf::S t2109 = it2107.target;
                                                const zf::Path hp2176 = zf::Path::one(h2108);
                                                const zf::Path p2177 = zf::Path::cat(p2175, hp2176);
                                                zf::S s2112;
                                                {
                                                zf::Acc acc2116(st);
                                                for (zf::Arcs it2113(st, t2109); it2113.next();) {
                                                rt.tick();
                                                const zf::Label h2114 = it2113.label;
                                                const zf::S t2115 = it2113.target;
                                                const zf::Path hp2178 = zf::Path::one(h2114);
                                                const zf::Path p2179 = zf::Path::cat(p2177, hp2178);
                                                const zf::Path p2206 = zf::Path::cat(hp2176, hp2178);
                                                zf::S s2118;
                                                {
                                                zf::Acc acc2122(st);
                                                for (zf::Arcs it2119(st, t2115); it2119.next();) {
                                                rt.tick();
                                                const zf::Label h2120 = it2119.label;
                                                const zf::S t2121 = it2119.target;
                                                const zf::Path hp2180 = zf::Path::one(h2120);
                                                const zf::Path p2181 = zf::Path::cat(p2179, hp2180);
                                                const zf::Path p2207 = zf::Path::cat(p2206, hp2180);
                                                zf::S s2124;
                                                {
                                                zf::Acc acc2128(st);
                                                for (zf::Arcs it2125(st, t2121); it2125.next();) {
                                                rt.tick();
                                                const zf::Label h2126 = it2125.label;
                                                const zf::S t2127 = it2125.target;
                                                const zf::Path hp2182 = zf::Path::one(h2126);
                                                const zf::Path p2183 = zf::Path::cat(p2181, hp2182);
                                                const zf::Path p2208 = zf::Path::cat(p2207, hp2182);
                                                zf::S s2130;
                                                {
                                                zf::Acc acc2134(st);
                                                for (zf::Arcs it2131(st, t2127); it2131.next();) {
                                                rt.tick();
                                                const zf::Label h2132 = it2131.label;
                                                const zf::S t2133 = it2131.target;
                                                const zf::Path hp2184 = zf::Path::one(h2132);
                                                const zf::Path p2185 = zf::Path::cat(p2183, hp2184);
                                                const zf::Path p2209 = zf::Path::cat(p2208, hp2184);
                                                zf::S s2136;
                                                {
                                                zf::Acc acc2140(st);
                                                for (zf::Arcs it2137(st, t2133); it2137.next();) {
                                                rt.tick();
                                                const zf::Label h2138 = it2137.label;
                                                const zf::S t2139 = it2137.target;
                                                const zf::Path hp2186 = zf::Path::one(h2138);
                                                const zf::Path p2187 = zf::Path::cat(p2185, hp2186);
                                                const zf::Path p2210 = zf::Path::cat(p2209, hp2186);
                                                zf::S s2142;
                                                {
                                                zf::Acc acc2146(st);
                                                for (zf::Arcs it2143(st, t2139); it2143.next();) {
                                                rt.tick();
                                                const zf::Label h2144 = it2143.label;
                                                const zf::S t2145 = it2143.target;
                                                const zf::Path hp2188 = zf::Path::one(h2144);
                                                const zf::Path p2189 = zf::Path::cat(p2187, hp2188);
                                                const zf::Path p2211 = zf::Path::cat(p2210, hp2188);
                                                zf::S s2148;
                                                {
                                                zf::Acc acc2152(st);
                                                for (zf::Arcs it2149(st, t2145); it2149.next();) {
                                                rt.tick();
                                                const zf::Label h2150 = it2149.label;
                                                const zf::S t2151 = it2149.target;
                                                const zf::Path hp2190 = zf::Path::one(h2150);
                                                const zf::Path p2191 = zf::Path::cat(p2189, hp2190);
                                                const zf::S s2192 = st.unwrap(q2022, p2191);
                                                const zf::S s2193 = zf::mat(st, zf::uni(zf::base(s2192), zf::base(q2023)));
                                                const zf::Path p2212 = zf::Path::cat(p2211, hp2190);
                                                const zf::Path p2213 = zf::Path::cat(p2205, p2212);
                                                const zf::Path p2214 = zf::Path::cat(p2213, q2038);
                                                const zf::S r2153 = zf::mat(st, zf::wrap(zf::base(s2193), p2214));
                                                acc2152.add(r2153);
                                                }
                                                s2148 = acc2152.done();
                                                }
                                                const zf::S r2147 = s2148;
                                                acc2146.add(r2147);
                                                }
                                                s2142 = acc2146.done();
                                                }
                                                const zf::S r2141 = s2142;
                                                acc2140.add(r2141);
                                                }
                                                s2136 = acc2140.done();
                                                }
                                                const zf::S r2135 = s2136;
                                                acc2134.add(r2135);
                                                }
                                                s2130 = acc2134.done();
                                                }
                                                const zf::S r2129 = s2130;
                                                acc2128.add(r2129);
                                                }
                                                s2124 = acc2128.done();
                                                }
                                                const zf::S r2123 = s2124;
                                                acc2122.add(r2123);
                                                }
                                                s2118 = acc2122.done();
                                                }
                                                const zf::S r2117 = s2118;
                                                acc2116.add(r2117);
                                                }
                                                s2112 = acc2116.done();
                                                }
                                                const zf::S r2111 = s2112;
                                                acc2110.add(r2111);
                                                }
                                                s2106 = acc2110.done();
                                              }
                                              const zf::S r2105 = s2106;
                                              acc2104.add(r2105);
                                            }
                                            s2100 = acc2104.done();
                                          }
                                          const zf::S r2099 = s2100;
                                          acc2098.add(r2099);
                                        }
                                        s2094 = acc2098.done();
                                      }
                                      const zf::S r2093 = s2094;
                                      acc2092.add(r2093);
                                    }
                                    s2088 = acc2092.done();
                                  }
                                  const zf::S r2087 = s2088;
                                  acc2086.add(r2087);
                                }
                                s2082 = acc2086.done();
                              }
                              const zf::S r2081 = s2082;
                              acc2080.add(r2081);
                            }
                            s2076 = acc2080.done();
                          }
                          const zf::S r2075 = s2076;
                          acc2074.add(r2075);
                        }
                        s2070 = acc2074.done();
                      }
                      const zf::S r2069 = s2070;
                      acc2068.add(r2069);
                    }
                    s2064 = acc2068.done();
                  }
                  const zf::S r2063 = s2064;
                  acc2062.add(r2063);
                }
                s2058 = acc2062.done();
              }
              const zf::S r2057 = s2058;
              acc2056.add(r2057);
            }
            s2052 = acc2056.done();
          }
          const zf::S r2051 = s2052;
          acc2050.add(r2051);
        }
        s2046 = acc2050.done();
      }
      const zf::S r2045 = s2046;
      acc2044.add(r2045);
    }
    s2040 = acc2044.done();
  }
  return s2040;
}
static zf::S f1872(zf::Rt& rt, zf::S q1830, const zf::Path& q1834, const zf::Path& q1869, const zf::Path& q1870, zf::S q1871) {
  zf::Store& st = rt.st;
  zf::S s1873;
  {
    zf::Acc acc1877(st);
    for (zf::Arcs it1874(st, q1830); it1874.next();) {
      rt.tick();
      const zf::Label h1875 = it1874.label;
      const zf::S t1876 = it1874.target;
      const zf::Path hp2024 = zf::Path::one(h1875);
      const zf::Path p2025 = zf::Path::cat(q1834, hp2024);
      zf::S s1879;
      {
        zf::Acc acc1883(st);
        for (zf::Arcs it1880(st, t1876); it1880.next();) {
          rt.tick();
          const zf::Label h1881 = it1880.label;
          const zf::S t1882 = it1880.target;
          const zf::Path hp2026 = zf::Path::one(h1881);
          const zf::Path p2027 = zf::Path::cat(p2025, hp2026);
          zf::S s1885;
          {
            zf::Acc acc1889(st);
            for (zf::Arcs it1886(st, t1882); it1886.next();) {
              rt.tick();
              const zf::Label h1887 = it1886.label;
              const zf::S t1888 = it1886.target;
              const zf::Path hp2028 = zf::Path::one(h1887);
              const zf::Path p2029 = zf::Path::cat(p2027, hp2028);
              zf::S s1891;
              {
                zf::Acc acc1895(st);
                for (zf::Arcs it1892(st, t1888); it1892.next();) {
                  rt.tick();
                  const zf::Label h1893 = it1892.label;
                  const zf::S t1894 = it1892.target;
                  const zf::Path hp2030 = zf::Path::one(h1893);
                  const zf::Path p2031 = zf::Path::cat(p2029, hp2030);
                  zf::S s1897;
                  {
                    zf::Acc acc1901(st);
                    for (zf::Arcs it1898(st, t1894); it1898.next();) {
                      rt.tick();
                      const zf::Label h1899 = it1898.label;
                      const zf::S t1900 = it1898.target;
                      const zf::Path hp2032 = zf::Path::one(h1899);
                      const zf::Path p2033 = zf::Path::cat(p2031, hp2032);
                      zf::S s1903;
                      {
                        zf::Acc acc1907(st);
                        for (zf::Arcs it1904(st, t1900); it1904.next();) {
                          rt.tick();
                          const zf::Label h1905 = it1904.label;
                          const zf::S t1906 = it1904.target;
                          const zf::S s1910 = st.unwrap(t1906, K3);
                          const zf::S s1911 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s1910)));
                          const zf::Path hp2034 = zf::Path::one(h1905);
                          const zf::Path p2035 = zf::Path::cat(p2033, hp2034);
                          const zf::Path p2036 = zf::Path::cat(q1869, p2035);
                          const zf::Path p2037 = zf::Path::cat(q1870, p2036);
                          zf::S s1909;
                          {
                            zf::Acc acc1915(st);
                            for (zf::Arcs it1912(st, s1911); it1912.next();) {
                              rt.tick();
                              const zf::Label h1913 = it1912.label;
                              const zf::S t1914 = it1912.target;
                              const zf::Path hp1990 = zf::Path::one(h1913);
                              zf::S s1917;
                              {
                                zf::Acc acc1921(st);
                                for (zf::Arcs it1918(st, t1914); it1918.next();) {
                                  rt.tick();
                                  const zf::Label h1919 = it1918.label;
                                  const zf::S t1920 = it1918.target;
                                  const zf::Path hp1991 = zf::Path::one(h1919);
                                  const zf::Path p1992 = zf::Path::cat(hp1990, hp1991);
                                  zf::S s1923;
                                  {
                                    zf::Acc acc1927(st);
                                    for (zf::Arcs it1924(st, t1920); it1924.next();) {
                                      rt.tick();
                                      const zf::Label h1925 = it1924.label;
                                      const zf::S t1926 = it1924.target;
                                      const zf::Path hp1993 = zf::Path::one(h1925);
                                      const zf::Path p1994 = zf::Path::cat(p1992, hp1993);
                                      zf::S s1929;
                                      {
                                        zf::Acc acc1933(st);
                                        for (zf::Arcs it1930(st, t1926); it1930.next();) {
                                          rt.tick();
                                          const zf::Label h1931 = it1930.label;
                                          const zf::S t1932 = it1930.target;
                                          const zf::Path hp1995 = zf::Path::one(h1931);
                                          const zf::Path p1996 = zf::Path::cat(p1994, hp1995);
                                          zf::S s1935;
                                          {
                                            zf::Acc acc1939(st);
                                            for (zf::Arcs it1936(st, t1932); it1936.next();) {
                                              rt.tick();
                                              const zf::Label h1937 = it1936.label;
                                              const zf::S t1938 = it1936.target;
                                              const zf::Path hp1997 = zf::Path::one(h1937);
                                              const zf::Path p1998 = zf::Path::cat(p1996, hp1997);
                                              zf::S s1941;
                                              {
                                                zf::Acc acc1945(st);
                                                for (zf::Arcs it1942(st, t1938); it1942.next();) {
                                                rt.tick();
                                                const zf::Label h1943 = it1942.label;
                                                const zf::S t1944 = it1942.target;
                                                const zf::Path hp1999 = zf::Path::one(h1943);
                                                const zf::Path p2000 = zf::Path::cat(p1998, hp1999);
                                                zf::S s1947;
                                                {
                                                zf::Acc acc1951(st);
                                                for (zf::Arcs it1948(st, t1944); it1948.next();) {
                                                rt.tick();
                                                const zf::Label h1949 = it1948.label;
                                                const zf::S t1950 = it1948.target;
                                                const zf::Path hp2001 = zf::Path::one(h1949);
                                                const zf::Path p2002 = zf::Path::cat(p2000, hp2001);
                                                zf::S s1953;
                                                {
                                                zf::Acc acc1957(st);
                                                for (zf::Arcs it1954(st, t1950); it1954.next();) {
                                                rt.tick();
                                                const zf::Label h1955 = it1954.label;
                                                const zf::S t1956 = it1954.target;
                                                const zf::Path hp2003 = zf::Path::one(h1955);
                                                const zf::Path p2004 = zf::Path::cat(p2002, hp2003);
                                                zf::S s1959;
                                                {
                                                zf::Acc acc1963(st);
                                                for (zf::Arcs it1960(st, t1956); it1960.next();) {
                                                rt.tick();
                                                const zf::Label h1961 = it1960.label;
                                                const zf::S t1962 = it1960.target;
                                                const zf::Path hp2005 = zf::Path::one(h1961);
                                                const zf::Path p2006 = zf::Path::cat(p2004, hp2005);
                                                zf::S s1965;
                                                {
                                                zf::Acc acc1969(st);
                                                for (zf::Arcs it1966(st, t1962); it1966.next();) {
                                                rt.tick();
                                                const zf::Label h1967 = it1966.label;
                                                const zf::S t1968 = it1966.target;
                                                const zf::Path hp2007 = zf::Path::one(h1967);
                                                const zf::Path p2008 = zf::Path::cat(p2006, hp2007);
                                                const zf::Path p2016 = zf::Path::cat(hp2005, hp2007);
                                                zf::S s1971;
                                                {
                                                zf::Acc acc1975(st);
                                                for (zf::Arcs it1972(st, t1968); it1972.next();) {
                                                rt.tick();
                                                const zf::Label h1973 = it1972.label;
                                                const zf::S t1974 = it1972.target;
                                                const zf::Path hp2009 = zf::Path::one(h1973);
                                                const zf::Path p2010 = zf::Path::cat(p2008, hp2009);
                                                const zf::Path p2017 = zf::Path::cat(p2016, hp2009);
                                                zf::S s1977;
                                                {
                                                zf::Acc acc1981(st);
                                                for (zf::Arcs it1978(st, t1974); it1978.next();) {
                                                rt.tick();
                                                const zf::Label h1979 = it1978.label;
                                                const zf::S t1980 = it1978.target;
                                                const zf::Path hp2011 = zf::Path::one(h1979);
                                                const zf::Path p2012 = zf::Path::cat(p2010, hp2011);
                                                const zf::Path p2018 = zf::Path::cat(p2017, hp2011);
                                                zf::S s1983;
                                                {
                                                zf::Acc acc1987(st);
                                                for (zf::Arcs it1984(st, t1980); it1984.next();) {
                                                rt.tick();
                                                const zf::Label h1985 = it1984.label;
                                                const zf::S t1986 = it1984.target;
                                                const zf::Path hp2013 = zf::Path::one(h1985);
                                                const zf::Path p2014 = zf::Path::cat(p2012, hp2013);
                                                const zf::Path p2019 = zf::Path::cat(p2018, hp2013);
                                                const zf::S s2215 = f2039(rt, t1986, p2014, p2019, p2004, q1871, t1906, p2037);
                                                const zf::S r1988 = s2215;
                                                acc1987.add(r1988);
                                                }
                                                s1983 = acc1987.done();
                                                }
                                                const zf::S r1982 = s1983;
                                                acc1981.add(r1982);
                                                }
                                                s1977 = acc1981.done();
                                                }
                                                const zf::S r1976 = s1977;
                                                acc1975.add(r1976);
                                                }
                                                s1971 = acc1975.done();
                                                }
                                                const zf::S r1970 = s1971;
                                                acc1969.add(r1970);
                                                }
                                                s1965 = acc1969.done();
                                                }
                                                const zf::S r1964 = s1965;
                                                acc1963.add(r1964);
                                                }
                                                s1959 = acc1963.done();
                                                }
                                                const zf::S r1958 = s1959;
                                                acc1957.add(r1958);
                                                }
                                                s1953 = acc1957.done();
                                                }
                                                const zf::S r1952 = s1953;
                                                acc1951.add(r1952);
                                                }
                                                s1947 = acc1951.done();
                                                }
                                                const zf::S r1946 = s1947;
                                                acc1945.add(r1946);
                                                }
                                                s1941 = acc1945.done();
                                              }
                                              const zf::S r1940 = s1941;
                                              acc1939.add(r1940);
                                            }
                                            s1935 = acc1939.done();
                                          }
                                          const zf::S r1934 = s1935;
                                          acc1933.add(r1934);
                                        }
                                        s1929 = acc1933.done();
                                      }
                                      const zf::S r1928 = s1929;
                                      acc1927.add(r1928);
                                    }
                                    s1923 = acc1927.done();
                                  }
                                  const zf::S r1922 = s1923;
                                  acc1921.add(r1922);
                                }
                                s1917 = acc1921.done();
                              }
                              const zf::S r1916 = s1917;
                              acc1915.add(r1916);
                            }
                            s1909 = acc1915.done();
                          }
                          const zf::S r1908 = s1909;
                          acc1907.add(r1908);
                        }
                        s1903 = acc1907.done();
                      }
                      const zf::S r1902 = s1903;
                      acc1901.add(r1902);
                    }
                    s1897 = acc1901.done();
                  }
                  const zf::S r1896 = s1897;
                  acc1895.add(r1896);
                }
                s1891 = acc1895.done();
              }
              const zf::S r1890 = s1891;
              acc1889.add(r1890);
            }
            s1885 = acc1889.done();
          }
          const zf::S r1884 = s1885;
          acc1883.add(r1884);
        }
        s1879 = acc1883.done();
      }
      const zf::S r1878 = s1879;
      acc1877.add(r1878);
    }
    s1873 = acc1877.done();
  }
  return s1873;
}
static zf::S f1715(zf::Rt& rt, zf::S q1673, const zf::Path& q1687, const zf::Path& q1713, zf::S q1714) {
  zf::Store& st = rt.st;
  zf::S s1716;
  {
    zf::Acc acc1720(st);
    for (zf::Arcs it1717(st, q1673); it1717.next();) {
      rt.tick();
      const zf::Label h1718 = it1717.label;
      const zf::S t1719 = it1717.target;
      const zf::Path hp1835 = zf::Path::one(h1718);
      const zf::Path p1836 = zf::Path::cat(q1687, hp1835);
      zf::S s1722;
      {
        zf::Acc acc1726(st);
        for (zf::Arcs it1723(st, t1719); it1723.next();) {
          rt.tick();
          const zf::Label h1724 = it1723.label;
          const zf::S t1725 = it1723.target;
          const zf::Path hp1837 = zf::Path::one(h1724);
          zf::S s1728;
          {
            zf::Acc acc1732(st);
            for (zf::Arcs it1729(st, t1725); it1729.next();) {
              rt.tick();
              const zf::Label h1730 = it1729.label;
              const zf::S t1731 = it1729.target;
              const zf::Path hp1838 = zf::Path::one(h1730);
              const zf::Path p1839 = zf::Path::cat(hp1837, hp1838);
              zf::S s1734;
              {
                zf::Acc acc1738(st);
                for (zf::Arcs it1735(st, t1731); it1735.next();) {
                  rt.tick();
                  const zf::Label h1736 = it1735.label;
                  const zf::S t1737 = it1735.target;
                  const zf::Path hp1840 = zf::Path::one(h1736);
                  const zf::Path p1841 = zf::Path::cat(p1839, hp1840);
                  zf::S s1740;
                  {
                    zf::Acc acc1744(st);
                    for (zf::Arcs it1741(st, t1737); it1741.next();) {
                      rt.tick();
                      const zf::Label h1742 = it1741.label;
                      const zf::S t1743 = it1741.target;
                      const zf::Path hp1842 = zf::Path::one(h1742);
                      const zf::Path p1843 = zf::Path::cat(p1841, hp1842);
                      zf::S s1746;
                      {
                        zf::Acc acc1750(st);
                        for (zf::Arcs it1747(st, t1743); it1747.next();) {
                          rt.tick();
                          const zf::Label h1748 = it1747.label;
                          const zf::S t1749 = it1747.target;
                          const zf::Path hp1844 = zf::Path::one(h1748);
                          const zf::Path p1845 = zf::Path::cat(p1843, hp1844);
                          zf::S s1752;
                          {
                            zf::Acc acc1756(st);
                            for (zf::Arcs it1753(st, t1749); it1753.next();) {
                              rt.tick();
                              const zf::Label h1754 = it1753.label;
                              const zf::S t1755 = it1753.target;
                              const zf::Path hp1846 = zf::Path::one(h1754);
                              const zf::Path p1847 = zf::Path::cat(p1845, hp1846);
                              zf::S s1758;
                              {
                                zf::Acc acc1762(st);
                                for (zf::Arcs it1759(st, t1755); it1759.next();) {
                                  rt.tick();
                                  const zf::Label h1760 = it1759.label;
                                  const zf::S t1761 = it1759.target;
                                  const zf::Path hp1848 = zf::Path::one(h1760);
                                  const zf::Path p1849 = zf::Path::cat(p1847, hp1848);
                                  zf::S s1764;
                                  {
                                    zf::Acc acc1768(st);
                                    for (zf::Arcs it1765(st, t1761); it1765.next();) {
                                      rt.tick();
                                      const zf::Label h1766 = it1765.label;
                                      const zf::S t1767 = it1765.target;
                                      const zf::Path hp1850 = zf::Path::one(h1766);
                                      const zf::Path p1851 = zf::Path::cat(p1849, hp1850);
                                      const zf::Path p1852 = zf::Path::cat(p1836, p1851);
                                      zf::S s1770;
                                      {
                                        zf::Acc acc1774(st);
                                        for (zf::Arcs it1771(st, t1767); it1771.next();) {
                                          rt.tick();
                                          const zf::Label h1772 = it1771.label;
                                          const zf::S t1773 = it1771.target;
                                          const zf::Path hp1853 = zf::Path::one(h1772);
                                          zf::S s1776;
                                          {
                                            zf::Acc acc1780(st);
                                            for (zf::Arcs it1777(st, t1773); it1777.next();) {
                                              rt.tick();
                                              const zf::Label h1778 = it1777.label;
                                              const zf::S t1779 = it1777.target;
                                              const zf::Path hp1854 = zf::Path::one(h1778);
                                              const zf::Path p1855 = zf::Path::cat(hp1853, hp1854);
                                              zf::S s1782;
                                              {
                                                zf::Acc acc1786(st);
                                                for (zf::Arcs it1783(st, t1779); it1783.next();) {
                                                rt.tick();
                                                const zf::Label h1784 = it1783.label;
                                                const zf::S t1785 = it1783.target;
                                                const zf::Path hp1856 = zf::Path::one(h1784);
                                                const zf::Path p1857 = zf::Path::cat(p1855, hp1856);
                                                zf::S s1788;
                                                {
                                                zf::Acc acc1792(st);
                                                for (zf::Arcs it1789(st, t1785); it1789.next();) {
                                                rt.tick();
                                                const zf::Label h1790 = it1789.label;
                                                const zf::S t1791 = it1789.target;
                                                const zf::Path hp1858 = zf::Path::one(h1790);
                                                const zf::Path p1859 = zf::Path::cat(p1857, hp1858);
                                                zf::S s1794;
                                                {
                                                zf::Acc acc1798(st);
                                                for (zf::Arcs it1795(st, t1791); it1795.next();) {
                                                rt.tick();
                                                const zf::Label h1796 = it1795.label;
                                                const zf::S t1797 = it1795.target;
                                                const zf::Path hp1860 = zf::Path::one(h1796);
                                                const zf::Path p1861 = zf::Path::cat(p1859, hp1860);
                                                zf::S s1800;
                                                {
                                                zf::Acc acc1804(st);
                                                for (zf::Arcs it1801(st, t1797); it1801.next();) {
                                                rt.tick();
                                                const zf::Label h1802 = it1801.label;
                                                const zf::S t1803 = it1801.target;
                                                const zf::Path hp1862 = zf::Path::one(h1802);
                                                const zf::Path p1863 = zf::Path::cat(p1861, hp1862);
                                                zf::S s1806;
                                                {
                                                zf::Acc acc1810(st);
                                                for (zf::Arcs it1807(st, t1803); it1807.next();) {
                                                rt.tick();
                                                const zf::Label h1808 = it1807.label;
                                                const zf::S t1809 = it1807.target;
                                                const zf::Path hp1864 = zf::Path::one(h1808);
                                                const zf::Path p1865 = zf::Path::cat(p1863, hp1864);
                                                zf::S s1812;
                                                {
                                                zf::Acc acc1816(st);
                                                for (zf::Arcs it1813(st, t1809); it1813.next();) {
                                                rt.tick();
                                                const zf::Label h1814 = it1813.label;
                                                const zf::S t1815 = it1813.target;
                                                const zf::Path hp1866 = zf::Path::one(h1814);
                                                const zf::Path p1867 = zf::Path::cat(p1865, hp1866);
                                                const zf::Path p1868 = zf::Path::cat(p1852, p1867);
                                                zf::S s1818;
                                                {
                                                zf::Acc acc1822(st);
                                                for (zf::Arcs it1819(st, t1815); it1819.next();) {
                                                rt.tick();
                                                const zf::Label h1820 = it1819.label;
                                                const zf::S t1821 = it1819.target;
                                                const zf::Path hp1831 = zf::Path::one(h1820);
                                                zf::S s1824;
                                                {
                                                zf::Acc acc1828(st);
                                                for (zf::Arcs it1825(st, t1821); it1825.next();) {
                                                rt.tick();
                                                const zf::Label h1826 = it1825.label;
                                                const zf::S t1827 = it1825.target;
                                                const zf::Path hp1832 = zf::Path::one(h1826);
                                                const zf::Path p1833 = zf::Path::cat(hp1831, hp1832);
                                                const zf::S s2216 = f1872(rt, t1827, p1833, p1868, q1713, q1714);
                                                const zf::S r1829 = s2216;
                                                acc1828.add(r1829);
                                                }
                                                s1824 = acc1828.done();
                                                }
                                                const zf::S r1823 = s1824;
                                                acc1822.add(r1823);
                                                }
                                                s1818 = acc1822.done();
                                                }
                                                const zf::S r1817 = s1818;
                                                acc1816.add(r1817);
                                                }
                                                s1812 = acc1816.done();
                                                }
                                                const zf::S r1811 = s1812;
                                                acc1810.add(r1811);
                                                }
                                                s1806 = acc1810.done();
                                                }
                                                const zf::S r1805 = s1806;
                                                acc1804.add(r1805);
                                                }
                                                s1800 = acc1804.done();
                                                }
                                                const zf::S r1799 = s1800;
                                                acc1798.add(r1799);
                                                }
                                                s1794 = acc1798.done();
                                                }
                                                const zf::S r1793 = s1794;
                                                acc1792.add(r1793);
                                                }
                                                s1788 = acc1792.done();
                                                }
                                                const zf::S r1787 = s1788;
                                                acc1786.add(r1787);
                                                }
                                                s1782 = acc1786.done();
                                              }
                                              const zf::S r1781 = s1782;
                                              acc1780.add(r1781);
                                            }
                                            s1776 = acc1780.done();
                                          }
                                          const zf::S r1775 = s1776;
                                          acc1774.add(r1775);
                                        }
                                        s1770 = acc1774.done();
                                      }
                                      const zf::S r1769 = s1770;
                                      acc1768.add(r1769);
                                    }
                                    s1764 = acc1768.done();
                                  }
                                  const zf::S r1763 = s1764;
                                  acc1762.add(r1763);
                                }
                                s1758 = acc1762.done();
                              }
                              const zf::S r1757 = s1758;
                              acc1756.add(r1757);
                            }
                            s1752 = acc1756.done();
                          }
                          const zf::S r1751 = s1752;
                          acc1750.add(r1751);
                        }
                        s1746 = acc1750.done();
                      }
                      const zf::S r1745 = s1746;
                      acc1744.add(r1745);
                    }
                    s1740 = acc1744.done();
                  }
                  const zf::S r1739 = s1740;
                  acc1738.add(r1739);
                }
                s1734 = acc1738.done();
              }
              const zf::S r1733 = s1734;
              acc1732.add(r1733);
            }
            s1728 = acc1732.done();
          }
          const zf::S r1727 = s1728;
          acc1726.add(r1727);
        }
        s1722 = acc1726.done();
      }
      const zf::S r1721 = s1722;
      acc1720.add(r1721);
    }
    s1716 = acc1720.done();
  }
  return s1716;
}
static zf::S f1558(zf::Rt& rt, zf::S q1230, const zf::Path& q1238, const zf::Path& q1270, zf::S q1557) {
  zf::Store& st = rt.st;
  zf::S s1559;
  {
    zf::Acc acc1563(st);
    for (zf::Arcs it1560(st, q1230); it1560.next();) {
      rt.tick();
      const zf::Label h1561 = it1560.label;
      const zf::S t1562 = it1560.target;
      const zf::Path hp1688 = zf::Path::one(h1561);
      const zf::Path p1689 = zf::Path::cat(q1238, hp1688);
      zf::S s1565;
      {
        zf::Acc acc1569(st);
        for (zf::Arcs it1566(st, t1562); it1566.next();) {
          rt.tick();
          const zf::Label h1567 = it1566.label;
          const zf::S t1568 = it1566.target;
          const zf::Path hp1690 = zf::Path::one(h1567);
          const zf::Path p1691 = zf::Path::cat(p1689, hp1690);
          zf::S s1571;
          {
            zf::Acc acc1575(st);
            for (zf::Arcs it1572(st, t1568); it1572.next();) {
              rt.tick();
              const zf::Label h1573 = it1572.label;
              const zf::S t1574 = it1572.target;
              const zf::Path hp1692 = zf::Path::one(h1573);
              const zf::Path p1693 = zf::Path::cat(p1691, hp1692);
              zf::S s1577;
              {
                zf::Acc acc1581(st);
                for (zf::Arcs it1578(st, t1574); it1578.next();) {
                  rt.tick();
                  const zf::Label h1579 = it1578.label;
                  const zf::S t1580 = it1578.target;
                  const zf::Path hp1694 = zf::Path::one(h1579);
                  const zf::Path p1695 = zf::Path::cat(p1693, hp1694);
                  const zf::Path p1696 = zf::Path::cat(q1270, p1695);
                  zf::S s1583;
                  {
                    zf::Acc acc1587(st);
                    for (zf::Arcs it1584(st, t1580); it1584.next();) {
                      rt.tick();
                      const zf::Label h1585 = it1584.label;
                      const zf::S t1586 = it1584.target;
                      const zf::Path hp1697 = zf::Path::one(h1585);
                      zf::S s1589;
                      {
                        zf::Acc acc1593(st);
                        for (zf::Arcs it1590(st, t1586); it1590.next();) {
                          rt.tick();
                          const zf::Label h1591 = it1590.label;
                          const zf::S t1592 = it1590.target;
                          const zf::Path hp1698 = zf::Path::one(h1591);
                          const zf::Path p1699 = zf::Path::cat(hp1697, hp1698);
                          zf::S s1595;
                          {
                            zf::Acc acc1599(st);
                            for (zf::Arcs it1596(st, t1592); it1596.next();) {
                              rt.tick();
                              const zf::Label h1597 = it1596.label;
                              const zf::S t1598 = it1596.target;
                              const zf::Path hp1700 = zf::Path::one(h1597);
                              const zf::Path p1701 = zf::Path::cat(p1699, hp1700);
                              zf::S s1601;
                              {
                                zf::Acc acc1605(st);
                                for (zf::Arcs it1602(st, t1598); it1602.next();) {
                                  rt.tick();
                                  const zf::Label h1603 = it1602.label;
                                  const zf::S t1604 = it1602.target;
                                  const zf::Path hp1702 = zf::Path::one(h1603);
                                  const zf::Path p1703 = zf::Path::cat(p1701, hp1702);
                                  zf::S s1607;
                                  {
                                    zf::Acc acc1611(st);
                                    for (zf::Arcs it1608(st, t1604); it1608.next();) {
                                      rt.tick();
                                      const zf::Label h1609 = it1608.label;
                                      const zf::S t1610 = it1608.target;
                                      const zf::Path hp1704 = zf::Path::one(h1609);
                                      const zf::Path p1705 = zf::Path::cat(p1703, hp1704);
                                      zf::S s1613;
                                      {
                                        zf::Acc acc1617(st);
                                        for (zf::Arcs it1614(st, t1610); it1614.next();) {
                                          rt.tick();
                                          const zf::Label h1615 = it1614.label;
                                          const zf::S t1616 = it1614.target;
                                          const zf::Path hp1706 = zf::Path::one(h1615);
                                          const zf::Path p1707 = zf::Path::cat(p1705, hp1706);
                                          zf::S s1619;
                                          {
                                            zf::Acc acc1623(st);
                                            for (zf::Arcs it1620(st, t1616); it1620.next();) {
                                              rt.tick();
                                              const zf::Label h1621 = it1620.label;
                                              const zf::S t1622 = it1620.target;
                                              const zf::Path hp1708 = zf::Path::one(h1621);
                                              const zf::Path p1709 = zf::Path::cat(p1707, hp1708);
                                              zf::S s1625;
                                              {
                                                zf::Acc acc1629(st);
                                                for (zf::Arcs it1626(st, t1622); it1626.next();) {
                                                rt.tick();
                                                const zf::Label h1627 = it1626.label;
                                                const zf::S t1628 = it1626.target;
                                                const zf::Path hp1710 = zf::Path::one(h1627);
                                                const zf::Path p1711 = zf::Path::cat(p1709, hp1710);
                                                const zf::Path p1712 = zf::Path::cat(p1696, p1711);
                                                zf::S s1631;
                                                {
                                                zf::Acc acc1635(st);
                                                for (zf::Arcs it1632(st, t1628); it1632.next();) {
                                                rt.tick();
                                                const zf::Label h1633 = it1632.label;
                                                const zf::S t1634 = it1632.target;
                                                const zf::Path hp1674 = zf::Path::one(h1633);
                                                zf::S s1637;
                                                {
                                                zf::Acc acc1641(st);
                                                for (zf::Arcs it1638(st, t1634); it1638.next();) {
                                                rt.tick();
                                                const zf::Label h1639 = it1638.label;
                                                const zf::S t1640 = it1638.target;
                                                const zf::Path hp1675 = zf::Path::one(h1639);
                                                const zf::Path p1676 = zf::Path::cat(hp1674, hp1675);
                                                zf::S s1643;
                                                {
                                                zf::Acc acc1647(st);
                                                for (zf::Arcs it1644(st, t1640); it1644.next();) {
                                                rt.tick();
                                                const zf::Label h1645 = it1644.label;
                                                const zf::S t1646 = it1644.target;
                                                const zf::Path hp1677 = zf::Path::one(h1645);
                                                const zf::Path p1678 = zf::Path::cat(p1676, hp1677);
                                                zf::S s1649;
                                                {
                                                zf::Acc acc1653(st);
                                                for (zf::Arcs it1650(st, t1646); it1650.next();) {
                                                rt.tick();
                                                const zf::Label h1651 = it1650.label;
                                                const zf::S t1652 = it1650.target;
                                                const zf::Path hp1679 = zf::Path::one(h1651);
                                                const zf::Path p1680 = zf::Path::cat(p1678, hp1679);
                                                zf::S s1655;
                                                {
                                                zf::Acc acc1659(st);
                                                for (zf::Arcs it1656(st, t1652); it1656.next();) {
                                                rt.tick();
                                                const zf::Label h1657 = it1656.label;
                                                const zf::S t1658 = it1656.target;
                                                const zf::Path hp1681 = zf::Path::one(h1657);
                                                const zf::Path p1682 = zf::Path::cat(p1680, hp1681);
                                                zf::S s1661;
                                                {
                                                zf::Acc acc1665(st);
                                                for (zf::Arcs it1662(st, t1658); it1662.next();) {
                                                rt.tick();
                                                const zf::Label h1663 = it1662.label;
                                                const zf::S t1664 = it1662.target;
                                                const zf::Path hp1683 = zf::Path::one(h1663);
                                                const zf::Path p1684 = zf::Path::cat(p1682, hp1683);
                                                zf::S s1667;
                                                {
                                                zf::Acc acc1671(st);
                                                for (zf::Arcs it1668(st, t1664); it1668.next();) {
                                                rt.tick();
                                                const zf::Label h1669 = it1668.label;
                                                const zf::S t1670 = it1668.target;
                                                const zf::Path hp1685 = zf::Path::one(h1669);
                                                const zf::Path p1686 = zf::Path::cat(p1684, hp1685);
                                                const zf::S s2217 = f1715(rt, t1670, p1686, p1712, q1557);
                                                const zf::S r1672 = s2217;
                                                acc1671.add(r1672);
                                                }
                                                s1667 = acc1671.done();
                                                }
                                                const zf::S r1666 = s1667;
                                                acc1665.add(r1666);
                                                }
                                                s1661 = acc1665.done();
                                                }
                                                const zf::S r1660 = s1661;
                                                acc1659.add(r1660);
                                                }
                                                s1655 = acc1659.done();
                                                }
                                                const zf::S r1654 = s1655;
                                                acc1653.add(r1654);
                                                }
                                                s1649 = acc1653.done();
                                                }
                                                const zf::S r1648 = s1649;
                                                acc1647.add(r1648);
                                                }
                                                s1643 = acc1647.done();
                                                }
                                                const zf::S r1642 = s1643;
                                                acc1641.add(r1642);
                                                }
                                                s1637 = acc1641.done();
                                                }
                                                const zf::S r1636 = s1637;
                                                acc1635.add(r1636);
                                                }
                                                s1631 = acc1635.done();
                                                }
                                                const zf::S r1630 = s1631;
                                                acc1629.add(r1630);
                                                }
                                                s1625 = acc1629.done();
                                              }
                                              const zf::S r1624 = s1625;
                                              acc1623.add(r1624);
                                            }
                                            s1619 = acc1623.done();
                                          }
                                          const zf::S r1618 = s1619;
                                          acc1617.add(r1618);
                                        }
                                        s1613 = acc1617.done();
                                      }
                                      const zf::S r1612 = s1613;
                                      acc1611.add(r1612);
                                    }
                                    s1607 = acc1611.done();
                                  }
                                  const zf::S r1606 = s1607;
                                  acc1605.add(r1606);
                                }
                                s1601 = acc1605.done();
                              }
                              const zf::S r1600 = s1601;
                              acc1599.add(r1600);
                            }
                            s1595 = acc1599.done();
                          }
                          const zf::S r1594 = s1595;
                          acc1593.add(r1594);
                        }
                        s1589 = acc1593.done();
                      }
                      const zf::S r1588 = s1589;
                      acc1587.add(r1588);
                    }
                    s1583 = acc1587.done();
                  }
                  const zf::S r1582 = s1583;
                  acc1581.add(r1582);
                }
                s1577 = acc1581.done();
              }
              const zf::S r1576 = s1577;
              acc1575.add(r1576);
            }
            s1571 = acc1575.done();
          }
          const zf::S r1570 = s1571;
          acc1569.add(r1570);
        }
        s1565 = acc1569.done();
      }
      const zf::S r1564 = s1565;
      acc1563.add(r1564);
    }
    s1559 = acc1563.done();
  }
  return s1559;
}
static zf::S f2553(zf::Rt& rt, zf::S q2499, const zf::Path& q2507, const zf::Path& q2543, const zf::Path& q2552) {
  zf::Store& st = rt.st;
  zf::S s2554;
  {
    zf::Acc acc2558(st);
    for (zf::Arcs it2555(st, q2499); it2555.next();) {
      rt.tick();
      const zf::Label h2556 = it2555.label;
      const zf::S t2557 = it2555.target;
      const zf::Path hp2626 = zf::Path::one(h2556);
      const zf::Path p2627 = zf::Path::cat(q2507, hp2626);
      const zf::Path p2652 = zf::Path::cat(q2543, hp2626);
      zf::S s2560;
      {
        zf::Acc acc2564(st);
        for (zf::Arcs it2561(st, t2557); it2561.next();) {
          rt.tick();
          const zf::Label h2562 = it2561.label;
          const zf::S t2563 = it2561.target;
          const zf::Path hp2628 = zf::Path::one(h2562);
          const zf::Path p2629 = zf::Path::cat(p2627, hp2628);
          const zf::Path p2653 = zf::Path::cat(p2652, hp2628);
          zf::S s2566;
          {
            zf::Acc acc2570(st);
            for (zf::Arcs it2567(st, t2563); it2567.next();) {
              rt.tick();
              const zf::Label h2568 = it2567.label;
              const zf::S t2569 = it2567.target;
              const zf::Path hp2630 = zf::Path::one(h2568);
              const zf::Path p2631 = zf::Path::cat(p2629, hp2630);
              const zf::Path p2654 = zf::Path::cat(p2653, hp2630);
              zf::S s2572;
              {
                zf::Acc acc2576(st);
                for (zf::Arcs it2573(st, t2569); it2573.next();) {
                  rt.tick();
                  const zf::Label h2574 = it2573.label;
                  const zf::S t2575 = it2573.target;
                  const zf::Path hp2632 = zf::Path::one(h2574);
                  const zf::Path p2633 = zf::Path::cat(p2631, hp2632);
                  const zf::Path p2634 = zf::Path::cat(q2552, p2633);
                  const zf::Path p2655 = zf::Path::cat(p2654, hp2632);
                  zf::S s2578;
                  {
                    zf::Acc acc2582(st);
                    for (zf::Arcs it2579(st, t2575); it2579.next();) {
                      rt.tick();
                      const zf::Label h2580 = it2579.label;
                      const zf::S t2581 = it2579.target;
                      const zf::Path hp2635 = zf::Path::one(h2580);
                      const zf::Path p2656 = zf::Path::cat(p2655, hp2635);
                      zf::S s2584;
                      {
                        zf::Acc acc2588(st);
                        for (zf::Arcs it2585(st, t2581); it2585.next();) {
                          rt.tick();
                          const zf::Label h2586 = it2585.label;
                          const zf::S t2587 = it2585.target;
                          const zf::Path hp2636 = zf::Path::one(h2586);
                          const zf::Path p2637 = zf::Path::cat(hp2635, hp2636);
                          const zf::Path p2657 = zf::Path::cat(p2656, hp2636);
                          zf::S s2590;
                          {
                            zf::Acc acc2594(st);
                            for (zf::Arcs it2591(st, t2587); it2591.next();) {
                              rt.tick();
                              const zf::Label h2592 = it2591.label;
                              const zf::S t2593 = it2591.target;
                              const zf::Path hp2638 = zf::Path::one(h2592);
                              const zf::Path p2639 = zf::Path::cat(p2637, hp2638);
                              const zf::Path p2658 = zf::Path::cat(p2657, hp2638);
                              zf::S s2596;
                              {
                                zf::Acc acc2600(st);
                                for (zf::Arcs it2597(st, t2593); it2597.next();) {
                                  rt.tick();
                                  const zf::Label h2598 = it2597.label;
                                  const zf::S t2599 = it2597.target;
                                  const zf::Path hp2640 = zf::Path::one(h2598);
                                  const zf::Path p2641 = zf::Path::cat(p2639, hp2640);
                                  const zf::Path p2659 = zf::Path::cat(p2658, hp2640);
                                  zf::S s2602;
                                  {
                                    zf::Acc acc2606(st);
                                    for (zf::Arcs it2603(st, t2599); it2603.next();) {
                                      rt.tick();
                                      const zf::Label h2604 = it2603.label;
                                      const zf::S t2605 = it2603.target;
                                      const zf::Path hp2642 = zf::Path::one(h2604);
                                      const zf::Path p2643 = zf::Path::cat(p2641, hp2642);
                                      const zf::Path p2660 = zf::Path::cat(p2659, hp2642);
                                      zf::S s2608;
                                      {
                                        zf::Acc acc2612(st);
                                        for (zf::Arcs it2609(st, t2605); it2609.next();) {
                                          rt.tick();
                                          const zf::Label h2610 = it2609.label;
                                          const zf::S t2611 = it2609.target;
                                          const zf::Path hp2644 = zf::Path::one(h2610);
                                          const zf::Path p2645 = zf::Path::cat(p2643, hp2644);
                                          const zf::Path p2661 = zf::Path::cat(p2660, hp2644);
                                          zf::S s2614;
                                          {
                                            zf::Acc acc2618(st);
                                            for (zf::Arcs it2615(st, t2611); it2615.next();) {
                                              rt.tick();
                                              const zf::Label h2616 = it2615.label;
                                              const zf::S t2617 = it2615.target;
                                              const zf::Path hp2646 = zf::Path::one(h2616);
                                              const zf::Path p2647 = zf::Path::cat(p2645, hp2646);
                                              const zf::Path p2662 = zf::Path::cat(p2661, hp2646);
                                              zf::S s2620;
                                              {
                                                zf::Acc acc2624(st);
                                                for (zf::Arcs it2621(st, t2617); it2621.next();) {
                                                rt.tick();
                                                const zf::Label h2622 = it2621.label;
                                                const zf::S t2623 = it2621.target;
                                                const zf::Path hp2648 = zf::Path::one(h2622);
                                                const zf::Path p2649 = zf::Path::cat(p2647, hp2648);
                                                const zf::Path p2650 = zf::Path::cat(p2634, p2649);
                                                const zf::S s2651 = r0(rt, p2650, K1, K1);
                                                const zf::Path p2663 = zf::Path::cat(p2662, hp2648);
                                                const zf::S r2625 = zf::mat(st, zf::wrap(zf::base(s2651), p2663));
                                                acc2624.add(r2625);
                                                }
                                                s2620 = acc2624.done();
                                              }
                                              const zf::S r2619 = s2620;
                                              acc2618.add(r2619);
                                            }
                                            s2614 = acc2618.done();
                                          }
                                          const zf::S r2613 = s2614;
                                          acc2612.add(r2613);
                                        }
                                        s2608 = acc2612.done();
                                      }
                                      const zf::S r2607 = s2608;
                                      acc2606.add(r2607);
                                    }
                                    s2602 = acc2606.done();
                                  }
                                  const zf::S r2601 = s2602;
                                  acc2600.add(r2601);
                                }
                                s2596 = acc2600.done();
                              }
                              const zf::S r2595 = s2596;
                              acc2594.add(r2595);
                            }
                            s2590 = acc2594.done();
                          }
                          const zf::S r2589 = s2590;
                          acc2588.add(r2589);
                        }
                        s2584 = acc2588.done();
                      }
                      const zf::S r2583 = s2584;
                      acc2582.add(r2583);
                    }
                    s2578 = acc2582.done();
                  }
                  const zf::S r2577 = s2578;
                  acc2576.add(r2577);
                }
                s2572 = acc2576.done();
              }
              const zf::S r2571 = s2572;
              acc2570.add(r2571);
            }
            s2566 = acc2570.done();
          }
          const zf::S r2565 = s2566;
          acc2564.add(r2565);
        }
        s2560 = acc2564.done();
      }
      const zf::S r2559 = s2560;
      acc2558.add(r2559);
    }
    s2554 = acc2558.done();
  }
  return s2554;
}
static zf::S f3467(zf::Rt& rt, zf::S q3413, const zf::Path& q3451, const zf::Path& q3454, const zf::Path& q3463, zf::S q3464, zf::S q3465, const zf::Path& q3466) {
  zf::Store& st = rt.st;
  zf::S s3468;
  {
    zf::Acc acc3472(st);
    for (zf::Arcs it3469(st, q3413); it3469.next();) {
      rt.tick();
      const zf::Label h3470 = it3469.label;
      const zf::S t3471 = it3469.target;
      const zf::Path hp3546 = zf::Path::one(h3470);
      const zf::Path p3547 = zf::Path::cat(q3451, hp3546);
      const zf::Path p3574 = zf::Path::cat(q3454, hp3546);
      zf::S s3474;
      {
        zf::Acc acc3478(st);
        for (zf::Arcs it3475(st, t3471); it3475.next();) {
          rt.tick();
          const zf::Label h3476 = it3475.label;
          const zf::S t3477 = it3475.target;
          const zf::Path hp3548 = zf::Path::one(h3476);
          const zf::Path p3549 = zf::Path::cat(p3547, hp3548);
          const zf::Path p3575 = zf::Path::cat(p3574, hp3548);
          zf::S s3480;
          {
            zf::Acc acc3484(st);
            for (zf::Arcs it3481(st, t3477); it3481.next();) {
              rt.tick();
              const zf::Label h3482 = it3481.label;
              const zf::S t3483 = it3481.target;
              const zf::Path hp3550 = zf::Path::one(h3482);
              const zf::Path p3551 = zf::Path::cat(p3549, hp3550);
              const zf::Path p3576 = zf::Path::cat(p3575, hp3550);
              zf::S s3486;
              {
                zf::Acc acc3490(st);
                for (zf::Arcs it3487(st, t3483); it3487.next();) {
                  rt.tick();
                  const zf::Label h3488 = it3487.label;
                  const zf::S t3489 = it3487.target;
                  const zf::Path hp3552 = zf::Path::one(h3488);
                  const zf::Path p3553 = zf::Path::cat(p3551, hp3552);
                  const zf::Path p3577 = zf::Path::cat(p3576, hp3552);
                  zf::S s3492;
                  {
                    zf::Acc acc3496(st);
                    for (zf::Arcs it3493(st, t3489); it3493.next();) {
                      rt.tick();
                      const zf::Label h3494 = it3493.label;
                      const zf::S t3495 = it3493.target;
                      const zf::Path hp3554 = zf::Path::one(h3494);
                      const zf::Path p3555 = zf::Path::cat(p3553, hp3554);
                      const zf::Path p3578 = zf::Path::cat(p3577, hp3554);
                      const zf::Path p3579 = zf::Path::cat(q3463, p3578);
                      zf::S s3498;
                      {
                        zf::Acc acc3502(st);
                        for (zf::Arcs it3499(st, t3495); it3499.next();) {
                          rt.tick();
                          const zf::Label h3500 = it3499.label;
                          const zf::S t3501 = it3499.target;
                          const zf::Path hp3556 = zf::Path::one(h3500);
                          const zf::Path p3557 = zf::Path::cat(p3555, hp3556);
                          zf::S s3504;
                          {
                            zf::Acc acc3508(st);
                            for (zf::Arcs it3505(st, t3501); it3505.next();) {
                              rt.tick();
                              const zf::Label h3506 = it3505.label;
                              const zf::S t3507 = it3505.target;
                              const zf::Path hp3558 = zf::Path::one(h3506);
                              const zf::Path p3559 = zf::Path::cat(p3557, hp3558);
                              const zf::Path p3580 = zf::Path::cat(hp3556, hp3558);
                              zf::S s3510;
                              {
                                zf::Acc acc3514(st);
                                for (zf::Arcs it3511(st, t3507); it3511.next();) {
                                  rt.tick();
                                  const zf::Label h3512 = it3511.label;
                                  const zf::S t3513 = it3511.target;
                                  const zf::Path hp3560 = zf::Path::one(h3512);
                                  const zf::Path p3561 = zf::Path::cat(p3559, hp3560);
                                  const zf::Path p3581 = zf::Path::cat(p3580, hp3560);
                                  zf::S s3516;
                                  {
                                    zf::Acc acc3520(st);
                                    for (zf::Arcs it3517(st, t3513); it3517.next();) {
                                      rt.tick();
                                      const zf::Label h3518 = it3517.label;
                                      const zf::S t3519 = it3517.target;
                                      const zf::Path hp3562 = zf::Path::one(h3518);
                                      const zf::Path p3563 = zf::Path::cat(p3561, hp3562);
                                      const zf::Path p3582 = zf::Path::cat(p3581, hp3562);
                                      zf::S s3522;
                                      {
                                        zf::Acc acc3526(st);
                                        for (zf::Arcs it3523(st, t3519); it3523.next();) {
                                          rt.tick();
                                          const zf::Label h3524 = it3523.label;
                                          const zf::S t3525 = it3523.target;
                                          const zf::Path hp3564 = zf::Path::one(h3524);
                                          const zf::Path p3565 = zf::Path::cat(p3563, hp3564);
                                          const zf::Path p3583 = zf::Path::cat(p3582, hp3564);
                                          zf::S s3528;
                                          {
                                            zf::Acc acc3532(st);
                                            for (zf::Arcs it3529(st, t3525); it3529.next();) {
                                              rt.tick();
                                              const zf::Label h3530 = it3529.label;
                                              const zf::S t3531 = it3529.target;
                                              const zf::Path hp3566 = zf::Path::one(h3530);
                                              const zf::Path p3567 = zf::Path::cat(p3565, hp3566);
                                              const zf::Path p3584 = zf::Path::cat(p3583, hp3566);
                                              zf::S s3534;
                                              {
                                                zf::Acc acc3538(st);
                                                for (zf::Arcs it3535(st, t3531); it3535.next();) {
                                                rt.tick();
                                                const zf::Label h3536 = it3535.label;
                                                const zf::S t3537 = it3535.target;
                                                const zf::Path hp3568 = zf::Path::one(h3536);
                                                const zf::Path p3569 = zf::Path::cat(p3567, hp3568);
                                                const zf::Path p3585 = zf::Path::cat(p3584, hp3568);
                                                zf::S s3540;
                                                {
                                                zf::Acc acc3544(st);
                                                for (zf::Arcs it3541(st, t3537); it3541.next();) {
                                                rt.tick();
                                                const zf::Label h3542 = it3541.label;
                                                const zf::S t3543 = it3541.target;
                                                const zf::Path hp3570 = zf::Path::one(h3542);
                                                const zf::Path p3571 = zf::Path::cat(p3569, hp3570);
                                                const zf::S s3572 = st.unwrap(q3464, p3571);
                                                const zf::S s3573 = zf::mat(st, zf::uni(zf::base(s3572), zf::base(q3465)));
                                                const zf::Path p3586 = zf::Path::cat(p3585, hp3570);
                                                const zf::Path p3587 = zf::Path::cat(p3579, p3586);
                                                const zf::Path p3588 = zf::Path::cat(p3587, q3466);
                                                const zf::S r3545 = zf::mat(st, zf::wrap(zf::base(s3573), p3588));
                                                acc3544.add(r3545);
                                                }
                                                s3540 = acc3544.done();
                                                }
                                                const zf::S r3539 = s3540;
                                                acc3538.add(r3539);
                                                }
                                                s3534 = acc3538.done();
                                              }
                                              const zf::S r3533 = s3534;
                                              acc3532.add(r3533);
                                            }
                                            s3528 = acc3532.done();
                                          }
                                          const zf::S r3527 = s3528;
                                          acc3526.add(r3527);
                                        }
                                        s3522 = acc3526.done();
                                      }
                                      const zf::S r3521 = s3522;
                                      acc3520.add(r3521);
                                    }
                                    s3516 = acc3520.done();
                                  }
                                  const zf::S r3515 = s3516;
                                  acc3514.add(r3515);
                                }
                                s3510 = acc3514.done();
                              }
                              const zf::S r3509 = s3510;
                              acc3508.add(r3509);
                            }
                            s3504 = acc3508.done();
                          }
                          const zf::S r3503 = s3504;
                          acc3502.add(r3503);
                        }
                        s3498 = acc3502.done();
                      }
                      const zf::S r3497 = s3498;
                      acc3496.add(r3497);
                    }
                    s3492 = acc3496.done();
                  }
                  const zf::S r3491 = s3492;
                  acc3490.add(r3491);
                }
                s3486 = acc3490.done();
              }
              const zf::S r3485 = s3486;
              acc3484.add(r3485);
            }
            s3480 = acc3484.done();
          }
          const zf::S r3479 = s3480;
          acc3478.add(r3479);
        }
        s3474 = acc3478.done();
      }
      const zf::S r3473 = s3474;
      acc3472.add(r3473);
    }
    s3468 = acc3472.done();
  }
  return s3468;
}
static zf::S f3298(zf::Rt& rt, zf::S q3254, zf::S q3255, zf::S q3256, const zf::Path& q3297) {
  zf::Store& st = rt.st;
  zf::S s3299;
  {
    zf::Acc acc3303(st);
    for (zf::Arcs it3300(st, q3254); it3300.next();) {
      rt.tick();
      const zf::Label h3301 = it3300.label;
      const zf::S t3302 = it3300.target;
      const zf::Path hp3414 = zf::Path::one(h3301);
      zf::S s3305;
      {
        zf::Acc acc3309(st);
        for (zf::Arcs it3306(st, t3302); it3306.next();) {
          rt.tick();
          const zf::Label h3307 = it3306.label;
          const zf::S t3308 = it3306.target;
          const zf::Path hp3415 = zf::Path::one(h3307);
          const zf::Path p3416 = zf::Path::cat(hp3414, hp3415);
          zf::S s3311;
          {
            zf::Acc acc3315(st);
            for (zf::Arcs it3312(st, t3308); it3312.next();) {
              rt.tick();
              const zf::Label h3313 = it3312.label;
              const zf::S t3314 = it3312.target;
              const zf::Path hp3417 = zf::Path::one(h3313);
              const zf::Path p3418 = zf::Path::cat(p3416, hp3417);
              zf::S s3317;
              {
                zf::Acc acc3321(st);
                for (zf::Arcs it3318(st, t3314); it3318.next();) {
                  rt.tick();
                  const zf::Label h3319 = it3318.label;
                  const zf::S t3320 = it3318.target;
                  const zf::Path hp3419 = zf::Path::one(h3319);
                  const zf::Path p3420 = zf::Path::cat(p3418, hp3419);
                  zf::S s3323;
                  {
                    zf::Acc acc3327(st);
                    for (zf::Arcs it3324(st, t3320); it3324.next();) {
                      rt.tick();
                      const zf::Label h3325 = it3324.label;
                      const zf::S t3326 = it3324.target;
                      const zf::Path hp3421 = zf::Path::one(h3325);
                      const zf::Path p3422 = zf::Path::cat(p3420, hp3421);
                      zf::S s3329;
                      {
                        zf::Acc acc3333(st);
                        for (zf::Arcs it3330(st, t3326); it3330.next();) {
                          rt.tick();
                          const zf::Label h3331 = it3330.label;
                          const zf::S t3332 = it3330.target;
                          const zf::Path hp3423 = zf::Path::one(h3331);
                          const zf::Path p3424 = zf::Path::cat(p3422, hp3423);
                          zf::S s3335;
                          {
                            zf::Acc acc3339(st);
                            for (zf::Arcs it3336(st, t3332); it3336.next();) {
                              rt.tick();
                              const zf::Label h3337 = it3336.label;
                              const zf::S t3338 = it3336.target;
                              const zf::Path hp3425 = zf::Path::one(h3337);
                              const zf::Path p3426 = zf::Path::cat(p3424, hp3425);
                              zf::S s3341;
                              {
                                zf::Acc acc3345(st);
                                for (zf::Arcs it3342(st, t3338); it3342.next();) {
                                  rt.tick();
                                  const zf::Label h3343 = it3342.label;
                                  const zf::S t3344 = it3342.target;
                                  const zf::Path hp3427 = zf::Path::one(h3343);
                                  const zf::Path p3428 = zf::Path::cat(p3426, hp3427);
                                  zf::S s3347;
                                  {
                                    zf::Acc acc3351(st);
                                    for (zf::Arcs it3348(st, t3344); it3348.next();) {
                                      rt.tick();
                                      const zf::Label h3349 = it3348.label;
                                      const zf::S t3350 = it3348.target;
                                      const zf::Path hp3429 = zf::Path::one(h3349);
                                      const zf::Path p3430 = zf::Path::cat(p3428, hp3429);
                                      zf::S s3353;
                                      {
                                        zf::Acc acc3357(st);
                                        for (zf::Arcs it3354(st, t3350); it3354.next();) {
                                          rt.tick();
                                          const zf::Label h3355 = it3354.label;
                                          const zf::S t3356 = it3354.target;
                                          const zf::Path hp3431 = zf::Path::one(h3355);
                                          const zf::Path p3432 = zf::Path::cat(p3430, hp3431);
                                          const zf::Path p3455 = zf::Path::cat(hp3429, hp3431);
                                          zf::S s3359;
                                          {
                                            zf::Acc acc3363(st);
                                            for (zf::Arcs it3360(st, t3356); it3360.next();) {
                                              rt.tick();
                                              const zf::Label h3361 = it3360.label;
                                              const zf::S t3362 = it3360.target;
                                              const zf::Path hp3433 = zf::Path::one(h3361);
                                              const zf::Path p3434 = zf::Path::cat(p3432, hp3433);
                                              const zf::Path p3456 = zf::Path::cat(p3455, hp3433);
                                              zf::S s3365;
                                              {
                                                zf::Acc acc3369(st);
                                                for (zf::Arcs it3366(st, t3362); it3366.next();) {
                                                rt.tick();
                                                const zf::Label h3367 = it3366.label;
                                                const zf::S t3368 = it3366.target;
                                                const zf::Path hp3435 = zf::Path::one(h3367);
                                                const zf::Path p3436 = zf::Path::cat(p3434, hp3435);
                                                const zf::Path p3457 = zf::Path::cat(p3456, hp3435);
                                                zf::S s3371;
                                                {
                                                zf::Acc acc3375(st);
                                                for (zf::Arcs it3372(st, t3368); it3372.next();) {
                                                rt.tick();
                                                const zf::Label h3373 = it3372.label;
                                                const zf::S t3374 = it3372.target;
                                                const zf::Path hp3437 = zf::Path::one(h3373);
                                                const zf::Path p3438 = zf::Path::cat(p3436, hp3437);
                                                const zf::Path p3458 = zf::Path::cat(p3457, hp3437);
                                                zf::S s3377;
                                                {
                                                zf::Acc acc3381(st);
                                                for (zf::Arcs it3378(st, t3374); it3378.next();) {
                                                rt.tick();
                                                const zf::Label h3379 = it3378.label;
                                                const zf::S t3380 = it3378.target;
                                                const zf::Path hp3439 = zf::Path::one(h3379);
                                                const zf::Path p3440 = zf::Path::cat(p3438, hp3439);
                                                const zf::Path p3459 = zf::Path::cat(p3458, hp3439);
                                                zf::S s3383;
                                                {
                                                zf::Acc acc3387(st);
                                                for (zf::Arcs it3384(st, t3380); it3384.next();) {
                                                rt.tick();
                                                const zf::Label h3385 = it3384.label;
                                                const zf::S t3386 = it3384.target;
                                                const zf::Path hp3441 = zf::Path::one(h3385);
                                                const zf::Path p3442 = zf::Path::cat(p3440, hp3441);
                                                const zf::Path p3460 = zf::Path::cat(p3459, hp3441);
                                                zf::S s3389;
                                                {
                                                zf::Acc acc3393(st);
                                                for (zf::Arcs it3390(st, t3386); it3390.next();) {
                                                rt.tick();
                                                const zf::Label h3391 = it3390.label;
                                                const zf::S t3392 = it3390.target;
                                                const zf::Path hp3443 = zf::Path::one(h3391);
                                                const zf::Path p3444 = zf::Path::cat(p3442, hp3443);
                                                const zf::Path p3461 = zf::Path::cat(p3460, hp3443);
                                                const zf::Path p3462 = zf::Path::cat(p3428, p3461);
                                                zf::S s3395;
                                                {
                                                zf::Acc acc3399(st);
                                                for (zf::Arcs it3396(st, t3392); it3396.next();) {
                                                rt.tick();
                                                const zf::Label h3397 = it3396.label;
                                                const zf::S t3398 = it3396.target;
                                                const zf::Path hp3445 = zf::Path::one(h3397);
                                                const zf::Path p3446 = zf::Path::cat(p3444, hp3445);
                                                zf::S s3401;
                                                {
                                                zf::Acc acc3405(st);
                                                for (zf::Arcs it3402(st, t3398); it3402.next();) {
                                                rt.tick();
                                                const zf::Label h3403 = it3402.label;
                                                const zf::S t3404 = it3402.target;
                                                const zf::Path hp3447 = zf::Path::one(h3403);
                                                const zf::Path p3448 = zf::Path::cat(p3446, hp3447);
                                                const zf::Path p3452 = zf::Path::cat(hp3445, hp3447);
                                                zf::S s3407;
                                                {
                                                zf::Acc acc3411(st);
                                                for (zf::Arcs it3408(st, t3404); it3408.next();) {
                                                rt.tick();
                                                const zf::Label h3409 = it3408.label;
                                                const zf::S t3410 = it3408.target;
                                                const zf::Path hp3449 = zf::Path::one(h3409);
                                                const zf::Path p3450 = zf::Path::cat(p3448, hp3449);
                                                const zf::Path p3453 = zf::Path::cat(p3452, hp3449);
                                                const zf::S s3589 = f3467(rt, t3410, p3450, p3453, p3462, q3255, q3256, q3297);
                                                const zf::S r3412 = s3589;
                                                acc3411.add(r3412);
                                                }
                                                s3407 = acc3411.done();
                                                }
                                                const zf::S r3406 = s3407;
                                                acc3405.add(r3406);
                                                }
                                                s3401 = acc3405.done();
                                                }
                                                const zf::S r3400 = s3401;
                                                acc3399.add(r3400);
                                                }
                                                s3395 = acc3399.done();
                                                }
                                                const zf::S r3394 = s3395;
                                                acc3393.add(r3394);
                                                }
                                                s3389 = acc3393.done();
                                                }
                                                const zf::S r3388 = s3389;
                                                acc3387.add(r3388);
                                                }
                                                s3383 = acc3387.done();
                                                }
                                                const zf::S r3382 = s3383;
                                                acc3381.add(r3382);
                                                }
                                                s3377 = acc3381.done();
                                                }
                                                const zf::S r3376 = s3377;
                                                acc3375.add(r3376);
                                                }
                                                s3371 = acc3375.done();
                                                }
                                                const zf::S r3370 = s3371;
                                                acc3369.add(r3370);
                                                }
                                                s3365 = acc3369.done();
                                              }
                                              const zf::S r3364 = s3365;
                                              acc3363.add(r3364);
                                            }
                                            s3359 = acc3363.done();
                                          }
                                          const zf::S r3358 = s3359;
                                          acc3357.add(r3358);
                                        }
                                        s3353 = acc3357.done();
                                      }
                                      const zf::S r3352 = s3353;
                                      acc3351.add(r3352);
                                    }
                                    s3347 = acc3351.done();
                                  }
                                  const zf::S r3346 = s3347;
                                  acc3345.add(r3346);
                                }
                                s3341 = acc3345.done();
                              }
                              const zf::S r3340 = s3341;
                              acc3339.add(r3340);
                            }
                            s3335 = acc3339.done();
                          }
                          const zf::S r3334 = s3335;
                          acc3333.add(r3334);
                        }
                        s3329 = acc3333.done();
                      }
                      const zf::S r3328 = s3329;
                      acc3327.add(r3328);
                    }
                    s3323 = acc3327.done();
                  }
                  const zf::S r3322 = s3323;
                  acc3321.add(r3322);
                }
                s3317 = acc3321.done();
              }
              const zf::S r3316 = s3317;
              acc3315.add(r3316);
            }
            s3311 = acc3315.done();
          }
          const zf::S r3310 = s3311;
          acc3309.add(r3310);
        }
        s3305 = acc3309.done();
      }
      const zf::S r3304 = s3305;
      acc3303.add(r3304);
    }
    s3299 = acc3303.done();
  }
  return s3299;
}
static zf::S f3138(zf::Rt& rt, zf::S q3095, const zf::Path& q3105, const zf::Path& q3121, const zf::Path& q3136, zf::S q3137) {
  zf::Store& st = rt.st;
  zf::S s3139;
  {
    zf::Acc acc3143(st);
    for (zf::Arcs it3140(st, q3095); it3140.next();) {
      rt.tick();
      const zf::Label h3141 = it3140.label;
      const zf::S t3142 = it3140.target;
      const zf::Path hp3257 = zf::Path::one(h3141);
      const zf::Path p3258 = zf::Path::cat(q3105, hp3257);
      zf::S s3145;
      {
        zf::Acc acc3149(st);
        for (zf::Arcs it3146(st, t3142); it3146.next();) {
          rt.tick();
          const zf::Label h3147 = it3146.label;
          const zf::S t3148 = it3146.target;
          const zf::Path hp3259 = zf::Path::one(h3147);
          const zf::Path p3260 = zf::Path::cat(p3258, hp3259);
          zf::S s3151;
          {
            zf::Acc acc3155(st);
            for (zf::Arcs it3152(st, t3148); it3152.next();) {
              rt.tick();
              const zf::Label h3153 = it3152.label;
              const zf::S t3154 = it3152.target;
              const zf::Path hp3261 = zf::Path::one(h3153);
              const zf::Path p3262 = zf::Path::cat(p3260, hp3261);
              const zf::Path p3263 = zf::Path::cat(q3121, p3262);
              zf::S s3157;
              {
                zf::Acc acc3161(st);
                for (zf::Arcs it3158(st, t3154); it3158.next();) {
                  rt.tick();
                  const zf::Label h3159 = it3158.label;
                  const zf::S t3160 = it3158.target;
                  const zf::Path hp3264 = zf::Path::one(h3159);
                  zf::S s3163;
                  {
                    zf::Acc acc3167(st);
                    for (zf::Arcs it3164(st, t3160); it3164.next();) {
                      rt.tick();
                      const zf::Label h3165 = it3164.label;
                      const zf::S t3166 = it3164.target;
                      const zf::Path hp3265 = zf::Path::one(h3165);
                      const zf::Path p3266 = zf::Path::cat(hp3264, hp3265);
                      zf::S s3169;
                      {
                        zf::Acc acc3173(st);
                        for (zf::Arcs it3170(st, t3166); it3170.next();) {
                          rt.tick();
                          const zf::Label h3171 = it3170.label;
                          const zf::S t3172 = it3170.target;
                          const zf::Path hp3267 = zf::Path::one(h3171);
                          const zf::Path p3268 = zf::Path::cat(p3266, hp3267);
                          zf::S s3175;
                          {
                            zf::Acc acc3179(st);
                            for (zf::Arcs it3176(st, t3172); it3176.next();) {
                              rt.tick();
                              const zf::Label h3177 = it3176.label;
                              const zf::S t3178 = it3176.target;
                              const zf::Path hp3269 = zf::Path::one(h3177);
                              const zf::Path p3270 = zf::Path::cat(p3268, hp3269);
                              zf::S s3181;
                              {
                                zf::Acc acc3185(st);
                                for (zf::Arcs it3182(st, t3178); it3182.next();) {
                                  rt.tick();
                                  const zf::Label h3183 = it3182.label;
                                  const zf::S t3184 = it3182.target;
                                  const zf::Path hp3271 = zf::Path::one(h3183);
                                  const zf::Path p3272 = zf::Path::cat(p3270, hp3271);
                                  zf::S s3187;
                                  {
                                    zf::Acc acc3191(st);
                                    for (zf::Arcs it3188(st, t3184); it3188.next();) {
                                      rt.tick();
                                      const zf::Label h3189 = it3188.label;
                                      const zf::S t3190 = it3188.target;
                                      const zf::Path hp3273 = zf::Path::one(h3189);
                                      const zf::Path p3274 = zf::Path::cat(p3272, hp3273);
                                      zf::S s3193;
                                      {
                                        zf::Acc acc3197(st);
                                        for (zf::Arcs it3194(st, t3190); it3194.next();) {
                                          rt.tick();
                                          const zf::Label h3195 = it3194.label;
                                          const zf::S t3196 = it3194.target;
                                          const zf::Path hp3275 = zf::Path::one(h3195);
                                          const zf::Path p3276 = zf::Path::cat(p3274, hp3275);
                                          zf::S s3199;
                                          {
                                            zf::Acc acc3203(st);
                                            for (zf::Arcs it3200(st, t3196); it3200.next();) {
                                              rt.tick();
                                              const zf::Label h3201 = it3200.label;
                                              const zf::S t3202 = it3200.target;
                                              const zf::Path hp3277 = zf::Path::one(h3201);
                                              const zf::Path p3278 = zf::Path::cat(p3276, hp3277);
                                              const zf::Path p3279 = zf::Path::cat(p3263, p3278);
                                              zf::S s3205;
                                              {
                                                zf::Acc acc3209(st);
                                                for (zf::Arcs it3206(st, t3202); it3206.next();) {
                                                rt.tick();
                                                const zf::Label h3207 = it3206.label;
                                                const zf::S t3208 = it3206.target;
                                                const zf::Path hp3280 = zf::Path::one(h3207);
                                                zf::S s3211;
                                                {
                                                zf::Acc acc3215(st);
                                                for (zf::Arcs it3212(st, t3208); it3212.next();) {
                                                rt.tick();
                                                const zf::Label h3213 = it3212.label;
                                                const zf::S t3214 = it3212.target;
                                                const zf::Path hp3281 = zf::Path::one(h3213);
                                                const zf::Path p3282 = zf::Path::cat(hp3280, hp3281);
                                                zf::S s3217;
                                                {
                                                zf::Acc acc3221(st);
                                                for (zf::Arcs it3218(st, t3214); it3218.next();) {
                                                rt.tick();
                                                const zf::Label h3219 = it3218.label;
                                                const zf::S t3220 = it3218.target;
                                                const zf::Path hp3283 = zf::Path::one(h3219);
                                                const zf::Path p3284 = zf::Path::cat(p3282, hp3283);
                                                zf::S s3223;
                                                {
                                                zf::Acc acc3227(st);
                                                for (zf::Arcs it3224(st, t3220); it3224.next();) {
                                                rt.tick();
                                                const zf::Label h3225 = it3224.label;
                                                const zf::S t3226 = it3224.target;
                                                const zf::Path hp3285 = zf::Path::one(h3225);
                                                const zf::Path p3286 = zf::Path::cat(p3284, hp3285);
                                                zf::S s3229;
                                                {
                                                zf::Acc acc3233(st);
                                                for (zf::Arcs it3230(st, t3226); it3230.next();) {
                                                rt.tick();
                                                const zf::Label h3231 = it3230.label;
                                                const zf::S t3232 = it3230.target;
                                                const zf::Path hp3287 = zf::Path::one(h3231);
                                                const zf::Path p3288 = zf::Path::cat(p3286, hp3287);
                                                zf::S s3235;
                                                {
                                                zf::Acc acc3239(st);
                                                for (zf::Arcs it3236(st, t3232); it3236.next();) {
                                                rt.tick();
                                                const zf::Label h3237 = it3236.label;
                                                const zf::S t3238 = it3236.target;
                                                const zf::Path hp3289 = zf::Path::one(h3237);
                                                const zf::Path p3290 = zf::Path::cat(p3288, hp3289);
                                                zf::S s3241;
                                                {
                                                zf::Acc acc3245(st);
                                                for (zf::Arcs it3242(st, t3238); it3242.next();) {
                                                rt.tick();
                                                const zf::Label h3243 = it3242.label;
                                                const zf::S t3244 = it3242.target;
                                                const zf::Path hp3291 = zf::Path::one(h3243);
                                                const zf::Path p3292 = zf::Path::cat(p3290, hp3291);
                                                zf::S s3247;
                                                {
                                                zf::Acc acc3251(st);
                                                for (zf::Arcs it3248(st, t3244); it3248.next();) {
                                                rt.tick();
                                                const zf::Label h3249 = it3248.label;
                                                const zf::S t3250 = it3248.target;
                                                const zf::S s3253 = st.unwrap(t3250, K1);
                                                const zf::Path hp3293 = zf::Path::one(h3249);
                                                const zf::Path p3294 = zf::Path::cat(p3292, hp3293);
                                                const zf::Path p3295 = zf::Path::cat(p3279, p3294);
                                                const zf::Path p3296 = zf::Path::cat(q3136, p3295);
                                                const zf::S s3590 = f3298(rt, zf::mat(st, zf::sub(zf::base(L0), zf::base(s3253))), q3137, t3250, p3296);
                                                const zf::S r3252 = s3590;
                                                acc3251.add(r3252);
                                                }
                                                s3247 = acc3251.done();
                                                }
                                                const zf::S r3246 = s3247;
                                                acc3245.add(r3246);
                                                }
                                                s3241 = acc3245.done();
                                                }
                                                const zf::S r3240 = s3241;
                                                acc3239.add(r3240);
                                                }
                                                s3235 = acc3239.done();
                                                }
                                                const zf::S r3234 = s3235;
                                                acc3233.add(r3234);
                                                }
                                                s3229 = acc3233.done();
                                                }
                                                const zf::S r3228 = s3229;
                                                acc3227.add(r3228);
                                                }
                                                s3223 = acc3227.done();
                                                }
                                                const zf::S r3222 = s3223;
                                                acc3221.add(r3222);
                                                }
                                                s3217 = acc3221.done();
                                                }
                                                const zf::S r3216 = s3217;
                                                acc3215.add(r3216);
                                                }
                                                s3211 = acc3215.done();
                                                }
                                                const zf::S r3210 = s3211;
                                                acc3209.add(r3210);
                                                }
                                                s3205 = acc3209.done();
                                              }
                                              const zf::S r3204 = s3205;
                                              acc3203.add(r3204);
                                            }
                                            s3199 = acc3203.done();
                                          }
                                          const zf::S r3198 = s3199;
                                          acc3197.add(r3198);
                                        }
                                        s3193 = acc3197.done();
                                      }
                                      const zf::S r3192 = s3193;
                                      acc3191.add(r3192);
                                    }
                                    s3187 = acc3191.done();
                                  }
                                  const zf::S r3186 = s3187;
                                  acc3185.add(r3186);
                                }
                                s3181 = acc3185.done();
                              }
                              const zf::S r3180 = s3181;
                              acc3179.add(r3180);
                            }
                            s3175 = acc3179.done();
                          }
                          const zf::S r3174 = s3175;
                          acc3173.add(r3174);
                        }
                        s3169 = acc3173.done();
                      }
                      const zf::S r3168 = s3169;
                      acc3167.add(r3168);
                    }
                    s3163 = acc3167.done();
                  }
                  const zf::S r3162 = s3163;
                  acc3161.add(r3162);
                }
                s3157 = acc3161.done();
              }
              const zf::S r3156 = s3157;
              acc3155.add(r3156);
            }
            s3151 = acc3155.done();
          }
          const zf::S r3150 = s3151;
          acc3149.add(r3150);
        }
        s3145 = acc3149.done();
      }
      const zf::S r3144 = s3145;
      acc3143.add(r3144);
    }
    s3139 = acc3143.done();
  }
  return s3139;
}
static zf::S f2980(zf::Rt& rt, zf::S q2938, const zf::Path& q2942, const zf::Path& q2977, const zf::Path& q2978, zf::S q2979) {
  zf::Store& st = rt.st;
  zf::S s2981;
  {
    zf::Acc acc2985(st);
    for (zf::Arcs it2982(st, q2938); it2982.next();) {
      rt.tick();
      const zf::Label h2983 = it2982.label;
      const zf::S t2984 = it2982.target;
      const zf::Path hp3122 = zf::Path::one(h2983);
      const zf::Path p3123 = zf::Path::cat(q2942, hp3122);
      zf::S s2987;
      {
        zf::Acc acc2991(st);
        for (zf::Arcs it2988(st, t2984); it2988.next();) {
          rt.tick();
          const zf::Label h2989 = it2988.label;
          const zf::S t2990 = it2988.target;
          const zf::Path hp3124 = zf::Path::one(h2989);
          const zf::Path p3125 = zf::Path::cat(p3123, hp3124);
          zf::S s2993;
          {
            zf::Acc acc2997(st);
            for (zf::Arcs it2994(st, t2990); it2994.next();) {
              rt.tick();
              const zf::Label h2995 = it2994.label;
              const zf::S t2996 = it2994.target;
              const zf::Path hp3126 = zf::Path::one(h2995);
              const zf::Path p3127 = zf::Path::cat(p3125, hp3126);
              zf::S s2999;
              {
                zf::Acc acc3003(st);
                for (zf::Arcs it3000(st, t2996); it3000.next();) {
                  rt.tick();
                  const zf::Label h3001 = it3000.label;
                  const zf::S t3002 = it3000.target;
                  const zf::Path hp3128 = zf::Path::one(h3001);
                  const zf::Path p3129 = zf::Path::cat(p3127, hp3128);
                  zf::S s3005;
                  {
                    zf::Acc acc3009(st);
                    for (zf::Arcs it3006(st, t3002); it3006.next();) {
                      rt.tick();
                      const zf::Label h3007 = it3006.label;
                      const zf::S t3008 = it3006.target;
                      const zf::Path hp3130 = zf::Path::one(h3007);
                      const zf::Path p3131 = zf::Path::cat(p3129, hp3130);
                      zf::S s3011;
                      {
                        zf::Acc acc3015(st);
                        for (zf::Arcs it3012(st, t3008); it3012.next();) {
                          rt.tick();
                          const zf::Label h3013 = it3012.label;
                          const zf::S t3014 = it3012.target;
                          const zf::Path hp3132 = zf::Path::one(h3013);
                          const zf::Path p3133 = zf::Path::cat(p3131, hp3132);
                          const zf::Path p3134 = zf::Path::cat(q2977, p3133);
                          const zf::Path p3135 = zf::Path::cat(q2978, p3134);
                          zf::S s3017;
                          {
                            zf::Acc acc3021(st);
                            for (zf::Arcs it3018(st, t3014); it3018.next();) {
                              rt.tick();
                              const zf::Label h3019 = it3018.label;
                              const zf::S t3020 = it3018.target;
                              const zf::Path hp3106 = zf::Path::one(h3019);
                              zf::S s3023;
                              {
                                zf::Acc acc3027(st);
                                for (zf::Arcs it3024(st, t3020); it3024.next();) {
                                  rt.tick();
                                  const zf::Label h3025 = it3024.label;
                                  const zf::S t3026 = it3024.target;
                                  const zf::Path hp3107 = zf::Path::one(h3025);
                                  const zf::Path p3108 = zf::Path::cat(hp3106, hp3107);
                                  zf::S s3029;
                                  {
                                    zf::Acc acc3033(st);
                                    for (zf::Arcs it3030(st, t3026); it3030.next();) {
                                      rt.tick();
                                      const zf::Label h3031 = it3030.label;
                                      const zf::S t3032 = it3030.target;
                                      const zf::Path hp3109 = zf::Path::one(h3031);
                                      const zf::Path p3110 = zf::Path::cat(p3108, hp3109);
                                      zf::S s3035;
                                      {
                                        zf::Acc acc3039(st);
                                        for (zf::Arcs it3036(st, t3032); it3036.next();) {
                                          rt.tick();
                                          const zf::Label h3037 = it3036.label;
                                          const zf::S t3038 = it3036.target;
                                          const zf::Path hp3111 = zf::Path::one(h3037);
                                          const zf::Path p3112 = zf::Path::cat(p3110, hp3111);
                                          zf::S s3041;
                                          {
                                            zf::Acc acc3045(st);
                                            for (zf::Arcs it3042(st, t3038); it3042.next();) {
                                              rt.tick();
                                              const zf::Label h3043 = it3042.label;
                                              const zf::S t3044 = it3042.target;
                                              const zf::Path hp3113 = zf::Path::one(h3043);
                                              const zf::Path p3114 = zf::Path::cat(p3112, hp3113);
                                              zf::S s3047;
                                              {
                                                zf::Acc acc3051(st);
                                                for (zf::Arcs it3048(st, t3044); it3048.next();) {
                                                rt.tick();
                                                const zf::Label h3049 = it3048.label;
                                                const zf::S t3050 = it3048.target;
                                                const zf::Path hp3115 = zf::Path::one(h3049);
                                                const zf::Path p3116 = zf::Path::cat(p3114, hp3115);
                                                zf::S s3053;
                                                {
                                                zf::Acc acc3057(st);
                                                for (zf::Arcs it3054(st, t3050); it3054.next();) {
                                                rt.tick();
                                                const zf::Label h3055 = it3054.label;
                                                const zf::S t3056 = it3054.target;
                                                const zf::Path hp3117 = zf::Path::one(h3055);
                                                const zf::Path p3118 = zf::Path::cat(p3116, hp3117);
                                                zf::S s3059;
                                                {
                                                zf::Acc acc3063(st);
                                                for (zf::Arcs it3060(st, t3056); it3060.next();) {
                                                rt.tick();
                                                const zf::Label h3061 = it3060.label;
                                                const zf::S t3062 = it3060.target;
                                                const zf::Path hp3119 = zf::Path::one(h3061);
                                                const zf::Path p3120 = zf::Path::cat(p3118, hp3119);
                                                zf::S s3065;
                                                {
                                                zf::Acc acc3069(st);
                                                for (zf::Arcs it3066(st, t3062); it3066.next();) {
                                                rt.tick();
                                                const zf::Label h3067 = it3066.label;
                                                const zf::S t3068 = it3066.target;
                                                const zf::Path hp3096 = zf::Path::one(h3067);
                                                zf::S s3071;
                                                {
                                                zf::Acc acc3075(st);
                                                for (zf::Arcs it3072(st, t3068); it3072.next();) {
                                                rt.tick();
                                                const zf::Label h3073 = it3072.label;
                                                const zf::S t3074 = it3072.target;
                                                const zf::Path hp3097 = zf::Path::one(h3073);
                                                const zf::Path p3098 = zf::Path::cat(hp3096, hp3097);
                                                zf::S s3077;
                                                {
                                                zf::Acc acc3081(st);
                                                for (zf::Arcs it3078(st, t3074); it3078.next();) {
                                                rt.tick();
                                                const zf::Label h3079 = it3078.label;
                                                const zf::S t3080 = it3078.target;
                                                const zf::Path hp3099 = zf::Path::one(h3079);
                                                const zf::Path p3100 = zf::Path::cat(p3098, hp3099);
                                                zf::S s3083;
                                                {
                                                zf::Acc acc3087(st);
                                                for (zf::Arcs it3084(st, t3080); it3084.next();) {
                                                rt.tick();
                                                const zf::Label h3085 = it3084.label;
                                                const zf::S t3086 = it3084.target;
                                                const zf::Path hp3101 = zf::Path::one(h3085);
                                                const zf::Path p3102 = zf::Path::cat(p3100, hp3101);
                                                zf::S s3089;
                                                {
                                                zf::Acc acc3093(st);
                                                for (zf::Arcs it3090(st, t3086); it3090.next();) {
                                                rt.tick();
                                                const zf::Label h3091 = it3090.label;
                                                const zf::S t3092 = it3090.target;
                                                const zf::Path hp3103 = zf::Path::one(h3091);
                                                const zf::Path p3104 = zf::Path::cat(p3102, hp3103);
                                                const zf::S s3591 = f3138(rt, t3092, p3104, p3120, p3135, q2979);
                                                const zf::S r3094 = s3591;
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
                                      const zf::S r3034 = s3035;
                                      acc3033.add(r3034);
                                    }
                                    s3029 = acc3033.done();
                                  }
                                  const zf::S r3028 = s3029;
                                  acc3027.add(r3028);
                                }
                                s3023 = acc3027.done();
                              }
                              const zf::S r3022 = s3023;
                              acc3021.add(r3022);
                            }
                            s3017 = acc3021.done();
                          }
                          const zf::S r3016 = s3017;
                          acc3015.add(r3016);
                        }
                        s3011 = acc3015.done();
                      }
                      const zf::S r3010 = s3011;
                      acc3009.add(r3010);
                    }
                    s3005 = acc3009.done();
                  }
                  const zf::S r3004 = s3005;
                  acc3003.add(r3004);
                }
                s2999 = acc3003.done();
              }
              const zf::S r2998 = s2999;
              acc2997.add(r2998);
            }
            s2993 = acc2997.done();
          }
          const zf::S r2992 = s2993;
          acc2991.add(r2992);
        }
        s2987 = acc2991.done();
      }
      const zf::S r2986 = s2987;
      acc2985.add(r2986);
    }
    s2981 = acc2985.done();
  }
  return s2981;
}
static zf::S f2823(zf::Rt& rt, zf::S q2781, const zf::Path& q2795, const zf::Path& q2821, zf::S q2822) {
  zf::Store& st = rt.st;
  zf::S s2824;
  {
    zf::Acc acc2828(st);
    for (zf::Arcs it2825(st, q2781); it2825.next();) {
      rt.tick();
      const zf::Label h2826 = it2825.label;
      const zf::S t2827 = it2825.target;
      const zf::Path hp2943 = zf::Path::one(h2826);
      const zf::Path p2944 = zf::Path::cat(q2795, hp2943);
      zf::S s2830;
      {
        zf::Acc acc2834(st);
        for (zf::Arcs it2831(st, t2827); it2831.next();) {
          rt.tick();
          const zf::Label h2832 = it2831.label;
          const zf::S t2833 = it2831.target;
          const zf::Path hp2945 = zf::Path::one(h2832);
          zf::S s2836;
          {
            zf::Acc acc2840(st);
            for (zf::Arcs it2837(st, t2833); it2837.next();) {
              rt.tick();
              const zf::Label h2838 = it2837.label;
              const zf::S t2839 = it2837.target;
              const zf::Path hp2946 = zf::Path::one(h2838);
              const zf::Path p2947 = zf::Path::cat(hp2945, hp2946);
              zf::S s2842;
              {
                zf::Acc acc2846(st);
                for (zf::Arcs it2843(st, t2839); it2843.next();) {
                  rt.tick();
                  const zf::Label h2844 = it2843.label;
                  const zf::S t2845 = it2843.target;
                  const zf::Path hp2948 = zf::Path::one(h2844);
                  const zf::Path p2949 = zf::Path::cat(p2947, hp2948);
                  zf::S s2848;
                  {
                    zf::Acc acc2852(st);
                    for (zf::Arcs it2849(st, t2845); it2849.next();) {
                      rt.tick();
                      const zf::Label h2850 = it2849.label;
                      const zf::S t2851 = it2849.target;
                      const zf::Path hp2950 = zf::Path::one(h2850);
                      const zf::Path p2951 = zf::Path::cat(p2949, hp2950);
                      zf::S s2854;
                      {
                        zf::Acc acc2858(st);
                        for (zf::Arcs it2855(st, t2851); it2855.next();) {
                          rt.tick();
                          const zf::Label h2856 = it2855.label;
                          const zf::S t2857 = it2855.target;
                          const zf::Path hp2952 = zf::Path::one(h2856);
                          const zf::Path p2953 = zf::Path::cat(p2951, hp2952);
                          zf::S s2860;
                          {
                            zf::Acc acc2864(st);
                            for (zf::Arcs it2861(st, t2857); it2861.next();) {
                              rt.tick();
                              const zf::Label h2862 = it2861.label;
                              const zf::S t2863 = it2861.target;
                              const zf::Path hp2954 = zf::Path::one(h2862);
                              const zf::Path p2955 = zf::Path::cat(p2953, hp2954);
                              zf::S s2866;
                              {
                                zf::Acc acc2870(st);
                                for (zf::Arcs it2867(st, t2863); it2867.next();) {
                                  rt.tick();
                                  const zf::Label h2868 = it2867.label;
                                  const zf::S t2869 = it2867.target;
                                  const zf::Path hp2956 = zf::Path::one(h2868);
                                  const zf::Path p2957 = zf::Path::cat(p2955, hp2956);
                                  zf::S s2872;
                                  {
                                    zf::Acc acc2876(st);
                                    for (zf::Arcs it2873(st, t2869); it2873.next();) {
                                      rt.tick();
                                      const zf::Label h2874 = it2873.label;
                                      const zf::S t2875 = it2873.target;
                                      const zf::Path hp2958 = zf::Path::one(h2874);
                                      const zf::Path p2959 = zf::Path::cat(p2957, hp2958);
                                      const zf::Path p2960 = zf::Path::cat(p2944, p2959);
                                      zf::S s2878;
                                      {
                                        zf::Acc acc2882(st);
                                        for (zf::Arcs it2879(st, t2875); it2879.next();) {
                                          rt.tick();
                                          const zf::Label h2880 = it2879.label;
                                          const zf::S t2881 = it2879.target;
                                          const zf::Path hp2961 = zf::Path::one(h2880);
                                          zf::S s2884;
                                          {
                                            zf::Acc acc2888(st);
                                            for (zf::Arcs it2885(st, t2881); it2885.next();) {
                                              rt.tick();
                                              const zf::Label h2886 = it2885.label;
                                              const zf::S t2887 = it2885.target;
                                              const zf::Path hp2962 = zf::Path::one(h2886);
                                              const zf::Path p2963 = zf::Path::cat(hp2961, hp2962);
                                              zf::S s2890;
                                              {
                                                zf::Acc acc2894(st);
                                                for (zf::Arcs it2891(st, t2887); it2891.next();) {
                                                rt.tick();
                                                const zf::Label h2892 = it2891.label;
                                                const zf::S t2893 = it2891.target;
                                                const zf::Path hp2964 = zf::Path::one(h2892);
                                                const zf::Path p2965 = zf::Path::cat(p2963, hp2964);
                                                zf::S s2896;
                                                {
                                                zf::Acc acc2900(st);
                                                for (zf::Arcs it2897(st, t2893); it2897.next();) {
                                                rt.tick();
                                                const zf::Label h2898 = it2897.label;
                                                const zf::S t2899 = it2897.target;
                                                const zf::Path hp2966 = zf::Path::one(h2898);
                                                const zf::Path p2967 = zf::Path::cat(p2965, hp2966);
                                                zf::S s2902;
                                                {
                                                zf::Acc acc2906(st);
                                                for (zf::Arcs it2903(st, t2899); it2903.next();) {
                                                rt.tick();
                                                const zf::Label h2904 = it2903.label;
                                                const zf::S t2905 = it2903.target;
                                                const zf::Path hp2968 = zf::Path::one(h2904);
                                                const zf::Path p2969 = zf::Path::cat(p2967, hp2968);
                                                zf::S s2908;
                                                {
                                                zf::Acc acc2912(st);
                                                for (zf::Arcs it2909(st, t2905); it2909.next();) {
                                                rt.tick();
                                                const zf::Label h2910 = it2909.label;
                                                const zf::S t2911 = it2909.target;
                                                const zf::Path hp2970 = zf::Path::one(h2910);
                                                const zf::Path p2971 = zf::Path::cat(p2969, hp2970);
                                                zf::S s2914;
                                                {
                                                zf::Acc acc2918(st);
                                                for (zf::Arcs it2915(st, t2911); it2915.next();) {
                                                rt.tick();
                                                const zf::Label h2916 = it2915.label;
                                                const zf::S t2917 = it2915.target;
                                                const zf::Path hp2972 = zf::Path::one(h2916);
                                                const zf::Path p2973 = zf::Path::cat(p2971, hp2972);
                                                zf::S s2920;
                                                {
                                                zf::Acc acc2924(st);
                                                for (zf::Arcs it2921(st, t2917); it2921.next();) {
                                                rt.tick();
                                                const zf::Label h2922 = it2921.label;
                                                const zf::S t2923 = it2921.target;
                                                const zf::Path hp2974 = zf::Path::one(h2922);
                                                const zf::Path p2975 = zf::Path::cat(p2973, hp2974);
                                                const zf::Path p2976 = zf::Path::cat(p2960, p2975);
                                                zf::S s2926;
                                                {
                                                zf::Acc acc2930(st);
                                                for (zf::Arcs it2927(st, t2923); it2927.next();) {
                                                rt.tick();
                                                const zf::Label h2928 = it2927.label;
                                                const zf::S t2929 = it2927.target;
                                                const zf::Path hp2939 = zf::Path::one(h2928);
                                                zf::S s2932;
                                                {
                                                zf::Acc acc2936(st);
                                                for (zf::Arcs it2933(st, t2929); it2933.next();) {
                                                rt.tick();
                                                const zf::Label h2934 = it2933.label;
                                                const zf::S t2935 = it2933.target;
                                                const zf::Path hp2940 = zf::Path::one(h2934);
                                                const zf::Path p2941 = zf::Path::cat(hp2939, hp2940);
                                                const zf::S s3592 = f2980(rt, t2935, p2941, p2976, q2821, q2822);
                                                const zf::S r2937 = s3592;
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
                                      const zf::S r2877 = s2878;
                                      acc2876.add(r2877);
                                    }
                                    s2872 = acc2876.done();
                                  }
                                  const zf::S r2871 = s2872;
                                  acc2870.add(r2871);
                                }
                                s2866 = acc2870.done();
                              }
                              const zf::S r2865 = s2866;
                              acc2864.add(r2865);
                            }
                            s2860 = acc2864.done();
                          }
                          const zf::S r2859 = s2860;
                          acc2858.add(r2859);
                        }
                        s2854 = acc2858.done();
                      }
                      const zf::S r2853 = s2854;
                      acc2852.add(r2853);
                    }
                    s2848 = acc2852.done();
                  }
                  const zf::S r2847 = s2848;
                  acc2846.add(r2847);
                }
                s2842 = acc2846.done();
              }
              const zf::S r2841 = s2842;
              acc2840.add(r2841);
            }
            s2836 = acc2840.done();
          }
          const zf::S r2835 = s2836;
          acc2834.add(r2835);
        }
        s2830 = acc2834.done();
      }
      const zf::S r2829 = s2830;
      acc2828.add(r2829);
    }
    s2824 = acc2828.done();
  }
  return s2824;
}
static zf::S f2666(zf::Rt& rt, zf::S q2338, const zf::Path& q2346, const zf::Path& q2378, zf::S q2665) {
  zf::Store& st = rt.st;
  zf::S s2667;
  {
    zf::Acc acc2671(st);
    for (zf::Arcs it2668(st, q2338); it2668.next();) {
      rt.tick();
      const zf::Label h2669 = it2668.label;
      const zf::S t2670 = it2668.target;
      const zf::Path hp2796 = zf::Path::one(h2669);
      const zf::Path p2797 = zf::Path::cat(q2346, hp2796);
      zf::S s2673;
      {
        zf::Acc acc2677(st);
        for (zf::Arcs it2674(st, t2670); it2674.next();) {
          rt.tick();
          const zf::Label h2675 = it2674.label;
          const zf::S t2676 = it2674.target;
          const zf::Path hp2798 = zf::Path::one(h2675);
          const zf::Path p2799 = zf::Path::cat(p2797, hp2798);
          zf::S s2679;
          {
            zf::Acc acc2683(st);
            for (zf::Arcs it2680(st, t2676); it2680.next();) {
              rt.tick();
              const zf::Label h2681 = it2680.label;
              const zf::S t2682 = it2680.target;
              const zf::Path hp2800 = zf::Path::one(h2681);
              const zf::Path p2801 = zf::Path::cat(p2799, hp2800);
              zf::S s2685;
              {
                zf::Acc acc2689(st);
                for (zf::Arcs it2686(st, t2682); it2686.next();) {
                  rt.tick();
                  const zf::Label h2687 = it2686.label;
                  const zf::S t2688 = it2686.target;
                  const zf::Path hp2802 = zf::Path::one(h2687);
                  const zf::Path p2803 = zf::Path::cat(p2801, hp2802);
                  const zf::Path p2804 = zf::Path::cat(q2378, p2803);
                  zf::S s2691;
                  {
                    zf::Acc acc2695(st);
                    for (zf::Arcs it2692(st, t2688); it2692.next();) {
                      rt.tick();
                      const zf::Label h2693 = it2692.label;
                      const zf::S t2694 = it2692.target;
                      const zf::Path hp2805 = zf::Path::one(h2693);
                      zf::S s2697;
                      {
                        zf::Acc acc2701(st);
                        for (zf::Arcs it2698(st, t2694); it2698.next();) {
                          rt.tick();
                          const zf::Label h2699 = it2698.label;
                          const zf::S t2700 = it2698.target;
                          const zf::Path hp2806 = zf::Path::one(h2699);
                          const zf::Path p2807 = zf::Path::cat(hp2805, hp2806);
                          zf::S s2703;
                          {
                            zf::Acc acc2707(st);
                            for (zf::Arcs it2704(st, t2700); it2704.next();) {
                              rt.tick();
                              const zf::Label h2705 = it2704.label;
                              const zf::S t2706 = it2704.target;
                              const zf::Path hp2808 = zf::Path::one(h2705);
                              const zf::Path p2809 = zf::Path::cat(p2807, hp2808);
                              zf::S s2709;
                              {
                                zf::Acc acc2713(st);
                                for (zf::Arcs it2710(st, t2706); it2710.next();) {
                                  rt.tick();
                                  const zf::Label h2711 = it2710.label;
                                  const zf::S t2712 = it2710.target;
                                  const zf::Path hp2810 = zf::Path::one(h2711);
                                  const zf::Path p2811 = zf::Path::cat(p2809, hp2810);
                                  zf::S s2715;
                                  {
                                    zf::Acc acc2719(st);
                                    for (zf::Arcs it2716(st, t2712); it2716.next();) {
                                      rt.tick();
                                      const zf::Label h2717 = it2716.label;
                                      const zf::S t2718 = it2716.target;
                                      const zf::Path hp2812 = zf::Path::one(h2717);
                                      const zf::Path p2813 = zf::Path::cat(p2811, hp2812);
                                      zf::S s2721;
                                      {
                                        zf::Acc acc2725(st);
                                        for (zf::Arcs it2722(st, t2718); it2722.next();) {
                                          rt.tick();
                                          const zf::Label h2723 = it2722.label;
                                          const zf::S t2724 = it2722.target;
                                          const zf::Path hp2814 = zf::Path::one(h2723);
                                          const zf::Path p2815 = zf::Path::cat(p2813, hp2814);
                                          zf::S s2727;
                                          {
                                            zf::Acc acc2731(st);
                                            for (zf::Arcs it2728(st, t2724); it2728.next();) {
                                              rt.tick();
                                              const zf::Label h2729 = it2728.label;
                                              const zf::S t2730 = it2728.target;
                                              const zf::Path hp2816 = zf::Path::one(h2729);
                                              const zf::Path p2817 = zf::Path::cat(p2815, hp2816);
                                              zf::S s2733;
                                              {
                                                zf::Acc acc2737(st);
                                                for (zf::Arcs it2734(st, t2730); it2734.next();) {
                                                rt.tick();
                                                const zf::Label h2735 = it2734.label;
                                                const zf::S t2736 = it2734.target;
                                                const zf::Path hp2818 = zf::Path::one(h2735);
                                                const zf::Path p2819 = zf::Path::cat(p2817, hp2818);
                                                const zf::Path p2820 = zf::Path::cat(p2804, p2819);
                                                zf::S s2739;
                                                {
                                                zf::Acc acc2743(st);
                                                for (zf::Arcs it2740(st, t2736); it2740.next();) {
                                                rt.tick();
                                                const zf::Label h2741 = it2740.label;
                                                const zf::S t2742 = it2740.target;
                                                const zf::Path hp2782 = zf::Path::one(h2741);
                                                zf::S s2745;
                                                {
                                                zf::Acc acc2749(st);
                                                for (zf::Arcs it2746(st, t2742); it2746.next();) {
                                                rt.tick();
                                                const zf::Label h2747 = it2746.label;
                                                const zf::S t2748 = it2746.target;
                                                const zf::Path hp2783 = zf::Path::one(h2747);
                                                const zf::Path p2784 = zf::Path::cat(hp2782, hp2783);
                                                zf::S s2751;
                                                {
                                                zf::Acc acc2755(st);
                                                for (zf::Arcs it2752(st, t2748); it2752.next();) {
                                                rt.tick();
                                                const zf::Label h2753 = it2752.label;
                                                const zf::S t2754 = it2752.target;
                                                const zf::Path hp2785 = zf::Path::one(h2753);
                                                const zf::Path p2786 = zf::Path::cat(p2784, hp2785);
                                                zf::S s2757;
                                                {
                                                zf::Acc acc2761(st);
                                                for (zf::Arcs it2758(st, t2754); it2758.next();) {
                                                rt.tick();
                                                const zf::Label h2759 = it2758.label;
                                                const zf::S t2760 = it2758.target;
                                                const zf::Path hp2787 = zf::Path::one(h2759);
                                                const zf::Path p2788 = zf::Path::cat(p2786, hp2787);
                                                zf::S s2763;
                                                {
                                                zf::Acc acc2767(st);
                                                for (zf::Arcs it2764(st, t2760); it2764.next();) {
                                                rt.tick();
                                                const zf::Label h2765 = it2764.label;
                                                const zf::S t2766 = it2764.target;
                                                const zf::Path hp2789 = zf::Path::one(h2765);
                                                const zf::Path p2790 = zf::Path::cat(p2788, hp2789);
                                                zf::S s2769;
                                                {
                                                zf::Acc acc2773(st);
                                                for (zf::Arcs it2770(st, t2766); it2770.next();) {
                                                rt.tick();
                                                const zf::Label h2771 = it2770.label;
                                                const zf::S t2772 = it2770.target;
                                                const zf::Path hp2791 = zf::Path::one(h2771);
                                                const zf::Path p2792 = zf::Path::cat(p2790, hp2791);
                                                zf::S s2775;
                                                {
                                                zf::Acc acc2779(st);
                                                for (zf::Arcs it2776(st, t2772); it2776.next();) {
                                                rt.tick();
                                                const zf::Label h2777 = it2776.label;
                                                const zf::S t2778 = it2776.target;
                                                const zf::Path hp2793 = zf::Path::one(h2777);
                                                const zf::Path p2794 = zf::Path::cat(p2792, hp2793);
                                                const zf::S s3593 = f2823(rt, t2778, p2794, p2820, q2665);
                                                const zf::S r2780 = s3593;
                                                acc2779.add(r2780);
                                                }
                                                s2775 = acc2779.done();
                                                }
                                                const zf::S r2774 = s2775;
                                                acc2773.add(r2774);
                                                }
                                                s2769 = acc2773.done();
                                                }
                                                const zf::S r2768 = s2769;
                                                acc2767.add(r2768);
                                                }
                                                s2763 = acc2767.done();
                                                }
                                                const zf::S r2762 = s2763;
                                                acc2761.add(r2762);
                                                }
                                                s2757 = acc2761.done();
                                                }
                                                const zf::S r2756 = s2757;
                                                acc2755.add(r2756);
                                                }
                                                s2751 = acc2755.done();
                                                }
                                                const zf::S r2750 = s2751;
                                                acc2749.add(r2750);
                                                }
                                                s2745 = acc2749.done();
                                                }
                                                const zf::S r2744 = s2745;
                                                acc2743.add(r2744);
                                                }
                                                s2739 = acc2743.done();
                                                }
                                                const zf::S r2738 = s2739;
                                                acc2737.add(r2738);
                                                }
                                                s2733 = acc2737.done();
                                              }
                                              const zf::S r2732 = s2733;
                                              acc2731.add(r2732);
                                            }
                                            s2727 = acc2731.done();
                                          }
                                          const zf::S r2726 = s2727;
                                          acc2725.add(r2726);
                                        }
                                        s2721 = acc2725.done();
                                      }
                                      const zf::S r2720 = s2721;
                                      acc2719.add(r2720);
                                    }
                                    s2715 = acc2719.done();
                                  }
                                  const zf::S r2714 = s2715;
                                  acc2713.add(r2714);
                                }
                                s2709 = acc2713.done();
                              }
                              const zf::S r2708 = s2709;
                              acc2707.add(r2708);
                            }
                            s2703 = acc2707.done();
                          }
                          const zf::S r2702 = s2703;
                          acc2701.add(r2702);
                        }
                        s2697 = acc2701.done();
                      }
                      const zf::S r2696 = s2697;
                      acc2695.add(r2696);
                    }
                    s2691 = acc2695.done();
                  }
                  const zf::S r2690 = s2691;
                  acc2689.add(r2690);
                }
                s2685 = acc2689.done();
              }
              const zf::S r2684 = s2685;
              acc2683.add(r2684);
            }
            s2679 = acc2683.done();
          }
          const zf::S r2678 = s2679;
          acc2677.add(r2678);
        }
        s2673 = acc2677.done();
      }
      const zf::S r2672 = s2673;
      acc2671.add(r2672);
    }
    s2667 = acc2671.done();
  }
  return s2667;
}
static zf::S f3772(zf::Rt& rt, zf::S q3716, const zf::Path& q3724, const zf::Path& q3756, const zf::Path& q3757, zf::S q3759, zf::S q3761, zf::S q3763, zf::S q3765, zf::S q3767, const zf::Path& q3768, const zf::Path& q3769, const zf::Path& q3770, const zf::Path& q3771) {
  zf::Store& st = rt.st;
  zf::S s3773;
  {
    zf::Acc acc3777(st);
    for (zf::Arcs it3774(st, q3716); it3774.next();) {
      rt.tick();
      const zf::Label h3775 = it3774.label;
      const zf::S t3776 = it3774.target;
      const zf::Path hp3845 = zf::Path::one(h3775);
      const zf::Path p3846 = zf::Path::cat(q3724, hp3845);
      zf::S s3779;
      {
        zf::Acc acc3783(st);
        for (zf::Arcs it3780(st, t3776); it3780.next();) {
          rt.tick();
          const zf::Label h3781 = it3780.label;
          const zf::S t3782 = it3780.target;
          const zf::Path hp3847 = zf::Path::one(h3781);
          const zf::Path p3848 = zf::Path::cat(p3846, hp3847);
          zf::S s3785;
          {
            zf::Acc acc3789(st);
            for (zf::Arcs it3786(st, t3782); it3786.next();) {
              rt.tick();
              const zf::Label h3787 = it3786.label;
              const zf::S t3788 = it3786.target;
              const zf::Path hp3849 = zf::Path::one(h3787);
              const zf::Path p3850 = zf::Path::cat(p3848, hp3849);
              zf::S s3791;
              {
                zf::Acc acc3795(st);
                for (zf::Arcs it3792(st, t3788); it3792.next();) {
                  rt.tick();
                  const zf::Label h3793 = it3792.label;
                  const zf::S t3794 = it3792.target;
                  const zf::Path hp3851 = zf::Path::one(h3793);
                  const zf::Path p3852 = zf::Path::cat(p3850, hp3851);
                  const zf::Path p3853 = zf::Path::cat(q3756, p3852);
                  zf::S s3797;
                  {
                    zf::Acc acc3801(st);
                    for (zf::Arcs it3798(st, t3794); it3798.next();) {
                      rt.tick();
                      const zf::Label h3799 = it3798.label;
                      const zf::S t3800 = it3798.target;
                      const zf::Path hp3854 = zf::Path::one(h3799);
                      zf::S s3803;
                      {
                        zf::Acc acc3807(st);
                        for (zf::Arcs it3804(st, t3800); it3804.next();) {
                          rt.tick();
                          const zf::Label h3805 = it3804.label;
                          const zf::S t3806 = it3804.target;
                          const zf::Path hp3855 = zf::Path::one(h3805);
                          const zf::Path p3856 = zf::Path::cat(hp3854, hp3855);
                          zf::S s3809;
                          {
                            zf::Acc acc3813(st);
                            for (zf::Arcs it3810(st, t3806); it3810.next();) {
                              rt.tick();
                              const zf::Label h3811 = it3810.label;
                              const zf::S t3812 = it3810.target;
                              const zf::Path hp3857 = zf::Path::one(h3811);
                              const zf::Path p3858 = zf::Path::cat(p3856, hp3857);
                              zf::S s3815;
                              {
                                zf::Acc acc3819(st);
                                for (zf::Arcs it3816(st, t3812); it3816.next();) {
                                  rt.tick();
                                  const zf::Label h3817 = it3816.label;
                                  const zf::S t3818 = it3816.target;
                                  const zf::Path hp3859 = zf::Path::one(h3817);
                                  const zf::Path p3860 = zf::Path::cat(p3858, hp3859);
                                  zf::S s3821;
                                  {
                                    zf::Acc acc3825(st);
                                    for (zf::Arcs it3822(st, t3818); it3822.next();) {
                                      rt.tick();
                                      const zf::Label h3823 = it3822.label;
                                      const zf::S t3824 = it3822.target;
                                      const zf::Path hp3861 = zf::Path::one(h3823);
                                      const zf::Path p3862 = zf::Path::cat(p3860, hp3861);
                                      zf::S s3827;
                                      {
                                        zf::Acc acc3831(st);
                                        for (zf::Arcs it3828(st, t3824); it3828.next();) {
                                          rt.tick();
                                          const zf::Label h3829 = it3828.label;
                                          const zf::S t3830 = it3828.target;
                                          const zf::Path hp3863 = zf::Path::one(h3829);
                                          const zf::Path p3864 = zf::Path::cat(p3862, hp3863);
                                          zf::S s3833;
                                          {
                                            zf::Acc acc3837(st);
                                            for (zf::Arcs it3834(st, t3830); it3834.next();) {
                                              rt.tick();
                                              const zf::Label h3835 = it3834.label;
                                              const zf::S t3836 = it3834.target;
                                              const zf::Path hp3865 = zf::Path::one(h3835);
                                              const zf::Path p3866 = zf::Path::cat(p3864, hp3865);
                                              zf::S s3839;
                                              {
                                                zf::Acc acc3843(st);
                                                for (zf::Arcs it3840(st, t3836); it3840.next();) {
                                                rt.tick();
                                                const zf::Label h3841 = it3840.label;
                                                const zf::S t3842 = it3840.target;
                                                const zf::Path hp3867 = zf::Path::one(h3841);
                                                const zf::Path p3868 = zf::Path::cat(p3866, hp3867);
                                                const zf::Path p3869 = zf::Path::cat(p3853, p3868);
                                                const zf::S s3870 = zf::mat(st, zf::single(st, p3869));
                                                const zf::S s3871 = st.unwrap(q3761, p3869);
                                                const zf::S s3872 = st.unwrap(q3763, p3869);
                                                const zf::S s3873 = st.unwrap(q3765, p3869);
                                                const zf::S s3874 = st.unwrap(q3767, p3869);
                                                const zf::S r3844 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s3870), q3757)), zf::mat(st, zf::wrap(zf::base(q3759), p3869)), zf::mat(st, zf::cat(zf::uni(zf::base(s3871), zf::base(s3872)), zf::mat(st, zf::uni(zf::base(s3873), zf::base(s3874)))))}));
                                                acc3843.add(r3844);
                                                }
                                                s3839 = acc3843.done();
                                              }
                                              const zf::S r3838 = s3839;
                                              acc3837.add(r3838);
                                            }
                                            s3833 = acc3837.done();
                                          }
                                          const zf::S r3832 = s3833;
                                          acc3831.add(r3832);
                                        }
                                        s3827 = acc3831.done();
                                      }
                                      const zf::S r3826 = s3827;
                                      acc3825.add(r3826);
                                    }
                                    s3821 = acc3825.done();
                                  }
                                  const zf::S r3820 = s3821;
                                  acc3819.add(r3820);
                                }
                                s3815 = acc3819.done();
                              }
                              const zf::S r3814 = s3815;
                              acc3813.add(r3814);
                            }
                            s3809 = acc3813.done();
                          }
                          const zf::S r3808 = s3809;
                          acc3807.add(r3808);
                        }
                        s3803 = acc3807.done();
                      }
                      const zf::S r3802 = s3803;
                      acc3801.add(r3802);
                    }
                    s3797 = acc3801.done();
                  }
                  const zf::S r3796 = s3797;
                  acc3795.add(r3796);
                }
                s3791 = acc3795.done();
              }
              const zf::S r3790 = s3791;
              acc3789.add(r3790);
            }
            s3785 = acc3789.done();
          }
          const zf::S r3784 = s3785;
          acc3783.add(r3784);
        }
        s3779 = acc3783.done();
      }
      const zf::S r3778 = s3779;
      acc3777.add(r3778);
    }
    s3773 = acc3777.done();
  }
  return s3773;
}
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s3596 = st.unwrap(L1, a2);
  const zf::S s3758 = zf::mat(st, zf::single(st, a0));
  const zf::S s3760 = st.unwrap(L2, a1);
  const zf::S s3762 = st.unwrap(L3, a1);
  const zf::S s3764 = st.unwrap(L2, a0);
  const zf::S s3766 = st.unwrap(L3, a0);
  zf::S s3595;
  {
    zf::Acc acc3600(st);
    for (zf::Arcs it3597(st, s3596); it3597.next();) {
      rt.tick();
      const zf::Label h3598 = it3597.label;
      const zf::S t3599 = it3597.target;
      const zf::Path hp3725 = zf::Path::one(h3598);
      zf::S s3602;
      {
        zf::Acc acc3606(st);
        for (zf::Arcs it3603(st, t3599); it3603.next();) {
          rt.tick();
          const zf::Label h3604 = it3603.label;
          const zf::S t3605 = it3603.target;
          const zf::Path hp3726 = zf::Path::one(h3604);
          const zf::Path p3727 = zf::Path::cat(hp3725, hp3726);
          zf::S s3608;
          {
            zf::Acc acc3612(st);
            for (zf::Arcs it3609(st, t3605); it3609.next();) {
              rt.tick();
              const zf::Label h3610 = it3609.label;
              const zf::S t3611 = it3609.target;
              const zf::Path hp3728 = zf::Path::one(h3610);
              const zf::Path p3729 = zf::Path::cat(p3727, hp3728);
              zf::S s3614;
              {
                zf::Acc acc3618(st);
                for (zf::Arcs it3615(st, t3611); it3615.next();) {
                  rt.tick();
                  const zf::Label h3616 = it3615.label;
                  const zf::S t3617 = it3615.target;
                  const zf::Path hp3730 = zf::Path::one(h3616);
                  const zf::Path p3731 = zf::Path::cat(p3729, hp3730);
                  zf::S s3620;
                  {
                    zf::Acc acc3624(st);
                    for (zf::Arcs it3621(st, t3617); it3621.next();) {
                      rt.tick();
                      const zf::Label h3622 = it3621.label;
                      const zf::S t3623 = it3621.target;
                      const zf::Path hp3732 = zf::Path::one(h3622);
                      const zf::Path p3733 = zf::Path::cat(p3731, hp3732);
                      zf::S s3626;
                      {
                        zf::Acc acc3630(st);
                        for (zf::Arcs it3627(st, t3623); it3627.next();) {
                          rt.tick();
                          const zf::Label h3628 = it3627.label;
                          const zf::S t3629 = it3627.target;
                          const zf::Path hp3734 = zf::Path::one(h3628);
                          const zf::Path p3735 = zf::Path::cat(p3733, hp3734);
                          zf::S s3632;
                          {
                            zf::Acc acc3636(st);
                            for (zf::Arcs it3633(st, t3629); it3633.next();) {
                              rt.tick();
                              const zf::Label h3634 = it3633.label;
                              const zf::S t3635 = it3633.target;
                              const zf::Path hp3736 = zf::Path::one(h3634);
                              const zf::Path p3737 = zf::Path::cat(p3735, hp3736);
                              zf::S s3638;
                              {
                                zf::Acc acc3642(st);
                                for (zf::Arcs it3639(st, t3635); it3639.next();) {
                                  rt.tick();
                                  const zf::Label h3640 = it3639.label;
                                  const zf::S t3641 = it3639.target;
                                  const zf::Path hp3738 = zf::Path::one(h3640);
                                  const zf::Path p3739 = zf::Path::cat(p3737, hp3738);
                                  zf::S s3644;
                                  {
                                    zf::Acc acc3648(st);
                                    for (zf::Arcs it3645(st, t3641); it3645.next();) {
                                      rt.tick();
                                      const zf::Label h3646 = it3645.label;
                                      const zf::S t3647 = it3645.target;
                                      const zf::Path hp3740 = zf::Path::one(h3646);
                                      zf::S s3650;
                                      {
                                        zf::Acc acc3654(st);
                                        for (zf::Arcs it3651(st, t3647); it3651.next();) {
                                          rt.tick();
                                          const zf::Label h3652 = it3651.label;
                                          const zf::S t3653 = it3651.target;
                                          const zf::Path hp3741 = zf::Path::one(h3652);
                                          const zf::Path p3742 = zf::Path::cat(hp3740, hp3741);
                                          zf::S s3656;
                                          {
                                            zf::Acc acc3660(st);
                                            for (zf::Arcs it3657(st, t3653); it3657.next();) {
                                              rt.tick();
                                              const zf::Label h3658 = it3657.label;
                                              const zf::S t3659 = it3657.target;
                                              const zf::Path hp3743 = zf::Path::one(h3658);
                                              const zf::Path p3744 = zf::Path::cat(p3742, hp3743);
                                              zf::S s3662;
                                              {
                                                zf::Acc acc3666(st);
                                                for (zf::Arcs it3663(st, t3659); it3663.next();) {
                                                rt.tick();
                                                const zf::Label h3664 = it3663.label;
                                                const zf::S t3665 = it3663.target;
                                                const zf::Path hp3745 = zf::Path::one(h3664);
                                                const zf::Path p3746 = zf::Path::cat(p3744, hp3745);
                                                zf::S s3668;
                                                {
                                                zf::Acc acc3672(st);
                                                for (zf::Arcs it3669(st, t3665); it3669.next();) {
                                                rt.tick();
                                                const zf::Label h3670 = it3669.label;
                                                const zf::S t3671 = it3669.target;
                                                const zf::Path hp3747 = zf::Path::one(h3670);
                                                const zf::Path p3748 = zf::Path::cat(p3746, hp3747);
                                                zf::S s3674;
                                                {
                                                zf::Acc acc3678(st);
                                                for (zf::Arcs it3675(st, t3671); it3675.next();) {
                                                rt.tick();
                                                const zf::Label h3676 = it3675.label;
                                                const zf::S t3677 = it3675.target;
                                                const zf::Path hp3749 = zf::Path::one(h3676);
                                                const zf::Path p3750 = zf::Path::cat(p3748, hp3749);
                                                zf::S s3680;
                                                {
                                                zf::Acc acc3684(st);
                                                for (zf::Arcs it3681(st, t3677); it3681.next();) {
                                                rt.tick();
                                                const zf::Label h3682 = it3681.label;
                                                const zf::S t3683 = it3681.target;
                                                const zf::Path hp3751 = zf::Path::one(h3682);
                                                const zf::Path p3752 = zf::Path::cat(p3750, hp3751);
                                                zf::S s3686;
                                                {
                                                zf::Acc acc3690(st);
                                                for (zf::Arcs it3687(st, t3683); it3687.next();) {
                                                rt.tick();
                                                const zf::Label h3688 = it3687.label;
                                                const zf::S t3689 = it3687.target;
                                                const zf::Path hp3753 = zf::Path::one(h3688);
                                                const zf::Path p3754 = zf::Path::cat(p3752, hp3753);
                                                const zf::Path p3755 = zf::Path::cat(p3739, p3754);
                                                zf::S s3692;
                                                {
                                                zf::Acc acc3696(st);
                                                for (zf::Arcs it3693(st, t3689); it3693.next();) {
                                                rt.tick();
                                                const zf::Label h3694 = it3693.label;
                                                const zf::S t3695 = it3693.target;
                                                const zf::Path hp3717 = zf::Path::one(h3694);
                                                zf::S s3698;
                                                {
                                                zf::Acc acc3702(st);
                                                for (zf::Arcs it3699(st, t3695); it3699.next();) {
                                                rt.tick();
                                                const zf::Label h3700 = it3699.label;
                                                const zf::S t3701 = it3699.target;
                                                const zf::Path hp3718 = zf::Path::one(h3700);
                                                const zf::Path p3719 = zf::Path::cat(hp3717, hp3718);
                                                zf::S s3704;
                                                {
                                                zf::Acc acc3708(st);
                                                for (zf::Arcs it3705(st, t3701); it3705.next();) {
                                                rt.tick();
                                                const zf::Label h3706 = it3705.label;
                                                const zf::S t3707 = it3705.target;
                                                const zf::Path hp3720 = zf::Path::one(h3706);
                                                const zf::Path p3721 = zf::Path::cat(p3719, hp3720);
                                                zf::S s3710;
                                                {
                                                zf::Acc acc3714(st);
                                                for (zf::Arcs it3711(st, t3707); it3711.next();) {
                                                rt.tick();
                                                const zf::Label h3712 = it3711.label;
                                                const zf::S t3713 = it3711.target;
                                                const zf::Path hp3722 = zf::Path::one(h3712);
                                                const zf::Path p3723 = zf::Path::cat(p3721, hp3722);
                                                const zf::S s3875 = f3772(rt, t3713, p3723, p3755, a1, s3758, s3760, s3762, s3764, s3766, a0, a0, a1, a2);
                                                const zf::S r3715 = s3875;
                                                acc3714.add(r3715);
                                                }
                                                s3710 = acc3714.done();
                                                }
                                                const zf::S r3709 = s3710;
                                                acc3708.add(r3709);
                                                }
                                                s3704 = acc3708.done();
                                                }
                                                const zf::S r3703 = s3704;
                                                acc3702.add(r3703);
                                                }
                                                s3698 = acc3702.done();
                                                }
                                                const zf::S r3697 = s3698;
                                                acc3696.add(r3697);
                                                }
                                                s3692 = acc3696.done();
                                                }
                                                const zf::S r3691 = s3692;
                                                acc3690.add(r3691);
                                                }
                                                s3686 = acc3690.done();
                                                }
                                                const zf::S r3685 = s3686;
                                                acc3684.add(r3685);
                                                }
                                                s3680 = acc3684.done();
                                                }
                                                const zf::S r3679 = s3680;
                                                acc3678.add(r3679);
                                                }
                                                s3674 = acc3678.done();
                                                }
                                                const zf::S r3673 = s3674;
                                                acc3672.add(r3673);
                                                }
                                                s3668 = acc3672.done();
                                                }
                                                const zf::S r3667 = s3668;
                                                acc3666.add(r3667);
                                                }
                                                s3662 = acc3666.done();
                                              }
                                              const zf::S r3661 = s3662;
                                              acc3660.add(r3661);
                                            }
                                            s3656 = acc3660.done();
                                          }
                                          const zf::S r3655 = s3656;
                                          acc3654.add(r3655);
                                        }
                                        s3650 = acc3654.done();
                                      }
                                      const zf::S r3649 = s3650;
                                      acc3648.add(r3649);
                                    }
                                    s3644 = acc3648.done();
                                  }
                                  const zf::S r3643 = s3644;
                                  acc3642.add(r3643);
                                }
                                s3638 = acc3642.done();
                              }
                              const zf::S r3637 = s3638;
                              acc3636.add(r3637);
                            }
                            s3632 = acc3636.done();
                          }
                          const zf::S r3631 = s3632;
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
    s3595 = acc3600.done();
  }
  return zf::mat(st, zf::inter(zf::base(s3595), zf::cat(zf::base(s3596), s3596)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 4);
  L1 = rt.st.lit(L1d, L1e, 10);
  L2 = rt.st.lit(L2d, L2e, 16);
  L3 = rt.st.lit(L3d, L3e, 10);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s4;
  {
    zf::Acc acc8(st);
    for (zf::Arcs it5(st, L0); it5.next();) {
      rt.tick();
      const zf::Label h6 = it5.label;
      const zf::S t7 = it5.target;
      const zf::Path hp133 = zf::Path::one(h6);
      zf::S s10;
      {
        zf::Acc acc14(st);
        for (zf::Arcs it11(st, t7); it11.next();) {
          rt.tick();
          const zf::Label h12 = it11.label;
          const zf::S t13 = it11.target;
          const zf::Path hp134 = zf::Path::one(h12);
          const zf::Path p135 = zf::Path::cat(hp133, hp134);
          zf::S s16;
          {
            zf::Acc acc20(st);
            for (zf::Arcs it17(st, t13); it17.next();) {
              rt.tick();
              const zf::Label h18 = it17.label;
              const zf::S t19 = it17.target;
              const zf::Path hp136 = zf::Path::one(h18);
              const zf::Path p137 = zf::Path::cat(p135, hp136);
              zf::S s22;
              {
                zf::Acc acc26(st);
                for (zf::Arcs it23(st, t19); it23.next();) {
                  rt.tick();
                  const zf::Label h24 = it23.label;
                  const zf::S t25 = it23.target;
                  const zf::Path hp138 = zf::Path::one(h24);
                  const zf::Path p139 = zf::Path::cat(p137, hp138);
                  zf::S s28;
                  {
                    zf::Acc acc32(st);
                    for (zf::Arcs it29(st, t25); it29.next();) {
                      rt.tick();
                      const zf::Label h30 = it29.label;
                      const zf::S t31 = it29.target;
                      const zf::Path hp140 = zf::Path::one(h30);
                      const zf::Path p141 = zf::Path::cat(p139, hp140);
                      zf::S s34;
                      {
                        zf::Acc acc38(st);
                        for (zf::Arcs it35(st, t31); it35.next();) {
                          rt.tick();
                          const zf::Label h36 = it35.label;
                          const zf::S t37 = it35.target;
                          const zf::Path hp142 = zf::Path::one(h36);
                          const zf::Path p143 = zf::Path::cat(p141, hp142);
                          zf::S s40;
                          {
                            zf::Acc acc44(st);
                            for (zf::Arcs it41(st, t37); it41.next();) {
                              rt.tick();
                              const zf::Label h42 = it41.label;
                              const zf::S t43 = it41.target;
                              const zf::Path hp144 = zf::Path::one(h42);
                              const zf::Path p145 = zf::Path::cat(p143, hp144);
                              zf::S s46;
                              {
                                zf::Acc acc50(st);
                                for (zf::Arcs it47(st, t43); it47.next();) {
                                  rt.tick();
                                  const zf::Label h48 = it47.label;
                                  const zf::S t49 = it47.target;
                                  const zf::Path hp146 = zf::Path::one(h48);
                                  const zf::Path p147 = zf::Path::cat(p145, hp146);
                                  zf::S s52;
                                  {
                                    zf::Acc acc56(st);
                                    for (zf::Arcs it53(st, t49); it53.next();) {
                                      rt.tick();
                                      const zf::Label h54 = it53.label;
                                      const zf::S t55 = it53.target;
                                      const zf::Path hp148 = zf::Path::one(h54);
                                      zf::S s58;
                                      {
                                        zf::Acc acc62(st);
                                        for (zf::Arcs it59(st, t55); it59.next();) {
                                          rt.tick();
                                          const zf::Label h60 = it59.label;
                                          const zf::S t61 = it59.target;
                                          const zf::Path hp149 = zf::Path::one(h60);
                                          const zf::Path p150 = zf::Path::cat(hp148, hp149);
                                          zf::S s64;
                                          {
                                            zf::Acc acc68(st);
                                            for (zf::Arcs it65(st, t61); it65.next();) {
                                              rt.tick();
                                              const zf::Label h66 = it65.label;
                                              const zf::S t67 = it65.target;
                                              const zf::Path hp151 = zf::Path::one(h66);
                                              const zf::Path p152 = zf::Path::cat(p150, hp151);
                                              zf::S s70;
                                              {
                                                zf::Acc acc74(st);
                                                for (zf::Arcs it71(st, t67); it71.next();) {
                                                rt.tick();
                                                const zf::Label h72 = it71.label;
                                                const zf::S t73 = it71.target;
                                                const zf::Path hp153 = zf::Path::one(h72);
                                                const zf::Path p154 = zf::Path::cat(p152, hp153);
                                                zf::S s76;
                                                {
                                                zf::Acc acc80(st);
                                                for (zf::Arcs it77(st, t73); it77.next();) {
                                                rt.tick();
                                                const zf::Label h78 = it77.label;
                                                const zf::S t79 = it77.target;
                                                const zf::Path hp155 = zf::Path::one(h78);
                                                const zf::Path p156 = zf::Path::cat(p154, hp155);
                                                zf::S s82;
                                                {
                                                zf::Acc acc86(st);
                                                for (zf::Arcs it83(st, t79); it83.next();) {
                                                rt.tick();
                                                const zf::Label h84 = it83.label;
                                                const zf::S t85 = it83.target;
                                                const zf::Path hp157 = zf::Path::one(h84);
                                                const zf::Path p158 = zf::Path::cat(p156, hp157);
                                                zf::S s88;
                                                {
                                                zf::Acc acc92(st);
                                                for (zf::Arcs it89(st, t85); it89.next();) {
                                                rt.tick();
                                                const zf::Label h90 = it89.label;
                                                const zf::S t91 = it89.target;
                                                const zf::Path hp159 = zf::Path::one(h90);
                                                const zf::Path p160 = zf::Path::cat(p158, hp159);
                                                zf::S s94;
                                                {
                                                zf::Acc acc98(st);
                                                for (zf::Arcs it95(st, t91); it95.next();) {
                                                rt.tick();
                                                const zf::Label h96 = it95.label;
                                                const zf::S t97 = it95.target;
                                                const zf::Path hp161 = zf::Path::one(h96);
                                                const zf::Path p162 = zf::Path::cat(p160, hp161);
                                                const zf::Path p163 = zf::Path::cat(p147, p162);
                                                zf::S s100;
                                                {
                                                zf::Acc acc104(st);
                                                for (zf::Arcs it101(st, t97); it101.next();) {
                                                rt.tick();
                                                const zf::Label h102 = it101.label;
                                                const zf::S t103 = it101.target;
                                                const zf::Path hp125 = zf::Path::one(h102);
                                                zf::S s106;
                                                {
                                                zf::Acc acc110(st);
                                                for (zf::Arcs it107(st, t103); it107.next();) {
                                                rt.tick();
                                                const zf::Label h108 = it107.label;
                                                const zf::S t109 = it107.target;
                                                const zf::Path hp126 = zf::Path::one(h108);
                                                const zf::Path p127 = zf::Path::cat(hp125, hp126);
                                                zf::S s112;
                                                {
                                                zf::Acc acc116(st);
                                                for (zf::Arcs it113(st, t109); it113.next();) {
                                                rt.tick();
                                                const zf::Label h114 = it113.label;
                                                const zf::S t115 = it113.target;
                                                const zf::Path hp128 = zf::Path::one(h114);
                                                const zf::Path p129 = zf::Path::cat(p127, hp128);
                                                zf::S s118;
                                                {
                                                zf::Acc acc122(st);
                                                for (zf::Arcs it119(st, t115); it119.next();) {
                                                rt.tick();
                                                const zf::Label h120 = it119.label;
                                                const zf::S t121 = it119.target;
                                                const zf::Path hp130 = zf::Path::one(h120);
                                                const zf::Path p131 = zf::Path::cat(p129, hp130);
                                                const zf::S s264 = f165(rt, t121, p131, p163);
                                                const zf::S r123 = s264;
                                                acc122.add(r123);
                                                }
                                                s118 = acc122.done();
                                                }
                                                const zf::S r117 = s118;
                                                acc116.add(r117);
                                                }
                                                s112 = acc116.done();
                                                }
                                                const zf::S r111 = s112;
                                                acc110.add(r111);
                                                }
                                                s106 = acc110.done();
                                                }
                                                const zf::S r105 = s106;
                                                acc104.add(r105);
                                                }
                                                s100 = acc104.done();
                                                }
                                                const zf::S r99 = s100;
                                                acc98.add(r99);
                                                }
                                                s94 = acc98.done();
                                                }
                                                const zf::S r93 = s94;
                                                acc92.add(r93);
                                                }
                                                s88 = acc92.done();
                                                }
                                                const zf::S r87 = s88;
                                                acc86.add(r87);
                                                }
                                                s82 = acc86.done();
                                                }
                                                const zf::S r81 = s82;
                                                acc80.add(r81);
                                                }
                                                s76 = acc80.done();
                                                }
                                                const zf::S r75 = s76;
                                                acc74.add(r75);
                                                }
                                                s70 = acc74.done();
                                              }
                                              const zf::S r69 = s70;
                                              acc68.add(r69);
                                            }
                                            s64 = acc68.done();
                                          }
                                          const zf::S r63 = s64;
                                          acc62.add(r63);
                                        }
                                        s58 = acc62.done();
                                      }
                                      const zf::S r57 = s58;
                                      acc56.add(r57);
                                    }
                                    s52 = acc56.done();
                                  }
                                  const zf::S r51 = s52;
                                  acc50.add(r51);
                                }
                                s46 = acc50.done();
                              }
                              const zf::S r45 = s46;
                              acc44.add(r45);
                            }
                            s40 = acc44.done();
                          }
                          const zf::S r39 = s40;
                          acc38.add(r39);
                        }
                        s34 = acc38.done();
                      }
                      const zf::S r33 = s34;
                      acc32.add(r33);
                    }
                    s28 = acc32.done();
                  }
                  const zf::S r27 = s28;
                  acc26.add(r27);
                }
                s22 = acc26.done();
              }
              const zf::S r21 = s22;
              acc20.add(r21);
            }
            s16 = acc20.done();
          }
          const zf::S r15 = s16;
          acc14.add(r15);
        }
        s10 = acc14.done();
      }
      const zf::S r9 = s10;
      acc8.add(r9);
    }
    s4 = acc8.done();
  }
  zf::S s425;
  {
    zf::Acc acc429(st);
    for (zf::Arcs it426(st, L0); it426.next();) {
      rt.tick();
      const zf::Label h427 = it426.label;
      const zf::S t428 = it426.target;
      const zf::Path hp554 = zf::Path::one(h427);
      zf::S s431;
      {
        zf::Acc acc435(st);
        for (zf::Arcs it432(st, t428); it432.next();) {
          rt.tick();
          const zf::Label h433 = it432.label;
          const zf::S t434 = it432.target;
          const zf::Path hp555 = zf::Path::one(h433);
          const zf::Path p556 = zf::Path::cat(hp554, hp555);
          zf::S s437;
          {
            zf::Acc acc441(st);
            for (zf::Arcs it438(st, t434); it438.next();) {
              rt.tick();
              const zf::Label h439 = it438.label;
              const zf::S t440 = it438.target;
              const zf::Path hp557 = zf::Path::one(h439);
              const zf::Path p558 = zf::Path::cat(p556, hp557);
              zf::S s443;
              {
                zf::Acc acc447(st);
                for (zf::Arcs it444(st, t440); it444.next();) {
                  rt.tick();
                  const zf::Label h445 = it444.label;
                  const zf::S t446 = it444.target;
                  const zf::Path hp559 = zf::Path::one(h445);
                  const zf::Path p560 = zf::Path::cat(p558, hp559);
                  zf::S s449;
                  {
                    zf::Acc acc453(st);
                    for (zf::Arcs it450(st, t446); it450.next();) {
                      rt.tick();
                      const zf::Label h451 = it450.label;
                      const zf::S t452 = it450.target;
                      const zf::Path hp561 = zf::Path::one(h451);
                      const zf::Path p562 = zf::Path::cat(p560, hp561);
                      zf::S s455;
                      {
                        zf::Acc acc459(st);
                        for (zf::Arcs it456(st, t452); it456.next();) {
                          rt.tick();
                          const zf::Label h457 = it456.label;
                          const zf::S t458 = it456.target;
                          const zf::Path hp563 = zf::Path::one(h457);
                          const zf::Path p564 = zf::Path::cat(p562, hp563);
                          zf::S s461;
                          {
                            zf::Acc acc465(st);
                            for (zf::Arcs it462(st, t458); it462.next();) {
                              rt.tick();
                              const zf::Label h463 = it462.label;
                              const zf::S t464 = it462.target;
                              const zf::Path hp565 = zf::Path::one(h463);
                              const zf::Path p566 = zf::Path::cat(p564, hp565);
                              zf::S s467;
                              {
                                zf::Acc acc471(st);
                                for (zf::Arcs it468(st, t464); it468.next();) {
                                  rt.tick();
                                  const zf::Label h469 = it468.label;
                                  const zf::S t470 = it468.target;
                                  const zf::Path hp567 = zf::Path::one(h469);
                                  const zf::Path p568 = zf::Path::cat(p566, hp567);
                                  zf::S s473;
                                  {
                                    zf::Acc acc477(st);
                                    for (zf::Arcs it474(st, t470); it474.next();) {
                                      rt.tick();
                                      const zf::Label h475 = it474.label;
                                      const zf::S t476 = it474.target;
                                      const zf::Path hp569 = zf::Path::one(h475);
                                      const zf::Path p570 = zf::Path::cat(p568, hp569);
                                      zf::S s479;
                                      {
                                        zf::Acc acc483(st);
                                        for (zf::Arcs it480(st, t476); it480.next();) {
                                          rt.tick();
                                          const zf::Label h481 = it480.label;
                                          const zf::S t482 = it480.target;
                                          const zf::Path hp571 = zf::Path::one(h481);
                                          const zf::Path p572 = zf::Path::cat(p570, hp571);
                                          const zf::Path p590 = zf::Path::cat(hp569, hp571);
                                          zf::S s485;
                                          {
                                            zf::Acc acc489(st);
                                            for (zf::Arcs it486(st, t482); it486.next();) {
                                              rt.tick();
                                              const zf::Label h487 = it486.label;
                                              const zf::S t488 = it486.target;
                                              const zf::Path hp573 = zf::Path::one(h487);
                                              const zf::Path p574 = zf::Path::cat(p572, hp573);
                                              const zf::Path p591 = zf::Path::cat(p590, hp573);
                                              zf::S s491;
                                              {
                                                zf::Acc acc495(st);
                                                for (zf::Arcs it492(st, t488); it492.next();) {
                                                rt.tick();
                                                const zf::Label h493 = it492.label;
                                                const zf::S t494 = it492.target;
                                                const zf::Path hp575 = zf::Path::one(h493);
                                                const zf::Path p576 = zf::Path::cat(p574, hp575);
                                                const zf::Path p592 = zf::Path::cat(p591, hp575);
                                                zf::S s497;
                                                {
                                                zf::Acc acc501(st);
                                                for (zf::Arcs it498(st, t494); it498.next();) {
                                                rt.tick();
                                                const zf::Label h499 = it498.label;
                                                const zf::S t500 = it498.target;
                                                const zf::Path hp577 = zf::Path::one(h499);
                                                const zf::Path p578 = zf::Path::cat(p576, hp577);
                                                const zf::Path p593 = zf::Path::cat(p592, hp577);
                                                zf::S s503;
                                                {
                                                zf::Acc acc507(st);
                                                for (zf::Arcs it504(st, t500); it504.next();) {
                                                rt.tick();
                                                const zf::Label h505 = it504.label;
                                                const zf::S t506 = it504.target;
                                                const zf::Path hp579 = zf::Path::one(h505);
                                                const zf::Path p580 = zf::Path::cat(p578, hp579);
                                                const zf::Path p594 = zf::Path::cat(p593, hp579);
                                                zf::S s509;
                                                {
                                                zf::Acc acc513(st);
                                                for (zf::Arcs it510(st, t506); it510.next();) {
                                                rt.tick();
                                                const zf::Label h511 = it510.label;
                                                const zf::S t512 = it510.target;
                                                const zf::Path hp581 = zf::Path::one(h511);
                                                const zf::Path p582 = zf::Path::cat(p580, hp581);
                                                const zf::Path p595 = zf::Path::cat(p594, hp581);
                                                zf::S s515;
                                                {
                                                zf::Acc acc519(st);
                                                for (zf::Arcs it516(st, t512); it516.next();) {
                                                rt.tick();
                                                const zf::Label h517 = it516.label;
                                                const zf::S t518 = it516.target;
                                                const zf::Path hp583 = zf::Path::one(h517);
                                                const zf::Path p584 = zf::Path::cat(p582, hp583);
                                                const zf::Path p596 = zf::Path::cat(p595, hp583);
                                                const zf::Path p597 = zf::Path::cat(p568, p596);
                                                zf::S s521;
                                                {
                                                zf::Acc acc525(st);
                                                for (zf::Arcs it522(st, t518); it522.next();) {
                                                rt.tick();
                                                const zf::Label h523 = it522.label;
                                                const zf::S t524 = it522.target;
                                                const zf::Path hp546 = zf::Path::one(h523);
                                                const zf::Path p585 = zf::Path::cat(p584, hp546);
                                                zf::S s527;
                                                {
                                                zf::Acc acc531(st);
                                                for (zf::Arcs it528(st, t524); it528.next();) {
                                                rt.tick();
                                                const zf::Label h529 = it528.label;
                                                const zf::S t530 = it528.target;
                                                const zf::Path hp547 = zf::Path::one(h529);
                                                const zf::Path p548 = zf::Path::cat(hp546, hp547);
                                                const zf::Path p586 = zf::Path::cat(p585, hp547);
                                                zf::S s533;
                                                {
                                                zf::Acc acc537(st);
                                                for (zf::Arcs it534(st, t530); it534.next();) {
                                                rt.tick();
                                                const zf::Label h535 = it534.label;
                                                const zf::S t536 = it534.target;
                                                const zf::Path hp549 = zf::Path::one(h535);
                                                const zf::Path p550 = zf::Path::cat(p548, hp549);
                                                const zf::Path p587 = zf::Path::cat(p586, hp549);
                                                zf::S s539;
                                                {
                                                zf::Acc acc543(st);
                                                for (zf::Arcs it540(st, t536); it540.next();) {
                                                rt.tick();
                                                const zf::Label h541 = it540.label;
                                                const zf::S t542 = it540.target;
                                                const zf::Path hp551 = zf::Path::one(h541);
                                                const zf::Path p552 = zf::Path::cat(p550, hp551);
                                                const zf::Path p588 = zf::Path::cat(p587, hp551);
                                                const zf::S s710 = f599(rt, t542, p552, p588, p597);
                                                const zf::S r544 = s710;
                                                acc543.add(r544);
                                                }
                                                s539 = acc543.done();
                                                }
                                                const zf::S r538 = s539;
                                                acc537.add(r538);
                                                }
                                                s533 = acc537.done();
                                                }
                                                const zf::S r532 = s533;
                                                acc531.add(r532);
                                                }
                                                s527 = acc531.done();
                                                }
                                                const zf::S r526 = s527;
                                                acc525.add(r526);
                                                }
                                                s521 = acc525.done();
                                                }
                                                const zf::S r520 = s521;
                                                acc519.add(r520);
                                                }
                                                s515 = acc519.done();
                                                }
                                                const zf::S r514 = s515;
                                                acc513.add(r514);
                                                }
                                                s509 = acc513.done();
                                                }
                                                const zf::S r508 = s509;
                                                acc507.add(r508);
                                                }
                                                s503 = acc507.done();
                                                }
                                                const zf::S r502 = s503;
                                                acc501.add(r502);
                                                }
                                                s497 = acc501.done();
                                                }
                                                const zf::S r496 = s497;
                                                acc495.add(r496);
                                                }
                                                s491 = acc495.done();
                                              }
                                              const zf::S r490 = s491;
                                              acc489.add(r490);
                                            }
                                            s485 = acc489.done();
                                          }
                                          const zf::S r484 = s485;
                                          acc483.add(r484);
                                        }
                                        s479 = acc483.done();
                                      }
                                      const zf::S r478 = s479;
                                      acc477.add(r478);
                                    }
                                    s473 = acc477.done();
                                  }
                                  const zf::S r472 = s473;
                                  acc471.add(r472);
                                }
                                s467 = acc471.done();
                              }
                              const zf::S r466 = s467;
                              acc465.add(r466);
                            }
                            s461 = acc465.done();
                          }
                          const zf::S r460 = s461;
                          acc459.add(r460);
                        }
                        s455 = acc459.done();
                      }
                      const zf::S r454 = s455;
                      acc453.add(r454);
                    }
                    s449 = acc453.done();
                  }
                  const zf::S r448 = s449;
                  acc447.add(r448);
                }
                s443 = acc447.done();
              }
              const zf::S r442 = s443;
              acc441.add(r442);
            }
            s437 = acc441.done();
          }
          const zf::S r436 = s437;
          acc435.add(r436);
        }
        s431 = acc435.done();
      }
      const zf::S r430 = s431;
      acc429.add(r430);
    }
    s425 = acc429.done();
  }
  zf::S s3;
  {
    zf::Acc acc268(st);
    for (zf::Arcs it265(st, s4); it265.next();) {
      rt.tick();
      const zf::Label h266 = it265.label;
      const zf::S t267 = it265.target;
      const zf::Path hp393 = zf::Path::one(h266);
      zf::S s270;
      {
        zf::Acc acc274(st);
        for (zf::Arcs it271(st, t267); it271.next();) {
          rt.tick();
          const zf::Label h272 = it271.label;
          const zf::S t273 = it271.target;
          const zf::Path hp394 = zf::Path::one(h272);
          const zf::Path p395 = zf::Path::cat(hp393, hp394);
          zf::S s276;
          {
            zf::Acc acc280(st);
            for (zf::Arcs it277(st, t273); it277.next();) {
              rt.tick();
              const zf::Label h278 = it277.label;
              const zf::S t279 = it277.target;
              const zf::Path hp396 = zf::Path::one(h278);
              const zf::Path p397 = zf::Path::cat(p395, hp396);
              zf::S s282;
              {
                zf::Acc acc286(st);
                for (zf::Arcs it283(st, t279); it283.next();) {
                  rt.tick();
                  const zf::Label h284 = it283.label;
                  const zf::S t285 = it283.target;
                  const zf::Path hp398 = zf::Path::one(h284);
                  const zf::Path p399 = zf::Path::cat(p397, hp398);
                  zf::S s288;
                  {
                    zf::Acc acc292(st);
                    for (zf::Arcs it289(st, t285); it289.next();) {
                      rt.tick();
                      const zf::Label h290 = it289.label;
                      const zf::S t291 = it289.target;
                      const zf::Path hp400 = zf::Path::one(h290);
                      const zf::Path p401 = zf::Path::cat(p399, hp400);
                      zf::S s294;
                      {
                        zf::Acc acc298(st);
                        for (zf::Arcs it295(st, t291); it295.next();) {
                          rt.tick();
                          const zf::Label h296 = it295.label;
                          const zf::S t297 = it295.target;
                          const zf::Path hp402 = zf::Path::one(h296);
                          const zf::Path p403 = zf::Path::cat(p401, hp402);
                          zf::S s300;
                          {
                            zf::Acc acc304(st);
                            for (zf::Arcs it301(st, t297); it301.next();) {
                              rt.tick();
                              const zf::Label h302 = it301.label;
                              const zf::S t303 = it301.target;
                              const zf::Path hp404 = zf::Path::one(h302);
                              const zf::Path p405 = zf::Path::cat(p403, hp404);
                              zf::S s306;
                              {
                                zf::Acc acc310(st);
                                for (zf::Arcs it307(st, t303); it307.next();) {
                                  rt.tick();
                                  const zf::Label h308 = it307.label;
                                  const zf::S t309 = it307.target;
                                  const zf::Path hp406 = zf::Path::one(h308);
                                  const zf::Path p407 = zf::Path::cat(p405, hp406);
                                  zf::S s312;
                                  {
                                    zf::Acc acc316(st);
                                    for (zf::Arcs it313(st, t309); it313.next();) {
                                      rt.tick();
                                      const zf::Label h314 = it313.label;
                                      const zf::S t315 = it313.target;
                                      const zf::Path hp408 = zf::Path::one(h314);
                                      zf::S s318;
                                      {
                                        zf::Acc acc322(st);
                                        for (zf::Arcs it319(st, t315); it319.next();) {
                                          rt.tick();
                                          const zf::Label h320 = it319.label;
                                          const zf::S t321 = it319.target;
                                          const zf::Path hp409 = zf::Path::one(h320);
                                          const zf::Path p410 = zf::Path::cat(hp408, hp409);
                                          zf::S s324;
                                          {
                                            zf::Acc acc328(st);
                                            for (zf::Arcs it325(st, t321); it325.next();) {
                                              rt.tick();
                                              const zf::Label h326 = it325.label;
                                              const zf::S t327 = it325.target;
                                              const zf::Path hp411 = zf::Path::one(h326);
                                              const zf::Path p412 = zf::Path::cat(p410, hp411);
                                              zf::S s330;
                                              {
                                                zf::Acc acc334(st);
                                                for (zf::Arcs it331(st, t327); it331.next();) {
                                                rt.tick();
                                                const zf::Label h332 = it331.label;
                                                const zf::S t333 = it331.target;
                                                const zf::Path hp413 = zf::Path::one(h332);
                                                const zf::Path p414 = zf::Path::cat(p412, hp413);
                                                zf::S s336;
                                                {
                                                zf::Acc acc340(st);
                                                for (zf::Arcs it337(st, t333); it337.next();) {
                                                rt.tick();
                                                const zf::Label h338 = it337.label;
                                                const zf::S t339 = it337.target;
                                                const zf::Path hp415 = zf::Path::one(h338);
                                                const zf::Path p416 = zf::Path::cat(p414, hp415);
                                                zf::S s342;
                                                {
                                                zf::Acc acc346(st);
                                                for (zf::Arcs it343(st, t339); it343.next();) {
                                                rt.tick();
                                                const zf::Label h344 = it343.label;
                                                const zf::S t345 = it343.target;
                                                const zf::Path hp417 = zf::Path::one(h344);
                                                const zf::Path p418 = zf::Path::cat(p416, hp417);
                                                zf::S s348;
                                                {
                                                zf::Acc acc352(st);
                                                for (zf::Arcs it349(st, t345); it349.next();) {
                                                rt.tick();
                                                const zf::Label h350 = it349.label;
                                                const zf::S t351 = it349.target;
                                                const zf::Path hp419 = zf::Path::one(h350);
                                                const zf::Path p420 = zf::Path::cat(p418, hp419);
                                                zf::S s354;
                                                {
                                                zf::Acc acc358(st);
                                                for (zf::Arcs it355(st, t351); it355.next();) {
                                                rt.tick();
                                                const zf::Label h356 = it355.label;
                                                const zf::S t357 = it355.target;
                                                const zf::Path hp421 = zf::Path::one(h356);
                                                const zf::Path p422 = zf::Path::cat(p420, hp421);
                                                const zf::Path p423 = zf::Path::cat(p407, p422);
                                                zf::S s360;
                                                {
                                                zf::Acc acc364(st);
                                                for (zf::Arcs it361(st, t357); it361.next();) {
                                                rt.tick();
                                                const zf::Label h362 = it361.label;
                                                const zf::S t363 = it361.target;
                                                const zf::Path hp385 = zf::Path::one(h362);
                                                zf::S s366;
                                                {
                                                zf::Acc acc370(st);
                                                for (zf::Arcs it367(st, t363); it367.next();) {
                                                rt.tick();
                                                const zf::Label h368 = it367.label;
                                                const zf::S t369 = it367.target;
                                                const zf::Path hp386 = zf::Path::one(h368);
                                                const zf::Path p387 = zf::Path::cat(hp385, hp386);
                                                zf::S s372;
                                                {
                                                zf::Acc acc376(st);
                                                for (zf::Arcs it373(st, t369); it373.next();) {
                                                rt.tick();
                                                const zf::Label h374 = it373.label;
                                                const zf::S t375 = it373.target;
                                                const zf::Path hp388 = zf::Path::one(h374);
                                                const zf::Path p389 = zf::Path::cat(p387, hp388);
                                                zf::S s378;
                                                {
                                                zf::Acc acc382(st);
                                                for (zf::Arcs it379(st, t375); it379.next();) {
                                                rt.tick();
                                                const zf::Label h380 = it379.label;
                                                const zf::S t381 = it379.target;
                                                const zf::Path hp390 = zf::Path::one(h380);
                                                const zf::Path p391 = zf::Path::cat(p389, hp390);
                                                const zf::S s1110 = f712(rt, t381, p391, p423, s425);
                                                const zf::S r383 = s1110;
                                                acc382.add(r383);
                                                }
                                                s378 = acc382.done();
                                                }
                                                const zf::S r377 = s378;
                                                acc376.add(r377);
                                                }
                                                s372 = acc376.done();
                                                }
                                                const zf::S r371 = s372;
                                                acc370.add(r371);
                                                }
                                                s366 = acc370.done();
                                                }
                                                const zf::S r365 = s366;
                                                acc364.add(r365);
                                                }
                                                s360 = acc364.done();
                                                }
                                                const zf::S r359 = s360;
                                                acc358.add(r359);
                                                }
                                                s354 = acc358.done();
                                                }
                                                const zf::S r353 = s354;
                                                acc352.add(r353);
                                                }
                                                s348 = acc352.done();
                                                }
                                                const zf::S r347 = s348;
                                                acc346.add(r347);
                                                }
                                                s342 = acc346.done();
                                                }
                                                const zf::S r341 = s342;
                                                acc340.add(r341);
                                                }
                                                s336 = acc340.done();
                                                }
                                                const zf::S r335 = s336;
                                                acc334.add(r335);
                                                }
                                                s330 = acc334.done();
                                              }
                                              const zf::S r329 = s330;
                                              acc328.add(r329);
                                            }
                                            s324 = acc328.done();
                                          }
                                          const zf::S r323 = s324;
                                          acc322.add(r323);
                                        }
                                        s318 = acc322.done();
                                      }
                                      const zf::S r317 = s318;
                                      acc316.add(r317);
                                    }
                                    s312 = acc316.done();
                                  }
                                  const zf::S r311 = s312;
                                  acc310.add(r311);
                                }
                                s306 = acc310.done();
                              }
                              const zf::S r305 = s306;
                              acc304.add(r305);
                            }
                            s300 = acc304.done();
                          }
                          const zf::S r299 = s300;
                          acc298.add(r299);
                        }
                        s294 = acc298.done();
                      }
                      const zf::S r293 = s294;
                      acc292.add(r293);
                    }
                    s288 = acc292.done();
                  }
                  const zf::S r287 = s288;
                  acc286.add(r287);
                }
                s282 = acc286.done();
              }
              const zf::S r281 = s282;
              acc280.add(r281);
            }
            s276 = acc280.done();
          }
          const zf::S r275 = s276;
          acc274.add(r275);
        }
        s270 = acc274.done();
      }
      const zf::S r269 = s270;
      acc268.add(r269);
    }
    s3 = acc268.done();
  }
  zf::S s1271;
  {
    zf::Acc acc1275(st);
    for (zf::Arcs it1272(st, L0); it1272.next();) {
      rt.tick();
      const zf::Label h1273 = it1272.label;
      const zf::S t1274 = it1272.target;
      const zf::Path hp1400 = zf::Path::one(h1273);
      zf::S s1277;
      {
        zf::Acc acc1281(st);
        for (zf::Arcs it1278(st, t1274); it1278.next();) {
          rt.tick();
          const zf::Label h1279 = it1278.label;
          const zf::S t1280 = it1278.target;
          const zf::Path hp1401 = zf::Path::one(h1279);
          const zf::Path p1402 = zf::Path::cat(hp1400, hp1401);
          zf::S s1283;
          {
            zf::Acc acc1287(st);
            for (zf::Arcs it1284(st, t1280); it1284.next();) {
              rt.tick();
              const zf::Label h1285 = it1284.label;
              const zf::S t1286 = it1284.target;
              const zf::Path hp1403 = zf::Path::one(h1285);
              const zf::Path p1404 = zf::Path::cat(p1402, hp1403);
              zf::S s1289;
              {
                zf::Acc acc1293(st);
                for (zf::Arcs it1290(st, t1286); it1290.next();) {
                  rt.tick();
                  const zf::Label h1291 = it1290.label;
                  const zf::S t1292 = it1290.target;
                  const zf::Path hp1405 = zf::Path::one(h1291);
                  const zf::Path p1406 = zf::Path::cat(p1404, hp1405);
                  zf::S s1295;
                  {
                    zf::Acc acc1299(st);
                    for (zf::Arcs it1296(st, t1292); it1296.next();) {
                      rt.tick();
                      const zf::Label h1297 = it1296.label;
                      const zf::S t1298 = it1296.target;
                      const zf::Path hp1407 = zf::Path::one(h1297);
                      const zf::Path p1408 = zf::Path::cat(p1406, hp1407);
                      zf::S s1301;
                      {
                        zf::Acc acc1305(st);
                        for (zf::Arcs it1302(st, t1298); it1302.next();) {
                          rt.tick();
                          const zf::Label h1303 = it1302.label;
                          const zf::S t1304 = it1302.target;
                          const zf::Path hp1409 = zf::Path::one(h1303);
                          const zf::Path p1410 = zf::Path::cat(p1408, hp1409);
                          zf::S s1307;
                          {
                            zf::Acc acc1311(st);
                            for (zf::Arcs it1308(st, t1304); it1308.next();) {
                              rt.tick();
                              const zf::Label h1309 = it1308.label;
                              const zf::S t1310 = it1308.target;
                              const zf::Path hp1411 = zf::Path::one(h1309);
                              const zf::Path p1412 = zf::Path::cat(p1410, hp1411);
                              zf::S s1313;
                              {
                                zf::Acc acc1317(st);
                                for (zf::Arcs it1314(st, t1310); it1314.next();) {
                                  rt.tick();
                                  const zf::Label h1315 = it1314.label;
                                  const zf::S t1316 = it1314.target;
                                  const zf::Path hp1413 = zf::Path::one(h1315);
                                  const zf::Path p1414 = zf::Path::cat(p1412, hp1413);
                                  zf::S s1319;
                                  {
                                    zf::Acc acc1323(st);
                                    for (zf::Arcs it1320(st, t1316); it1320.next();) {
                                      rt.tick();
                                      const zf::Label h1321 = it1320.label;
                                      const zf::S t1322 = it1320.target;
                                      const zf::Path hp1415 = zf::Path::one(h1321);
                                      const zf::Path p1416 = zf::Path::cat(p1414, hp1415);
                                      zf::S s1325;
                                      {
                                        zf::Acc acc1329(st);
                                        for (zf::Arcs it1326(st, t1322); it1326.next();) {
                                          rt.tick();
                                          const zf::Label h1327 = it1326.label;
                                          const zf::S t1328 = it1326.target;
                                          const zf::Path hp1417 = zf::Path::one(h1327);
                                          const zf::Path p1418 = zf::Path::cat(p1416, hp1417);
                                          const zf::Path p1436 = zf::Path::cat(hp1415, hp1417);
                                          zf::S s1331;
                                          {
                                            zf::Acc acc1335(st);
                                            for (zf::Arcs it1332(st, t1328); it1332.next();) {
                                              rt.tick();
                                              const zf::Label h1333 = it1332.label;
                                              const zf::S t1334 = it1332.target;
                                              const zf::Path hp1419 = zf::Path::one(h1333);
                                              const zf::Path p1420 = zf::Path::cat(p1418, hp1419);
                                              const zf::Path p1437 = zf::Path::cat(p1436, hp1419);
                                              zf::S s1337;
                                              {
                                                zf::Acc acc1341(st);
                                                for (zf::Arcs it1338(st, t1334); it1338.next();) {
                                                rt.tick();
                                                const zf::Label h1339 = it1338.label;
                                                const zf::S t1340 = it1338.target;
                                                const zf::Path hp1421 = zf::Path::one(h1339);
                                                const zf::Path p1422 = zf::Path::cat(p1420, hp1421);
                                                const zf::Path p1438 = zf::Path::cat(p1437, hp1421);
                                                zf::S s1343;
                                                {
                                                zf::Acc acc1347(st);
                                                for (zf::Arcs it1344(st, t1340); it1344.next();) {
                                                rt.tick();
                                                const zf::Label h1345 = it1344.label;
                                                const zf::S t1346 = it1344.target;
                                                const zf::Path hp1423 = zf::Path::one(h1345);
                                                const zf::Path p1424 = zf::Path::cat(p1422, hp1423);
                                                const zf::Path p1439 = zf::Path::cat(p1438, hp1423);
                                                zf::S s1349;
                                                {
                                                zf::Acc acc1353(st);
                                                for (zf::Arcs it1350(st, t1346); it1350.next();) {
                                                rt.tick();
                                                const zf::Label h1351 = it1350.label;
                                                const zf::S t1352 = it1350.target;
                                                const zf::Path hp1425 = zf::Path::one(h1351);
                                                const zf::Path p1426 = zf::Path::cat(p1424, hp1425);
                                                const zf::Path p1440 = zf::Path::cat(p1439, hp1425);
                                                zf::S s1355;
                                                {
                                                zf::Acc acc1359(st);
                                                for (zf::Arcs it1356(st, t1352); it1356.next();) {
                                                rt.tick();
                                                const zf::Label h1357 = it1356.label;
                                                const zf::S t1358 = it1356.target;
                                                const zf::Path hp1427 = zf::Path::one(h1357);
                                                const zf::Path p1428 = zf::Path::cat(p1426, hp1427);
                                                const zf::Path p1441 = zf::Path::cat(p1440, hp1427);
                                                zf::S s1361;
                                                {
                                                zf::Acc acc1365(st);
                                                for (zf::Arcs it1362(st, t1358); it1362.next();) {
                                                rt.tick();
                                                const zf::Label h1363 = it1362.label;
                                                const zf::S t1364 = it1362.target;
                                                const zf::Path hp1429 = zf::Path::one(h1363);
                                                const zf::Path p1430 = zf::Path::cat(p1428, hp1429);
                                                const zf::Path p1442 = zf::Path::cat(p1441, hp1429);
                                                const zf::Path p1443 = zf::Path::cat(p1414, p1442);
                                                zf::S s1367;
                                                {
                                                zf::Acc acc1371(st);
                                                for (zf::Arcs it1368(st, t1364); it1368.next();) {
                                                rt.tick();
                                                const zf::Label h1369 = it1368.label;
                                                const zf::S t1370 = it1368.target;
                                                const zf::Path hp1392 = zf::Path::one(h1369);
                                                const zf::Path p1431 = zf::Path::cat(p1430, hp1392);
                                                zf::S s1373;
                                                {
                                                zf::Acc acc1377(st);
                                                for (zf::Arcs it1374(st, t1370); it1374.next();) {
                                                rt.tick();
                                                const zf::Label h1375 = it1374.label;
                                                const zf::S t1376 = it1374.target;
                                                const zf::Path hp1393 = zf::Path::one(h1375);
                                                const zf::Path p1394 = zf::Path::cat(hp1392, hp1393);
                                                const zf::Path p1432 = zf::Path::cat(p1431, hp1393);
                                                zf::S s1379;
                                                {
                                                zf::Acc acc1383(st);
                                                for (zf::Arcs it1380(st, t1376); it1380.next();) {
                                                rt.tick();
                                                const zf::Label h1381 = it1380.label;
                                                const zf::S t1382 = it1380.target;
                                                const zf::Path hp1395 = zf::Path::one(h1381);
                                                const zf::Path p1396 = zf::Path::cat(p1394, hp1395);
                                                const zf::Path p1433 = zf::Path::cat(p1432, hp1395);
                                                zf::S s1385;
                                                {
                                                zf::Acc acc1389(st);
                                                for (zf::Arcs it1386(st, t1382); it1386.next();) {
                                                rt.tick();
                                                const zf::Label h1387 = it1386.label;
                                                const zf::S t1388 = it1386.target;
                                                const zf::Path hp1397 = zf::Path::one(h1387);
                                                const zf::Path p1398 = zf::Path::cat(p1396, hp1397);
                                                const zf::Path p1434 = zf::Path::cat(p1433, hp1397);
                                                const zf::S s1556 = f1445(rt, t1388, p1398, p1434, p1443);
                                                const zf::S r1390 = s1556;
                                                acc1389.add(r1390);
                                                }
                                                s1385 = acc1389.done();
                                                }
                                                const zf::S r1384 = s1385;
                                                acc1383.add(r1384);
                                                }
                                                s1379 = acc1383.done();
                                                }
                                                const zf::S r1378 = s1379;
                                                acc1377.add(r1378);
                                                }
                                                s1373 = acc1377.done();
                                                }
                                                const zf::S r1372 = s1373;
                                                acc1371.add(r1372);
                                                }
                                                s1367 = acc1371.done();
                                                }
                                                const zf::S r1366 = s1367;
                                                acc1365.add(r1366);
                                                }
                                                s1361 = acc1365.done();
                                                }
                                                const zf::S r1360 = s1361;
                                                acc1359.add(r1360);
                                                }
                                                s1355 = acc1359.done();
                                                }
                                                const zf::S r1354 = s1355;
                                                acc1353.add(r1354);
                                                }
                                                s1349 = acc1353.done();
                                                }
                                                const zf::S r1348 = s1349;
                                                acc1347.add(r1348);
                                                }
                                                s1343 = acc1347.done();
                                                }
                                                const zf::S r1342 = s1343;
                                                acc1341.add(r1342);
                                                }
                                                s1337 = acc1341.done();
                                              }
                                              const zf::S r1336 = s1337;
                                              acc1335.add(r1336);
                                            }
                                            s1331 = acc1335.done();
                                          }
                                          const zf::S r1330 = s1331;
                                          acc1329.add(r1330);
                                        }
                                        s1325 = acc1329.done();
                                      }
                                      const zf::S r1324 = s1325;
                                      acc1323.add(r1324);
                                    }
                                    s1319 = acc1323.done();
                                  }
                                  const zf::S r1318 = s1319;
                                  acc1317.add(r1318);
                                }
                                s1313 = acc1317.done();
                              }
                              const zf::S r1312 = s1313;
                              acc1311.add(r1312);
                            }
                            s1307 = acc1311.done();
                          }
                          const zf::S r1306 = s1307;
                          acc1305.add(r1306);
                        }
                        s1301 = acc1305.done();
                      }
                      const zf::S r1300 = s1301;
                      acc1299.add(r1300);
                    }
                    s1295 = acc1299.done();
                  }
                  const zf::S r1294 = s1295;
                  acc1293.add(r1294);
                }
                s1289 = acc1293.done();
              }
              const zf::S r1288 = s1289;
              acc1287.add(r1288);
            }
            s1283 = acc1287.done();
          }
          const zf::S r1282 = s1283;
          acc1281.add(r1282);
        }
        s1277 = acc1281.done();
      }
      const zf::S r1276 = s1277;
      acc1275.add(r1276);
    }
    s1271 = acc1275.done();
  }
  zf::S s2;
  {
    zf::Acc acc1114(st);
    for (zf::Arcs it1111(st, s3); it1111.next();) {
      rt.tick();
      const zf::Label h1112 = it1111.label;
      const zf::S t1113 = it1111.target;
      const zf::Path hp1239 = zf::Path::one(h1112);
      zf::S s1116;
      {
        zf::Acc acc1120(st);
        for (zf::Arcs it1117(st, t1113); it1117.next();) {
          rt.tick();
          const zf::Label h1118 = it1117.label;
          const zf::S t1119 = it1117.target;
          const zf::Path hp1240 = zf::Path::one(h1118);
          const zf::Path p1241 = zf::Path::cat(hp1239, hp1240);
          zf::S s1122;
          {
            zf::Acc acc1126(st);
            for (zf::Arcs it1123(st, t1119); it1123.next();) {
              rt.tick();
              const zf::Label h1124 = it1123.label;
              const zf::S t1125 = it1123.target;
              const zf::Path hp1242 = zf::Path::one(h1124);
              const zf::Path p1243 = zf::Path::cat(p1241, hp1242);
              zf::S s1128;
              {
                zf::Acc acc1132(st);
                for (zf::Arcs it1129(st, t1125); it1129.next();) {
                  rt.tick();
                  const zf::Label h1130 = it1129.label;
                  const zf::S t1131 = it1129.target;
                  const zf::Path hp1244 = zf::Path::one(h1130);
                  const zf::Path p1245 = zf::Path::cat(p1243, hp1244);
                  zf::S s1134;
                  {
                    zf::Acc acc1138(st);
                    for (zf::Arcs it1135(st, t1131); it1135.next();) {
                      rt.tick();
                      const zf::Label h1136 = it1135.label;
                      const zf::S t1137 = it1135.target;
                      const zf::Path hp1246 = zf::Path::one(h1136);
                      const zf::Path p1247 = zf::Path::cat(p1245, hp1246);
                      zf::S s1140;
                      {
                        zf::Acc acc1144(st);
                        for (zf::Arcs it1141(st, t1137); it1141.next();) {
                          rt.tick();
                          const zf::Label h1142 = it1141.label;
                          const zf::S t1143 = it1141.target;
                          const zf::Path hp1248 = zf::Path::one(h1142);
                          const zf::Path p1249 = zf::Path::cat(p1247, hp1248);
                          zf::S s1146;
                          {
                            zf::Acc acc1150(st);
                            for (zf::Arcs it1147(st, t1143); it1147.next();) {
                              rt.tick();
                              const zf::Label h1148 = it1147.label;
                              const zf::S t1149 = it1147.target;
                              const zf::Path hp1250 = zf::Path::one(h1148);
                              const zf::Path p1251 = zf::Path::cat(p1249, hp1250);
                              zf::S s1152;
                              {
                                zf::Acc acc1156(st);
                                for (zf::Arcs it1153(st, t1149); it1153.next();) {
                                  rt.tick();
                                  const zf::Label h1154 = it1153.label;
                                  const zf::S t1155 = it1153.target;
                                  const zf::Path hp1252 = zf::Path::one(h1154);
                                  const zf::Path p1253 = zf::Path::cat(p1251, hp1252);
                                  zf::S s1158;
                                  {
                                    zf::Acc acc1162(st);
                                    for (zf::Arcs it1159(st, t1155); it1159.next();) {
                                      rt.tick();
                                      const zf::Label h1160 = it1159.label;
                                      const zf::S t1161 = it1159.target;
                                      const zf::Path hp1254 = zf::Path::one(h1160);
                                      zf::S s1164;
                                      {
                                        zf::Acc acc1168(st);
                                        for (zf::Arcs it1165(st, t1161); it1165.next();) {
                                          rt.tick();
                                          const zf::Label h1166 = it1165.label;
                                          const zf::S t1167 = it1165.target;
                                          const zf::Path hp1255 = zf::Path::one(h1166);
                                          const zf::Path p1256 = zf::Path::cat(hp1254, hp1255);
                                          zf::S s1170;
                                          {
                                            zf::Acc acc1174(st);
                                            for (zf::Arcs it1171(st, t1167); it1171.next();) {
                                              rt.tick();
                                              const zf::Label h1172 = it1171.label;
                                              const zf::S t1173 = it1171.target;
                                              const zf::Path hp1257 = zf::Path::one(h1172);
                                              const zf::Path p1258 = zf::Path::cat(p1256, hp1257);
                                              zf::S s1176;
                                              {
                                                zf::Acc acc1180(st);
                                                for (zf::Arcs it1177(st, t1173); it1177.next();) {
                                                rt.tick();
                                                const zf::Label h1178 = it1177.label;
                                                const zf::S t1179 = it1177.target;
                                                const zf::Path hp1259 = zf::Path::one(h1178);
                                                const zf::Path p1260 = zf::Path::cat(p1258, hp1259);
                                                zf::S s1182;
                                                {
                                                zf::Acc acc1186(st);
                                                for (zf::Arcs it1183(st, t1179); it1183.next();) {
                                                rt.tick();
                                                const zf::Label h1184 = it1183.label;
                                                const zf::S t1185 = it1183.target;
                                                const zf::Path hp1261 = zf::Path::one(h1184);
                                                const zf::Path p1262 = zf::Path::cat(p1260, hp1261);
                                                zf::S s1188;
                                                {
                                                zf::Acc acc1192(st);
                                                for (zf::Arcs it1189(st, t1185); it1189.next();) {
                                                rt.tick();
                                                const zf::Label h1190 = it1189.label;
                                                const zf::S t1191 = it1189.target;
                                                const zf::Path hp1263 = zf::Path::one(h1190);
                                                const zf::Path p1264 = zf::Path::cat(p1262, hp1263);
                                                zf::S s1194;
                                                {
                                                zf::Acc acc1198(st);
                                                for (zf::Arcs it1195(st, t1191); it1195.next();) {
                                                rt.tick();
                                                const zf::Label h1196 = it1195.label;
                                                const zf::S t1197 = it1195.target;
                                                const zf::Path hp1265 = zf::Path::one(h1196);
                                                const zf::Path p1266 = zf::Path::cat(p1264, hp1265);
                                                zf::S s1200;
                                                {
                                                zf::Acc acc1204(st);
                                                for (zf::Arcs it1201(st, t1197); it1201.next();) {
                                                rt.tick();
                                                const zf::Label h1202 = it1201.label;
                                                const zf::S t1203 = it1201.target;
                                                const zf::Path hp1267 = zf::Path::one(h1202);
                                                const zf::Path p1268 = zf::Path::cat(p1266, hp1267);
                                                const zf::Path p1269 = zf::Path::cat(p1253, p1268);
                                                zf::S s1206;
                                                {
                                                zf::Acc acc1210(st);
                                                for (zf::Arcs it1207(st, t1203); it1207.next();) {
                                                rt.tick();
                                                const zf::Label h1208 = it1207.label;
                                                const zf::S t1209 = it1207.target;
                                                const zf::Path hp1231 = zf::Path::one(h1208);
                                                zf::S s1212;
                                                {
                                                zf::Acc acc1216(st);
                                                for (zf::Arcs it1213(st, t1209); it1213.next();) {
                                                rt.tick();
                                                const zf::Label h1214 = it1213.label;
                                                const zf::S t1215 = it1213.target;
                                                const zf::Path hp1232 = zf::Path::one(h1214);
                                                const zf::Path p1233 = zf::Path::cat(hp1231, hp1232);
                                                zf::S s1218;
                                                {
                                                zf::Acc acc1222(st);
                                                for (zf::Arcs it1219(st, t1215); it1219.next();) {
                                                rt.tick();
                                                const zf::Label h1220 = it1219.label;
                                                const zf::S t1221 = it1219.target;
                                                const zf::Path hp1234 = zf::Path::one(h1220);
                                                const zf::Path p1235 = zf::Path::cat(p1233, hp1234);
                                                zf::S s1224;
                                                {
                                                zf::Acc acc1228(st);
                                                for (zf::Arcs it1225(st, t1221); it1225.next();) {
                                                rt.tick();
                                                const zf::Label h1226 = it1225.label;
                                                const zf::S t1227 = it1225.target;
                                                const zf::Path hp1236 = zf::Path::one(h1226);
                                                const zf::Path p1237 = zf::Path::cat(p1235, hp1236);
                                                const zf::S s2218 = f1558(rt, t1227, p1237, p1269, s1271);
                                                const zf::S r1229 = s2218;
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
      const zf::S r1115 = s1116;
      acc1114.add(r1115);
    }
    s2 = acc1114.done();
  }
  zf::S s2379;
  {
    zf::Acc acc2383(st);
    for (zf::Arcs it2380(st, L0); it2380.next();) {
      rt.tick();
      const zf::Label h2381 = it2380.label;
      const zf::S t2382 = it2380.target;
      const zf::Path hp2508 = zf::Path::one(h2381);
      zf::S s2385;
      {
        zf::Acc acc2389(st);
        for (zf::Arcs it2386(st, t2382); it2386.next();) {
          rt.tick();
          const zf::Label h2387 = it2386.label;
          const zf::S t2388 = it2386.target;
          const zf::Path hp2509 = zf::Path::one(h2387);
          const zf::Path p2510 = zf::Path::cat(hp2508, hp2509);
          zf::S s2391;
          {
            zf::Acc acc2395(st);
            for (zf::Arcs it2392(st, t2388); it2392.next();) {
              rt.tick();
              const zf::Label h2393 = it2392.label;
              const zf::S t2394 = it2392.target;
              const zf::Path hp2511 = zf::Path::one(h2393);
              const zf::Path p2512 = zf::Path::cat(p2510, hp2511);
              zf::S s2397;
              {
                zf::Acc acc2401(st);
                for (zf::Arcs it2398(st, t2394); it2398.next();) {
                  rt.tick();
                  const zf::Label h2399 = it2398.label;
                  const zf::S t2400 = it2398.target;
                  const zf::Path hp2513 = zf::Path::one(h2399);
                  const zf::Path p2514 = zf::Path::cat(p2512, hp2513);
                  zf::S s2403;
                  {
                    zf::Acc acc2407(st);
                    for (zf::Arcs it2404(st, t2400); it2404.next();) {
                      rt.tick();
                      const zf::Label h2405 = it2404.label;
                      const zf::S t2406 = it2404.target;
                      const zf::Path hp2515 = zf::Path::one(h2405);
                      const zf::Path p2516 = zf::Path::cat(p2514, hp2515);
                      zf::S s2409;
                      {
                        zf::Acc acc2413(st);
                        for (zf::Arcs it2410(st, t2406); it2410.next();) {
                          rt.tick();
                          const zf::Label h2411 = it2410.label;
                          const zf::S t2412 = it2410.target;
                          const zf::Path hp2517 = zf::Path::one(h2411);
                          const zf::Path p2518 = zf::Path::cat(p2516, hp2517);
                          zf::S s2415;
                          {
                            zf::Acc acc2419(st);
                            for (zf::Arcs it2416(st, t2412); it2416.next();) {
                              rt.tick();
                              const zf::Label h2417 = it2416.label;
                              const zf::S t2418 = it2416.target;
                              const zf::Path hp2519 = zf::Path::one(h2417);
                              const zf::Path p2520 = zf::Path::cat(p2518, hp2519);
                              zf::S s2421;
                              {
                                zf::Acc acc2425(st);
                                for (zf::Arcs it2422(st, t2418); it2422.next();) {
                                  rt.tick();
                                  const zf::Label h2423 = it2422.label;
                                  const zf::S t2424 = it2422.target;
                                  const zf::Path hp2521 = zf::Path::one(h2423);
                                  const zf::Path p2522 = zf::Path::cat(p2520, hp2521);
                                  zf::S s2427;
                                  {
                                    zf::Acc acc2431(st);
                                    for (zf::Arcs it2428(st, t2424); it2428.next();) {
                                      rt.tick();
                                      const zf::Label h2429 = it2428.label;
                                      const zf::S t2430 = it2428.target;
                                      const zf::Path hp2523 = zf::Path::one(h2429);
                                      const zf::Path p2524 = zf::Path::cat(p2522, hp2523);
                                      zf::S s2433;
                                      {
                                        zf::Acc acc2437(st);
                                        for (zf::Arcs it2434(st, t2430); it2434.next();) {
                                          rt.tick();
                                          const zf::Label h2435 = it2434.label;
                                          const zf::S t2436 = it2434.target;
                                          const zf::Path hp2525 = zf::Path::one(h2435);
                                          const zf::Path p2526 = zf::Path::cat(p2524, hp2525);
                                          const zf::Path p2544 = zf::Path::cat(hp2523, hp2525);
                                          zf::S s2439;
                                          {
                                            zf::Acc acc2443(st);
                                            for (zf::Arcs it2440(st, t2436); it2440.next();) {
                                              rt.tick();
                                              const zf::Label h2441 = it2440.label;
                                              const zf::S t2442 = it2440.target;
                                              const zf::Path hp2527 = zf::Path::one(h2441);
                                              const zf::Path p2528 = zf::Path::cat(p2526, hp2527);
                                              const zf::Path p2545 = zf::Path::cat(p2544, hp2527);
                                              zf::S s2445;
                                              {
                                                zf::Acc acc2449(st);
                                                for (zf::Arcs it2446(st, t2442); it2446.next();) {
                                                rt.tick();
                                                const zf::Label h2447 = it2446.label;
                                                const zf::S t2448 = it2446.target;
                                                const zf::Path hp2529 = zf::Path::one(h2447);
                                                const zf::Path p2530 = zf::Path::cat(p2528, hp2529);
                                                const zf::Path p2546 = zf::Path::cat(p2545, hp2529);
                                                zf::S s2451;
                                                {
                                                zf::Acc acc2455(st);
                                                for (zf::Arcs it2452(st, t2448); it2452.next();) {
                                                rt.tick();
                                                const zf::Label h2453 = it2452.label;
                                                const zf::S t2454 = it2452.target;
                                                const zf::Path hp2531 = zf::Path::one(h2453);
                                                const zf::Path p2532 = zf::Path::cat(p2530, hp2531);
                                                const zf::Path p2547 = zf::Path::cat(p2546, hp2531);
                                                zf::S s2457;
                                                {
                                                zf::Acc acc2461(st);
                                                for (zf::Arcs it2458(st, t2454); it2458.next();) {
                                                rt.tick();
                                                const zf::Label h2459 = it2458.label;
                                                const zf::S t2460 = it2458.target;
                                                const zf::Path hp2533 = zf::Path::one(h2459);
                                                const zf::Path p2534 = zf::Path::cat(p2532, hp2533);
                                                const zf::Path p2548 = zf::Path::cat(p2547, hp2533);
                                                zf::S s2463;
                                                {
                                                zf::Acc acc2467(st);
                                                for (zf::Arcs it2464(st, t2460); it2464.next();) {
                                                rt.tick();
                                                const zf::Label h2465 = it2464.label;
                                                const zf::S t2466 = it2464.target;
                                                const zf::Path hp2535 = zf::Path::one(h2465);
                                                const zf::Path p2536 = zf::Path::cat(p2534, hp2535);
                                                const zf::Path p2549 = zf::Path::cat(p2548, hp2535);
                                                zf::S s2469;
                                                {
                                                zf::Acc acc2473(st);
                                                for (zf::Arcs it2470(st, t2466); it2470.next();) {
                                                rt.tick();
                                                const zf::Label h2471 = it2470.label;
                                                const zf::S t2472 = it2470.target;
                                                const zf::Path hp2537 = zf::Path::one(h2471);
                                                const zf::Path p2538 = zf::Path::cat(p2536, hp2537);
                                                const zf::Path p2550 = zf::Path::cat(p2549, hp2537);
                                                const zf::Path p2551 = zf::Path::cat(p2522, p2550);
                                                zf::S s2475;
                                                {
                                                zf::Acc acc2479(st);
                                                for (zf::Arcs it2476(st, t2472); it2476.next();) {
                                                rt.tick();
                                                const zf::Label h2477 = it2476.label;
                                                const zf::S t2478 = it2476.target;
                                                const zf::Path hp2500 = zf::Path::one(h2477);
                                                const zf::Path p2539 = zf::Path::cat(p2538, hp2500);
                                                zf::S s2481;
                                                {
                                                zf::Acc acc2485(st);
                                                for (zf::Arcs it2482(st, t2478); it2482.next();) {
                                                rt.tick();
                                                const zf::Label h2483 = it2482.label;
                                                const zf::S t2484 = it2482.target;
                                                const zf::Path hp2501 = zf::Path::one(h2483);
                                                const zf::Path p2502 = zf::Path::cat(hp2500, hp2501);
                                                const zf::Path p2540 = zf::Path::cat(p2539, hp2501);
                                                zf::S s2487;
                                                {
                                                zf::Acc acc2491(st);
                                                for (zf::Arcs it2488(st, t2484); it2488.next();) {
                                                rt.tick();
                                                const zf::Label h2489 = it2488.label;
                                                const zf::S t2490 = it2488.target;
                                                const zf::Path hp2503 = zf::Path::one(h2489);
                                                const zf::Path p2504 = zf::Path::cat(p2502, hp2503);
                                                const zf::Path p2541 = zf::Path::cat(p2540, hp2503);
                                                zf::S s2493;
                                                {
                                                zf::Acc acc2497(st);
                                                for (zf::Arcs it2494(st, t2490); it2494.next();) {
                                                rt.tick();
                                                const zf::Label h2495 = it2494.label;
                                                const zf::S t2496 = it2494.target;
                                                const zf::Path hp2505 = zf::Path::one(h2495);
                                                const zf::Path p2506 = zf::Path::cat(p2504, hp2505);
                                                const zf::Path p2542 = zf::Path::cat(p2541, hp2505);
                                                const zf::S s2664 = f2553(rt, t2496, p2506, p2542, p2551);
                                                const zf::S r2498 = s2664;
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
                      const zf::S r2408 = s2409;
                      acc2407.add(r2408);
                    }
                    s2403 = acc2407.done();
                  }
                  const zf::S r2402 = s2403;
                  acc2401.add(r2402);
                }
                s2397 = acc2401.done();
              }
              const zf::S r2396 = s2397;
              acc2395.add(r2396);
            }
            s2391 = acc2395.done();
          }
          const zf::S r2390 = s2391;
          acc2389.add(r2390);
        }
        s2385 = acc2389.done();
      }
      const zf::S r2384 = s2385;
      acc2383.add(r2384);
    }
    s2379 = acc2383.done();
  }
  zf::S s1;
  {
    zf::Acc acc2222(st);
    for (zf::Arcs it2219(st, s2); it2219.next();) {
      rt.tick();
      const zf::Label h2220 = it2219.label;
      const zf::S t2221 = it2219.target;
      const zf::Path hp2347 = zf::Path::one(h2220);
      zf::S s2224;
      {
        zf::Acc acc2228(st);
        for (zf::Arcs it2225(st, t2221); it2225.next();) {
          rt.tick();
          const zf::Label h2226 = it2225.label;
          const zf::S t2227 = it2225.target;
          const zf::Path hp2348 = zf::Path::one(h2226);
          const zf::Path p2349 = zf::Path::cat(hp2347, hp2348);
          zf::S s2230;
          {
            zf::Acc acc2234(st);
            for (zf::Arcs it2231(st, t2227); it2231.next();) {
              rt.tick();
              const zf::Label h2232 = it2231.label;
              const zf::S t2233 = it2231.target;
              const zf::Path hp2350 = zf::Path::one(h2232);
              const zf::Path p2351 = zf::Path::cat(p2349, hp2350);
              zf::S s2236;
              {
                zf::Acc acc2240(st);
                for (zf::Arcs it2237(st, t2233); it2237.next();) {
                  rt.tick();
                  const zf::Label h2238 = it2237.label;
                  const zf::S t2239 = it2237.target;
                  const zf::Path hp2352 = zf::Path::one(h2238);
                  const zf::Path p2353 = zf::Path::cat(p2351, hp2352);
                  zf::S s2242;
                  {
                    zf::Acc acc2246(st);
                    for (zf::Arcs it2243(st, t2239); it2243.next();) {
                      rt.tick();
                      const zf::Label h2244 = it2243.label;
                      const zf::S t2245 = it2243.target;
                      const zf::Path hp2354 = zf::Path::one(h2244);
                      const zf::Path p2355 = zf::Path::cat(p2353, hp2354);
                      zf::S s2248;
                      {
                        zf::Acc acc2252(st);
                        for (zf::Arcs it2249(st, t2245); it2249.next();) {
                          rt.tick();
                          const zf::Label h2250 = it2249.label;
                          const zf::S t2251 = it2249.target;
                          const zf::Path hp2356 = zf::Path::one(h2250);
                          const zf::Path p2357 = zf::Path::cat(p2355, hp2356);
                          zf::S s2254;
                          {
                            zf::Acc acc2258(st);
                            for (zf::Arcs it2255(st, t2251); it2255.next();) {
                              rt.tick();
                              const zf::Label h2256 = it2255.label;
                              const zf::S t2257 = it2255.target;
                              const zf::Path hp2358 = zf::Path::one(h2256);
                              const zf::Path p2359 = zf::Path::cat(p2357, hp2358);
                              zf::S s2260;
                              {
                                zf::Acc acc2264(st);
                                for (zf::Arcs it2261(st, t2257); it2261.next();) {
                                  rt.tick();
                                  const zf::Label h2262 = it2261.label;
                                  const zf::S t2263 = it2261.target;
                                  const zf::Path hp2360 = zf::Path::one(h2262);
                                  const zf::Path p2361 = zf::Path::cat(p2359, hp2360);
                                  zf::S s2266;
                                  {
                                    zf::Acc acc2270(st);
                                    for (zf::Arcs it2267(st, t2263); it2267.next();) {
                                      rt.tick();
                                      const zf::Label h2268 = it2267.label;
                                      const zf::S t2269 = it2267.target;
                                      const zf::Path hp2362 = zf::Path::one(h2268);
                                      zf::S s2272;
                                      {
                                        zf::Acc acc2276(st);
                                        for (zf::Arcs it2273(st, t2269); it2273.next();) {
                                          rt.tick();
                                          const zf::Label h2274 = it2273.label;
                                          const zf::S t2275 = it2273.target;
                                          const zf::Path hp2363 = zf::Path::one(h2274);
                                          const zf::Path p2364 = zf::Path::cat(hp2362, hp2363);
                                          zf::S s2278;
                                          {
                                            zf::Acc acc2282(st);
                                            for (zf::Arcs it2279(st, t2275); it2279.next();) {
                                              rt.tick();
                                              const zf::Label h2280 = it2279.label;
                                              const zf::S t2281 = it2279.target;
                                              const zf::Path hp2365 = zf::Path::one(h2280);
                                              const zf::Path p2366 = zf::Path::cat(p2364, hp2365);
                                              zf::S s2284;
                                              {
                                                zf::Acc acc2288(st);
                                                for (zf::Arcs it2285(st, t2281); it2285.next();) {
                                                rt.tick();
                                                const zf::Label h2286 = it2285.label;
                                                const zf::S t2287 = it2285.target;
                                                const zf::Path hp2367 = zf::Path::one(h2286);
                                                const zf::Path p2368 = zf::Path::cat(p2366, hp2367);
                                                zf::S s2290;
                                                {
                                                zf::Acc acc2294(st);
                                                for (zf::Arcs it2291(st, t2287); it2291.next();) {
                                                rt.tick();
                                                const zf::Label h2292 = it2291.label;
                                                const zf::S t2293 = it2291.target;
                                                const zf::Path hp2369 = zf::Path::one(h2292);
                                                const zf::Path p2370 = zf::Path::cat(p2368, hp2369);
                                                zf::S s2296;
                                                {
                                                zf::Acc acc2300(st);
                                                for (zf::Arcs it2297(st, t2293); it2297.next();) {
                                                rt.tick();
                                                const zf::Label h2298 = it2297.label;
                                                const zf::S t2299 = it2297.target;
                                                const zf::Path hp2371 = zf::Path::one(h2298);
                                                const zf::Path p2372 = zf::Path::cat(p2370, hp2371);
                                                zf::S s2302;
                                                {
                                                zf::Acc acc2306(st);
                                                for (zf::Arcs it2303(st, t2299); it2303.next();) {
                                                rt.tick();
                                                const zf::Label h2304 = it2303.label;
                                                const zf::S t2305 = it2303.target;
                                                const zf::Path hp2373 = zf::Path::one(h2304);
                                                const zf::Path p2374 = zf::Path::cat(p2372, hp2373);
                                                zf::S s2308;
                                                {
                                                zf::Acc acc2312(st);
                                                for (zf::Arcs it2309(st, t2305); it2309.next();) {
                                                rt.tick();
                                                const zf::Label h2310 = it2309.label;
                                                const zf::S t2311 = it2309.target;
                                                const zf::Path hp2375 = zf::Path::one(h2310);
                                                const zf::Path p2376 = zf::Path::cat(p2374, hp2375);
                                                const zf::Path p2377 = zf::Path::cat(p2361, p2376);
                                                zf::S s2314;
                                                {
                                                zf::Acc acc2318(st);
                                                for (zf::Arcs it2315(st, t2311); it2315.next();) {
                                                rt.tick();
                                                const zf::Label h2316 = it2315.label;
                                                const zf::S t2317 = it2315.target;
                                                const zf::Path hp2339 = zf::Path::one(h2316);
                                                zf::S s2320;
                                                {
                                                zf::Acc acc2324(st);
                                                for (zf::Arcs it2321(st, t2317); it2321.next();) {
                                                rt.tick();
                                                const zf::Label h2322 = it2321.label;
                                                const zf::S t2323 = it2321.target;
                                                const zf::Path hp2340 = zf::Path::one(h2322);
                                                const zf::Path p2341 = zf::Path::cat(hp2339, hp2340);
                                                zf::S s2326;
                                                {
                                                zf::Acc acc2330(st);
                                                for (zf::Arcs it2327(st, t2323); it2327.next();) {
                                                rt.tick();
                                                const zf::Label h2328 = it2327.label;
                                                const zf::S t2329 = it2327.target;
                                                const zf::Path hp2342 = zf::Path::one(h2328);
                                                const zf::Path p2343 = zf::Path::cat(p2341, hp2342);
                                                zf::S s2332;
                                                {
                                                zf::Acc acc2336(st);
                                                for (zf::Arcs it2333(st, t2329); it2333.next();) {
                                                rt.tick();
                                                const zf::Label h2334 = it2333.label;
                                                const zf::S t2335 = it2333.target;
                                                const zf::Path hp2344 = zf::Path::one(h2334);
                                                const zf::Path p2345 = zf::Path::cat(p2343, hp2344);
                                                const zf::S s3594 = f2666(rt, t2335, p2345, p2377, s2379);
                                                const zf::S r2337 = s3594;
                                                acc2336.add(r2337);
                                                }
                                                s2332 = acc2336.done();
                                                }
                                                const zf::S r2331 = s2332;
                                                acc2330.add(r2331);
                                                }
                                                s2326 = acc2330.done();
                                                }
                                                const zf::S r2325 = s2326;
                                                acc2324.add(r2325);
                                                }
                                                s2320 = acc2324.done();
                                                }
                                                const zf::S r2319 = s2320;
                                                acc2318.add(r2319);
                                                }
                                                s2314 = acc2318.done();
                                                }
                                                const zf::S r2313 = s2314;
                                                acc2312.add(r2313);
                                                }
                                                s2308 = acc2312.done();
                                                }
                                                const zf::S r2307 = s2308;
                                                acc2306.add(r2307);
                                                }
                                                s2302 = acc2306.done();
                                                }
                                                const zf::S r2301 = s2302;
                                                acc2300.add(r2301);
                                                }
                                                s2296 = acc2300.done();
                                                }
                                                const zf::S r2295 = s2296;
                                                acc2294.add(r2295);
                                                }
                                                s2290 = acc2294.done();
                                                }
                                                const zf::S r2289 = s2290;
                                                acc2288.add(r2289);
                                                }
                                                s2284 = acc2288.done();
                                              }
                                              const zf::S r2283 = s2284;
                                              acc2282.add(r2283);
                                            }
                                            s2278 = acc2282.done();
                                          }
                                          const zf::S r2277 = s2278;
                                          acc2276.add(r2277);
                                        }
                                        s2272 = acc2276.done();
                                      }
                                      const zf::S r2271 = s2272;
                                      acc2270.add(r2271);
                                    }
                                    s2266 = acc2270.done();
                                  }
                                  const zf::S r2265 = s2266;
                                  acc2264.add(r2265);
                                }
                                s2260 = acc2264.done();
                              }
                              const zf::S r2259 = s2260;
                              acc2258.add(r2259);
                            }
                            s2254 = acc2258.done();
                          }
                          const zf::S r2253 = s2254;
                          acc2252.add(r2253);
                        }
                        s2248 = acc2252.done();
                      }
                      const zf::S r2247 = s2248;
                      acc2246.add(r2247);
                    }
                    s2242 = acc2246.done();
                  }
                  const zf::S r2241 = s2242;
                  acc2240.add(r2241);
                }
                s2236 = acc2240.done();
              }
              const zf::S r2235 = s2236;
              acc2234.add(r2235);
            }
            s2230 = acc2234.done();
          }
          const zf::S r2229 = s2230;
          acc2228.add(r2229);
        }
        s2224 = acc2228.done();
      }
      const zf::S r2223 = s2224;
      acc2222.add(r2223);
    }
    s1 = acc2222.done();
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"34e0feee93e4bbc2e828", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
