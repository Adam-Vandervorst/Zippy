// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 5d4f3716305efa463008
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K2{1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K3{1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K4{1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K5{1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Label L0d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L0e[] = {72};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L1e[] = {8};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L2e[] = {24};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L3e[] = {24};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L4e[] = {24};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L5e[] = {24};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L6e[] = {96, 192, 288, 384, 480, 576, 672, 768, 864, 960, 1056, 1152, 1248, 1344, 1440, 1536};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L7e[] = {48, 96, 144, 192};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L8e[] = {40};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L9e[] = {40};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L10e[] = {40};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L11e[] = {40};
static zf::S L11 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s7 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s6;
  {
    zf::Acc acc11(st);
    for (zf::Arcs it8(st, s7); it8.next();) {
      rt.tick();
      const zf::Label h9 = it8.label;
      const zf::S t10 = it8.target;
      const zf::Path p55 = zf::Path::cat(a0, K1);
      const zf::S s56 = zf::mat(st, zf::single(st, p55));
      const zf::S s57 = r1(rt, zf::mat(st, zf::inter(zf::base(s56), zf::base(L2))));
      const zf::S s58 = r1(rt, zf::mat(st, zf::inter(zf::base(s56), zf::base(L3))));
      const zf::S s59 = r1(rt, zf::mat(st, zf::inter(zf::base(s56), zf::base(L4))));
      const zf::S s60 = r1(rt, zf::mat(st, zf::inter(zf::base(s56), zf::base(L5))));
      const zf::S s61 = r2(rt, K0, L6);
      const zf::S s62 = st.unwrap(s61, p55);
      zf::S s13;
      {
        zf::Acc acc17(st);
        for (zf::Arcs it14(st, t10); it14.next();) {
          rt.tick();
          const zf::Label h15 = it14.label;
          const zf::S t16 = it14.target;
          zf::S s19;
          {
            zf::Acc acc23(st);
            for (zf::Arcs it20(st, t16); it20.next();) {
              rt.tick();
              const zf::Label h21 = it20.label;
              const zf::S t22 = it20.target;
              zf::S s25;
              {
                zf::Acc acc29(st);
                for (zf::Arcs it26(st, t22); it26.next();) {
                  rt.tick();
                  const zf::Label h27 = it26.label;
                  const zf::S t28 = it26.target;
                  zf::S s31;
                  {
                    zf::Acc acc35(st);
                    for (zf::Arcs it32(st, t28); it32.next();) {
                      rt.tick();
                      const zf::Label h33 = it32.label;
                      const zf::S t34 = it32.target;
                      zf::S s37;
                      {
                        zf::Acc acc41(st);
                        for (zf::Arcs it38(st, t34); it38.next();) {
                          rt.tick();
                          const zf::Label h39 = it38.label;
                          const zf::S t40 = it38.target;
                          zf::S s43;
                          {
                            zf::Acc acc47(st);
                            for (zf::Arcs it44(st, t40); it44.next();) {
                              rt.tick();
                              const zf::Label h45 = it44.label;
                              const zf::S t46 = it44.target;
                              zf::S s49;
                              {
                                zf::Acc acc53(st);
                                for (zf::Arcs it50(st, t46); it50.next();) {
                                  rt.tick();
                                  const zf::Label h51 = it50.label;
                                  const zf::S t52 = it50.target;
                                  const zf::S s63 = r3(rt, K0, p55, t52, s57, s58, s59, s60, s62, s61);
                                  const zf::S r54 = s63;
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
        s13 = acc17.done();
      }
      const zf::S r12 = s13;
      acc11.add(r12);
    }
    s6 = acc11.done();
  }
  const zf::S s65 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s64;
  {
    zf::Acc acc69(st);
    for (zf::Arcs it66(st, s65); it66.next();) {
      rt.tick();
      const zf::Label h67 = it66.label;
      const zf::S t68 = it66.target;
      const zf::Path hp113 = zf::Path::one(h67);
      zf::S s71;
      {
        zf::Acc acc75(st);
        for (zf::Arcs it72(st, t68); it72.next();) {
          rt.tick();
          const zf::Label h73 = it72.label;
          const zf::S t74 = it72.target;
          const zf::Path hp114 = zf::Path::one(h73);
          const zf::Path p115 = zf::Path::cat(hp113, hp114);
          zf::S s77;
          {
            zf::Acc acc81(st);
            for (zf::Arcs it78(st, t74); it78.next();) {
              rt.tick();
              const zf::Label h79 = it78.label;
              const zf::S t80 = it78.target;
              const zf::Path hp116 = zf::Path::one(h79);
              const zf::Path p117 = zf::Path::cat(p115, hp116);
              zf::S s83;
              {
                zf::Acc acc87(st);
                for (zf::Arcs it84(st, t80); it84.next();) {
                  rt.tick();
                  const zf::Label h85 = it84.label;
                  const zf::S t86 = it84.target;
                  const zf::Path hp118 = zf::Path::one(h85);
                  const zf::Path p119 = zf::Path::cat(p117, hp118);
                  zf::S s89;
                  {
                    zf::Acc acc93(st);
                    for (zf::Arcs it90(st, t86); it90.next();) {
                      rt.tick();
                      const zf::Label h91 = it90.label;
                      const zf::S t92 = it90.target;
                      const zf::Path hp120 = zf::Path::one(h91);
                      const zf::Path p121 = zf::Path::cat(p119, hp120);
                      zf::S s95;
                      {
                        zf::Acc acc99(st);
                        for (zf::Arcs it96(st, t92); it96.next();) {
                          rt.tick();
                          const zf::Label h97 = it96.label;
                          const zf::S t98 = it96.target;
                          const zf::Path hp122 = zf::Path::one(h97);
                          const zf::Path p123 = zf::Path::cat(p121, hp122);
                          zf::S s101;
                          {
                            zf::Acc acc105(st);
                            for (zf::Arcs it102(st, t98); it102.next();) {
                              rt.tick();
                              const zf::Label h103 = it102.label;
                              const zf::S t104 = it102.target;
                              const zf::Path hp124 = zf::Path::one(h103);
                              const zf::Path p125 = zf::Path::cat(p123, hp124);
                              zf::S s107;
                              {
                                zf::Acc acc111(st);
                                for (zf::Arcs it108(st, t104); it108.next();) {
                                  rt.tick();
                                  const zf::Label h109 = it108.label;
                                  const zf::S t110 = it108.target;
                                  const zf::Path hp126 = zf::Path::one(h109);
                                  const zf::Path p127 = zf::Path::cat(p125, hp126);
                                  const zf::Path p128 = zf::Path::cat(a0, p127);
                                  const zf::S s129 = r0(rt, p128, t110);
                                  const zf::S r112 = s129;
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
    s64 = acc69.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s64)));
}
static zf::S r1(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s131 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s130;
  {
    zf::Acc acc135(st);
    for (zf::Arcs it132(st, s131); it132.next();) {
      rt.tick();
      const zf::Label h133 = it132.label;
      const zf::S t134 = it132.target;
      zf::S s137;
      {
        zf::Acc acc141(st);
        for (zf::Arcs it138(st, t134); it138.next();) {
          rt.tick();
          const zf::Label h139 = it138.label;
          const zf::S t140 = it138.target;
          zf::S s143;
          {
            zf::Acc acc147(st);
            for (zf::Arcs it144(st, t140); it144.next();) {
              rt.tick();
              const zf::Label h145 = it144.label;
              const zf::S t146 = it144.target;
              zf::S s149;
              {
                zf::Acc acc153(st);
                for (zf::Arcs it150(st, t146); it150.next();) {
                  rt.tick();
                  const zf::Label h151 = it150.label;
                  const zf::S t152 = it150.target;
                  zf::S s155;
                  {
                    zf::Acc acc159(st);
                    for (zf::Arcs it156(st, t152); it156.next();) {
                      rt.tick();
                      const zf::Label h157 = it156.label;
                      const zf::S t158 = it156.target;
                      zf::S s161;
                      {
                        zf::Acc acc165(st);
                        for (zf::Arcs it162(st, t158); it162.next();) {
                          rt.tick();
                          const zf::Label h163 = it162.label;
                          const zf::S t164 = it162.target;
                          zf::S s167;
                          {
                            zf::Acc acc171(st);
                            for (zf::Arcs it168(st, t164); it168.next();) {
                              rt.tick();
                              const zf::Label h169 = it168.label;
                              const zf::S t170 = it168.target;
                              const zf::S s173 = zf::mat(st, zf::tails_union(st, zf::base(t170)));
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
  const zf::S s175 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s174;
  {
    zf::Acc acc179(st);
    for (zf::Arcs it176(st, s175); it176.next();) {
      rt.tick();
      const zf::Label h177 = it176.label;
      const zf::S t178 = it176.target;
      zf::S s181;
      {
        zf::Acc acc185(st);
        for (zf::Arcs it182(st, t178); it182.next();) {
          rt.tick();
          const zf::Label h183 = it182.label;
          const zf::S t184 = it182.target;
          zf::S s187;
          {
            zf::Acc acc191(st);
            for (zf::Arcs it188(st, t184); it188.next();) {
              rt.tick();
              const zf::Label h189 = it188.label;
              const zf::S t190 = it188.target;
              zf::S s193;
              {
                zf::Acc acc197(st);
                for (zf::Arcs it194(st, t190); it194.next();) {
                  rt.tick();
                  const zf::Label h195 = it194.label;
                  const zf::S t196 = it194.target;
                  zf::S s199;
                  {
                    zf::Acc acc203(st);
                    for (zf::Arcs it200(st, t196); it200.next();) {
                      rt.tick();
                      const zf::Label h201 = it200.label;
                      const zf::S t202 = it200.target;
                      zf::S s205;
                      {
                        zf::Acc acc209(st);
                        for (zf::Arcs it206(st, t202); it206.next();) {
                          rt.tick();
                          const zf::Label h207 = it206.label;
                          const zf::S t208 = it206.target;
                          zf::S s211;
                          {
                            zf::Acc acc215(st);
                            for (zf::Arcs it212(st, t208); it212.next();) {
                              rt.tick();
                              const zf::Label h213 = it212.label;
                              const zf::S t214 = it212.target;
                              zf::S s217;
                              {
                                zf::Acc acc221(st);
                                for (zf::Arcs it218(st, t214); it218.next();) {
                                  rt.tick();
                                  const zf::Label h219 = it218.label;
                                  const zf::S t220 = it218.target;
                                  const zf::S s223 = r1(rt, t220);
                                  const zf::S r222 = s223;
                                  acc221.add(r222);
                                }
                                s217 = acc221.done();
                              }
                              const zf::S r216 = s217;
                              acc215.add(r216);
                            }
                            s211 = acc215.done();
                          }
                          const zf::S r210 = s211;
                          acc209.add(r210);
                        }
                        s205 = acc209.done();
                      }
                      const zf::S r204 = s205;
                      acc203.add(r204);
                    }
                    s199 = acc203.done();
                  }
                  const zf::S r198 = s199;
                  acc197.add(r198);
                }
                s193 = acc197.done();
              }
              const zf::S r192 = s193;
              acc191.add(r192);
            }
            s187 = acc191.done();
          }
          const zf::S r186 = s187;
          acc185.add(r186);
        }
        s181 = acc185.done();
      }
      const zf::S r180 = s181;
      acc179.add(r180);
    }
    s174 = acc179.done();
  }
  return zf::mat(st, zf::uni(zf::base(s130), zf::base(s174)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s225 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s224;
  {
    zf::Acc acc229(st);
    for (zf::Arcs it226(st, s225); it226.next();) {
      rt.tick();
      const zf::Label h227 = it226.label;
      const zf::S t228 = it226.target;
      const zf::Path p273 = zf::Path::cat(a0, K1);
      zf::S s231;
      {
        zf::Acc acc235(st);
        for (zf::Arcs it232(st, t228); it232.next();) {
          rt.tick();
          const zf::Label h233 = it232.label;
          const zf::S t234 = it232.target;
          zf::S s237;
          {
            zf::Acc acc241(st);
            for (zf::Arcs it238(st, t234); it238.next();) {
              rt.tick();
              const zf::Label h239 = it238.label;
              const zf::S t240 = it238.target;
              zf::S s243;
              {
                zf::Acc acc247(st);
                for (zf::Arcs it244(st, t240); it244.next();) {
                  rt.tick();
                  const zf::Label h245 = it244.label;
                  const zf::S t246 = it244.target;
                  zf::S s249;
                  {
                    zf::Acc acc253(st);
                    for (zf::Arcs it250(st, t246); it250.next();) {
                      rt.tick();
                      const zf::Label h251 = it250.label;
                      const zf::S t252 = it250.target;
                      zf::S s255;
                      {
                        zf::Acc acc259(st);
                        for (zf::Arcs it256(st, t252); it256.next();) {
                          rt.tick();
                          const zf::Label h257 = it256.label;
                          const zf::S t258 = it256.target;
                          zf::S s261;
                          {
                            zf::Acc acc265(st);
                            for (zf::Arcs it262(st, t258); it262.next();) {
                              rt.tick();
                              const zf::Label h263 = it262.label;
                              const zf::S t264 = it262.target;
                              zf::S s267;
                              {
                                zf::Acc acc271(st);
                                for (zf::Arcs it268(st, t264); it268.next();) {
                                  rt.tick();
                                  const zf::Label h269 = it268.label;
                                  const zf::S t270 = it268.target;
                                  const zf::S s274 = r4(rt, K0, p273, t270);
                                  const zf::S r272 = s274;
                                  acc271.add(r272);
                                }
                                s267 = acc271.done();
                              }
                              const zf::S r266 = s267;
                              acc265.add(r266);
                            }
                            s261 = acc265.done();
                          }
                          const zf::S r260 = s261;
                          acc259.add(r260);
                        }
                        s255 = acc259.done();
                      }
                      const zf::S r254 = s255;
                      acc253.add(r254);
                    }
                    s249 = acc253.done();
                  }
                  const zf::S r248 = s249;
                  acc247.add(r248);
                }
                s243 = acc247.done();
              }
              const zf::S r242 = s243;
              acc241.add(r242);
            }
            s237 = acc241.done();
          }
          const zf::S r236 = s237;
          acc235.add(r236);
        }
        s231 = acc235.done();
      }
      const zf::S r230 = s231;
      acc229.add(r230);
    }
    s224 = acc229.done();
  }
  const zf::S s276 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s275;
  {
    zf::Acc acc280(st);
    for (zf::Arcs it277(st, s276); it277.next();) {
      rt.tick();
      const zf::Label h278 = it277.label;
      const zf::S t279 = it277.target;
      const zf::Path hp324 = zf::Path::one(h278);
      zf::S s282;
      {
        zf::Acc acc286(st);
        for (zf::Arcs it283(st, t279); it283.next();) {
          rt.tick();
          const zf::Label h284 = it283.label;
          const zf::S t285 = it283.target;
          const zf::Path hp325 = zf::Path::one(h284);
          const zf::Path p326 = zf::Path::cat(hp324, hp325);
          zf::S s288;
          {
            zf::Acc acc292(st);
            for (zf::Arcs it289(st, t285); it289.next();) {
              rt.tick();
              const zf::Label h290 = it289.label;
              const zf::S t291 = it289.target;
              const zf::Path hp327 = zf::Path::one(h290);
              const zf::Path p328 = zf::Path::cat(p326, hp327);
              zf::S s294;
              {
                zf::Acc acc298(st);
                for (zf::Arcs it295(st, t291); it295.next();) {
                  rt.tick();
                  const zf::Label h296 = it295.label;
                  const zf::S t297 = it295.target;
                  const zf::Path hp329 = zf::Path::one(h296);
                  const zf::Path p330 = zf::Path::cat(p328, hp329);
                  zf::S s300;
                  {
                    zf::Acc acc304(st);
                    for (zf::Arcs it301(st, t297); it301.next();) {
                      rt.tick();
                      const zf::Label h302 = it301.label;
                      const zf::S t303 = it301.target;
                      const zf::Path hp331 = zf::Path::one(h302);
                      const zf::Path p332 = zf::Path::cat(p330, hp331);
                      zf::S s306;
                      {
                        zf::Acc acc310(st);
                        for (zf::Arcs it307(st, t303); it307.next();) {
                          rt.tick();
                          const zf::Label h308 = it307.label;
                          const zf::S t309 = it307.target;
                          const zf::Path hp333 = zf::Path::one(h308);
                          const zf::Path p334 = zf::Path::cat(p332, hp333);
                          zf::S s312;
                          {
                            zf::Acc acc316(st);
                            for (zf::Arcs it313(st, t309); it313.next();) {
                              rt.tick();
                              const zf::Label h314 = it313.label;
                              const zf::S t315 = it313.target;
                              const zf::Path hp335 = zf::Path::one(h314);
                              const zf::Path p336 = zf::Path::cat(p334, hp335);
                              zf::S s318;
                              {
                                zf::Acc acc322(st);
                                for (zf::Arcs it319(st, t315); it319.next();) {
                                  rt.tick();
                                  const zf::Label h320 = it319.label;
                                  const zf::S t321 = it319.target;
                                  const zf::Path hp337 = zf::Path::one(h320);
                                  const zf::Path p338 = zf::Path::cat(p336, hp337);
                                  const zf::Path p339 = zf::Path::cat(a0, p338);
                                  const zf::S s340 = r2(rt, p339, t321);
                                  const zf::S r323 = s340;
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
    s275 = acc280.done();
  }
  return zf::mat(st, zf::uni(zf::base(s224), zf::base(s275)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s342 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s341;
  {
    zf::Acc acc346(st);
    for (zf::Arcs it343(st, s342); it343.next();) {
      rt.tick();
      const zf::Label h344 = it343.label;
      const zf::S t345 = it343.target;
      const zf::Path p390 = zf::Path::cat(a0, K1);
      zf::S s348;
      {
        zf::Acc acc352(st);
        for (zf::Arcs it349(st, t345); it349.next();) {
          rt.tick();
          const zf::Label h350 = it349.label;
          const zf::S t351 = it349.target;
          zf::S s354;
          {
            zf::Acc acc358(st);
            for (zf::Arcs it355(st, t351); it355.next();) {
              rt.tick();
              const zf::Label h356 = it355.label;
              const zf::S t357 = it355.target;
              zf::S s360;
              {
                zf::Acc acc364(st);
                for (zf::Arcs it361(st, t357); it361.next();) {
                  rt.tick();
                  const zf::Label h362 = it361.label;
                  const zf::S t363 = it361.target;
                  zf::S s366;
                  {
                    zf::Acc acc370(st);
                    for (zf::Arcs it367(st, t363); it367.next();) {
                      rt.tick();
                      const zf::Label h368 = it367.label;
                      const zf::S t369 = it367.target;
                      zf::S s372;
                      {
                        zf::Acc acc376(st);
                        for (zf::Arcs it373(st, t369); it373.next();) {
                          rt.tick();
                          const zf::Label h374 = it373.label;
                          const zf::S t375 = it373.target;
                          zf::S s378;
                          {
                            zf::Acc acc382(st);
                            for (zf::Arcs it379(st, t375); it379.next();) {
                              rt.tick();
                              const zf::Label h380 = it379.label;
                              const zf::S t381 = it379.target;
                              zf::S s384;
                              {
                                zf::Acc acc388(st);
                                for (zf::Arcs it385(st, t381); it385.next();) {
                                  rt.tick();
                                  const zf::Label h386 = it385.label;
                                  const zf::S t387 = it385.target;
                                  const zf::S s391 = r5(rt, K0, p390, a1, t387, b1, b2, b3, b4, b5, b6);
                                  const zf::S r389 = s391;
                                  acc388.add(r389);
                                }
                                s384 = acc388.done();
                              }
                              const zf::S r383 = s384;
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
    s341 = acc346.done();
  }
  const zf::S s393 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s392;
  {
    zf::Acc acc397(st);
    for (zf::Arcs it394(st, s393); it394.next();) {
      rt.tick();
      const zf::Label h395 = it394.label;
      const zf::S t396 = it394.target;
      const zf::Path hp441 = zf::Path::one(h395);
      zf::S s399;
      {
        zf::Acc acc403(st);
        for (zf::Arcs it400(st, t396); it400.next();) {
          rt.tick();
          const zf::Label h401 = it400.label;
          const zf::S t402 = it400.target;
          const zf::Path hp442 = zf::Path::one(h401);
          const zf::Path p443 = zf::Path::cat(hp441, hp442);
          zf::S s405;
          {
            zf::Acc acc409(st);
            for (zf::Arcs it406(st, t402); it406.next();) {
              rt.tick();
              const zf::Label h407 = it406.label;
              const zf::S t408 = it406.target;
              const zf::Path hp444 = zf::Path::one(h407);
              const zf::Path p445 = zf::Path::cat(p443, hp444);
              zf::S s411;
              {
                zf::Acc acc415(st);
                for (zf::Arcs it412(st, t408); it412.next();) {
                  rt.tick();
                  const zf::Label h413 = it412.label;
                  const zf::S t414 = it412.target;
                  const zf::Path hp446 = zf::Path::one(h413);
                  const zf::Path p447 = zf::Path::cat(p445, hp446);
                  zf::S s417;
                  {
                    zf::Acc acc421(st);
                    for (zf::Arcs it418(st, t414); it418.next();) {
                      rt.tick();
                      const zf::Label h419 = it418.label;
                      const zf::S t420 = it418.target;
                      const zf::Path hp448 = zf::Path::one(h419);
                      const zf::Path p449 = zf::Path::cat(p447, hp448);
                      zf::S s423;
                      {
                        zf::Acc acc427(st);
                        for (zf::Arcs it424(st, t420); it424.next();) {
                          rt.tick();
                          const zf::Label h425 = it424.label;
                          const zf::S t426 = it424.target;
                          const zf::Path hp450 = zf::Path::one(h425);
                          const zf::Path p451 = zf::Path::cat(p449, hp450);
                          zf::S s429;
                          {
                            zf::Acc acc433(st);
                            for (zf::Arcs it430(st, t426); it430.next();) {
                              rt.tick();
                              const zf::Label h431 = it430.label;
                              const zf::S t432 = it430.target;
                              const zf::Path hp452 = zf::Path::one(h431);
                              const zf::Path p453 = zf::Path::cat(p451, hp452);
                              zf::S s435;
                              {
                                zf::Acc acc439(st);
                                for (zf::Arcs it436(st, t432); it436.next();) {
                                  rt.tick();
                                  const zf::Label h437 = it436.label;
                                  const zf::S t438 = it436.target;
                                  const zf::Path hp454 = zf::Path::one(h437);
                                  const zf::Path p455 = zf::Path::cat(p453, hp454);
                                  const zf::Path p456 = zf::Path::cat(a0, p455);
                                  const zf::S s457 = r3(rt, p456, a1, t438, b1, b2, b3, b4, b5, b6);
                                  const zf::S r440 = s457;
                                  acc439.add(r440);
                                }
                                s435 = acc439.done();
                              }
                              const zf::S r434 = s435;
                              acc433.add(r434);
                            }
                            s429 = acc433.done();
                          }
                          const zf::S r428 = s429;
                          acc427.add(r428);
                        }
                        s423 = acc427.done();
                      }
                      const zf::S r422 = s423;
                      acc421.add(r422);
                    }
                    s417 = acc421.done();
                  }
                  const zf::S r416 = s417;
                  acc415.add(r416);
                }
                s411 = acc415.done();
              }
              const zf::S r410 = s411;
              acc409.add(r410);
            }
            s405 = acc409.done();
          }
          const zf::S r404 = s405;
          acc403.add(r404);
        }
        s399 = acc403.done();
      }
      const zf::S r398 = s399;
      acc397.add(r398);
    }
    s392 = acc397.done();
  }
  return zf::mat(st, zf::uni(zf::base(s341), zf::base(s392)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s459 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s458;
  {
    zf::Acc acc463(st);
    for (zf::Arcs it460(st, s459); it460.next();) {
      rt.tick();
      const zf::Label h461 = it460.label;
      const zf::S t462 = it460.target;
      const zf::Path p509 = zf::Path::cat(a0, K1);
      const zf::Path p510 = zf::Path::cat(a1, p509);
      zf::S s465;
      {
        zf::Acc acc469(st);
        for (zf::Arcs it466(st, t462); it466.next();) {
          rt.tick();
          const zf::Label h467 = it466.label;
          const zf::S t468 = it466.target;
          zf::S s471;
          {
            zf::Acc acc475(st);
            for (zf::Arcs it472(st, t468); it472.next();) {
              rt.tick();
              const zf::Label h473 = it472.label;
              const zf::S t474 = it472.target;
              zf::S s477;
              {
                zf::Acc acc481(st);
                for (zf::Arcs it478(st, t474); it478.next();) {
                  rt.tick();
                  const zf::Label h479 = it478.label;
                  const zf::S t480 = it478.target;
                  zf::S s483;
                  {
                    zf::Acc acc487(st);
                    for (zf::Arcs it484(st, t480); it484.next();) {
                      rt.tick();
                      const zf::Label h485 = it484.label;
                      const zf::S t486 = it484.target;
                      zf::S s489;
                      {
                        zf::Acc acc493(st);
                        for (zf::Arcs it490(st, t486); it490.next();) {
                          rt.tick();
                          const zf::Label h491 = it490.label;
                          const zf::S t492 = it490.target;
                          zf::S s495;
                          {
                            zf::Acc acc499(st);
                            for (zf::Arcs it496(st, t492); it496.next();) {
                              rt.tick();
                              const zf::Label h497 = it496.label;
                              const zf::S t498 = it496.target;
                              zf::S s501;
                              {
                                zf::Acc acc505(st);
                                for (zf::Arcs it502(st, t498); it502.next();) {
                                  rt.tick();
                                  const zf::Label h503 = it502.label;
                                  const zf::S t504 = it502.target;
                                  const zf::S s507 = r6(rt, K0, t504);
                                  const zf::S s508 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L7), zf::base(s507)), zf::base(t504)));
                                  const zf::S r506 = zf::mat(st, zf::wrap(zf::base(s508), p510));
                                  acc505.add(r506);
                                }
                                s501 = acc505.done();
                              }
                              const zf::S r500 = s501;
                              acc499.add(r500);
                            }
                            s495 = acc499.done();
                          }
                          const zf::S r494 = s495;
                          acc493.add(r494);
                        }
                        s489 = acc493.done();
                      }
                      const zf::S r488 = s489;
                      acc487.add(r488);
                    }
                    s483 = acc487.done();
                  }
                  const zf::S r482 = s483;
                  acc481.add(r482);
                }
                s477 = acc481.done();
              }
              const zf::S r476 = s477;
              acc475.add(r476);
            }
            s471 = acc475.done();
          }
          const zf::S r470 = s471;
          acc469.add(r470);
        }
        s465 = acc469.done();
      }
      const zf::S r464 = s465;
      acc463.add(r464);
    }
    s458 = acc463.done();
  }
  const zf::S s512 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s511;
  {
    zf::Acc acc516(st);
    for (zf::Arcs it513(st, s512); it513.next();) {
      rt.tick();
      const zf::Label h514 = it513.label;
      const zf::S t515 = it513.target;
      const zf::Path hp560 = zf::Path::one(h514);
      zf::S s518;
      {
        zf::Acc acc522(st);
        for (zf::Arcs it519(st, t515); it519.next();) {
          rt.tick();
          const zf::Label h520 = it519.label;
          const zf::S t521 = it519.target;
          const zf::Path hp561 = zf::Path::one(h520);
          const zf::Path p562 = zf::Path::cat(hp560, hp561);
          zf::S s524;
          {
            zf::Acc acc528(st);
            for (zf::Arcs it525(st, t521); it525.next();) {
              rt.tick();
              const zf::Label h526 = it525.label;
              const zf::S t527 = it525.target;
              const zf::Path hp563 = zf::Path::one(h526);
              const zf::Path p564 = zf::Path::cat(p562, hp563);
              zf::S s530;
              {
                zf::Acc acc534(st);
                for (zf::Arcs it531(st, t527); it531.next();) {
                  rt.tick();
                  const zf::Label h532 = it531.label;
                  const zf::S t533 = it531.target;
                  const zf::Path hp565 = zf::Path::one(h532);
                  const zf::Path p566 = zf::Path::cat(p564, hp565);
                  zf::S s536;
                  {
                    zf::Acc acc540(st);
                    for (zf::Arcs it537(st, t533); it537.next();) {
                      rt.tick();
                      const zf::Label h538 = it537.label;
                      const zf::S t539 = it537.target;
                      const zf::Path hp567 = zf::Path::one(h538);
                      const zf::Path p568 = zf::Path::cat(p566, hp567);
                      zf::S s542;
                      {
                        zf::Acc acc546(st);
                        for (zf::Arcs it543(st, t539); it543.next();) {
                          rt.tick();
                          const zf::Label h544 = it543.label;
                          const zf::S t545 = it543.target;
                          const zf::Path hp569 = zf::Path::one(h544);
                          const zf::Path p570 = zf::Path::cat(p568, hp569);
                          zf::S s548;
                          {
                            zf::Acc acc552(st);
                            for (zf::Arcs it549(st, t545); it549.next();) {
                              rt.tick();
                              const zf::Label h550 = it549.label;
                              const zf::S t551 = it549.target;
                              const zf::Path hp571 = zf::Path::one(h550);
                              const zf::Path p572 = zf::Path::cat(p570, hp571);
                              zf::S s554;
                              {
                                zf::Acc acc558(st);
                                for (zf::Arcs it555(st, t551); it555.next();) {
                                  rt.tick();
                                  const zf::Label h556 = it555.label;
                                  const zf::S t557 = it555.target;
                                  const zf::Path hp573 = zf::Path::one(h556);
                                  const zf::Path p574 = zf::Path::cat(p572, hp573);
                                  const zf::Path p575 = zf::Path::cat(a0, p574);
                                  const zf::S s576 = r4(rt, p575, a1, t557);
                                  const zf::S r559 = s576;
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
    s511 = acc516.done();
  }
  return zf::mat(st, zf::uni(zf::base(s458), zf::base(s511)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s578 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s577;
  {
    zf::Acc acc582(st);
    for (zf::Arcs it579(st, s578); it579.next();) {
      rt.tick();
      const zf::Label h580 = it579.label;
      const zf::S t581 = it579.target;
      const zf::Path p626 = zf::Path::cat(a0, K1);
      zf::S s584;
      {
        zf::Acc acc588(st);
        for (zf::Arcs it585(st, t581); it585.next();) {
          rt.tick();
          const zf::Label h586 = it585.label;
          const zf::S t587 = it585.target;
          zf::S s590;
          {
            zf::Acc acc594(st);
            for (zf::Arcs it591(st, t587); it591.next();) {
              rt.tick();
              const zf::Label h592 = it591.label;
              const zf::S t593 = it591.target;
              zf::S s596;
              {
                zf::Acc acc600(st);
                for (zf::Arcs it597(st, t593); it597.next();) {
                  rt.tick();
                  const zf::Label h598 = it597.label;
                  const zf::S t599 = it597.target;
                  zf::S s602;
                  {
                    zf::Acc acc606(st);
                    for (zf::Arcs it603(st, t599); it603.next();) {
                      rt.tick();
                      const zf::Label h604 = it603.label;
                      const zf::S t605 = it603.target;
                      zf::S s608;
                      {
                        zf::Acc acc612(st);
                        for (zf::Arcs it609(st, t605); it609.next();) {
                          rt.tick();
                          const zf::Label h610 = it609.label;
                          const zf::S t611 = it609.target;
                          zf::S s614;
                          {
                            zf::Acc acc618(st);
                            for (zf::Arcs it615(st, t611); it615.next();) {
                              rt.tick();
                              const zf::Label h616 = it615.label;
                              const zf::S t617 = it615.target;
                              zf::S s620;
                              {
                                zf::Acc acc624(st);
                                for (zf::Arcs it621(st, t617); it621.next();) {
                                  rt.tick();
                                  const zf::Label h622 = it621.label;
                                  const zf::S t623 = it621.target;
                                  const zf::S s627 = r7(rt, K0, a1, p626, a2, t623, b1, b2, b3, b4, b5, b6);
                                  const zf::S r625 = s627;
                                  acc624.add(r625);
                                }
                                s620 = acc624.done();
                              }
                              const zf::S r619 = s620;
                              acc618.add(r619);
                            }
                            s614 = acc618.done();
                          }
                          const zf::S r613 = s614;
                          acc612.add(r613);
                        }
                        s608 = acc612.done();
                      }
                      const zf::S r607 = s608;
                      acc606.add(r607);
                    }
                    s602 = acc606.done();
                  }
                  const zf::S r601 = s602;
                  acc600.add(r601);
                }
                s596 = acc600.done();
              }
              const zf::S r595 = s596;
              acc594.add(r595);
            }
            s590 = acc594.done();
          }
          const zf::S r589 = s590;
          acc588.add(r589);
        }
        s584 = acc588.done();
      }
      const zf::S r583 = s584;
      acc582.add(r583);
    }
    s577 = acc582.done();
  }
  const zf::S s629 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s628;
  {
    zf::Acc acc633(st);
    for (zf::Arcs it630(st, s629); it630.next();) {
      rt.tick();
      const zf::Label h631 = it630.label;
      const zf::S t632 = it630.target;
      const zf::Path hp677 = zf::Path::one(h631);
      zf::S s635;
      {
        zf::Acc acc639(st);
        for (zf::Arcs it636(st, t632); it636.next();) {
          rt.tick();
          const zf::Label h637 = it636.label;
          const zf::S t638 = it636.target;
          const zf::Path hp678 = zf::Path::one(h637);
          const zf::Path p679 = zf::Path::cat(hp677, hp678);
          zf::S s641;
          {
            zf::Acc acc645(st);
            for (zf::Arcs it642(st, t638); it642.next();) {
              rt.tick();
              const zf::Label h643 = it642.label;
              const zf::S t644 = it642.target;
              const zf::Path hp680 = zf::Path::one(h643);
              const zf::Path p681 = zf::Path::cat(p679, hp680);
              zf::S s647;
              {
                zf::Acc acc651(st);
                for (zf::Arcs it648(st, t644); it648.next();) {
                  rt.tick();
                  const zf::Label h649 = it648.label;
                  const zf::S t650 = it648.target;
                  const zf::Path hp682 = zf::Path::one(h649);
                  const zf::Path p683 = zf::Path::cat(p681, hp682);
                  zf::S s653;
                  {
                    zf::Acc acc657(st);
                    for (zf::Arcs it654(st, t650); it654.next();) {
                      rt.tick();
                      const zf::Label h655 = it654.label;
                      const zf::S t656 = it654.target;
                      const zf::Path hp684 = zf::Path::one(h655);
                      const zf::Path p685 = zf::Path::cat(p683, hp684);
                      zf::S s659;
                      {
                        zf::Acc acc663(st);
                        for (zf::Arcs it660(st, t656); it660.next();) {
                          rt.tick();
                          const zf::Label h661 = it660.label;
                          const zf::S t662 = it660.target;
                          const zf::Path hp686 = zf::Path::one(h661);
                          const zf::Path p687 = zf::Path::cat(p685, hp686);
                          zf::S s665;
                          {
                            zf::Acc acc669(st);
                            for (zf::Arcs it666(st, t662); it666.next();) {
                              rt.tick();
                              const zf::Label h667 = it666.label;
                              const zf::S t668 = it666.target;
                              const zf::Path hp688 = zf::Path::one(h667);
                              const zf::Path p689 = zf::Path::cat(p687, hp688);
                              zf::S s671;
                              {
                                zf::Acc acc675(st);
                                for (zf::Arcs it672(st, t668); it672.next();) {
                                  rt.tick();
                                  const zf::Label h673 = it672.label;
                                  const zf::S t674 = it672.target;
                                  const zf::Path hp690 = zf::Path::one(h673);
                                  const zf::Path p691 = zf::Path::cat(p689, hp690);
                                  const zf::Path p692 = zf::Path::cat(a0, p691);
                                  const zf::S s693 = r5(rt, p692, a1, a2, t674, b1, b2, b3, b4, b5, b6);
                                  const zf::S r676 = s693;
                                  acc675.add(r676);
                                }
                                s671 = acc675.done();
                              }
                              const zf::S r670 = s671;
                              acc669.add(r670);
                            }
                            s665 = acc669.done();
                          }
                          const zf::S r664 = s665;
                          acc663.add(r664);
                        }
                        s659 = acc663.done();
                      }
                      const zf::S r658 = s659;
                      acc657.add(r658);
                    }
                    s653 = acc657.done();
                  }
                  const zf::S r652 = s653;
                  acc651.add(r652);
                }
                s647 = acc651.done();
              }
              const zf::S r646 = s647;
              acc645.add(r646);
            }
            s641 = acc645.done();
          }
          const zf::S r640 = s641;
          acc639.add(r640);
        }
        s635 = acc639.done();
      }
      const zf::S r634 = s635;
      acc633.add(r634);
    }
    s628 = acc633.done();
  }
  return zf::mat(st, zf::uni(zf::base(s577), zf::base(s628)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s694 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s695 = zf::kEmpty;
  if (zf::has_groups(st, s694)) {
    const zf::Path p696 = zf::Path::cat(a0, K1);
    s695 = zf::mat(st, zf::single(st, p696));
  }
  const zf::S s698 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s697;
  {
    zf::Acc acc702(st);
    for (zf::Arcs it699(st, s698); it699.next();) {
      rt.tick();
      const zf::Label h700 = it699.label;
      const zf::S t701 = it699.target;
      const zf::Path hp746 = zf::Path::one(h700);
      zf::S s704;
      {
        zf::Acc acc708(st);
        for (zf::Arcs it705(st, t701); it705.next();) {
          rt.tick();
          const zf::Label h706 = it705.label;
          const zf::S t707 = it705.target;
          const zf::Path hp747 = zf::Path::one(h706);
          const zf::Path p748 = zf::Path::cat(hp746, hp747);
          zf::S s710;
          {
            zf::Acc acc714(st);
            for (zf::Arcs it711(st, t707); it711.next();) {
              rt.tick();
              const zf::Label h712 = it711.label;
              const zf::S t713 = it711.target;
              const zf::Path hp749 = zf::Path::one(h712);
              const zf::Path p750 = zf::Path::cat(p748, hp749);
              zf::S s716;
              {
                zf::Acc acc720(st);
                for (zf::Arcs it717(st, t713); it717.next();) {
                  rt.tick();
                  const zf::Label h718 = it717.label;
                  const zf::S t719 = it717.target;
                  const zf::Path hp751 = zf::Path::one(h718);
                  const zf::Path p752 = zf::Path::cat(p750, hp751);
                  zf::S s722;
                  {
                    zf::Acc acc726(st);
                    for (zf::Arcs it723(st, t719); it723.next();) {
                      rt.tick();
                      const zf::Label h724 = it723.label;
                      const zf::S t725 = it723.target;
                      const zf::Path hp753 = zf::Path::one(h724);
                      const zf::Path p754 = zf::Path::cat(p752, hp753);
                      zf::S s728;
                      {
                        zf::Acc acc732(st);
                        for (zf::Arcs it729(st, t725); it729.next();) {
                          rt.tick();
                          const zf::Label h730 = it729.label;
                          const zf::S t731 = it729.target;
                          const zf::Path hp755 = zf::Path::one(h730);
                          const zf::Path p756 = zf::Path::cat(p754, hp755);
                          zf::S s734;
                          {
                            zf::Acc acc738(st);
                            for (zf::Arcs it735(st, t731); it735.next();) {
                              rt.tick();
                              const zf::Label h736 = it735.label;
                              const zf::S t737 = it735.target;
                              const zf::Path hp757 = zf::Path::one(h736);
                              const zf::Path p758 = zf::Path::cat(p756, hp757);
                              zf::S s740;
                              {
                                zf::Acc acc744(st);
                                for (zf::Arcs it741(st, t737); it741.next();) {
                                  rt.tick();
                                  const zf::Label h742 = it741.label;
                                  const zf::S t743 = it741.target;
                                  const zf::Path hp759 = zf::Path::one(h742);
                                  const zf::Path p760 = zf::Path::cat(p758, hp759);
                                  const zf::Path p761 = zf::Path::cat(a0, p760);
                                  const zf::S s762 = r6(rt, p761, t743);
                                  const zf::S r745 = s762;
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
  return zf::mat(st, zf::uni(zf::base(s695), zf::base(s697)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s763 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s764 = zf::kEmpty;
  if (zf::has_groups(st, s763)) {
    const zf::Path p765 = zf::Path::cat(a1, a2);
    const zf::Path p766 = zf::Path::cat(a0, K1);
    const zf::Path p767 = zf::Path::cat(p765, p766);
    const zf::S s768 = zf::mat(st, zf::single(st, p767));
    const zf::S s769 = r8(rt, K0, s768);
    const zf::S s770 = r9(rt, K0, s768);
    const zf::S s771 = r10(rt, K0, s768);
    const zf::S s772 = r11(rt, K0, s768);
    const zf::S s773 = r12(rt, K0, a3, zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(b1), s769)), zf::mat(st, zf::cat(zf::base(b2), s770)), zf::mat(st, zf::cat(zf::base(b3), s771)), zf::mat(st, zf::cat(zf::base(b4), s772))})), b5);
    const zf::S s774 = r13(rt, K0, a3, s773, b6);
    s764 = s774;
  }
  const zf::S s776 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s775;
  {
    zf::Acc acc780(st);
    for (zf::Arcs it777(st, s776); it777.next();) {
      rt.tick();
      const zf::Label h778 = it777.label;
      const zf::S t779 = it777.target;
      const zf::Path hp824 = zf::Path::one(h778);
      zf::S s782;
      {
        zf::Acc acc786(st);
        for (zf::Arcs it783(st, t779); it783.next();) {
          rt.tick();
          const zf::Label h784 = it783.label;
          const zf::S t785 = it783.target;
          const zf::Path hp825 = zf::Path::one(h784);
          const zf::Path p826 = zf::Path::cat(hp824, hp825);
          zf::S s788;
          {
            zf::Acc acc792(st);
            for (zf::Arcs it789(st, t785); it789.next();) {
              rt.tick();
              const zf::Label h790 = it789.label;
              const zf::S t791 = it789.target;
              const zf::Path hp827 = zf::Path::one(h790);
              const zf::Path p828 = zf::Path::cat(p826, hp827);
              zf::S s794;
              {
                zf::Acc acc798(st);
                for (zf::Arcs it795(st, t791); it795.next();) {
                  rt.tick();
                  const zf::Label h796 = it795.label;
                  const zf::S t797 = it795.target;
                  const zf::Path hp829 = zf::Path::one(h796);
                  const zf::Path p830 = zf::Path::cat(p828, hp829);
                  zf::S s800;
                  {
                    zf::Acc acc804(st);
                    for (zf::Arcs it801(st, t797); it801.next();) {
                      rt.tick();
                      const zf::Label h802 = it801.label;
                      const zf::S t803 = it801.target;
                      const zf::Path hp831 = zf::Path::one(h802);
                      const zf::Path p832 = zf::Path::cat(p830, hp831);
                      zf::S s806;
                      {
                        zf::Acc acc810(st);
                        for (zf::Arcs it807(st, t803); it807.next();) {
                          rt.tick();
                          const zf::Label h808 = it807.label;
                          const zf::S t809 = it807.target;
                          const zf::Path hp833 = zf::Path::one(h808);
                          const zf::Path p834 = zf::Path::cat(p832, hp833);
                          zf::S s812;
                          {
                            zf::Acc acc816(st);
                            for (zf::Arcs it813(st, t809); it813.next();) {
                              rt.tick();
                              const zf::Label h814 = it813.label;
                              const zf::S t815 = it813.target;
                              const zf::Path hp835 = zf::Path::one(h814);
                              const zf::Path p836 = zf::Path::cat(p834, hp835);
                              zf::S s818;
                              {
                                zf::Acc acc822(st);
                                for (zf::Arcs it819(st, t815); it819.next();) {
                                  rt.tick();
                                  const zf::Label h820 = it819.label;
                                  const zf::S t821 = it819.target;
                                  const zf::Path hp837 = zf::Path::one(h820);
                                  const zf::Path p838 = zf::Path::cat(p836, hp837);
                                  const zf::Path p839 = zf::Path::cat(a0, p838);
                                  const zf::S s840 = r7(rt, p839, a1, a2, a3, t821, b1, b2, b3, b4, b5, b6);
                                  const zf::S r823 = s840;
                                  acc822.add(r823);
                                }
                                s818 = acc822.done();
                              }
                              const zf::S r817 = s818;
                              acc816.add(r817);
                            }
                            s812 = acc816.done();
                          }
                          const zf::S r811 = s812;
                          acc810.add(r811);
                        }
                        s806 = acc810.done();
                      }
                      const zf::S r805 = s806;
                      acc804.add(r805);
                    }
                    s800 = acc804.done();
                  }
                  const zf::S r799 = s800;
                  acc798.add(r799);
                }
                s794 = acc798.done();
              }
              const zf::S r793 = s794;
              acc792.add(r793);
            }
            s788 = acc792.done();
          }
          const zf::S r787 = s788;
          acc786.add(r787);
        }
        s782 = acc786.done();
      }
      const zf::S r781 = s782;
      acc780.add(r781);
    }
    s775 = acc780.done();
  }
  return zf::mat(st, zf::uni(zf::base(s764), zf::base(s775)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s842 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s841;
  {
    zf::Acc acc846(st);
    for (zf::Arcs it843(st, s842); it843.next();) {
      rt.tick();
      const zf::Label h844 = it843.label;
      const zf::S t845 = it843.target;
      const zf::Path p890 = zf::Path::cat(a0, K1);
      const zf::Path p891 = zf::Path::cat(K2, p890);
      const zf::S s892 = zf::mat(st, zf::uni(zf::base(L8), zf::single(st, p891)));
      zf::S s848;
      {
        zf::Acc acc852(st);
        for (zf::Arcs it849(st, t845); it849.next();) {
          rt.tick();
          const zf::Label h850 = it849.label;
          const zf::S t851 = it849.target;
          zf::S s854;
          {
            zf::Acc acc858(st);
            for (zf::Arcs it855(st, t851); it855.next();) {
              rt.tick();
              const zf::Label h856 = it855.label;
              const zf::S t857 = it855.target;
              zf::S s860;
              {
                zf::Acc acc864(st);
                for (zf::Arcs it861(st, t857); it861.next();) {
                  rt.tick();
                  const zf::Label h862 = it861.label;
                  const zf::S t863 = it861.target;
                  zf::S s866;
                  {
                    zf::Acc acc870(st);
                    for (zf::Arcs it867(st, t863); it867.next();) {
                      rt.tick();
                      const zf::Label h868 = it867.label;
                      const zf::S t869 = it867.target;
                      zf::S s872;
                      {
                        zf::Acc acc876(st);
                        for (zf::Arcs it873(st, t869); it873.next();) {
                          rt.tick();
                          const zf::Label h874 = it873.label;
                          const zf::S t875 = it873.target;
                          zf::S s878;
                          {
                            zf::Acc acc882(st);
                            for (zf::Arcs it879(st, t875); it879.next();) {
                              rt.tick();
                              const zf::Label h880 = it879.label;
                              const zf::S t881 = it879.target;
                              zf::S s884;
                              {
                                zf::Acc acc888(st);
                                for (zf::Arcs it885(st, t881); it885.next();) {
                                  rt.tick();
                                  const zf::Label h886 = it885.label;
                                  const zf::S t887 = it885.target;
                                  const zf::S s893 = r14(rt, K0, p890, t887, s892);
                                  const zf::S r889 = s893;
                                  acc888.add(r889);
                                }
                                s884 = acc888.done();
                              }
                              const zf::S r883 = s884;
                              acc882.add(r883);
                            }
                            s878 = acc882.done();
                          }
                          const zf::S r877 = s878;
                          acc876.add(r877);
                        }
                        s872 = acc876.done();
                      }
                      const zf::S r871 = s872;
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
    s841 = acc846.done();
  }
  const zf::S s895 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s894;
  {
    zf::Acc acc899(st);
    for (zf::Arcs it896(st, s895); it896.next();) {
      rt.tick();
      const zf::Label h897 = it896.label;
      const zf::S t898 = it896.target;
      const zf::Path hp943 = zf::Path::one(h897);
      zf::S s901;
      {
        zf::Acc acc905(st);
        for (zf::Arcs it902(st, t898); it902.next();) {
          rt.tick();
          const zf::Label h903 = it902.label;
          const zf::S t904 = it902.target;
          const zf::Path hp944 = zf::Path::one(h903);
          const zf::Path p945 = zf::Path::cat(hp943, hp944);
          zf::S s907;
          {
            zf::Acc acc911(st);
            for (zf::Arcs it908(st, t904); it908.next();) {
              rt.tick();
              const zf::Label h909 = it908.label;
              const zf::S t910 = it908.target;
              const zf::Path hp946 = zf::Path::one(h909);
              const zf::Path p947 = zf::Path::cat(p945, hp946);
              zf::S s913;
              {
                zf::Acc acc917(st);
                for (zf::Arcs it914(st, t910); it914.next();) {
                  rt.tick();
                  const zf::Label h915 = it914.label;
                  const zf::S t916 = it914.target;
                  const zf::Path hp948 = zf::Path::one(h915);
                  const zf::Path p949 = zf::Path::cat(p947, hp948);
                  zf::S s919;
                  {
                    zf::Acc acc923(st);
                    for (zf::Arcs it920(st, t916); it920.next();) {
                      rt.tick();
                      const zf::Label h921 = it920.label;
                      const zf::S t922 = it920.target;
                      const zf::Path hp950 = zf::Path::one(h921);
                      const zf::Path p951 = zf::Path::cat(p949, hp950);
                      zf::S s925;
                      {
                        zf::Acc acc929(st);
                        for (zf::Arcs it926(st, t922); it926.next();) {
                          rt.tick();
                          const zf::Label h927 = it926.label;
                          const zf::S t928 = it926.target;
                          const zf::Path hp952 = zf::Path::one(h927);
                          const zf::Path p953 = zf::Path::cat(p951, hp952);
                          zf::S s931;
                          {
                            zf::Acc acc935(st);
                            for (zf::Arcs it932(st, t928); it932.next();) {
                              rt.tick();
                              const zf::Label h933 = it932.label;
                              const zf::S t934 = it932.target;
                              const zf::Path hp954 = zf::Path::one(h933);
                              const zf::Path p955 = zf::Path::cat(p953, hp954);
                              zf::S s937;
                              {
                                zf::Acc acc941(st);
                                for (zf::Arcs it938(st, t934); it938.next();) {
                                  rt.tick();
                                  const zf::Label h939 = it938.label;
                                  const zf::S t940 = it938.target;
                                  const zf::Path hp956 = zf::Path::one(h939);
                                  const zf::Path p957 = zf::Path::cat(p955, hp956);
                                  const zf::Path p958 = zf::Path::cat(a0, p957);
                                  const zf::S s959 = r8(rt, p958, t940);
                                  const zf::S r942 = s959;
                                  acc941.add(r942);
                                }
                                s937 = acc941.done();
                              }
                              const zf::S r936 = s937;
                              acc935.add(r936);
                            }
                            s931 = acc935.done();
                          }
                          const zf::S r930 = s931;
                          acc929.add(r930);
                        }
                        s925 = acc929.done();
                      }
                      const zf::S r924 = s925;
                      acc923.add(r924);
                    }
                    s919 = acc923.done();
                  }
                  const zf::S r918 = s919;
                  acc917.add(r918);
                }
                s913 = acc917.done();
              }
              const zf::S r912 = s913;
              acc911.add(r912);
            }
            s907 = acc911.done();
          }
          const zf::S r906 = s907;
          acc905.add(r906);
        }
        s901 = acc905.done();
      }
      const zf::S r900 = s901;
      acc899.add(r900);
    }
    s894 = acc899.done();
  }
  return zf::mat(st, zf::uni(zf::base(s841), zf::base(s894)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s961 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s960;
  {
    zf::Acc acc965(st);
    for (zf::Arcs it962(st, s961); it962.next();) {
      rt.tick();
      const zf::Label h963 = it962.label;
      const zf::S t964 = it962.target;
      const zf::Path p1009 = zf::Path::cat(a0, K1);
      const zf::Path p1010 = zf::Path::cat(K3, p1009);
      const zf::S s1011 = zf::mat(st, zf::uni(zf::base(L9), zf::single(st, p1010)));
      zf::S s967;
      {
        zf::Acc acc971(st);
        for (zf::Arcs it968(st, t964); it968.next();) {
          rt.tick();
          const zf::Label h969 = it968.label;
          const zf::S t970 = it968.target;
          zf::S s973;
          {
            zf::Acc acc977(st);
            for (zf::Arcs it974(st, t970); it974.next();) {
              rt.tick();
              const zf::Label h975 = it974.label;
              const zf::S t976 = it974.target;
              zf::S s979;
              {
                zf::Acc acc983(st);
                for (zf::Arcs it980(st, t976); it980.next();) {
                  rt.tick();
                  const zf::Label h981 = it980.label;
                  const zf::S t982 = it980.target;
                  zf::S s985;
                  {
                    zf::Acc acc989(st);
                    for (zf::Arcs it986(st, t982); it986.next();) {
                      rt.tick();
                      const zf::Label h987 = it986.label;
                      const zf::S t988 = it986.target;
                      zf::S s991;
                      {
                        zf::Acc acc995(st);
                        for (zf::Arcs it992(st, t988); it992.next();) {
                          rt.tick();
                          const zf::Label h993 = it992.label;
                          const zf::S t994 = it992.target;
                          zf::S s997;
                          {
                            zf::Acc acc1001(st);
                            for (zf::Arcs it998(st, t994); it998.next();) {
                              rt.tick();
                              const zf::Label h999 = it998.label;
                              const zf::S t1000 = it998.target;
                              zf::S s1003;
                              {
                                zf::Acc acc1007(st);
                                for (zf::Arcs it1004(st, t1000); it1004.next();) {
                                  rt.tick();
                                  const zf::Label h1005 = it1004.label;
                                  const zf::S t1006 = it1004.target;
                                  const zf::S s1012 = r15(rt, K0, p1009, t1006, s1011);
                                  const zf::S r1008 = s1012;
                                  acc1007.add(r1008);
                                }
                                s1003 = acc1007.done();
                              }
                              const zf::S r1002 = s1003;
                              acc1001.add(r1002);
                            }
                            s997 = acc1001.done();
                          }
                          const zf::S r996 = s997;
                          acc995.add(r996);
                        }
                        s991 = acc995.done();
                      }
                      const zf::S r990 = s991;
                      acc989.add(r990);
                    }
                    s985 = acc989.done();
                  }
                  const zf::S r984 = s985;
                  acc983.add(r984);
                }
                s979 = acc983.done();
              }
              const zf::S r978 = s979;
              acc977.add(r978);
            }
            s973 = acc977.done();
          }
          const zf::S r972 = s973;
          acc971.add(r972);
        }
        s967 = acc971.done();
      }
      const zf::S r966 = s967;
      acc965.add(r966);
    }
    s960 = acc965.done();
  }
  const zf::S s1014 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1013;
  {
    zf::Acc acc1018(st);
    for (zf::Arcs it1015(st, s1014); it1015.next();) {
      rt.tick();
      const zf::Label h1016 = it1015.label;
      const zf::S t1017 = it1015.target;
      const zf::Path hp1062 = zf::Path::one(h1016);
      zf::S s1020;
      {
        zf::Acc acc1024(st);
        for (zf::Arcs it1021(st, t1017); it1021.next();) {
          rt.tick();
          const zf::Label h1022 = it1021.label;
          const zf::S t1023 = it1021.target;
          const zf::Path hp1063 = zf::Path::one(h1022);
          const zf::Path p1064 = zf::Path::cat(hp1062, hp1063);
          zf::S s1026;
          {
            zf::Acc acc1030(st);
            for (zf::Arcs it1027(st, t1023); it1027.next();) {
              rt.tick();
              const zf::Label h1028 = it1027.label;
              const zf::S t1029 = it1027.target;
              const zf::Path hp1065 = zf::Path::one(h1028);
              const zf::Path p1066 = zf::Path::cat(p1064, hp1065);
              zf::S s1032;
              {
                zf::Acc acc1036(st);
                for (zf::Arcs it1033(st, t1029); it1033.next();) {
                  rt.tick();
                  const zf::Label h1034 = it1033.label;
                  const zf::S t1035 = it1033.target;
                  const zf::Path hp1067 = zf::Path::one(h1034);
                  const zf::Path p1068 = zf::Path::cat(p1066, hp1067);
                  zf::S s1038;
                  {
                    zf::Acc acc1042(st);
                    for (zf::Arcs it1039(st, t1035); it1039.next();) {
                      rt.tick();
                      const zf::Label h1040 = it1039.label;
                      const zf::S t1041 = it1039.target;
                      const zf::Path hp1069 = zf::Path::one(h1040);
                      const zf::Path p1070 = zf::Path::cat(p1068, hp1069);
                      zf::S s1044;
                      {
                        zf::Acc acc1048(st);
                        for (zf::Arcs it1045(st, t1041); it1045.next();) {
                          rt.tick();
                          const zf::Label h1046 = it1045.label;
                          const zf::S t1047 = it1045.target;
                          const zf::Path hp1071 = zf::Path::one(h1046);
                          const zf::Path p1072 = zf::Path::cat(p1070, hp1071);
                          zf::S s1050;
                          {
                            zf::Acc acc1054(st);
                            for (zf::Arcs it1051(st, t1047); it1051.next();) {
                              rt.tick();
                              const zf::Label h1052 = it1051.label;
                              const zf::S t1053 = it1051.target;
                              const zf::Path hp1073 = zf::Path::one(h1052);
                              const zf::Path p1074 = zf::Path::cat(p1072, hp1073);
                              zf::S s1056;
                              {
                                zf::Acc acc1060(st);
                                for (zf::Arcs it1057(st, t1053); it1057.next();) {
                                  rt.tick();
                                  const zf::Label h1058 = it1057.label;
                                  const zf::S t1059 = it1057.target;
                                  const zf::Path hp1075 = zf::Path::one(h1058);
                                  const zf::Path p1076 = zf::Path::cat(p1074, hp1075);
                                  const zf::Path p1077 = zf::Path::cat(a0, p1076);
                                  const zf::S s1078 = r9(rt, p1077, t1059);
                                  const zf::S r1061 = s1078;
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
    s1013 = acc1018.done();
  }
  return zf::mat(st, zf::uni(zf::base(s960), zf::base(s1013)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1080 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1079;
  {
    zf::Acc acc1084(st);
    for (zf::Arcs it1081(st, s1080); it1081.next();) {
      rt.tick();
      const zf::Label h1082 = it1081.label;
      const zf::S t1083 = it1081.target;
      const zf::Path p1128 = zf::Path::cat(a0, K1);
      const zf::Path p1129 = zf::Path::cat(K3, p1128);
      const zf::S s1130 = zf::mat(st, zf::uni(zf::base(L10), zf::single(st, p1129)));
      zf::S s1086;
      {
        zf::Acc acc1090(st);
        for (zf::Arcs it1087(st, t1083); it1087.next();) {
          rt.tick();
          const zf::Label h1088 = it1087.label;
          const zf::S t1089 = it1087.target;
          zf::S s1092;
          {
            zf::Acc acc1096(st);
            for (zf::Arcs it1093(st, t1089); it1093.next();) {
              rt.tick();
              const zf::Label h1094 = it1093.label;
              const zf::S t1095 = it1093.target;
              zf::S s1098;
              {
                zf::Acc acc1102(st);
                for (zf::Arcs it1099(st, t1095); it1099.next();) {
                  rt.tick();
                  const zf::Label h1100 = it1099.label;
                  const zf::S t1101 = it1099.target;
                  zf::S s1104;
                  {
                    zf::Acc acc1108(st);
                    for (zf::Arcs it1105(st, t1101); it1105.next();) {
                      rt.tick();
                      const zf::Label h1106 = it1105.label;
                      const zf::S t1107 = it1105.target;
                      zf::S s1110;
                      {
                        zf::Acc acc1114(st);
                        for (zf::Arcs it1111(st, t1107); it1111.next();) {
                          rt.tick();
                          const zf::Label h1112 = it1111.label;
                          const zf::S t1113 = it1111.target;
                          zf::S s1116;
                          {
                            zf::Acc acc1120(st);
                            for (zf::Arcs it1117(st, t1113); it1117.next();) {
                              rt.tick();
                              const zf::Label h1118 = it1117.label;
                              const zf::S t1119 = it1117.target;
                              zf::S s1122;
                              {
                                zf::Acc acc1126(st);
                                for (zf::Arcs it1123(st, t1119); it1123.next();) {
                                  rt.tick();
                                  const zf::Label h1124 = it1123.label;
                                  const zf::S t1125 = it1123.target;
                                  const zf::S s1131 = r16(rt, K0, p1128, t1125, s1130);
                                  const zf::S r1127 = s1131;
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
                        s1110 = acc1114.done();
                      }
                      const zf::S r1109 = s1110;
                      acc1108.add(r1109);
                    }
                    s1104 = acc1108.done();
                  }
                  const zf::S r1103 = s1104;
                  acc1102.add(r1103);
                }
                s1098 = acc1102.done();
              }
              const zf::S r1097 = s1098;
              acc1096.add(r1097);
            }
            s1092 = acc1096.done();
          }
          const zf::S r1091 = s1092;
          acc1090.add(r1091);
        }
        s1086 = acc1090.done();
      }
      const zf::S r1085 = s1086;
      acc1084.add(r1085);
    }
    s1079 = acc1084.done();
  }
  const zf::S s1133 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1132;
  {
    zf::Acc acc1137(st);
    for (zf::Arcs it1134(st, s1133); it1134.next();) {
      rt.tick();
      const zf::Label h1135 = it1134.label;
      const zf::S t1136 = it1134.target;
      const zf::Path hp1181 = zf::Path::one(h1135);
      zf::S s1139;
      {
        zf::Acc acc1143(st);
        for (zf::Arcs it1140(st, t1136); it1140.next();) {
          rt.tick();
          const zf::Label h1141 = it1140.label;
          const zf::S t1142 = it1140.target;
          const zf::Path hp1182 = zf::Path::one(h1141);
          const zf::Path p1183 = zf::Path::cat(hp1181, hp1182);
          zf::S s1145;
          {
            zf::Acc acc1149(st);
            for (zf::Arcs it1146(st, t1142); it1146.next();) {
              rt.tick();
              const zf::Label h1147 = it1146.label;
              const zf::S t1148 = it1146.target;
              const zf::Path hp1184 = zf::Path::one(h1147);
              const zf::Path p1185 = zf::Path::cat(p1183, hp1184);
              zf::S s1151;
              {
                zf::Acc acc1155(st);
                for (zf::Arcs it1152(st, t1148); it1152.next();) {
                  rt.tick();
                  const zf::Label h1153 = it1152.label;
                  const zf::S t1154 = it1152.target;
                  const zf::Path hp1186 = zf::Path::one(h1153);
                  const zf::Path p1187 = zf::Path::cat(p1185, hp1186);
                  zf::S s1157;
                  {
                    zf::Acc acc1161(st);
                    for (zf::Arcs it1158(st, t1154); it1158.next();) {
                      rt.tick();
                      const zf::Label h1159 = it1158.label;
                      const zf::S t1160 = it1158.target;
                      const zf::Path hp1188 = zf::Path::one(h1159);
                      const zf::Path p1189 = zf::Path::cat(p1187, hp1188);
                      zf::S s1163;
                      {
                        zf::Acc acc1167(st);
                        for (zf::Arcs it1164(st, t1160); it1164.next();) {
                          rt.tick();
                          const zf::Label h1165 = it1164.label;
                          const zf::S t1166 = it1164.target;
                          const zf::Path hp1190 = zf::Path::one(h1165);
                          const zf::Path p1191 = zf::Path::cat(p1189, hp1190);
                          zf::S s1169;
                          {
                            zf::Acc acc1173(st);
                            for (zf::Arcs it1170(st, t1166); it1170.next();) {
                              rt.tick();
                              const zf::Label h1171 = it1170.label;
                              const zf::S t1172 = it1170.target;
                              const zf::Path hp1192 = zf::Path::one(h1171);
                              const zf::Path p1193 = zf::Path::cat(p1191, hp1192);
                              zf::S s1175;
                              {
                                zf::Acc acc1179(st);
                                for (zf::Arcs it1176(st, t1172); it1176.next();) {
                                  rt.tick();
                                  const zf::Label h1177 = it1176.label;
                                  const zf::S t1178 = it1176.target;
                                  const zf::Path hp1194 = zf::Path::one(h1177);
                                  const zf::Path p1195 = zf::Path::cat(p1193, hp1194);
                                  const zf::Path p1196 = zf::Path::cat(a0, p1195);
                                  const zf::S s1197 = r10(rt, p1196, t1178);
                                  const zf::S r1180 = s1197;
                                  acc1179.add(r1180);
                                }
                                s1175 = acc1179.done();
                              }
                              const zf::S r1174 = s1175;
                              acc1173.add(r1174);
                            }
                            s1169 = acc1173.done();
                          }
                          const zf::S r1168 = s1169;
                          acc1167.add(r1168);
                        }
                        s1163 = acc1167.done();
                      }
                      const zf::S r1162 = s1163;
                      acc1161.add(r1162);
                    }
                    s1157 = acc1161.done();
                  }
                  const zf::S r1156 = s1157;
                  acc1155.add(r1156);
                }
                s1151 = acc1155.done();
              }
              const zf::S r1150 = s1151;
              acc1149.add(r1150);
            }
            s1145 = acc1149.done();
          }
          const zf::S r1144 = s1145;
          acc1143.add(r1144);
        }
        s1139 = acc1143.done();
      }
      const zf::S r1138 = s1139;
      acc1137.add(r1138);
    }
    s1132 = acc1137.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1079), zf::base(s1132)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1199 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1198;
  {
    zf::Acc acc1203(st);
    for (zf::Arcs it1200(st, s1199); it1200.next();) {
      rt.tick();
      const zf::Label h1201 = it1200.label;
      const zf::S t1202 = it1200.target;
      const zf::Path p1247 = zf::Path::cat(a0, K1);
      const zf::Path p1248 = zf::Path::cat(K3, p1247);
      const zf::S s1249 = zf::mat(st, zf::uni(zf::base(L11), zf::single(st, p1248)));
      zf::S s1205;
      {
        zf::Acc acc1209(st);
        for (zf::Arcs it1206(st, t1202); it1206.next();) {
          rt.tick();
          const zf::Label h1207 = it1206.label;
          const zf::S t1208 = it1206.target;
          zf::S s1211;
          {
            zf::Acc acc1215(st);
            for (zf::Arcs it1212(st, t1208); it1212.next();) {
              rt.tick();
              const zf::Label h1213 = it1212.label;
              const zf::S t1214 = it1212.target;
              zf::S s1217;
              {
                zf::Acc acc1221(st);
                for (zf::Arcs it1218(st, t1214); it1218.next();) {
                  rt.tick();
                  const zf::Label h1219 = it1218.label;
                  const zf::S t1220 = it1218.target;
                  zf::S s1223;
                  {
                    zf::Acc acc1227(st);
                    for (zf::Arcs it1224(st, t1220); it1224.next();) {
                      rt.tick();
                      const zf::Label h1225 = it1224.label;
                      const zf::S t1226 = it1224.target;
                      zf::S s1229;
                      {
                        zf::Acc acc1233(st);
                        for (zf::Arcs it1230(st, t1226); it1230.next();) {
                          rt.tick();
                          const zf::Label h1231 = it1230.label;
                          const zf::S t1232 = it1230.target;
                          zf::S s1235;
                          {
                            zf::Acc acc1239(st);
                            for (zf::Arcs it1236(st, t1232); it1236.next();) {
                              rt.tick();
                              const zf::Label h1237 = it1236.label;
                              const zf::S t1238 = it1236.target;
                              zf::S s1241;
                              {
                                zf::Acc acc1245(st);
                                for (zf::Arcs it1242(st, t1238); it1242.next();) {
                                  rt.tick();
                                  const zf::Label h1243 = it1242.label;
                                  const zf::S t1244 = it1242.target;
                                  const zf::S s1250 = r17(rt, K0, p1247, t1244, s1249);
                                  const zf::S r1246 = s1250;
                                  acc1245.add(r1246);
                                }
                                s1241 = acc1245.done();
                              }
                              const zf::S r1240 = s1241;
                              acc1239.add(r1240);
                            }
                            s1235 = acc1239.done();
                          }
                          const zf::S r1234 = s1235;
                          acc1233.add(r1234);
                        }
                        s1229 = acc1233.done();
                      }
                      const zf::S r1228 = s1229;
                      acc1227.add(r1228);
                    }
                    s1223 = acc1227.done();
                  }
                  const zf::S r1222 = s1223;
                  acc1221.add(r1222);
                }
                s1217 = acc1221.done();
              }
              const zf::S r1216 = s1217;
              acc1215.add(r1216);
            }
            s1211 = acc1215.done();
          }
          const zf::S r1210 = s1211;
          acc1209.add(r1210);
        }
        s1205 = acc1209.done();
      }
      const zf::S r1204 = s1205;
      acc1203.add(r1204);
    }
    s1198 = acc1203.done();
  }
  const zf::S s1252 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1251;
  {
    zf::Acc acc1256(st);
    for (zf::Arcs it1253(st, s1252); it1253.next();) {
      rt.tick();
      const zf::Label h1254 = it1253.label;
      const zf::S t1255 = it1253.target;
      const zf::Path hp1300 = zf::Path::one(h1254);
      zf::S s1258;
      {
        zf::Acc acc1262(st);
        for (zf::Arcs it1259(st, t1255); it1259.next();) {
          rt.tick();
          const zf::Label h1260 = it1259.label;
          const zf::S t1261 = it1259.target;
          const zf::Path hp1301 = zf::Path::one(h1260);
          const zf::Path p1302 = zf::Path::cat(hp1300, hp1301);
          zf::S s1264;
          {
            zf::Acc acc1268(st);
            for (zf::Arcs it1265(st, t1261); it1265.next();) {
              rt.tick();
              const zf::Label h1266 = it1265.label;
              const zf::S t1267 = it1265.target;
              const zf::Path hp1303 = zf::Path::one(h1266);
              const zf::Path p1304 = zf::Path::cat(p1302, hp1303);
              zf::S s1270;
              {
                zf::Acc acc1274(st);
                for (zf::Arcs it1271(st, t1267); it1271.next();) {
                  rt.tick();
                  const zf::Label h1272 = it1271.label;
                  const zf::S t1273 = it1271.target;
                  const zf::Path hp1305 = zf::Path::one(h1272);
                  const zf::Path p1306 = zf::Path::cat(p1304, hp1305);
                  zf::S s1276;
                  {
                    zf::Acc acc1280(st);
                    for (zf::Arcs it1277(st, t1273); it1277.next();) {
                      rt.tick();
                      const zf::Label h1278 = it1277.label;
                      const zf::S t1279 = it1277.target;
                      const zf::Path hp1307 = zf::Path::one(h1278);
                      const zf::Path p1308 = zf::Path::cat(p1306, hp1307);
                      zf::S s1282;
                      {
                        zf::Acc acc1286(st);
                        for (zf::Arcs it1283(st, t1279); it1283.next();) {
                          rt.tick();
                          const zf::Label h1284 = it1283.label;
                          const zf::S t1285 = it1283.target;
                          const zf::Path hp1309 = zf::Path::one(h1284);
                          const zf::Path p1310 = zf::Path::cat(p1308, hp1309);
                          zf::S s1288;
                          {
                            zf::Acc acc1292(st);
                            for (zf::Arcs it1289(st, t1285); it1289.next();) {
                              rt.tick();
                              const zf::Label h1290 = it1289.label;
                              const zf::S t1291 = it1289.target;
                              const zf::Path hp1311 = zf::Path::one(h1290);
                              const zf::Path p1312 = zf::Path::cat(p1310, hp1311);
                              zf::S s1294;
                              {
                                zf::Acc acc1298(st);
                                for (zf::Arcs it1295(st, t1291); it1295.next();) {
                                  rt.tick();
                                  const zf::Label h1296 = it1295.label;
                                  const zf::S t1297 = it1295.target;
                                  const zf::Path hp1313 = zf::Path::one(h1296);
                                  const zf::Path p1314 = zf::Path::cat(p1312, hp1313);
                                  const zf::Path p1315 = zf::Path::cat(a0, p1314);
                                  const zf::S s1316 = r11(rt, p1315, t1297);
                                  const zf::S r1299 = s1316;
                                  acc1298.add(r1299);
                                }
                                s1294 = acc1298.done();
                              }
                              const zf::S r1293 = s1294;
                              acc1292.add(r1293);
                            }
                            s1288 = acc1292.done();
                          }
                          const zf::S r1287 = s1288;
                          acc1286.add(r1287);
                        }
                        s1282 = acc1286.done();
                      }
                      const zf::S r1281 = s1282;
                      acc1280.add(r1281);
                    }
                    s1276 = acc1280.done();
                  }
                  const zf::S r1275 = s1276;
                  acc1274.add(r1275);
                }
                s1270 = acc1274.done();
              }
              const zf::S r1269 = s1270;
              acc1268.add(r1269);
            }
            s1264 = acc1268.done();
          }
          const zf::S r1263 = s1264;
          acc1262.add(r1263);
        }
        s1258 = acc1262.done();
      }
      const zf::S r1257 = s1258;
      acc1256.add(r1257);
    }
    s1251 = acc1256.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1198), zf::base(s1251)));
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p1317 = zf::Path::cat(a0, K1);
  const zf::S s1318 = r18(rt, K0, p1317, b1);
  const zf::S s1320 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1319;
  {
    zf::Acc acc1324(st);
    for (zf::Arcs it1321(st, s1320); it1321.next();) {
      rt.tick();
      const zf::Label h1322 = it1321.label;
      const zf::S t1323 = it1321.target;
      zf::S s1326;
      {
        zf::Acc acc1330(st);
        for (zf::Arcs it1327(st, t1323); it1327.next();) {
          rt.tick();
          const zf::Label h1328 = it1327.label;
          const zf::S t1329 = it1327.target;
          zf::S s1332;
          {
            zf::Acc acc1336(st);
            for (zf::Arcs it1333(st, t1329); it1333.next();) {
              rt.tick();
              const zf::Label h1334 = it1333.label;
              const zf::S t1335 = it1333.target;
              zf::S s1338;
              {
                zf::Acc acc1342(st);
                for (zf::Arcs it1339(st, t1335); it1339.next();) {
                  rt.tick();
                  const zf::Label h1340 = it1339.label;
                  const zf::S t1341 = it1339.target;
                  zf::S s1344;
                  {
                    zf::Acc acc1348(st);
                    for (zf::Arcs it1345(st, t1341); it1345.next();) {
                      rt.tick();
                      const zf::Label h1346 = it1345.label;
                      const zf::S t1347 = it1345.target;
                      zf::S s1350;
                      {
                        zf::Acc acc1354(st);
                        for (zf::Arcs it1351(st, t1347); it1351.next();) {
                          rt.tick();
                          const zf::Label h1352 = it1351.label;
                          const zf::S t1353 = it1351.target;
                          zf::S s1356;
                          {
                            zf::Acc acc1360(st);
                            for (zf::Arcs it1357(st, t1353); it1357.next();) {
                              rt.tick();
                              const zf::Label h1358 = it1357.label;
                              const zf::S t1359 = it1357.target;
                              const zf::S s1362 = zf::mat(st, zf::tails_union(st, zf::base(t1359)));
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
    s1319 = acc1324.done();
  }
  const zf::S s1364 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1363;
  {
    zf::Acc acc1368(st);
    for (zf::Arcs it1365(st, s1364); it1365.next();) {
      rt.tick();
      const zf::Label h1366 = it1365.label;
      const zf::S t1367 = it1365.target;
      const zf::Path hp1412 = zf::Path::one(h1366);
      zf::S s1370;
      {
        zf::Acc acc1374(st);
        for (zf::Arcs it1371(st, t1367); it1371.next();) {
          rt.tick();
          const zf::Label h1372 = it1371.label;
          const zf::S t1373 = it1371.target;
          const zf::Path hp1413 = zf::Path::one(h1372);
          const zf::Path p1414 = zf::Path::cat(hp1412, hp1413);
          zf::S s1376;
          {
            zf::Acc acc1380(st);
            for (zf::Arcs it1377(st, t1373); it1377.next();) {
              rt.tick();
              const zf::Label h1378 = it1377.label;
              const zf::S t1379 = it1377.target;
              const zf::Path hp1415 = zf::Path::one(h1378);
              const zf::Path p1416 = zf::Path::cat(p1414, hp1415);
              zf::S s1382;
              {
                zf::Acc acc1386(st);
                for (zf::Arcs it1383(st, t1379); it1383.next();) {
                  rt.tick();
                  const zf::Label h1384 = it1383.label;
                  const zf::S t1385 = it1383.target;
                  const zf::Path hp1417 = zf::Path::one(h1384);
                  const zf::Path p1418 = zf::Path::cat(p1416, hp1417);
                  zf::S s1388;
                  {
                    zf::Acc acc1392(st);
                    for (zf::Arcs it1389(st, t1385); it1389.next();) {
                      rt.tick();
                      const zf::Label h1390 = it1389.label;
                      const zf::S t1391 = it1389.target;
                      const zf::Path hp1419 = zf::Path::one(h1390);
                      const zf::Path p1420 = zf::Path::cat(p1418, hp1419);
                      zf::S s1394;
                      {
                        zf::Acc acc1398(st);
                        for (zf::Arcs it1395(st, t1391); it1395.next();) {
                          rt.tick();
                          const zf::Label h1396 = it1395.label;
                          const zf::S t1397 = it1395.target;
                          const zf::Path hp1421 = zf::Path::one(h1396);
                          const zf::Path p1422 = zf::Path::cat(p1420, hp1421);
                          zf::S s1400;
                          {
                            zf::Acc acc1404(st);
                            for (zf::Arcs it1401(st, t1397); it1401.next();) {
                              rt.tick();
                              const zf::Label h1402 = it1401.label;
                              const zf::S t1403 = it1401.target;
                              const zf::Path hp1423 = zf::Path::one(h1402);
                              const zf::Path p1424 = zf::Path::cat(p1422, hp1423);
                              zf::S s1406;
                              {
                                zf::Acc acc1410(st);
                                for (zf::Arcs it1407(st, t1403); it1407.next();) {
                                  rt.tick();
                                  const zf::Label h1408 = it1407.label;
                                  const zf::S t1409 = it1407.target;
                                  const zf::Path hp1425 = zf::Path::one(h1408);
                                  const zf::Path p1426 = zf::Path::cat(p1424, hp1425);
                                  const zf::Path p1427 = zf::Path::cat(a0, p1426);
                                  const zf::S s1428 = r12(rt, p1427, a1, t1409, b1);
                                  const zf::S r1411 = s1428;
                                  acc1410.add(r1411);
                                }
                                s1406 = acc1410.done();
                              }
                              const zf::S r1405 = s1406;
                              acc1404.add(r1405);
                            }
                            s1400 = acc1404.done();
                          }
                          const zf::S r1399 = s1400;
                          acc1398.add(r1399);
                        }
                        s1394 = acc1398.done();
                      }
                      const zf::S r1393 = s1394;
                      acc1392.add(r1393);
                    }
                    s1388 = acc1392.done();
                  }
                  const zf::S r1387 = s1388;
                  acc1386.add(r1387);
                }
                s1382 = acc1386.done();
              }
              const zf::S r1381 = s1382;
              acc1380.add(r1381);
            }
            s1376 = acc1380.done();
          }
          const zf::S r1375 = s1376;
          acc1374.add(r1375);
        }
        s1370 = acc1374.done();
      }
      const zf::S r1369 = s1370;
      acc1368.add(r1369);
    }
    s1363 = acc1368.done();
  }
  return zf::mat(st, zf::uni(zf::cat(zf::base(s1318), s1319), zf::base(s1363)));
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1430 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1429;
  {
    zf::Acc acc1434(st);
    for (zf::Arcs it1431(st, s1430); it1431.next();) {
      rt.tick();
      const zf::Label h1432 = it1431.label;
      const zf::S t1433 = it1431.target;
      const zf::Path p1478 = zf::Path::cat(a0, K1);
      const zf::Path p1479 = zf::Path::cat(a1, p1478);
      const zf::Path p1480 = zf::Path::cat(p1479, a1);
      const zf::S s1481 = st.unwrap(b1, p1480);
      zf::S s1436;
      {
        zf::Acc acc1440(st);
        for (zf::Arcs it1437(st, t1433); it1437.next();) {
          rt.tick();
          const zf::Label h1438 = it1437.label;
          const zf::S t1439 = it1437.target;
          zf::S s1442;
          {
            zf::Acc acc1446(st);
            for (zf::Arcs it1443(st, t1439); it1443.next();) {
              rt.tick();
              const zf::Label h1444 = it1443.label;
              const zf::S t1445 = it1443.target;
              zf::S s1448;
              {
                zf::Acc acc1452(st);
                for (zf::Arcs it1449(st, t1445); it1449.next();) {
                  rt.tick();
                  const zf::Label h1450 = it1449.label;
                  const zf::S t1451 = it1449.target;
                  zf::S s1454;
                  {
                    zf::Acc acc1458(st);
                    for (zf::Arcs it1455(st, t1451); it1455.next();) {
                      rt.tick();
                      const zf::Label h1456 = it1455.label;
                      const zf::S t1457 = it1455.target;
                      zf::S s1460;
                      {
                        zf::Acc acc1464(st);
                        for (zf::Arcs it1461(st, t1457); it1461.next();) {
                          rt.tick();
                          const zf::Label h1462 = it1461.label;
                          const zf::S t1463 = it1461.target;
                          zf::S s1466;
                          {
                            zf::Acc acc1470(st);
                            for (zf::Arcs it1467(st, t1463); it1467.next();) {
                              rt.tick();
                              const zf::Label h1468 = it1467.label;
                              const zf::S t1469 = it1467.target;
                              zf::S s1472;
                              {
                                zf::Acc acc1476(st);
                                for (zf::Arcs it1473(st, t1469); it1473.next();) {
                                  rt.tick();
                                  const zf::Label h1474 = it1473.label;
                                  const zf::S t1475 = it1473.target;
                                  const zf::S s1482 = st.unwrap(t1475, K2);
                                  const zf::S s1483 = st.unwrap(t1475, K4);
                                  const zf::S s1484 = st.unwrap(t1475, K5);
                                  const zf::S s1485 = st.unwrap(t1475, K3);
                                  const zf::S s1486 = zf::mat(st, zf::cat(zf::base(s1485), s1482));
                                  const zf::S s1487 = r19(rt, K0, s1481, t1475, zf::mat(st, zf::cat(zf::cat(zf::base(s1482), s1483), s1484)), zf::mat(st, zf::cat(zf::cat(zf::base(s1485), s1483), s1484)), zf::mat(st, zf::cat(zf::base(s1486), s1484)), zf::mat(st, zf::cat(zf::base(s1486), s1483)));
                                  const zf::S r1477 = s1487;
                                  acc1476.add(r1477);
                                }
                                s1472 = acc1476.done();
                              }
                              const zf::S r1471 = s1472;
                              acc1470.add(r1471);
                            }
                            s1466 = acc1470.done();
                          }
                          const zf::S r1465 = s1466;
                          acc1464.add(r1465);
                        }
                        s1460 = acc1464.done();
                      }
                      const zf::S r1459 = s1460;
                      acc1458.add(r1459);
                    }
                    s1454 = acc1458.done();
                  }
                  const zf::S r1453 = s1454;
                  acc1452.add(r1453);
                }
                s1448 = acc1452.done();
              }
              const zf::S r1447 = s1448;
              acc1446.add(r1447);
            }
            s1442 = acc1446.done();
          }
          const zf::S r1441 = s1442;
          acc1440.add(r1441);
        }
        s1436 = acc1440.done();
      }
      const zf::S r1435 = s1436;
      acc1434.add(r1435);
    }
    s1429 = acc1434.done();
  }
  const zf::S s1489 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1488;
  {
    zf::Acc acc1493(st);
    for (zf::Arcs it1490(st, s1489); it1490.next();) {
      rt.tick();
      const zf::Label h1491 = it1490.label;
      const zf::S t1492 = it1490.target;
      const zf::Path hp1537 = zf::Path::one(h1491);
      zf::S s1495;
      {
        zf::Acc acc1499(st);
        for (zf::Arcs it1496(st, t1492); it1496.next();) {
          rt.tick();
          const zf::Label h1497 = it1496.label;
          const zf::S t1498 = it1496.target;
          const zf::Path hp1538 = zf::Path::one(h1497);
          const zf::Path p1539 = zf::Path::cat(hp1537, hp1538);
          zf::S s1501;
          {
            zf::Acc acc1505(st);
            for (zf::Arcs it1502(st, t1498); it1502.next();) {
              rt.tick();
              const zf::Label h1503 = it1502.label;
              const zf::S t1504 = it1502.target;
              const zf::Path hp1540 = zf::Path::one(h1503);
              const zf::Path p1541 = zf::Path::cat(p1539, hp1540);
              zf::S s1507;
              {
                zf::Acc acc1511(st);
                for (zf::Arcs it1508(st, t1504); it1508.next();) {
                  rt.tick();
                  const zf::Label h1509 = it1508.label;
                  const zf::S t1510 = it1508.target;
                  const zf::Path hp1542 = zf::Path::one(h1509);
                  const zf::Path p1543 = zf::Path::cat(p1541, hp1542);
                  zf::S s1513;
                  {
                    zf::Acc acc1517(st);
                    for (zf::Arcs it1514(st, t1510); it1514.next();) {
                      rt.tick();
                      const zf::Label h1515 = it1514.label;
                      const zf::S t1516 = it1514.target;
                      const zf::Path hp1544 = zf::Path::one(h1515);
                      const zf::Path p1545 = zf::Path::cat(p1543, hp1544);
                      zf::S s1519;
                      {
                        zf::Acc acc1523(st);
                        for (zf::Arcs it1520(st, t1516); it1520.next();) {
                          rt.tick();
                          const zf::Label h1521 = it1520.label;
                          const zf::S t1522 = it1520.target;
                          const zf::Path hp1546 = zf::Path::one(h1521);
                          const zf::Path p1547 = zf::Path::cat(p1545, hp1546);
                          zf::S s1525;
                          {
                            zf::Acc acc1529(st);
                            for (zf::Arcs it1526(st, t1522); it1526.next();) {
                              rt.tick();
                              const zf::Label h1527 = it1526.label;
                              const zf::S t1528 = it1526.target;
                              const zf::Path hp1548 = zf::Path::one(h1527);
                              const zf::Path p1549 = zf::Path::cat(p1547, hp1548);
                              zf::S s1531;
                              {
                                zf::Acc acc1535(st);
                                for (zf::Arcs it1532(st, t1528); it1532.next();) {
                                  rt.tick();
                                  const zf::Label h1533 = it1532.label;
                                  const zf::S t1534 = it1532.target;
                                  const zf::Path hp1550 = zf::Path::one(h1533);
                                  const zf::Path p1551 = zf::Path::cat(p1549, hp1550);
                                  const zf::Path p1552 = zf::Path::cat(a0, p1551);
                                  const zf::S s1553 = r13(rt, p1552, a1, t1534, b1);
                                  const zf::S r1536 = s1553;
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
    s1488 = acc1493.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1429), zf::base(s1488)));
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1555 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1554;
  {
    zf::Acc acc1559(st);
    for (zf::Arcs it1556(st, s1555); it1556.next();) {
      rt.tick();
      const zf::Label h1557 = it1556.label;
      const zf::S t1558 = it1556.target;
      const zf::Path p1604 = zf::Path::cat(a0, K1);
      const zf::Path p1605 = zf::Path::cat(K4, p1604);
      const zf::S s1606 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p1605)));
      zf::S s1561;
      {
        zf::Acc acc1565(st);
        for (zf::Arcs it1562(st, t1558); it1562.next();) {
          rt.tick();
          const zf::Label h1563 = it1562.label;
          const zf::S t1564 = it1562.target;
          zf::S s1567;
          {
            zf::Acc acc1571(st);
            for (zf::Arcs it1568(st, t1564); it1568.next();) {
              rt.tick();
              const zf::Label h1569 = it1568.label;
              const zf::S t1570 = it1568.target;
              zf::S s1573;
              {
                zf::Acc acc1577(st);
                for (zf::Arcs it1574(st, t1570); it1574.next();) {
                  rt.tick();
                  const zf::Label h1575 = it1574.label;
                  const zf::S t1576 = it1574.target;
                  zf::S s1579;
                  {
                    zf::Acc acc1583(st);
                    for (zf::Arcs it1580(st, t1576); it1580.next();) {
                      rt.tick();
                      const zf::Label h1581 = it1580.label;
                      const zf::S t1582 = it1580.target;
                      zf::S s1585;
                      {
                        zf::Acc acc1589(st);
                        for (zf::Arcs it1586(st, t1582); it1586.next();) {
                          rt.tick();
                          const zf::Label h1587 = it1586.label;
                          const zf::S t1588 = it1586.target;
                          zf::S s1591;
                          {
                            zf::Acc acc1595(st);
                            for (zf::Arcs it1592(st, t1588); it1592.next();) {
                              rt.tick();
                              const zf::Label h1593 = it1592.label;
                              const zf::S t1594 = it1592.target;
                              zf::S s1597;
                              {
                                zf::Acc acc1601(st);
                                for (zf::Arcs it1598(st, t1594); it1598.next();) {
                                  rt.tick();
                                  const zf::Label h1599 = it1598.label;
                                  const zf::S t1600 = it1598.target;
                                  const zf::S s1603 = r20(rt, K0, t1600);
                                  const zf::S s1607 = zf::has_groups(st, t1600) ? s1606 : zf::kEmpty;
                                  const zf::S r1602 = zf::mat(st, zf::uni(zf::base(s1603), zf::base(s1607)));
                                  acc1601.add(r1602);
                                }
                                s1597 = acc1601.done();
                              }
                              const zf::S r1596 = s1597;
                              acc1595.add(r1596);
                            }
                            s1591 = acc1595.done();
                          }
                          const zf::S r1590 = s1591;
                          acc1589.add(r1590);
                        }
                        s1585 = acc1589.done();
                      }
                      const zf::S r1584 = s1585;
                      acc1583.add(r1584);
                    }
                    s1579 = acc1583.done();
                  }
                  const zf::S r1578 = s1579;
                  acc1577.add(r1578);
                }
                s1573 = acc1577.done();
              }
              const zf::S r1572 = s1573;
              acc1571.add(r1572);
            }
            s1567 = acc1571.done();
          }
          const zf::S r1566 = s1567;
          acc1565.add(r1566);
        }
        s1561 = acc1565.done();
      }
      const zf::S r1560 = s1561;
      acc1559.add(r1560);
    }
    s1554 = acc1559.done();
  }
  const zf::S s1609 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1608;
  {
    zf::Acc acc1613(st);
    for (zf::Arcs it1610(st, s1609); it1610.next();) {
      rt.tick();
      const zf::Label h1611 = it1610.label;
      const zf::S t1612 = it1610.target;
      const zf::Path hp1657 = zf::Path::one(h1611);
      zf::S s1615;
      {
        zf::Acc acc1619(st);
        for (zf::Arcs it1616(st, t1612); it1616.next();) {
          rt.tick();
          const zf::Label h1617 = it1616.label;
          const zf::S t1618 = it1616.target;
          const zf::Path hp1658 = zf::Path::one(h1617);
          const zf::Path p1659 = zf::Path::cat(hp1657, hp1658);
          zf::S s1621;
          {
            zf::Acc acc1625(st);
            for (zf::Arcs it1622(st, t1618); it1622.next();) {
              rt.tick();
              const zf::Label h1623 = it1622.label;
              const zf::S t1624 = it1622.target;
              const zf::Path hp1660 = zf::Path::one(h1623);
              const zf::Path p1661 = zf::Path::cat(p1659, hp1660);
              zf::S s1627;
              {
                zf::Acc acc1631(st);
                for (zf::Arcs it1628(st, t1624); it1628.next();) {
                  rt.tick();
                  const zf::Label h1629 = it1628.label;
                  const zf::S t1630 = it1628.target;
                  const zf::Path hp1662 = zf::Path::one(h1629);
                  const zf::Path p1663 = zf::Path::cat(p1661, hp1662);
                  zf::S s1633;
                  {
                    zf::Acc acc1637(st);
                    for (zf::Arcs it1634(st, t1630); it1634.next();) {
                      rt.tick();
                      const zf::Label h1635 = it1634.label;
                      const zf::S t1636 = it1634.target;
                      const zf::Path hp1664 = zf::Path::one(h1635);
                      const zf::Path p1665 = zf::Path::cat(p1663, hp1664);
                      zf::S s1639;
                      {
                        zf::Acc acc1643(st);
                        for (zf::Arcs it1640(st, t1636); it1640.next();) {
                          rt.tick();
                          const zf::Label h1641 = it1640.label;
                          const zf::S t1642 = it1640.target;
                          const zf::Path hp1666 = zf::Path::one(h1641);
                          const zf::Path p1667 = zf::Path::cat(p1665, hp1666);
                          zf::S s1645;
                          {
                            zf::Acc acc1649(st);
                            for (zf::Arcs it1646(st, t1642); it1646.next();) {
                              rt.tick();
                              const zf::Label h1647 = it1646.label;
                              const zf::S t1648 = it1646.target;
                              const zf::Path hp1668 = zf::Path::one(h1647);
                              const zf::Path p1669 = zf::Path::cat(p1667, hp1668);
                              zf::S s1651;
                              {
                                zf::Acc acc1655(st);
                                for (zf::Arcs it1652(st, t1648); it1652.next();) {
                                  rt.tick();
                                  const zf::Label h1653 = it1652.label;
                                  const zf::S t1654 = it1652.target;
                                  const zf::Path hp1670 = zf::Path::one(h1653);
                                  const zf::Path p1671 = zf::Path::cat(p1669, hp1670);
                                  const zf::Path p1672 = zf::Path::cat(a0, p1671);
                                  const zf::S s1673 = r14(rt, p1672, a1, t1654, b1);
                                  const zf::S r1656 = s1673;
                                  acc1655.add(r1656);
                                }
                                s1651 = acc1655.done();
                              }
                              const zf::S r1650 = s1651;
                              acc1649.add(r1650);
                            }
                            s1645 = acc1649.done();
                          }
                          const zf::S r1644 = s1645;
                          acc1643.add(r1644);
                        }
                        s1639 = acc1643.done();
                      }
                      const zf::S r1638 = s1639;
                      acc1637.add(r1638);
                    }
                    s1633 = acc1637.done();
                  }
                  const zf::S r1632 = s1633;
                  acc1631.add(r1632);
                }
                s1627 = acc1631.done();
              }
              const zf::S r1626 = s1627;
              acc1625.add(r1626);
            }
            s1621 = acc1625.done();
          }
          const zf::S r1620 = s1621;
          acc1619.add(r1620);
        }
        s1615 = acc1619.done();
      }
      const zf::S r1614 = s1615;
      acc1613.add(r1614);
    }
    s1608 = acc1613.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1554), zf::base(s1608)));
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1675 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1674;
  {
    zf::Acc acc1679(st);
    for (zf::Arcs it1676(st, s1675); it1676.next();) {
      rt.tick();
      const zf::Label h1677 = it1676.label;
      const zf::S t1678 = it1676.target;
      const zf::Path p1724 = zf::Path::cat(a0, K1);
      const zf::Path p1725 = zf::Path::cat(K4, p1724);
      const zf::S s1726 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p1725)));
      zf::S s1681;
      {
        zf::Acc acc1685(st);
        for (zf::Arcs it1682(st, t1678); it1682.next();) {
          rt.tick();
          const zf::Label h1683 = it1682.label;
          const zf::S t1684 = it1682.target;
          zf::S s1687;
          {
            zf::Acc acc1691(st);
            for (zf::Arcs it1688(st, t1684); it1688.next();) {
              rt.tick();
              const zf::Label h1689 = it1688.label;
              const zf::S t1690 = it1688.target;
              zf::S s1693;
              {
                zf::Acc acc1697(st);
                for (zf::Arcs it1694(st, t1690); it1694.next();) {
                  rt.tick();
                  const zf::Label h1695 = it1694.label;
                  const zf::S t1696 = it1694.target;
                  zf::S s1699;
                  {
                    zf::Acc acc1703(st);
                    for (zf::Arcs it1700(st, t1696); it1700.next();) {
                      rt.tick();
                      const zf::Label h1701 = it1700.label;
                      const zf::S t1702 = it1700.target;
                      zf::S s1705;
                      {
                        zf::Acc acc1709(st);
                        for (zf::Arcs it1706(st, t1702); it1706.next();) {
                          rt.tick();
                          const zf::Label h1707 = it1706.label;
                          const zf::S t1708 = it1706.target;
                          zf::S s1711;
                          {
                            zf::Acc acc1715(st);
                            for (zf::Arcs it1712(st, t1708); it1712.next();) {
                              rt.tick();
                              const zf::Label h1713 = it1712.label;
                              const zf::S t1714 = it1712.target;
                              zf::S s1717;
                              {
                                zf::Acc acc1721(st);
                                for (zf::Arcs it1718(st, t1714); it1718.next();) {
                                  rt.tick();
                                  const zf::Label h1719 = it1718.label;
                                  const zf::S t1720 = it1718.target;
                                  const zf::S s1723 = r21(rt, K0, t1720);
                                  const zf::S s1727 = zf::has_groups(st, t1720) ? s1726 : zf::kEmpty;
                                  const zf::S r1722 = zf::mat(st, zf::uni(zf::base(s1723), zf::base(s1727)));
                                  acc1721.add(r1722);
                                }
                                s1717 = acc1721.done();
                              }
                              const zf::S r1716 = s1717;
                              acc1715.add(r1716);
                            }
                            s1711 = acc1715.done();
                          }
                          const zf::S r1710 = s1711;
                          acc1709.add(r1710);
                        }
                        s1705 = acc1709.done();
                      }
                      const zf::S r1704 = s1705;
                      acc1703.add(r1704);
                    }
                    s1699 = acc1703.done();
                  }
                  const zf::S r1698 = s1699;
                  acc1697.add(r1698);
                }
                s1693 = acc1697.done();
              }
              const zf::S r1692 = s1693;
              acc1691.add(r1692);
            }
            s1687 = acc1691.done();
          }
          const zf::S r1686 = s1687;
          acc1685.add(r1686);
        }
        s1681 = acc1685.done();
      }
      const zf::S r1680 = s1681;
      acc1679.add(r1680);
    }
    s1674 = acc1679.done();
  }
  const zf::S s1729 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1728;
  {
    zf::Acc acc1733(st);
    for (zf::Arcs it1730(st, s1729); it1730.next();) {
      rt.tick();
      const zf::Label h1731 = it1730.label;
      const zf::S t1732 = it1730.target;
      const zf::Path hp1777 = zf::Path::one(h1731);
      zf::S s1735;
      {
        zf::Acc acc1739(st);
        for (zf::Arcs it1736(st, t1732); it1736.next();) {
          rt.tick();
          const zf::Label h1737 = it1736.label;
          const zf::S t1738 = it1736.target;
          const zf::Path hp1778 = zf::Path::one(h1737);
          const zf::Path p1779 = zf::Path::cat(hp1777, hp1778);
          zf::S s1741;
          {
            zf::Acc acc1745(st);
            for (zf::Arcs it1742(st, t1738); it1742.next();) {
              rt.tick();
              const zf::Label h1743 = it1742.label;
              const zf::S t1744 = it1742.target;
              const zf::Path hp1780 = zf::Path::one(h1743);
              const zf::Path p1781 = zf::Path::cat(p1779, hp1780);
              zf::S s1747;
              {
                zf::Acc acc1751(st);
                for (zf::Arcs it1748(st, t1744); it1748.next();) {
                  rt.tick();
                  const zf::Label h1749 = it1748.label;
                  const zf::S t1750 = it1748.target;
                  const zf::Path hp1782 = zf::Path::one(h1749);
                  const zf::Path p1783 = zf::Path::cat(p1781, hp1782);
                  zf::S s1753;
                  {
                    zf::Acc acc1757(st);
                    for (zf::Arcs it1754(st, t1750); it1754.next();) {
                      rt.tick();
                      const zf::Label h1755 = it1754.label;
                      const zf::S t1756 = it1754.target;
                      const zf::Path hp1784 = zf::Path::one(h1755);
                      const zf::Path p1785 = zf::Path::cat(p1783, hp1784);
                      zf::S s1759;
                      {
                        zf::Acc acc1763(st);
                        for (zf::Arcs it1760(st, t1756); it1760.next();) {
                          rt.tick();
                          const zf::Label h1761 = it1760.label;
                          const zf::S t1762 = it1760.target;
                          const zf::Path hp1786 = zf::Path::one(h1761);
                          const zf::Path p1787 = zf::Path::cat(p1785, hp1786);
                          zf::S s1765;
                          {
                            zf::Acc acc1769(st);
                            for (zf::Arcs it1766(st, t1762); it1766.next();) {
                              rt.tick();
                              const zf::Label h1767 = it1766.label;
                              const zf::S t1768 = it1766.target;
                              const zf::Path hp1788 = zf::Path::one(h1767);
                              const zf::Path p1789 = zf::Path::cat(p1787, hp1788);
                              zf::S s1771;
                              {
                                zf::Acc acc1775(st);
                                for (zf::Arcs it1772(st, t1768); it1772.next();) {
                                  rt.tick();
                                  const zf::Label h1773 = it1772.label;
                                  const zf::S t1774 = it1772.target;
                                  const zf::Path hp1790 = zf::Path::one(h1773);
                                  const zf::Path p1791 = zf::Path::cat(p1789, hp1790);
                                  const zf::Path p1792 = zf::Path::cat(a0, p1791);
                                  const zf::S s1793 = r15(rt, p1792, a1, t1774, b1);
                                  const zf::S r1776 = s1793;
                                  acc1775.add(r1776);
                                }
                                s1771 = acc1775.done();
                              }
                              const zf::S r1770 = s1771;
                              acc1769.add(r1770);
                            }
                            s1765 = acc1769.done();
                          }
                          const zf::S r1764 = s1765;
                          acc1763.add(r1764);
                        }
                        s1759 = acc1763.done();
                      }
                      const zf::S r1758 = s1759;
                      acc1757.add(r1758);
                    }
                    s1753 = acc1757.done();
                  }
                  const zf::S r1752 = s1753;
                  acc1751.add(r1752);
                }
                s1747 = acc1751.done();
              }
              const zf::S r1746 = s1747;
              acc1745.add(r1746);
            }
            s1741 = acc1745.done();
          }
          const zf::S r1740 = s1741;
          acc1739.add(r1740);
        }
        s1735 = acc1739.done();
      }
      const zf::S r1734 = s1735;
      acc1733.add(r1734);
    }
    s1728 = acc1733.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1674), zf::base(s1728)));
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1795 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1794;
  {
    zf::Acc acc1799(st);
    for (zf::Arcs it1796(st, s1795); it1796.next();) {
      rt.tick();
      const zf::Label h1797 = it1796.label;
      const zf::S t1798 = it1796.target;
      const zf::Path p1844 = zf::Path::cat(a0, K1);
      const zf::Path p1845 = zf::Path::cat(K2, p1844);
      const zf::S s1846 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p1845)));
      zf::S s1801;
      {
        zf::Acc acc1805(st);
        for (zf::Arcs it1802(st, t1798); it1802.next();) {
          rt.tick();
          const zf::Label h1803 = it1802.label;
          const zf::S t1804 = it1802.target;
          zf::S s1807;
          {
            zf::Acc acc1811(st);
            for (zf::Arcs it1808(st, t1804); it1808.next();) {
              rt.tick();
              const zf::Label h1809 = it1808.label;
              const zf::S t1810 = it1808.target;
              zf::S s1813;
              {
                zf::Acc acc1817(st);
                for (zf::Arcs it1814(st, t1810); it1814.next();) {
                  rt.tick();
                  const zf::Label h1815 = it1814.label;
                  const zf::S t1816 = it1814.target;
                  zf::S s1819;
                  {
                    zf::Acc acc1823(st);
                    for (zf::Arcs it1820(st, t1816); it1820.next();) {
                      rt.tick();
                      const zf::Label h1821 = it1820.label;
                      const zf::S t1822 = it1820.target;
                      zf::S s1825;
                      {
                        zf::Acc acc1829(st);
                        for (zf::Arcs it1826(st, t1822); it1826.next();) {
                          rt.tick();
                          const zf::Label h1827 = it1826.label;
                          const zf::S t1828 = it1826.target;
                          zf::S s1831;
                          {
                            zf::Acc acc1835(st);
                            for (zf::Arcs it1832(st, t1828); it1832.next();) {
                              rt.tick();
                              const zf::Label h1833 = it1832.label;
                              const zf::S t1834 = it1832.target;
                              zf::S s1837;
                              {
                                zf::Acc acc1841(st);
                                for (zf::Arcs it1838(st, t1834); it1838.next();) {
                                  rt.tick();
                                  const zf::Label h1839 = it1838.label;
                                  const zf::S t1840 = it1838.target;
                                  const zf::S s1843 = r22(rt, K0, t1840);
                                  const zf::S s1847 = zf::has_groups(st, t1840) ? s1846 : zf::kEmpty;
                                  const zf::S r1842 = zf::mat(st, zf::uni(zf::base(s1843), zf::base(s1847)));
                                  acc1841.add(r1842);
                                }
                                s1837 = acc1841.done();
                              }
                              const zf::S r1836 = s1837;
                              acc1835.add(r1836);
                            }
                            s1831 = acc1835.done();
                          }
                          const zf::S r1830 = s1831;
                          acc1829.add(r1830);
                        }
                        s1825 = acc1829.done();
                      }
                      const zf::S r1824 = s1825;
                      acc1823.add(r1824);
                    }
                    s1819 = acc1823.done();
                  }
                  const zf::S r1818 = s1819;
                  acc1817.add(r1818);
                }
                s1813 = acc1817.done();
              }
              const zf::S r1812 = s1813;
              acc1811.add(r1812);
            }
            s1807 = acc1811.done();
          }
          const zf::S r1806 = s1807;
          acc1805.add(r1806);
        }
        s1801 = acc1805.done();
      }
      const zf::S r1800 = s1801;
      acc1799.add(r1800);
    }
    s1794 = acc1799.done();
  }
  const zf::S s1849 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1848;
  {
    zf::Acc acc1853(st);
    for (zf::Arcs it1850(st, s1849); it1850.next();) {
      rt.tick();
      const zf::Label h1851 = it1850.label;
      const zf::S t1852 = it1850.target;
      const zf::Path hp1897 = zf::Path::one(h1851);
      zf::S s1855;
      {
        zf::Acc acc1859(st);
        for (zf::Arcs it1856(st, t1852); it1856.next();) {
          rt.tick();
          const zf::Label h1857 = it1856.label;
          const zf::S t1858 = it1856.target;
          const zf::Path hp1898 = zf::Path::one(h1857);
          const zf::Path p1899 = zf::Path::cat(hp1897, hp1898);
          zf::S s1861;
          {
            zf::Acc acc1865(st);
            for (zf::Arcs it1862(st, t1858); it1862.next();) {
              rt.tick();
              const zf::Label h1863 = it1862.label;
              const zf::S t1864 = it1862.target;
              const zf::Path hp1900 = zf::Path::one(h1863);
              const zf::Path p1901 = zf::Path::cat(p1899, hp1900);
              zf::S s1867;
              {
                zf::Acc acc1871(st);
                for (zf::Arcs it1868(st, t1864); it1868.next();) {
                  rt.tick();
                  const zf::Label h1869 = it1868.label;
                  const zf::S t1870 = it1868.target;
                  const zf::Path hp1902 = zf::Path::one(h1869);
                  const zf::Path p1903 = zf::Path::cat(p1901, hp1902);
                  zf::S s1873;
                  {
                    zf::Acc acc1877(st);
                    for (zf::Arcs it1874(st, t1870); it1874.next();) {
                      rt.tick();
                      const zf::Label h1875 = it1874.label;
                      const zf::S t1876 = it1874.target;
                      const zf::Path hp1904 = zf::Path::one(h1875);
                      const zf::Path p1905 = zf::Path::cat(p1903, hp1904);
                      zf::S s1879;
                      {
                        zf::Acc acc1883(st);
                        for (zf::Arcs it1880(st, t1876); it1880.next();) {
                          rt.tick();
                          const zf::Label h1881 = it1880.label;
                          const zf::S t1882 = it1880.target;
                          const zf::Path hp1906 = zf::Path::one(h1881);
                          const zf::Path p1907 = zf::Path::cat(p1905, hp1906);
                          zf::S s1885;
                          {
                            zf::Acc acc1889(st);
                            for (zf::Arcs it1886(st, t1882); it1886.next();) {
                              rt.tick();
                              const zf::Label h1887 = it1886.label;
                              const zf::S t1888 = it1886.target;
                              const zf::Path hp1908 = zf::Path::one(h1887);
                              const zf::Path p1909 = zf::Path::cat(p1907, hp1908);
                              zf::S s1891;
                              {
                                zf::Acc acc1895(st);
                                for (zf::Arcs it1892(st, t1888); it1892.next();) {
                                  rt.tick();
                                  const zf::Label h1893 = it1892.label;
                                  const zf::S t1894 = it1892.target;
                                  const zf::Path hp1910 = zf::Path::one(h1893);
                                  const zf::Path p1911 = zf::Path::cat(p1909, hp1910);
                                  const zf::Path p1912 = zf::Path::cat(a0, p1911);
                                  const zf::S s1913 = r16(rt, p1912, a1, t1894, b1);
                                  const zf::S r1896 = s1913;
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
                  const zf::S r1872 = s1873;
                  acc1871.add(r1872);
                }
                s1867 = acc1871.done();
              }
              const zf::S r1866 = s1867;
              acc1865.add(r1866);
            }
            s1861 = acc1865.done();
          }
          const zf::S r1860 = s1861;
          acc1859.add(r1860);
        }
        s1855 = acc1859.done();
      }
      const zf::S r1854 = s1855;
      acc1853.add(r1854);
    }
    s1848 = acc1853.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1794), zf::base(s1848)));
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1915 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s1914;
  {
    zf::Acc acc1919(st);
    for (zf::Arcs it1916(st, s1915); it1916.next();) {
      rt.tick();
      const zf::Label h1917 = it1916.label;
      const zf::S t1918 = it1916.target;
      const zf::Path p1964 = zf::Path::cat(a0, K1);
      const zf::Path p1965 = zf::Path::cat(K2, p1964);
      const zf::S s1966 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p1965)));
      zf::S s1921;
      {
        zf::Acc acc1925(st);
        for (zf::Arcs it1922(st, t1918); it1922.next();) {
          rt.tick();
          const zf::Label h1923 = it1922.label;
          const zf::S t1924 = it1922.target;
          zf::S s1927;
          {
            zf::Acc acc1931(st);
            for (zf::Arcs it1928(st, t1924); it1928.next();) {
              rt.tick();
              const zf::Label h1929 = it1928.label;
              const zf::S t1930 = it1928.target;
              zf::S s1933;
              {
                zf::Acc acc1937(st);
                for (zf::Arcs it1934(st, t1930); it1934.next();) {
                  rt.tick();
                  const zf::Label h1935 = it1934.label;
                  const zf::S t1936 = it1934.target;
                  zf::S s1939;
                  {
                    zf::Acc acc1943(st);
                    for (zf::Arcs it1940(st, t1936); it1940.next();) {
                      rt.tick();
                      const zf::Label h1941 = it1940.label;
                      const zf::S t1942 = it1940.target;
                      zf::S s1945;
                      {
                        zf::Acc acc1949(st);
                        for (zf::Arcs it1946(st, t1942); it1946.next();) {
                          rt.tick();
                          const zf::Label h1947 = it1946.label;
                          const zf::S t1948 = it1946.target;
                          zf::S s1951;
                          {
                            zf::Acc acc1955(st);
                            for (zf::Arcs it1952(st, t1948); it1952.next();) {
                              rt.tick();
                              const zf::Label h1953 = it1952.label;
                              const zf::S t1954 = it1952.target;
                              zf::S s1957;
                              {
                                zf::Acc acc1961(st);
                                for (zf::Arcs it1958(st, t1954); it1958.next();) {
                                  rt.tick();
                                  const zf::Label h1959 = it1958.label;
                                  const zf::S t1960 = it1958.target;
                                  const zf::S s1963 = r23(rt, K0, t1960);
                                  const zf::S s1967 = zf::has_groups(st, t1960) ? s1966 : zf::kEmpty;
                                  const zf::S r1962 = zf::mat(st, zf::uni(zf::base(s1963), zf::base(s1967)));
                                  acc1961.add(r1962);
                                }
                                s1957 = acc1961.done();
                              }
                              const zf::S r1956 = s1957;
                              acc1955.add(r1956);
                            }
                            s1951 = acc1955.done();
                          }
                          const zf::S r1950 = s1951;
                          acc1949.add(r1950);
                        }
                        s1945 = acc1949.done();
                      }
                      const zf::S r1944 = s1945;
                      acc1943.add(r1944);
                    }
                    s1939 = acc1943.done();
                  }
                  const zf::S r1938 = s1939;
                  acc1937.add(r1938);
                }
                s1933 = acc1937.done();
              }
              const zf::S r1932 = s1933;
              acc1931.add(r1932);
            }
            s1927 = acc1931.done();
          }
          const zf::S r1926 = s1927;
          acc1925.add(r1926);
        }
        s1921 = acc1925.done();
      }
      const zf::S r1920 = s1921;
      acc1919.add(r1920);
    }
    s1914 = acc1919.done();
  }
  const zf::S s1969 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s1968;
  {
    zf::Acc acc1973(st);
    for (zf::Arcs it1970(st, s1969); it1970.next();) {
      rt.tick();
      const zf::Label h1971 = it1970.label;
      const zf::S t1972 = it1970.target;
      const zf::Path hp2017 = zf::Path::one(h1971);
      zf::S s1975;
      {
        zf::Acc acc1979(st);
        for (zf::Arcs it1976(st, t1972); it1976.next();) {
          rt.tick();
          const zf::Label h1977 = it1976.label;
          const zf::S t1978 = it1976.target;
          const zf::Path hp2018 = zf::Path::one(h1977);
          const zf::Path p2019 = zf::Path::cat(hp2017, hp2018);
          zf::S s1981;
          {
            zf::Acc acc1985(st);
            for (zf::Arcs it1982(st, t1978); it1982.next();) {
              rt.tick();
              const zf::Label h1983 = it1982.label;
              const zf::S t1984 = it1982.target;
              const zf::Path hp2020 = zf::Path::one(h1983);
              const zf::Path p2021 = zf::Path::cat(p2019, hp2020);
              zf::S s1987;
              {
                zf::Acc acc1991(st);
                for (zf::Arcs it1988(st, t1984); it1988.next();) {
                  rt.tick();
                  const zf::Label h1989 = it1988.label;
                  const zf::S t1990 = it1988.target;
                  const zf::Path hp2022 = zf::Path::one(h1989);
                  const zf::Path p2023 = zf::Path::cat(p2021, hp2022);
                  zf::S s1993;
                  {
                    zf::Acc acc1997(st);
                    for (zf::Arcs it1994(st, t1990); it1994.next();) {
                      rt.tick();
                      const zf::Label h1995 = it1994.label;
                      const zf::S t1996 = it1994.target;
                      const zf::Path hp2024 = zf::Path::one(h1995);
                      const zf::Path p2025 = zf::Path::cat(p2023, hp2024);
                      zf::S s1999;
                      {
                        zf::Acc acc2003(st);
                        for (zf::Arcs it2000(st, t1996); it2000.next();) {
                          rt.tick();
                          const zf::Label h2001 = it2000.label;
                          const zf::S t2002 = it2000.target;
                          const zf::Path hp2026 = zf::Path::one(h2001);
                          const zf::Path p2027 = zf::Path::cat(p2025, hp2026);
                          zf::S s2005;
                          {
                            zf::Acc acc2009(st);
                            for (zf::Arcs it2006(st, t2002); it2006.next();) {
                              rt.tick();
                              const zf::Label h2007 = it2006.label;
                              const zf::S t2008 = it2006.target;
                              const zf::Path hp2028 = zf::Path::one(h2007);
                              const zf::Path p2029 = zf::Path::cat(p2027, hp2028);
                              zf::S s2011;
                              {
                                zf::Acc acc2015(st);
                                for (zf::Arcs it2012(st, t2008); it2012.next();) {
                                  rt.tick();
                                  const zf::Label h2013 = it2012.label;
                                  const zf::S t2014 = it2012.target;
                                  const zf::Path hp2030 = zf::Path::one(h2013);
                                  const zf::Path p2031 = zf::Path::cat(p2029, hp2030);
                                  const zf::Path p2032 = zf::Path::cat(a0, p2031);
                                  const zf::S s2033 = r17(rt, p2032, a1, t2014, b1);
                                  const zf::S r2016 = s2033;
                                  acc2015.add(r2016);
                                }
                                s2011 = acc2015.done();
                              }
                              const zf::S r2010 = s2011;
                              acc2009.add(r2010);
                            }
                            s2005 = acc2009.done();
                          }
                          const zf::S r2004 = s2005;
                          acc2003.add(r2004);
                        }
                        s1999 = acc2003.done();
                      }
                      const zf::S r1998 = s1999;
                      acc1997.add(r1998);
                    }
                    s1993 = acc1997.done();
                  }
                  const zf::S r1992 = s1993;
                  acc1991.add(r1992);
                }
                s1987 = acc1991.done();
              }
              const zf::S r1986 = s1987;
              acc1985.add(r1986);
            }
            s1981 = acc1985.done();
          }
          const zf::S r1980 = s1981;
          acc1979.add(r1980);
        }
        s1975 = acc1979.done();
      }
      const zf::S r1974 = s1975;
      acc1973.add(r1974);
    }
    s1968 = acc1973.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1914), zf::base(s1968)));
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2035 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s2034;
  {
    zf::Acc acc2039(st);
    for (zf::Arcs it2036(st, s2035); it2036.next();) {
      rt.tick();
      const zf::Label h2037 = it2036.label;
      const zf::S t2038 = it2036.target;
      const zf::Path p2084 = zf::Path::cat(a0, K1);
      zf::S s2041;
      {
        zf::Acc acc2045(st);
        for (zf::Arcs it2042(st, t2038); it2042.next();) {
          rt.tick();
          const zf::Label h2043 = it2042.label;
          const zf::S t2044 = it2042.target;
          zf::S s2047;
          {
            zf::Acc acc2051(st);
            for (zf::Arcs it2048(st, t2044); it2048.next();) {
              rt.tick();
              const zf::Label h2049 = it2048.label;
              const zf::S t2050 = it2048.target;
              zf::S s2053;
              {
                zf::Acc acc2057(st);
                for (zf::Arcs it2054(st, t2050); it2054.next();) {
                  rt.tick();
                  const zf::Label h2055 = it2054.label;
                  const zf::S t2056 = it2054.target;
                  zf::S s2059;
                  {
                    zf::Acc acc2063(st);
                    for (zf::Arcs it2060(st, t2056); it2060.next();) {
                      rt.tick();
                      const zf::Label h2061 = it2060.label;
                      const zf::S t2062 = it2060.target;
                      zf::S s2065;
                      {
                        zf::Acc acc2069(st);
                        for (zf::Arcs it2066(st, t2062); it2066.next();) {
                          rt.tick();
                          const zf::Label h2067 = it2066.label;
                          const zf::S t2068 = it2066.target;
                          zf::S s2071;
                          {
                            zf::Acc acc2075(st);
                            for (zf::Arcs it2072(st, t2068); it2072.next();) {
                              rt.tick();
                              const zf::Label h2073 = it2072.label;
                              const zf::S t2074 = it2072.target;
                              zf::S s2077;
                              {
                                zf::Acc acc2081(st);
                                for (zf::Arcs it2078(st, t2074); it2078.next();) {
                                  rt.tick();
                                  const zf::Label h2079 = it2078.label;
                                  const zf::S t2080 = it2078.target;
                                  const zf::S s2083 = st.unwrap(t2080, a1);
                                  const zf::S r2082 = zf::mat(st, zf::wrap(zf::base(s2083), p2084));
                                  acc2081.add(r2082);
                                }
                                s2077 = acc2081.done();
                              }
                              const zf::S r2076 = s2077;
                              acc2075.add(r2076);
                            }
                            s2071 = acc2075.done();
                          }
                          const zf::S r2070 = s2071;
                          acc2069.add(r2070);
                        }
                        s2065 = acc2069.done();
                      }
                      const zf::S r2064 = s2065;
                      acc2063.add(r2064);
                    }
                    s2059 = acc2063.done();
                  }
                  const zf::S r2058 = s2059;
                  acc2057.add(r2058);
                }
                s2053 = acc2057.done();
              }
              const zf::S r2052 = s2053;
              acc2051.add(r2052);
            }
            s2047 = acc2051.done();
          }
          const zf::S r2046 = s2047;
          acc2045.add(r2046);
        }
        s2041 = acc2045.done();
      }
      const zf::S r2040 = s2041;
      acc2039.add(r2040);
    }
    s2034 = acc2039.done();
  }
  const zf::S s2086 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s2085;
  {
    zf::Acc acc2090(st);
    for (zf::Arcs it2087(st, s2086); it2087.next();) {
      rt.tick();
      const zf::Label h2088 = it2087.label;
      const zf::S t2089 = it2087.target;
      const zf::Path hp2134 = zf::Path::one(h2088);
      zf::S s2092;
      {
        zf::Acc acc2096(st);
        for (zf::Arcs it2093(st, t2089); it2093.next();) {
          rt.tick();
          const zf::Label h2094 = it2093.label;
          const zf::S t2095 = it2093.target;
          const zf::Path hp2135 = zf::Path::one(h2094);
          const zf::Path p2136 = zf::Path::cat(hp2134, hp2135);
          zf::S s2098;
          {
            zf::Acc acc2102(st);
            for (zf::Arcs it2099(st, t2095); it2099.next();) {
              rt.tick();
              const zf::Label h2100 = it2099.label;
              const zf::S t2101 = it2099.target;
              const zf::Path hp2137 = zf::Path::one(h2100);
              const zf::Path p2138 = zf::Path::cat(p2136, hp2137);
              zf::S s2104;
              {
                zf::Acc acc2108(st);
                for (zf::Arcs it2105(st, t2101); it2105.next();) {
                  rt.tick();
                  const zf::Label h2106 = it2105.label;
                  const zf::S t2107 = it2105.target;
                  const zf::Path hp2139 = zf::Path::one(h2106);
                  const zf::Path p2140 = zf::Path::cat(p2138, hp2139);
                  zf::S s2110;
                  {
                    zf::Acc acc2114(st);
                    for (zf::Arcs it2111(st, t2107); it2111.next();) {
                      rt.tick();
                      const zf::Label h2112 = it2111.label;
                      const zf::S t2113 = it2111.target;
                      const zf::Path hp2141 = zf::Path::one(h2112);
                      const zf::Path p2142 = zf::Path::cat(p2140, hp2141);
                      zf::S s2116;
                      {
                        zf::Acc acc2120(st);
                        for (zf::Arcs it2117(st, t2113); it2117.next();) {
                          rt.tick();
                          const zf::Label h2118 = it2117.label;
                          const zf::S t2119 = it2117.target;
                          const zf::Path hp2143 = zf::Path::one(h2118);
                          const zf::Path p2144 = zf::Path::cat(p2142, hp2143);
                          zf::S s2122;
                          {
                            zf::Acc acc2126(st);
                            for (zf::Arcs it2123(st, t2119); it2123.next();) {
                              rt.tick();
                              const zf::Label h2124 = it2123.label;
                              const zf::S t2125 = it2123.target;
                              const zf::Path hp2145 = zf::Path::one(h2124);
                              const zf::Path p2146 = zf::Path::cat(p2144, hp2145);
                              zf::S s2128;
                              {
                                zf::Acc acc2132(st);
                                for (zf::Arcs it2129(st, t2125); it2129.next();) {
                                  rt.tick();
                                  const zf::Label h2130 = it2129.label;
                                  const zf::S t2131 = it2129.target;
                                  const zf::Path hp2147 = zf::Path::one(h2130);
                                  const zf::Path p2148 = zf::Path::cat(p2146, hp2147);
                                  const zf::Path p2149 = zf::Path::cat(a0, p2148);
                                  const zf::S s2150 = r18(rt, p2149, a1, t2131);
                                  const zf::S r2133 = s2150;
                                  acc2132.add(r2133);
                                }
                                s2128 = acc2132.done();
                              }
                              const zf::S r2127 = s2128;
                              acc2126.add(r2127);
                            }
                            s2122 = acc2126.done();
                          }
                          const zf::S r2121 = s2122;
                          acc2120.add(r2121);
                        }
                        s2116 = acc2120.done();
                      }
                      const zf::S r2115 = s2116;
                      acc2114.add(r2115);
                    }
                    s2110 = acc2114.done();
                  }
                  const zf::S r2109 = s2110;
                  acc2108.add(r2109);
                }
                s2104 = acc2108.done();
              }
              const zf::S r2103 = s2104;
              acc2102.add(r2103);
            }
            s2098 = acc2102.done();
          }
          const zf::S r2097 = s2098;
          acc2096.add(r2097);
        }
        s2092 = acc2096.done();
      }
      const zf::S r2091 = s2092;
      acc2090.add(r2091);
    }
    s2085 = acc2090.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2034), zf::base(s2085)));
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2151 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s2152 = zf::kEmpty;
  if (zf::has_groups(st, s2151)) {
    const zf::Path p2153 = zf::Path::cat(a0, K1);
    const zf::S s2154 = zf::mat(st, zf::single(st, p2153));
    s2152 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s2154), zf::base(L2)), b2)), zf::mat(st, zf::cat(zf::inter(zf::base(s2154), zf::base(L3)), b3)), zf::mat(st, zf::cat(zf::inter(zf::base(s2154), zf::base(L4)), b4)), zf::mat(st, zf::cat(zf::inter(zf::base(s2154), zf::base(L5)), b5))}));
  }
  const zf::S s2156 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s2155;
  {
    zf::Acc acc2160(st);
    for (zf::Arcs it2157(st, s2156); it2157.next();) {
      rt.tick();
      const zf::Label h2158 = it2157.label;
      const zf::S t2159 = it2157.target;
      const zf::Path hp2204 = zf::Path::one(h2158);
      zf::S s2162;
      {
        zf::Acc acc2166(st);
        for (zf::Arcs it2163(st, t2159); it2163.next();) {
          rt.tick();
          const zf::Label h2164 = it2163.label;
          const zf::S t2165 = it2163.target;
          const zf::Path hp2205 = zf::Path::one(h2164);
          const zf::Path p2206 = zf::Path::cat(hp2204, hp2205);
          zf::S s2168;
          {
            zf::Acc acc2172(st);
            for (zf::Arcs it2169(st, t2165); it2169.next();) {
              rt.tick();
              const zf::Label h2170 = it2169.label;
              const zf::S t2171 = it2169.target;
              const zf::Path hp2207 = zf::Path::one(h2170);
              const zf::Path p2208 = zf::Path::cat(p2206, hp2207);
              zf::S s2174;
              {
                zf::Acc acc2178(st);
                for (zf::Arcs it2175(st, t2171); it2175.next();) {
                  rt.tick();
                  const zf::Label h2176 = it2175.label;
                  const zf::S t2177 = it2175.target;
                  const zf::Path hp2209 = zf::Path::one(h2176);
                  const zf::Path p2210 = zf::Path::cat(p2208, hp2209);
                  zf::S s2180;
                  {
                    zf::Acc acc2184(st);
                    for (zf::Arcs it2181(st, t2177); it2181.next();) {
                      rt.tick();
                      const zf::Label h2182 = it2181.label;
                      const zf::S t2183 = it2181.target;
                      const zf::Path hp2211 = zf::Path::one(h2182);
                      const zf::Path p2212 = zf::Path::cat(p2210, hp2211);
                      zf::S s2186;
                      {
                        zf::Acc acc2190(st);
                        for (zf::Arcs it2187(st, t2183); it2187.next();) {
                          rt.tick();
                          const zf::Label h2188 = it2187.label;
                          const zf::S t2189 = it2187.target;
                          const zf::Path hp2213 = zf::Path::one(h2188);
                          const zf::Path p2214 = zf::Path::cat(p2212, hp2213);
                          zf::S s2192;
                          {
                            zf::Acc acc2196(st);
                            for (zf::Arcs it2193(st, t2189); it2193.next();) {
                              rt.tick();
                              const zf::Label h2194 = it2193.label;
                              const zf::S t2195 = it2193.target;
                              const zf::Path hp2215 = zf::Path::one(h2194);
                              const zf::Path p2216 = zf::Path::cat(p2214, hp2215);
                              zf::S s2198;
                              {
                                zf::Acc acc2202(st);
                                for (zf::Arcs it2199(st, t2195); it2199.next();) {
                                  rt.tick();
                                  const zf::Label h2200 = it2199.label;
                                  const zf::S t2201 = it2199.target;
                                  const zf::Path hp2217 = zf::Path::one(h2200);
                                  const zf::Path p2218 = zf::Path::cat(p2216, hp2217);
                                  const zf::Path p2219 = zf::Path::cat(a0, p2218);
                                  const zf::S s2220 = r19(rt, p2219, t2201, b1, b2, b3, b4, b5);
                                  const zf::S r2203 = s2220;
                                  acc2202.add(r2203);
                                }
                                s2198 = acc2202.done();
                              }
                              const zf::S r2197 = s2198;
                              acc2196.add(r2197);
                            }
                            s2192 = acc2196.done();
                          }
                          const zf::S r2191 = s2192;
                          acc2190.add(r2191);
                        }
                        s2186 = acc2190.done();
                      }
                      const zf::S r2185 = s2186;
                      acc2184.add(r2185);
                    }
                    s2180 = acc2184.done();
                  }
                  const zf::S r2179 = s2180;
                  acc2178.add(r2179);
                }
                s2174 = acc2178.done();
              }
              const zf::S r2173 = s2174;
              acc2172.add(r2173);
            }
            s2168 = acc2172.done();
          }
          const zf::S r2167 = s2168;
          acc2166.add(r2167);
        }
        s2162 = acc2166.done();
      }
      const zf::S r2161 = s2162;
      acc2160.add(r2161);
    }
    s2155 = acc2160.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2152), zf::base(s2155)));
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2221 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s2222 = zf::kEmpty;
  if (zf::has_groups(st, s2221)) {
    const zf::Path p2223 = zf::Path::cat(a0, K1);
    const zf::Path p2224 = zf::Path::cat(K5, p2223);
    s2222 = zf::mat(st, zf::single(st, p2224));
  }
  const zf::S s2226 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s2225;
  {
    zf::Acc acc2230(st);
    for (zf::Arcs it2227(st, s2226); it2227.next();) {
      rt.tick();
      const zf::Label h2228 = it2227.label;
      const zf::S t2229 = it2227.target;
      const zf::Path hp2274 = zf::Path::one(h2228);
      zf::S s2232;
      {
        zf::Acc acc2236(st);
        for (zf::Arcs it2233(st, t2229); it2233.next();) {
          rt.tick();
          const zf::Label h2234 = it2233.label;
          const zf::S t2235 = it2233.target;
          const zf::Path hp2275 = zf::Path::one(h2234);
          const zf::Path p2276 = zf::Path::cat(hp2274, hp2275);
          zf::S s2238;
          {
            zf::Acc acc2242(st);
            for (zf::Arcs it2239(st, t2235); it2239.next();) {
              rt.tick();
              const zf::Label h2240 = it2239.label;
              const zf::S t2241 = it2239.target;
              const zf::Path hp2277 = zf::Path::one(h2240);
              const zf::Path p2278 = zf::Path::cat(p2276, hp2277);
              zf::S s2244;
              {
                zf::Acc acc2248(st);
                for (zf::Arcs it2245(st, t2241); it2245.next();) {
                  rt.tick();
                  const zf::Label h2246 = it2245.label;
                  const zf::S t2247 = it2245.target;
                  const zf::Path hp2279 = zf::Path::one(h2246);
                  const zf::Path p2280 = zf::Path::cat(p2278, hp2279);
                  zf::S s2250;
                  {
                    zf::Acc acc2254(st);
                    for (zf::Arcs it2251(st, t2247); it2251.next();) {
                      rt.tick();
                      const zf::Label h2252 = it2251.label;
                      const zf::S t2253 = it2251.target;
                      const zf::Path hp2281 = zf::Path::one(h2252);
                      const zf::Path p2282 = zf::Path::cat(p2280, hp2281);
                      zf::S s2256;
                      {
                        zf::Acc acc2260(st);
                        for (zf::Arcs it2257(st, t2253); it2257.next();) {
                          rt.tick();
                          const zf::Label h2258 = it2257.label;
                          const zf::S t2259 = it2257.target;
                          const zf::Path hp2283 = zf::Path::one(h2258);
                          const zf::Path p2284 = zf::Path::cat(p2282, hp2283);
                          zf::S s2262;
                          {
                            zf::Acc acc2266(st);
                            for (zf::Arcs it2263(st, t2259); it2263.next();) {
                              rt.tick();
                              const zf::Label h2264 = it2263.label;
                              const zf::S t2265 = it2263.target;
                              const zf::Path hp2285 = zf::Path::one(h2264);
                              const zf::Path p2286 = zf::Path::cat(p2284, hp2285);
                              zf::S s2268;
                              {
                                zf::Acc acc2272(st);
                                for (zf::Arcs it2269(st, t2265); it2269.next();) {
                                  rt.tick();
                                  const zf::Label h2270 = it2269.label;
                                  const zf::S t2271 = it2269.target;
                                  const zf::Path hp2287 = zf::Path::one(h2270);
                                  const zf::Path p2288 = zf::Path::cat(p2286, hp2287);
                                  const zf::Path p2289 = zf::Path::cat(a0, p2288);
                                  const zf::S s2290 = r20(rt, p2289, t2271);
                                  const zf::S r2273 = s2290;
                                  acc2272.add(r2273);
                                }
                                s2268 = acc2272.done();
                              }
                              const zf::S r2267 = s2268;
                              acc2266.add(r2267);
                            }
                            s2262 = acc2266.done();
                          }
                          const zf::S r2261 = s2262;
                          acc2260.add(r2261);
                        }
                        s2256 = acc2260.done();
                      }
                      const zf::S r2255 = s2256;
                      acc2254.add(r2255);
                    }
                    s2250 = acc2254.done();
                  }
                  const zf::S r2249 = s2250;
                  acc2248.add(r2249);
                }
                s2244 = acc2248.done();
              }
              const zf::S r2243 = s2244;
              acc2242.add(r2243);
            }
            s2238 = acc2242.done();
          }
          const zf::S r2237 = s2238;
          acc2236.add(r2237);
        }
        s2232 = acc2236.done();
      }
      const zf::S r2231 = s2232;
      acc2230.add(r2231);
    }
    s2225 = acc2230.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2222), zf::base(s2225)));
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2291 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s2292 = zf::kEmpty;
  if (zf::has_groups(st, s2291)) {
    const zf::Path p2293 = zf::Path::cat(a0, K1);
    const zf::Path p2294 = zf::Path::cat(K5, p2293);
    s2292 = zf::mat(st, zf::single(st, p2294));
  }
  const zf::S s2296 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s2295;
  {
    zf::Acc acc2300(st);
    for (zf::Arcs it2297(st, s2296); it2297.next();) {
      rt.tick();
      const zf::Label h2298 = it2297.label;
      const zf::S t2299 = it2297.target;
      const zf::Path hp2344 = zf::Path::one(h2298);
      zf::S s2302;
      {
        zf::Acc acc2306(st);
        for (zf::Arcs it2303(st, t2299); it2303.next();) {
          rt.tick();
          const zf::Label h2304 = it2303.label;
          const zf::S t2305 = it2303.target;
          const zf::Path hp2345 = zf::Path::one(h2304);
          const zf::Path p2346 = zf::Path::cat(hp2344, hp2345);
          zf::S s2308;
          {
            zf::Acc acc2312(st);
            for (zf::Arcs it2309(st, t2305); it2309.next();) {
              rt.tick();
              const zf::Label h2310 = it2309.label;
              const zf::S t2311 = it2309.target;
              const zf::Path hp2347 = zf::Path::one(h2310);
              const zf::Path p2348 = zf::Path::cat(p2346, hp2347);
              zf::S s2314;
              {
                zf::Acc acc2318(st);
                for (zf::Arcs it2315(st, t2311); it2315.next();) {
                  rt.tick();
                  const zf::Label h2316 = it2315.label;
                  const zf::S t2317 = it2315.target;
                  const zf::Path hp2349 = zf::Path::one(h2316);
                  const zf::Path p2350 = zf::Path::cat(p2348, hp2349);
                  zf::S s2320;
                  {
                    zf::Acc acc2324(st);
                    for (zf::Arcs it2321(st, t2317); it2321.next();) {
                      rt.tick();
                      const zf::Label h2322 = it2321.label;
                      const zf::S t2323 = it2321.target;
                      const zf::Path hp2351 = zf::Path::one(h2322);
                      const zf::Path p2352 = zf::Path::cat(p2350, hp2351);
                      zf::S s2326;
                      {
                        zf::Acc acc2330(st);
                        for (zf::Arcs it2327(st, t2323); it2327.next();) {
                          rt.tick();
                          const zf::Label h2328 = it2327.label;
                          const zf::S t2329 = it2327.target;
                          const zf::Path hp2353 = zf::Path::one(h2328);
                          const zf::Path p2354 = zf::Path::cat(p2352, hp2353);
                          zf::S s2332;
                          {
                            zf::Acc acc2336(st);
                            for (zf::Arcs it2333(st, t2329); it2333.next();) {
                              rt.tick();
                              const zf::Label h2334 = it2333.label;
                              const zf::S t2335 = it2333.target;
                              const zf::Path hp2355 = zf::Path::one(h2334);
                              const zf::Path p2356 = zf::Path::cat(p2354, hp2355);
                              zf::S s2338;
                              {
                                zf::Acc acc2342(st);
                                for (zf::Arcs it2339(st, t2335); it2339.next();) {
                                  rt.tick();
                                  const zf::Label h2340 = it2339.label;
                                  const zf::S t2341 = it2339.target;
                                  const zf::Path hp2357 = zf::Path::one(h2340);
                                  const zf::Path p2358 = zf::Path::cat(p2356, hp2357);
                                  const zf::Path p2359 = zf::Path::cat(a0, p2358);
                                  const zf::S s2360 = r21(rt, p2359, t2341);
                                  const zf::S r2343 = s2360;
                                  acc2342.add(r2343);
                                }
                                s2338 = acc2342.done();
                              }
                              const zf::S r2337 = s2338;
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
    s2295 = acc2300.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2292), zf::base(s2295)));
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2361 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s2362 = zf::kEmpty;
  if (zf::has_groups(st, s2361)) {
    const zf::Path p2363 = zf::Path::cat(a0, K1);
    const zf::Path p2364 = zf::Path::cat(K5, p2363);
    s2362 = zf::mat(st, zf::single(st, p2364));
  }
  const zf::S s2366 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s2365;
  {
    zf::Acc acc2370(st);
    for (zf::Arcs it2367(st, s2366); it2367.next();) {
      rt.tick();
      const zf::Label h2368 = it2367.label;
      const zf::S t2369 = it2367.target;
      const zf::Path hp2414 = zf::Path::one(h2368);
      zf::S s2372;
      {
        zf::Acc acc2376(st);
        for (zf::Arcs it2373(st, t2369); it2373.next();) {
          rt.tick();
          const zf::Label h2374 = it2373.label;
          const zf::S t2375 = it2373.target;
          const zf::Path hp2415 = zf::Path::one(h2374);
          const zf::Path p2416 = zf::Path::cat(hp2414, hp2415);
          zf::S s2378;
          {
            zf::Acc acc2382(st);
            for (zf::Arcs it2379(st, t2375); it2379.next();) {
              rt.tick();
              const zf::Label h2380 = it2379.label;
              const zf::S t2381 = it2379.target;
              const zf::Path hp2417 = zf::Path::one(h2380);
              const zf::Path p2418 = zf::Path::cat(p2416, hp2417);
              zf::S s2384;
              {
                zf::Acc acc2388(st);
                for (zf::Arcs it2385(st, t2381); it2385.next();) {
                  rt.tick();
                  const zf::Label h2386 = it2385.label;
                  const zf::S t2387 = it2385.target;
                  const zf::Path hp2419 = zf::Path::one(h2386);
                  const zf::Path p2420 = zf::Path::cat(p2418, hp2419);
                  zf::S s2390;
                  {
                    zf::Acc acc2394(st);
                    for (zf::Arcs it2391(st, t2387); it2391.next();) {
                      rt.tick();
                      const zf::Label h2392 = it2391.label;
                      const zf::S t2393 = it2391.target;
                      const zf::Path hp2421 = zf::Path::one(h2392);
                      const zf::Path p2422 = zf::Path::cat(p2420, hp2421);
                      zf::S s2396;
                      {
                        zf::Acc acc2400(st);
                        for (zf::Arcs it2397(st, t2393); it2397.next();) {
                          rt.tick();
                          const zf::Label h2398 = it2397.label;
                          const zf::S t2399 = it2397.target;
                          const zf::Path hp2423 = zf::Path::one(h2398);
                          const zf::Path p2424 = zf::Path::cat(p2422, hp2423);
                          zf::S s2402;
                          {
                            zf::Acc acc2406(st);
                            for (zf::Arcs it2403(st, t2399); it2403.next();) {
                              rt.tick();
                              const zf::Label h2404 = it2403.label;
                              const zf::S t2405 = it2403.target;
                              const zf::Path hp2425 = zf::Path::one(h2404);
                              const zf::Path p2426 = zf::Path::cat(p2424, hp2425);
                              zf::S s2408;
                              {
                                zf::Acc acc2412(st);
                                for (zf::Arcs it2409(st, t2405); it2409.next();) {
                                  rt.tick();
                                  const zf::Label h2410 = it2409.label;
                                  const zf::S t2411 = it2409.target;
                                  const zf::Path hp2427 = zf::Path::one(h2410);
                                  const zf::Path p2428 = zf::Path::cat(p2426, hp2427);
                                  const zf::Path p2429 = zf::Path::cat(a0, p2428);
                                  const zf::S s2430 = r22(rt, p2429, t2411);
                                  const zf::S r2413 = s2430;
                                  acc2412.add(r2413);
                                }
                                s2408 = acc2412.done();
                              }
                              const zf::S r2407 = s2408;
                              acc2406.add(r2407);
                            }
                            s2402 = acc2406.done();
                          }
                          const zf::S r2401 = s2402;
                          acc2400.add(r2401);
                        }
                        s2396 = acc2400.done();
                      }
                      const zf::S r2395 = s2396;
                      acc2394.add(r2395);
                    }
                    s2390 = acc2394.done();
                  }
                  const zf::S r2389 = s2390;
                  acc2388.add(r2389);
                }
                s2384 = acc2388.done();
              }
              const zf::S r2383 = s2384;
              acc2382.add(r2383);
            }
            s2378 = acc2382.done();
          }
          const zf::S r2377 = s2378;
          acc2376.add(r2377);
        }
        s2372 = acc2376.done();
      }
      const zf::S r2371 = s2372;
      acc2370.add(r2371);
    }
    s2365 = acc2370.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2362), zf::base(s2365)));
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2431 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L1)));
  zf::S s2432 = zf::kEmpty;
  if (zf::has_groups(st, s2431)) {
    const zf::Path p2433 = zf::Path::cat(a0, K1);
    const zf::Path p2434 = zf::Path::cat(K4, p2433);
    s2432 = zf::mat(st, zf::single(st, p2434));
  }
  const zf::S s2436 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L1)));
  zf::S s2435;
  {
    zf::Acc acc2440(st);
    for (zf::Arcs it2437(st, s2436); it2437.next();) {
      rt.tick();
      const zf::Label h2438 = it2437.label;
      const zf::S t2439 = it2437.target;
      const zf::Path hp2484 = zf::Path::one(h2438);
      zf::S s2442;
      {
        zf::Acc acc2446(st);
        for (zf::Arcs it2443(st, t2439); it2443.next();) {
          rt.tick();
          const zf::Label h2444 = it2443.label;
          const zf::S t2445 = it2443.target;
          const zf::Path hp2485 = zf::Path::one(h2444);
          const zf::Path p2486 = zf::Path::cat(hp2484, hp2485);
          zf::S s2448;
          {
            zf::Acc acc2452(st);
            for (zf::Arcs it2449(st, t2445); it2449.next();) {
              rt.tick();
              const zf::Label h2450 = it2449.label;
              const zf::S t2451 = it2449.target;
              const zf::Path hp2487 = zf::Path::one(h2450);
              const zf::Path p2488 = zf::Path::cat(p2486, hp2487);
              zf::S s2454;
              {
                zf::Acc acc2458(st);
                for (zf::Arcs it2455(st, t2451); it2455.next();) {
                  rt.tick();
                  const zf::Label h2456 = it2455.label;
                  const zf::S t2457 = it2455.target;
                  const zf::Path hp2489 = zf::Path::one(h2456);
                  const zf::Path p2490 = zf::Path::cat(p2488, hp2489);
                  zf::S s2460;
                  {
                    zf::Acc acc2464(st);
                    for (zf::Arcs it2461(st, t2457); it2461.next();) {
                      rt.tick();
                      const zf::Label h2462 = it2461.label;
                      const zf::S t2463 = it2461.target;
                      const zf::Path hp2491 = zf::Path::one(h2462);
                      const zf::Path p2492 = zf::Path::cat(p2490, hp2491);
                      zf::S s2466;
                      {
                        zf::Acc acc2470(st);
                        for (zf::Arcs it2467(st, t2463); it2467.next();) {
                          rt.tick();
                          const zf::Label h2468 = it2467.label;
                          const zf::S t2469 = it2467.target;
                          const zf::Path hp2493 = zf::Path::one(h2468);
                          const zf::Path p2494 = zf::Path::cat(p2492, hp2493);
                          zf::S s2472;
                          {
                            zf::Acc acc2476(st);
                            for (zf::Arcs it2473(st, t2469); it2473.next();) {
                              rt.tick();
                              const zf::Label h2474 = it2473.label;
                              const zf::S t2475 = it2473.target;
                              const zf::Path hp2495 = zf::Path::one(h2474);
                              const zf::Path p2496 = zf::Path::cat(p2494, hp2495);
                              zf::S s2478;
                              {
                                zf::Acc acc2482(st);
                                for (zf::Arcs it2479(st, t2475); it2479.next();) {
                                  rt.tick();
                                  const zf::Label h2480 = it2479.label;
                                  const zf::S t2481 = it2479.target;
                                  const zf::Path hp2497 = zf::Path::one(h2480);
                                  const zf::Path p2498 = zf::Path::cat(p2496, hp2497);
                                  const zf::Path p2499 = zf::Path::cat(a0, p2498);
                                  const zf::S s2500 = r23(rt, p2499, t2481);
                                  const zf::S r2483 = s2500;
                                  acc2482.add(r2483);
                                }
                                s2478 = acc2482.done();
                              }
                              const zf::S r2477 = s2478;
                              acc2476.add(r2477);
                            }
                            s2472 = acc2476.done();
                          }
                          const zf::S r2471 = s2472;
                          acc2470.add(r2471);
                        }
                        s2466 = acc2470.done();
                      }
                      const zf::S r2465 = s2466;
                      acc2464.add(r2465);
                    }
                    s2460 = acc2464.done();
                  }
                  const zf::S r2459 = s2460;
                  acc2458.add(r2459);
                }
                s2454 = acc2458.done();
              }
              const zf::S r2453 = s2454;
              acc2452.add(r2453);
            }
            s2448 = acc2452.done();
          }
          const zf::S r2447 = s2448;
          acc2446.add(r2447);
        }
        s2442 = acc2446.done();
      }
      const zf::S r2441 = s2442;
      acc2440.add(r2441);
    }
    s2435 = acc2440.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2432), zf::base(s2435)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 1);
  L2 = rt.st.lit(L2d, L2e, 1);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 1);
  L5 = rt.st.lit(L5d, L5e, 1);
  L6 = rt.st.lit(L6d, L6e, 16);
  L7 = rt.st.lit(L7d, L7e, 4);
  L8 = rt.st.lit(L8d, L8e, 1);
  L9 = rt.st.lit(L9d, L9e, 1);
  L10 = rt.st.lit(L10d, L10e, 1);
  L11 = rt.st.lit(L11d, L11e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s1;
  {
    zf::S cur2 = L0;
    zf::S delta3 = L0;
    for (;;) {
      rt.tick();
      const zf::S s5 = r0(rt, K0, delta3);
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
  {"5d4f3716305efa463008", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
