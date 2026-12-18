// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 2cec2d1c7d3756371443
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K2{1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K3{1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K4{1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K5{1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Label L0d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L0e[] = {16, 32, 48, 64};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L1e[] = {8};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L2e[] = {32, 64, 96, 128};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L3e[] = {32};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L4e[] = {48, 96, 144, 192, 240, 288, 336, 384, 432, 480, 528, 576, 624, 672, 720, 768};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L5e[] = {48, 96, 144, 192, 240, 288, 336, 384, 432, 480};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L6e[] = {32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480, 512};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L7e[] = {32, 64, 96, 128};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L8e[] = {32, 64};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L9e[] = {32, 64, 96, 128};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L10e[] = {32, 64, 96};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L11e[] = {32, 64, 96, 128};
static zf::S L11 = zf::kEmpty;
static const zf::Label L12d[] = {1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L12e[] = {32, 64, 96, 128};
static zf::S L12 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s5 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s6 = zf::kEmpty;
  if (zf::has_groups(st, s5)) {
    const zf::Path p7 = zf::Path::cat(a0, K2);
    const zf::S s8 = st.unwrap(L4, p7);
    const zf::S s9 = st.unwrap(L5, p7);
    const zf::S s10 = r4(rt, K0, K1, p7, L0, L2, L3, s8, s9);
    const zf::S s11 = zf::mat(st, zf::inter(zf::base(s10), zf::base(L6)));
    s6 = zf::mat(st, zf::wrap(zf::base(s11), p7));
  }
  const zf::S s13 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s12;
  {
    zf::Acc acc17(st);
    for (zf::Arcs it14(st, s13); it14.next();) {
      rt.tick();
      const zf::Label h15 = it14.label;
      const zf::S t16 = it14.target;
      const zf::Path hp61 = zf::Path::one(h15);
      zf::S s19;
      {
        zf::Acc acc23(st);
        for (zf::Arcs it20(st, t16); it20.next();) {
          rt.tick();
          const zf::Label h21 = it20.label;
          const zf::S t22 = it20.target;
          const zf::Path hp62 = zf::Path::one(h21);
          const zf::Path p63 = zf::Path::cat(hp61, hp62);
          zf::S s25;
          {
            zf::Acc acc29(st);
            for (zf::Arcs it26(st, t22); it26.next();) {
              rt.tick();
              const zf::Label h27 = it26.label;
              const zf::S t28 = it26.target;
              const zf::Path hp64 = zf::Path::one(h27);
              const zf::Path p65 = zf::Path::cat(p63, hp64);
              zf::S s31;
              {
                zf::Acc acc35(st);
                for (zf::Arcs it32(st, t28); it32.next();) {
                  rt.tick();
                  const zf::Label h33 = it32.label;
                  const zf::S t34 = it32.target;
                  const zf::Path hp66 = zf::Path::one(h33);
                  const zf::Path p67 = zf::Path::cat(p65, hp66);
                  zf::S s37;
                  {
                    zf::Acc acc41(st);
                    for (zf::Arcs it38(st, t34); it38.next();) {
                      rt.tick();
                      const zf::Label h39 = it38.label;
                      const zf::S t40 = it38.target;
                      const zf::Path hp68 = zf::Path::one(h39);
                      const zf::Path p69 = zf::Path::cat(p67, hp68);
                      zf::S s43;
                      {
                        zf::Acc acc47(st);
                        for (zf::Arcs it44(st, t40); it44.next();) {
                          rt.tick();
                          const zf::Label h45 = it44.label;
                          const zf::S t46 = it44.target;
                          const zf::Path hp70 = zf::Path::one(h45);
                          const zf::Path p71 = zf::Path::cat(p69, hp70);
                          zf::S s49;
                          {
                            zf::Acc acc53(st);
                            for (zf::Arcs it50(st, t46); it50.next();) {
                              rt.tick();
                              const zf::Label h51 = it50.label;
                              const zf::S t52 = it50.target;
                              const zf::Path hp72 = zf::Path::one(h51);
                              const zf::Path p73 = zf::Path::cat(p71, hp72);
                              zf::S s55;
                              {
                                zf::Acc acc59(st);
                                for (zf::Arcs it56(st, t52); it56.next();) {
                                  rt.tick();
                                  const zf::Label h57 = it56.label;
                                  const zf::S t58 = it56.target;
                                  const zf::Path hp74 = zf::Path::one(h57);
                                  const zf::Path p75 = zf::Path::cat(p73, hp74);
                                  const zf::Path p76 = zf::Path::cat(a0, p75);
                                  const zf::S s77 = r0(rt, p76, t58);
                                  const zf::S r60 = s77;
                                  acc59.add(r60);
                                }
                                s55 = acc59.done();
                              }
                              const zf::S r54 = s55;
                              acc53.add(r54);
                            }
                            s49 = acc53.done();
                          }
                          const zf::S r48 = s49;
                          acc47.add(r48);
                        }
                        s43 = acc47.done();
                      }
                      const zf::S r42 = s43;
                      acc41.add(r42);
                    }
                    s37 = acc41.done();
                  }
                  const zf::S r36 = s37;
                  acc35.add(r36);
                }
                s31 = acc35.done();
              }
              const zf::S r30 = s31;
              acc29.add(r30);
            }
            s25 = acc29.done();
          }
          const zf::S r24 = s25;
          acc23.add(r24);
        }
        s19 = acc23.done();
      }
      const zf::S r18 = s19;
      acc17.add(r18);
    }
    s12 = acc17.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s12)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s79 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s78;
  {
    zf::Acc acc83(st);
    for (zf::Arcs it80(st, s79); it80.next();) {
      rt.tick();
      const zf::Label h81 = it80.label;
      const zf::S t82 = it80.target;
      const zf::Path p127 = zf::Path::cat(a0, K2);
      zf::S s85;
      {
        zf::Acc acc89(st);
        for (zf::Arcs it86(st, t82); it86.next();) {
          rt.tick();
          const zf::Label h87 = it86.label;
          const zf::S t88 = it86.target;
          zf::S s91;
          {
            zf::Acc acc95(st);
            for (zf::Arcs it92(st, t88); it92.next();) {
              rt.tick();
              const zf::Label h93 = it92.label;
              const zf::S t94 = it92.target;
              zf::S s97;
              {
                zf::Acc acc101(st);
                for (zf::Arcs it98(st, t94); it98.next();) {
                  rt.tick();
                  const zf::Label h99 = it98.label;
                  const zf::S t100 = it98.target;
                  zf::S s103;
                  {
                    zf::Acc acc107(st);
                    for (zf::Arcs it104(st, t100); it104.next();) {
                      rt.tick();
                      const zf::Label h105 = it104.label;
                      const zf::S t106 = it104.target;
                      zf::S s109;
                      {
                        zf::Acc acc113(st);
                        for (zf::Arcs it110(st, t106); it110.next();) {
                          rt.tick();
                          const zf::Label h111 = it110.label;
                          const zf::S t112 = it110.target;
                          zf::S s115;
                          {
                            zf::Acc acc119(st);
                            for (zf::Arcs it116(st, t112); it116.next();) {
                              rt.tick();
                              const zf::Label h117 = it116.label;
                              const zf::S t118 = it116.target;
                              zf::S s121;
                              {
                                zf::Acc acc125(st);
                                for (zf::Arcs it122(st, t118); it122.next();) {
                                  rt.tick();
                                  const zf::Label h123 = it122.label;
                                  const zf::S t124 = it122.target;
                                  const zf::S s128 = st.unwrap(t124, K3);
                                  const zf::S s129 = r5(rt, K0, p127, zf::mat(st, zf::sub(zf::base(L0), zf::base(s128))), t124, L0, L7, L8, L6);
                                  const zf::S r126 = s129;
                                  acc125.add(r126);
                                }
                                s121 = acc125.done();
                              }
                              const zf::S r120 = s121;
                              acc119.add(r120);
                            }
                            s115 = acc119.done();
                          }
                          const zf::S r114 = s115;
                          acc113.add(r114);
                        }
                        s109 = acc113.done();
                      }
                      const zf::S r108 = s109;
                      acc107.add(r108);
                    }
                    s103 = acc107.done();
                  }
                  const zf::S r102 = s103;
                  acc101.add(r102);
                }
                s97 = acc101.done();
              }
              const zf::S r96 = s97;
              acc95.add(r96);
            }
            s91 = acc95.done();
          }
          const zf::S r90 = s91;
          acc89.add(r90);
        }
        s85 = acc89.done();
      }
      const zf::S r84 = s85;
      acc83.add(r84);
    }
    s78 = acc83.done();
  }
  const zf::S s131 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s130;
  {
    zf::Acc acc135(st);
    for (zf::Arcs it132(st, s131); it132.next();) {
      rt.tick();
      const zf::Label h133 = it132.label;
      const zf::S t134 = it132.target;
      const zf::Path hp179 = zf::Path::one(h133);
      zf::S s137;
      {
        zf::Acc acc141(st);
        for (zf::Arcs it138(st, t134); it138.next();) {
          rt.tick();
          const zf::Label h139 = it138.label;
          const zf::S t140 = it138.target;
          const zf::Path hp180 = zf::Path::one(h139);
          const zf::Path p181 = zf::Path::cat(hp179, hp180);
          zf::S s143;
          {
            zf::Acc acc147(st);
            for (zf::Arcs it144(st, t140); it144.next();) {
              rt.tick();
              const zf::Label h145 = it144.label;
              const zf::S t146 = it144.target;
              const zf::Path hp182 = zf::Path::one(h145);
              const zf::Path p183 = zf::Path::cat(p181, hp182);
              zf::S s149;
              {
                zf::Acc acc153(st);
                for (zf::Arcs it150(st, t146); it150.next();) {
                  rt.tick();
                  const zf::Label h151 = it150.label;
                  const zf::S t152 = it150.target;
                  const zf::Path hp184 = zf::Path::one(h151);
                  const zf::Path p185 = zf::Path::cat(p183, hp184);
                  zf::S s155;
                  {
                    zf::Acc acc159(st);
                    for (zf::Arcs it156(st, t152); it156.next();) {
                      rt.tick();
                      const zf::Label h157 = it156.label;
                      const zf::S t158 = it156.target;
                      const zf::Path hp186 = zf::Path::one(h157);
                      const zf::Path p187 = zf::Path::cat(p185, hp186);
                      zf::S s161;
                      {
                        zf::Acc acc165(st);
                        for (zf::Arcs it162(st, t158); it162.next();) {
                          rt.tick();
                          const zf::Label h163 = it162.label;
                          const zf::S t164 = it162.target;
                          const zf::Path hp188 = zf::Path::one(h163);
                          const zf::Path p189 = zf::Path::cat(p187, hp188);
                          zf::S s167;
                          {
                            zf::Acc acc171(st);
                            for (zf::Arcs it168(st, t164); it168.next();) {
                              rt.tick();
                              const zf::Label h169 = it168.label;
                              const zf::S t170 = it168.target;
                              const zf::Path hp190 = zf::Path::one(h169);
                              const zf::Path p191 = zf::Path::cat(p189, hp190);
                              zf::S s173;
                              {
                                zf::Acc acc177(st);
                                for (zf::Arcs it174(st, t170); it174.next();) {
                                  rt.tick();
                                  const zf::Label h175 = it174.label;
                                  const zf::S t176 = it174.target;
                                  const zf::Path hp192 = zf::Path::one(h175);
                                  const zf::Path p193 = zf::Path::cat(p191, hp192);
                                  const zf::Path p194 = zf::Path::cat(a0, p193);
                                  const zf::S s195 = r1(rt, p194, t176);
                                  const zf::S r178 = s195;
                                  acc177.add(r178);
                                }
                                s173 = acc177.done();
                              }
                              const zf::S r172 = s173;
                              acc171.add(r172);
                            }
                            s167 = acc171.done();
                          }
                          const zf::S r166 = s167;
                          acc165.add(r166);
                        }
                        s161 = acc165.done();
                      }
                      const zf::S r160 = s161;
                      acc159.add(r160);
                    }
                    s155 = acc159.done();
                  }
                  const zf::S r154 = s155;
                  acc153.add(r154);
                }
                s149 = acc153.done();
              }
              const zf::S r148 = s149;
              acc147.add(r148);
            }
            s143 = acc147.done();
          }
          const zf::S r142 = s143;
          acc141.add(r142);
        }
        s137 = acc141.done();
      }
      const zf::S r136 = s137;
      acc135.add(r136);
    }
    s130 = acc135.done();
  }
  return zf::mat(st, zf::uni(zf::base(s78), zf::base(s130)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s197 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s196;
  {
    zf::Acc acc201(st);
    for (zf::Arcs it198(st, s197); it198.next();) {
      rt.tick();
      const zf::Label h199 = it198.label;
      const zf::S t200 = it198.target;
      const zf::Path p245 = zf::Path::cat(a0, K2);
      zf::S s203;
      {
        zf::Acc acc207(st);
        for (zf::Arcs it204(st, t200); it204.next();) {
          rt.tick();
          const zf::Label h205 = it204.label;
          const zf::S t206 = it204.target;
          zf::S s209;
          {
            zf::Acc acc213(st);
            for (zf::Arcs it210(st, t206); it210.next();) {
              rt.tick();
              const zf::Label h211 = it210.label;
              const zf::S t212 = it210.target;
              zf::S s215;
              {
                zf::Acc acc219(st);
                for (zf::Arcs it216(st, t212); it216.next();) {
                  rt.tick();
                  const zf::Label h217 = it216.label;
                  const zf::S t218 = it216.target;
                  zf::S s221;
                  {
                    zf::Acc acc225(st);
                    for (zf::Arcs it222(st, t218); it222.next();) {
                      rt.tick();
                      const zf::Label h223 = it222.label;
                      const zf::S t224 = it222.target;
                      zf::S s227;
                      {
                        zf::Acc acc231(st);
                        for (zf::Arcs it228(st, t224); it228.next();) {
                          rt.tick();
                          const zf::Label h229 = it228.label;
                          const zf::S t230 = it228.target;
                          zf::S s233;
                          {
                            zf::Acc acc237(st);
                            for (zf::Arcs it234(st, t230); it234.next();) {
                              rt.tick();
                              const zf::Label h235 = it234.label;
                              const zf::S t236 = it234.target;
                              zf::S s239;
                              {
                                zf::Acc acc243(st);
                                for (zf::Arcs it240(st, t236); it240.next();) {
                                  rt.tick();
                                  const zf::Label h241 = it240.label;
                                  const zf::S t242 = it240.target;
                                  const zf::S s246 = r6(rt, K0, p245, t242, L0, L9, L10, L6);
                                  const zf::S r244 = s246;
                                  acc243.add(r244);
                                }
                                s239 = acc243.done();
                              }
                              const zf::S r238 = s239;
                              acc237.add(r238);
                            }
                            s233 = acc237.done();
                          }
                          const zf::S r232 = s233;
                          acc231.add(r232);
                        }
                        s227 = acc231.done();
                      }
                      const zf::S r226 = s227;
                      acc225.add(r226);
                    }
                    s221 = acc225.done();
                  }
                  const zf::S r220 = s221;
                  acc219.add(r220);
                }
                s215 = acc219.done();
              }
              const zf::S r214 = s215;
              acc213.add(r214);
            }
            s209 = acc213.done();
          }
          const zf::S r208 = s209;
          acc207.add(r208);
        }
        s203 = acc207.done();
      }
      const zf::S r202 = s203;
      acc201.add(r202);
    }
    s196 = acc201.done();
  }
  const zf::S s248 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s247;
  {
    zf::Acc acc252(st);
    for (zf::Arcs it249(st, s248); it249.next();) {
      rt.tick();
      const zf::Label h250 = it249.label;
      const zf::S t251 = it249.target;
      const zf::Path hp296 = zf::Path::one(h250);
      zf::S s254;
      {
        zf::Acc acc258(st);
        for (zf::Arcs it255(st, t251); it255.next();) {
          rt.tick();
          const zf::Label h256 = it255.label;
          const zf::S t257 = it255.target;
          const zf::Path hp297 = zf::Path::one(h256);
          const zf::Path p298 = zf::Path::cat(hp296, hp297);
          zf::S s260;
          {
            zf::Acc acc264(st);
            for (zf::Arcs it261(st, t257); it261.next();) {
              rt.tick();
              const zf::Label h262 = it261.label;
              const zf::S t263 = it261.target;
              const zf::Path hp299 = zf::Path::one(h262);
              const zf::Path p300 = zf::Path::cat(p298, hp299);
              zf::S s266;
              {
                zf::Acc acc270(st);
                for (zf::Arcs it267(st, t263); it267.next();) {
                  rt.tick();
                  const zf::Label h268 = it267.label;
                  const zf::S t269 = it267.target;
                  const zf::Path hp301 = zf::Path::one(h268);
                  const zf::Path p302 = zf::Path::cat(p300, hp301);
                  zf::S s272;
                  {
                    zf::Acc acc276(st);
                    for (zf::Arcs it273(st, t269); it273.next();) {
                      rt.tick();
                      const zf::Label h274 = it273.label;
                      const zf::S t275 = it273.target;
                      const zf::Path hp303 = zf::Path::one(h274);
                      const zf::Path p304 = zf::Path::cat(p302, hp303);
                      zf::S s278;
                      {
                        zf::Acc acc282(st);
                        for (zf::Arcs it279(st, t275); it279.next();) {
                          rt.tick();
                          const zf::Label h280 = it279.label;
                          const zf::S t281 = it279.target;
                          const zf::Path hp305 = zf::Path::one(h280);
                          const zf::Path p306 = zf::Path::cat(p304, hp305);
                          zf::S s284;
                          {
                            zf::Acc acc288(st);
                            for (zf::Arcs it285(st, t281); it285.next();) {
                              rt.tick();
                              const zf::Label h286 = it285.label;
                              const zf::S t287 = it285.target;
                              const zf::Path hp307 = zf::Path::one(h286);
                              const zf::Path p308 = zf::Path::cat(p306, hp307);
                              zf::S s290;
                              {
                                zf::Acc acc294(st);
                                for (zf::Arcs it291(st, t287); it291.next();) {
                                  rt.tick();
                                  const zf::Label h292 = it291.label;
                                  const zf::S t293 = it291.target;
                                  const zf::Path hp309 = zf::Path::one(h292);
                                  const zf::Path p310 = zf::Path::cat(p308, hp309);
                                  const zf::Path p311 = zf::Path::cat(a0, p310);
                                  const zf::S s312 = r2(rt, p311, t293);
                                  const zf::S r295 = s312;
                                  acc294.add(r295);
                                }
                                s290 = acc294.done();
                              }
                              const zf::S r289 = s290;
                              acc288.add(r289);
                            }
                            s284 = acc288.done();
                          }
                          const zf::S r283 = s284;
                          acc282.add(r283);
                        }
                        s278 = acc282.done();
                      }
                      const zf::S r277 = s278;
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
    s247 = acc252.done();
  }
  return zf::mat(st, zf::uni(zf::base(s196), zf::base(s247)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s314 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s313;
  {
    zf::Acc acc318(st);
    for (zf::Arcs it315(st, s314); it315.next();) {
      rt.tick();
      const zf::Label h316 = it315.label;
      const zf::S t317 = it315.target;
      const zf::Path p362 = zf::Path::cat(a0, K2);
      zf::S s320;
      {
        zf::Acc acc324(st);
        for (zf::Arcs it321(st, t317); it321.next();) {
          rt.tick();
          const zf::Label h322 = it321.label;
          const zf::S t323 = it321.target;
          zf::S s326;
          {
            zf::Acc acc330(st);
            for (zf::Arcs it327(st, t323); it327.next();) {
              rt.tick();
              const zf::Label h328 = it327.label;
              const zf::S t329 = it327.target;
              zf::S s332;
              {
                zf::Acc acc336(st);
                for (zf::Arcs it333(st, t329); it333.next();) {
                  rt.tick();
                  const zf::Label h334 = it333.label;
                  const zf::S t335 = it333.target;
                  zf::S s338;
                  {
                    zf::Acc acc342(st);
                    for (zf::Arcs it339(st, t335); it339.next();) {
                      rt.tick();
                      const zf::Label h340 = it339.label;
                      const zf::S t341 = it339.target;
                      zf::S s344;
                      {
                        zf::Acc acc348(st);
                        for (zf::Arcs it345(st, t341); it345.next();) {
                          rt.tick();
                          const zf::Label h346 = it345.label;
                          const zf::S t347 = it345.target;
                          zf::S s350;
                          {
                            zf::Acc acc354(st);
                            for (zf::Arcs it351(st, t347); it351.next();) {
                              rt.tick();
                              const zf::Label h352 = it351.label;
                              const zf::S t353 = it351.target;
                              zf::S s356;
                              {
                                zf::Acc acc360(st);
                                for (zf::Arcs it357(st, t353); it357.next();) {
                                  rt.tick();
                                  const zf::Label h358 = it357.label;
                                  const zf::S t359 = it357.target;
                                  const zf::S s363 = r7(rt, K0, p362, t359, L0, L11, L12, L6);
                                  const zf::S r361 = s363;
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
      const zf::S r319 = s320;
      acc318.add(r319);
    }
    s313 = acc318.done();
  }
  const zf::S s365 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s364;
  {
    zf::Acc acc369(st);
    for (zf::Arcs it366(st, s365); it366.next();) {
      rt.tick();
      const zf::Label h367 = it366.label;
      const zf::S t368 = it366.target;
      const zf::Path hp413 = zf::Path::one(h367);
      zf::S s371;
      {
        zf::Acc acc375(st);
        for (zf::Arcs it372(st, t368); it372.next();) {
          rt.tick();
          const zf::Label h373 = it372.label;
          const zf::S t374 = it372.target;
          const zf::Path hp414 = zf::Path::one(h373);
          const zf::Path p415 = zf::Path::cat(hp413, hp414);
          zf::S s377;
          {
            zf::Acc acc381(st);
            for (zf::Arcs it378(st, t374); it378.next();) {
              rt.tick();
              const zf::Label h379 = it378.label;
              const zf::S t380 = it378.target;
              const zf::Path hp416 = zf::Path::one(h379);
              const zf::Path p417 = zf::Path::cat(p415, hp416);
              zf::S s383;
              {
                zf::Acc acc387(st);
                for (zf::Arcs it384(st, t380); it384.next();) {
                  rt.tick();
                  const zf::Label h385 = it384.label;
                  const zf::S t386 = it384.target;
                  const zf::Path hp418 = zf::Path::one(h385);
                  const zf::Path p419 = zf::Path::cat(p417, hp418);
                  zf::S s389;
                  {
                    zf::Acc acc393(st);
                    for (zf::Arcs it390(st, t386); it390.next();) {
                      rt.tick();
                      const zf::Label h391 = it390.label;
                      const zf::S t392 = it390.target;
                      const zf::Path hp420 = zf::Path::one(h391);
                      const zf::Path p421 = zf::Path::cat(p419, hp420);
                      zf::S s395;
                      {
                        zf::Acc acc399(st);
                        for (zf::Arcs it396(st, t392); it396.next();) {
                          rt.tick();
                          const zf::Label h397 = it396.label;
                          const zf::S t398 = it396.target;
                          const zf::Path hp422 = zf::Path::one(h397);
                          const zf::Path p423 = zf::Path::cat(p421, hp422);
                          zf::S s401;
                          {
                            zf::Acc acc405(st);
                            for (zf::Arcs it402(st, t398); it402.next();) {
                              rt.tick();
                              const zf::Label h403 = it402.label;
                              const zf::S t404 = it402.target;
                              const zf::Path hp424 = zf::Path::one(h403);
                              const zf::Path p425 = zf::Path::cat(p423, hp424);
                              zf::S s407;
                              {
                                zf::Acc acc411(st);
                                for (zf::Arcs it408(st, t404); it408.next();) {
                                  rt.tick();
                                  const zf::Label h409 = it408.label;
                                  const zf::S t410 = it408.target;
                                  const zf::Path hp426 = zf::Path::one(h409);
                                  const zf::Path p427 = zf::Path::cat(p425, hp426);
                                  const zf::Path p428 = zf::Path::cat(a0, p427);
                                  const zf::S s429 = r3(rt, p428, t410);
                                  const zf::S r412 = s429;
                                  acc411.add(r412);
                                }
                                s407 = acc411.done();
                              }
                              const zf::S r406 = s407;
                              acc405.add(r406);
                            }
                            s401 = acc405.done();
                          }
                          const zf::S r400 = s401;
                          acc399.add(r400);
                        }
                        s395 = acc399.done();
                      }
                      const zf::S r394 = s395;
                      acc393.add(r394);
                    }
                    s389 = acc393.done();
                  }
                  const zf::S r388 = s389;
                  acc387.add(r388);
                }
                s383 = acc387.done();
              }
              const zf::S r382 = s383;
              acc381.add(r382);
            }
            s377 = acc381.done();
          }
          const zf::S r376 = s377;
          acc375.add(r376);
        }
        s371 = acc375.done();
      }
      const zf::S r370 = s371;
      acc369.add(r370);
    }
    s364 = acc369.done();
  }
  return zf::mat(st, zf::uni(zf::base(s313), zf::base(s364)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s430 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s431 = zf::kEmpty;
  if (zf::has_groups(st, s430)) {
    const zf::Path p432 = zf::Path::cat(a0, K2);
    const zf::S s433 = zf::mat(st, zf::single(st, p432));
    const zf::S s434 = zf::mat(st, zf::single(st, a2));
    const zf::S s435 = st.unwrap(b1, p432);
    const zf::S s436 = st.unwrap(b2, p432);
    const zf::S s437 = st.unwrap(b3, p432);
    const zf::S s438 = st.unwrap(b4, p432);
    s431 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s433), a1)), zf::mat(st, zf::wrap(zf::base(s434), p432)), zf::mat(st, zf::cat(zf::uni(zf::base(s435), zf::base(s436)), zf::mat(st, zf::uni(zf::base(s437), zf::base(s438)))))}));
  }
  const zf::S s440 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s439;
  {
    zf::Acc acc444(st);
    for (zf::Arcs it441(st, s440); it441.next();) {
      rt.tick();
      const zf::Label h442 = it441.label;
      const zf::S t443 = it441.target;
      const zf::Path hp488 = zf::Path::one(h442);
      zf::S s446;
      {
        zf::Acc acc450(st);
        for (zf::Arcs it447(st, t443); it447.next();) {
          rt.tick();
          const zf::Label h448 = it447.label;
          const zf::S t449 = it447.target;
          const zf::Path hp489 = zf::Path::one(h448);
          const zf::Path p490 = zf::Path::cat(hp488, hp489);
          zf::S s452;
          {
            zf::Acc acc456(st);
            for (zf::Arcs it453(st, t449); it453.next();) {
              rt.tick();
              const zf::Label h454 = it453.label;
              const zf::S t455 = it453.target;
              const zf::Path hp491 = zf::Path::one(h454);
              const zf::Path p492 = zf::Path::cat(p490, hp491);
              zf::S s458;
              {
                zf::Acc acc462(st);
                for (zf::Arcs it459(st, t455); it459.next();) {
                  rt.tick();
                  const zf::Label h460 = it459.label;
                  const zf::S t461 = it459.target;
                  const zf::Path hp493 = zf::Path::one(h460);
                  const zf::Path p494 = zf::Path::cat(p492, hp493);
                  zf::S s464;
                  {
                    zf::Acc acc468(st);
                    for (zf::Arcs it465(st, t461); it465.next();) {
                      rt.tick();
                      const zf::Label h466 = it465.label;
                      const zf::S t467 = it465.target;
                      const zf::Path hp495 = zf::Path::one(h466);
                      const zf::Path p496 = zf::Path::cat(p494, hp495);
                      zf::S s470;
                      {
                        zf::Acc acc474(st);
                        for (zf::Arcs it471(st, t467); it471.next();) {
                          rt.tick();
                          const zf::Label h472 = it471.label;
                          const zf::S t473 = it471.target;
                          const zf::Path hp497 = zf::Path::one(h472);
                          const zf::Path p498 = zf::Path::cat(p496, hp497);
                          zf::S s476;
                          {
                            zf::Acc acc480(st);
                            for (zf::Arcs it477(st, t473); it477.next();) {
                              rt.tick();
                              const zf::Label h478 = it477.label;
                              const zf::S t479 = it477.target;
                              const zf::Path hp499 = zf::Path::one(h478);
                              const zf::Path p500 = zf::Path::cat(p498, hp499);
                              zf::S s482;
                              {
                                zf::Acc acc486(st);
                                for (zf::Arcs it483(st, t479); it483.next();) {
                                  rt.tick();
                                  const zf::Label h484 = it483.label;
                                  const zf::S t485 = it483.target;
                                  const zf::Path hp501 = zf::Path::one(h484);
                                  const zf::Path p502 = zf::Path::cat(p500, hp501);
                                  const zf::Path p503 = zf::Path::cat(a0, p502);
                                  const zf::S s504 = r4(rt, p503, a1, a2, t485, b1, b2, b3, b4);
                                  const zf::S r487 = s504;
                                  acc486.add(r487);
                                }
                                s482 = acc486.done();
                              }
                              const zf::S r481 = s482;
                              acc480.add(r481);
                            }
                            s476 = acc480.done();
                          }
                          const zf::S r475 = s476;
                          acc474.add(r475);
                        }
                        s470 = acc474.done();
                      }
                      const zf::S r469 = s470;
                      acc468.add(r469);
                    }
                    s464 = acc468.done();
                  }
                  const zf::S r463 = s464;
                  acc462.add(r463);
                }
                s458 = acc462.done();
              }
              const zf::S r457 = s458;
              acc456.add(r457);
            }
            s452 = acc456.done();
          }
          const zf::S r451 = s452;
          acc450.add(r451);
        }
        s446 = acc450.done();
      }
      const zf::S r445 = s446;
      acc444.add(r445);
    }
    s439 = acc444.done();
  }
  return zf::mat(st, zf::uni(zf::base(s431), zf::base(s439)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s505 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s506 = zf::kEmpty;
  if (zf::has_groups(st, s505)) {
    const zf::Path p507 = zf::Path::cat(a0, K2);
    const zf::S s508 = st.unwrap(L4, p507);
    const zf::S s509 = st.unwrap(L5, p507);
    const zf::S s510 = r4(rt, K0, K3, p507, b2, b3, b4, s508, s509);
    const zf::S s511 = zf::mat(st, zf::uni(zf::inter(zf::base(s510), zf::base(b5)), zf::base(b1)));
    const zf::Path p512 = zf::Path::cat(p507, a1);
    s506 = zf::mat(st, zf::wrap(zf::base(s511), p512));
  }
  const zf::S s514 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s513;
  {
    zf::Acc acc518(st);
    for (zf::Arcs it515(st, s514); it515.next();) {
      rt.tick();
      const zf::Label h516 = it515.label;
      const zf::S t517 = it515.target;
      const zf::Path hp562 = zf::Path::one(h516);
      zf::S s520;
      {
        zf::Acc acc524(st);
        for (zf::Arcs it521(st, t517); it521.next();) {
          rt.tick();
          const zf::Label h522 = it521.label;
          const zf::S t523 = it521.target;
          const zf::Path hp563 = zf::Path::one(h522);
          const zf::Path p564 = zf::Path::cat(hp562, hp563);
          zf::S s526;
          {
            zf::Acc acc530(st);
            for (zf::Arcs it527(st, t523); it527.next();) {
              rt.tick();
              const zf::Label h528 = it527.label;
              const zf::S t529 = it527.target;
              const zf::Path hp565 = zf::Path::one(h528);
              const zf::Path p566 = zf::Path::cat(p564, hp565);
              zf::S s532;
              {
                zf::Acc acc536(st);
                for (zf::Arcs it533(st, t529); it533.next();) {
                  rt.tick();
                  const zf::Label h534 = it533.label;
                  const zf::S t535 = it533.target;
                  const zf::Path hp567 = zf::Path::one(h534);
                  const zf::Path p568 = zf::Path::cat(p566, hp567);
                  zf::S s538;
                  {
                    zf::Acc acc542(st);
                    for (zf::Arcs it539(st, t535); it539.next();) {
                      rt.tick();
                      const zf::Label h540 = it539.label;
                      const zf::S t541 = it539.target;
                      const zf::Path hp569 = zf::Path::one(h540);
                      const zf::Path p570 = zf::Path::cat(p568, hp569);
                      zf::S s544;
                      {
                        zf::Acc acc548(st);
                        for (zf::Arcs it545(st, t541); it545.next();) {
                          rt.tick();
                          const zf::Label h546 = it545.label;
                          const zf::S t547 = it545.target;
                          const zf::Path hp571 = zf::Path::one(h546);
                          const zf::Path p572 = zf::Path::cat(p570, hp571);
                          zf::S s550;
                          {
                            zf::Acc acc554(st);
                            for (zf::Arcs it551(st, t547); it551.next();) {
                              rt.tick();
                              const zf::Label h552 = it551.label;
                              const zf::S t553 = it551.target;
                              const zf::Path hp573 = zf::Path::one(h552);
                              const zf::Path p574 = zf::Path::cat(p572, hp573);
                              zf::S s556;
                              {
                                zf::Acc acc560(st);
                                for (zf::Arcs it557(st, t553); it557.next();) {
                                  rt.tick();
                                  const zf::Label h558 = it557.label;
                                  const zf::S t559 = it557.target;
                                  const zf::Path hp575 = zf::Path::one(h558);
                                  const zf::Path p576 = zf::Path::cat(p574, hp575);
                                  const zf::Path p577 = zf::Path::cat(a0, p576);
                                  const zf::S s578 = r5(rt, p577, a1, t559, b1, b2, b3, b4, b5);
                                  const zf::S r561 = s578;
                                  acc560.add(r561);
                                }
                                s556 = acc560.done();
                              }
                              const zf::S r555 = s556;
                              acc554.add(r555);
                            }
                            s550 = acc554.done();
                          }
                          const zf::S r549 = s550;
                          acc548.add(r549);
                        }
                        s544 = acc548.done();
                      }
                      const zf::S r543 = s544;
                      acc542.add(r543);
                    }
                    s538 = acc542.done();
                  }
                  const zf::S r537 = s538;
                  acc536.add(r537);
                }
                s532 = acc536.done();
              }
              const zf::S r531 = s532;
              acc530.add(r531);
            }
            s526 = acc530.done();
          }
          const zf::S r525 = s526;
          acc524.add(r525);
        }
        s520 = acc524.done();
      }
      const zf::S r519 = s520;
      acc518.add(r519);
    }
    s513 = acc518.done();
  }
  return zf::mat(st, zf::uni(zf::base(s506), zf::base(s513)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s580 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s579;
  {
    zf::Acc acc584(st);
    for (zf::Arcs it581(st, s580); it581.next();) {
      rt.tick();
      const zf::Label h582 = it581.label;
      const zf::S t583 = it581.target;
      const zf::Path p628 = zf::Path::cat(a0, K2);
      zf::S s586;
      {
        zf::Acc acc590(st);
        for (zf::Arcs it587(st, t583); it587.next();) {
          rt.tick();
          const zf::Label h588 = it587.label;
          const zf::S t589 = it587.target;
          zf::S s592;
          {
            zf::Acc acc596(st);
            for (zf::Arcs it593(st, t589); it593.next();) {
              rt.tick();
              const zf::Label h594 = it593.label;
              const zf::S t595 = it593.target;
              zf::S s598;
              {
                zf::Acc acc602(st);
                for (zf::Arcs it599(st, t595); it599.next();) {
                  rt.tick();
                  const zf::Label h600 = it599.label;
                  const zf::S t601 = it599.target;
                  zf::S s604;
                  {
                    zf::Acc acc608(st);
                    for (zf::Arcs it605(st, t601); it605.next();) {
                      rt.tick();
                      const zf::Label h606 = it605.label;
                      const zf::S t607 = it605.target;
                      zf::S s610;
                      {
                        zf::Acc acc614(st);
                        for (zf::Arcs it611(st, t607); it611.next();) {
                          rt.tick();
                          const zf::Label h612 = it611.label;
                          const zf::S t613 = it611.target;
                          zf::S s616;
                          {
                            zf::Acc acc620(st);
                            for (zf::Arcs it617(st, t613); it617.next();) {
                              rt.tick();
                              const zf::Label h618 = it617.label;
                              const zf::S t619 = it617.target;
                              zf::S s622;
                              {
                                zf::Acc acc626(st);
                                for (zf::Arcs it623(st, t619); it623.next();) {
                                  rt.tick();
                                  const zf::Label h624 = it623.label;
                                  const zf::S t625 = it623.target;
                                  const zf::S s629 = st.unwrap(t625, K4);
                                  const zf::S s630 = r8(rt, K0, a1, p628, zf::mat(st, zf::sub(zf::base(L0), zf::base(s629))), t625, b1, b2, b3, b4);
                                  const zf::S r627 = s630;
                                  acc626.add(r627);
                                }
                                s622 = acc626.done();
                              }
                              const zf::S r621 = s622;
                              acc620.add(r621);
                            }
                            s616 = acc620.done();
                          }
                          const zf::S r615 = s616;
                          acc614.add(r615);
                        }
                        s610 = acc614.done();
                      }
                      const zf::S r609 = s610;
                      acc608.add(r609);
                    }
                    s604 = acc608.done();
                  }
                  const zf::S r603 = s604;
                  acc602.add(r603);
                }
                s598 = acc602.done();
              }
              const zf::S r597 = s598;
              acc596.add(r597);
            }
            s592 = acc596.done();
          }
          const zf::S r591 = s592;
          acc590.add(r591);
        }
        s586 = acc590.done();
      }
      const zf::S r585 = s586;
      acc584.add(r585);
    }
    s579 = acc584.done();
  }
  const zf::S s632 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s631;
  {
    zf::Acc acc636(st);
    for (zf::Arcs it633(st, s632); it633.next();) {
      rt.tick();
      const zf::Label h634 = it633.label;
      const zf::S t635 = it633.target;
      const zf::Path hp680 = zf::Path::one(h634);
      zf::S s638;
      {
        zf::Acc acc642(st);
        for (zf::Arcs it639(st, t635); it639.next();) {
          rt.tick();
          const zf::Label h640 = it639.label;
          const zf::S t641 = it639.target;
          const zf::Path hp681 = zf::Path::one(h640);
          const zf::Path p682 = zf::Path::cat(hp680, hp681);
          zf::S s644;
          {
            zf::Acc acc648(st);
            for (zf::Arcs it645(st, t641); it645.next();) {
              rt.tick();
              const zf::Label h646 = it645.label;
              const zf::S t647 = it645.target;
              const zf::Path hp683 = zf::Path::one(h646);
              const zf::Path p684 = zf::Path::cat(p682, hp683);
              zf::S s650;
              {
                zf::Acc acc654(st);
                for (zf::Arcs it651(st, t647); it651.next();) {
                  rt.tick();
                  const zf::Label h652 = it651.label;
                  const zf::S t653 = it651.target;
                  const zf::Path hp685 = zf::Path::one(h652);
                  const zf::Path p686 = zf::Path::cat(p684, hp685);
                  zf::S s656;
                  {
                    zf::Acc acc660(st);
                    for (zf::Arcs it657(st, t653); it657.next();) {
                      rt.tick();
                      const zf::Label h658 = it657.label;
                      const zf::S t659 = it657.target;
                      const zf::Path hp687 = zf::Path::one(h658);
                      const zf::Path p688 = zf::Path::cat(p686, hp687);
                      zf::S s662;
                      {
                        zf::Acc acc666(st);
                        for (zf::Arcs it663(st, t659); it663.next();) {
                          rt.tick();
                          const zf::Label h664 = it663.label;
                          const zf::S t665 = it663.target;
                          const zf::Path hp689 = zf::Path::one(h664);
                          const zf::Path p690 = zf::Path::cat(p688, hp689);
                          zf::S s668;
                          {
                            zf::Acc acc672(st);
                            for (zf::Arcs it669(st, t665); it669.next();) {
                              rt.tick();
                              const zf::Label h670 = it669.label;
                              const zf::S t671 = it669.target;
                              const zf::Path hp691 = zf::Path::one(h670);
                              const zf::Path p692 = zf::Path::cat(p690, hp691);
                              zf::S s674;
                              {
                                zf::Acc acc678(st);
                                for (zf::Arcs it675(st, t671); it675.next();) {
                                  rt.tick();
                                  const zf::Label h676 = it675.label;
                                  const zf::S t677 = it675.target;
                                  const zf::Path hp693 = zf::Path::one(h676);
                                  const zf::Path p694 = zf::Path::cat(p692, hp693);
                                  const zf::Path p695 = zf::Path::cat(a0, p694);
                                  const zf::S s696 = r6(rt, p695, a1, t677, b1, b2, b3, b4);
                                  const zf::S r679 = s696;
                                  acc678.add(r679);
                                }
                                s674 = acc678.done();
                              }
                              const zf::S r673 = s674;
                              acc672.add(r673);
                            }
                            s668 = acc672.done();
                          }
                          const zf::S r667 = s668;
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
    s631 = acc636.done();
  }
  return zf::mat(st, zf::uni(zf::base(s579), zf::base(s631)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s698 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s697;
  {
    zf::Acc acc702(st);
    for (zf::Arcs it699(st, s698); it699.next();) {
      rt.tick();
      const zf::Label h700 = it699.label;
      const zf::S t701 = it699.target;
      const zf::Path p746 = zf::Path::cat(a0, K2);
      zf::S s704;
      {
        zf::Acc acc708(st);
        for (zf::Arcs it705(st, t701); it705.next();) {
          rt.tick();
          const zf::Label h706 = it705.label;
          const zf::S t707 = it705.target;
          zf::S s710;
          {
            zf::Acc acc714(st);
            for (zf::Arcs it711(st, t707); it711.next();) {
              rt.tick();
              const zf::Label h712 = it711.label;
              const zf::S t713 = it711.target;
              zf::S s716;
              {
                zf::Acc acc720(st);
                for (zf::Arcs it717(st, t713); it717.next();) {
                  rt.tick();
                  const zf::Label h718 = it717.label;
                  const zf::S t719 = it717.target;
                  zf::S s722;
                  {
                    zf::Acc acc726(st);
                    for (zf::Arcs it723(st, t719); it723.next();) {
                      rt.tick();
                      const zf::Label h724 = it723.label;
                      const zf::S t725 = it723.target;
                      zf::S s728;
                      {
                        zf::Acc acc732(st);
                        for (zf::Arcs it729(st, t725); it729.next();) {
                          rt.tick();
                          const zf::Label h730 = it729.label;
                          const zf::S t731 = it729.target;
                          zf::S s734;
                          {
                            zf::Acc acc738(st);
                            for (zf::Arcs it735(st, t731); it735.next();) {
                              rt.tick();
                              const zf::Label h736 = it735.label;
                              const zf::S t737 = it735.target;
                              zf::S s740;
                              {
                                zf::Acc acc744(st);
                                for (zf::Arcs it741(st, t737); it741.next();) {
                                  rt.tick();
                                  const zf::Label h742 = it741.label;
                                  const zf::S t743 = it741.target;
                                  const zf::S s747 = r9(rt, K0, a1, p746, t743, b1, b2, b3, b4);
                                  const zf::S r745 = s747;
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
    s697 = acc702.done();
  }
  const zf::S s749 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s748;
  {
    zf::Acc acc753(st);
    for (zf::Arcs it750(st, s749); it750.next();) {
      rt.tick();
      const zf::Label h751 = it750.label;
      const zf::S t752 = it750.target;
      const zf::Path hp797 = zf::Path::one(h751);
      zf::S s755;
      {
        zf::Acc acc759(st);
        for (zf::Arcs it756(st, t752); it756.next();) {
          rt.tick();
          const zf::Label h757 = it756.label;
          const zf::S t758 = it756.target;
          const zf::Path hp798 = zf::Path::one(h757);
          const zf::Path p799 = zf::Path::cat(hp797, hp798);
          zf::S s761;
          {
            zf::Acc acc765(st);
            for (zf::Arcs it762(st, t758); it762.next();) {
              rt.tick();
              const zf::Label h763 = it762.label;
              const zf::S t764 = it762.target;
              const zf::Path hp800 = zf::Path::one(h763);
              const zf::Path p801 = zf::Path::cat(p799, hp800);
              zf::S s767;
              {
                zf::Acc acc771(st);
                for (zf::Arcs it768(st, t764); it768.next();) {
                  rt.tick();
                  const zf::Label h769 = it768.label;
                  const zf::S t770 = it768.target;
                  const zf::Path hp802 = zf::Path::one(h769);
                  const zf::Path p803 = zf::Path::cat(p801, hp802);
                  zf::S s773;
                  {
                    zf::Acc acc777(st);
                    for (zf::Arcs it774(st, t770); it774.next();) {
                      rt.tick();
                      const zf::Label h775 = it774.label;
                      const zf::S t776 = it774.target;
                      const zf::Path hp804 = zf::Path::one(h775);
                      const zf::Path p805 = zf::Path::cat(p803, hp804);
                      zf::S s779;
                      {
                        zf::Acc acc783(st);
                        for (zf::Arcs it780(st, t776); it780.next();) {
                          rt.tick();
                          const zf::Label h781 = it780.label;
                          const zf::S t782 = it780.target;
                          const zf::Path hp806 = zf::Path::one(h781);
                          const zf::Path p807 = zf::Path::cat(p805, hp806);
                          zf::S s785;
                          {
                            zf::Acc acc789(st);
                            for (zf::Arcs it786(st, t782); it786.next();) {
                              rt.tick();
                              const zf::Label h787 = it786.label;
                              const zf::S t788 = it786.target;
                              const zf::Path hp808 = zf::Path::one(h787);
                              const zf::Path p809 = zf::Path::cat(p807, hp808);
                              zf::S s791;
                              {
                                zf::Acc acc795(st);
                                for (zf::Arcs it792(st, t788); it792.next();) {
                                  rt.tick();
                                  const zf::Label h793 = it792.label;
                                  const zf::S t794 = it792.target;
                                  const zf::Path hp810 = zf::Path::one(h793);
                                  const zf::Path p811 = zf::Path::cat(p809, hp810);
                                  const zf::Path p812 = zf::Path::cat(a0, p811);
                                  const zf::S s813 = r7(rt, p812, a1, t794, b1, b2, b3, b4);
                                  const zf::S r796 = s813;
                                  acc795.add(r796);
                                }
                                s791 = acc795.done();
                              }
                              const zf::S r790 = s791;
                              acc789.add(r790);
                            }
                            s785 = acc789.done();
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
    s748 = acc753.done();
  }
  return zf::mat(st, zf::uni(zf::base(s697), zf::base(s748)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s814 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s815 = zf::kEmpty;
  if (zf::has_groups(st, s814)) {
    const zf::Path p816 = zf::Path::cat(a0, K2);
    const zf::S s817 = st.unwrap(L4, p816);
    const zf::S s818 = st.unwrap(L5, p816);
    const zf::S s819 = r4(rt, K0, K4, p816, b2, b3, b4, s817, s818);
    const zf::S s820 = zf::mat(st, zf::uni(zf::inter(zf::base(s819), zf::base(b5)), zf::base(b1)));
    const zf::Path p821 = zf::Path::cat(a1, a2);
    const zf::Path p822 = zf::Path::cat(p816, p821);
    s815 = zf::mat(st, zf::wrap(zf::base(s820), p822));
  }
  const zf::S s824 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s823;
  {
    zf::Acc acc828(st);
    for (zf::Arcs it825(st, s824); it825.next();) {
      rt.tick();
      const zf::Label h826 = it825.label;
      const zf::S t827 = it825.target;
      const zf::Path hp872 = zf::Path::one(h826);
      zf::S s830;
      {
        zf::Acc acc834(st);
        for (zf::Arcs it831(st, t827); it831.next();) {
          rt.tick();
          const zf::Label h832 = it831.label;
          const zf::S t833 = it831.target;
          const zf::Path hp873 = zf::Path::one(h832);
          const zf::Path p874 = zf::Path::cat(hp872, hp873);
          zf::S s836;
          {
            zf::Acc acc840(st);
            for (zf::Arcs it837(st, t833); it837.next();) {
              rt.tick();
              const zf::Label h838 = it837.label;
              const zf::S t839 = it837.target;
              const zf::Path hp875 = zf::Path::one(h838);
              const zf::Path p876 = zf::Path::cat(p874, hp875);
              zf::S s842;
              {
                zf::Acc acc846(st);
                for (zf::Arcs it843(st, t839); it843.next();) {
                  rt.tick();
                  const zf::Label h844 = it843.label;
                  const zf::S t845 = it843.target;
                  const zf::Path hp877 = zf::Path::one(h844);
                  const zf::Path p878 = zf::Path::cat(p876, hp877);
                  zf::S s848;
                  {
                    zf::Acc acc852(st);
                    for (zf::Arcs it849(st, t845); it849.next();) {
                      rt.tick();
                      const zf::Label h850 = it849.label;
                      const zf::S t851 = it849.target;
                      const zf::Path hp879 = zf::Path::one(h850);
                      const zf::Path p880 = zf::Path::cat(p878, hp879);
                      zf::S s854;
                      {
                        zf::Acc acc858(st);
                        for (zf::Arcs it855(st, t851); it855.next();) {
                          rt.tick();
                          const zf::Label h856 = it855.label;
                          const zf::S t857 = it855.target;
                          const zf::Path hp881 = zf::Path::one(h856);
                          const zf::Path p882 = zf::Path::cat(p880, hp881);
                          zf::S s860;
                          {
                            zf::Acc acc864(st);
                            for (zf::Arcs it861(st, t857); it861.next();) {
                              rt.tick();
                              const zf::Label h862 = it861.label;
                              const zf::S t863 = it861.target;
                              const zf::Path hp883 = zf::Path::one(h862);
                              const zf::Path p884 = zf::Path::cat(p882, hp883);
                              zf::S s866;
                              {
                                zf::Acc acc870(st);
                                for (zf::Arcs it867(st, t863); it867.next();) {
                                  rt.tick();
                                  const zf::Label h868 = it867.label;
                                  const zf::S t869 = it867.target;
                                  const zf::Path hp885 = zf::Path::one(h868);
                                  const zf::Path p886 = zf::Path::cat(p884, hp885);
                                  const zf::Path p887 = zf::Path::cat(a0, p886);
                                  const zf::S s888 = r8(rt, p887, a1, a2, t869, b1, b2, b3, b4, b5);
                                  const zf::S r871 = s888;
                                  acc870.add(r871);
                                }
                                s866 = acc870.done();
                              }
                              const zf::S r865 = s866;
                              acc864.add(r865);
                            }
                            s860 = acc864.done();
                          }
                          const zf::S r859 = s860;
                          acc858.add(r859);
                        }
                        s854 = acc858.done();
                      }
                      const zf::S r853 = s854;
                      acc852.add(r853);
                    }
                    s848 = acc852.done();
                  }
                  const zf::S r847 = s848;
                  acc846.add(r847);
                }
                s842 = acc846.done();
              }
              const zf::S r841 = s842;
              acc840.add(r841);
            }
            s836 = acc840.done();
          }
          const zf::S r835 = s836;
          acc834.add(r835);
        }
        s830 = acc834.done();
      }
      const zf::S r829 = s830;
      acc828.add(r829);
    }
    s823 = acc828.done();
  }
  return zf::mat(st, zf::uni(zf::base(s815), zf::base(s823)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s890 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s889;
  {
    zf::Acc acc894(st);
    for (zf::Arcs it891(st, s890); it891.next();) {
      rt.tick();
      const zf::Label h892 = it891.label;
      const zf::S t893 = it891.target;
      const zf::Path p938 = zf::Path::cat(a0, K2);
      zf::S s896;
      {
        zf::Acc acc900(st);
        for (zf::Arcs it897(st, t893); it897.next();) {
          rt.tick();
          const zf::Label h898 = it897.label;
          const zf::S t899 = it897.target;
          zf::S s902;
          {
            zf::Acc acc906(st);
            for (zf::Arcs it903(st, t899); it903.next();) {
              rt.tick();
              const zf::Label h904 = it903.label;
              const zf::S t905 = it903.target;
              zf::S s908;
              {
                zf::Acc acc912(st);
                for (zf::Arcs it909(st, t905); it909.next();) {
                  rt.tick();
                  const zf::Label h910 = it909.label;
                  const zf::S t911 = it909.target;
                  zf::S s914;
                  {
                    zf::Acc acc918(st);
                    for (zf::Arcs it915(st, t911); it915.next();) {
                      rt.tick();
                      const zf::Label h916 = it915.label;
                      const zf::S t917 = it915.target;
                      zf::S s920;
                      {
                        zf::Acc acc924(st);
                        for (zf::Arcs it921(st, t917); it921.next();) {
                          rt.tick();
                          const zf::Label h922 = it921.label;
                          const zf::S t923 = it921.target;
                          zf::S s926;
                          {
                            zf::Acc acc930(st);
                            for (zf::Arcs it927(st, t923); it927.next();) {
                              rt.tick();
                              const zf::Label h928 = it927.label;
                              const zf::S t929 = it927.target;
                              zf::S s932;
                              {
                                zf::Acc acc936(st);
                                for (zf::Arcs it933(st, t929); it933.next();) {
                                  rt.tick();
                                  const zf::Label h934 = it933.label;
                                  const zf::S t935 = it933.target;
                                  const zf::S s939 = st.unwrap(t935, K5);
                                  const zf::S s940 = r10(rt, K0, a1, a2, p938, zf::mat(st, zf::sub(zf::base(L0), zf::base(s939))), t935, b1, b2, b3, b4);
                                  const zf::S r937 = s940;
                                  acc936.add(r937);
                                }
                                s932 = acc936.done();
                              }
                              const zf::S r931 = s932;
                              acc930.add(r931);
                            }
                            s926 = acc930.done();
                          }
                          const zf::S r925 = s926;
                          acc924.add(r925);
                        }
                        s920 = acc924.done();
                      }
                      const zf::S r919 = s920;
                      acc918.add(r919);
                    }
                    s914 = acc918.done();
                  }
                  const zf::S r913 = s914;
                  acc912.add(r913);
                }
                s908 = acc912.done();
              }
              const zf::S r907 = s908;
              acc906.add(r907);
            }
            s902 = acc906.done();
          }
          const zf::S r901 = s902;
          acc900.add(r901);
        }
        s896 = acc900.done();
      }
      const zf::S r895 = s896;
      acc894.add(r895);
    }
    s889 = acc894.done();
  }
  const zf::S s942 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s941;
  {
    zf::Acc acc946(st);
    for (zf::Arcs it943(st, s942); it943.next();) {
      rt.tick();
      const zf::Label h944 = it943.label;
      const zf::S t945 = it943.target;
      const zf::Path hp990 = zf::Path::one(h944);
      zf::S s948;
      {
        zf::Acc acc952(st);
        for (zf::Arcs it949(st, t945); it949.next();) {
          rt.tick();
          const zf::Label h950 = it949.label;
          const zf::S t951 = it949.target;
          const zf::Path hp991 = zf::Path::one(h950);
          const zf::Path p992 = zf::Path::cat(hp990, hp991);
          zf::S s954;
          {
            zf::Acc acc958(st);
            for (zf::Arcs it955(st, t951); it955.next();) {
              rt.tick();
              const zf::Label h956 = it955.label;
              const zf::S t957 = it955.target;
              const zf::Path hp993 = zf::Path::one(h956);
              const zf::Path p994 = zf::Path::cat(p992, hp993);
              zf::S s960;
              {
                zf::Acc acc964(st);
                for (zf::Arcs it961(st, t957); it961.next();) {
                  rt.tick();
                  const zf::Label h962 = it961.label;
                  const zf::S t963 = it961.target;
                  const zf::Path hp995 = zf::Path::one(h962);
                  const zf::Path p996 = zf::Path::cat(p994, hp995);
                  zf::S s966;
                  {
                    zf::Acc acc970(st);
                    for (zf::Arcs it967(st, t963); it967.next();) {
                      rt.tick();
                      const zf::Label h968 = it967.label;
                      const zf::S t969 = it967.target;
                      const zf::Path hp997 = zf::Path::one(h968);
                      const zf::Path p998 = zf::Path::cat(p996, hp997);
                      zf::S s972;
                      {
                        zf::Acc acc976(st);
                        for (zf::Arcs it973(st, t969); it973.next();) {
                          rt.tick();
                          const zf::Label h974 = it973.label;
                          const zf::S t975 = it973.target;
                          const zf::Path hp999 = zf::Path::one(h974);
                          const zf::Path p1000 = zf::Path::cat(p998, hp999);
                          zf::S s978;
                          {
                            zf::Acc acc982(st);
                            for (zf::Arcs it979(st, t975); it979.next();) {
                              rt.tick();
                              const zf::Label h980 = it979.label;
                              const zf::S t981 = it979.target;
                              const zf::Path hp1001 = zf::Path::one(h980);
                              const zf::Path p1002 = zf::Path::cat(p1000, hp1001);
                              zf::S s984;
                              {
                                zf::Acc acc988(st);
                                for (zf::Arcs it985(st, t981); it985.next();) {
                                  rt.tick();
                                  const zf::Label h986 = it985.label;
                                  const zf::S t987 = it985.target;
                                  const zf::Path hp1003 = zf::Path::one(h986);
                                  const zf::Path p1004 = zf::Path::cat(p1002, hp1003);
                                  const zf::Path p1005 = zf::Path::cat(a0, p1004);
                                  const zf::S s1006 = r9(rt, p1005, a1, a2, t987, b1, b2, b3, b4);
                                  const zf::S r989 = s1006;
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
      const zf::S r947 = s948;
      acc946.add(r947);
    }
    s941 = acc946.done();
  }
  return zf::mat(st, zf::uni(zf::base(s889), zf::base(s941)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1007 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1008 = zf::kEmpty;
  if (zf::has_groups(st, s1007)) {
    const zf::Path p1009 = zf::Path::cat(a0, K2);
    const zf::S s1010 = st.unwrap(L4, p1009);
    const zf::S s1011 = st.unwrap(L5, p1009);
    const zf::S s1012 = r4(rt, K0, K5, p1009, b2, b3, b4, s1010, s1011);
    const zf::S s1013 = zf::mat(st, zf::uni(zf::inter(zf::base(s1012), zf::base(b5)), zf::base(b1)));
    const zf::Path p1014 = zf::Path::cat(a1, a2);
    const zf::Path p1015 = zf::Path::cat(p1014, a3);
    const zf::Path p1016 = zf::Path::cat(p1009, p1015);
    s1008 = zf::mat(st, zf::wrap(zf::base(s1013), p1016));
  }
  const zf::S s1018 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1017;
  {
    zf::Acc acc1022(st);
    for (zf::Arcs it1019(st, s1018); it1019.next();) {
      rt.tick();
      const zf::Label h1020 = it1019.label;
      const zf::S t1021 = it1019.target;
      const zf::Path hp1066 = zf::Path::one(h1020);
      zf::S s1024;
      {
        zf::Acc acc1028(st);
        for (zf::Arcs it1025(st, t1021); it1025.next();) {
          rt.tick();
          const zf::Label h1026 = it1025.label;
          const zf::S t1027 = it1025.target;
          const zf::Path hp1067 = zf::Path::one(h1026);
          const zf::Path p1068 = zf::Path::cat(hp1066, hp1067);
          zf::S s1030;
          {
            zf::Acc acc1034(st);
            for (zf::Arcs it1031(st, t1027); it1031.next();) {
              rt.tick();
              const zf::Label h1032 = it1031.label;
              const zf::S t1033 = it1031.target;
              const zf::Path hp1069 = zf::Path::one(h1032);
              const zf::Path p1070 = zf::Path::cat(p1068, hp1069);
              zf::S s1036;
              {
                zf::Acc acc1040(st);
                for (zf::Arcs it1037(st, t1033); it1037.next();) {
                  rt.tick();
                  const zf::Label h1038 = it1037.label;
                  const zf::S t1039 = it1037.target;
                  const zf::Path hp1071 = zf::Path::one(h1038);
                  const zf::Path p1072 = zf::Path::cat(p1070, hp1071);
                  zf::S s1042;
                  {
                    zf::Acc acc1046(st);
                    for (zf::Arcs it1043(st, t1039); it1043.next();) {
                      rt.tick();
                      const zf::Label h1044 = it1043.label;
                      const zf::S t1045 = it1043.target;
                      const zf::Path hp1073 = zf::Path::one(h1044);
                      const zf::Path p1074 = zf::Path::cat(p1072, hp1073);
                      zf::S s1048;
                      {
                        zf::Acc acc1052(st);
                        for (zf::Arcs it1049(st, t1045); it1049.next();) {
                          rt.tick();
                          const zf::Label h1050 = it1049.label;
                          const zf::S t1051 = it1049.target;
                          const zf::Path hp1075 = zf::Path::one(h1050);
                          const zf::Path p1076 = zf::Path::cat(p1074, hp1075);
                          zf::S s1054;
                          {
                            zf::Acc acc1058(st);
                            for (zf::Arcs it1055(st, t1051); it1055.next();) {
                              rt.tick();
                              const zf::Label h1056 = it1055.label;
                              const zf::S t1057 = it1055.target;
                              const zf::Path hp1077 = zf::Path::one(h1056);
                              const zf::Path p1078 = zf::Path::cat(p1076, hp1077);
                              zf::S s1060;
                              {
                                zf::Acc acc1064(st);
                                for (zf::Arcs it1061(st, t1057); it1061.next();) {
                                  rt.tick();
                                  const zf::Label h1062 = it1061.label;
                                  const zf::S t1063 = it1061.target;
                                  const zf::Path hp1079 = zf::Path::one(h1062);
                                  const zf::Path p1080 = zf::Path::cat(p1078, hp1079);
                                  const zf::Path p1081 = zf::Path::cat(a0, p1080);
                                  const zf::S s1082 = r10(rt, p1081, a1, a2, a3, t1063, b1, b2, b3, b4, b5);
                                  const zf::S r1065 = s1082;
                                  acc1064.add(r1065);
                                }
                                s1060 = acc1064.done();
                              }
                              const zf::S r1059 = s1060;
                              acc1058.add(r1059);
                            }
                            s1054 = acc1058.done();
                          }
                          const zf::S r1053 = s1054;
                          acc1052.add(r1053);
                        }
                        s1048 = acc1052.done();
                      }
                      const zf::S r1047 = s1048;
                      acc1046.add(r1047);
                    }
                    s1042 = acc1046.done();
                  }
                  const zf::S r1041 = s1042;
                  acc1040.add(r1041);
                }
                s1036 = acc1040.done();
              }
              const zf::S r1035 = s1036;
              acc1034.add(r1035);
            }
            s1030 = acc1034.done();
          }
          const zf::S r1029 = s1030;
          acc1028.add(r1029);
        }
        s1024 = acc1028.done();
      }
      const zf::S r1023 = s1024;
      acc1022.add(r1023);
    }
    s1017 = acc1022.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1008), zf::base(s1017)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 4);
  L1 = rt.st.lit(L1d, L1e, 1);
  L2 = rt.st.lit(L2d, L2e, 4);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 16);
  L5 = rt.st.lit(L5d, L5e, 10);
  L6 = rt.st.lit(L6d, L6e, 16);
  L7 = rt.st.lit(L7d, L7e, 4);
  L8 = rt.st.lit(L8d, L8e, 2);
  L9 = rt.st.lit(L9d, L9e, 4);
  L10 = rt.st.lit(L10d, L10e, 3);
  L11 = rt.st.lit(L11d, L11e, 4);
  L12 = rt.st.lit(L12d, L12e, 4);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, K0, L0);
  const zf::S s2 = r1(rt, K0, s1);
  const zf::S s3 = r2(rt, K0, s2);
  const zf::S s4 = r3(rt, K0, s3);
  return s4;
}
}

static const zf::Program programs[] = {
  {"2cec2d1c7d3756371443", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
