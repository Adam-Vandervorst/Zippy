// cornerstone puzzle15: one BFS expansion of the 15-puzzle: n-ary iterations, `superpose`/`collapse` routines
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 7d6d8a8ab40488c5fdc7
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"frontier", 1 paths
// value: 2 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 18};
static const zf::Path K1{1, 1, 1, 25};
static const zf::Path K2{1, 1, 1, 26};
static const zf::Path K3{1, 1, 1, 27};
static const zf::Path K4{1, 1, 1, 28};
static const zf::Path K5{1, 1, 1, 29};
static const zf::Path K6{1, 1, 1, 30};
static const zf::Path K7{1, 1, 1, 31};
static const zf::Path K8{1, 1, 1, 32};
static const zf::Path K9{1, 1, 1, 19};
static const zf::Path K10{1, 1, 1, 20};
static const zf::Path K11{1, 1, 1, 21};
static const zf::Path K12{1, 1, 1, 22};
static const zf::Path K13{1, 1, 1, 24};
static const zf::Path K14{1, 1, 1, 23};
static const zf::Path K15{1, 1, 1, 17};
static const zf::Label L0d[] = {1, 1, 1, 17, 1, 1, 1, 16};
static const uint32_t L0e[] = {8};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 17};
static const uint32_t L1e[] = {4};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 18, 1, 1, 1, 16};
static const uint32_t L2e[] = {8};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 1, 18};
static const uint32_t L3e[] = {4};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 1, 1, 25, 1, 1, 1, 16};
static const uint32_t L4e[] = {8};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 1, 1, 25};
static const uint32_t L5e[] = {4};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1, 1, 1, 26, 1, 1, 1, 16};
static const uint32_t L6e[] = {8};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {1, 1, 1, 26};
static const uint32_t L7e[] = {4};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {1, 1, 1, 27, 1, 1, 1, 16};
static const uint32_t L8e[] = {8};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {1, 1, 1, 27};
static const uint32_t L9e[] = {4};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {1, 1, 1, 28, 1, 1, 1, 16};
static const uint32_t L10e[] = {8};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {1, 1, 1, 28};
static const uint32_t L11e[] = {4};
static zf::S L11 = zf::kEmpty;
static const zf::Label L12d[] = {1, 1, 1, 29, 1, 1, 1, 16};
static const uint32_t L12e[] = {8};
static zf::S L12 = zf::kEmpty;
static const zf::Label L13d[] = {1, 1, 1, 29};
static const uint32_t L13e[] = {4};
static zf::S L13 = zf::kEmpty;
static const zf::Label L14d[] = {1, 1, 1, 30, 1, 1, 1, 16};
static const uint32_t L14e[] = {8};
static zf::S L14 = zf::kEmpty;
static const zf::Label L15d[] = {1, 1, 1, 30};
static const uint32_t L15e[] = {4};
static zf::S L15 = zf::kEmpty;
static const zf::Label L16d[] = {1, 1, 1, 31, 1, 1, 1, 16};
static const uint32_t L16e[] = {8};
static zf::S L16 = zf::kEmpty;
static const zf::Label L17d[] = {1, 1, 1, 31};
static const uint32_t L17e[] = {4};
static zf::S L17 = zf::kEmpty;
static const zf::Label L18d[] = {1, 1, 1, 32, 1, 1, 1, 16};
static const uint32_t L18e[] = {8};
static zf::S L18 = zf::kEmpty;
static const zf::Label L19d[] = {1, 1, 1, 32};
static const uint32_t L19e[] = {4};
static zf::S L19 = zf::kEmpty;
static const zf::Label L20d[] = {1, 1, 1, 19, 1, 1, 1, 16};
static const uint32_t L20e[] = {8};
static zf::S L20 = zf::kEmpty;
static const zf::Label L21d[] = {1, 1, 1, 19};
static const uint32_t L21e[] = {4};
static zf::S L21 = zf::kEmpty;
static const zf::Label L22d[] = {1, 1, 1, 20, 1, 1, 1, 16};
static const uint32_t L22e[] = {8};
static zf::S L22 = zf::kEmpty;
static const zf::Label L23d[] = {1, 1, 1, 20};
static const uint32_t L23e[] = {4};
static zf::S L23 = zf::kEmpty;
static const zf::Label L24d[] = {1, 1, 1, 21, 1, 1, 1, 16};
static const uint32_t L24e[] = {8};
static zf::S L24 = zf::kEmpty;
static const zf::Label L25d[] = {1, 1, 1, 21};
static const uint32_t L25e[] = {4};
static zf::S L25 = zf::kEmpty;
static const zf::Label L26d[] = {1, 1, 1, 22, 1, 1, 1, 16};
static const uint32_t L26e[] = {8};
static zf::S L26 = zf::kEmpty;
static const zf::Label L27d[] = {1, 1, 1, 22};
static const uint32_t L27e[] = {4};
static zf::S L27 = zf::kEmpty;
static const zf::Label L28d[] = {1, 1, 1, 23, 1, 1, 1, 16};
static const uint32_t L28e[] = {8};
static zf::S L28 = zf::kEmpty;
static const zf::Label L29d[] = {1, 1, 1, 23};
static const uint32_t L29e[] = {4};
static zf::S L29 = zf::kEmpty;
static const zf::Label L30d[] = {1, 1, 1, 24, 1, 1, 1, 16};
static const uint32_t L30e[] = {8};
static zf::S L30 = zf::kEmpty;
static const zf::Label L31d[] = {1, 1, 1, 24};
static const uint32_t L31e[] = {4};
static zf::S L31 = zf::kEmpty;
static const zf::Label L32d[] = {1, 1, 1, 17, 1, 1, 1, 18, 1, 1, 1, 17, 1, 1, 1, 18, 1, 1, 1, 17, 1, 1, 1, 18, 1, 1, 1, 18, 1, 1, 1, 17, 1, 1, 1, 17, 1, 1, 1, 27, 1, 1, 1, 17, 1, 1, 1, 27, 1, 1, 1, 17, 1, 1, 1, 27, 1, 1, 1, 27, 1, 1, 1, 17, 1, 1, 1, 18, 1, 1, 1, 17, 1, 1, 1, 17, 1, 1, 1, 18, 1, 1, 1, 18, 1, 1, 1, 17, 1, 1, 1, 18, 1, 1, 1, 17, 1, 1, 1, 18, 1, 1, 1, 25, 1, 1, 1, 18, 1, 1, 1, 25, 1, 1, 1, 18, 1, 1, 1, 25, 1, 1, 1, 25, 1, 1, 1, 18, 1, 1, 1, 18, 1, 1, 1, 28, 1, 1, 1, 18, 1, 1, 1, 28, 1, 1, 1, 18, 1, 1, 1, 28, 1, 1, 1, 28, 1, 1, 1, 18, 1, 1, 1, 19, 1, 1, 1, 20, 1, 1, 1, 19, 1, 1, 1, 20, 1, 1, 1, 19, 1, 1, 1, 20, 1, 1, 1, 20, 1, 1, 1, 19, 1, 1, 1, 19, 1, 1, 1, 23, 1, 1, 1, 19, 1, 1, 1, 23, 1, 1, 1, 19, 1, 1, 1, 23, 1, 1, 1, 23, 1, 1, 1, 19, 1, 1, 1, 19, 1, 1, 1, 29, 1, 1, 1, 19, 1, 1, 1, 29, 1, 1, 1, 19, 1, 1, 1, 29, 1, 1, 1, 29, 1, 1, 1, 19, 1, 1, 1, 19, 1, 1, 1, 32, 1, 1, 1, 19, 1, 1, 1, 32, 1, 1, 1, 19, 1, 1, 1, 32, 1, 1, 1, 32, 1, 1, 1, 19, 1, 1, 1, 20, 1, 1, 1, 19, 1, 1, 1, 19, 1, 1, 1, 20, 1, 1, 1, 20, 1, 1, 1, 19, 1, 1, 1, 20, 1, 1, 1, 19, 1, 1, 1, 20, 1, 1, 1, 24, 1, 1, 1, 20, 1, 1, 1, 24, 1, 1, 1, 20, 1, 1, 1, 24, 1, 1, 1, 24, 1, 1, 1, 20, 1, 1, 1, 20, 1, 1, 1, 30, 1, 1, 1, 20, 1, 1, 1, 30, 1, 1, 1, 20, 1, 1, 1, 30, 1, 1, 1, 30, 1, 1, 1, 20, 1, 1, 1, 21, 1, 1, 1, 22, 1, 1, 1, 21, 1, 1, 1, 22, 1, 1, 1, 21, 1, 1, 1, 22, 1, 1, 1, 22, 1, 1, 1, 21, 1, 1, 1, 21, 1, 1, 1, 31, 1, 1, 1, 21, 1, 1, 1, 31, 1, 1, 1, 21, 1, 1, 1, 31, 1, 1, 1, 31, 1, 1, 1, 21, 1, 1, 1, 22, 1, 1, 1, 21, 1, 1, 1, 21, 1, 1, 1, 22, 1, 1, 1, 22, 1, 1, 1, 21, 1, 1, 1, 22, 1, 1, 1, 21, 1, 1, 1, 22, 1, 1, 1, 23, 1, 1, 1, 22, 1, 1, 1, 23, 1, 1, 1, 22, 1, 1, 1, 23, 1, 1, 1, 23, 1, 1, 1, 22, 1, 1, 1, 22, 1, 1, 1, 32, 1, 1, 1, 22, 1, 1, 1, 32, 1, 1, 1, 22, 1, 1, 1, 32, 1, 1, 1, 32, 1, 1, 1, 22, 1, 1, 1, 23, 1, 1, 1, 19, 1, 1, 1, 19, 1, 1, 1, 23, 1, 1, 1, 23, 1, 1, 1, 19, 1, 1, 1, 23, 1, 1, 1, 19, 1, 1, 1, 23, 1, 1, 1, 22, 1, 1, 1, 22, 1, 1, 1, 23, 1, 1, 1, 23, 1, 1, 1, 22, 1, 1, 1, 23, 1, 1, 1, 22, 1, 1, 1, 23, 1, 1, 1, 24, 1, 1, 1, 23, 1, 1, 1, 24, 1, 1, 1, 23, 1, 1, 1, 24, 1, 1, 1, 24, 1, 1, 1, 23, 1, 1, 1, 24, 1, 1, 1, 20, 1, 1, 1, 20, 1, 1, 1, 24, 1, 1, 1, 24, 1, 1, 1, 20, 1, 1, 1, 24, 1, 1, 1, 20, 1, 1, 1, 24, 1, 1, 1, 23, 1, 1, 1, 23, 1, 1, 1, 24, 1, 1, 1, 24, 1, 1, 1, 23, 1, 1, 1, 24, 1, 1, 1, 23, 1, 1, 1, 25, 1, 1, 1, 18, 1, 1, 1, 18, 1, 1, 1, 25, 1, 1, 1, 25, 1, 1, 1, 18, 1, 1, 1, 25, 1, 1, 1, 18, 1, 1, 1, 25, 1, 1, 1, 26, 1, 1, 1, 25, 1, 1, 1, 26, 1, 1, 1, 25, 1, 1, 1, 26, 1, 1, 1, 26, 1, 1, 1, 25, 1, 1, 1, 25, 1, 1, 1, 29, 1, 1, 1, 25, 1, 1, 1, 29, 1, 1, 1, 25, 1, 1, 1, 29, 1, 1, 1, 29, 1, 1, 1, 25, 1, 1, 1, 26, 1, 1, 1, 25, 1, 1, 1, 25, 1, 1, 1, 26, 1, 1, 1, 26, 1, 1, 1, 25, 1, 1, 1, 26, 1, 1, 1, 25, 1, 1, 1, 26, 1, 1, 1, 30, 1, 1, 1, 26, 1, 1, 1, 30, 1, 1, 1, 26, 1, 1, 1, 30, 1, 1, 1, 30, 1, 1, 1, 26, 1, 1, 1, 27, 1, 1, 1, 17, 1, 1, 1, 17, 1, 1, 1, 27, 1, 1, 1, 27, 1, 1, 1, 17, 1, 1, 1, 27, 1, 1, 1, 17, 1, 1, 1, 27, 1, 1, 1, 28, 1, 1, 1, 27, 1, 1, 1, 28, 1, 1, 1, 27, 1, 1, 1, 28, 1, 1, 1, 28, 1, 1, 1, 27, 1, 1, 1, 27, 1, 1, 1, 31, 1, 1, 1, 27, 1, 1, 1, 31, 1, 1, 1, 27, 1, 1, 1, 31, 1, 1, 1, 31, 1, 1, 1, 27, 1, 1, 1, 28, 1, 1, 1, 18, 1, 1, 1, 18, 1, 1, 1, 28, 1, 1, 1, 28, 1, 1, 1, 18, 1, 1, 1, 28, 1, 1, 1, 18, 1, 1, 1, 28, 1, 1, 1, 27, 1, 1, 1, 27, 1, 1, 1, 28, 1, 1, 1, 28, 1, 1, 1, 27, 1, 1, 1, 28, 1, 1, 1, 27, 1, 1, 1, 28, 1, 1, 1, 29, 1, 1, 1, 28, 1, 1, 1, 29, 1, 1, 1, 28, 1, 1, 1, 29, 1, 1, 1, 29, 1, 1, 1, 28, 1, 1, 1, 28, 1, 1, 1, 32, 1, 1, 1, 28, 1, 1, 1, 32, 1, 1, 1, 28, 1, 1, 1, 32, 1, 1, 1, 32, 1, 1, 1, 28, 1, 1, 1, 29, 1, 1, 1, 19, 1, 1, 1, 19, 1, 1, 1, 29, 1, 1, 1, 29, 1, 1, 1, 19, 1, 1, 1, 29, 1, 1, 1, 19, 1, 1, 1, 29, 1, 1, 1, 25, 1, 1, 1, 25, 1, 1, 1, 29, 1, 1, 1, 29, 1, 1, 1, 25, 1, 1, 1, 29, 1, 1, 1, 25, 1, 1, 1, 29, 1, 1, 1, 28, 1, 1, 1, 28, 1, 1, 1, 29, 1, 1, 1, 29, 1, 1, 1, 28, 1, 1, 1, 29, 1, 1, 1, 28, 1, 1, 1, 29, 1, 1, 1, 30, 1, 1, 1, 29, 1, 1, 1, 30, 1, 1, 1, 29, 1, 1, 1, 30, 1, 1, 1, 30, 1, 1, 1, 29, 1, 1, 1, 30, 1, 1, 1, 20, 1, 1, 1, 20, 1, 1, 1, 30, 1, 1, 1, 30, 1, 1, 1, 20, 1, 1, 1, 30, 1, 1, 1, 20, 1, 1, 1, 30, 1, 1, 1, 26, 1, 1, 1, 26, 1, 1, 1, 30, 1, 1, 1, 30, 1, 1, 1, 26, 1, 1, 1, 30, 1, 1, 1, 26, 1, 1, 1, 30, 1, 1, 1, 29, 1, 1, 1, 29, 1, 1, 1, 30, 1, 1, 1, 30, 1, 1, 1, 29, 1, 1, 1, 30, 1, 1, 1, 29, 1, 1, 1, 31, 1, 1, 1, 21, 1, 1, 1, 21, 1, 1, 1, 31, 1, 1, 1, 31, 1, 1, 1, 21, 1, 1, 1, 31, 1, 1, 1, 21, 1, 1, 1, 31, 1, 1, 1, 27, 1, 1, 1, 27, 1, 1, 1, 31, 1, 1, 1, 31, 1, 1, 1, 27, 1, 1, 1, 31, 1, 1, 1, 27, 1, 1, 1, 31, 1, 1, 1, 32, 1, 1, 1, 31, 1, 1, 1, 32, 1, 1, 1, 31, 1, 1, 1, 32, 1, 1, 1, 32, 1, 1, 1, 31, 1, 1, 1, 32, 1, 1, 1, 19, 1, 1, 1, 19, 1, 1, 1, 32, 1, 1, 1, 32, 1, 1, 1, 19, 1, 1, 1, 32, 1, 1, 1, 19, 1, 1, 1, 32, 1, 1, 1, 22, 1, 1, 1, 22, 1, 1, 1, 32, 1, 1, 1, 32, 1, 1, 1, 22, 1, 1, 1, 32, 1, 1, 1, 22, 1, 1, 1, 32, 1, 1, 1, 28, 1, 1, 1, 28, 1, 1, 1, 32, 1, 1, 1, 32, 1, 1, 1, 28, 1, 1, 1, 32, 1, 1, 1, 28, 1, 1, 1, 32, 1, 1, 1, 31, 1, 1, 1, 31, 1, 1, 1, 32, 1, 1, 1, 32, 1, 1, 1, 31, 1, 1, 1, 32, 1, 1, 1, 31};
static const uint32_t L32e[] = {16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256, 272, 288, 304, 320, 336, 352, 368, 384, 400, 416, 432, 448, 464, 480, 496, 512, 528, 544, 560, 576, 592, 608, 624, 640, 656, 672, 688, 704, 720, 736, 752, 768, 784, 800, 816, 832, 848, 864, 880, 896, 912, 928, 944, 960, 976, 992, 1008, 1024, 1040, 1056, 1072, 1088, 1104, 1120, 1136, 1152, 1168, 1184, 1200, 1216, 1232, 1248, 1264, 1280, 1296, 1312, 1328, 1344, 1360, 1376, 1392, 1408, 1424, 1440, 1456, 1472, 1488, 1504, 1520, 1536};
static zf::S L32 = zf::kEmpty;
static const zf::Label L33d[] = {1, 1, 1, 17, 1, 1, 1, 17, 1, 1, 1, 18, 1, 1, 1, 18, 1, 1, 1, 19, 1, 1, 1, 19, 1, 1, 1, 20, 1, 1, 1, 20, 1, 1, 1, 21, 1, 1, 1, 21, 1, 1, 1, 22, 1, 1, 1, 22, 1, 1, 1, 23, 1, 1, 1, 23, 1, 1, 1, 24, 1, 1, 1, 24, 1, 1, 1, 25, 1, 1, 1, 25, 1, 1, 1, 26, 1, 1, 1, 26, 1, 1, 1, 27, 1, 1, 1, 27, 1, 1, 1, 28, 1, 1, 1, 28, 1, 1, 1, 29, 1, 1, 1, 29, 1, 1, 1, 30, 1, 1, 1, 30, 1, 1, 1, 31, 1, 1, 1, 31, 1, 1, 1, 32, 1, 1, 1, 32};
static const uint32_t L33e[] = {8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128};
static zf::S L33 = zf::kEmpty;
static zf::S f1124(zf::Rt& rt, zf::S q1080, const zf::Path& q1086, zf::S q1123);
static zf::S f965(zf::Rt& rt, zf::S q919, zf::S q964);
static zf::S f804(zf::Rt& rt, zf::S q773, const zf::Path& q775, zf::S q803);
static zf::S f1632(zf::Rt& rt, zf::S q1588, const zf::Path& q1594, zf::S q1631);
static zf::S f1473(zf::Rt& rt, zf::S q1427, zf::S q1472);
static zf::S f1312(zf::Rt& rt, zf::S q1281, const zf::Path& q1283, zf::S q1311);
static zf::S f2140(zf::Rt& rt, zf::S q2096, const zf::Path& q2102, zf::S q2139);
static zf::S f1981(zf::Rt& rt, zf::S q1935, zf::S q1980);
static zf::S f1820(zf::Rt& rt, zf::S q1789, const zf::Path& q1791, zf::S q1819);
static zf::S f2648(zf::Rt& rt, zf::S q2604, const zf::Path& q2610, zf::S q2647);
static zf::S f2489(zf::Rt& rt, zf::S q2443, zf::S q2488);
static zf::S f2328(zf::Rt& rt, zf::S q2297, const zf::Path& q2299, zf::S q2327);
static zf::S f3156(zf::Rt& rt, zf::S q3112, const zf::Path& q3118, zf::S q3155);
static zf::S f2997(zf::Rt& rt, zf::S q2951, zf::S q2996);
static zf::S f2836(zf::Rt& rt, zf::S q2805, const zf::Path& q2807, zf::S q2835);
static zf::S f3664(zf::Rt& rt, zf::S q3620, const zf::Path& q3626, zf::S q3663);
static zf::S f3505(zf::Rt& rt, zf::S q3459, zf::S q3504);
static zf::S f3344(zf::Rt& rt, zf::S q3313, const zf::Path& q3315, zf::S q3343);
static zf::S f4172(zf::Rt& rt, zf::S q4128, const zf::Path& q4134, zf::S q4171);
static zf::S f4013(zf::Rt& rt, zf::S q3967, zf::S q4012);
static zf::S f3852(zf::Rt& rt, zf::S q3821, const zf::Path& q3823, zf::S q3851);
static zf::S f4680(zf::Rt& rt, zf::S q4636, const zf::Path& q4642, zf::S q4679);
static zf::S f4521(zf::Rt& rt, zf::S q4475, zf::S q4520);
static zf::S f4360(zf::Rt& rt, zf::S q4329, const zf::Path& q4331, zf::S q4359);
static zf::S f5188(zf::Rt& rt, zf::S q5144, const zf::Path& q5150, zf::S q5187);
static zf::S f5029(zf::Rt& rt, zf::S q4983, zf::S q5028);
static zf::S f4868(zf::Rt& rt, zf::S q4837, const zf::Path& q4839, zf::S q4867);
static zf::S f5696(zf::Rt& rt, zf::S q5652, const zf::Path& q5658, zf::S q5695);
static zf::S f5537(zf::Rt& rt, zf::S q5491, zf::S q5536);
static zf::S f5376(zf::Rt& rt, zf::S q5345, const zf::Path& q5347, zf::S q5375);
static zf::S f6204(zf::Rt& rt, zf::S q6160, const zf::Path& q6166, zf::S q6203);
static zf::S f6045(zf::Rt& rt, zf::S q5999, zf::S q6044);
static zf::S f5884(zf::Rt& rt, zf::S q5853, const zf::Path& q5855, zf::S q5883);
static zf::S f6712(zf::Rt& rt, zf::S q6668, const zf::Path& q6674, zf::S q6711);
static zf::S f6553(zf::Rt& rt, zf::S q6507, zf::S q6552);
static zf::S f6392(zf::Rt& rt, zf::S q6361, const zf::Path& q6363, zf::S q6391);
static zf::S f7220(zf::Rt& rt, zf::S q7176, const zf::Path& q7182, zf::S q7219);
static zf::S f7061(zf::Rt& rt, zf::S q7015, zf::S q7060);
static zf::S f6900(zf::Rt& rt, zf::S q6869, const zf::Path& q6871, zf::S q6899);
static zf::S f7728(zf::Rt& rt, zf::S q7684, const zf::Path& q7690, zf::S q7727);
static zf::S f7569(zf::Rt& rt, zf::S q7523, zf::S q7568);
static zf::S f7408(zf::Rt& rt, zf::S q7377, const zf::Path& q7379, zf::S q7407);
static zf::S f8236(zf::Rt& rt, zf::S q8192, const zf::Path& q8198, zf::S q8235);
static zf::S f8077(zf::Rt& rt, zf::S q8031, zf::S q8076);
static zf::S f7916(zf::Rt& rt, zf::S q7885, const zf::Path& q7887, zf::S q7915);
static zf::S f8744(zf::Rt& rt, zf::S q8700, const zf::Path& q8706, zf::S q8743);
static zf::S f8585(zf::Rt& rt, zf::S q8539, zf::S q8584);
static zf::S f8424(zf::Rt& rt, zf::S q8393, const zf::Path& q8395, zf::S q8423);
static zf::S f642(zf::Rt& rt, zf::S q582, const zf::Path& q586, const zf::Path& q622, zf::S q623, zf::S q624, zf::S q625, zf::S q626, zf::S q627, zf::S q628, zf::S q629, zf::S q630, zf::S q631, zf::S q632, zf::S q633, zf::S q634, zf::S q635, zf::S q636, zf::S q637, zf::S q638, zf::S q639, const zf::Path& q640, zf::S q641);
static zf::S f467(zf::Rt& rt, zf::S q408, const zf::Path& q414, const zf::Path& q447, zf::S q448, zf::S q449, zf::S q450, zf::S q451, zf::S q452, zf::S q453, zf::S q454, zf::S q455, zf::S q456, zf::S q457, zf::S q458, zf::S q459, zf::S q460, zf::S q461, zf::S q462, zf::S q463, zf::S q464, const zf::Path& q465, zf::S q466);
static zf::S f293(zf::Rt& rt, zf::S q121, const zf::Path& q153, zf::S q163, zf::S q165, zf::S q167, zf::S q169, zf::S q171, zf::S q173, zf::S q175, zf::S q177, zf::S q179, zf::S q181, zf::S q183, zf::S q185, zf::S q187, zf::S q189, zf::S q191, zf::S q193, zf::S q290, const zf::Path& q291, zf::S q292);
static zf::S f1124(zf::Rt& rt, zf::S q1080, const zf::Path& q1086, zf::S q1123) {
  zf::Store& st = rt.st;
  zf::S s1125;
  {
    zf::Acc acc1129(st);
    for (zf::Arcs it1126(st, q1080); it1126.next();) {
      rt.tick();
      const zf::Label h1127 = it1126.label;
      const zf::S t1128 = it1126.target;
      const zf::Path hp1188 = zf::Path::one(h1127);
      const zf::Path p1189 = zf::Path::cat(q1086, hp1188);
      const zf::Path p1190 = zf::Path::cat(K12, p1189);
      const zf::S s1191 = zf::mat(st, zf::uni(zf::base(q1123), zf::single(st, p1190)));
      zf::S s1131;
      {
        zf::Acc acc1135(st);
        for (zf::Arcs it1132(st, t1128); it1132.next();) {
          rt.tick();
          const zf::Label h1133 = it1132.label;
          const zf::S t1134 = it1132.target;
          const zf::Path hp1192 = zf::Path::one(h1133);
          zf::S s1137;
          {
            zf::Acc acc1141(st);
            for (zf::Arcs it1138(st, t1134); it1138.next();) {
              rt.tick();
              const zf::Label h1139 = it1138.label;
              const zf::S t1140 = it1138.target;
              const zf::Path hp1193 = zf::Path::one(h1139);
              const zf::Path p1194 = zf::Path::cat(hp1192, hp1193);
              zf::S s1143;
              {
                zf::Acc acc1147(st);
                for (zf::Arcs it1144(st, t1140); it1144.next();) {
                  rt.tick();
                  const zf::Label h1145 = it1144.label;
                  const zf::S t1146 = it1144.target;
                  const zf::Path hp1195 = zf::Path::one(h1145);
                  const zf::Path p1196 = zf::Path::cat(p1194, hp1195);
                  zf::S s1149;
                  {
                    zf::Acc acc1153(st);
                    for (zf::Arcs it1150(st, t1146); it1150.next();) {
                      rt.tick();
                      const zf::Label h1151 = it1150.label;
                      const zf::S t1152 = it1150.target;
                      zf::S s1155;
                      {
                        zf::Acc acc1159(st);
                        for (zf::Arcs it1156(st, t1152); it1156.next();) {
                          rt.tick();
                          const zf::Label h1157 = it1156.label;
                          const zf::S t1158 = it1156.target;
                          const zf::Path hp1179 = zf::Path::one(h1157);
                          zf::S s1161;
                          {
                            zf::Acc acc1165(st);
                            for (zf::Arcs it1162(st, t1158); it1162.next();) {
                              rt.tick();
                              const zf::Label h1163 = it1162.label;
                              const zf::S t1164 = it1162.target;
                              const zf::Path hp1180 = zf::Path::one(h1163);
                              const zf::Path p1181 = zf::Path::cat(hp1179, hp1180);
                              zf::S s1167;
                              {
                                zf::Acc acc1171(st);
                                for (zf::Arcs it1168(st, t1164); it1168.next();) {
                                  rt.tick();
                                  const zf::Label h1169 = it1168.label;
                                  const zf::S t1170 = it1168.target;
                                  const zf::Path hp1182 = zf::Path::one(h1169);
                                  const zf::Path p1183 = zf::Path::cat(p1181, hp1182);
                                  zf::S s1173;
                                  {
                                    zf::Acc acc1177(st);
                                    for (zf::Arcs it1174(st, t1170); it1174.next();) {
                                      rt.tick();
                                      const zf::Label h1175 = it1174.label;
                                      const zf::S t1176 = it1174.target;
                                      const zf::Path hp1184 = zf::Path::one(h1175);
                                      const zf::Path p1185 = zf::Path::cat(p1183, hp1184);
                                      const zf::Path p1186 = zf::Path::cat(K13, p1185);
                                      const zf::S r1178 = zf::mat(st, zf::single(st, p1186));
                                      acc1177.add(r1178);
                                    }
                                    s1173 = acc1177.done();
                                  }
                                  const zf::S r1172 = s1173;
                                  acc1171.add(r1172);
                                }
                                s1167 = acc1171.done();
                              }
                              const zf::S r1166 = s1167;
                              acc1165.add(r1166);
                            }
                            s1161 = acc1165.done();
                          }
                          const zf::S r1160 = s1161;
                          acc1159.add(r1160);
                        }
                        s1155 = acc1159.done();
                      }
                      const zf::Path hp1197 = zf::Path::one(h1151);
                      zf::S s1187 = zf::kEmpty;
                      if (zf::has_groups(st, t1152)) {
                        const zf::Path p1198 = zf::Path::cat(p1196, hp1197);
                        const zf::Path p1199 = zf::Path::cat(K14, p1198);
                        s1187 = zf::mat(st, zf::uni(zf::base(s1191), zf::single(st, p1199)));
                      }
                      const zf::S r1154 = zf::mat(st, zf::uni(zf::base(s1155), zf::base(s1187)));
                      acc1153.add(r1154);
                    }
                    s1149 = acc1153.done();
                  }
                  const zf::S r1148 = s1149;
                  acc1147.add(r1148);
                }
                s1143 = acc1147.done();
              }
              const zf::S r1142 = s1143;
              acc1141.add(r1142);
            }
            s1137 = acc1141.done();
          }
          const zf::S r1136 = s1137;
          acc1135.add(r1136);
        }
        s1131 = acc1135.done();
      }
      const zf::S r1130 = s1131;
      acc1129.add(r1130);
    }
    s1125 = acc1129.done();
  }
  return s1125;
}
static zf::S f965(zf::Rt& rt, zf::S q919, zf::S q964) {
  zf::Store& st = rt.st;
  zf::S s966;
  {
    zf::Acc acc970(st);
    for (zf::Arcs it967(st, q919); it967.next();) {
      rt.tick();
      const zf::Label h968 = it967.label;
      const zf::S t969 = it967.target;
      const zf::Path hp1087 = zf::Path::one(h968);
      zf::S s972;
      {
        zf::Acc acc976(st);
        for (zf::Arcs it973(st, t969); it973.next();) {
          rt.tick();
          const zf::Label h974 = it973.label;
          const zf::S t975 = it973.target;
          const zf::Path hp1088 = zf::Path::one(h974);
          const zf::Path p1089 = zf::Path::cat(hp1087, hp1088);
          zf::S s978;
          {
            zf::Acc acc982(st);
            for (zf::Arcs it979(st, t975); it979.next();) {
              rt.tick();
              const zf::Label h980 = it979.label;
              const zf::S t981 = it979.target;
              const zf::Path hp1090 = zf::Path::one(h980);
              const zf::Path p1091 = zf::Path::cat(p1089, hp1090);
              zf::S s984;
              {
                zf::Acc acc988(st);
                for (zf::Arcs it985(st, t981); it985.next();) {
                  rt.tick();
                  const zf::Label h986 = it985.label;
                  const zf::S t987 = it985.target;
                  const zf::Path hp1092 = zf::Path::one(h986);
                  const zf::Path p1093 = zf::Path::cat(p1091, hp1092);
                  const zf::Path p1094 = zf::Path::cat(K8, p1093);
                  const zf::S s1095 = zf::mat(st, zf::uni(zf::base(q964), zf::single(st, p1094)));
                  zf::S s990;
                  {
                    zf::Acc acc994(st);
                    for (zf::Arcs it991(st, t987); it991.next();) {
                      rt.tick();
                      const zf::Label h992 = it991.label;
                      const zf::S t993 = it991.target;
                      const zf::Path hp1096 = zf::Path::one(h992);
                      zf::S s996;
                      {
                        zf::Acc acc1000(st);
                        for (zf::Arcs it997(st, t993); it997.next();) {
                          rt.tick();
                          const zf::Label h998 = it997.label;
                          const zf::S t999 = it997.target;
                          const zf::Path hp1097 = zf::Path::one(h998);
                          const zf::Path p1098 = zf::Path::cat(hp1096, hp1097);
                          zf::S s1002;
                          {
                            zf::Acc acc1006(st);
                            for (zf::Arcs it1003(st, t999); it1003.next();) {
                              rt.tick();
                              const zf::Label h1004 = it1003.label;
                              const zf::S t1005 = it1003.target;
                              const zf::Path hp1099 = zf::Path::one(h1004);
                              const zf::Path p1100 = zf::Path::cat(p1098, hp1099);
                              zf::S s1008;
                              {
                                zf::Acc acc1012(st);
                                for (zf::Arcs it1009(st, t1005); it1009.next();) {
                                  rt.tick();
                                  const zf::Label h1010 = it1009.label;
                                  const zf::S t1011 = it1009.target;
                                  const zf::Path hp1101 = zf::Path::one(h1010);
                                  const zf::Path p1102 = zf::Path::cat(p1100, hp1101);
                                  const zf::Path p1103 = zf::Path::cat(K9, p1102);
                                  const zf::S s1104 = zf::mat(st, zf::uni(zf::base(s1095), zf::single(st, p1103)));
                                  zf::S s1014;
                                  {
                                    zf::Acc acc1018(st);
                                    for (zf::Arcs it1015(st, t1011); it1015.next();) {
                                      rt.tick();
                                      const zf::Label h1016 = it1015.label;
                                      const zf::S t1017 = it1015.target;
                                      const zf::Path hp1105 = zf::Path::one(h1016);
                                      zf::S s1020;
                                      {
                                        zf::Acc acc1024(st);
                                        for (zf::Arcs it1021(st, t1017); it1021.next();) {
                                          rt.tick();
                                          const zf::Label h1022 = it1021.label;
                                          const zf::S t1023 = it1021.target;
                                          const zf::Path hp1106 = zf::Path::one(h1022);
                                          const zf::Path p1107 = zf::Path::cat(hp1105, hp1106);
                                          zf::S s1026;
                                          {
                                            zf::Acc acc1030(st);
                                            for (zf::Arcs it1027(st, t1023); it1027.next();) {
                                              rt.tick();
                                              const zf::Label h1028 = it1027.label;
                                              const zf::S t1029 = it1027.target;
                                              const zf::Path hp1108 = zf::Path::one(h1028);
                                              const zf::Path p1109 = zf::Path::cat(p1107, hp1108);
                                              zf::S s1032;
                                              {
                                                zf::Acc acc1036(st);
                                                for (zf::Arcs it1033(st, t1029); it1033.next();) {
                                                rt.tick();
                                                const zf::Label h1034 = it1033.label;
                                                const zf::S t1035 = it1033.target;
                                                const zf::Path hp1110 = zf::Path::one(h1034);
                                                const zf::Path p1111 = zf::Path::cat(p1109, hp1110);
                                                const zf::Path p1112 = zf::Path::cat(K10, p1111);
                                                const zf::S s1113 = zf::mat(st, zf::uni(zf::base(s1104), zf::single(st, p1112)));
                                                zf::S s1038;
                                                {
                                                zf::Acc acc1042(st);
                                                for (zf::Arcs it1039(st, t1035); it1039.next();) {
                                                rt.tick();
                                                const zf::Label h1040 = it1039.label;
                                                const zf::S t1041 = it1039.target;
                                                const zf::Path hp1114 = zf::Path::one(h1040);
                                                zf::S s1044;
                                                {
                                                zf::Acc acc1048(st);
                                                for (zf::Arcs it1045(st, t1041); it1045.next();) {
                                                rt.tick();
                                                const zf::Label h1046 = it1045.label;
                                                const zf::S t1047 = it1045.target;
                                                const zf::Path hp1115 = zf::Path::one(h1046);
                                                const zf::Path p1116 = zf::Path::cat(hp1114, hp1115);
                                                zf::S s1050;
                                                {
                                                zf::Acc acc1054(st);
                                                for (zf::Arcs it1051(st, t1047); it1051.next();) {
                                                rt.tick();
                                                const zf::Label h1052 = it1051.label;
                                                const zf::S t1053 = it1051.target;
                                                const zf::Path hp1117 = zf::Path::one(h1052);
                                                const zf::Path p1118 = zf::Path::cat(p1116, hp1117);
                                                zf::S s1056;
                                                {
                                                zf::Acc acc1060(st);
                                                for (zf::Arcs it1057(st, t1053); it1057.next();) {
                                                rt.tick();
                                                const zf::Label h1058 = it1057.label;
                                                const zf::S t1059 = it1057.target;
                                                const zf::Path hp1119 = zf::Path::one(h1058);
                                                const zf::Path p1120 = zf::Path::cat(p1118, hp1119);
                                                const zf::Path p1121 = zf::Path::cat(K11, p1120);
                                                const zf::S s1122 = zf::mat(st, zf::uni(zf::base(s1113), zf::single(st, p1121)));
                                                zf::S s1062;
                                                {
                                                zf::Acc acc1066(st);
                                                for (zf::Arcs it1063(st, t1059); it1063.next();) {
                                                rt.tick();
                                                const zf::Label h1064 = it1063.label;
                                                const zf::S t1065 = it1063.target;
                                                const zf::Path hp1081 = zf::Path::one(h1064);
                                                zf::S s1068;
                                                {
                                                zf::Acc acc1072(st);
                                                for (zf::Arcs it1069(st, t1065); it1069.next();) {
                                                rt.tick();
                                                const zf::Label h1070 = it1069.label;
                                                const zf::S t1071 = it1069.target;
                                                const zf::Path hp1082 = zf::Path::one(h1070);
                                                const zf::Path p1083 = zf::Path::cat(hp1081, hp1082);
                                                zf::S s1074;
                                                {
                                                zf::Acc acc1078(st);
                                                for (zf::Arcs it1075(st, t1071); it1075.next();) {
                                                rt.tick();
                                                const zf::Label h1076 = it1075.label;
                                                const zf::S t1077 = it1075.target;
                                                const zf::Path hp1084 = zf::Path::one(h1076);
                                                const zf::Path p1085 = zf::Path::cat(p1083, hp1084);
                                                const zf::S s1200 = f1124(rt, t1077, p1085, s1122);
                                                const zf::S r1079 = s1200;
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
  return s966;
}
static zf::S f804(zf::Rt& rt, zf::S q773, const zf::Path& q775, zf::S q803) {
  zf::Store& st = rt.st;
  zf::S s805;
  {
    zf::Acc acc809(st);
    for (zf::Arcs it806(st, q773); it806.next();) {
      rt.tick();
      const zf::Label h807 = it806.label;
      const zf::S t808 = it806.target;
      const zf::Path hp920 = zf::Path::one(h807);
      const zf::Path p921 = zf::Path::cat(q775, hp920);
      zf::S s811;
      {
        zf::Acc acc815(st);
        for (zf::Arcs it812(st, t808); it812.next();) {
          rt.tick();
          const zf::Label h813 = it812.label;
          const zf::S t814 = it812.target;
          const zf::Path hp922 = zf::Path::one(h813);
          const zf::Path p923 = zf::Path::cat(p921, hp922);
          zf::S s817;
          {
            zf::Acc acc821(st);
            for (zf::Arcs it818(st, t814); it818.next();) {
              rt.tick();
              const zf::Label h819 = it818.label;
              const zf::S t820 = it818.target;
              const zf::Path hp924 = zf::Path::one(h819);
              const zf::Path p925 = zf::Path::cat(p923, hp924);
              const zf::Path p926 = zf::Path::cat(K3, p925);
              const zf::S s927 = zf::mat(st, zf::uni(zf::base(q803), zf::single(st, p926)));
              zf::S s823;
              {
                zf::Acc acc827(st);
                for (zf::Arcs it824(st, t820); it824.next();) {
                  rt.tick();
                  const zf::Label h825 = it824.label;
                  const zf::S t826 = it824.target;
                  const zf::Path hp928 = zf::Path::one(h825);
                  zf::S s829;
                  {
                    zf::Acc acc833(st);
                    for (zf::Arcs it830(st, t826); it830.next();) {
                      rt.tick();
                      const zf::Label h831 = it830.label;
                      const zf::S t832 = it830.target;
                      const zf::Path hp929 = zf::Path::one(h831);
                      const zf::Path p930 = zf::Path::cat(hp928, hp929);
                      zf::S s835;
                      {
                        zf::Acc acc839(st);
                        for (zf::Arcs it836(st, t832); it836.next();) {
                          rt.tick();
                          const zf::Label h837 = it836.label;
                          const zf::S t838 = it836.target;
                          const zf::Path hp931 = zf::Path::one(h837);
                          const zf::Path p932 = zf::Path::cat(p930, hp931);
                          zf::S s841;
                          {
                            zf::Acc acc845(st);
                            for (zf::Arcs it842(st, t838); it842.next();) {
                              rt.tick();
                              const zf::Label h843 = it842.label;
                              const zf::S t844 = it842.target;
                              const zf::Path hp933 = zf::Path::one(h843);
                              const zf::Path p934 = zf::Path::cat(p932, hp933);
                              const zf::Path p935 = zf::Path::cat(K4, p934);
                              const zf::S s936 = zf::mat(st, zf::uni(zf::base(s927), zf::single(st, p935)));
                              zf::S s847;
                              {
                                zf::Acc acc851(st);
                                for (zf::Arcs it848(st, t844); it848.next();) {
                                  rt.tick();
                                  const zf::Label h849 = it848.label;
                                  const zf::S t850 = it848.target;
                                  const zf::Path hp937 = zf::Path::one(h849);
                                  zf::S s853;
                                  {
                                    zf::Acc acc857(st);
                                    for (zf::Arcs it854(st, t850); it854.next();) {
                                      rt.tick();
                                      const zf::Label h855 = it854.label;
                                      const zf::S t856 = it854.target;
                                      const zf::Path hp938 = zf::Path::one(h855);
                                      const zf::Path p939 = zf::Path::cat(hp937, hp938);
                                      zf::S s859;
                                      {
                                        zf::Acc acc863(st);
                                        for (zf::Arcs it860(st, t856); it860.next();) {
                                          rt.tick();
                                          const zf::Label h861 = it860.label;
                                          const zf::S t862 = it860.target;
                                          const zf::Path hp940 = zf::Path::one(h861);
                                          const zf::Path p941 = zf::Path::cat(p939, hp940);
                                          zf::S s865;
                                          {
                                            zf::Acc acc869(st);
                                            for (zf::Arcs it866(st, t862); it866.next();) {
                                              rt.tick();
                                              const zf::Label h867 = it866.label;
                                              const zf::S t868 = it866.target;
                                              const zf::Path hp942 = zf::Path::one(h867);
                                              const zf::Path p943 = zf::Path::cat(p941, hp942);
                                              const zf::Path p944 = zf::Path::cat(K5, p943);
                                              const zf::S s945 = zf::mat(st, zf::uni(zf::base(s936), zf::single(st, p944)));
                                              zf::S s871;
                                              {
                                                zf::Acc acc875(st);
                                                for (zf::Arcs it872(st, t868); it872.next();) {
                                                rt.tick();
                                                const zf::Label h873 = it872.label;
                                                const zf::S t874 = it872.target;
                                                const zf::Path hp946 = zf::Path::one(h873);
                                                zf::S s877;
                                                {
                                                zf::Acc acc881(st);
                                                for (zf::Arcs it878(st, t874); it878.next();) {
                                                rt.tick();
                                                const zf::Label h879 = it878.label;
                                                const zf::S t880 = it878.target;
                                                const zf::Path hp947 = zf::Path::one(h879);
                                                const zf::Path p948 = zf::Path::cat(hp946, hp947);
                                                zf::S s883;
                                                {
                                                zf::Acc acc887(st);
                                                for (zf::Arcs it884(st, t880); it884.next();) {
                                                rt.tick();
                                                const zf::Label h885 = it884.label;
                                                const zf::S t886 = it884.target;
                                                const zf::Path hp949 = zf::Path::one(h885);
                                                const zf::Path p950 = zf::Path::cat(p948, hp949);
                                                zf::S s889;
                                                {
                                                zf::Acc acc893(st);
                                                for (zf::Arcs it890(st, t886); it890.next();) {
                                                rt.tick();
                                                const zf::Label h891 = it890.label;
                                                const zf::S t892 = it890.target;
                                                const zf::Path hp951 = zf::Path::one(h891);
                                                const zf::Path p952 = zf::Path::cat(p950, hp951);
                                                const zf::Path p953 = zf::Path::cat(K6, p952);
                                                const zf::S s954 = zf::mat(st, zf::uni(zf::base(s945), zf::single(st, p953)));
                                                zf::S s895;
                                                {
                                                zf::Acc acc899(st);
                                                for (zf::Arcs it896(st, t892); it896.next();) {
                                                rt.tick();
                                                const zf::Label h897 = it896.label;
                                                const zf::S t898 = it896.target;
                                                const zf::Path hp955 = zf::Path::one(h897);
                                                zf::S s901;
                                                {
                                                zf::Acc acc905(st);
                                                for (zf::Arcs it902(st, t898); it902.next();) {
                                                rt.tick();
                                                const zf::Label h903 = it902.label;
                                                const zf::S t904 = it902.target;
                                                const zf::Path hp956 = zf::Path::one(h903);
                                                const zf::Path p957 = zf::Path::cat(hp955, hp956);
                                                zf::S s907;
                                                {
                                                zf::Acc acc911(st);
                                                for (zf::Arcs it908(st, t904); it908.next();) {
                                                rt.tick();
                                                const zf::Label h909 = it908.label;
                                                const zf::S t910 = it908.target;
                                                const zf::Path hp958 = zf::Path::one(h909);
                                                const zf::Path p959 = zf::Path::cat(p957, hp958);
                                                zf::S s913;
                                                {
                                                zf::Acc acc917(st);
                                                for (zf::Arcs it914(st, t910); it914.next();) {
                                                rt.tick();
                                                const zf::Label h915 = it914.label;
                                                const zf::S t916 = it914.target;
                                                const zf::Path hp960 = zf::Path::one(h915);
                                                const zf::Path p961 = zf::Path::cat(p959, hp960);
                                                const zf::Path p962 = zf::Path::cat(K7, p961);
                                                const zf::S s963 = zf::mat(st, zf::uni(zf::base(s954), zf::single(st, p962)));
                                                const zf::S s1201 = f965(rt, t916, s963);
                                                const zf::S r918 = s1201;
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
                                                s895 = acc899.done();
                                                }
                                                const zf::S r894 = s895;
                                                acc893.add(r894);
                                                }
                                                s889 = acc893.done();
                                                }
                                                const zf::S r888 = s889;
                                                acc887.add(r888);
                                                }
                                                s883 = acc887.done();
                                                }
                                                const zf::S r882 = s883;
                                                acc881.add(r882);
                                                }
                                                s877 = acc881.done();
                                                }
                                                const zf::S r876 = s877;
                                                acc875.add(r876);
                                                }
                                                s871 = acc875.done();
                                              }
                                              const zf::S r870 = s871;
                                              acc869.add(r870);
                                            }
                                            s865 = acc869.done();
                                          }
                                          const zf::S r864 = s865;
                                          acc863.add(r864);
                                        }
                                        s859 = acc863.done();
                                      }
                                      const zf::S r858 = s859;
                                      acc857.add(r858);
                                    }
                                    s853 = acc857.done();
                                  }
                                  const zf::S r852 = s853;
                                  acc851.add(r852);
                                }
                                s847 = acc851.done();
                              }
                              const zf::S r846 = s847;
                              acc845.add(r846);
                            }
                            s841 = acc845.done();
                          }
                          const zf::S r840 = s841;
                          acc839.add(r840);
                        }
                        s835 = acc839.done();
                      }
                      const zf::S r834 = s835;
                      acc833.add(r834);
                    }
                    s829 = acc833.done();
                  }
                  const zf::S r828 = s829;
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
  return s805;
}
static zf::S f1632(zf::Rt& rt, zf::S q1588, const zf::Path& q1594, zf::S q1631) {
  zf::Store& st = rt.st;
  zf::S s1633;
  {
    zf::Acc acc1637(st);
    for (zf::Arcs it1634(st, q1588); it1634.next();) {
      rt.tick();
      const zf::Label h1635 = it1634.label;
      const zf::S t1636 = it1634.target;
      const zf::Path hp1696 = zf::Path::one(h1635);
      const zf::Path p1697 = zf::Path::cat(q1594, hp1696);
      const zf::Path p1698 = zf::Path::cat(K12, p1697);
      const zf::S s1699 = zf::mat(st, zf::uni(zf::base(q1631), zf::single(st, p1698)));
      zf::S s1639;
      {
        zf::Acc acc1643(st);
        for (zf::Arcs it1640(st, t1636); it1640.next();) {
          rt.tick();
          const zf::Label h1641 = it1640.label;
          const zf::S t1642 = it1640.target;
          const zf::Path hp1700 = zf::Path::one(h1641);
          zf::S s1645;
          {
            zf::Acc acc1649(st);
            for (zf::Arcs it1646(st, t1642); it1646.next();) {
              rt.tick();
              const zf::Label h1647 = it1646.label;
              const zf::S t1648 = it1646.target;
              const zf::Path hp1701 = zf::Path::one(h1647);
              const zf::Path p1702 = zf::Path::cat(hp1700, hp1701);
              zf::S s1651;
              {
                zf::Acc acc1655(st);
                for (zf::Arcs it1652(st, t1648); it1652.next();) {
                  rt.tick();
                  const zf::Label h1653 = it1652.label;
                  const zf::S t1654 = it1652.target;
                  const zf::Path hp1703 = zf::Path::one(h1653);
                  const zf::Path p1704 = zf::Path::cat(p1702, hp1703);
                  zf::S s1657;
                  {
                    zf::Acc acc1661(st);
                    for (zf::Arcs it1658(st, t1654); it1658.next();) {
                      rt.tick();
                      const zf::Label h1659 = it1658.label;
                      const zf::S t1660 = it1658.target;
                      zf::S s1663;
                      {
                        zf::Acc acc1667(st);
                        for (zf::Arcs it1664(st, t1660); it1664.next();) {
                          rt.tick();
                          const zf::Label h1665 = it1664.label;
                          const zf::S t1666 = it1664.target;
                          const zf::Path hp1687 = zf::Path::one(h1665);
                          zf::S s1669;
                          {
                            zf::Acc acc1673(st);
                            for (zf::Arcs it1670(st, t1666); it1670.next();) {
                              rt.tick();
                              const zf::Label h1671 = it1670.label;
                              const zf::S t1672 = it1670.target;
                              const zf::Path hp1688 = zf::Path::one(h1671);
                              const zf::Path p1689 = zf::Path::cat(hp1687, hp1688);
                              zf::S s1675;
                              {
                                zf::Acc acc1679(st);
                                for (zf::Arcs it1676(st, t1672); it1676.next();) {
                                  rt.tick();
                                  const zf::Label h1677 = it1676.label;
                                  const zf::S t1678 = it1676.target;
                                  const zf::Path hp1690 = zf::Path::one(h1677);
                                  const zf::Path p1691 = zf::Path::cat(p1689, hp1690);
                                  zf::S s1681;
                                  {
                                    zf::Acc acc1685(st);
                                    for (zf::Arcs it1682(st, t1678); it1682.next();) {
                                      rt.tick();
                                      const zf::Label h1683 = it1682.label;
                                      const zf::S t1684 = it1682.target;
                                      const zf::Path hp1692 = zf::Path::one(h1683);
                                      const zf::Path p1693 = zf::Path::cat(p1691, hp1692);
                                      const zf::Path p1694 = zf::Path::cat(K13, p1693);
                                      const zf::S r1686 = zf::mat(st, zf::single(st, p1694));
                                      acc1685.add(r1686);
                                    }
                                    s1681 = acc1685.done();
                                  }
                                  const zf::S r1680 = s1681;
                                  acc1679.add(r1680);
                                }
                                s1675 = acc1679.done();
                              }
                              const zf::S r1674 = s1675;
                              acc1673.add(r1674);
                            }
                            s1669 = acc1673.done();
                          }
                          const zf::S r1668 = s1669;
                          acc1667.add(r1668);
                        }
                        s1663 = acc1667.done();
                      }
                      const zf::Path hp1705 = zf::Path::one(h1659);
                      zf::S s1695 = zf::kEmpty;
                      if (zf::has_groups(st, t1660)) {
                        const zf::Path p1706 = zf::Path::cat(p1704, hp1705);
                        const zf::Path p1707 = zf::Path::cat(K14, p1706);
                        s1695 = zf::mat(st, zf::uni(zf::base(s1699), zf::single(st, p1707)));
                      }
                      const zf::S r1662 = zf::mat(st, zf::uni(zf::base(s1663), zf::base(s1695)));
                      acc1661.add(r1662);
                    }
                    s1657 = acc1661.done();
                  }
                  const zf::S r1656 = s1657;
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
  return s1633;
}
static zf::S f1473(zf::Rt& rt, zf::S q1427, zf::S q1472) {
  zf::Store& st = rt.st;
  zf::S s1474;
  {
    zf::Acc acc1478(st);
    for (zf::Arcs it1475(st, q1427); it1475.next();) {
      rt.tick();
      const zf::Label h1476 = it1475.label;
      const zf::S t1477 = it1475.target;
      const zf::Path hp1595 = zf::Path::one(h1476);
      zf::S s1480;
      {
        zf::Acc acc1484(st);
        for (zf::Arcs it1481(st, t1477); it1481.next();) {
          rt.tick();
          const zf::Label h1482 = it1481.label;
          const zf::S t1483 = it1481.target;
          const zf::Path hp1596 = zf::Path::one(h1482);
          const zf::Path p1597 = zf::Path::cat(hp1595, hp1596);
          zf::S s1486;
          {
            zf::Acc acc1490(st);
            for (zf::Arcs it1487(st, t1483); it1487.next();) {
              rt.tick();
              const zf::Label h1488 = it1487.label;
              const zf::S t1489 = it1487.target;
              const zf::Path hp1598 = zf::Path::one(h1488);
              const zf::Path p1599 = zf::Path::cat(p1597, hp1598);
              zf::S s1492;
              {
                zf::Acc acc1496(st);
                for (zf::Arcs it1493(st, t1489); it1493.next();) {
                  rt.tick();
                  const zf::Label h1494 = it1493.label;
                  const zf::S t1495 = it1493.target;
                  const zf::Path hp1600 = zf::Path::one(h1494);
                  const zf::Path p1601 = zf::Path::cat(p1599, hp1600);
                  const zf::Path p1602 = zf::Path::cat(K8, p1601);
                  const zf::S s1603 = zf::mat(st, zf::uni(zf::base(q1472), zf::single(st, p1602)));
                  zf::S s1498;
                  {
                    zf::Acc acc1502(st);
                    for (zf::Arcs it1499(st, t1495); it1499.next();) {
                      rt.tick();
                      const zf::Label h1500 = it1499.label;
                      const zf::S t1501 = it1499.target;
                      const zf::Path hp1604 = zf::Path::one(h1500);
                      zf::S s1504;
                      {
                        zf::Acc acc1508(st);
                        for (zf::Arcs it1505(st, t1501); it1505.next();) {
                          rt.tick();
                          const zf::Label h1506 = it1505.label;
                          const zf::S t1507 = it1505.target;
                          const zf::Path hp1605 = zf::Path::one(h1506);
                          const zf::Path p1606 = zf::Path::cat(hp1604, hp1605);
                          zf::S s1510;
                          {
                            zf::Acc acc1514(st);
                            for (zf::Arcs it1511(st, t1507); it1511.next();) {
                              rt.tick();
                              const zf::Label h1512 = it1511.label;
                              const zf::S t1513 = it1511.target;
                              const zf::Path hp1607 = zf::Path::one(h1512);
                              const zf::Path p1608 = zf::Path::cat(p1606, hp1607);
                              zf::S s1516;
                              {
                                zf::Acc acc1520(st);
                                for (zf::Arcs it1517(st, t1513); it1517.next();) {
                                  rt.tick();
                                  const zf::Label h1518 = it1517.label;
                                  const zf::S t1519 = it1517.target;
                                  const zf::Path hp1609 = zf::Path::one(h1518);
                                  const zf::Path p1610 = zf::Path::cat(p1608, hp1609);
                                  const zf::Path p1611 = zf::Path::cat(K9, p1610);
                                  const zf::S s1612 = zf::mat(st, zf::uni(zf::base(s1603), zf::single(st, p1611)));
                                  zf::S s1522;
                                  {
                                    zf::Acc acc1526(st);
                                    for (zf::Arcs it1523(st, t1519); it1523.next();) {
                                      rt.tick();
                                      const zf::Label h1524 = it1523.label;
                                      const zf::S t1525 = it1523.target;
                                      const zf::Path hp1613 = zf::Path::one(h1524);
                                      zf::S s1528;
                                      {
                                        zf::Acc acc1532(st);
                                        for (zf::Arcs it1529(st, t1525); it1529.next();) {
                                          rt.tick();
                                          const zf::Label h1530 = it1529.label;
                                          const zf::S t1531 = it1529.target;
                                          const zf::Path hp1614 = zf::Path::one(h1530);
                                          const zf::Path p1615 = zf::Path::cat(hp1613, hp1614);
                                          zf::S s1534;
                                          {
                                            zf::Acc acc1538(st);
                                            for (zf::Arcs it1535(st, t1531); it1535.next();) {
                                              rt.tick();
                                              const zf::Label h1536 = it1535.label;
                                              const zf::S t1537 = it1535.target;
                                              const zf::Path hp1616 = zf::Path::one(h1536);
                                              const zf::Path p1617 = zf::Path::cat(p1615, hp1616);
                                              zf::S s1540;
                                              {
                                                zf::Acc acc1544(st);
                                                for (zf::Arcs it1541(st, t1537); it1541.next();) {
                                                rt.tick();
                                                const zf::Label h1542 = it1541.label;
                                                const zf::S t1543 = it1541.target;
                                                const zf::Path hp1618 = zf::Path::one(h1542);
                                                const zf::Path p1619 = zf::Path::cat(p1617, hp1618);
                                                const zf::Path p1620 = zf::Path::cat(K10, p1619);
                                                const zf::S s1621 = zf::mat(st, zf::uni(zf::base(s1612), zf::single(st, p1620)));
                                                zf::S s1546;
                                                {
                                                zf::Acc acc1550(st);
                                                for (zf::Arcs it1547(st, t1543); it1547.next();) {
                                                rt.tick();
                                                const zf::Label h1548 = it1547.label;
                                                const zf::S t1549 = it1547.target;
                                                const zf::Path hp1622 = zf::Path::one(h1548);
                                                zf::S s1552;
                                                {
                                                zf::Acc acc1556(st);
                                                for (zf::Arcs it1553(st, t1549); it1553.next();) {
                                                rt.tick();
                                                const zf::Label h1554 = it1553.label;
                                                const zf::S t1555 = it1553.target;
                                                const zf::Path hp1623 = zf::Path::one(h1554);
                                                const zf::Path p1624 = zf::Path::cat(hp1622, hp1623);
                                                zf::S s1558;
                                                {
                                                zf::Acc acc1562(st);
                                                for (zf::Arcs it1559(st, t1555); it1559.next();) {
                                                rt.tick();
                                                const zf::Label h1560 = it1559.label;
                                                const zf::S t1561 = it1559.target;
                                                const zf::Path hp1625 = zf::Path::one(h1560);
                                                const zf::Path p1626 = zf::Path::cat(p1624, hp1625);
                                                zf::S s1564;
                                                {
                                                zf::Acc acc1568(st);
                                                for (zf::Arcs it1565(st, t1561); it1565.next();) {
                                                rt.tick();
                                                const zf::Label h1566 = it1565.label;
                                                const zf::S t1567 = it1565.target;
                                                const zf::Path hp1627 = zf::Path::one(h1566);
                                                const zf::Path p1628 = zf::Path::cat(p1626, hp1627);
                                                const zf::Path p1629 = zf::Path::cat(K11, p1628);
                                                const zf::S s1630 = zf::mat(st, zf::uni(zf::base(s1621), zf::single(st, p1629)));
                                                zf::S s1570;
                                                {
                                                zf::Acc acc1574(st);
                                                for (zf::Arcs it1571(st, t1567); it1571.next();) {
                                                rt.tick();
                                                const zf::Label h1572 = it1571.label;
                                                const zf::S t1573 = it1571.target;
                                                const zf::Path hp1589 = zf::Path::one(h1572);
                                                zf::S s1576;
                                                {
                                                zf::Acc acc1580(st);
                                                for (zf::Arcs it1577(st, t1573); it1577.next();) {
                                                rt.tick();
                                                const zf::Label h1578 = it1577.label;
                                                const zf::S t1579 = it1577.target;
                                                const zf::Path hp1590 = zf::Path::one(h1578);
                                                const zf::Path p1591 = zf::Path::cat(hp1589, hp1590);
                                                zf::S s1582;
                                                {
                                                zf::Acc acc1586(st);
                                                for (zf::Arcs it1583(st, t1579); it1583.next();) {
                                                rt.tick();
                                                const zf::Label h1584 = it1583.label;
                                                const zf::S t1585 = it1583.target;
                                                const zf::Path hp1592 = zf::Path::one(h1584);
                                                const zf::Path p1593 = zf::Path::cat(p1591, hp1592);
                                                const zf::S s1708 = f1632(rt, t1585, p1593, s1630);
                                                const zf::S r1587 = s1708;
                                                acc1586.add(r1587);
                                                }
                                                s1582 = acc1586.done();
                                                }
                                                const zf::S r1581 = s1582;
                                                acc1580.add(r1581);
                                                }
                                                s1576 = acc1580.done();
                                                }
                                                const zf::S r1575 = s1576;
                                                acc1574.add(r1575);
                                                }
                                                s1570 = acc1574.done();
                                                }
                                                const zf::S r1569 = s1570;
                                                acc1568.add(r1569);
                                                }
                                                s1564 = acc1568.done();
                                                }
                                                const zf::S r1563 = s1564;
                                                acc1562.add(r1563);
                                                }
                                                s1558 = acc1562.done();
                                                }
                                                const zf::S r1557 = s1558;
                                                acc1556.add(r1557);
                                                }
                                                s1552 = acc1556.done();
                                                }
                                                const zf::S r1551 = s1552;
                                                acc1550.add(r1551);
                                                }
                                                s1546 = acc1550.done();
                                                }
                                                const zf::S r1545 = s1546;
                                                acc1544.add(r1545);
                                                }
                                                s1540 = acc1544.done();
                                              }
                                              const zf::S r1539 = s1540;
                                              acc1538.add(r1539);
                                            }
                                            s1534 = acc1538.done();
                                          }
                                          const zf::S r1533 = s1534;
                                          acc1532.add(r1533);
                                        }
                                        s1528 = acc1532.done();
                                      }
                                      const zf::S r1527 = s1528;
                                      acc1526.add(r1527);
                                    }
                                    s1522 = acc1526.done();
                                  }
                                  const zf::S r1521 = s1522;
                                  acc1520.add(r1521);
                                }
                                s1516 = acc1520.done();
                              }
                              const zf::S r1515 = s1516;
                              acc1514.add(r1515);
                            }
                            s1510 = acc1514.done();
                          }
                          const zf::S r1509 = s1510;
                          acc1508.add(r1509);
                        }
                        s1504 = acc1508.done();
                      }
                      const zf::S r1503 = s1504;
                      acc1502.add(r1503);
                    }
                    s1498 = acc1502.done();
                  }
                  const zf::S r1497 = s1498;
                  acc1496.add(r1497);
                }
                s1492 = acc1496.done();
              }
              const zf::S r1491 = s1492;
              acc1490.add(r1491);
            }
            s1486 = acc1490.done();
          }
          const zf::S r1485 = s1486;
          acc1484.add(r1485);
        }
        s1480 = acc1484.done();
      }
      const zf::S r1479 = s1480;
      acc1478.add(r1479);
    }
    s1474 = acc1478.done();
  }
  return s1474;
}
static zf::S f1312(zf::Rt& rt, zf::S q1281, const zf::Path& q1283, zf::S q1311) {
  zf::Store& st = rt.st;
  zf::S s1313;
  {
    zf::Acc acc1317(st);
    for (zf::Arcs it1314(st, q1281); it1314.next();) {
      rt.tick();
      const zf::Label h1315 = it1314.label;
      const zf::S t1316 = it1314.target;
      const zf::Path hp1428 = zf::Path::one(h1315);
      const zf::Path p1429 = zf::Path::cat(q1283, hp1428);
      zf::S s1319;
      {
        zf::Acc acc1323(st);
        for (zf::Arcs it1320(st, t1316); it1320.next();) {
          rt.tick();
          const zf::Label h1321 = it1320.label;
          const zf::S t1322 = it1320.target;
          const zf::Path hp1430 = zf::Path::one(h1321);
          const zf::Path p1431 = zf::Path::cat(p1429, hp1430);
          zf::S s1325;
          {
            zf::Acc acc1329(st);
            for (zf::Arcs it1326(st, t1322); it1326.next();) {
              rt.tick();
              const zf::Label h1327 = it1326.label;
              const zf::S t1328 = it1326.target;
              const zf::Path hp1432 = zf::Path::one(h1327);
              const zf::Path p1433 = zf::Path::cat(p1431, hp1432);
              const zf::Path p1434 = zf::Path::cat(K3, p1433);
              const zf::S s1435 = zf::mat(st, zf::uni(zf::base(q1311), zf::single(st, p1434)));
              zf::S s1331;
              {
                zf::Acc acc1335(st);
                for (zf::Arcs it1332(st, t1328); it1332.next();) {
                  rt.tick();
                  const zf::Label h1333 = it1332.label;
                  const zf::S t1334 = it1332.target;
                  const zf::Path hp1436 = zf::Path::one(h1333);
                  zf::S s1337;
                  {
                    zf::Acc acc1341(st);
                    for (zf::Arcs it1338(st, t1334); it1338.next();) {
                      rt.tick();
                      const zf::Label h1339 = it1338.label;
                      const zf::S t1340 = it1338.target;
                      const zf::Path hp1437 = zf::Path::one(h1339);
                      const zf::Path p1438 = zf::Path::cat(hp1436, hp1437);
                      zf::S s1343;
                      {
                        zf::Acc acc1347(st);
                        for (zf::Arcs it1344(st, t1340); it1344.next();) {
                          rt.tick();
                          const zf::Label h1345 = it1344.label;
                          const zf::S t1346 = it1344.target;
                          const zf::Path hp1439 = zf::Path::one(h1345);
                          const zf::Path p1440 = zf::Path::cat(p1438, hp1439);
                          zf::S s1349;
                          {
                            zf::Acc acc1353(st);
                            for (zf::Arcs it1350(st, t1346); it1350.next();) {
                              rt.tick();
                              const zf::Label h1351 = it1350.label;
                              const zf::S t1352 = it1350.target;
                              const zf::Path hp1441 = zf::Path::one(h1351);
                              const zf::Path p1442 = zf::Path::cat(p1440, hp1441);
                              const zf::Path p1443 = zf::Path::cat(K4, p1442);
                              const zf::S s1444 = zf::mat(st, zf::uni(zf::base(s1435), zf::single(st, p1443)));
                              zf::S s1355;
                              {
                                zf::Acc acc1359(st);
                                for (zf::Arcs it1356(st, t1352); it1356.next();) {
                                  rt.tick();
                                  const zf::Label h1357 = it1356.label;
                                  const zf::S t1358 = it1356.target;
                                  const zf::Path hp1445 = zf::Path::one(h1357);
                                  zf::S s1361;
                                  {
                                    zf::Acc acc1365(st);
                                    for (zf::Arcs it1362(st, t1358); it1362.next();) {
                                      rt.tick();
                                      const zf::Label h1363 = it1362.label;
                                      const zf::S t1364 = it1362.target;
                                      const zf::Path hp1446 = zf::Path::one(h1363);
                                      const zf::Path p1447 = zf::Path::cat(hp1445, hp1446);
                                      zf::S s1367;
                                      {
                                        zf::Acc acc1371(st);
                                        for (zf::Arcs it1368(st, t1364); it1368.next();) {
                                          rt.tick();
                                          const zf::Label h1369 = it1368.label;
                                          const zf::S t1370 = it1368.target;
                                          const zf::Path hp1448 = zf::Path::one(h1369);
                                          const zf::Path p1449 = zf::Path::cat(p1447, hp1448);
                                          zf::S s1373;
                                          {
                                            zf::Acc acc1377(st);
                                            for (zf::Arcs it1374(st, t1370); it1374.next();) {
                                              rt.tick();
                                              const zf::Label h1375 = it1374.label;
                                              const zf::S t1376 = it1374.target;
                                              const zf::Path hp1450 = zf::Path::one(h1375);
                                              const zf::Path p1451 = zf::Path::cat(p1449, hp1450);
                                              const zf::Path p1452 = zf::Path::cat(K5, p1451);
                                              const zf::S s1453 = zf::mat(st, zf::uni(zf::base(s1444), zf::single(st, p1452)));
                                              zf::S s1379;
                                              {
                                                zf::Acc acc1383(st);
                                                for (zf::Arcs it1380(st, t1376); it1380.next();) {
                                                rt.tick();
                                                const zf::Label h1381 = it1380.label;
                                                const zf::S t1382 = it1380.target;
                                                const zf::Path hp1454 = zf::Path::one(h1381);
                                                zf::S s1385;
                                                {
                                                zf::Acc acc1389(st);
                                                for (zf::Arcs it1386(st, t1382); it1386.next();) {
                                                rt.tick();
                                                const zf::Label h1387 = it1386.label;
                                                const zf::S t1388 = it1386.target;
                                                const zf::Path hp1455 = zf::Path::one(h1387);
                                                const zf::Path p1456 = zf::Path::cat(hp1454, hp1455);
                                                zf::S s1391;
                                                {
                                                zf::Acc acc1395(st);
                                                for (zf::Arcs it1392(st, t1388); it1392.next();) {
                                                rt.tick();
                                                const zf::Label h1393 = it1392.label;
                                                const zf::S t1394 = it1392.target;
                                                const zf::Path hp1457 = zf::Path::one(h1393);
                                                const zf::Path p1458 = zf::Path::cat(p1456, hp1457);
                                                zf::S s1397;
                                                {
                                                zf::Acc acc1401(st);
                                                for (zf::Arcs it1398(st, t1394); it1398.next();) {
                                                rt.tick();
                                                const zf::Label h1399 = it1398.label;
                                                const zf::S t1400 = it1398.target;
                                                const zf::Path hp1459 = zf::Path::one(h1399);
                                                const zf::Path p1460 = zf::Path::cat(p1458, hp1459);
                                                const zf::Path p1461 = zf::Path::cat(K6, p1460);
                                                const zf::S s1462 = zf::mat(st, zf::uni(zf::base(s1453), zf::single(st, p1461)));
                                                zf::S s1403;
                                                {
                                                zf::Acc acc1407(st);
                                                for (zf::Arcs it1404(st, t1400); it1404.next();) {
                                                rt.tick();
                                                const zf::Label h1405 = it1404.label;
                                                const zf::S t1406 = it1404.target;
                                                const zf::Path hp1463 = zf::Path::one(h1405);
                                                zf::S s1409;
                                                {
                                                zf::Acc acc1413(st);
                                                for (zf::Arcs it1410(st, t1406); it1410.next();) {
                                                rt.tick();
                                                const zf::Label h1411 = it1410.label;
                                                const zf::S t1412 = it1410.target;
                                                const zf::Path hp1464 = zf::Path::one(h1411);
                                                const zf::Path p1465 = zf::Path::cat(hp1463, hp1464);
                                                zf::S s1415;
                                                {
                                                zf::Acc acc1419(st);
                                                for (zf::Arcs it1416(st, t1412); it1416.next();) {
                                                rt.tick();
                                                const zf::Label h1417 = it1416.label;
                                                const zf::S t1418 = it1416.target;
                                                const zf::Path hp1466 = zf::Path::one(h1417);
                                                const zf::Path p1467 = zf::Path::cat(p1465, hp1466);
                                                zf::S s1421;
                                                {
                                                zf::Acc acc1425(st);
                                                for (zf::Arcs it1422(st, t1418); it1422.next();) {
                                                rt.tick();
                                                const zf::Label h1423 = it1422.label;
                                                const zf::S t1424 = it1422.target;
                                                const zf::Path hp1468 = zf::Path::one(h1423);
                                                const zf::Path p1469 = zf::Path::cat(p1467, hp1468);
                                                const zf::Path p1470 = zf::Path::cat(K7, p1469);
                                                const zf::S s1471 = zf::mat(st, zf::uni(zf::base(s1462), zf::single(st, p1470)));
                                                const zf::S s1709 = f1473(rt, t1424, s1471);
                                                const zf::S r1426 = s1709;
                                                acc1425.add(r1426);
                                                }
                                                s1421 = acc1425.done();
                                                }
                                                const zf::S r1420 = s1421;
                                                acc1419.add(r1420);
                                                }
                                                s1415 = acc1419.done();
                                                }
                                                const zf::S r1414 = s1415;
                                                acc1413.add(r1414);
                                                }
                                                s1409 = acc1413.done();
                                                }
                                                const zf::S r1408 = s1409;
                                                acc1407.add(r1408);
                                                }
                                                s1403 = acc1407.done();
                                                }
                                                const zf::S r1402 = s1403;
                                                acc1401.add(r1402);
                                                }
                                                s1397 = acc1401.done();
                                                }
                                                const zf::S r1396 = s1397;
                                                acc1395.add(r1396);
                                                }
                                                s1391 = acc1395.done();
                                                }
                                                const zf::S r1390 = s1391;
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
  return s1313;
}
static zf::S f2140(zf::Rt& rt, zf::S q2096, const zf::Path& q2102, zf::S q2139) {
  zf::Store& st = rt.st;
  zf::S s2141;
  {
    zf::Acc acc2145(st);
    for (zf::Arcs it2142(st, q2096); it2142.next();) {
      rt.tick();
      const zf::Label h2143 = it2142.label;
      const zf::S t2144 = it2142.target;
      const zf::Path hp2204 = zf::Path::one(h2143);
      const zf::Path p2205 = zf::Path::cat(q2102, hp2204);
      const zf::Path p2206 = zf::Path::cat(K12, p2205);
      const zf::S s2207 = zf::mat(st, zf::uni(zf::base(q2139), zf::single(st, p2206)));
      zf::S s2147;
      {
        zf::Acc acc2151(st);
        for (zf::Arcs it2148(st, t2144); it2148.next();) {
          rt.tick();
          const zf::Label h2149 = it2148.label;
          const zf::S t2150 = it2148.target;
          const zf::Path hp2208 = zf::Path::one(h2149);
          zf::S s2153;
          {
            zf::Acc acc2157(st);
            for (zf::Arcs it2154(st, t2150); it2154.next();) {
              rt.tick();
              const zf::Label h2155 = it2154.label;
              const zf::S t2156 = it2154.target;
              const zf::Path hp2209 = zf::Path::one(h2155);
              const zf::Path p2210 = zf::Path::cat(hp2208, hp2209);
              zf::S s2159;
              {
                zf::Acc acc2163(st);
                for (zf::Arcs it2160(st, t2156); it2160.next();) {
                  rt.tick();
                  const zf::Label h2161 = it2160.label;
                  const zf::S t2162 = it2160.target;
                  const zf::Path hp2211 = zf::Path::one(h2161);
                  const zf::Path p2212 = zf::Path::cat(p2210, hp2211);
                  zf::S s2165;
                  {
                    zf::Acc acc2169(st);
                    for (zf::Arcs it2166(st, t2162); it2166.next();) {
                      rt.tick();
                      const zf::Label h2167 = it2166.label;
                      const zf::S t2168 = it2166.target;
                      zf::S s2171;
                      {
                        zf::Acc acc2175(st);
                        for (zf::Arcs it2172(st, t2168); it2172.next();) {
                          rt.tick();
                          const zf::Label h2173 = it2172.label;
                          const zf::S t2174 = it2172.target;
                          const zf::Path hp2195 = zf::Path::one(h2173);
                          zf::S s2177;
                          {
                            zf::Acc acc2181(st);
                            for (zf::Arcs it2178(st, t2174); it2178.next();) {
                              rt.tick();
                              const zf::Label h2179 = it2178.label;
                              const zf::S t2180 = it2178.target;
                              const zf::Path hp2196 = zf::Path::one(h2179);
                              const zf::Path p2197 = zf::Path::cat(hp2195, hp2196);
                              zf::S s2183;
                              {
                                zf::Acc acc2187(st);
                                for (zf::Arcs it2184(st, t2180); it2184.next();) {
                                  rt.tick();
                                  const zf::Label h2185 = it2184.label;
                                  const zf::S t2186 = it2184.target;
                                  const zf::Path hp2198 = zf::Path::one(h2185);
                                  const zf::Path p2199 = zf::Path::cat(p2197, hp2198);
                                  zf::S s2189;
                                  {
                                    zf::Acc acc2193(st);
                                    for (zf::Arcs it2190(st, t2186); it2190.next();) {
                                      rt.tick();
                                      const zf::Label h2191 = it2190.label;
                                      const zf::S t2192 = it2190.target;
                                      const zf::Path hp2200 = zf::Path::one(h2191);
                                      const zf::Path p2201 = zf::Path::cat(p2199, hp2200);
                                      const zf::Path p2202 = zf::Path::cat(K13, p2201);
                                      const zf::S r2194 = zf::mat(st, zf::single(st, p2202));
                                      acc2193.add(r2194);
                                    }
                                    s2189 = acc2193.done();
                                  }
                                  const zf::S r2188 = s2189;
                                  acc2187.add(r2188);
                                }
                                s2183 = acc2187.done();
                              }
                              const zf::S r2182 = s2183;
                              acc2181.add(r2182);
                            }
                            s2177 = acc2181.done();
                          }
                          const zf::S r2176 = s2177;
                          acc2175.add(r2176);
                        }
                        s2171 = acc2175.done();
                      }
                      const zf::Path hp2213 = zf::Path::one(h2167);
                      zf::S s2203 = zf::kEmpty;
                      if (zf::has_groups(st, t2168)) {
                        const zf::Path p2214 = zf::Path::cat(p2212, hp2213);
                        const zf::Path p2215 = zf::Path::cat(K14, p2214);
                        s2203 = zf::mat(st, zf::uni(zf::base(s2207), zf::single(st, p2215)));
                      }
                      const zf::S r2170 = zf::mat(st, zf::uni(zf::base(s2171), zf::base(s2203)));
                      acc2169.add(r2170);
                    }
                    s2165 = acc2169.done();
                  }
                  const zf::S r2164 = s2165;
                  acc2163.add(r2164);
                }
                s2159 = acc2163.done();
              }
              const zf::S r2158 = s2159;
              acc2157.add(r2158);
            }
            s2153 = acc2157.done();
          }
          const zf::S r2152 = s2153;
          acc2151.add(r2152);
        }
        s2147 = acc2151.done();
      }
      const zf::S r2146 = s2147;
      acc2145.add(r2146);
    }
    s2141 = acc2145.done();
  }
  return s2141;
}
static zf::S f1981(zf::Rt& rt, zf::S q1935, zf::S q1980) {
  zf::Store& st = rt.st;
  zf::S s1982;
  {
    zf::Acc acc1986(st);
    for (zf::Arcs it1983(st, q1935); it1983.next();) {
      rt.tick();
      const zf::Label h1984 = it1983.label;
      const zf::S t1985 = it1983.target;
      const zf::Path hp2103 = zf::Path::one(h1984);
      zf::S s1988;
      {
        zf::Acc acc1992(st);
        for (zf::Arcs it1989(st, t1985); it1989.next();) {
          rt.tick();
          const zf::Label h1990 = it1989.label;
          const zf::S t1991 = it1989.target;
          const zf::Path hp2104 = zf::Path::one(h1990);
          const zf::Path p2105 = zf::Path::cat(hp2103, hp2104);
          zf::S s1994;
          {
            zf::Acc acc1998(st);
            for (zf::Arcs it1995(st, t1991); it1995.next();) {
              rt.tick();
              const zf::Label h1996 = it1995.label;
              const zf::S t1997 = it1995.target;
              const zf::Path hp2106 = zf::Path::one(h1996);
              const zf::Path p2107 = zf::Path::cat(p2105, hp2106);
              zf::S s2000;
              {
                zf::Acc acc2004(st);
                for (zf::Arcs it2001(st, t1997); it2001.next();) {
                  rt.tick();
                  const zf::Label h2002 = it2001.label;
                  const zf::S t2003 = it2001.target;
                  const zf::Path hp2108 = zf::Path::one(h2002);
                  const zf::Path p2109 = zf::Path::cat(p2107, hp2108);
                  const zf::Path p2110 = zf::Path::cat(K8, p2109);
                  const zf::S s2111 = zf::mat(st, zf::uni(zf::base(q1980), zf::single(st, p2110)));
                  zf::S s2006;
                  {
                    zf::Acc acc2010(st);
                    for (zf::Arcs it2007(st, t2003); it2007.next();) {
                      rt.tick();
                      const zf::Label h2008 = it2007.label;
                      const zf::S t2009 = it2007.target;
                      const zf::Path hp2112 = zf::Path::one(h2008);
                      zf::S s2012;
                      {
                        zf::Acc acc2016(st);
                        for (zf::Arcs it2013(st, t2009); it2013.next();) {
                          rt.tick();
                          const zf::Label h2014 = it2013.label;
                          const zf::S t2015 = it2013.target;
                          const zf::Path hp2113 = zf::Path::one(h2014);
                          const zf::Path p2114 = zf::Path::cat(hp2112, hp2113);
                          zf::S s2018;
                          {
                            zf::Acc acc2022(st);
                            for (zf::Arcs it2019(st, t2015); it2019.next();) {
                              rt.tick();
                              const zf::Label h2020 = it2019.label;
                              const zf::S t2021 = it2019.target;
                              const zf::Path hp2115 = zf::Path::one(h2020);
                              const zf::Path p2116 = zf::Path::cat(p2114, hp2115);
                              zf::S s2024;
                              {
                                zf::Acc acc2028(st);
                                for (zf::Arcs it2025(st, t2021); it2025.next();) {
                                  rt.tick();
                                  const zf::Label h2026 = it2025.label;
                                  const zf::S t2027 = it2025.target;
                                  const zf::Path hp2117 = zf::Path::one(h2026);
                                  const zf::Path p2118 = zf::Path::cat(p2116, hp2117);
                                  const zf::Path p2119 = zf::Path::cat(K9, p2118);
                                  const zf::S s2120 = zf::mat(st, zf::uni(zf::base(s2111), zf::single(st, p2119)));
                                  zf::S s2030;
                                  {
                                    zf::Acc acc2034(st);
                                    for (zf::Arcs it2031(st, t2027); it2031.next();) {
                                      rt.tick();
                                      const zf::Label h2032 = it2031.label;
                                      const zf::S t2033 = it2031.target;
                                      const zf::Path hp2121 = zf::Path::one(h2032);
                                      zf::S s2036;
                                      {
                                        zf::Acc acc2040(st);
                                        for (zf::Arcs it2037(st, t2033); it2037.next();) {
                                          rt.tick();
                                          const zf::Label h2038 = it2037.label;
                                          const zf::S t2039 = it2037.target;
                                          const zf::Path hp2122 = zf::Path::one(h2038);
                                          const zf::Path p2123 = zf::Path::cat(hp2121, hp2122);
                                          zf::S s2042;
                                          {
                                            zf::Acc acc2046(st);
                                            for (zf::Arcs it2043(st, t2039); it2043.next();) {
                                              rt.tick();
                                              const zf::Label h2044 = it2043.label;
                                              const zf::S t2045 = it2043.target;
                                              const zf::Path hp2124 = zf::Path::one(h2044);
                                              const zf::Path p2125 = zf::Path::cat(p2123, hp2124);
                                              zf::S s2048;
                                              {
                                                zf::Acc acc2052(st);
                                                for (zf::Arcs it2049(st, t2045); it2049.next();) {
                                                rt.tick();
                                                const zf::Label h2050 = it2049.label;
                                                const zf::S t2051 = it2049.target;
                                                const zf::Path hp2126 = zf::Path::one(h2050);
                                                const zf::Path p2127 = zf::Path::cat(p2125, hp2126);
                                                const zf::Path p2128 = zf::Path::cat(K10, p2127);
                                                const zf::S s2129 = zf::mat(st, zf::uni(zf::base(s2120), zf::single(st, p2128)));
                                                zf::S s2054;
                                                {
                                                zf::Acc acc2058(st);
                                                for (zf::Arcs it2055(st, t2051); it2055.next();) {
                                                rt.tick();
                                                const zf::Label h2056 = it2055.label;
                                                const zf::S t2057 = it2055.target;
                                                const zf::Path hp2130 = zf::Path::one(h2056);
                                                zf::S s2060;
                                                {
                                                zf::Acc acc2064(st);
                                                for (zf::Arcs it2061(st, t2057); it2061.next();) {
                                                rt.tick();
                                                const zf::Label h2062 = it2061.label;
                                                const zf::S t2063 = it2061.target;
                                                const zf::Path hp2131 = zf::Path::one(h2062);
                                                const zf::Path p2132 = zf::Path::cat(hp2130, hp2131);
                                                zf::S s2066;
                                                {
                                                zf::Acc acc2070(st);
                                                for (zf::Arcs it2067(st, t2063); it2067.next();) {
                                                rt.tick();
                                                const zf::Label h2068 = it2067.label;
                                                const zf::S t2069 = it2067.target;
                                                const zf::Path hp2133 = zf::Path::one(h2068);
                                                const zf::Path p2134 = zf::Path::cat(p2132, hp2133);
                                                zf::S s2072;
                                                {
                                                zf::Acc acc2076(st);
                                                for (zf::Arcs it2073(st, t2069); it2073.next();) {
                                                rt.tick();
                                                const zf::Label h2074 = it2073.label;
                                                const zf::S t2075 = it2073.target;
                                                const zf::Path hp2135 = zf::Path::one(h2074);
                                                const zf::Path p2136 = zf::Path::cat(p2134, hp2135);
                                                const zf::Path p2137 = zf::Path::cat(K11, p2136);
                                                const zf::S s2138 = zf::mat(st, zf::uni(zf::base(s2129), zf::single(st, p2137)));
                                                zf::S s2078;
                                                {
                                                zf::Acc acc2082(st);
                                                for (zf::Arcs it2079(st, t2075); it2079.next();) {
                                                rt.tick();
                                                const zf::Label h2080 = it2079.label;
                                                const zf::S t2081 = it2079.target;
                                                const zf::Path hp2097 = zf::Path::one(h2080);
                                                zf::S s2084;
                                                {
                                                zf::Acc acc2088(st);
                                                for (zf::Arcs it2085(st, t2081); it2085.next();) {
                                                rt.tick();
                                                const zf::Label h2086 = it2085.label;
                                                const zf::S t2087 = it2085.target;
                                                const zf::Path hp2098 = zf::Path::one(h2086);
                                                const zf::Path p2099 = zf::Path::cat(hp2097, hp2098);
                                                zf::S s2090;
                                                {
                                                zf::Acc acc2094(st);
                                                for (zf::Arcs it2091(st, t2087); it2091.next();) {
                                                rt.tick();
                                                const zf::Label h2092 = it2091.label;
                                                const zf::S t2093 = it2091.target;
                                                const zf::Path hp2100 = zf::Path::one(h2092);
                                                const zf::Path p2101 = zf::Path::cat(p2099, hp2100);
                                                const zf::S s2216 = f2140(rt, t2093, p2101, s2138);
                                                const zf::S r2095 = s2216;
                                                acc2094.add(r2095);
                                                }
                                                s2090 = acc2094.done();
                                                }
                                                const zf::S r2089 = s2090;
                                                acc2088.add(r2089);
                                                }
                                                s2084 = acc2088.done();
                                                }
                                                const zf::S r2083 = s2084;
                                                acc2082.add(r2083);
                                                }
                                                s2078 = acc2082.done();
                                                }
                                                const zf::S r2077 = s2078;
                                                acc2076.add(r2077);
                                                }
                                                s2072 = acc2076.done();
                                                }
                                                const zf::S r2071 = s2072;
                                                acc2070.add(r2071);
                                                }
                                                s2066 = acc2070.done();
                                                }
                                                const zf::S r2065 = s2066;
                                                acc2064.add(r2065);
                                                }
                                                s2060 = acc2064.done();
                                                }
                                                const zf::S r2059 = s2060;
                                                acc2058.add(r2059);
                                                }
                                                s2054 = acc2058.done();
                                                }
                                                const zf::S r2053 = s2054;
                                                acc2052.add(r2053);
                                                }
                                                s2048 = acc2052.done();
                                              }
                                              const zf::S r2047 = s2048;
                                              acc2046.add(r2047);
                                            }
                                            s2042 = acc2046.done();
                                          }
                                          const zf::S r2041 = s2042;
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
  return s1982;
}
static zf::S f1820(zf::Rt& rt, zf::S q1789, const zf::Path& q1791, zf::S q1819) {
  zf::Store& st = rt.st;
  zf::S s1821;
  {
    zf::Acc acc1825(st);
    for (zf::Arcs it1822(st, q1789); it1822.next();) {
      rt.tick();
      const zf::Label h1823 = it1822.label;
      const zf::S t1824 = it1822.target;
      const zf::Path hp1936 = zf::Path::one(h1823);
      const zf::Path p1937 = zf::Path::cat(q1791, hp1936);
      zf::S s1827;
      {
        zf::Acc acc1831(st);
        for (zf::Arcs it1828(st, t1824); it1828.next();) {
          rt.tick();
          const zf::Label h1829 = it1828.label;
          const zf::S t1830 = it1828.target;
          const zf::Path hp1938 = zf::Path::one(h1829);
          const zf::Path p1939 = zf::Path::cat(p1937, hp1938);
          zf::S s1833;
          {
            zf::Acc acc1837(st);
            for (zf::Arcs it1834(st, t1830); it1834.next();) {
              rt.tick();
              const zf::Label h1835 = it1834.label;
              const zf::S t1836 = it1834.target;
              const zf::Path hp1940 = zf::Path::one(h1835);
              const zf::Path p1941 = zf::Path::cat(p1939, hp1940);
              const zf::Path p1942 = zf::Path::cat(K3, p1941);
              const zf::S s1943 = zf::mat(st, zf::uni(zf::base(q1819), zf::single(st, p1942)));
              zf::S s1839;
              {
                zf::Acc acc1843(st);
                for (zf::Arcs it1840(st, t1836); it1840.next();) {
                  rt.tick();
                  const zf::Label h1841 = it1840.label;
                  const zf::S t1842 = it1840.target;
                  const zf::Path hp1944 = zf::Path::one(h1841);
                  zf::S s1845;
                  {
                    zf::Acc acc1849(st);
                    for (zf::Arcs it1846(st, t1842); it1846.next();) {
                      rt.tick();
                      const zf::Label h1847 = it1846.label;
                      const zf::S t1848 = it1846.target;
                      const zf::Path hp1945 = zf::Path::one(h1847);
                      const zf::Path p1946 = zf::Path::cat(hp1944, hp1945);
                      zf::S s1851;
                      {
                        zf::Acc acc1855(st);
                        for (zf::Arcs it1852(st, t1848); it1852.next();) {
                          rt.tick();
                          const zf::Label h1853 = it1852.label;
                          const zf::S t1854 = it1852.target;
                          const zf::Path hp1947 = zf::Path::one(h1853);
                          const zf::Path p1948 = zf::Path::cat(p1946, hp1947);
                          zf::S s1857;
                          {
                            zf::Acc acc1861(st);
                            for (zf::Arcs it1858(st, t1854); it1858.next();) {
                              rt.tick();
                              const zf::Label h1859 = it1858.label;
                              const zf::S t1860 = it1858.target;
                              const zf::Path hp1949 = zf::Path::one(h1859);
                              const zf::Path p1950 = zf::Path::cat(p1948, hp1949);
                              const zf::Path p1951 = zf::Path::cat(K4, p1950);
                              const zf::S s1952 = zf::mat(st, zf::uni(zf::base(s1943), zf::single(st, p1951)));
                              zf::S s1863;
                              {
                                zf::Acc acc1867(st);
                                for (zf::Arcs it1864(st, t1860); it1864.next();) {
                                  rt.tick();
                                  const zf::Label h1865 = it1864.label;
                                  const zf::S t1866 = it1864.target;
                                  const zf::Path hp1953 = zf::Path::one(h1865);
                                  zf::S s1869;
                                  {
                                    zf::Acc acc1873(st);
                                    for (zf::Arcs it1870(st, t1866); it1870.next();) {
                                      rt.tick();
                                      const zf::Label h1871 = it1870.label;
                                      const zf::S t1872 = it1870.target;
                                      const zf::Path hp1954 = zf::Path::one(h1871);
                                      const zf::Path p1955 = zf::Path::cat(hp1953, hp1954);
                                      zf::S s1875;
                                      {
                                        zf::Acc acc1879(st);
                                        for (zf::Arcs it1876(st, t1872); it1876.next();) {
                                          rt.tick();
                                          const zf::Label h1877 = it1876.label;
                                          const zf::S t1878 = it1876.target;
                                          const zf::Path hp1956 = zf::Path::one(h1877);
                                          const zf::Path p1957 = zf::Path::cat(p1955, hp1956);
                                          zf::S s1881;
                                          {
                                            zf::Acc acc1885(st);
                                            for (zf::Arcs it1882(st, t1878); it1882.next();) {
                                              rt.tick();
                                              const zf::Label h1883 = it1882.label;
                                              const zf::S t1884 = it1882.target;
                                              const zf::Path hp1958 = zf::Path::one(h1883);
                                              const zf::Path p1959 = zf::Path::cat(p1957, hp1958);
                                              const zf::Path p1960 = zf::Path::cat(K5, p1959);
                                              const zf::S s1961 = zf::mat(st, zf::uni(zf::base(s1952), zf::single(st, p1960)));
                                              zf::S s1887;
                                              {
                                                zf::Acc acc1891(st);
                                                for (zf::Arcs it1888(st, t1884); it1888.next();) {
                                                rt.tick();
                                                const zf::Label h1889 = it1888.label;
                                                const zf::S t1890 = it1888.target;
                                                const zf::Path hp1962 = zf::Path::one(h1889);
                                                zf::S s1893;
                                                {
                                                zf::Acc acc1897(st);
                                                for (zf::Arcs it1894(st, t1890); it1894.next();) {
                                                rt.tick();
                                                const zf::Label h1895 = it1894.label;
                                                const zf::S t1896 = it1894.target;
                                                const zf::Path hp1963 = zf::Path::one(h1895);
                                                const zf::Path p1964 = zf::Path::cat(hp1962, hp1963);
                                                zf::S s1899;
                                                {
                                                zf::Acc acc1903(st);
                                                for (zf::Arcs it1900(st, t1896); it1900.next();) {
                                                rt.tick();
                                                const zf::Label h1901 = it1900.label;
                                                const zf::S t1902 = it1900.target;
                                                const zf::Path hp1965 = zf::Path::one(h1901);
                                                const zf::Path p1966 = zf::Path::cat(p1964, hp1965);
                                                zf::S s1905;
                                                {
                                                zf::Acc acc1909(st);
                                                for (zf::Arcs it1906(st, t1902); it1906.next();) {
                                                rt.tick();
                                                const zf::Label h1907 = it1906.label;
                                                const zf::S t1908 = it1906.target;
                                                const zf::Path hp1967 = zf::Path::one(h1907);
                                                const zf::Path p1968 = zf::Path::cat(p1966, hp1967);
                                                const zf::Path p1969 = zf::Path::cat(K6, p1968);
                                                const zf::S s1970 = zf::mat(st, zf::uni(zf::base(s1961), zf::single(st, p1969)));
                                                zf::S s1911;
                                                {
                                                zf::Acc acc1915(st);
                                                for (zf::Arcs it1912(st, t1908); it1912.next();) {
                                                rt.tick();
                                                const zf::Label h1913 = it1912.label;
                                                const zf::S t1914 = it1912.target;
                                                const zf::Path hp1971 = zf::Path::one(h1913);
                                                zf::S s1917;
                                                {
                                                zf::Acc acc1921(st);
                                                for (zf::Arcs it1918(st, t1914); it1918.next();) {
                                                rt.tick();
                                                const zf::Label h1919 = it1918.label;
                                                const zf::S t1920 = it1918.target;
                                                const zf::Path hp1972 = zf::Path::one(h1919);
                                                const zf::Path p1973 = zf::Path::cat(hp1971, hp1972);
                                                zf::S s1923;
                                                {
                                                zf::Acc acc1927(st);
                                                for (zf::Arcs it1924(st, t1920); it1924.next();) {
                                                rt.tick();
                                                const zf::Label h1925 = it1924.label;
                                                const zf::S t1926 = it1924.target;
                                                const zf::Path hp1974 = zf::Path::one(h1925);
                                                const zf::Path p1975 = zf::Path::cat(p1973, hp1974);
                                                zf::S s1929;
                                                {
                                                zf::Acc acc1933(st);
                                                for (zf::Arcs it1930(st, t1926); it1930.next();) {
                                                rt.tick();
                                                const zf::Label h1931 = it1930.label;
                                                const zf::S t1932 = it1930.target;
                                                const zf::Path hp1976 = zf::Path::one(h1931);
                                                const zf::Path p1977 = zf::Path::cat(p1975, hp1976);
                                                const zf::Path p1978 = zf::Path::cat(K7, p1977);
                                                const zf::S s1979 = zf::mat(st, zf::uni(zf::base(s1970), zf::single(st, p1978)));
                                                const zf::S s2217 = f1981(rt, t1932, s1979);
                                                const zf::S r1934 = s2217;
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
                                                s1911 = acc1915.done();
                                                }
                                                const zf::S r1910 = s1911;
                                                acc1909.add(r1910);
                                                }
                                                s1905 = acc1909.done();
                                                }
                                                const zf::S r1904 = s1905;
                                                acc1903.add(r1904);
                                                }
                                                s1899 = acc1903.done();
                                                }
                                                const zf::S r1898 = s1899;
                                                acc1897.add(r1898);
                                                }
                                                s1893 = acc1897.done();
                                                }
                                                const zf::S r1892 = s1893;
                                                acc1891.add(r1892);
                                                }
                                                s1887 = acc1891.done();
                                              }
                                              const zf::S r1886 = s1887;
                                              acc1885.add(r1886);
                                            }
                                            s1881 = acc1885.done();
                                          }
                                          const zf::S r1880 = s1881;
                                          acc1879.add(r1880);
                                        }
                                        s1875 = acc1879.done();
                                      }
                                      const zf::S r1874 = s1875;
                                      acc1873.add(r1874);
                                    }
                                    s1869 = acc1873.done();
                                  }
                                  const zf::S r1868 = s1869;
                                  acc1867.add(r1868);
                                }
                                s1863 = acc1867.done();
                              }
                              const zf::S r1862 = s1863;
                              acc1861.add(r1862);
                            }
                            s1857 = acc1861.done();
                          }
                          const zf::S r1856 = s1857;
                          acc1855.add(r1856);
                        }
                        s1851 = acc1855.done();
                      }
                      const zf::S r1850 = s1851;
                      acc1849.add(r1850);
                    }
                    s1845 = acc1849.done();
                  }
                  const zf::S r1844 = s1845;
                  acc1843.add(r1844);
                }
                s1839 = acc1843.done();
              }
              const zf::S r1838 = s1839;
              acc1837.add(r1838);
            }
            s1833 = acc1837.done();
          }
          const zf::S r1832 = s1833;
          acc1831.add(r1832);
        }
        s1827 = acc1831.done();
      }
      const zf::S r1826 = s1827;
      acc1825.add(r1826);
    }
    s1821 = acc1825.done();
  }
  return s1821;
}
static zf::S f2648(zf::Rt& rt, zf::S q2604, const zf::Path& q2610, zf::S q2647) {
  zf::Store& st = rt.st;
  zf::S s2649;
  {
    zf::Acc acc2653(st);
    for (zf::Arcs it2650(st, q2604); it2650.next();) {
      rt.tick();
      const zf::Label h2651 = it2650.label;
      const zf::S t2652 = it2650.target;
      const zf::Path hp2712 = zf::Path::one(h2651);
      const zf::Path p2713 = zf::Path::cat(q2610, hp2712);
      const zf::Path p2714 = zf::Path::cat(K12, p2713);
      const zf::S s2715 = zf::mat(st, zf::uni(zf::base(q2647), zf::single(st, p2714)));
      zf::S s2655;
      {
        zf::Acc acc2659(st);
        for (zf::Arcs it2656(st, t2652); it2656.next();) {
          rt.tick();
          const zf::Label h2657 = it2656.label;
          const zf::S t2658 = it2656.target;
          const zf::Path hp2716 = zf::Path::one(h2657);
          zf::S s2661;
          {
            zf::Acc acc2665(st);
            for (zf::Arcs it2662(st, t2658); it2662.next();) {
              rt.tick();
              const zf::Label h2663 = it2662.label;
              const zf::S t2664 = it2662.target;
              const zf::Path hp2717 = zf::Path::one(h2663);
              const zf::Path p2718 = zf::Path::cat(hp2716, hp2717);
              zf::S s2667;
              {
                zf::Acc acc2671(st);
                for (zf::Arcs it2668(st, t2664); it2668.next();) {
                  rt.tick();
                  const zf::Label h2669 = it2668.label;
                  const zf::S t2670 = it2668.target;
                  const zf::Path hp2719 = zf::Path::one(h2669);
                  const zf::Path p2720 = zf::Path::cat(p2718, hp2719);
                  zf::S s2673;
                  {
                    zf::Acc acc2677(st);
                    for (zf::Arcs it2674(st, t2670); it2674.next();) {
                      rt.tick();
                      const zf::Label h2675 = it2674.label;
                      const zf::S t2676 = it2674.target;
                      zf::S s2679;
                      {
                        zf::Acc acc2683(st);
                        for (zf::Arcs it2680(st, t2676); it2680.next();) {
                          rt.tick();
                          const zf::Label h2681 = it2680.label;
                          const zf::S t2682 = it2680.target;
                          const zf::Path hp2703 = zf::Path::one(h2681);
                          zf::S s2685;
                          {
                            zf::Acc acc2689(st);
                            for (zf::Arcs it2686(st, t2682); it2686.next();) {
                              rt.tick();
                              const zf::Label h2687 = it2686.label;
                              const zf::S t2688 = it2686.target;
                              const zf::Path hp2704 = zf::Path::one(h2687);
                              const zf::Path p2705 = zf::Path::cat(hp2703, hp2704);
                              zf::S s2691;
                              {
                                zf::Acc acc2695(st);
                                for (zf::Arcs it2692(st, t2688); it2692.next();) {
                                  rt.tick();
                                  const zf::Label h2693 = it2692.label;
                                  const zf::S t2694 = it2692.target;
                                  const zf::Path hp2706 = zf::Path::one(h2693);
                                  const zf::Path p2707 = zf::Path::cat(p2705, hp2706);
                                  zf::S s2697;
                                  {
                                    zf::Acc acc2701(st);
                                    for (zf::Arcs it2698(st, t2694); it2698.next();) {
                                      rt.tick();
                                      const zf::Label h2699 = it2698.label;
                                      const zf::S t2700 = it2698.target;
                                      const zf::Path hp2708 = zf::Path::one(h2699);
                                      const zf::Path p2709 = zf::Path::cat(p2707, hp2708);
                                      const zf::Path p2710 = zf::Path::cat(K13, p2709);
                                      const zf::S r2702 = zf::mat(st, zf::single(st, p2710));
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
                      const zf::Path hp2721 = zf::Path::one(h2675);
                      zf::S s2711 = zf::kEmpty;
                      if (zf::has_groups(st, t2676)) {
                        const zf::Path p2722 = zf::Path::cat(p2720, hp2721);
                        const zf::Path p2723 = zf::Path::cat(K14, p2722);
                        s2711 = zf::mat(st, zf::uni(zf::base(s2715), zf::single(st, p2723)));
                      }
                      const zf::S r2678 = zf::mat(st, zf::uni(zf::base(s2679), zf::base(s2711)));
                      acc2677.add(r2678);
                    }
                    s2673 = acc2677.done();
                  }
                  const zf::S r2672 = s2673;
                  acc2671.add(r2672);
                }
                s2667 = acc2671.done();
              }
              const zf::S r2666 = s2667;
              acc2665.add(r2666);
            }
            s2661 = acc2665.done();
          }
          const zf::S r2660 = s2661;
          acc2659.add(r2660);
        }
        s2655 = acc2659.done();
      }
      const zf::S r2654 = s2655;
      acc2653.add(r2654);
    }
    s2649 = acc2653.done();
  }
  return s2649;
}
static zf::S f2489(zf::Rt& rt, zf::S q2443, zf::S q2488) {
  zf::Store& st = rt.st;
  zf::S s2490;
  {
    zf::Acc acc2494(st);
    for (zf::Arcs it2491(st, q2443); it2491.next();) {
      rt.tick();
      const zf::Label h2492 = it2491.label;
      const zf::S t2493 = it2491.target;
      const zf::Path hp2611 = zf::Path::one(h2492);
      zf::S s2496;
      {
        zf::Acc acc2500(st);
        for (zf::Arcs it2497(st, t2493); it2497.next();) {
          rt.tick();
          const zf::Label h2498 = it2497.label;
          const zf::S t2499 = it2497.target;
          const zf::Path hp2612 = zf::Path::one(h2498);
          const zf::Path p2613 = zf::Path::cat(hp2611, hp2612);
          zf::S s2502;
          {
            zf::Acc acc2506(st);
            for (zf::Arcs it2503(st, t2499); it2503.next();) {
              rt.tick();
              const zf::Label h2504 = it2503.label;
              const zf::S t2505 = it2503.target;
              const zf::Path hp2614 = zf::Path::one(h2504);
              const zf::Path p2615 = zf::Path::cat(p2613, hp2614);
              zf::S s2508;
              {
                zf::Acc acc2512(st);
                for (zf::Arcs it2509(st, t2505); it2509.next();) {
                  rt.tick();
                  const zf::Label h2510 = it2509.label;
                  const zf::S t2511 = it2509.target;
                  const zf::Path hp2616 = zf::Path::one(h2510);
                  const zf::Path p2617 = zf::Path::cat(p2615, hp2616);
                  const zf::Path p2618 = zf::Path::cat(K8, p2617);
                  const zf::S s2619 = zf::mat(st, zf::uni(zf::base(q2488), zf::single(st, p2618)));
                  zf::S s2514;
                  {
                    zf::Acc acc2518(st);
                    for (zf::Arcs it2515(st, t2511); it2515.next();) {
                      rt.tick();
                      const zf::Label h2516 = it2515.label;
                      const zf::S t2517 = it2515.target;
                      const zf::Path hp2620 = zf::Path::one(h2516);
                      zf::S s2520;
                      {
                        zf::Acc acc2524(st);
                        for (zf::Arcs it2521(st, t2517); it2521.next();) {
                          rt.tick();
                          const zf::Label h2522 = it2521.label;
                          const zf::S t2523 = it2521.target;
                          const zf::Path hp2621 = zf::Path::one(h2522);
                          const zf::Path p2622 = zf::Path::cat(hp2620, hp2621);
                          zf::S s2526;
                          {
                            zf::Acc acc2530(st);
                            for (zf::Arcs it2527(st, t2523); it2527.next();) {
                              rt.tick();
                              const zf::Label h2528 = it2527.label;
                              const zf::S t2529 = it2527.target;
                              const zf::Path hp2623 = zf::Path::one(h2528);
                              const zf::Path p2624 = zf::Path::cat(p2622, hp2623);
                              zf::S s2532;
                              {
                                zf::Acc acc2536(st);
                                for (zf::Arcs it2533(st, t2529); it2533.next();) {
                                  rt.tick();
                                  const zf::Label h2534 = it2533.label;
                                  const zf::S t2535 = it2533.target;
                                  const zf::Path hp2625 = zf::Path::one(h2534);
                                  const zf::Path p2626 = zf::Path::cat(p2624, hp2625);
                                  const zf::Path p2627 = zf::Path::cat(K9, p2626);
                                  const zf::S s2628 = zf::mat(st, zf::uni(zf::base(s2619), zf::single(st, p2627)));
                                  zf::S s2538;
                                  {
                                    zf::Acc acc2542(st);
                                    for (zf::Arcs it2539(st, t2535); it2539.next();) {
                                      rt.tick();
                                      const zf::Label h2540 = it2539.label;
                                      const zf::S t2541 = it2539.target;
                                      const zf::Path hp2629 = zf::Path::one(h2540);
                                      zf::S s2544;
                                      {
                                        zf::Acc acc2548(st);
                                        for (zf::Arcs it2545(st, t2541); it2545.next();) {
                                          rt.tick();
                                          const zf::Label h2546 = it2545.label;
                                          const zf::S t2547 = it2545.target;
                                          const zf::Path hp2630 = zf::Path::one(h2546);
                                          const zf::Path p2631 = zf::Path::cat(hp2629, hp2630);
                                          zf::S s2550;
                                          {
                                            zf::Acc acc2554(st);
                                            for (zf::Arcs it2551(st, t2547); it2551.next();) {
                                              rt.tick();
                                              const zf::Label h2552 = it2551.label;
                                              const zf::S t2553 = it2551.target;
                                              const zf::Path hp2632 = zf::Path::one(h2552);
                                              const zf::Path p2633 = zf::Path::cat(p2631, hp2632);
                                              zf::S s2556;
                                              {
                                                zf::Acc acc2560(st);
                                                for (zf::Arcs it2557(st, t2553); it2557.next();) {
                                                rt.tick();
                                                const zf::Label h2558 = it2557.label;
                                                const zf::S t2559 = it2557.target;
                                                const zf::Path hp2634 = zf::Path::one(h2558);
                                                const zf::Path p2635 = zf::Path::cat(p2633, hp2634);
                                                const zf::Path p2636 = zf::Path::cat(K10, p2635);
                                                const zf::S s2637 = zf::mat(st, zf::uni(zf::base(s2628), zf::single(st, p2636)));
                                                zf::S s2562;
                                                {
                                                zf::Acc acc2566(st);
                                                for (zf::Arcs it2563(st, t2559); it2563.next();) {
                                                rt.tick();
                                                const zf::Label h2564 = it2563.label;
                                                const zf::S t2565 = it2563.target;
                                                const zf::Path hp2638 = zf::Path::one(h2564);
                                                zf::S s2568;
                                                {
                                                zf::Acc acc2572(st);
                                                for (zf::Arcs it2569(st, t2565); it2569.next();) {
                                                rt.tick();
                                                const zf::Label h2570 = it2569.label;
                                                const zf::S t2571 = it2569.target;
                                                const zf::Path hp2639 = zf::Path::one(h2570);
                                                const zf::Path p2640 = zf::Path::cat(hp2638, hp2639);
                                                zf::S s2574;
                                                {
                                                zf::Acc acc2578(st);
                                                for (zf::Arcs it2575(st, t2571); it2575.next();) {
                                                rt.tick();
                                                const zf::Label h2576 = it2575.label;
                                                const zf::S t2577 = it2575.target;
                                                const zf::Path hp2641 = zf::Path::one(h2576);
                                                const zf::Path p2642 = zf::Path::cat(p2640, hp2641);
                                                zf::S s2580;
                                                {
                                                zf::Acc acc2584(st);
                                                for (zf::Arcs it2581(st, t2577); it2581.next();) {
                                                rt.tick();
                                                const zf::Label h2582 = it2581.label;
                                                const zf::S t2583 = it2581.target;
                                                const zf::Path hp2643 = zf::Path::one(h2582);
                                                const zf::Path p2644 = zf::Path::cat(p2642, hp2643);
                                                const zf::Path p2645 = zf::Path::cat(K11, p2644);
                                                const zf::S s2646 = zf::mat(st, zf::uni(zf::base(s2637), zf::single(st, p2645)));
                                                zf::S s2586;
                                                {
                                                zf::Acc acc2590(st);
                                                for (zf::Arcs it2587(st, t2583); it2587.next();) {
                                                rt.tick();
                                                const zf::Label h2588 = it2587.label;
                                                const zf::S t2589 = it2587.target;
                                                const zf::Path hp2605 = zf::Path::one(h2588);
                                                zf::S s2592;
                                                {
                                                zf::Acc acc2596(st);
                                                for (zf::Arcs it2593(st, t2589); it2593.next();) {
                                                rt.tick();
                                                const zf::Label h2594 = it2593.label;
                                                const zf::S t2595 = it2593.target;
                                                const zf::Path hp2606 = zf::Path::one(h2594);
                                                const zf::Path p2607 = zf::Path::cat(hp2605, hp2606);
                                                zf::S s2598;
                                                {
                                                zf::Acc acc2602(st);
                                                for (zf::Arcs it2599(st, t2595); it2599.next();) {
                                                rt.tick();
                                                const zf::Label h2600 = it2599.label;
                                                const zf::S t2601 = it2599.target;
                                                const zf::Path hp2608 = zf::Path::one(h2600);
                                                const zf::Path p2609 = zf::Path::cat(p2607, hp2608);
                                                const zf::S s2724 = f2648(rt, t2601, p2609, s2646);
                                                const zf::S r2603 = s2724;
                                                acc2602.add(r2603);
                                                }
                                                s2598 = acc2602.done();
                                                }
                                                const zf::S r2597 = s2598;
                                                acc2596.add(r2597);
                                                }
                                                s2592 = acc2596.done();
                                                }
                                                const zf::S r2591 = s2592;
                                                acc2590.add(r2591);
                                                }
                                                s2586 = acc2590.done();
                                                }
                                                const zf::S r2585 = s2586;
                                                acc2584.add(r2585);
                                                }
                                                s2580 = acc2584.done();
                                                }
                                                const zf::S r2579 = s2580;
                                                acc2578.add(r2579);
                                                }
                                                s2574 = acc2578.done();
                                                }
                                                const zf::S r2573 = s2574;
                                                acc2572.add(r2573);
                                                }
                                                s2568 = acc2572.done();
                                                }
                                                const zf::S r2567 = s2568;
                                                acc2566.add(r2567);
                                                }
                                                s2562 = acc2566.done();
                                                }
                                                const zf::S r2561 = s2562;
                                                acc2560.add(r2561);
                                                }
                                                s2556 = acc2560.done();
                                              }
                                              const zf::S r2555 = s2556;
                                              acc2554.add(r2555);
                                            }
                                            s2550 = acc2554.done();
                                          }
                                          const zf::S r2549 = s2550;
                                          acc2548.add(r2549);
                                        }
                                        s2544 = acc2548.done();
                                      }
                                      const zf::S r2543 = s2544;
                                      acc2542.add(r2543);
                                    }
                                    s2538 = acc2542.done();
                                  }
                                  const zf::S r2537 = s2538;
                                  acc2536.add(r2537);
                                }
                                s2532 = acc2536.done();
                              }
                              const zf::S r2531 = s2532;
                              acc2530.add(r2531);
                            }
                            s2526 = acc2530.done();
                          }
                          const zf::S r2525 = s2526;
                          acc2524.add(r2525);
                        }
                        s2520 = acc2524.done();
                      }
                      const zf::S r2519 = s2520;
                      acc2518.add(r2519);
                    }
                    s2514 = acc2518.done();
                  }
                  const zf::S r2513 = s2514;
                  acc2512.add(r2513);
                }
                s2508 = acc2512.done();
              }
              const zf::S r2507 = s2508;
              acc2506.add(r2507);
            }
            s2502 = acc2506.done();
          }
          const zf::S r2501 = s2502;
          acc2500.add(r2501);
        }
        s2496 = acc2500.done();
      }
      const zf::S r2495 = s2496;
      acc2494.add(r2495);
    }
    s2490 = acc2494.done();
  }
  return s2490;
}
static zf::S f2328(zf::Rt& rt, zf::S q2297, const zf::Path& q2299, zf::S q2327) {
  zf::Store& st = rt.st;
  zf::S s2329;
  {
    zf::Acc acc2333(st);
    for (zf::Arcs it2330(st, q2297); it2330.next();) {
      rt.tick();
      const zf::Label h2331 = it2330.label;
      const zf::S t2332 = it2330.target;
      const zf::Path hp2444 = zf::Path::one(h2331);
      const zf::Path p2445 = zf::Path::cat(q2299, hp2444);
      zf::S s2335;
      {
        zf::Acc acc2339(st);
        for (zf::Arcs it2336(st, t2332); it2336.next();) {
          rt.tick();
          const zf::Label h2337 = it2336.label;
          const zf::S t2338 = it2336.target;
          const zf::Path hp2446 = zf::Path::one(h2337);
          const zf::Path p2447 = zf::Path::cat(p2445, hp2446);
          zf::S s2341;
          {
            zf::Acc acc2345(st);
            for (zf::Arcs it2342(st, t2338); it2342.next();) {
              rt.tick();
              const zf::Label h2343 = it2342.label;
              const zf::S t2344 = it2342.target;
              const zf::Path hp2448 = zf::Path::one(h2343);
              const zf::Path p2449 = zf::Path::cat(p2447, hp2448);
              const zf::Path p2450 = zf::Path::cat(K3, p2449);
              const zf::S s2451 = zf::mat(st, zf::uni(zf::base(q2327), zf::single(st, p2450)));
              zf::S s2347;
              {
                zf::Acc acc2351(st);
                for (zf::Arcs it2348(st, t2344); it2348.next();) {
                  rt.tick();
                  const zf::Label h2349 = it2348.label;
                  const zf::S t2350 = it2348.target;
                  const zf::Path hp2452 = zf::Path::one(h2349);
                  zf::S s2353;
                  {
                    zf::Acc acc2357(st);
                    for (zf::Arcs it2354(st, t2350); it2354.next();) {
                      rt.tick();
                      const zf::Label h2355 = it2354.label;
                      const zf::S t2356 = it2354.target;
                      const zf::Path hp2453 = zf::Path::one(h2355);
                      const zf::Path p2454 = zf::Path::cat(hp2452, hp2453);
                      zf::S s2359;
                      {
                        zf::Acc acc2363(st);
                        for (zf::Arcs it2360(st, t2356); it2360.next();) {
                          rt.tick();
                          const zf::Label h2361 = it2360.label;
                          const zf::S t2362 = it2360.target;
                          const zf::Path hp2455 = zf::Path::one(h2361);
                          const zf::Path p2456 = zf::Path::cat(p2454, hp2455);
                          zf::S s2365;
                          {
                            zf::Acc acc2369(st);
                            for (zf::Arcs it2366(st, t2362); it2366.next();) {
                              rt.tick();
                              const zf::Label h2367 = it2366.label;
                              const zf::S t2368 = it2366.target;
                              const zf::Path hp2457 = zf::Path::one(h2367);
                              const zf::Path p2458 = zf::Path::cat(p2456, hp2457);
                              const zf::Path p2459 = zf::Path::cat(K4, p2458);
                              const zf::S s2460 = zf::mat(st, zf::uni(zf::base(s2451), zf::single(st, p2459)));
                              zf::S s2371;
                              {
                                zf::Acc acc2375(st);
                                for (zf::Arcs it2372(st, t2368); it2372.next();) {
                                  rt.tick();
                                  const zf::Label h2373 = it2372.label;
                                  const zf::S t2374 = it2372.target;
                                  const zf::Path hp2461 = zf::Path::one(h2373);
                                  zf::S s2377;
                                  {
                                    zf::Acc acc2381(st);
                                    for (zf::Arcs it2378(st, t2374); it2378.next();) {
                                      rt.tick();
                                      const zf::Label h2379 = it2378.label;
                                      const zf::S t2380 = it2378.target;
                                      const zf::Path hp2462 = zf::Path::one(h2379);
                                      const zf::Path p2463 = zf::Path::cat(hp2461, hp2462);
                                      zf::S s2383;
                                      {
                                        zf::Acc acc2387(st);
                                        for (zf::Arcs it2384(st, t2380); it2384.next();) {
                                          rt.tick();
                                          const zf::Label h2385 = it2384.label;
                                          const zf::S t2386 = it2384.target;
                                          const zf::Path hp2464 = zf::Path::one(h2385);
                                          const zf::Path p2465 = zf::Path::cat(p2463, hp2464);
                                          zf::S s2389;
                                          {
                                            zf::Acc acc2393(st);
                                            for (zf::Arcs it2390(st, t2386); it2390.next();) {
                                              rt.tick();
                                              const zf::Label h2391 = it2390.label;
                                              const zf::S t2392 = it2390.target;
                                              const zf::Path hp2466 = zf::Path::one(h2391);
                                              const zf::Path p2467 = zf::Path::cat(p2465, hp2466);
                                              const zf::Path p2468 = zf::Path::cat(K5, p2467);
                                              const zf::S s2469 = zf::mat(st, zf::uni(zf::base(s2460), zf::single(st, p2468)));
                                              zf::S s2395;
                                              {
                                                zf::Acc acc2399(st);
                                                for (zf::Arcs it2396(st, t2392); it2396.next();) {
                                                rt.tick();
                                                const zf::Label h2397 = it2396.label;
                                                const zf::S t2398 = it2396.target;
                                                const zf::Path hp2470 = zf::Path::one(h2397);
                                                zf::S s2401;
                                                {
                                                zf::Acc acc2405(st);
                                                for (zf::Arcs it2402(st, t2398); it2402.next();) {
                                                rt.tick();
                                                const zf::Label h2403 = it2402.label;
                                                const zf::S t2404 = it2402.target;
                                                const zf::Path hp2471 = zf::Path::one(h2403);
                                                const zf::Path p2472 = zf::Path::cat(hp2470, hp2471);
                                                zf::S s2407;
                                                {
                                                zf::Acc acc2411(st);
                                                for (zf::Arcs it2408(st, t2404); it2408.next();) {
                                                rt.tick();
                                                const zf::Label h2409 = it2408.label;
                                                const zf::S t2410 = it2408.target;
                                                const zf::Path hp2473 = zf::Path::one(h2409);
                                                const zf::Path p2474 = zf::Path::cat(p2472, hp2473);
                                                zf::S s2413;
                                                {
                                                zf::Acc acc2417(st);
                                                for (zf::Arcs it2414(st, t2410); it2414.next();) {
                                                rt.tick();
                                                const zf::Label h2415 = it2414.label;
                                                const zf::S t2416 = it2414.target;
                                                const zf::Path hp2475 = zf::Path::one(h2415);
                                                const zf::Path p2476 = zf::Path::cat(p2474, hp2475);
                                                const zf::Path p2477 = zf::Path::cat(K6, p2476);
                                                const zf::S s2478 = zf::mat(st, zf::uni(zf::base(s2469), zf::single(st, p2477)));
                                                zf::S s2419;
                                                {
                                                zf::Acc acc2423(st);
                                                for (zf::Arcs it2420(st, t2416); it2420.next();) {
                                                rt.tick();
                                                const zf::Label h2421 = it2420.label;
                                                const zf::S t2422 = it2420.target;
                                                const zf::Path hp2479 = zf::Path::one(h2421);
                                                zf::S s2425;
                                                {
                                                zf::Acc acc2429(st);
                                                for (zf::Arcs it2426(st, t2422); it2426.next();) {
                                                rt.tick();
                                                const zf::Label h2427 = it2426.label;
                                                const zf::S t2428 = it2426.target;
                                                const zf::Path hp2480 = zf::Path::one(h2427);
                                                const zf::Path p2481 = zf::Path::cat(hp2479, hp2480);
                                                zf::S s2431;
                                                {
                                                zf::Acc acc2435(st);
                                                for (zf::Arcs it2432(st, t2428); it2432.next();) {
                                                rt.tick();
                                                const zf::Label h2433 = it2432.label;
                                                const zf::S t2434 = it2432.target;
                                                const zf::Path hp2482 = zf::Path::one(h2433);
                                                const zf::Path p2483 = zf::Path::cat(p2481, hp2482);
                                                zf::S s2437;
                                                {
                                                zf::Acc acc2441(st);
                                                for (zf::Arcs it2438(st, t2434); it2438.next();) {
                                                rt.tick();
                                                const zf::Label h2439 = it2438.label;
                                                const zf::S t2440 = it2438.target;
                                                const zf::Path hp2484 = zf::Path::one(h2439);
                                                const zf::Path p2485 = zf::Path::cat(p2483, hp2484);
                                                const zf::Path p2486 = zf::Path::cat(K7, p2485);
                                                const zf::S s2487 = zf::mat(st, zf::uni(zf::base(s2478), zf::single(st, p2486)));
                                                const zf::S s2725 = f2489(rt, t2440, s2487);
                                                const zf::S r2442 = s2725;
                                                acc2441.add(r2442);
                                                }
                                                s2437 = acc2441.done();
                                                }
                                                const zf::S r2436 = s2437;
                                                acc2435.add(r2436);
                                                }
                                                s2431 = acc2435.done();
                                                }
                                                const zf::S r2430 = s2431;
                                                acc2429.add(r2430);
                                                }
                                                s2425 = acc2429.done();
                                                }
                                                const zf::S r2424 = s2425;
                                                acc2423.add(r2424);
                                                }
                                                s2419 = acc2423.done();
                                                }
                                                const zf::S r2418 = s2419;
                                                acc2417.add(r2418);
                                                }
                                                s2413 = acc2417.done();
                                                }
                                                const zf::S r2412 = s2413;
                                                acc2411.add(r2412);
                                                }
                                                s2407 = acc2411.done();
                                                }
                                                const zf::S r2406 = s2407;
                                                acc2405.add(r2406);
                                                }
                                                s2401 = acc2405.done();
                                                }
                                                const zf::S r2400 = s2401;
                                                acc2399.add(r2400);
                                                }
                                                s2395 = acc2399.done();
                                              }
                                              const zf::S r2394 = s2395;
                                              acc2393.add(r2394);
                                            }
                                            s2389 = acc2393.done();
                                          }
                                          const zf::S r2388 = s2389;
                                          acc2387.add(r2388);
                                        }
                                        s2383 = acc2387.done();
                                      }
                                      const zf::S r2382 = s2383;
                                      acc2381.add(r2382);
                                    }
                                    s2377 = acc2381.done();
                                  }
                                  const zf::S r2376 = s2377;
                                  acc2375.add(r2376);
                                }
                                s2371 = acc2375.done();
                              }
                              const zf::S r2370 = s2371;
                              acc2369.add(r2370);
                            }
                            s2365 = acc2369.done();
                          }
                          const zf::S r2364 = s2365;
                          acc2363.add(r2364);
                        }
                        s2359 = acc2363.done();
                      }
                      const zf::S r2358 = s2359;
                      acc2357.add(r2358);
                    }
                    s2353 = acc2357.done();
                  }
                  const zf::S r2352 = s2353;
                  acc2351.add(r2352);
                }
                s2347 = acc2351.done();
              }
              const zf::S r2346 = s2347;
              acc2345.add(r2346);
            }
            s2341 = acc2345.done();
          }
          const zf::S r2340 = s2341;
          acc2339.add(r2340);
        }
        s2335 = acc2339.done();
      }
      const zf::S r2334 = s2335;
      acc2333.add(r2334);
    }
    s2329 = acc2333.done();
  }
  return s2329;
}
static zf::S f3156(zf::Rt& rt, zf::S q3112, const zf::Path& q3118, zf::S q3155) {
  zf::Store& st = rt.st;
  zf::S s3157;
  {
    zf::Acc acc3161(st);
    for (zf::Arcs it3158(st, q3112); it3158.next();) {
      rt.tick();
      const zf::Label h3159 = it3158.label;
      const zf::S t3160 = it3158.target;
      const zf::Path hp3220 = zf::Path::one(h3159);
      const zf::Path p3221 = zf::Path::cat(q3118, hp3220);
      const zf::Path p3222 = zf::Path::cat(K12, p3221);
      const zf::S s3223 = zf::mat(st, zf::uni(zf::base(q3155), zf::single(st, p3222)));
      zf::S s3163;
      {
        zf::Acc acc3167(st);
        for (zf::Arcs it3164(st, t3160); it3164.next();) {
          rt.tick();
          const zf::Label h3165 = it3164.label;
          const zf::S t3166 = it3164.target;
          const zf::Path hp3224 = zf::Path::one(h3165);
          zf::S s3169;
          {
            zf::Acc acc3173(st);
            for (zf::Arcs it3170(st, t3166); it3170.next();) {
              rt.tick();
              const zf::Label h3171 = it3170.label;
              const zf::S t3172 = it3170.target;
              const zf::Path hp3225 = zf::Path::one(h3171);
              const zf::Path p3226 = zf::Path::cat(hp3224, hp3225);
              zf::S s3175;
              {
                zf::Acc acc3179(st);
                for (zf::Arcs it3176(st, t3172); it3176.next();) {
                  rt.tick();
                  const zf::Label h3177 = it3176.label;
                  const zf::S t3178 = it3176.target;
                  const zf::Path hp3227 = zf::Path::one(h3177);
                  const zf::Path p3228 = zf::Path::cat(p3226, hp3227);
                  zf::S s3181;
                  {
                    zf::Acc acc3185(st);
                    for (zf::Arcs it3182(st, t3178); it3182.next();) {
                      rt.tick();
                      const zf::Label h3183 = it3182.label;
                      const zf::S t3184 = it3182.target;
                      zf::S s3187;
                      {
                        zf::Acc acc3191(st);
                        for (zf::Arcs it3188(st, t3184); it3188.next();) {
                          rt.tick();
                          const zf::Label h3189 = it3188.label;
                          const zf::S t3190 = it3188.target;
                          const zf::Path hp3211 = zf::Path::one(h3189);
                          zf::S s3193;
                          {
                            zf::Acc acc3197(st);
                            for (zf::Arcs it3194(st, t3190); it3194.next();) {
                              rt.tick();
                              const zf::Label h3195 = it3194.label;
                              const zf::S t3196 = it3194.target;
                              const zf::Path hp3212 = zf::Path::one(h3195);
                              const zf::Path p3213 = zf::Path::cat(hp3211, hp3212);
                              zf::S s3199;
                              {
                                zf::Acc acc3203(st);
                                for (zf::Arcs it3200(st, t3196); it3200.next();) {
                                  rt.tick();
                                  const zf::Label h3201 = it3200.label;
                                  const zf::S t3202 = it3200.target;
                                  const zf::Path hp3214 = zf::Path::one(h3201);
                                  const zf::Path p3215 = zf::Path::cat(p3213, hp3214);
                                  zf::S s3205;
                                  {
                                    zf::Acc acc3209(st);
                                    for (zf::Arcs it3206(st, t3202); it3206.next();) {
                                      rt.tick();
                                      const zf::Label h3207 = it3206.label;
                                      const zf::S t3208 = it3206.target;
                                      const zf::Path hp3216 = zf::Path::one(h3207);
                                      const zf::Path p3217 = zf::Path::cat(p3215, hp3216);
                                      const zf::Path p3218 = zf::Path::cat(K13, p3217);
                                      const zf::S r3210 = zf::mat(st, zf::single(st, p3218));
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
                      const zf::Path hp3229 = zf::Path::one(h3183);
                      zf::S s3219 = zf::kEmpty;
                      if (zf::has_groups(st, t3184)) {
                        const zf::Path p3230 = zf::Path::cat(p3228, hp3229);
                        const zf::Path p3231 = zf::Path::cat(K14, p3230);
                        s3219 = zf::mat(st, zf::uni(zf::base(s3223), zf::single(st, p3231)));
                      }
                      const zf::S r3186 = zf::mat(st, zf::uni(zf::base(s3187), zf::base(s3219)));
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
  return s3157;
}
static zf::S f2997(zf::Rt& rt, zf::S q2951, zf::S q2996) {
  zf::Store& st = rt.st;
  zf::S s2998;
  {
    zf::Acc acc3002(st);
    for (zf::Arcs it2999(st, q2951); it2999.next();) {
      rt.tick();
      const zf::Label h3000 = it2999.label;
      const zf::S t3001 = it2999.target;
      const zf::Path hp3119 = zf::Path::one(h3000);
      zf::S s3004;
      {
        zf::Acc acc3008(st);
        for (zf::Arcs it3005(st, t3001); it3005.next();) {
          rt.tick();
          const zf::Label h3006 = it3005.label;
          const zf::S t3007 = it3005.target;
          const zf::Path hp3120 = zf::Path::one(h3006);
          const zf::Path p3121 = zf::Path::cat(hp3119, hp3120);
          zf::S s3010;
          {
            zf::Acc acc3014(st);
            for (zf::Arcs it3011(st, t3007); it3011.next();) {
              rt.tick();
              const zf::Label h3012 = it3011.label;
              const zf::S t3013 = it3011.target;
              const zf::Path hp3122 = zf::Path::one(h3012);
              const zf::Path p3123 = zf::Path::cat(p3121, hp3122);
              zf::S s3016;
              {
                zf::Acc acc3020(st);
                for (zf::Arcs it3017(st, t3013); it3017.next();) {
                  rt.tick();
                  const zf::Label h3018 = it3017.label;
                  const zf::S t3019 = it3017.target;
                  const zf::Path hp3124 = zf::Path::one(h3018);
                  const zf::Path p3125 = zf::Path::cat(p3123, hp3124);
                  const zf::Path p3126 = zf::Path::cat(K8, p3125);
                  const zf::S s3127 = zf::mat(st, zf::uni(zf::base(q2996), zf::single(st, p3126)));
                  zf::S s3022;
                  {
                    zf::Acc acc3026(st);
                    for (zf::Arcs it3023(st, t3019); it3023.next();) {
                      rt.tick();
                      const zf::Label h3024 = it3023.label;
                      const zf::S t3025 = it3023.target;
                      const zf::Path hp3128 = zf::Path::one(h3024);
                      zf::S s3028;
                      {
                        zf::Acc acc3032(st);
                        for (zf::Arcs it3029(st, t3025); it3029.next();) {
                          rt.tick();
                          const zf::Label h3030 = it3029.label;
                          const zf::S t3031 = it3029.target;
                          const zf::Path hp3129 = zf::Path::one(h3030);
                          const zf::Path p3130 = zf::Path::cat(hp3128, hp3129);
                          zf::S s3034;
                          {
                            zf::Acc acc3038(st);
                            for (zf::Arcs it3035(st, t3031); it3035.next();) {
                              rt.tick();
                              const zf::Label h3036 = it3035.label;
                              const zf::S t3037 = it3035.target;
                              const zf::Path hp3131 = zf::Path::one(h3036);
                              const zf::Path p3132 = zf::Path::cat(p3130, hp3131);
                              zf::S s3040;
                              {
                                zf::Acc acc3044(st);
                                for (zf::Arcs it3041(st, t3037); it3041.next();) {
                                  rt.tick();
                                  const zf::Label h3042 = it3041.label;
                                  const zf::S t3043 = it3041.target;
                                  const zf::Path hp3133 = zf::Path::one(h3042);
                                  const zf::Path p3134 = zf::Path::cat(p3132, hp3133);
                                  const zf::Path p3135 = zf::Path::cat(K9, p3134);
                                  const zf::S s3136 = zf::mat(st, zf::uni(zf::base(s3127), zf::single(st, p3135)));
                                  zf::S s3046;
                                  {
                                    zf::Acc acc3050(st);
                                    for (zf::Arcs it3047(st, t3043); it3047.next();) {
                                      rt.tick();
                                      const zf::Label h3048 = it3047.label;
                                      const zf::S t3049 = it3047.target;
                                      const zf::Path hp3137 = zf::Path::one(h3048);
                                      zf::S s3052;
                                      {
                                        zf::Acc acc3056(st);
                                        for (zf::Arcs it3053(st, t3049); it3053.next();) {
                                          rt.tick();
                                          const zf::Label h3054 = it3053.label;
                                          const zf::S t3055 = it3053.target;
                                          const zf::Path hp3138 = zf::Path::one(h3054);
                                          const zf::Path p3139 = zf::Path::cat(hp3137, hp3138);
                                          zf::S s3058;
                                          {
                                            zf::Acc acc3062(st);
                                            for (zf::Arcs it3059(st, t3055); it3059.next();) {
                                              rt.tick();
                                              const zf::Label h3060 = it3059.label;
                                              const zf::S t3061 = it3059.target;
                                              const zf::Path hp3140 = zf::Path::one(h3060);
                                              const zf::Path p3141 = zf::Path::cat(p3139, hp3140);
                                              zf::S s3064;
                                              {
                                                zf::Acc acc3068(st);
                                                for (zf::Arcs it3065(st, t3061); it3065.next();) {
                                                rt.tick();
                                                const zf::Label h3066 = it3065.label;
                                                const zf::S t3067 = it3065.target;
                                                const zf::Path hp3142 = zf::Path::one(h3066);
                                                const zf::Path p3143 = zf::Path::cat(p3141, hp3142);
                                                const zf::Path p3144 = zf::Path::cat(K10, p3143);
                                                const zf::S s3145 = zf::mat(st, zf::uni(zf::base(s3136), zf::single(st, p3144)));
                                                zf::S s3070;
                                                {
                                                zf::Acc acc3074(st);
                                                for (zf::Arcs it3071(st, t3067); it3071.next();) {
                                                rt.tick();
                                                const zf::Label h3072 = it3071.label;
                                                const zf::S t3073 = it3071.target;
                                                const zf::Path hp3146 = zf::Path::one(h3072);
                                                zf::S s3076;
                                                {
                                                zf::Acc acc3080(st);
                                                for (zf::Arcs it3077(st, t3073); it3077.next();) {
                                                rt.tick();
                                                const zf::Label h3078 = it3077.label;
                                                const zf::S t3079 = it3077.target;
                                                const zf::Path hp3147 = zf::Path::one(h3078);
                                                const zf::Path p3148 = zf::Path::cat(hp3146, hp3147);
                                                zf::S s3082;
                                                {
                                                zf::Acc acc3086(st);
                                                for (zf::Arcs it3083(st, t3079); it3083.next();) {
                                                rt.tick();
                                                const zf::Label h3084 = it3083.label;
                                                const zf::S t3085 = it3083.target;
                                                const zf::Path hp3149 = zf::Path::one(h3084);
                                                const zf::Path p3150 = zf::Path::cat(p3148, hp3149);
                                                zf::S s3088;
                                                {
                                                zf::Acc acc3092(st);
                                                for (zf::Arcs it3089(st, t3085); it3089.next();) {
                                                rt.tick();
                                                const zf::Label h3090 = it3089.label;
                                                const zf::S t3091 = it3089.target;
                                                const zf::Path hp3151 = zf::Path::one(h3090);
                                                const zf::Path p3152 = zf::Path::cat(p3150, hp3151);
                                                const zf::Path p3153 = zf::Path::cat(K11, p3152);
                                                const zf::S s3154 = zf::mat(st, zf::uni(zf::base(s3145), zf::single(st, p3153)));
                                                zf::S s3094;
                                                {
                                                zf::Acc acc3098(st);
                                                for (zf::Arcs it3095(st, t3091); it3095.next();) {
                                                rt.tick();
                                                const zf::Label h3096 = it3095.label;
                                                const zf::S t3097 = it3095.target;
                                                const zf::Path hp3113 = zf::Path::one(h3096);
                                                zf::S s3100;
                                                {
                                                zf::Acc acc3104(st);
                                                for (zf::Arcs it3101(st, t3097); it3101.next();) {
                                                rt.tick();
                                                const zf::Label h3102 = it3101.label;
                                                const zf::S t3103 = it3101.target;
                                                const zf::Path hp3114 = zf::Path::one(h3102);
                                                const zf::Path p3115 = zf::Path::cat(hp3113, hp3114);
                                                zf::S s3106;
                                                {
                                                zf::Acc acc3110(st);
                                                for (zf::Arcs it3107(st, t3103); it3107.next();) {
                                                rt.tick();
                                                const zf::Label h3108 = it3107.label;
                                                const zf::S t3109 = it3107.target;
                                                const zf::Path hp3116 = zf::Path::one(h3108);
                                                const zf::Path p3117 = zf::Path::cat(p3115, hp3116);
                                                const zf::S s3232 = f3156(rt, t3109, p3117, s3154);
                                                const zf::S r3111 = s3232;
                                                acc3110.add(r3111);
                                                }
                                                s3106 = acc3110.done();
                                                }
                                                const zf::S r3105 = s3106;
                                                acc3104.add(r3105);
                                                }
                                                s3100 = acc3104.done();
                                                }
                                                const zf::S r3099 = s3100;
                                                acc3098.add(r3099);
                                                }
                                                s3094 = acc3098.done();
                                                }
                                                const zf::S r3093 = s3094;
                                                acc3092.add(r3093);
                                                }
                                                s3088 = acc3092.done();
                                                }
                                                const zf::S r3087 = s3088;
                                                acc3086.add(r3087);
                                                }
                                                s3082 = acc3086.done();
                                                }
                                                const zf::S r3081 = s3082;
                                                acc3080.add(r3081);
                                                }
                                                s3076 = acc3080.done();
                                                }
                                                const zf::S r3075 = s3076;
                                                acc3074.add(r3075);
                                                }
                                                s3070 = acc3074.done();
                                                }
                                                const zf::S r3069 = s3070;
                                                acc3068.add(r3069);
                                                }
                                                s3064 = acc3068.done();
                                              }
                                              const zf::S r3063 = s3064;
                                              acc3062.add(r3063);
                                            }
                                            s3058 = acc3062.done();
                                          }
                                          const zf::S r3057 = s3058;
                                          acc3056.add(r3057);
                                        }
                                        s3052 = acc3056.done();
                                      }
                                      const zf::S r3051 = s3052;
                                      acc3050.add(r3051);
                                    }
                                    s3046 = acc3050.done();
                                  }
                                  const zf::S r3045 = s3046;
                                  acc3044.add(r3045);
                                }
                                s3040 = acc3044.done();
                              }
                              const zf::S r3039 = s3040;
                              acc3038.add(r3039);
                            }
                            s3034 = acc3038.done();
                          }
                          const zf::S r3033 = s3034;
                          acc3032.add(r3033);
                        }
                        s3028 = acc3032.done();
                      }
                      const zf::S r3027 = s3028;
                      acc3026.add(r3027);
                    }
                    s3022 = acc3026.done();
                  }
                  const zf::S r3021 = s3022;
                  acc3020.add(r3021);
                }
                s3016 = acc3020.done();
              }
              const zf::S r3015 = s3016;
              acc3014.add(r3015);
            }
            s3010 = acc3014.done();
          }
          const zf::S r3009 = s3010;
          acc3008.add(r3009);
        }
        s3004 = acc3008.done();
      }
      const zf::S r3003 = s3004;
      acc3002.add(r3003);
    }
    s2998 = acc3002.done();
  }
  return s2998;
}
static zf::S f2836(zf::Rt& rt, zf::S q2805, const zf::Path& q2807, zf::S q2835) {
  zf::Store& st = rt.st;
  zf::S s2837;
  {
    zf::Acc acc2841(st);
    for (zf::Arcs it2838(st, q2805); it2838.next();) {
      rt.tick();
      const zf::Label h2839 = it2838.label;
      const zf::S t2840 = it2838.target;
      const zf::Path hp2952 = zf::Path::one(h2839);
      const zf::Path p2953 = zf::Path::cat(q2807, hp2952);
      zf::S s2843;
      {
        zf::Acc acc2847(st);
        for (zf::Arcs it2844(st, t2840); it2844.next();) {
          rt.tick();
          const zf::Label h2845 = it2844.label;
          const zf::S t2846 = it2844.target;
          const zf::Path hp2954 = zf::Path::one(h2845);
          const zf::Path p2955 = zf::Path::cat(p2953, hp2954);
          zf::S s2849;
          {
            zf::Acc acc2853(st);
            for (zf::Arcs it2850(st, t2846); it2850.next();) {
              rt.tick();
              const zf::Label h2851 = it2850.label;
              const zf::S t2852 = it2850.target;
              const zf::Path hp2956 = zf::Path::one(h2851);
              const zf::Path p2957 = zf::Path::cat(p2955, hp2956);
              const zf::Path p2958 = zf::Path::cat(K2, p2957);
              const zf::S s2959 = zf::mat(st, zf::uni(zf::base(q2835), zf::single(st, p2958)));
              zf::S s2855;
              {
                zf::Acc acc2859(st);
                for (zf::Arcs it2856(st, t2852); it2856.next();) {
                  rt.tick();
                  const zf::Label h2857 = it2856.label;
                  const zf::S t2858 = it2856.target;
                  const zf::Path hp2960 = zf::Path::one(h2857);
                  zf::S s2861;
                  {
                    zf::Acc acc2865(st);
                    for (zf::Arcs it2862(st, t2858); it2862.next();) {
                      rt.tick();
                      const zf::Label h2863 = it2862.label;
                      const zf::S t2864 = it2862.target;
                      const zf::Path hp2961 = zf::Path::one(h2863);
                      const zf::Path p2962 = zf::Path::cat(hp2960, hp2961);
                      zf::S s2867;
                      {
                        zf::Acc acc2871(st);
                        for (zf::Arcs it2868(st, t2864); it2868.next();) {
                          rt.tick();
                          const zf::Label h2869 = it2868.label;
                          const zf::S t2870 = it2868.target;
                          const zf::Path hp2963 = zf::Path::one(h2869);
                          const zf::Path p2964 = zf::Path::cat(p2962, hp2963);
                          zf::S s2873;
                          {
                            zf::Acc acc2877(st);
                            for (zf::Arcs it2874(st, t2870); it2874.next();) {
                              rt.tick();
                              const zf::Label h2875 = it2874.label;
                              const zf::S t2876 = it2874.target;
                              const zf::Path hp2965 = zf::Path::one(h2875);
                              const zf::Path p2966 = zf::Path::cat(p2964, hp2965);
                              const zf::Path p2967 = zf::Path::cat(K4, p2966);
                              const zf::S s2968 = zf::mat(st, zf::uni(zf::base(s2959), zf::single(st, p2967)));
                              zf::S s2879;
                              {
                                zf::Acc acc2883(st);
                                for (zf::Arcs it2880(st, t2876); it2880.next();) {
                                  rt.tick();
                                  const zf::Label h2881 = it2880.label;
                                  const zf::S t2882 = it2880.target;
                                  const zf::Path hp2969 = zf::Path::one(h2881);
                                  zf::S s2885;
                                  {
                                    zf::Acc acc2889(st);
                                    for (zf::Arcs it2886(st, t2882); it2886.next();) {
                                      rt.tick();
                                      const zf::Label h2887 = it2886.label;
                                      const zf::S t2888 = it2886.target;
                                      const zf::Path hp2970 = zf::Path::one(h2887);
                                      const zf::Path p2971 = zf::Path::cat(hp2969, hp2970);
                                      zf::S s2891;
                                      {
                                        zf::Acc acc2895(st);
                                        for (zf::Arcs it2892(st, t2888); it2892.next();) {
                                          rt.tick();
                                          const zf::Label h2893 = it2892.label;
                                          const zf::S t2894 = it2892.target;
                                          const zf::Path hp2972 = zf::Path::one(h2893);
                                          const zf::Path p2973 = zf::Path::cat(p2971, hp2972);
                                          zf::S s2897;
                                          {
                                            zf::Acc acc2901(st);
                                            for (zf::Arcs it2898(st, t2894); it2898.next();) {
                                              rt.tick();
                                              const zf::Label h2899 = it2898.label;
                                              const zf::S t2900 = it2898.target;
                                              const zf::Path hp2974 = zf::Path::one(h2899);
                                              const zf::Path p2975 = zf::Path::cat(p2973, hp2974);
                                              const zf::Path p2976 = zf::Path::cat(K5, p2975);
                                              const zf::S s2977 = zf::mat(st, zf::uni(zf::base(s2968), zf::single(st, p2976)));
                                              zf::S s2903;
                                              {
                                                zf::Acc acc2907(st);
                                                for (zf::Arcs it2904(st, t2900); it2904.next();) {
                                                rt.tick();
                                                const zf::Label h2905 = it2904.label;
                                                const zf::S t2906 = it2904.target;
                                                const zf::Path hp2978 = zf::Path::one(h2905);
                                                zf::S s2909;
                                                {
                                                zf::Acc acc2913(st);
                                                for (zf::Arcs it2910(st, t2906); it2910.next();) {
                                                rt.tick();
                                                const zf::Label h2911 = it2910.label;
                                                const zf::S t2912 = it2910.target;
                                                const zf::Path hp2979 = zf::Path::one(h2911);
                                                const zf::Path p2980 = zf::Path::cat(hp2978, hp2979);
                                                zf::S s2915;
                                                {
                                                zf::Acc acc2919(st);
                                                for (zf::Arcs it2916(st, t2912); it2916.next();) {
                                                rt.tick();
                                                const zf::Label h2917 = it2916.label;
                                                const zf::S t2918 = it2916.target;
                                                const zf::Path hp2981 = zf::Path::one(h2917);
                                                const zf::Path p2982 = zf::Path::cat(p2980, hp2981);
                                                zf::S s2921;
                                                {
                                                zf::Acc acc2925(st);
                                                for (zf::Arcs it2922(st, t2918); it2922.next();) {
                                                rt.tick();
                                                const zf::Label h2923 = it2922.label;
                                                const zf::S t2924 = it2922.target;
                                                const zf::Path hp2983 = zf::Path::one(h2923);
                                                const zf::Path p2984 = zf::Path::cat(p2982, hp2983);
                                                const zf::Path p2985 = zf::Path::cat(K6, p2984);
                                                const zf::S s2986 = zf::mat(st, zf::uni(zf::base(s2977), zf::single(st, p2985)));
                                                zf::S s2927;
                                                {
                                                zf::Acc acc2931(st);
                                                for (zf::Arcs it2928(st, t2924); it2928.next();) {
                                                rt.tick();
                                                const zf::Label h2929 = it2928.label;
                                                const zf::S t2930 = it2928.target;
                                                const zf::Path hp2987 = zf::Path::one(h2929);
                                                zf::S s2933;
                                                {
                                                zf::Acc acc2937(st);
                                                for (zf::Arcs it2934(st, t2930); it2934.next();) {
                                                rt.tick();
                                                const zf::Label h2935 = it2934.label;
                                                const zf::S t2936 = it2934.target;
                                                const zf::Path hp2988 = zf::Path::one(h2935);
                                                const zf::Path p2989 = zf::Path::cat(hp2987, hp2988);
                                                zf::S s2939;
                                                {
                                                zf::Acc acc2943(st);
                                                for (zf::Arcs it2940(st, t2936); it2940.next();) {
                                                rt.tick();
                                                const zf::Label h2941 = it2940.label;
                                                const zf::S t2942 = it2940.target;
                                                const zf::Path hp2990 = zf::Path::one(h2941);
                                                const zf::Path p2991 = zf::Path::cat(p2989, hp2990);
                                                zf::S s2945;
                                                {
                                                zf::Acc acc2949(st);
                                                for (zf::Arcs it2946(st, t2942); it2946.next();) {
                                                rt.tick();
                                                const zf::Label h2947 = it2946.label;
                                                const zf::S t2948 = it2946.target;
                                                const zf::Path hp2992 = zf::Path::one(h2947);
                                                const zf::Path p2993 = zf::Path::cat(p2991, hp2992);
                                                const zf::Path p2994 = zf::Path::cat(K7, p2993);
                                                const zf::S s2995 = zf::mat(st, zf::uni(zf::base(s2986), zf::single(st, p2994)));
                                                const zf::S s3233 = f2997(rt, t2948, s2995);
                                                const zf::S r2950 = s3233;
                                                acc2949.add(r2950);
                                                }
                                                s2945 = acc2949.done();
                                                }
                                                const zf::S r2944 = s2945;
                                                acc2943.add(r2944);
                                                }
                                                s2939 = acc2943.done();
                                                }
                                                const zf::S r2938 = s2939;
                                                acc2937.add(r2938);
                                                }
                                                s2933 = acc2937.done();
                                                }
                                                const zf::S r2932 = s2933;
                                                acc2931.add(r2932);
                                                }
                                                s2927 = acc2931.done();
                                                }
                                                const zf::S r2926 = s2927;
                                                acc2925.add(r2926);
                                                }
                                                s2921 = acc2925.done();
                                                }
                                                const zf::S r2920 = s2921;
                                                acc2919.add(r2920);
                                                }
                                                s2915 = acc2919.done();
                                                }
                                                const zf::S r2914 = s2915;
                                                acc2913.add(r2914);
                                                }
                                                s2909 = acc2913.done();
                                                }
                                                const zf::S r2908 = s2909;
                                                acc2907.add(r2908);
                                                }
                                                s2903 = acc2907.done();
                                              }
                                              const zf::S r2902 = s2903;
                                              acc2901.add(r2902);
                                            }
                                            s2897 = acc2901.done();
                                          }
                                          const zf::S r2896 = s2897;
                                          acc2895.add(r2896);
                                        }
                                        s2891 = acc2895.done();
                                      }
                                      const zf::S r2890 = s2891;
                                      acc2889.add(r2890);
                                    }
                                    s2885 = acc2889.done();
                                  }
                                  const zf::S r2884 = s2885;
                                  acc2883.add(r2884);
                                }
                                s2879 = acc2883.done();
                              }
                              const zf::S r2878 = s2879;
                              acc2877.add(r2878);
                            }
                            s2873 = acc2877.done();
                          }
                          const zf::S r2872 = s2873;
                          acc2871.add(r2872);
                        }
                        s2867 = acc2871.done();
                      }
                      const zf::S r2866 = s2867;
                      acc2865.add(r2866);
                    }
                    s2861 = acc2865.done();
                  }
                  const zf::S r2860 = s2861;
                  acc2859.add(r2860);
                }
                s2855 = acc2859.done();
              }
              const zf::S r2854 = s2855;
              acc2853.add(r2854);
            }
            s2849 = acc2853.done();
          }
          const zf::S r2848 = s2849;
          acc2847.add(r2848);
        }
        s2843 = acc2847.done();
      }
      const zf::S r2842 = s2843;
      acc2841.add(r2842);
    }
    s2837 = acc2841.done();
  }
  return s2837;
}
static zf::S f3664(zf::Rt& rt, zf::S q3620, const zf::Path& q3626, zf::S q3663) {
  zf::Store& st = rt.st;
  zf::S s3665;
  {
    zf::Acc acc3669(st);
    for (zf::Arcs it3666(st, q3620); it3666.next();) {
      rt.tick();
      const zf::Label h3667 = it3666.label;
      const zf::S t3668 = it3666.target;
      const zf::Path hp3728 = zf::Path::one(h3667);
      const zf::Path p3729 = zf::Path::cat(q3626, hp3728);
      const zf::Path p3730 = zf::Path::cat(K12, p3729);
      const zf::S s3731 = zf::mat(st, zf::uni(zf::base(q3663), zf::single(st, p3730)));
      zf::S s3671;
      {
        zf::Acc acc3675(st);
        for (zf::Arcs it3672(st, t3668); it3672.next();) {
          rt.tick();
          const zf::Label h3673 = it3672.label;
          const zf::S t3674 = it3672.target;
          const zf::Path hp3732 = zf::Path::one(h3673);
          zf::S s3677;
          {
            zf::Acc acc3681(st);
            for (zf::Arcs it3678(st, t3674); it3678.next();) {
              rt.tick();
              const zf::Label h3679 = it3678.label;
              const zf::S t3680 = it3678.target;
              const zf::Path hp3733 = zf::Path::one(h3679);
              const zf::Path p3734 = zf::Path::cat(hp3732, hp3733);
              zf::S s3683;
              {
                zf::Acc acc3687(st);
                for (zf::Arcs it3684(st, t3680); it3684.next();) {
                  rt.tick();
                  const zf::Label h3685 = it3684.label;
                  const zf::S t3686 = it3684.target;
                  const zf::Path hp3735 = zf::Path::one(h3685);
                  const zf::Path p3736 = zf::Path::cat(p3734, hp3735);
                  zf::S s3689;
                  {
                    zf::Acc acc3693(st);
                    for (zf::Arcs it3690(st, t3686); it3690.next();) {
                      rt.tick();
                      const zf::Label h3691 = it3690.label;
                      const zf::S t3692 = it3690.target;
                      zf::S s3695;
                      {
                        zf::Acc acc3699(st);
                        for (zf::Arcs it3696(st, t3692); it3696.next();) {
                          rt.tick();
                          const zf::Label h3697 = it3696.label;
                          const zf::S t3698 = it3696.target;
                          const zf::Path hp3719 = zf::Path::one(h3697);
                          zf::S s3701;
                          {
                            zf::Acc acc3705(st);
                            for (zf::Arcs it3702(st, t3698); it3702.next();) {
                              rt.tick();
                              const zf::Label h3703 = it3702.label;
                              const zf::S t3704 = it3702.target;
                              const zf::Path hp3720 = zf::Path::one(h3703);
                              const zf::Path p3721 = zf::Path::cat(hp3719, hp3720);
                              zf::S s3707;
                              {
                                zf::Acc acc3711(st);
                                for (zf::Arcs it3708(st, t3704); it3708.next();) {
                                  rt.tick();
                                  const zf::Label h3709 = it3708.label;
                                  const zf::S t3710 = it3708.target;
                                  const zf::Path hp3722 = zf::Path::one(h3709);
                                  const zf::Path p3723 = zf::Path::cat(p3721, hp3722);
                                  zf::S s3713;
                                  {
                                    zf::Acc acc3717(st);
                                    for (zf::Arcs it3714(st, t3710); it3714.next();) {
                                      rt.tick();
                                      const zf::Label h3715 = it3714.label;
                                      const zf::S t3716 = it3714.target;
                                      const zf::Path hp3724 = zf::Path::one(h3715);
                                      const zf::Path p3725 = zf::Path::cat(p3723, hp3724);
                                      const zf::Path p3726 = zf::Path::cat(K13, p3725);
                                      const zf::S r3718 = zf::mat(st, zf::single(st, p3726));
                                      acc3717.add(r3718);
                                    }
                                    s3713 = acc3717.done();
                                  }
                                  const zf::S r3712 = s3713;
                                  acc3711.add(r3712);
                                }
                                s3707 = acc3711.done();
                              }
                              const zf::S r3706 = s3707;
                              acc3705.add(r3706);
                            }
                            s3701 = acc3705.done();
                          }
                          const zf::S r3700 = s3701;
                          acc3699.add(r3700);
                        }
                        s3695 = acc3699.done();
                      }
                      const zf::Path hp3737 = zf::Path::one(h3691);
                      zf::S s3727 = zf::kEmpty;
                      if (zf::has_groups(st, t3692)) {
                        const zf::Path p3738 = zf::Path::cat(p3736, hp3737);
                        const zf::Path p3739 = zf::Path::cat(K14, p3738);
                        s3727 = zf::mat(st, zf::uni(zf::base(s3731), zf::single(st, p3739)));
                      }
                      const zf::S r3694 = zf::mat(st, zf::uni(zf::base(s3695), zf::base(s3727)));
                      acc3693.add(r3694);
                    }
                    s3689 = acc3693.done();
                  }
                  const zf::S r3688 = s3689;
                  acc3687.add(r3688);
                }
                s3683 = acc3687.done();
              }
              const zf::S r3682 = s3683;
              acc3681.add(r3682);
            }
            s3677 = acc3681.done();
          }
          const zf::S r3676 = s3677;
          acc3675.add(r3676);
        }
        s3671 = acc3675.done();
      }
      const zf::S r3670 = s3671;
      acc3669.add(r3670);
    }
    s3665 = acc3669.done();
  }
  return s3665;
}
static zf::S f3505(zf::Rt& rt, zf::S q3459, zf::S q3504) {
  zf::Store& st = rt.st;
  zf::S s3506;
  {
    zf::Acc acc3510(st);
    for (zf::Arcs it3507(st, q3459); it3507.next();) {
      rt.tick();
      const zf::Label h3508 = it3507.label;
      const zf::S t3509 = it3507.target;
      const zf::Path hp3627 = zf::Path::one(h3508);
      zf::S s3512;
      {
        zf::Acc acc3516(st);
        for (zf::Arcs it3513(st, t3509); it3513.next();) {
          rt.tick();
          const zf::Label h3514 = it3513.label;
          const zf::S t3515 = it3513.target;
          const zf::Path hp3628 = zf::Path::one(h3514);
          const zf::Path p3629 = zf::Path::cat(hp3627, hp3628);
          zf::S s3518;
          {
            zf::Acc acc3522(st);
            for (zf::Arcs it3519(st, t3515); it3519.next();) {
              rt.tick();
              const zf::Label h3520 = it3519.label;
              const zf::S t3521 = it3519.target;
              const zf::Path hp3630 = zf::Path::one(h3520);
              const zf::Path p3631 = zf::Path::cat(p3629, hp3630);
              zf::S s3524;
              {
                zf::Acc acc3528(st);
                for (zf::Arcs it3525(st, t3521); it3525.next();) {
                  rt.tick();
                  const zf::Label h3526 = it3525.label;
                  const zf::S t3527 = it3525.target;
                  const zf::Path hp3632 = zf::Path::one(h3526);
                  const zf::Path p3633 = zf::Path::cat(p3631, hp3632);
                  const zf::Path p3634 = zf::Path::cat(K8, p3633);
                  const zf::S s3635 = zf::mat(st, zf::uni(zf::base(q3504), zf::single(st, p3634)));
                  zf::S s3530;
                  {
                    zf::Acc acc3534(st);
                    for (zf::Arcs it3531(st, t3527); it3531.next();) {
                      rt.tick();
                      const zf::Label h3532 = it3531.label;
                      const zf::S t3533 = it3531.target;
                      const zf::Path hp3636 = zf::Path::one(h3532);
                      zf::S s3536;
                      {
                        zf::Acc acc3540(st);
                        for (zf::Arcs it3537(st, t3533); it3537.next();) {
                          rt.tick();
                          const zf::Label h3538 = it3537.label;
                          const zf::S t3539 = it3537.target;
                          const zf::Path hp3637 = zf::Path::one(h3538);
                          const zf::Path p3638 = zf::Path::cat(hp3636, hp3637);
                          zf::S s3542;
                          {
                            zf::Acc acc3546(st);
                            for (zf::Arcs it3543(st, t3539); it3543.next();) {
                              rt.tick();
                              const zf::Label h3544 = it3543.label;
                              const zf::S t3545 = it3543.target;
                              const zf::Path hp3639 = zf::Path::one(h3544);
                              const zf::Path p3640 = zf::Path::cat(p3638, hp3639);
                              zf::S s3548;
                              {
                                zf::Acc acc3552(st);
                                for (zf::Arcs it3549(st, t3545); it3549.next();) {
                                  rt.tick();
                                  const zf::Label h3550 = it3549.label;
                                  const zf::S t3551 = it3549.target;
                                  const zf::Path hp3641 = zf::Path::one(h3550);
                                  const zf::Path p3642 = zf::Path::cat(p3640, hp3641);
                                  const zf::Path p3643 = zf::Path::cat(K9, p3642);
                                  const zf::S s3644 = zf::mat(st, zf::uni(zf::base(s3635), zf::single(st, p3643)));
                                  zf::S s3554;
                                  {
                                    zf::Acc acc3558(st);
                                    for (zf::Arcs it3555(st, t3551); it3555.next();) {
                                      rt.tick();
                                      const zf::Label h3556 = it3555.label;
                                      const zf::S t3557 = it3555.target;
                                      const zf::Path hp3645 = zf::Path::one(h3556);
                                      zf::S s3560;
                                      {
                                        zf::Acc acc3564(st);
                                        for (zf::Arcs it3561(st, t3557); it3561.next();) {
                                          rt.tick();
                                          const zf::Label h3562 = it3561.label;
                                          const zf::S t3563 = it3561.target;
                                          const zf::Path hp3646 = zf::Path::one(h3562);
                                          const zf::Path p3647 = zf::Path::cat(hp3645, hp3646);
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
                                                const zf::Path p3652 = zf::Path::cat(K10, p3651);
                                                const zf::S s3653 = zf::mat(st, zf::uni(zf::base(s3644), zf::single(st, p3652)));
                                                zf::S s3578;
                                                {
                                                zf::Acc acc3582(st);
                                                for (zf::Arcs it3579(st, t3575); it3579.next();) {
                                                rt.tick();
                                                const zf::Label h3580 = it3579.label;
                                                const zf::S t3581 = it3579.target;
                                                const zf::Path hp3654 = zf::Path::one(h3580);
                                                zf::S s3584;
                                                {
                                                zf::Acc acc3588(st);
                                                for (zf::Arcs it3585(st, t3581); it3585.next();) {
                                                rt.tick();
                                                const zf::Label h3586 = it3585.label;
                                                const zf::S t3587 = it3585.target;
                                                const zf::Path hp3655 = zf::Path::one(h3586);
                                                const zf::Path p3656 = zf::Path::cat(hp3654, hp3655);
                                                zf::S s3590;
                                                {
                                                zf::Acc acc3594(st);
                                                for (zf::Arcs it3591(st, t3587); it3591.next();) {
                                                rt.tick();
                                                const zf::Label h3592 = it3591.label;
                                                const zf::S t3593 = it3591.target;
                                                const zf::Path hp3657 = zf::Path::one(h3592);
                                                const zf::Path p3658 = zf::Path::cat(p3656, hp3657);
                                                zf::S s3596;
                                                {
                                                zf::Acc acc3600(st);
                                                for (zf::Arcs it3597(st, t3593); it3597.next();) {
                                                rt.tick();
                                                const zf::Label h3598 = it3597.label;
                                                const zf::S t3599 = it3597.target;
                                                const zf::Path hp3659 = zf::Path::one(h3598);
                                                const zf::Path p3660 = zf::Path::cat(p3658, hp3659);
                                                const zf::Path p3661 = zf::Path::cat(K11, p3660);
                                                const zf::S s3662 = zf::mat(st, zf::uni(zf::base(s3653), zf::single(st, p3661)));
                                                zf::S s3602;
                                                {
                                                zf::Acc acc3606(st);
                                                for (zf::Arcs it3603(st, t3599); it3603.next();) {
                                                rt.tick();
                                                const zf::Label h3604 = it3603.label;
                                                const zf::S t3605 = it3603.target;
                                                const zf::Path hp3621 = zf::Path::one(h3604);
                                                zf::S s3608;
                                                {
                                                zf::Acc acc3612(st);
                                                for (zf::Arcs it3609(st, t3605); it3609.next();) {
                                                rt.tick();
                                                const zf::Label h3610 = it3609.label;
                                                const zf::S t3611 = it3609.target;
                                                const zf::Path hp3622 = zf::Path::one(h3610);
                                                const zf::Path p3623 = zf::Path::cat(hp3621, hp3622);
                                                zf::S s3614;
                                                {
                                                zf::Acc acc3618(st);
                                                for (zf::Arcs it3615(st, t3611); it3615.next();) {
                                                rt.tick();
                                                const zf::Label h3616 = it3615.label;
                                                const zf::S t3617 = it3615.target;
                                                const zf::Path hp3624 = zf::Path::one(h3616);
                                                const zf::Path p3625 = zf::Path::cat(p3623, hp3624);
                                                const zf::S s3740 = f3664(rt, t3617, p3625, s3662);
                                                const zf::S r3619 = s3740;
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
          const zf::S r3517 = s3518;
          acc3516.add(r3517);
        }
        s3512 = acc3516.done();
      }
      const zf::S r3511 = s3512;
      acc3510.add(r3511);
    }
    s3506 = acc3510.done();
  }
  return s3506;
}
static zf::S f3344(zf::Rt& rt, zf::S q3313, const zf::Path& q3315, zf::S q3343) {
  zf::Store& st = rt.st;
  zf::S s3345;
  {
    zf::Acc acc3349(st);
    for (zf::Arcs it3346(st, q3313); it3346.next();) {
      rt.tick();
      const zf::Label h3347 = it3346.label;
      const zf::S t3348 = it3346.target;
      const zf::Path hp3460 = zf::Path::one(h3347);
      const zf::Path p3461 = zf::Path::cat(q3315, hp3460);
      zf::S s3351;
      {
        zf::Acc acc3355(st);
        for (zf::Arcs it3352(st, t3348); it3352.next();) {
          rt.tick();
          const zf::Label h3353 = it3352.label;
          const zf::S t3354 = it3352.target;
          const zf::Path hp3462 = zf::Path::one(h3353);
          const zf::Path p3463 = zf::Path::cat(p3461, hp3462);
          zf::S s3357;
          {
            zf::Acc acc3361(st);
            for (zf::Arcs it3358(st, t3354); it3358.next();) {
              rt.tick();
              const zf::Label h3359 = it3358.label;
              const zf::S t3360 = it3358.target;
              const zf::Path hp3464 = zf::Path::one(h3359);
              const zf::Path p3465 = zf::Path::cat(p3463, hp3464);
              const zf::Path p3466 = zf::Path::cat(K2, p3465);
              const zf::S s3467 = zf::mat(st, zf::uni(zf::base(q3343), zf::single(st, p3466)));
              zf::S s3363;
              {
                zf::Acc acc3367(st);
                for (zf::Arcs it3364(st, t3360); it3364.next();) {
                  rt.tick();
                  const zf::Label h3365 = it3364.label;
                  const zf::S t3366 = it3364.target;
                  const zf::Path hp3468 = zf::Path::one(h3365);
                  zf::S s3369;
                  {
                    zf::Acc acc3373(st);
                    for (zf::Arcs it3370(st, t3366); it3370.next();) {
                      rt.tick();
                      const zf::Label h3371 = it3370.label;
                      const zf::S t3372 = it3370.target;
                      const zf::Path hp3469 = zf::Path::one(h3371);
                      const zf::Path p3470 = zf::Path::cat(hp3468, hp3469);
                      zf::S s3375;
                      {
                        zf::Acc acc3379(st);
                        for (zf::Arcs it3376(st, t3372); it3376.next();) {
                          rt.tick();
                          const zf::Label h3377 = it3376.label;
                          const zf::S t3378 = it3376.target;
                          const zf::Path hp3471 = zf::Path::one(h3377);
                          const zf::Path p3472 = zf::Path::cat(p3470, hp3471);
                          zf::S s3381;
                          {
                            zf::Acc acc3385(st);
                            for (zf::Arcs it3382(st, t3378); it3382.next();) {
                              rt.tick();
                              const zf::Label h3383 = it3382.label;
                              const zf::S t3384 = it3382.target;
                              const zf::Path hp3473 = zf::Path::one(h3383);
                              const zf::Path p3474 = zf::Path::cat(p3472, hp3473);
                              const zf::Path p3475 = zf::Path::cat(K3, p3474);
                              const zf::S s3476 = zf::mat(st, zf::uni(zf::base(s3467), zf::single(st, p3475)));
                              zf::S s3387;
                              {
                                zf::Acc acc3391(st);
                                for (zf::Arcs it3388(st, t3384); it3388.next();) {
                                  rt.tick();
                                  const zf::Label h3389 = it3388.label;
                                  const zf::S t3390 = it3388.target;
                                  const zf::Path hp3477 = zf::Path::one(h3389);
                                  zf::S s3393;
                                  {
                                    zf::Acc acc3397(st);
                                    for (zf::Arcs it3394(st, t3390); it3394.next();) {
                                      rt.tick();
                                      const zf::Label h3395 = it3394.label;
                                      const zf::S t3396 = it3394.target;
                                      const zf::Path hp3478 = zf::Path::one(h3395);
                                      const zf::Path p3479 = zf::Path::cat(hp3477, hp3478);
                                      zf::S s3399;
                                      {
                                        zf::Acc acc3403(st);
                                        for (zf::Arcs it3400(st, t3396); it3400.next();) {
                                          rt.tick();
                                          const zf::Label h3401 = it3400.label;
                                          const zf::S t3402 = it3400.target;
                                          const zf::Path hp3480 = zf::Path::one(h3401);
                                          const zf::Path p3481 = zf::Path::cat(p3479, hp3480);
                                          zf::S s3405;
                                          {
                                            zf::Acc acc3409(st);
                                            for (zf::Arcs it3406(st, t3402); it3406.next();) {
                                              rt.tick();
                                              const zf::Label h3407 = it3406.label;
                                              const zf::S t3408 = it3406.target;
                                              const zf::Path hp3482 = zf::Path::one(h3407);
                                              const zf::Path p3483 = zf::Path::cat(p3481, hp3482);
                                              const zf::Path p3484 = zf::Path::cat(K5, p3483);
                                              const zf::S s3485 = zf::mat(st, zf::uni(zf::base(s3476), zf::single(st, p3484)));
                                              zf::S s3411;
                                              {
                                                zf::Acc acc3415(st);
                                                for (zf::Arcs it3412(st, t3408); it3412.next();) {
                                                rt.tick();
                                                const zf::Label h3413 = it3412.label;
                                                const zf::S t3414 = it3412.target;
                                                const zf::Path hp3486 = zf::Path::one(h3413);
                                                zf::S s3417;
                                                {
                                                zf::Acc acc3421(st);
                                                for (zf::Arcs it3418(st, t3414); it3418.next();) {
                                                rt.tick();
                                                const zf::Label h3419 = it3418.label;
                                                const zf::S t3420 = it3418.target;
                                                const zf::Path hp3487 = zf::Path::one(h3419);
                                                const zf::Path p3488 = zf::Path::cat(hp3486, hp3487);
                                                zf::S s3423;
                                                {
                                                zf::Acc acc3427(st);
                                                for (zf::Arcs it3424(st, t3420); it3424.next();) {
                                                rt.tick();
                                                const zf::Label h3425 = it3424.label;
                                                const zf::S t3426 = it3424.target;
                                                const zf::Path hp3489 = zf::Path::one(h3425);
                                                const zf::Path p3490 = zf::Path::cat(p3488, hp3489);
                                                zf::S s3429;
                                                {
                                                zf::Acc acc3433(st);
                                                for (zf::Arcs it3430(st, t3426); it3430.next();) {
                                                rt.tick();
                                                const zf::Label h3431 = it3430.label;
                                                const zf::S t3432 = it3430.target;
                                                const zf::Path hp3491 = zf::Path::one(h3431);
                                                const zf::Path p3492 = zf::Path::cat(p3490, hp3491);
                                                const zf::Path p3493 = zf::Path::cat(K6, p3492);
                                                const zf::S s3494 = zf::mat(st, zf::uni(zf::base(s3485), zf::single(st, p3493)));
                                                zf::S s3435;
                                                {
                                                zf::Acc acc3439(st);
                                                for (zf::Arcs it3436(st, t3432); it3436.next();) {
                                                rt.tick();
                                                const zf::Label h3437 = it3436.label;
                                                const zf::S t3438 = it3436.target;
                                                const zf::Path hp3495 = zf::Path::one(h3437);
                                                zf::S s3441;
                                                {
                                                zf::Acc acc3445(st);
                                                for (zf::Arcs it3442(st, t3438); it3442.next();) {
                                                rt.tick();
                                                const zf::Label h3443 = it3442.label;
                                                const zf::S t3444 = it3442.target;
                                                const zf::Path hp3496 = zf::Path::one(h3443);
                                                const zf::Path p3497 = zf::Path::cat(hp3495, hp3496);
                                                zf::S s3447;
                                                {
                                                zf::Acc acc3451(st);
                                                for (zf::Arcs it3448(st, t3444); it3448.next();) {
                                                rt.tick();
                                                const zf::Label h3449 = it3448.label;
                                                const zf::S t3450 = it3448.target;
                                                const zf::Path hp3498 = zf::Path::one(h3449);
                                                const zf::Path p3499 = zf::Path::cat(p3497, hp3498);
                                                zf::S s3453;
                                                {
                                                zf::Acc acc3457(st);
                                                for (zf::Arcs it3454(st, t3450); it3454.next();) {
                                                rt.tick();
                                                const zf::Label h3455 = it3454.label;
                                                const zf::S t3456 = it3454.target;
                                                const zf::Path hp3500 = zf::Path::one(h3455);
                                                const zf::Path p3501 = zf::Path::cat(p3499, hp3500);
                                                const zf::Path p3502 = zf::Path::cat(K7, p3501);
                                                const zf::S s3503 = zf::mat(st, zf::uni(zf::base(s3494), zf::single(st, p3502)));
                                                const zf::S s3741 = f3505(rt, t3456, s3503);
                                                const zf::S r3458 = s3741;
                                                acc3457.add(r3458);
                                                }
                                                s3453 = acc3457.done();
                                                }
                                                const zf::S r3452 = s3453;
                                                acc3451.add(r3452);
                                                }
                                                s3447 = acc3451.done();
                                                }
                                                const zf::S r3446 = s3447;
                                                acc3445.add(r3446);
                                                }
                                                s3441 = acc3445.done();
                                                }
                                                const zf::S r3440 = s3441;
                                                acc3439.add(r3440);
                                                }
                                                s3435 = acc3439.done();
                                                }
                                                const zf::S r3434 = s3435;
                                                acc3433.add(r3434);
                                                }
                                                s3429 = acc3433.done();
                                                }
                                                const zf::S r3428 = s3429;
                                                acc3427.add(r3428);
                                                }
                                                s3423 = acc3427.done();
                                                }
                                                const zf::S r3422 = s3423;
                                                acc3421.add(r3422);
                                                }
                                                s3417 = acc3421.done();
                                                }
                                                const zf::S r3416 = s3417;
                                                acc3415.add(r3416);
                                                }
                                                s3411 = acc3415.done();
                                              }
                                              const zf::S r3410 = s3411;
                                              acc3409.add(r3410);
                                            }
                                            s3405 = acc3409.done();
                                          }
                                          const zf::S r3404 = s3405;
                                          acc3403.add(r3404);
                                        }
                                        s3399 = acc3403.done();
                                      }
                                      const zf::S r3398 = s3399;
                                      acc3397.add(r3398);
                                    }
                                    s3393 = acc3397.done();
                                  }
                                  const zf::S r3392 = s3393;
                                  acc3391.add(r3392);
                                }
                                s3387 = acc3391.done();
                              }
                              const zf::S r3386 = s3387;
                              acc3385.add(r3386);
                            }
                            s3381 = acc3385.done();
                          }
                          const zf::S r3380 = s3381;
                          acc3379.add(r3380);
                        }
                        s3375 = acc3379.done();
                      }
                      const zf::S r3374 = s3375;
                      acc3373.add(r3374);
                    }
                    s3369 = acc3373.done();
                  }
                  const zf::S r3368 = s3369;
                  acc3367.add(r3368);
                }
                s3363 = acc3367.done();
              }
              const zf::S r3362 = s3363;
              acc3361.add(r3362);
            }
            s3357 = acc3361.done();
          }
          const zf::S r3356 = s3357;
          acc3355.add(r3356);
        }
        s3351 = acc3355.done();
      }
      const zf::S r3350 = s3351;
      acc3349.add(r3350);
    }
    s3345 = acc3349.done();
  }
  return s3345;
}
static zf::S f4172(zf::Rt& rt, zf::S q4128, const zf::Path& q4134, zf::S q4171) {
  zf::Store& st = rt.st;
  zf::S s4173;
  {
    zf::Acc acc4177(st);
    for (zf::Arcs it4174(st, q4128); it4174.next();) {
      rt.tick();
      const zf::Label h4175 = it4174.label;
      const zf::S t4176 = it4174.target;
      const zf::Path hp4236 = zf::Path::one(h4175);
      const zf::Path p4237 = zf::Path::cat(q4134, hp4236);
      const zf::Path p4238 = zf::Path::cat(K12, p4237);
      const zf::S s4239 = zf::mat(st, zf::uni(zf::base(q4171), zf::single(st, p4238)));
      zf::S s4179;
      {
        zf::Acc acc4183(st);
        for (zf::Arcs it4180(st, t4176); it4180.next();) {
          rt.tick();
          const zf::Label h4181 = it4180.label;
          const zf::S t4182 = it4180.target;
          const zf::Path hp4240 = zf::Path::one(h4181);
          zf::S s4185;
          {
            zf::Acc acc4189(st);
            for (zf::Arcs it4186(st, t4182); it4186.next();) {
              rt.tick();
              const zf::Label h4187 = it4186.label;
              const zf::S t4188 = it4186.target;
              const zf::Path hp4241 = zf::Path::one(h4187);
              const zf::Path p4242 = zf::Path::cat(hp4240, hp4241);
              zf::S s4191;
              {
                zf::Acc acc4195(st);
                for (zf::Arcs it4192(st, t4188); it4192.next();) {
                  rt.tick();
                  const zf::Label h4193 = it4192.label;
                  const zf::S t4194 = it4192.target;
                  const zf::Path hp4243 = zf::Path::one(h4193);
                  const zf::Path p4244 = zf::Path::cat(p4242, hp4243);
                  zf::S s4197;
                  {
                    zf::Acc acc4201(st);
                    for (zf::Arcs it4198(st, t4194); it4198.next();) {
                      rt.tick();
                      const zf::Label h4199 = it4198.label;
                      const zf::S t4200 = it4198.target;
                      zf::S s4203;
                      {
                        zf::Acc acc4207(st);
                        for (zf::Arcs it4204(st, t4200); it4204.next();) {
                          rt.tick();
                          const zf::Label h4205 = it4204.label;
                          const zf::S t4206 = it4204.target;
                          const zf::Path hp4227 = zf::Path::one(h4205);
                          zf::S s4209;
                          {
                            zf::Acc acc4213(st);
                            for (zf::Arcs it4210(st, t4206); it4210.next();) {
                              rt.tick();
                              const zf::Label h4211 = it4210.label;
                              const zf::S t4212 = it4210.target;
                              const zf::Path hp4228 = zf::Path::one(h4211);
                              const zf::Path p4229 = zf::Path::cat(hp4227, hp4228);
                              zf::S s4215;
                              {
                                zf::Acc acc4219(st);
                                for (zf::Arcs it4216(st, t4212); it4216.next();) {
                                  rt.tick();
                                  const zf::Label h4217 = it4216.label;
                                  const zf::S t4218 = it4216.target;
                                  const zf::Path hp4230 = zf::Path::one(h4217);
                                  const zf::Path p4231 = zf::Path::cat(p4229, hp4230);
                                  zf::S s4221;
                                  {
                                    zf::Acc acc4225(st);
                                    for (zf::Arcs it4222(st, t4218); it4222.next();) {
                                      rt.tick();
                                      const zf::Label h4223 = it4222.label;
                                      const zf::S t4224 = it4222.target;
                                      const zf::Path hp4232 = zf::Path::one(h4223);
                                      const zf::Path p4233 = zf::Path::cat(p4231, hp4232);
                                      const zf::Path p4234 = zf::Path::cat(K13, p4233);
                                      const zf::S r4226 = zf::mat(st, zf::single(st, p4234));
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
                      const zf::Path hp4245 = zf::Path::one(h4199);
                      zf::S s4235 = zf::kEmpty;
                      if (zf::has_groups(st, t4200)) {
                        const zf::Path p4246 = zf::Path::cat(p4244, hp4245);
                        const zf::Path p4247 = zf::Path::cat(K14, p4246);
                        s4235 = zf::mat(st, zf::uni(zf::base(s4239), zf::single(st, p4247)));
                      }
                      const zf::S r4202 = zf::mat(st, zf::uni(zf::base(s4203), zf::base(s4235)));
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
  return s4173;
}
static zf::S f4013(zf::Rt& rt, zf::S q3967, zf::S q4012) {
  zf::Store& st = rt.st;
  zf::S s4014;
  {
    zf::Acc acc4018(st);
    for (zf::Arcs it4015(st, q3967); it4015.next();) {
      rt.tick();
      const zf::Label h4016 = it4015.label;
      const zf::S t4017 = it4015.target;
      const zf::Path hp4135 = zf::Path::one(h4016);
      zf::S s4020;
      {
        zf::Acc acc4024(st);
        for (zf::Arcs it4021(st, t4017); it4021.next();) {
          rt.tick();
          const zf::Label h4022 = it4021.label;
          const zf::S t4023 = it4021.target;
          const zf::Path hp4136 = zf::Path::one(h4022);
          const zf::Path p4137 = zf::Path::cat(hp4135, hp4136);
          zf::S s4026;
          {
            zf::Acc acc4030(st);
            for (zf::Arcs it4027(st, t4023); it4027.next();) {
              rt.tick();
              const zf::Label h4028 = it4027.label;
              const zf::S t4029 = it4027.target;
              const zf::Path hp4138 = zf::Path::one(h4028);
              const zf::Path p4139 = zf::Path::cat(p4137, hp4138);
              zf::S s4032;
              {
                zf::Acc acc4036(st);
                for (zf::Arcs it4033(st, t4029); it4033.next();) {
                  rt.tick();
                  const zf::Label h4034 = it4033.label;
                  const zf::S t4035 = it4033.target;
                  const zf::Path hp4140 = zf::Path::one(h4034);
                  const zf::Path p4141 = zf::Path::cat(p4139, hp4140);
                  const zf::Path p4142 = zf::Path::cat(K8, p4141);
                  const zf::S s4143 = zf::mat(st, zf::uni(zf::base(q4012), zf::single(st, p4142)));
                  zf::S s4038;
                  {
                    zf::Acc acc4042(st);
                    for (zf::Arcs it4039(st, t4035); it4039.next();) {
                      rt.tick();
                      const zf::Label h4040 = it4039.label;
                      const zf::S t4041 = it4039.target;
                      const zf::Path hp4144 = zf::Path::one(h4040);
                      zf::S s4044;
                      {
                        zf::Acc acc4048(st);
                        for (zf::Arcs it4045(st, t4041); it4045.next();) {
                          rt.tick();
                          const zf::Label h4046 = it4045.label;
                          const zf::S t4047 = it4045.target;
                          const zf::Path hp4145 = zf::Path::one(h4046);
                          const zf::Path p4146 = zf::Path::cat(hp4144, hp4145);
                          zf::S s4050;
                          {
                            zf::Acc acc4054(st);
                            for (zf::Arcs it4051(st, t4047); it4051.next();) {
                              rt.tick();
                              const zf::Label h4052 = it4051.label;
                              const zf::S t4053 = it4051.target;
                              const zf::Path hp4147 = zf::Path::one(h4052);
                              const zf::Path p4148 = zf::Path::cat(p4146, hp4147);
                              zf::S s4056;
                              {
                                zf::Acc acc4060(st);
                                for (zf::Arcs it4057(st, t4053); it4057.next();) {
                                  rt.tick();
                                  const zf::Label h4058 = it4057.label;
                                  const zf::S t4059 = it4057.target;
                                  const zf::Path hp4149 = zf::Path::one(h4058);
                                  const zf::Path p4150 = zf::Path::cat(p4148, hp4149);
                                  const zf::Path p4151 = zf::Path::cat(K9, p4150);
                                  const zf::S s4152 = zf::mat(st, zf::uni(zf::base(s4143), zf::single(st, p4151)));
                                  zf::S s4062;
                                  {
                                    zf::Acc acc4066(st);
                                    for (zf::Arcs it4063(st, t4059); it4063.next();) {
                                      rt.tick();
                                      const zf::Label h4064 = it4063.label;
                                      const zf::S t4065 = it4063.target;
                                      const zf::Path hp4153 = zf::Path::one(h4064);
                                      zf::S s4068;
                                      {
                                        zf::Acc acc4072(st);
                                        for (zf::Arcs it4069(st, t4065); it4069.next();) {
                                          rt.tick();
                                          const zf::Label h4070 = it4069.label;
                                          const zf::S t4071 = it4069.target;
                                          const zf::Path hp4154 = zf::Path::one(h4070);
                                          const zf::Path p4155 = zf::Path::cat(hp4153, hp4154);
                                          zf::S s4074;
                                          {
                                            zf::Acc acc4078(st);
                                            for (zf::Arcs it4075(st, t4071); it4075.next();) {
                                              rt.tick();
                                              const zf::Label h4076 = it4075.label;
                                              const zf::S t4077 = it4075.target;
                                              const zf::Path hp4156 = zf::Path::one(h4076);
                                              const zf::Path p4157 = zf::Path::cat(p4155, hp4156);
                                              zf::S s4080;
                                              {
                                                zf::Acc acc4084(st);
                                                for (zf::Arcs it4081(st, t4077); it4081.next();) {
                                                rt.tick();
                                                const zf::Label h4082 = it4081.label;
                                                const zf::S t4083 = it4081.target;
                                                const zf::Path hp4158 = zf::Path::one(h4082);
                                                const zf::Path p4159 = zf::Path::cat(p4157, hp4158);
                                                const zf::Path p4160 = zf::Path::cat(K10, p4159);
                                                const zf::S s4161 = zf::mat(st, zf::uni(zf::base(s4152), zf::single(st, p4160)));
                                                zf::S s4086;
                                                {
                                                zf::Acc acc4090(st);
                                                for (zf::Arcs it4087(st, t4083); it4087.next();) {
                                                rt.tick();
                                                const zf::Label h4088 = it4087.label;
                                                const zf::S t4089 = it4087.target;
                                                const zf::Path hp4162 = zf::Path::one(h4088);
                                                zf::S s4092;
                                                {
                                                zf::Acc acc4096(st);
                                                for (zf::Arcs it4093(st, t4089); it4093.next();) {
                                                rt.tick();
                                                const zf::Label h4094 = it4093.label;
                                                const zf::S t4095 = it4093.target;
                                                const zf::Path hp4163 = zf::Path::one(h4094);
                                                const zf::Path p4164 = zf::Path::cat(hp4162, hp4163);
                                                zf::S s4098;
                                                {
                                                zf::Acc acc4102(st);
                                                for (zf::Arcs it4099(st, t4095); it4099.next();) {
                                                rt.tick();
                                                const zf::Label h4100 = it4099.label;
                                                const zf::S t4101 = it4099.target;
                                                const zf::Path hp4165 = zf::Path::one(h4100);
                                                const zf::Path p4166 = zf::Path::cat(p4164, hp4165);
                                                zf::S s4104;
                                                {
                                                zf::Acc acc4108(st);
                                                for (zf::Arcs it4105(st, t4101); it4105.next();) {
                                                rt.tick();
                                                const zf::Label h4106 = it4105.label;
                                                const zf::S t4107 = it4105.target;
                                                const zf::Path hp4167 = zf::Path::one(h4106);
                                                const zf::Path p4168 = zf::Path::cat(p4166, hp4167);
                                                const zf::Path p4169 = zf::Path::cat(K11, p4168);
                                                const zf::S s4170 = zf::mat(st, zf::uni(zf::base(s4161), zf::single(st, p4169)));
                                                zf::S s4110;
                                                {
                                                zf::Acc acc4114(st);
                                                for (zf::Arcs it4111(st, t4107); it4111.next();) {
                                                rt.tick();
                                                const zf::Label h4112 = it4111.label;
                                                const zf::S t4113 = it4111.target;
                                                const zf::Path hp4129 = zf::Path::one(h4112);
                                                zf::S s4116;
                                                {
                                                zf::Acc acc4120(st);
                                                for (zf::Arcs it4117(st, t4113); it4117.next();) {
                                                rt.tick();
                                                const zf::Label h4118 = it4117.label;
                                                const zf::S t4119 = it4117.target;
                                                const zf::Path hp4130 = zf::Path::one(h4118);
                                                const zf::Path p4131 = zf::Path::cat(hp4129, hp4130);
                                                zf::S s4122;
                                                {
                                                zf::Acc acc4126(st);
                                                for (zf::Arcs it4123(st, t4119); it4123.next();) {
                                                rt.tick();
                                                const zf::Label h4124 = it4123.label;
                                                const zf::S t4125 = it4123.target;
                                                const zf::Path hp4132 = zf::Path::one(h4124);
                                                const zf::Path p4133 = zf::Path::cat(p4131, hp4132);
                                                const zf::S s4248 = f4172(rt, t4125, p4133, s4170);
                                                const zf::S r4127 = s4248;
                                                acc4126.add(r4127);
                                                }
                                                s4122 = acc4126.done();
                                                }
                                                const zf::S r4121 = s4122;
                                                acc4120.add(r4121);
                                                }
                                                s4116 = acc4120.done();
                                                }
                                                const zf::S r4115 = s4116;
                                                acc4114.add(r4115);
                                                }
                                                s4110 = acc4114.done();
                                                }
                                                const zf::S r4109 = s4110;
                                                acc4108.add(r4109);
                                                }
                                                s4104 = acc4108.done();
                                                }
                                                const zf::S r4103 = s4104;
                                                acc4102.add(r4103);
                                                }
                                                s4098 = acc4102.done();
                                                }
                                                const zf::S r4097 = s4098;
                                                acc4096.add(r4097);
                                                }
                                                s4092 = acc4096.done();
                                                }
                                                const zf::S r4091 = s4092;
                                                acc4090.add(r4091);
                                                }
                                                s4086 = acc4090.done();
                                                }
                                                const zf::S r4085 = s4086;
                                                acc4084.add(r4085);
                                                }
                                                s4080 = acc4084.done();
                                              }
                                              const zf::S r4079 = s4080;
                                              acc4078.add(r4079);
                                            }
                                            s4074 = acc4078.done();
                                          }
                                          const zf::S r4073 = s4074;
                                          acc4072.add(r4073);
                                        }
                                        s4068 = acc4072.done();
                                      }
                                      const zf::S r4067 = s4068;
                                      acc4066.add(r4067);
                                    }
                                    s4062 = acc4066.done();
                                  }
                                  const zf::S r4061 = s4062;
                                  acc4060.add(r4061);
                                }
                                s4056 = acc4060.done();
                              }
                              const zf::S r4055 = s4056;
                              acc4054.add(r4055);
                            }
                            s4050 = acc4054.done();
                          }
                          const zf::S r4049 = s4050;
                          acc4048.add(r4049);
                        }
                        s4044 = acc4048.done();
                      }
                      const zf::S r4043 = s4044;
                      acc4042.add(r4043);
                    }
                    s4038 = acc4042.done();
                  }
                  const zf::S r4037 = s4038;
                  acc4036.add(r4037);
                }
                s4032 = acc4036.done();
              }
              const zf::S r4031 = s4032;
              acc4030.add(r4031);
            }
            s4026 = acc4030.done();
          }
          const zf::S r4025 = s4026;
          acc4024.add(r4025);
        }
        s4020 = acc4024.done();
      }
      const zf::S r4019 = s4020;
      acc4018.add(r4019);
    }
    s4014 = acc4018.done();
  }
  return s4014;
}
static zf::S f3852(zf::Rt& rt, zf::S q3821, const zf::Path& q3823, zf::S q3851) {
  zf::Store& st = rt.st;
  zf::S s3853;
  {
    zf::Acc acc3857(st);
    for (zf::Arcs it3854(st, q3821); it3854.next();) {
      rt.tick();
      const zf::Label h3855 = it3854.label;
      const zf::S t3856 = it3854.target;
      const zf::Path hp3968 = zf::Path::one(h3855);
      const zf::Path p3969 = zf::Path::cat(q3823, hp3968);
      zf::S s3859;
      {
        zf::Acc acc3863(st);
        for (zf::Arcs it3860(st, t3856); it3860.next();) {
          rt.tick();
          const zf::Label h3861 = it3860.label;
          const zf::S t3862 = it3860.target;
          const zf::Path hp3970 = zf::Path::one(h3861);
          const zf::Path p3971 = zf::Path::cat(p3969, hp3970);
          zf::S s3865;
          {
            zf::Acc acc3869(st);
            for (zf::Arcs it3866(st, t3862); it3866.next();) {
              rt.tick();
              const zf::Label h3867 = it3866.label;
              const zf::S t3868 = it3866.target;
              const zf::Path hp3972 = zf::Path::one(h3867);
              const zf::Path p3973 = zf::Path::cat(p3971, hp3972);
              const zf::Path p3974 = zf::Path::cat(K2, p3973);
              const zf::S s3975 = zf::mat(st, zf::uni(zf::base(q3851), zf::single(st, p3974)));
              zf::S s3871;
              {
                zf::Acc acc3875(st);
                for (zf::Arcs it3872(st, t3868); it3872.next();) {
                  rt.tick();
                  const zf::Label h3873 = it3872.label;
                  const zf::S t3874 = it3872.target;
                  const zf::Path hp3976 = zf::Path::one(h3873);
                  zf::S s3877;
                  {
                    zf::Acc acc3881(st);
                    for (zf::Arcs it3878(st, t3874); it3878.next();) {
                      rt.tick();
                      const zf::Label h3879 = it3878.label;
                      const zf::S t3880 = it3878.target;
                      const zf::Path hp3977 = zf::Path::one(h3879);
                      const zf::Path p3978 = zf::Path::cat(hp3976, hp3977);
                      zf::S s3883;
                      {
                        zf::Acc acc3887(st);
                        for (zf::Arcs it3884(st, t3880); it3884.next();) {
                          rt.tick();
                          const zf::Label h3885 = it3884.label;
                          const zf::S t3886 = it3884.target;
                          const zf::Path hp3979 = zf::Path::one(h3885);
                          const zf::Path p3980 = zf::Path::cat(p3978, hp3979);
                          zf::S s3889;
                          {
                            zf::Acc acc3893(st);
                            for (zf::Arcs it3890(st, t3886); it3890.next();) {
                              rt.tick();
                              const zf::Label h3891 = it3890.label;
                              const zf::S t3892 = it3890.target;
                              const zf::Path hp3981 = zf::Path::one(h3891);
                              const zf::Path p3982 = zf::Path::cat(p3980, hp3981);
                              const zf::Path p3983 = zf::Path::cat(K3, p3982);
                              const zf::S s3984 = zf::mat(st, zf::uni(zf::base(s3975), zf::single(st, p3983)));
                              zf::S s3895;
                              {
                                zf::Acc acc3899(st);
                                for (zf::Arcs it3896(st, t3892); it3896.next();) {
                                  rt.tick();
                                  const zf::Label h3897 = it3896.label;
                                  const zf::S t3898 = it3896.target;
                                  const zf::Path hp3985 = zf::Path::one(h3897);
                                  zf::S s3901;
                                  {
                                    zf::Acc acc3905(st);
                                    for (zf::Arcs it3902(st, t3898); it3902.next();) {
                                      rt.tick();
                                      const zf::Label h3903 = it3902.label;
                                      const zf::S t3904 = it3902.target;
                                      const zf::Path hp3986 = zf::Path::one(h3903);
                                      const zf::Path p3987 = zf::Path::cat(hp3985, hp3986);
                                      zf::S s3907;
                                      {
                                        zf::Acc acc3911(st);
                                        for (zf::Arcs it3908(st, t3904); it3908.next();) {
                                          rt.tick();
                                          const zf::Label h3909 = it3908.label;
                                          const zf::S t3910 = it3908.target;
                                          const zf::Path hp3988 = zf::Path::one(h3909);
                                          const zf::Path p3989 = zf::Path::cat(p3987, hp3988);
                                          zf::S s3913;
                                          {
                                            zf::Acc acc3917(st);
                                            for (zf::Arcs it3914(st, t3910); it3914.next();) {
                                              rt.tick();
                                              const zf::Label h3915 = it3914.label;
                                              const zf::S t3916 = it3914.target;
                                              const zf::Path hp3990 = zf::Path::one(h3915);
                                              const zf::Path p3991 = zf::Path::cat(p3989, hp3990);
                                              const zf::Path p3992 = zf::Path::cat(K4, p3991);
                                              const zf::S s3993 = zf::mat(st, zf::uni(zf::base(s3984), zf::single(st, p3992)));
                                              zf::S s3919;
                                              {
                                                zf::Acc acc3923(st);
                                                for (zf::Arcs it3920(st, t3916); it3920.next();) {
                                                rt.tick();
                                                const zf::Label h3921 = it3920.label;
                                                const zf::S t3922 = it3920.target;
                                                const zf::Path hp3994 = zf::Path::one(h3921);
                                                zf::S s3925;
                                                {
                                                zf::Acc acc3929(st);
                                                for (zf::Arcs it3926(st, t3922); it3926.next();) {
                                                rt.tick();
                                                const zf::Label h3927 = it3926.label;
                                                const zf::S t3928 = it3926.target;
                                                const zf::Path hp3995 = zf::Path::one(h3927);
                                                const zf::Path p3996 = zf::Path::cat(hp3994, hp3995);
                                                zf::S s3931;
                                                {
                                                zf::Acc acc3935(st);
                                                for (zf::Arcs it3932(st, t3928); it3932.next();) {
                                                rt.tick();
                                                const zf::Label h3933 = it3932.label;
                                                const zf::S t3934 = it3932.target;
                                                const zf::Path hp3997 = zf::Path::one(h3933);
                                                const zf::Path p3998 = zf::Path::cat(p3996, hp3997);
                                                zf::S s3937;
                                                {
                                                zf::Acc acc3941(st);
                                                for (zf::Arcs it3938(st, t3934); it3938.next();) {
                                                rt.tick();
                                                const zf::Label h3939 = it3938.label;
                                                const zf::S t3940 = it3938.target;
                                                const zf::Path hp3999 = zf::Path::one(h3939);
                                                const zf::Path p4000 = zf::Path::cat(p3998, hp3999);
                                                const zf::Path p4001 = zf::Path::cat(K6, p4000);
                                                const zf::S s4002 = zf::mat(st, zf::uni(zf::base(s3993), zf::single(st, p4001)));
                                                zf::S s3943;
                                                {
                                                zf::Acc acc3947(st);
                                                for (zf::Arcs it3944(st, t3940); it3944.next();) {
                                                rt.tick();
                                                const zf::Label h3945 = it3944.label;
                                                const zf::S t3946 = it3944.target;
                                                const zf::Path hp4003 = zf::Path::one(h3945);
                                                zf::S s3949;
                                                {
                                                zf::Acc acc3953(st);
                                                for (zf::Arcs it3950(st, t3946); it3950.next();) {
                                                rt.tick();
                                                const zf::Label h3951 = it3950.label;
                                                const zf::S t3952 = it3950.target;
                                                const zf::Path hp4004 = zf::Path::one(h3951);
                                                const zf::Path p4005 = zf::Path::cat(hp4003, hp4004);
                                                zf::S s3955;
                                                {
                                                zf::Acc acc3959(st);
                                                for (zf::Arcs it3956(st, t3952); it3956.next();) {
                                                rt.tick();
                                                const zf::Label h3957 = it3956.label;
                                                const zf::S t3958 = it3956.target;
                                                const zf::Path hp4006 = zf::Path::one(h3957);
                                                const zf::Path p4007 = zf::Path::cat(p4005, hp4006);
                                                zf::S s3961;
                                                {
                                                zf::Acc acc3965(st);
                                                for (zf::Arcs it3962(st, t3958); it3962.next();) {
                                                rt.tick();
                                                const zf::Label h3963 = it3962.label;
                                                const zf::S t3964 = it3962.target;
                                                const zf::Path hp4008 = zf::Path::one(h3963);
                                                const zf::Path p4009 = zf::Path::cat(p4007, hp4008);
                                                const zf::Path p4010 = zf::Path::cat(K7, p4009);
                                                const zf::S s4011 = zf::mat(st, zf::uni(zf::base(s4002), zf::single(st, p4010)));
                                                const zf::S s4249 = f4013(rt, t3964, s4011);
                                                const zf::S r3966 = s4249;
                                                acc3965.add(r3966);
                                                }
                                                s3961 = acc3965.done();
                                                }
                                                const zf::S r3960 = s3961;
                                                acc3959.add(r3960);
                                                }
                                                s3955 = acc3959.done();
                                                }
                                                const zf::S r3954 = s3955;
                                                acc3953.add(r3954);
                                                }
                                                s3949 = acc3953.done();
                                                }
                                                const zf::S r3948 = s3949;
                                                acc3947.add(r3948);
                                                }
                                                s3943 = acc3947.done();
                                                }
                                                const zf::S r3942 = s3943;
                                                acc3941.add(r3942);
                                                }
                                                s3937 = acc3941.done();
                                                }
                                                const zf::S r3936 = s3937;
                                                acc3935.add(r3936);
                                                }
                                                s3931 = acc3935.done();
                                                }
                                                const zf::S r3930 = s3931;
                                                acc3929.add(r3930);
                                                }
                                                s3925 = acc3929.done();
                                                }
                                                const zf::S r3924 = s3925;
                                                acc3923.add(r3924);
                                                }
                                                s3919 = acc3923.done();
                                              }
                                              const zf::S r3918 = s3919;
                                              acc3917.add(r3918);
                                            }
                                            s3913 = acc3917.done();
                                          }
                                          const zf::S r3912 = s3913;
                                          acc3911.add(r3912);
                                        }
                                        s3907 = acc3911.done();
                                      }
                                      const zf::S r3906 = s3907;
                                      acc3905.add(r3906);
                                    }
                                    s3901 = acc3905.done();
                                  }
                                  const zf::S r3900 = s3901;
                                  acc3899.add(r3900);
                                }
                                s3895 = acc3899.done();
                              }
                              const zf::S r3894 = s3895;
                              acc3893.add(r3894);
                            }
                            s3889 = acc3893.done();
                          }
                          const zf::S r3888 = s3889;
                          acc3887.add(r3888);
                        }
                        s3883 = acc3887.done();
                      }
                      const zf::S r3882 = s3883;
                      acc3881.add(r3882);
                    }
                    s3877 = acc3881.done();
                  }
                  const zf::S r3876 = s3877;
                  acc3875.add(r3876);
                }
                s3871 = acc3875.done();
              }
              const zf::S r3870 = s3871;
              acc3869.add(r3870);
            }
            s3865 = acc3869.done();
          }
          const zf::S r3864 = s3865;
          acc3863.add(r3864);
        }
        s3859 = acc3863.done();
      }
      const zf::S r3858 = s3859;
      acc3857.add(r3858);
    }
    s3853 = acc3857.done();
  }
  return s3853;
}
static zf::S f4680(zf::Rt& rt, zf::S q4636, const zf::Path& q4642, zf::S q4679) {
  zf::Store& st = rt.st;
  zf::S s4681;
  {
    zf::Acc acc4685(st);
    for (zf::Arcs it4682(st, q4636); it4682.next();) {
      rt.tick();
      const zf::Label h4683 = it4682.label;
      const zf::S t4684 = it4682.target;
      const zf::Path hp4744 = zf::Path::one(h4683);
      const zf::Path p4745 = zf::Path::cat(q4642, hp4744);
      const zf::Path p4746 = zf::Path::cat(K12, p4745);
      const zf::S s4747 = zf::mat(st, zf::uni(zf::base(q4679), zf::single(st, p4746)));
      zf::S s4687;
      {
        zf::Acc acc4691(st);
        for (zf::Arcs it4688(st, t4684); it4688.next();) {
          rt.tick();
          const zf::Label h4689 = it4688.label;
          const zf::S t4690 = it4688.target;
          const zf::Path hp4748 = zf::Path::one(h4689);
          zf::S s4693;
          {
            zf::Acc acc4697(st);
            for (zf::Arcs it4694(st, t4690); it4694.next();) {
              rt.tick();
              const zf::Label h4695 = it4694.label;
              const zf::S t4696 = it4694.target;
              const zf::Path hp4749 = zf::Path::one(h4695);
              const zf::Path p4750 = zf::Path::cat(hp4748, hp4749);
              zf::S s4699;
              {
                zf::Acc acc4703(st);
                for (zf::Arcs it4700(st, t4696); it4700.next();) {
                  rt.tick();
                  const zf::Label h4701 = it4700.label;
                  const zf::S t4702 = it4700.target;
                  const zf::Path hp4751 = zf::Path::one(h4701);
                  const zf::Path p4752 = zf::Path::cat(p4750, hp4751);
                  zf::S s4705;
                  {
                    zf::Acc acc4709(st);
                    for (zf::Arcs it4706(st, t4702); it4706.next();) {
                      rt.tick();
                      const zf::Label h4707 = it4706.label;
                      const zf::S t4708 = it4706.target;
                      zf::S s4711;
                      {
                        zf::Acc acc4715(st);
                        for (zf::Arcs it4712(st, t4708); it4712.next();) {
                          rt.tick();
                          const zf::Label h4713 = it4712.label;
                          const zf::S t4714 = it4712.target;
                          const zf::Path hp4735 = zf::Path::one(h4713);
                          zf::S s4717;
                          {
                            zf::Acc acc4721(st);
                            for (zf::Arcs it4718(st, t4714); it4718.next();) {
                              rt.tick();
                              const zf::Label h4719 = it4718.label;
                              const zf::S t4720 = it4718.target;
                              const zf::Path hp4736 = zf::Path::one(h4719);
                              const zf::Path p4737 = zf::Path::cat(hp4735, hp4736);
                              zf::S s4723;
                              {
                                zf::Acc acc4727(st);
                                for (zf::Arcs it4724(st, t4720); it4724.next();) {
                                  rt.tick();
                                  const zf::Label h4725 = it4724.label;
                                  const zf::S t4726 = it4724.target;
                                  const zf::Path hp4738 = zf::Path::one(h4725);
                                  const zf::Path p4739 = zf::Path::cat(p4737, hp4738);
                                  zf::S s4729;
                                  {
                                    zf::Acc acc4733(st);
                                    for (zf::Arcs it4730(st, t4726); it4730.next();) {
                                      rt.tick();
                                      const zf::Label h4731 = it4730.label;
                                      const zf::S t4732 = it4730.target;
                                      const zf::Path hp4740 = zf::Path::one(h4731);
                                      const zf::Path p4741 = zf::Path::cat(p4739, hp4740);
                                      const zf::Path p4742 = zf::Path::cat(K13, p4741);
                                      const zf::S r4734 = zf::mat(st, zf::single(st, p4742));
                                      acc4733.add(r4734);
                                    }
                                    s4729 = acc4733.done();
                                  }
                                  const zf::S r4728 = s4729;
                                  acc4727.add(r4728);
                                }
                                s4723 = acc4727.done();
                              }
                              const zf::S r4722 = s4723;
                              acc4721.add(r4722);
                            }
                            s4717 = acc4721.done();
                          }
                          const zf::S r4716 = s4717;
                          acc4715.add(r4716);
                        }
                        s4711 = acc4715.done();
                      }
                      const zf::Path hp4753 = zf::Path::one(h4707);
                      zf::S s4743 = zf::kEmpty;
                      if (zf::has_groups(st, t4708)) {
                        const zf::Path p4754 = zf::Path::cat(p4752, hp4753);
                        const zf::Path p4755 = zf::Path::cat(K14, p4754);
                        s4743 = zf::mat(st, zf::uni(zf::base(s4747), zf::single(st, p4755)));
                      }
                      const zf::S r4710 = zf::mat(st, zf::uni(zf::base(s4711), zf::base(s4743)));
                      acc4709.add(r4710);
                    }
                    s4705 = acc4709.done();
                  }
                  const zf::S r4704 = s4705;
                  acc4703.add(r4704);
                }
                s4699 = acc4703.done();
              }
              const zf::S r4698 = s4699;
              acc4697.add(r4698);
            }
            s4693 = acc4697.done();
          }
          const zf::S r4692 = s4693;
          acc4691.add(r4692);
        }
        s4687 = acc4691.done();
      }
      const zf::S r4686 = s4687;
      acc4685.add(r4686);
    }
    s4681 = acc4685.done();
  }
  return s4681;
}
static zf::S f4521(zf::Rt& rt, zf::S q4475, zf::S q4520) {
  zf::Store& st = rt.st;
  zf::S s4522;
  {
    zf::Acc acc4526(st);
    for (zf::Arcs it4523(st, q4475); it4523.next();) {
      rt.tick();
      const zf::Label h4524 = it4523.label;
      const zf::S t4525 = it4523.target;
      const zf::Path hp4643 = zf::Path::one(h4524);
      zf::S s4528;
      {
        zf::Acc acc4532(st);
        for (zf::Arcs it4529(st, t4525); it4529.next();) {
          rt.tick();
          const zf::Label h4530 = it4529.label;
          const zf::S t4531 = it4529.target;
          const zf::Path hp4644 = zf::Path::one(h4530);
          const zf::Path p4645 = zf::Path::cat(hp4643, hp4644);
          zf::S s4534;
          {
            zf::Acc acc4538(st);
            for (zf::Arcs it4535(st, t4531); it4535.next();) {
              rt.tick();
              const zf::Label h4536 = it4535.label;
              const zf::S t4537 = it4535.target;
              const zf::Path hp4646 = zf::Path::one(h4536);
              const zf::Path p4647 = zf::Path::cat(p4645, hp4646);
              zf::S s4540;
              {
                zf::Acc acc4544(st);
                for (zf::Arcs it4541(st, t4537); it4541.next();) {
                  rt.tick();
                  const zf::Label h4542 = it4541.label;
                  const zf::S t4543 = it4541.target;
                  const zf::Path hp4648 = zf::Path::one(h4542);
                  const zf::Path p4649 = zf::Path::cat(p4647, hp4648);
                  const zf::Path p4650 = zf::Path::cat(K8, p4649);
                  const zf::S s4651 = zf::mat(st, zf::uni(zf::base(q4520), zf::single(st, p4650)));
                  zf::S s4546;
                  {
                    zf::Acc acc4550(st);
                    for (zf::Arcs it4547(st, t4543); it4547.next();) {
                      rt.tick();
                      const zf::Label h4548 = it4547.label;
                      const zf::S t4549 = it4547.target;
                      const zf::Path hp4652 = zf::Path::one(h4548);
                      zf::S s4552;
                      {
                        zf::Acc acc4556(st);
                        for (zf::Arcs it4553(st, t4549); it4553.next();) {
                          rt.tick();
                          const zf::Label h4554 = it4553.label;
                          const zf::S t4555 = it4553.target;
                          const zf::Path hp4653 = zf::Path::one(h4554);
                          const zf::Path p4654 = zf::Path::cat(hp4652, hp4653);
                          zf::S s4558;
                          {
                            zf::Acc acc4562(st);
                            for (zf::Arcs it4559(st, t4555); it4559.next();) {
                              rt.tick();
                              const zf::Label h4560 = it4559.label;
                              const zf::S t4561 = it4559.target;
                              const zf::Path hp4655 = zf::Path::one(h4560);
                              const zf::Path p4656 = zf::Path::cat(p4654, hp4655);
                              zf::S s4564;
                              {
                                zf::Acc acc4568(st);
                                for (zf::Arcs it4565(st, t4561); it4565.next();) {
                                  rt.tick();
                                  const zf::Label h4566 = it4565.label;
                                  const zf::S t4567 = it4565.target;
                                  const zf::Path hp4657 = zf::Path::one(h4566);
                                  const zf::Path p4658 = zf::Path::cat(p4656, hp4657);
                                  const zf::Path p4659 = zf::Path::cat(K9, p4658);
                                  const zf::S s4660 = zf::mat(st, zf::uni(zf::base(s4651), zf::single(st, p4659)));
                                  zf::S s4570;
                                  {
                                    zf::Acc acc4574(st);
                                    for (zf::Arcs it4571(st, t4567); it4571.next();) {
                                      rt.tick();
                                      const zf::Label h4572 = it4571.label;
                                      const zf::S t4573 = it4571.target;
                                      const zf::Path hp4661 = zf::Path::one(h4572);
                                      zf::S s4576;
                                      {
                                        zf::Acc acc4580(st);
                                        for (zf::Arcs it4577(st, t4573); it4577.next();) {
                                          rt.tick();
                                          const zf::Label h4578 = it4577.label;
                                          const zf::S t4579 = it4577.target;
                                          const zf::Path hp4662 = zf::Path::one(h4578);
                                          const zf::Path p4663 = zf::Path::cat(hp4661, hp4662);
                                          zf::S s4582;
                                          {
                                            zf::Acc acc4586(st);
                                            for (zf::Arcs it4583(st, t4579); it4583.next();) {
                                              rt.tick();
                                              const zf::Label h4584 = it4583.label;
                                              const zf::S t4585 = it4583.target;
                                              const zf::Path hp4664 = zf::Path::one(h4584);
                                              const zf::Path p4665 = zf::Path::cat(p4663, hp4664);
                                              zf::S s4588;
                                              {
                                                zf::Acc acc4592(st);
                                                for (zf::Arcs it4589(st, t4585); it4589.next();) {
                                                rt.tick();
                                                const zf::Label h4590 = it4589.label;
                                                const zf::S t4591 = it4589.target;
                                                const zf::Path hp4666 = zf::Path::one(h4590);
                                                const zf::Path p4667 = zf::Path::cat(p4665, hp4666);
                                                const zf::Path p4668 = zf::Path::cat(K10, p4667);
                                                const zf::S s4669 = zf::mat(st, zf::uni(zf::base(s4660), zf::single(st, p4668)));
                                                zf::S s4594;
                                                {
                                                zf::Acc acc4598(st);
                                                for (zf::Arcs it4595(st, t4591); it4595.next();) {
                                                rt.tick();
                                                const zf::Label h4596 = it4595.label;
                                                const zf::S t4597 = it4595.target;
                                                const zf::Path hp4670 = zf::Path::one(h4596);
                                                zf::S s4600;
                                                {
                                                zf::Acc acc4604(st);
                                                for (zf::Arcs it4601(st, t4597); it4601.next();) {
                                                rt.tick();
                                                const zf::Label h4602 = it4601.label;
                                                const zf::S t4603 = it4601.target;
                                                const zf::Path hp4671 = zf::Path::one(h4602);
                                                const zf::Path p4672 = zf::Path::cat(hp4670, hp4671);
                                                zf::S s4606;
                                                {
                                                zf::Acc acc4610(st);
                                                for (zf::Arcs it4607(st, t4603); it4607.next();) {
                                                rt.tick();
                                                const zf::Label h4608 = it4607.label;
                                                const zf::S t4609 = it4607.target;
                                                const zf::Path hp4673 = zf::Path::one(h4608);
                                                const zf::Path p4674 = zf::Path::cat(p4672, hp4673);
                                                zf::S s4612;
                                                {
                                                zf::Acc acc4616(st);
                                                for (zf::Arcs it4613(st, t4609); it4613.next();) {
                                                rt.tick();
                                                const zf::Label h4614 = it4613.label;
                                                const zf::S t4615 = it4613.target;
                                                const zf::Path hp4675 = zf::Path::one(h4614);
                                                const zf::Path p4676 = zf::Path::cat(p4674, hp4675);
                                                const zf::Path p4677 = zf::Path::cat(K11, p4676);
                                                const zf::S s4678 = zf::mat(st, zf::uni(zf::base(s4669), zf::single(st, p4677)));
                                                zf::S s4618;
                                                {
                                                zf::Acc acc4622(st);
                                                for (zf::Arcs it4619(st, t4615); it4619.next();) {
                                                rt.tick();
                                                const zf::Label h4620 = it4619.label;
                                                const zf::S t4621 = it4619.target;
                                                const zf::Path hp4637 = zf::Path::one(h4620);
                                                zf::S s4624;
                                                {
                                                zf::Acc acc4628(st);
                                                for (zf::Arcs it4625(st, t4621); it4625.next();) {
                                                rt.tick();
                                                const zf::Label h4626 = it4625.label;
                                                const zf::S t4627 = it4625.target;
                                                const zf::Path hp4638 = zf::Path::one(h4626);
                                                const zf::Path p4639 = zf::Path::cat(hp4637, hp4638);
                                                zf::S s4630;
                                                {
                                                zf::Acc acc4634(st);
                                                for (zf::Arcs it4631(st, t4627); it4631.next();) {
                                                rt.tick();
                                                const zf::Label h4632 = it4631.label;
                                                const zf::S t4633 = it4631.target;
                                                const zf::Path hp4640 = zf::Path::one(h4632);
                                                const zf::Path p4641 = zf::Path::cat(p4639, hp4640);
                                                const zf::S s4756 = f4680(rt, t4633, p4641, s4678);
                                                const zf::S r4635 = s4756;
                                                acc4634.add(r4635);
                                                }
                                                s4630 = acc4634.done();
                                                }
                                                const zf::S r4629 = s4630;
                                                acc4628.add(r4629);
                                                }
                                                s4624 = acc4628.done();
                                                }
                                                const zf::S r4623 = s4624;
                                                acc4622.add(r4623);
                                                }
                                                s4618 = acc4622.done();
                                                }
                                                const zf::S r4617 = s4618;
                                                acc4616.add(r4617);
                                                }
                                                s4612 = acc4616.done();
                                                }
                                                const zf::S r4611 = s4612;
                                                acc4610.add(r4611);
                                                }
                                                s4606 = acc4610.done();
                                                }
                                                const zf::S r4605 = s4606;
                                                acc4604.add(r4605);
                                                }
                                                s4600 = acc4604.done();
                                                }
                                                const zf::S r4599 = s4600;
                                                acc4598.add(r4599);
                                                }
                                                s4594 = acc4598.done();
                                                }
                                                const zf::S r4593 = s4594;
                                                acc4592.add(r4593);
                                                }
                                                s4588 = acc4592.done();
                                              }
                                              const zf::S r4587 = s4588;
                                              acc4586.add(r4587);
                                            }
                                            s4582 = acc4586.done();
                                          }
                                          const zf::S r4581 = s4582;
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
  return s4522;
}
static zf::S f4360(zf::Rt& rt, zf::S q4329, const zf::Path& q4331, zf::S q4359) {
  zf::Store& st = rt.st;
  zf::S s4361;
  {
    zf::Acc acc4365(st);
    for (zf::Arcs it4362(st, q4329); it4362.next();) {
      rt.tick();
      const zf::Label h4363 = it4362.label;
      const zf::S t4364 = it4362.target;
      const zf::Path hp4476 = zf::Path::one(h4363);
      const zf::Path p4477 = zf::Path::cat(q4331, hp4476);
      zf::S s4367;
      {
        zf::Acc acc4371(st);
        for (zf::Arcs it4368(st, t4364); it4368.next();) {
          rt.tick();
          const zf::Label h4369 = it4368.label;
          const zf::S t4370 = it4368.target;
          const zf::Path hp4478 = zf::Path::one(h4369);
          const zf::Path p4479 = zf::Path::cat(p4477, hp4478);
          zf::S s4373;
          {
            zf::Acc acc4377(st);
            for (zf::Arcs it4374(st, t4370); it4374.next();) {
              rt.tick();
              const zf::Label h4375 = it4374.label;
              const zf::S t4376 = it4374.target;
              const zf::Path hp4480 = zf::Path::one(h4375);
              const zf::Path p4481 = zf::Path::cat(p4479, hp4480);
              const zf::Path p4482 = zf::Path::cat(K2, p4481);
              const zf::S s4483 = zf::mat(st, zf::uni(zf::base(q4359), zf::single(st, p4482)));
              zf::S s4379;
              {
                zf::Acc acc4383(st);
                for (zf::Arcs it4380(st, t4376); it4380.next();) {
                  rt.tick();
                  const zf::Label h4381 = it4380.label;
                  const zf::S t4382 = it4380.target;
                  const zf::Path hp4484 = zf::Path::one(h4381);
                  zf::S s4385;
                  {
                    zf::Acc acc4389(st);
                    for (zf::Arcs it4386(st, t4382); it4386.next();) {
                      rt.tick();
                      const zf::Label h4387 = it4386.label;
                      const zf::S t4388 = it4386.target;
                      const zf::Path hp4485 = zf::Path::one(h4387);
                      const zf::Path p4486 = zf::Path::cat(hp4484, hp4485);
                      zf::S s4391;
                      {
                        zf::Acc acc4395(st);
                        for (zf::Arcs it4392(st, t4388); it4392.next();) {
                          rt.tick();
                          const zf::Label h4393 = it4392.label;
                          const zf::S t4394 = it4392.target;
                          const zf::Path hp4487 = zf::Path::one(h4393);
                          const zf::Path p4488 = zf::Path::cat(p4486, hp4487);
                          zf::S s4397;
                          {
                            zf::Acc acc4401(st);
                            for (zf::Arcs it4398(st, t4394); it4398.next();) {
                              rt.tick();
                              const zf::Label h4399 = it4398.label;
                              const zf::S t4400 = it4398.target;
                              const zf::Path hp4489 = zf::Path::one(h4399);
                              const zf::Path p4490 = zf::Path::cat(p4488, hp4489);
                              const zf::Path p4491 = zf::Path::cat(K3, p4490);
                              const zf::S s4492 = zf::mat(st, zf::uni(zf::base(s4483), zf::single(st, p4491)));
                              zf::S s4403;
                              {
                                zf::Acc acc4407(st);
                                for (zf::Arcs it4404(st, t4400); it4404.next();) {
                                  rt.tick();
                                  const zf::Label h4405 = it4404.label;
                                  const zf::S t4406 = it4404.target;
                                  const zf::Path hp4493 = zf::Path::one(h4405);
                                  zf::S s4409;
                                  {
                                    zf::Acc acc4413(st);
                                    for (zf::Arcs it4410(st, t4406); it4410.next();) {
                                      rt.tick();
                                      const zf::Label h4411 = it4410.label;
                                      const zf::S t4412 = it4410.target;
                                      const zf::Path hp4494 = zf::Path::one(h4411);
                                      const zf::Path p4495 = zf::Path::cat(hp4493, hp4494);
                                      zf::S s4415;
                                      {
                                        zf::Acc acc4419(st);
                                        for (zf::Arcs it4416(st, t4412); it4416.next();) {
                                          rt.tick();
                                          const zf::Label h4417 = it4416.label;
                                          const zf::S t4418 = it4416.target;
                                          const zf::Path hp4496 = zf::Path::one(h4417);
                                          const zf::Path p4497 = zf::Path::cat(p4495, hp4496);
                                          zf::S s4421;
                                          {
                                            zf::Acc acc4425(st);
                                            for (zf::Arcs it4422(st, t4418); it4422.next();) {
                                              rt.tick();
                                              const zf::Label h4423 = it4422.label;
                                              const zf::S t4424 = it4422.target;
                                              const zf::Path hp4498 = zf::Path::one(h4423);
                                              const zf::Path p4499 = zf::Path::cat(p4497, hp4498);
                                              const zf::Path p4500 = zf::Path::cat(K4, p4499);
                                              const zf::S s4501 = zf::mat(st, zf::uni(zf::base(s4492), zf::single(st, p4500)));
                                              zf::S s4427;
                                              {
                                                zf::Acc acc4431(st);
                                                for (zf::Arcs it4428(st, t4424); it4428.next();) {
                                                rt.tick();
                                                const zf::Label h4429 = it4428.label;
                                                const zf::S t4430 = it4428.target;
                                                const zf::Path hp4502 = zf::Path::one(h4429);
                                                zf::S s4433;
                                                {
                                                zf::Acc acc4437(st);
                                                for (zf::Arcs it4434(st, t4430); it4434.next();) {
                                                rt.tick();
                                                const zf::Label h4435 = it4434.label;
                                                const zf::S t4436 = it4434.target;
                                                const zf::Path hp4503 = zf::Path::one(h4435);
                                                const zf::Path p4504 = zf::Path::cat(hp4502, hp4503);
                                                zf::S s4439;
                                                {
                                                zf::Acc acc4443(st);
                                                for (zf::Arcs it4440(st, t4436); it4440.next();) {
                                                rt.tick();
                                                const zf::Label h4441 = it4440.label;
                                                const zf::S t4442 = it4440.target;
                                                const zf::Path hp4505 = zf::Path::one(h4441);
                                                const zf::Path p4506 = zf::Path::cat(p4504, hp4505);
                                                zf::S s4445;
                                                {
                                                zf::Acc acc4449(st);
                                                for (zf::Arcs it4446(st, t4442); it4446.next();) {
                                                rt.tick();
                                                const zf::Label h4447 = it4446.label;
                                                const zf::S t4448 = it4446.target;
                                                const zf::Path hp4507 = zf::Path::one(h4447);
                                                const zf::Path p4508 = zf::Path::cat(p4506, hp4507);
                                                const zf::Path p4509 = zf::Path::cat(K5, p4508);
                                                const zf::S s4510 = zf::mat(st, zf::uni(zf::base(s4501), zf::single(st, p4509)));
                                                zf::S s4451;
                                                {
                                                zf::Acc acc4455(st);
                                                for (zf::Arcs it4452(st, t4448); it4452.next();) {
                                                rt.tick();
                                                const zf::Label h4453 = it4452.label;
                                                const zf::S t4454 = it4452.target;
                                                const zf::Path hp4511 = zf::Path::one(h4453);
                                                zf::S s4457;
                                                {
                                                zf::Acc acc4461(st);
                                                for (zf::Arcs it4458(st, t4454); it4458.next();) {
                                                rt.tick();
                                                const zf::Label h4459 = it4458.label;
                                                const zf::S t4460 = it4458.target;
                                                const zf::Path hp4512 = zf::Path::one(h4459);
                                                const zf::Path p4513 = zf::Path::cat(hp4511, hp4512);
                                                zf::S s4463;
                                                {
                                                zf::Acc acc4467(st);
                                                for (zf::Arcs it4464(st, t4460); it4464.next();) {
                                                rt.tick();
                                                const zf::Label h4465 = it4464.label;
                                                const zf::S t4466 = it4464.target;
                                                const zf::Path hp4514 = zf::Path::one(h4465);
                                                const zf::Path p4515 = zf::Path::cat(p4513, hp4514);
                                                zf::S s4469;
                                                {
                                                zf::Acc acc4473(st);
                                                for (zf::Arcs it4470(st, t4466); it4470.next();) {
                                                rt.tick();
                                                const zf::Label h4471 = it4470.label;
                                                const zf::S t4472 = it4470.target;
                                                const zf::Path hp4516 = zf::Path::one(h4471);
                                                const zf::Path p4517 = zf::Path::cat(p4515, hp4516);
                                                const zf::Path p4518 = zf::Path::cat(K7, p4517);
                                                const zf::S s4519 = zf::mat(st, zf::uni(zf::base(s4510), zf::single(st, p4518)));
                                                const zf::S s4757 = f4521(rt, t4472, s4519);
                                                const zf::S r4474 = s4757;
                                                acc4473.add(r4474);
                                                }
                                                s4469 = acc4473.done();
                                                }
                                                const zf::S r4468 = s4469;
                                                acc4467.add(r4468);
                                                }
                                                s4463 = acc4467.done();
                                                }
                                                const zf::S r4462 = s4463;
                                                acc4461.add(r4462);
                                                }
                                                s4457 = acc4461.done();
                                                }
                                                const zf::S r4456 = s4457;
                                                acc4455.add(r4456);
                                                }
                                                s4451 = acc4455.done();
                                                }
                                                const zf::S r4450 = s4451;
                                                acc4449.add(r4450);
                                                }
                                                s4445 = acc4449.done();
                                                }
                                                const zf::S r4444 = s4445;
                                                acc4443.add(r4444);
                                                }
                                                s4439 = acc4443.done();
                                                }
                                                const zf::S r4438 = s4439;
                                                acc4437.add(r4438);
                                                }
                                                s4433 = acc4437.done();
                                                }
                                                const zf::S r4432 = s4433;
                                                acc4431.add(r4432);
                                                }
                                                s4427 = acc4431.done();
                                              }
                                              const zf::S r4426 = s4427;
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
  return s4361;
}
static zf::S f5188(zf::Rt& rt, zf::S q5144, const zf::Path& q5150, zf::S q5187) {
  zf::Store& st = rt.st;
  zf::S s5189;
  {
    zf::Acc acc5193(st);
    for (zf::Arcs it5190(st, q5144); it5190.next();) {
      rt.tick();
      const zf::Label h5191 = it5190.label;
      const zf::S t5192 = it5190.target;
      const zf::Path hp5252 = zf::Path::one(h5191);
      const zf::Path p5253 = zf::Path::cat(q5150, hp5252);
      const zf::Path p5254 = zf::Path::cat(K12, p5253);
      const zf::S s5255 = zf::mat(st, zf::uni(zf::base(q5187), zf::single(st, p5254)));
      zf::S s5195;
      {
        zf::Acc acc5199(st);
        for (zf::Arcs it5196(st, t5192); it5196.next();) {
          rt.tick();
          const zf::Label h5197 = it5196.label;
          const zf::S t5198 = it5196.target;
          const zf::Path hp5256 = zf::Path::one(h5197);
          zf::S s5201;
          {
            zf::Acc acc5205(st);
            for (zf::Arcs it5202(st, t5198); it5202.next();) {
              rt.tick();
              const zf::Label h5203 = it5202.label;
              const zf::S t5204 = it5202.target;
              const zf::Path hp5257 = zf::Path::one(h5203);
              const zf::Path p5258 = zf::Path::cat(hp5256, hp5257);
              zf::S s5207;
              {
                zf::Acc acc5211(st);
                for (zf::Arcs it5208(st, t5204); it5208.next();) {
                  rt.tick();
                  const zf::Label h5209 = it5208.label;
                  const zf::S t5210 = it5208.target;
                  const zf::Path hp5259 = zf::Path::one(h5209);
                  const zf::Path p5260 = zf::Path::cat(p5258, hp5259);
                  zf::S s5213;
                  {
                    zf::Acc acc5217(st);
                    for (zf::Arcs it5214(st, t5210); it5214.next();) {
                      rt.tick();
                      const zf::Label h5215 = it5214.label;
                      const zf::S t5216 = it5214.target;
                      zf::S s5219;
                      {
                        zf::Acc acc5223(st);
                        for (zf::Arcs it5220(st, t5216); it5220.next();) {
                          rt.tick();
                          const zf::Label h5221 = it5220.label;
                          const zf::S t5222 = it5220.target;
                          const zf::Path hp5243 = zf::Path::one(h5221);
                          zf::S s5225;
                          {
                            zf::Acc acc5229(st);
                            for (zf::Arcs it5226(st, t5222); it5226.next();) {
                              rt.tick();
                              const zf::Label h5227 = it5226.label;
                              const zf::S t5228 = it5226.target;
                              const zf::Path hp5244 = zf::Path::one(h5227);
                              const zf::Path p5245 = zf::Path::cat(hp5243, hp5244);
                              zf::S s5231;
                              {
                                zf::Acc acc5235(st);
                                for (zf::Arcs it5232(st, t5228); it5232.next();) {
                                  rt.tick();
                                  const zf::Label h5233 = it5232.label;
                                  const zf::S t5234 = it5232.target;
                                  const zf::Path hp5246 = zf::Path::one(h5233);
                                  const zf::Path p5247 = zf::Path::cat(p5245, hp5246);
                                  zf::S s5237;
                                  {
                                    zf::Acc acc5241(st);
                                    for (zf::Arcs it5238(st, t5234); it5238.next();) {
                                      rt.tick();
                                      const zf::Label h5239 = it5238.label;
                                      const zf::S t5240 = it5238.target;
                                      const zf::Path hp5248 = zf::Path::one(h5239);
                                      const zf::Path p5249 = zf::Path::cat(p5247, hp5248);
                                      const zf::Path p5250 = zf::Path::cat(K13, p5249);
                                      const zf::S r5242 = zf::mat(st, zf::single(st, p5250));
                                      acc5241.add(r5242);
                                    }
                                    s5237 = acc5241.done();
                                  }
                                  const zf::S r5236 = s5237;
                                  acc5235.add(r5236);
                                }
                                s5231 = acc5235.done();
                              }
                              const zf::S r5230 = s5231;
                              acc5229.add(r5230);
                            }
                            s5225 = acc5229.done();
                          }
                          const zf::S r5224 = s5225;
                          acc5223.add(r5224);
                        }
                        s5219 = acc5223.done();
                      }
                      const zf::Path hp5261 = zf::Path::one(h5215);
                      zf::S s5251 = zf::kEmpty;
                      if (zf::has_groups(st, t5216)) {
                        const zf::Path p5262 = zf::Path::cat(p5260, hp5261);
                        const zf::Path p5263 = zf::Path::cat(K14, p5262);
                        s5251 = zf::mat(st, zf::uni(zf::base(s5255), zf::single(st, p5263)));
                      }
                      const zf::S r5218 = zf::mat(st, zf::uni(zf::base(s5219), zf::base(s5251)));
                      acc5217.add(r5218);
                    }
                    s5213 = acc5217.done();
                  }
                  const zf::S r5212 = s5213;
                  acc5211.add(r5212);
                }
                s5207 = acc5211.done();
              }
              const zf::S r5206 = s5207;
              acc5205.add(r5206);
            }
            s5201 = acc5205.done();
          }
          const zf::S r5200 = s5201;
          acc5199.add(r5200);
        }
        s5195 = acc5199.done();
      }
      const zf::S r5194 = s5195;
      acc5193.add(r5194);
    }
    s5189 = acc5193.done();
  }
  return s5189;
}
static zf::S f5029(zf::Rt& rt, zf::S q4983, zf::S q5028) {
  zf::Store& st = rt.st;
  zf::S s5030;
  {
    zf::Acc acc5034(st);
    for (zf::Arcs it5031(st, q4983); it5031.next();) {
      rt.tick();
      const zf::Label h5032 = it5031.label;
      const zf::S t5033 = it5031.target;
      const zf::Path hp5151 = zf::Path::one(h5032);
      zf::S s5036;
      {
        zf::Acc acc5040(st);
        for (zf::Arcs it5037(st, t5033); it5037.next();) {
          rt.tick();
          const zf::Label h5038 = it5037.label;
          const zf::S t5039 = it5037.target;
          const zf::Path hp5152 = zf::Path::one(h5038);
          const zf::Path p5153 = zf::Path::cat(hp5151, hp5152);
          zf::S s5042;
          {
            zf::Acc acc5046(st);
            for (zf::Arcs it5043(st, t5039); it5043.next();) {
              rt.tick();
              const zf::Label h5044 = it5043.label;
              const zf::S t5045 = it5043.target;
              const zf::Path hp5154 = zf::Path::one(h5044);
              const zf::Path p5155 = zf::Path::cat(p5153, hp5154);
              zf::S s5048;
              {
                zf::Acc acc5052(st);
                for (zf::Arcs it5049(st, t5045); it5049.next();) {
                  rt.tick();
                  const zf::Label h5050 = it5049.label;
                  const zf::S t5051 = it5049.target;
                  const zf::Path hp5156 = zf::Path::one(h5050);
                  const zf::Path p5157 = zf::Path::cat(p5155, hp5156);
                  const zf::Path p5158 = zf::Path::cat(K8, p5157);
                  const zf::S s5159 = zf::mat(st, zf::uni(zf::base(q5028), zf::single(st, p5158)));
                  zf::S s5054;
                  {
                    zf::Acc acc5058(st);
                    for (zf::Arcs it5055(st, t5051); it5055.next();) {
                      rt.tick();
                      const zf::Label h5056 = it5055.label;
                      const zf::S t5057 = it5055.target;
                      const zf::Path hp5160 = zf::Path::one(h5056);
                      zf::S s5060;
                      {
                        zf::Acc acc5064(st);
                        for (zf::Arcs it5061(st, t5057); it5061.next();) {
                          rt.tick();
                          const zf::Label h5062 = it5061.label;
                          const zf::S t5063 = it5061.target;
                          const zf::Path hp5161 = zf::Path::one(h5062);
                          const zf::Path p5162 = zf::Path::cat(hp5160, hp5161);
                          zf::S s5066;
                          {
                            zf::Acc acc5070(st);
                            for (zf::Arcs it5067(st, t5063); it5067.next();) {
                              rt.tick();
                              const zf::Label h5068 = it5067.label;
                              const zf::S t5069 = it5067.target;
                              const zf::Path hp5163 = zf::Path::one(h5068);
                              const zf::Path p5164 = zf::Path::cat(p5162, hp5163);
                              zf::S s5072;
                              {
                                zf::Acc acc5076(st);
                                for (zf::Arcs it5073(st, t5069); it5073.next();) {
                                  rt.tick();
                                  const zf::Label h5074 = it5073.label;
                                  const zf::S t5075 = it5073.target;
                                  const zf::Path hp5165 = zf::Path::one(h5074);
                                  const zf::Path p5166 = zf::Path::cat(p5164, hp5165);
                                  const zf::Path p5167 = zf::Path::cat(K9, p5166);
                                  const zf::S s5168 = zf::mat(st, zf::uni(zf::base(s5159), zf::single(st, p5167)));
                                  zf::S s5078;
                                  {
                                    zf::Acc acc5082(st);
                                    for (zf::Arcs it5079(st, t5075); it5079.next();) {
                                      rt.tick();
                                      const zf::Label h5080 = it5079.label;
                                      const zf::S t5081 = it5079.target;
                                      const zf::Path hp5169 = zf::Path::one(h5080);
                                      zf::S s5084;
                                      {
                                        zf::Acc acc5088(st);
                                        for (zf::Arcs it5085(st, t5081); it5085.next();) {
                                          rt.tick();
                                          const zf::Label h5086 = it5085.label;
                                          const zf::S t5087 = it5085.target;
                                          const zf::Path hp5170 = zf::Path::one(h5086);
                                          const zf::Path p5171 = zf::Path::cat(hp5169, hp5170);
                                          zf::S s5090;
                                          {
                                            zf::Acc acc5094(st);
                                            for (zf::Arcs it5091(st, t5087); it5091.next();) {
                                              rt.tick();
                                              const zf::Label h5092 = it5091.label;
                                              const zf::S t5093 = it5091.target;
                                              const zf::Path hp5172 = zf::Path::one(h5092);
                                              const zf::Path p5173 = zf::Path::cat(p5171, hp5172);
                                              zf::S s5096;
                                              {
                                                zf::Acc acc5100(st);
                                                for (zf::Arcs it5097(st, t5093); it5097.next();) {
                                                rt.tick();
                                                const zf::Label h5098 = it5097.label;
                                                const zf::S t5099 = it5097.target;
                                                const zf::Path hp5174 = zf::Path::one(h5098);
                                                const zf::Path p5175 = zf::Path::cat(p5173, hp5174);
                                                const zf::Path p5176 = zf::Path::cat(K10, p5175);
                                                const zf::S s5177 = zf::mat(st, zf::uni(zf::base(s5168), zf::single(st, p5176)));
                                                zf::S s5102;
                                                {
                                                zf::Acc acc5106(st);
                                                for (zf::Arcs it5103(st, t5099); it5103.next();) {
                                                rt.tick();
                                                const zf::Label h5104 = it5103.label;
                                                const zf::S t5105 = it5103.target;
                                                const zf::Path hp5178 = zf::Path::one(h5104);
                                                zf::S s5108;
                                                {
                                                zf::Acc acc5112(st);
                                                for (zf::Arcs it5109(st, t5105); it5109.next();) {
                                                rt.tick();
                                                const zf::Label h5110 = it5109.label;
                                                const zf::S t5111 = it5109.target;
                                                const zf::Path hp5179 = zf::Path::one(h5110);
                                                const zf::Path p5180 = zf::Path::cat(hp5178, hp5179);
                                                zf::S s5114;
                                                {
                                                zf::Acc acc5118(st);
                                                for (zf::Arcs it5115(st, t5111); it5115.next();) {
                                                rt.tick();
                                                const zf::Label h5116 = it5115.label;
                                                const zf::S t5117 = it5115.target;
                                                const zf::Path hp5181 = zf::Path::one(h5116);
                                                const zf::Path p5182 = zf::Path::cat(p5180, hp5181);
                                                zf::S s5120;
                                                {
                                                zf::Acc acc5124(st);
                                                for (zf::Arcs it5121(st, t5117); it5121.next();) {
                                                rt.tick();
                                                const zf::Label h5122 = it5121.label;
                                                const zf::S t5123 = it5121.target;
                                                const zf::Path hp5183 = zf::Path::one(h5122);
                                                const zf::Path p5184 = zf::Path::cat(p5182, hp5183);
                                                const zf::Path p5185 = zf::Path::cat(K11, p5184);
                                                const zf::S s5186 = zf::mat(st, zf::uni(zf::base(s5177), zf::single(st, p5185)));
                                                zf::S s5126;
                                                {
                                                zf::Acc acc5130(st);
                                                for (zf::Arcs it5127(st, t5123); it5127.next();) {
                                                rt.tick();
                                                const zf::Label h5128 = it5127.label;
                                                const zf::S t5129 = it5127.target;
                                                const zf::Path hp5145 = zf::Path::one(h5128);
                                                zf::S s5132;
                                                {
                                                zf::Acc acc5136(st);
                                                for (zf::Arcs it5133(st, t5129); it5133.next();) {
                                                rt.tick();
                                                const zf::Label h5134 = it5133.label;
                                                const zf::S t5135 = it5133.target;
                                                const zf::Path hp5146 = zf::Path::one(h5134);
                                                const zf::Path p5147 = zf::Path::cat(hp5145, hp5146);
                                                zf::S s5138;
                                                {
                                                zf::Acc acc5142(st);
                                                for (zf::Arcs it5139(st, t5135); it5139.next();) {
                                                rt.tick();
                                                const zf::Label h5140 = it5139.label;
                                                const zf::S t5141 = it5139.target;
                                                const zf::Path hp5148 = zf::Path::one(h5140);
                                                const zf::Path p5149 = zf::Path::cat(p5147, hp5148);
                                                const zf::S s5264 = f5188(rt, t5141, p5149, s5186);
                                                const zf::S r5143 = s5264;
                                                acc5142.add(r5143);
                                                }
                                                s5138 = acc5142.done();
                                                }
                                                const zf::S r5137 = s5138;
                                                acc5136.add(r5137);
                                                }
                                                s5132 = acc5136.done();
                                                }
                                                const zf::S r5131 = s5132;
                                                acc5130.add(r5131);
                                                }
                                                s5126 = acc5130.done();
                                                }
                                                const zf::S r5125 = s5126;
                                                acc5124.add(r5125);
                                                }
                                                s5120 = acc5124.done();
                                                }
                                                const zf::S r5119 = s5120;
                                                acc5118.add(r5119);
                                                }
                                                s5114 = acc5118.done();
                                                }
                                                const zf::S r5113 = s5114;
                                                acc5112.add(r5113);
                                                }
                                                s5108 = acc5112.done();
                                                }
                                                const zf::S r5107 = s5108;
                                                acc5106.add(r5107);
                                                }
                                                s5102 = acc5106.done();
                                                }
                                                const zf::S r5101 = s5102;
                                                acc5100.add(r5101);
                                                }
                                                s5096 = acc5100.done();
                                              }
                                              const zf::S r5095 = s5096;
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
                            s5066 = acc5070.done();
                          }
                          const zf::S r5065 = s5066;
                          acc5064.add(r5065);
                        }
                        s5060 = acc5064.done();
                      }
                      const zf::S r5059 = s5060;
                      acc5058.add(r5059);
                    }
                    s5054 = acc5058.done();
                  }
                  const zf::S r5053 = s5054;
                  acc5052.add(r5053);
                }
                s5048 = acc5052.done();
              }
              const zf::S r5047 = s5048;
              acc5046.add(r5047);
            }
            s5042 = acc5046.done();
          }
          const zf::S r5041 = s5042;
          acc5040.add(r5041);
        }
        s5036 = acc5040.done();
      }
      const zf::S r5035 = s5036;
      acc5034.add(r5035);
    }
    s5030 = acc5034.done();
  }
  return s5030;
}
static zf::S f4868(zf::Rt& rt, zf::S q4837, const zf::Path& q4839, zf::S q4867) {
  zf::Store& st = rt.st;
  zf::S s4869;
  {
    zf::Acc acc4873(st);
    for (zf::Arcs it4870(st, q4837); it4870.next();) {
      rt.tick();
      const zf::Label h4871 = it4870.label;
      const zf::S t4872 = it4870.target;
      const zf::Path hp4984 = zf::Path::one(h4871);
      const zf::Path p4985 = zf::Path::cat(q4839, hp4984);
      zf::S s4875;
      {
        zf::Acc acc4879(st);
        for (zf::Arcs it4876(st, t4872); it4876.next();) {
          rt.tick();
          const zf::Label h4877 = it4876.label;
          const zf::S t4878 = it4876.target;
          const zf::Path hp4986 = zf::Path::one(h4877);
          const zf::Path p4987 = zf::Path::cat(p4985, hp4986);
          zf::S s4881;
          {
            zf::Acc acc4885(st);
            for (zf::Arcs it4882(st, t4878); it4882.next();) {
              rt.tick();
              const zf::Label h4883 = it4882.label;
              const zf::S t4884 = it4882.target;
              const zf::Path hp4988 = zf::Path::one(h4883);
              const zf::Path p4989 = zf::Path::cat(p4987, hp4988);
              const zf::Path p4990 = zf::Path::cat(K2, p4989);
              const zf::S s4991 = zf::mat(st, zf::uni(zf::base(q4867), zf::single(st, p4990)));
              zf::S s4887;
              {
                zf::Acc acc4891(st);
                for (zf::Arcs it4888(st, t4884); it4888.next();) {
                  rt.tick();
                  const zf::Label h4889 = it4888.label;
                  const zf::S t4890 = it4888.target;
                  const zf::Path hp4992 = zf::Path::one(h4889);
                  zf::S s4893;
                  {
                    zf::Acc acc4897(st);
                    for (zf::Arcs it4894(st, t4890); it4894.next();) {
                      rt.tick();
                      const zf::Label h4895 = it4894.label;
                      const zf::S t4896 = it4894.target;
                      const zf::Path hp4993 = zf::Path::one(h4895);
                      const zf::Path p4994 = zf::Path::cat(hp4992, hp4993);
                      zf::S s4899;
                      {
                        zf::Acc acc4903(st);
                        for (zf::Arcs it4900(st, t4896); it4900.next();) {
                          rt.tick();
                          const zf::Label h4901 = it4900.label;
                          const zf::S t4902 = it4900.target;
                          const zf::Path hp4995 = zf::Path::one(h4901);
                          const zf::Path p4996 = zf::Path::cat(p4994, hp4995);
                          zf::S s4905;
                          {
                            zf::Acc acc4909(st);
                            for (zf::Arcs it4906(st, t4902); it4906.next();) {
                              rt.tick();
                              const zf::Label h4907 = it4906.label;
                              const zf::S t4908 = it4906.target;
                              const zf::Path hp4997 = zf::Path::one(h4907);
                              const zf::Path p4998 = zf::Path::cat(p4996, hp4997);
                              const zf::Path p4999 = zf::Path::cat(K3, p4998);
                              const zf::S s5000 = zf::mat(st, zf::uni(zf::base(s4991), zf::single(st, p4999)));
                              zf::S s4911;
                              {
                                zf::Acc acc4915(st);
                                for (zf::Arcs it4912(st, t4908); it4912.next();) {
                                  rt.tick();
                                  const zf::Label h4913 = it4912.label;
                                  const zf::S t4914 = it4912.target;
                                  const zf::Path hp5001 = zf::Path::one(h4913);
                                  zf::S s4917;
                                  {
                                    zf::Acc acc4921(st);
                                    for (zf::Arcs it4918(st, t4914); it4918.next();) {
                                      rt.tick();
                                      const zf::Label h4919 = it4918.label;
                                      const zf::S t4920 = it4918.target;
                                      const zf::Path hp5002 = zf::Path::one(h4919);
                                      const zf::Path p5003 = zf::Path::cat(hp5001, hp5002);
                                      zf::S s4923;
                                      {
                                        zf::Acc acc4927(st);
                                        for (zf::Arcs it4924(st, t4920); it4924.next();) {
                                          rt.tick();
                                          const zf::Label h4925 = it4924.label;
                                          const zf::S t4926 = it4924.target;
                                          const zf::Path hp5004 = zf::Path::one(h4925);
                                          const zf::Path p5005 = zf::Path::cat(p5003, hp5004);
                                          zf::S s4929;
                                          {
                                            zf::Acc acc4933(st);
                                            for (zf::Arcs it4930(st, t4926); it4930.next();) {
                                              rt.tick();
                                              const zf::Label h4931 = it4930.label;
                                              const zf::S t4932 = it4930.target;
                                              const zf::Path hp5006 = zf::Path::one(h4931);
                                              const zf::Path p5007 = zf::Path::cat(p5005, hp5006);
                                              const zf::Path p5008 = zf::Path::cat(K4, p5007);
                                              const zf::S s5009 = zf::mat(st, zf::uni(zf::base(s5000), zf::single(st, p5008)));
                                              zf::S s4935;
                                              {
                                                zf::Acc acc4939(st);
                                                for (zf::Arcs it4936(st, t4932); it4936.next();) {
                                                rt.tick();
                                                const zf::Label h4937 = it4936.label;
                                                const zf::S t4938 = it4936.target;
                                                const zf::Path hp5010 = zf::Path::one(h4937);
                                                zf::S s4941;
                                                {
                                                zf::Acc acc4945(st);
                                                for (zf::Arcs it4942(st, t4938); it4942.next();) {
                                                rt.tick();
                                                const zf::Label h4943 = it4942.label;
                                                const zf::S t4944 = it4942.target;
                                                const zf::Path hp5011 = zf::Path::one(h4943);
                                                const zf::Path p5012 = zf::Path::cat(hp5010, hp5011);
                                                zf::S s4947;
                                                {
                                                zf::Acc acc4951(st);
                                                for (zf::Arcs it4948(st, t4944); it4948.next();) {
                                                rt.tick();
                                                const zf::Label h4949 = it4948.label;
                                                const zf::S t4950 = it4948.target;
                                                const zf::Path hp5013 = zf::Path::one(h4949);
                                                const zf::Path p5014 = zf::Path::cat(p5012, hp5013);
                                                zf::S s4953;
                                                {
                                                zf::Acc acc4957(st);
                                                for (zf::Arcs it4954(st, t4950); it4954.next();) {
                                                rt.tick();
                                                const zf::Label h4955 = it4954.label;
                                                const zf::S t4956 = it4954.target;
                                                const zf::Path hp5015 = zf::Path::one(h4955);
                                                const zf::Path p5016 = zf::Path::cat(p5014, hp5015);
                                                const zf::Path p5017 = zf::Path::cat(K5, p5016);
                                                const zf::S s5018 = zf::mat(st, zf::uni(zf::base(s5009), zf::single(st, p5017)));
                                                zf::S s4959;
                                                {
                                                zf::Acc acc4963(st);
                                                for (zf::Arcs it4960(st, t4956); it4960.next();) {
                                                rt.tick();
                                                const zf::Label h4961 = it4960.label;
                                                const zf::S t4962 = it4960.target;
                                                const zf::Path hp5019 = zf::Path::one(h4961);
                                                zf::S s4965;
                                                {
                                                zf::Acc acc4969(st);
                                                for (zf::Arcs it4966(st, t4962); it4966.next();) {
                                                rt.tick();
                                                const zf::Label h4967 = it4966.label;
                                                const zf::S t4968 = it4966.target;
                                                const zf::Path hp5020 = zf::Path::one(h4967);
                                                const zf::Path p5021 = zf::Path::cat(hp5019, hp5020);
                                                zf::S s4971;
                                                {
                                                zf::Acc acc4975(st);
                                                for (zf::Arcs it4972(st, t4968); it4972.next();) {
                                                rt.tick();
                                                const zf::Label h4973 = it4972.label;
                                                const zf::S t4974 = it4972.target;
                                                const zf::Path hp5022 = zf::Path::one(h4973);
                                                const zf::Path p5023 = zf::Path::cat(p5021, hp5022);
                                                zf::S s4977;
                                                {
                                                zf::Acc acc4981(st);
                                                for (zf::Arcs it4978(st, t4974); it4978.next();) {
                                                rt.tick();
                                                const zf::Label h4979 = it4978.label;
                                                const zf::S t4980 = it4978.target;
                                                const zf::Path hp5024 = zf::Path::one(h4979);
                                                const zf::Path p5025 = zf::Path::cat(p5023, hp5024);
                                                const zf::Path p5026 = zf::Path::cat(K6, p5025);
                                                const zf::S s5027 = zf::mat(st, zf::uni(zf::base(s5018), zf::single(st, p5026)));
                                                const zf::S s5265 = f5029(rt, t4980, s5027);
                                                const zf::S r4982 = s5265;
                                                acc4981.add(r4982);
                                                }
                                                s4977 = acc4981.done();
                                                }
                                                const zf::S r4976 = s4977;
                                                acc4975.add(r4976);
                                                }
                                                s4971 = acc4975.done();
                                                }
                                                const zf::S r4970 = s4971;
                                                acc4969.add(r4970);
                                                }
                                                s4965 = acc4969.done();
                                                }
                                                const zf::S r4964 = s4965;
                                                acc4963.add(r4964);
                                                }
                                                s4959 = acc4963.done();
                                                }
                                                const zf::S r4958 = s4959;
                                                acc4957.add(r4958);
                                                }
                                                s4953 = acc4957.done();
                                                }
                                                const zf::S r4952 = s4953;
                                                acc4951.add(r4952);
                                                }
                                                s4947 = acc4951.done();
                                                }
                                                const zf::S r4946 = s4947;
                                                acc4945.add(r4946);
                                                }
                                                s4941 = acc4945.done();
                                                }
                                                const zf::S r4940 = s4941;
                                                acc4939.add(r4940);
                                                }
                                                s4935 = acc4939.done();
                                              }
                                              const zf::S r4934 = s4935;
                                              acc4933.add(r4934);
                                            }
                                            s4929 = acc4933.done();
                                          }
                                          const zf::S r4928 = s4929;
                                          acc4927.add(r4928);
                                        }
                                        s4923 = acc4927.done();
                                      }
                                      const zf::S r4922 = s4923;
                                      acc4921.add(r4922);
                                    }
                                    s4917 = acc4921.done();
                                  }
                                  const zf::S r4916 = s4917;
                                  acc4915.add(r4916);
                                }
                                s4911 = acc4915.done();
                              }
                              const zf::S r4910 = s4911;
                              acc4909.add(r4910);
                            }
                            s4905 = acc4909.done();
                          }
                          const zf::S r4904 = s4905;
                          acc4903.add(r4904);
                        }
                        s4899 = acc4903.done();
                      }
                      const zf::S r4898 = s4899;
                      acc4897.add(r4898);
                    }
                    s4893 = acc4897.done();
                  }
                  const zf::S r4892 = s4893;
                  acc4891.add(r4892);
                }
                s4887 = acc4891.done();
              }
              const zf::S r4886 = s4887;
              acc4885.add(r4886);
            }
            s4881 = acc4885.done();
          }
          const zf::S r4880 = s4881;
          acc4879.add(r4880);
        }
        s4875 = acc4879.done();
      }
      const zf::S r4874 = s4875;
      acc4873.add(r4874);
    }
    s4869 = acc4873.done();
  }
  return s4869;
}
static zf::S f5696(zf::Rt& rt, zf::S q5652, const zf::Path& q5658, zf::S q5695) {
  zf::Store& st = rt.st;
  zf::S s5697;
  {
    zf::Acc acc5701(st);
    for (zf::Arcs it5698(st, q5652); it5698.next();) {
      rt.tick();
      const zf::Label h5699 = it5698.label;
      const zf::S t5700 = it5698.target;
      const zf::Path hp5760 = zf::Path::one(h5699);
      const zf::Path p5761 = zf::Path::cat(q5658, hp5760);
      const zf::Path p5762 = zf::Path::cat(K12, p5761);
      const zf::S s5763 = zf::mat(st, zf::uni(zf::base(q5695), zf::single(st, p5762)));
      zf::S s5703;
      {
        zf::Acc acc5707(st);
        for (zf::Arcs it5704(st, t5700); it5704.next();) {
          rt.tick();
          const zf::Label h5705 = it5704.label;
          const zf::S t5706 = it5704.target;
          const zf::Path hp5764 = zf::Path::one(h5705);
          zf::S s5709;
          {
            zf::Acc acc5713(st);
            for (zf::Arcs it5710(st, t5706); it5710.next();) {
              rt.tick();
              const zf::Label h5711 = it5710.label;
              const zf::S t5712 = it5710.target;
              const zf::Path hp5765 = zf::Path::one(h5711);
              const zf::Path p5766 = zf::Path::cat(hp5764, hp5765);
              zf::S s5715;
              {
                zf::Acc acc5719(st);
                for (zf::Arcs it5716(st, t5712); it5716.next();) {
                  rt.tick();
                  const zf::Label h5717 = it5716.label;
                  const zf::S t5718 = it5716.target;
                  const zf::Path hp5767 = zf::Path::one(h5717);
                  const zf::Path p5768 = zf::Path::cat(p5766, hp5767);
                  zf::S s5721;
                  {
                    zf::Acc acc5725(st);
                    for (zf::Arcs it5722(st, t5718); it5722.next();) {
                      rt.tick();
                      const zf::Label h5723 = it5722.label;
                      const zf::S t5724 = it5722.target;
                      zf::S s5727;
                      {
                        zf::Acc acc5731(st);
                        for (zf::Arcs it5728(st, t5724); it5728.next();) {
                          rt.tick();
                          const zf::Label h5729 = it5728.label;
                          const zf::S t5730 = it5728.target;
                          const zf::Path hp5751 = zf::Path::one(h5729);
                          zf::S s5733;
                          {
                            zf::Acc acc5737(st);
                            for (zf::Arcs it5734(st, t5730); it5734.next();) {
                              rt.tick();
                              const zf::Label h5735 = it5734.label;
                              const zf::S t5736 = it5734.target;
                              const zf::Path hp5752 = zf::Path::one(h5735);
                              const zf::Path p5753 = zf::Path::cat(hp5751, hp5752);
                              zf::S s5739;
                              {
                                zf::Acc acc5743(st);
                                for (zf::Arcs it5740(st, t5736); it5740.next();) {
                                  rt.tick();
                                  const zf::Label h5741 = it5740.label;
                                  const zf::S t5742 = it5740.target;
                                  const zf::Path hp5754 = zf::Path::one(h5741);
                                  const zf::Path p5755 = zf::Path::cat(p5753, hp5754);
                                  zf::S s5745;
                                  {
                                    zf::Acc acc5749(st);
                                    for (zf::Arcs it5746(st, t5742); it5746.next();) {
                                      rt.tick();
                                      const zf::Label h5747 = it5746.label;
                                      const zf::S t5748 = it5746.target;
                                      const zf::Path hp5756 = zf::Path::one(h5747);
                                      const zf::Path p5757 = zf::Path::cat(p5755, hp5756);
                                      const zf::Path p5758 = zf::Path::cat(K13, p5757);
                                      const zf::S r5750 = zf::mat(st, zf::single(st, p5758));
                                      acc5749.add(r5750);
                                    }
                                    s5745 = acc5749.done();
                                  }
                                  const zf::S r5744 = s5745;
                                  acc5743.add(r5744);
                                }
                                s5739 = acc5743.done();
                              }
                              const zf::S r5738 = s5739;
                              acc5737.add(r5738);
                            }
                            s5733 = acc5737.done();
                          }
                          const zf::S r5732 = s5733;
                          acc5731.add(r5732);
                        }
                        s5727 = acc5731.done();
                      }
                      const zf::Path hp5769 = zf::Path::one(h5723);
                      zf::S s5759 = zf::kEmpty;
                      if (zf::has_groups(st, t5724)) {
                        const zf::Path p5770 = zf::Path::cat(p5768, hp5769);
                        const zf::Path p5771 = zf::Path::cat(K14, p5770);
                        s5759 = zf::mat(st, zf::uni(zf::base(s5763), zf::single(st, p5771)));
                      }
                      const zf::S r5726 = zf::mat(st, zf::uni(zf::base(s5727), zf::base(s5759)));
                      acc5725.add(r5726);
                    }
                    s5721 = acc5725.done();
                  }
                  const zf::S r5720 = s5721;
                  acc5719.add(r5720);
                }
                s5715 = acc5719.done();
              }
              const zf::S r5714 = s5715;
              acc5713.add(r5714);
            }
            s5709 = acc5713.done();
          }
          const zf::S r5708 = s5709;
          acc5707.add(r5708);
        }
        s5703 = acc5707.done();
      }
      const zf::S r5702 = s5703;
      acc5701.add(r5702);
    }
    s5697 = acc5701.done();
  }
  return s5697;
}
static zf::S f5537(zf::Rt& rt, zf::S q5491, zf::S q5536) {
  zf::Store& st = rt.st;
  zf::S s5538;
  {
    zf::Acc acc5542(st);
    for (zf::Arcs it5539(st, q5491); it5539.next();) {
      rt.tick();
      const zf::Label h5540 = it5539.label;
      const zf::S t5541 = it5539.target;
      const zf::Path hp5659 = zf::Path::one(h5540);
      zf::S s5544;
      {
        zf::Acc acc5548(st);
        for (zf::Arcs it5545(st, t5541); it5545.next();) {
          rt.tick();
          const zf::Label h5546 = it5545.label;
          const zf::S t5547 = it5545.target;
          const zf::Path hp5660 = zf::Path::one(h5546);
          const zf::Path p5661 = zf::Path::cat(hp5659, hp5660);
          zf::S s5550;
          {
            zf::Acc acc5554(st);
            for (zf::Arcs it5551(st, t5547); it5551.next();) {
              rt.tick();
              const zf::Label h5552 = it5551.label;
              const zf::S t5553 = it5551.target;
              const zf::Path hp5662 = zf::Path::one(h5552);
              const zf::Path p5663 = zf::Path::cat(p5661, hp5662);
              zf::S s5556;
              {
                zf::Acc acc5560(st);
                for (zf::Arcs it5557(st, t5553); it5557.next();) {
                  rt.tick();
                  const zf::Label h5558 = it5557.label;
                  const zf::S t5559 = it5557.target;
                  const zf::Path hp5664 = zf::Path::one(h5558);
                  const zf::Path p5665 = zf::Path::cat(p5663, hp5664);
                  const zf::Path p5666 = zf::Path::cat(K7, p5665);
                  const zf::S s5667 = zf::mat(st, zf::uni(zf::base(q5536), zf::single(st, p5666)));
                  zf::S s5562;
                  {
                    zf::Acc acc5566(st);
                    for (zf::Arcs it5563(st, t5559); it5563.next();) {
                      rt.tick();
                      const zf::Label h5564 = it5563.label;
                      const zf::S t5565 = it5563.target;
                      const zf::Path hp5668 = zf::Path::one(h5564);
                      zf::S s5568;
                      {
                        zf::Acc acc5572(st);
                        for (zf::Arcs it5569(st, t5565); it5569.next();) {
                          rt.tick();
                          const zf::Label h5570 = it5569.label;
                          const zf::S t5571 = it5569.target;
                          const zf::Path hp5669 = zf::Path::one(h5570);
                          const zf::Path p5670 = zf::Path::cat(hp5668, hp5669);
                          zf::S s5574;
                          {
                            zf::Acc acc5578(st);
                            for (zf::Arcs it5575(st, t5571); it5575.next();) {
                              rt.tick();
                              const zf::Label h5576 = it5575.label;
                              const zf::S t5577 = it5575.target;
                              const zf::Path hp5671 = zf::Path::one(h5576);
                              const zf::Path p5672 = zf::Path::cat(p5670, hp5671);
                              zf::S s5580;
                              {
                                zf::Acc acc5584(st);
                                for (zf::Arcs it5581(st, t5577); it5581.next();) {
                                  rt.tick();
                                  const zf::Label h5582 = it5581.label;
                                  const zf::S t5583 = it5581.target;
                                  const zf::Path hp5673 = zf::Path::one(h5582);
                                  const zf::Path p5674 = zf::Path::cat(p5672, hp5673);
                                  const zf::Path p5675 = zf::Path::cat(K9, p5674);
                                  const zf::S s5676 = zf::mat(st, zf::uni(zf::base(s5667), zf::single(st, p5675)));
                                  zf::S s5586;
                                  {
                                    zf::Acc acc5590(st);
                                    for (zf::Arcs it5587(st, t5583); it5587.next();) {
                                      rt.tick();
                                      const zf::Label h5588 = it5587.label;
                                      const zf::S t5589 = it5587.target;
                                      const zf::Path hp5677 = zf::Path::one(h5588);
                                      zf::S s5592;
                                      {
                                        zf::Acc acc5596(st);
                                        for (zf::Arcs it5593(st, t5589); it5593.next();) {
                                          rt.tick();
                                          const zf::Label h5594 = it5593.label;
                                          const zf::S t5595 = it5593.target;
                                          const zf::Path hp5678 = zf::Path::one(h5594);
                                          const zf::Path p5679 = zf::Path::cat(hp5677, hp5678);
                                          zf::S s5598;
                                          {
                                            zf::Acc acc5602(st);
                                            for (zf::Arcs it5599(st, t5595); it5599.next();) {
                                              rt.tick();
                                              const zf::Label h5600 = it5599.label;
                                              const zf::S t5601 = it5599.target;
                                              const zf::Path hp5680 = zf::Path::one(h5600);
                                              const zf::Path p5681 = zf::Path::cat(p5679, hp5680);
                                              zf::S s5604;
                                              {
                                                zf::Acc acc5608(st);
                                                for (zf::Arcs it5605(st, t5601); it5605.next();) {
                                                rt.tick();
                                                const zf::Label h5606 = it5605.label;
                                                const zf::S t5607 = it5605.target;
                                                const zf::Path hp5682 = zf::Path::one(h5606);
                                                const zf::Path p5683 = zf::Path::cat(p5681, hp5682);
                                                const zf::Path p5684 = zf::Path::cat(K10, p5683);
                                                const zf::S s5685 = zf::mat(st, zf::uni(zf::base(s5676), zf::single(st, p5684)));
                                                zf::S s5610;
                                                {
                                                zf::Acc acc5614(st);
                                                for (zf::Arcs it5611(st, t5607); it5611.next();) {
                                                rt.tick();
                                                const zf::Label h5612 = it5611.label;
                                                const zf::S t5613 = it5611.target;
                                                const zf::Path hp5686 = zf::Path::one(h5612);
                                                zf::S s5616;
                                                {
                                                zf::Acc acc5620(st);
                                                for (zf::Arcs it5617(st, t5613); it5617.next();) {
                                                rt.tick();
                                                const zf::Label h5618 = it5617.label;
                                                const zf::S t5619 = it5617.target;
                                                const zf::Path hp5687 = zf::Path::one(h5618);
                                                const zf::Path p5688 = zf::Path::cat(hp5686, hp5687);
                                                zf::S s5622;
                                                {
                                                zf::Acc acc5626(st);
                                                for (zf::Arcs it5623(st, t5619); it5623.next();) {
                                                rt.tick();
                                                const zf::Label h5624 = it5623.label;
                                                const zf::S t5625 = it5623.target;
                                                const zf::Path hp5689 = zf::Path::one(h5624);
                                                const zf::Path p5690 = zf::Path::cat(p5688, hp5689);
                                                zf::S s5628;
                                                {
                                                zf::Acc acc5632(st);
                                                for (zf::Arcs it5629(st, t5625); it5629.next();) {
                                                rt.tick();
                                                const zf::Label h5630 = it5629.label;
                                                const zf::S t5631 = it5629.target;
                                                const zf::Path hp5691 = zf::Path::one(h5630);
                                                const zf::Path p5692 = zf::Path::cat(p5690, hp5691);
                                                const zf::Path p5693 = zf::Path::cat(K11, p5692);
                                                const zf::S s5694 = zf::mat(st, zf::uni(zf::base(s5685), zf::single(st, p5693)));
                                                zf::S s5634;
                                                {
                                                zf::Acc acc5638(st);
                                                for (zf::Arcs it5635(st, t5631); it5635.next();) {
                                                rt.tick();
                                                const zf::Label h5636 = it5635.label;
                                                const zf::S t5637 = it5635.target;
                                                const zf::Path hp5653 = zf::Path::one(h5636);
                                                zf::S s5640;
                                                {
                                                zf::Acc acc5644(st);
                                                for (zf::Arcs it5641(st, t5637); it5641.next();) {
                                                rt.tick();
                                                const zf::Label h5642 = it5641.label;
                                                const zf::S t5643 = it5641.target;
                                                const zf::Path hp5654 = zf::Path::one(h5642);
                                                const zf::Path p5655 = zf::Path::cat(hp5653, hp5654);
                                                zf::S s5646;
                                                {
                                                zf::Acc acc5650(st);
                                                for (zf::Arcs it5647(st, t5643); it5647.next();) {
                                                rt.tick();
                                                const zf::Label h5648 = it5647.label;
                                                const zf::S t5649 = it5647.target;
                                                const zf::Path hp5656 = zf::Path::one(h5648);
                                                const zf::Path p5657 = zf::Path::cat(p5655, hp5656);
                                                const zf::S s5772 = f5696(rt, t5649, p5657, s5694);
                                                const zf::S r5651 = s5772;
                                                acc5650.add(r5651);
                                                }
                                                s5646 = acc5650.done();
                                                }
                                                const zf::S r5645 = s5646;
                                                acc5644.add(r5645);
                                                }
                                                s5640 = acc5644.done();
                                                }
                                                const zf::S r5639 = s5640;
                                                acc5638.add(r5639);
                                                }
                                                s5634 = acc5638.done();
                                                }
                                                const zf::S r5633 = s5634;
                                                acc5632.add(r5633);
                                                }
                                                s5628 = acc5632.done();
                                                }
                                                const zf::S r5627 = s5628;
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
                                            s5598 = acc5602.done();
                                          }
                                          const zf::S r5597 = s5598;
                                          acc5596.add(r5597);
                                        }
                                        s5592 = acc5596.done();
                                      }
                                      const zf::S r5591 = s5592;
                                      acc5590.add(r5591);
                                    }
                                    s5586 = acc5590.done();
                                  }
                                  const zf::S r5585 = s5586;
                                  acc5584.add(r5585);
                                }
                                s5580 = acc5584.done();
                              }
                              const zf::S r5579 = s5580;
                              acc5578.add(r5579);
                            }
                            s5574 = acc5578.done();
                          }
                          const zf::S r5573 = s5574;
                          acc5572.add(r5573);
                        }
                        s5568 = acc5572.done();
                      }
                      const zf::S r5567 = s5568;
                      acc5566.add(r5567);
                    }
                    s5562 = acc5566.done();
                  }
                  const zf::S r5561 = s5562;
                  acc5560.add(r5561);
                }
                s5556 = acc5560.done();
              }
              const zf::S r5555 = s5556;
              acc5554.add(r5555);
            }
            s5550 = acc5554.done();
          }
          const zf::S r5549 = s5550;
          acc5548.add(r5549);
        }
        s5544 = acc5548.done();
      }
      const zf::S r5543 = s5544;
      acc5542.add(r5543);
    }
    s5538 = acc5542.done();
  }
  return s5538;
}
static zf::S f5376(zf::Rt& rt, zf::S q5345, const zf::Path& q5347, zf::S q5375) {
  zf::Store& st = rt.st;
  zf::S s5377;
  {
    zf::Acc acc5381(st);
    for (zf::Arcs it5378(st, q5345); it5378.next();) {
      rt.tick();
      const zf::Label h5379 = it5378.label;
      const zf::S t5380 = it5378.target;
      const zf::Path hp5492 = zf::Path::one(h5379);
      const zf::Path p5493 = zf::Path::cat(q5347, hp5492);
      zf::S s5383;
      {
        zf::Acc acc5387(st);
        for (zf::Arcs it5384(st, t5380); it5384.next();) {
          rt.tick();
          const zf::Label h5385 = it5384.label;
          const zf::S t5386 = it5384.target;
          const zf::Path hp5494 = zf::Path::one(h5385);
          const zf::Path p5495 = zf::Path::cat(p5493, hp5494);
          zf::S s5389;
          {
            zf::Acc acc5393(st);
            for (zf::Arcs it5390(st, t5386); it5390.next();) {
              rt.tick();
              const zf::Label h5391 = it5390.label;
              const zf::S t5392 = it5390.target;
              const zf::Path hp5496 = zf::Path::one(h5391);
              const zf::Path p5497 = zf::Path::cat(p5495, hp5496);
              const zf::Path p5498 = zf::Path::cat(K2, p5497);
              const zf::S s5499 = zf::mat(st, zf::uni(zf::base(q5375), zf::single(st, p5498)));
              zf::S s5395;
              {
                zf::Acc acc5399(st);
                for (zf::Arcs it5396(st, t5392); it5396.next();) {
                  rt.tick();
                  const zf::Label h5397 = it5396.label;
                  const zf::S t5398 = it5396.target;
                  const zf::Path hp5500 = zf::Path::one(h5397);
                  zf::S s5401;
                  {
                    zf::Acc acc5405(st);
                    for (zf::Arcs it5402(st, t5398); it5402.next();) {
                      rt.tick();
                      const zf::Label h5403 = it5402.label;
                      const zf::S t5404 = it5402.target;
                      const zf::Path hp5501 = zf::Path::one(h5403);
                      const zf::Path p5502 = zf::Path::cat(hp5500, hp5501);
                      zf::S s5407;
                      {
                        zf::Acc acc5411(st);
                        for (zf::Arcs it5408(st, t5404); it5408.next();) {
                          rt.tick();
                          const zf::Label h5409 = it5408.label;
                          const zf::S t5410 = it5408.target;
                          const zf::Path hp5503 = zf::Path::one(h5409);
                          const zf::Path p5504 = zf::Path::cat(p5502, hp5503);
                          zf::S s5413;
                          {
                            zf::Acc acc5417(st);
                            for (zf::Arcs it5414(st, t5410); it5414.next();) {
                              rt.tick();
                              const zf::Label h5415 = it5414.label;
                              const zf::S t5416 = it5414.target;
                              const zf::Path hp5505 = zf::Path::one(h5415);
                              const zf::Path p5506 = zf::Path::cat(p5504, hp5505);
                              const zf::Path p5507 = zf::Path::cat(K3, p5506);
                              const zf::S s5508 = zf::mat(st, zf::uni(zf::base(s5499), zf::single(st, p5507)));
                              zf::S s5419;
                              {
                                zf::Acc acc5423(st);
                                for (zf::Arcs it5420(st, t5416); it5420.next();) {
                                  rt.tick();
                                  const zf::Label h5421 = it5420.label;
                                  const zf::S t5422 = it5420.target;
                                  const zf::Path hp5509 = zf::Path::one(h5421);
                                  zf::S s5425;
                                  {
                                    zf::Acc acc5429(st);
                                    for (zf::Arcs it5426(st, t5422); it5426.next();) {
                                      rt.tick();
                                      const zf::Label h5427 = it5426.label;
                                      const zf::S t5428 = it5426.target;
                                      const zf::Path hp5510 = zf::Path::one(h5427);
                                      const zf::Path p5511 = zf::Path::cat(hp5509, hp5510);
                                      zf::S s5431;
                                      {
                                        zf::Acc acc5435(st);
                                        for (zf::Arcs it5432(st, t5428); it5432.next();) {
                                          rt.tick();
                                          const zf::Label h5433 = it5432.label;
                                          const zf::S t5434 = it5432.target;
                                          const zf::Path hp5512 = zf::Path::one(h5433);
                                          const zf::Path p5513 = zf::Path::cat(p5511, hp5512);
                                          zf::S s5437;
                                          {
                                            zf::Acc acc5441(st);
                                            for (zf::Arcs it5438(st, t5434); it5438.next();) {
                                              rt.tick();
                                              const zf::Label h5439 = it5438.label;
                                              const zf::S t5440 = it5438.target;
                                              const zf::Path hp5514 = zf::Path::one(h5439);
                                              const zf::Path p5515 = zf::Path::cat(p5513, hp5514);
                                              const zf::Path p5516 = zf::Path::cat(K4, p5515);
                                              const zf::S s5517 = zf::mat(st, zf::uni(zf::base(s5508), zf::single(st, p5516)));
                                              zf::S s5443;
                                              {
                                                zf::Acc acc5447(st);
                                                for (zf::Arcs it5444(st, t5440); it5444.next();) {
                                                rt.tick();
                                                const zf::Label h5445 = it5444.label;
                                                const zf::S t5446 = it5444.target;
                                                const zf::Path hp5518 = zf::Path::one(h5445);
                                                zf::S s5449;
                                                {
                                                zf::Acc acc5453(st);
                                                for (zf::Arcs it5450(st, t5446); it5450.next();) {
                                                rt.tick();
                                                const zf::Label h5451 = it5450.label;
                                                const zf::S t5452 = it5450.target;
                                                const zf::Path hp5519 = zf::Path::one(h5451);
                                                const zf::Path p5520 = zf::Path::cat(hp5518, hp5519);
                                                zf::S s5455;
                                                {
                                                zf::Acc acc5459(st);
                                                for (zf::Arcs it5456(st, t5452); it5456.next();) {
                                                rt.tick();
                                                const zf::Label h5457 = it5456.label;
                                                const zf::S t5458 = it5456.target;
                                                const zf::Path hp5521 = zf::Path::one(h5457);
                                                const zf::Path p5522 = zf::Path::cat(p5520, hp5521);
                                                zf::S s5461;
                                                {
                                                zf::Acc acc5465(st);
                                                for (zf::Arcs it5462(st, t5458); it5462.next();) {
                                                rt.tick();
                                                const zf::Label h5463 = it5462.label;
                                                const zf::S t5464 = it5462.target;
                                                const zf::Path hp5523 = zf::Path::one(h5463);
                                                const zf::Path p5524 = zf::Path::cat(p5522, hp5523);
                                                const zf::Path p5525 = zf::Path::cat(K5, p5524);
                                                const zf::S s5526 = zf::mat(st, zf::uni(zf::base(s5517), zf::single(st, p5525)));
                                                zf::S s5467;
                                                {
                                                zf::Acc acc5471(st);
                                                for (zf::Arcs it5468(st, t5464); it5468.next();) {
                                                rt.tick();
                                                const zf::Label h5469 = it5468.label;
                                                const zf::S t5470 = it5468.target;
                                                const zf::Path hp5527 = zf::Path::one(h5469);
                                                zf::S s5473;
                                                {
                                                zf::Acc acc5477(st);
                                                for (zf::Arcs it5474(st, t5470); it5474.next();) {
                                                rt.tick();
                                                const zf::Label h5475 = it5474.label;
                                                const zf::S t5476 = it5474.target;
                                                const zf::Path hp5528 = zf::Path::one(h5475);
                                                const zf::Path p5529 = zf::Path::cat(hp5527, hp5528);
                                                zf::S s5479;
                                                {
                                                zf::Acc acc5483(st);
                                                for (zf::Arcs it5480(st, t5476); it5480.next();) {
                                                rt.tick();
                                                const zf::Label h5481 = it5480.label;
                                                const zf::S t5482 = it5480.target;
                                                const zf::Path hp5530 = zf::Path::one(h5481);
                                                const zf::Path p5531 = zf::Path::cat(p5529, hp5530);
                                                zf::S s5485;
                                                {
                                                zf::Acc acc5489(st);
                                                for (zf::Arcs it5486(st, t5482); it5486.next();) {
                                                rt.tick();
                                                const zf::Label h5487 = it5486.label;
                                                const zf::S t5488 = it5486.target;
                                                const zf::Path hp5532 = zf::Path::one(h5487);
                                                const zf::Path p5533 = zf::Path::cat(p5531, hp5532);
                                                const zf::Path p5534 = zf::Path::cat(K6, p5533);
                                                const zf::S s5535 = zf::mat(st, zf::uni(zf::base(s5526), zf::single(st, p5534)));
                                                const zf::S s5773 = f5537(rt, t5488, s5535);
                                                const zf::S r5490 = s5773;
                                                acc5489.add(r5490);
                                                }
                                                s5485 = acc5489.done();
                                                }
                                                const zf::S r5484 = s5485;
                                                acc5483.add(r5484);
                                                }
                                                s5479 = acc5483.done();
                                                }
                                                const zf::S r5478 = s5479;
                                                acc5477.add(r5478);
                                                }
                                                s5473 = acc5477.done();
                                                }
                                                const zf::S r5472 = s5473;
                                                acc5471.add(r5472);
                                                }
                                                s5467 = acc5471.done();
                                                }
                                                const zf::S r5466 = s5467;
                                                acc5465.add(r5466);
                                                }
                                                s5461 = acc5465.done();
                                                }
                                                const zf::S r5460 = s5461;
                                                acc5459.add(r5460);
                                                }
                                                s5455 = acc5459.done();
                                                }
                                                const zf::S r5454 = s5455;
                                                acc5453.add(r5454);
                                                }
                                                s5449 = acc5453.done();
                                                }
                                                const zf::S r5448 = s5449;
                                                acc5447.add(r5448);
                                                }
                                                s5443 = acc5447.done();
                                              }
                                              const zf::S r5442 = s5443;
                                              acc5441.add(r5442);
                                            }
                                            s5437 = acc5441.done();
                                          }
                                          const zf::S r5436 = s5437;
                                          acc5435.add(r5436);
                                        }
                                        s5431 = acc5435.done();
                                      }
                                      const zf::S r5430 = s5431;
                                      acc5429.add(r5430);
                                    }
                                    s5425 = acc5429.done();
                                  }
                                  const zf::S r5424 = s5425;
                                  acc5423.add(r5424);
                                }
                                s5419 = acc5423.done();
                              }
                              const zf::S r5418 = s5419;
                              acc5417.add(r5418);
                            }
                            s5413 = acc5417.done();
                          }
                          const zf::S r5412 = s5413;
                          acc5411.add(r5412);
                        }
                        s5407 = acc5411.done();
                      }
                      const zf::S r5406 = s5407;
                      acc5405.add(r5406);
                    }
                    s5401 = acc5405.done();
                  }
                  const zf::S r5400 = s5401;
                  acc5399.add(r5400);
                }
                s5395 = acc5399.done();
              }
              const zf::S r5394 = s5395;
              acc5393.add(r5394);
            }
            s5389 = acc5393.done();
          }
          const zf::S r5388 = s5389;
          acc5387.add(r5388);
        }
        s5383 = acc5387.done();
      }
      const zf::S r5382 = s5383;
      acc5381.add(r5382);
    }
    s5377 = acc5381.done();
  }
  return s5377;
}
static zf::S f6204(zf::Rt& rt, zf::S q6160, const zf::Path& q6166, zf::S q6203) {
  zf::Store& st = rt.st;
  zf::S s6205;
  {
    zf::Acc acc6209(st);
    for (zf::Arcs it6206(st, q6160); it6206.next();) {
      rt.tick();
      const zf::Label h6207 = it6206.label;
      const zf::S t6208 = it6206.target;
      const zf::Path hp6268 = zf::Path::one(h6207);
      const zf::Path p6269 = zf::Path::cat(q6166, hp6268);
      const zf::Path p6270 = zf::Path::cat(K12, p6269);
      const zf::S s6271 = zf::mat(st, zf::uni(zf::base(q6203), zf::single(st, p6270)));
      zf::S s6211;
      {
        zf::Acc acc6215(st);
        for (zf::Arcs it6212(st, t6208); it6212.next();) {
          rt.tick();
          const zf::Label h6213 = it6212.label;
          const zf::S t6214 = it6212.target;
          const zf::Path hp6272 = zf::Path::one(h6213);
          zf::S s6217;
          {
            zf::Acc acc6221(st);
            for (zf::Arcs it6218(st, t6214); it6218.next();) {
              rt.tick();
              const zf::Label h6219 = it6218.label;
              const zf::S t6220 = it6218.target;
              const zf::Path hp6273 = zf::Path::one(h6219);
              const zf::Path p6274 = zf::Path::cat(hp6272, hp6273);
              zf::S s6223;
              {
                zf::Acc acc6227(st);
                for (zf::Arcs it6224(st, t6220); it6224.next();) {
                  rt.tick();
                  const zf::Label h6225 = it6224.label;
                  const zf::S t6226 = it6224.target;
                  const zf::Path hp6275 = zf::Path::one(h6225);
                  const zf::Path p6276 = zf::Path::cat(p6274, hp6275);
                  zf::S s6229;
                  {
                    zf::Acc acc6233(st);
                    for (zf::Arcs it6230(st, t6226); it6230.next();) {
                      rt.tick();
                      const zf::Label h6231 = it6230.label;
                      const zf::S t6232 = it6230.target;
                      zf::S s6235;
                      {
                        zf::Acc acc6239(st);
                        for (zf::Arcs it6236(st, t6232); it6236.next();) {
                          rt.tick();
                          const zf::Label h6237 = it6236.label;
                          const zf::S t6238 = it6236.target;
                          const zf::Path hp6259 = zf::Path::one(h6237);
                          zf::S s6241;
                          {
                            zf::Acc acc6245(st);
                            for (zf::Arcs it6242(st, t6238); it6242.next();) {
                              rt.tick();
                              const zf::Label h6243 = it6242.label;
                              const zf::S t6244 = it6242.target;
                              const zf::Path hp6260 = zf::Path::one(h6243);
                              const zf::Path p6261 = zf::Path::cat(hp6259, hp6260);
                              zf::S s6247;
                              {
                                zf::Acc acc6251(st);
                                for (zf::Arcs it6248(st, t6244); it6248.next();) {
                                  rt.tick();
                                  const zf::Label h6249 = it6248.label;
                                  const zf::S t6250 = it6248.target;
                                  const zf::Path hp6262 = zf::Path::one(h6249);
                                  const zf::Path p6263 = zf::Path::cat(p6261, hp6262);
                                  zf::S s6253;
                                  {
                                    zf::Acc acc6257(st);
                                    for (zf::Arcs it6254(st, t6250); it6254.next();) {
                                      rt.tick();
                                      const zf::Label h6255 = it6254.label;
                                      const zf::S t6256 = it6254.target;
                                      const zf::Path hp6264 = zf::Path::one(h6255);
                                      const zf::Path p6265 = zf::Path::cat(p6263, hp6264);
                                      const zf::Path p6266 = zf::Path::cat(K13, p6265);
                                      const zf::S r6258 = zf::mat(st, zf::single(st, p6266));
                                      acc6257.add(r6258);
                                    }
                                    s6253 = acc6257.done();
                                  }
                                  const zf::S r6252 = s6253;
                                  acc6251.add(r6252);
                                }
                                s6247 = acc6251.done();
                              }
                              const zf::S r6246 = s6247;
                              acc6245.add(r6246);
                            }
                            s6241 = acc6245.done();
                          }
                          const zf::S r6240 = s6241;
                          acc6239.add(r6240);
                        }
                        s6235 = acc6239.done();
                      }
                      const zf::Path hp6277 = zf::Path::one(h6231);
                      zf::S s6267 = zf::kEmpty;
                      if (zf::has_groups(st, t6232)) {
                        const zf::Path p6278 = zf::Path::cat(p6276, hp6277);
                        const zf::Path p6279 = zf::Path::cat(K14, p6278);
                        s6267 = zf::mat(st, zf::uni(zf::base(s6271), zf::single(st, p6279)));
                      }
                      const zf::S r6234 = zf::mat(st, zf::uni(zf::base(s6235), zf::base(s6267)));
                      acc6233.add(r6234);
                    }
                    s6229 = acc6233.done();
                  }
                  const zf::S r6228 = s6229;
                  acc6227.add(r6228);
                }
                s6223 = acc6227.done();
              }
              const zf::S r6222 = s6223;
              acc6221.add(r6222);
            }
            s6217 = acc6221.done();
          }
          const zf::S r6216 = s6217;
          acc6215.add(r6216);
        }
        s6211 = acc6215.done();
      }
      const zf::S r6210 = s6211;
      acc6209.add(r6210);
    }
    s6205 = acc6209.done();
  }
  return s6205;
}
static zf::S f6045(zf::Rt& rt, zf::S q5999, zf::S q6044) {
  zf::Store& st = rt.st;
  zf::S s6046;
  {
    zf::Acc acc6050(st);
    for (zf::Arcs it6047(st, q5999); it6047.next();) {
      rt.tick();
      const zf::Label h6048 = it6047.label;
      const zf::S t6049 = it6047.target;
      const zf::Path hp6167 = zf::Path::one(h6048);
      zf::S s6052;
      {
        zf::Acc acc6056(st);
        for (zf::Arcs it6053(st, t6049); it6053.next();) {
          rt.tick();
          const zf::Label h6054 = it6053.label;
          const zf::S t6055 = it6053.target;
          const zf::Path hp6168 = zf::Path::one(h6054);
          const zf::Path p6169 = zf::Path::cat(hp6167, hp6168);
          zf::S s6058;
          {
            zf::Acc acc6062(st);
            for (zf::Arcs it6059(st, t6055); it6059.next();) {
              rt.tick();
              const zf::Label h6060 = it6059.label;
              const zf::S t6061 = it6059.target;
              const zf::Path hp6170 = zf::Path::one(h6060);
              const zf::Path p6171 = zf::Path::cat(p6169, hp6170);
              zf::S s6064;
              {
                zf::Acc acc6068(st);
                for (zf::Arcs it6065(st, t6061); it6065.next();) {
                  rt.tick();
                  const zf::Label h6066 = it6065.label;
                  const zf::S t6067 = it6065.target;
                  const zf::Path hp6172 = zf::Path::one(h6066);
                  const zf::Path p6173 = zf::Path::cat(p6171, hp6172);
                  const zf::Path p6174 = zf::Path::cat(K7, p6173);
                  const zf::S s6175 = zf::mat(st, zf::uni(zf::base(q6044), zf::single(st, p6174)));
                  zf::S s6070;
                  {
                    zf::Acc acc6074(st);
                    for (zf::Arcs it6071(st, t6067); it6071.next();) {
                      rt.tick();
                      const zf::Label h6072 = it6071.label;
                      const zf::S t6073 = it6071.target;
                      const zf::Path hp6176 = zf::Path::one(h6072);
                      zf::S s6076;
                      {
                        zf::Acc acc6080(st);
                        for (zf::Arcs it6077(st, t6073); it6077.next();) {
                          rt.tick();
                          const zf::Label h6078 = it6077.label;
                          const zf::S t6079 = it6077.target;
                          const zf::Path hp6177 = zf::Path::one(h6078);
                          const zf::Path p6178 = zf::Path::cat(hp6176, hp6177);
                          zf::S s6082;
                          {
                            zf::Acc acc6086(st);
                            for (zf::Arcs it6083(st, t6079); it6083.next();) {
                              rt.tick();
                              const zf::Label h6084 = it6083.label;
                              const zf::S t6085 = it6083.target;
                              const zf::Path hp6179 = zf::Path::one(h6084);
                              const zf::Path p6180 = zf::Path::cat(p6178, hp6179);
                              zf::S s6088;
                              {
                                zf::Acc acc6092(st);
                                for (zf::Arcs it6089(st, t6085); it6089.next();) {
                                  rt.tick();
                                  const zf::Label h6090 = it6089.label;
                                  const zf::S t6091 = it6089.target;
                                  const zf::Path hp6181 = zf::Path::one(h6090);
                                  const zf::Path p6182 = zf::Path::cat(p6180, hp6181);
                                  const zf::Path p6183 = zf::Path::cat(K8, p6182);
                                  const zf::S s6184 = zf::mat(st, zf::uni(zf::base(s6175), zf::single(st, p6183)));
                                  zf::S s6094;
                                  {
                                    zf::Acc acc6098(st);
                                    for (zf::Arcs it6095(st, t6091); it6095.next();) {
                                      rt.tick();
                                      const zf::Label h6096 = it6095.label;
                                      const zf::S t6097 = it6095.target;
                                      const zf::Path hp6185 = zf::Path::one(h6096);
                                      zf::S s6100;
                                      {
                                        zf::Acc acc6104(st);
                                        for (zf::Arcs it6101(st, t6097); it6101.next();) {
                                          rt.tick();
                                          const zf::Label h6102 = it6101.label;
                                          const zf::S t6103 = it6101.target;
                                          const zf::Path hp6186 = zf::Path::one(h6102);
                                          const zf::Path p6187 = zf::Path::cat(hp6185, hp6186);
                                          zf::S s6106;
                                          {
                                            zf::Acc acc6110(st);
                                            for (zf::Arcs it6107(st, t6103); it6107.next();) {
                                              rt.tick();
                                              const zf::Label h6108 = it6107.label;
                                              const zf::S t6109 = it6107.target;
                                              const zf::Path hp6188 = zf::Path::one(h6108);
                                              const zf::Path p6189 = zf::Path::cat(p6187, hp6188);
                                              zf::S s6112;
                                              {
                                                zf::Acc acc6116(st);
                                                for (zf::Arcs it6113(st, t6109); it6113.next();) {
                                                rt.tick();
                                                const zf::Label h6114 = it6113.label;
                                                const zf::S t6115 = it6113.target;
                                                const zf::Path hp6190 = zf::Path::one(h6114);
                                                const zf::Path p6191 = zf::Path::cat(p6189, hp6190);
                                                const zf::Path p6192 = zf::Path::cat(K10, p6191);
                                                const zf::S s6193 = zf::mat(st, zf::uni(zf::base(s6184), zf::single(st, p6192)));
                                                zf::S s6118;
                                                {
                                                zf::Acc acc6122(st);
                                                for (zf::Arcs it6119(st, t6115); it6119.next();) {
                                                rt.tick();
                                                const zf::Label h6120 = it6119.label;
                                                const zf::S t6121 = it6119.target;
                                                const zf::Path hp6194 = zf::Path::one(h6120);
                                                zf::S s6124;
                                                {
                                                zf::Acc acc6128(st);
                                                for (zf::Arcs it6125(st, t6121); it6125.next();) {
                                                rt.tick();
                                                const zf::Label h6126 = it6125.label;
                                                const zf::S t6127 = it6125.target;
                                                const zf::Path hp6195 = zf::Path::one(h6126);
                                                const zf::Path p6196 = zf::Path::cat(hp6194, hp6195);
                                                zf::S s6130;
                                                {
                                                zf::Acc acc6134(st);
                                                for (zf::Arcs it6131(st, t6127); it6131.next();) {
                                                rt.tick();
                                                const zf::Label h6132 = it6131.label;
                                                const zf::S t6133 = it6131.target;
                                                const zf::Path hp6197 = zf::Path::one(h6132);
                                                const zf::Path p6198 = zf::Path::cat(p6196, hp6197);
                                                zf::S s6136;
                                                {
                                                zf::Acc acc6140(st);
                                                for (zf::Arcs it6137(st, t6133); it6137.next();) {
                                                rt.tick();
                                                const zf::Label h6138 = it6137.label;
                                                const zf::S t6139 = it6137.target;
                                                const zf::Path hp6199 = zf::Path::one(h6138);
                                                const zf::Path p6200 = zf::Path::cat(p6198, hp6199);
                                                const zf::Path p6201 = zf::Path::cat(K11, p6200);
                                                const zf::S s6202 = zf::mat(st, zf::uni(zf::base(s6193), zf::single(st, p6201)));
                                                zf::S s6142;
                                                {
                                                zf::Acc acc6146(st);
                                                for (zf::Arcs it6143(st, t6139); it6143.next();) {
                                                rt.tick();
                                                const zf::Label h6144 = it6143.label;
                                                const zf::S t6145 = it6143.target;
                                                const zf::Path hp6161 = zf::Path::one(h6144);
                                                zf::S s6148;
                                                {
                                                zf::Acc acc6152(st);
                                                for (zf::Arcs it6149(st, t6145); it6149.next();) {
                                                rt.tick();
                                                const zf::Label h6150 = it6149.label;
                                                const zf::S t6151 = it6149.target;
                                                const zf::Path hp6162 = zf::Path::one(h6150);
                                                const zf::Path p6163 = zf::Path::cat(hp6161, hp6162);
                                                zf::S s6154;
                                                {
                                                zf::Acc acc6158(st);
                                                for (zf::Arcs it6155(st, t6151); it6155.next();) {
                                                rt.tick();
                                                const zf::Label h6156 = it6155.label;
                                                const zf::S t6157 = it6155.target;
                                                const zf::Path hp6164 = zf::Path::one(h6156);
                                                const zf::Path p6165 = zf::Path::cat(p6163, hp6164);
                                                const zf::S s6280 = f6204(rt, t6157, p6165, s6202);
                                                const zf::S r6159 = s6280;
                                                acc6158.add(r6159);
                                                }
                                                s6154 = acc6158.done();
                                                }
                                                const zf::S r6153 = s6154;
                                                acc6152.add(r6153);
                                                }
                                                s6148 = acc6152.done();
                                                }
                                                const zf::S r6147 = s6148;
                                                acc6146.add(r6147);
                                                }
                                                s6142 = acc6146.done();
                                                }
                                                const zf::S r6141 = s6142;
                                                acc6140.add(r6141);
                                                }
                                                s6136 = acc6140.done();
                                                }
                                                const zf::S r6135 = s6136;
                                                acc6134.add(r6135);
                                                }
                                                s6130 = acc6134.done();
                                                }
                                                const zf::S r6129 = s6130;
                                                acc6128.add(r6129);
                                                }
                                                s6124 = acc6128.done();
                                                }
                                                const zf::S r6123 = s6124;
                                                acc6122.add(r6123);
                                                }
                                                s6118 = acc6122.done();
                                                }
                                                const zf::S r6117 = s6118;
                                                acc6116.add(r6117);
                                                }
                                                s6112 = acc6116.done();
                                              }
                                              const zf::S r6111 = s6112;
                                              acc6110.add(r6111);
                                            }
                                            s6106 = acc6110.done();
                                          }
                                          const zf::S r6105 = s6106;
                                          acc6104.add(r6105);
                                        }
                                        s6100 = acc6104.done();
                                      }
                                      const zf::S r6099 = s6100;
                                      acc6098.add(r6099);
                                    }
                                    s6094 = acc6098.done();
                                  }
                                  const zf::S r6093 = s6094;
                                  acc6092.add(r6093);
                                }
                                s6088 = acc6092.done();
                              }
                              const zf::S r6087 = s6088;
                              acc6086.add(r6087);
                            }
                            s6082 = acc6086.done();
                          }
                          const zf::S r6081 = s6082;
                          acc6080.add(r6081);
                        }
                        s6076 = acc6080.done();
                      }
                      const zf::S r6075 = s6076;
                      acc6074.add(r6075);
                    }
                    s6070 = acc6074.done();
                  }
                  const zf::S r6069 = s6070;
                  acc6068.add(r6069);
                }
                s6064 = acc6068.done();
              }
              const zf::S r6063 = s6064;
              acc6062.add(r6063);
            }
            s6058 = acc6062.done();
          }
          const zf::S r6057 = s6058;
          acc6056.add(r6057);
        }
        s6052 = acc6056.done();
      }
      const zf::S r6051 = s6052;
      acc6050.add(r6051);
    }
    s6046 = acc6050.done();
  }
  return s6046;
}
static zf::S f5884(zf::Rt& rt, zf::S q5853, const zf::Path& q5855, zf::S q5883) {
  zf::Store& st = rt.st;
  zf::S s5885;
  {
    zf::Acc acc5889(st);
    for (zf::Arcs it5886(st, q5853); it5886.next();) {
      rt.tick();
      const zf::Label h5887 = it5886.label;
      const zf::S t5888 = it5886.target;
      const zf::Path hp6000 = zf::Path::one(h5887);
      const zf::Path p6001 = zf::Path::cat(q5855, hp6000);
      zf::S s5891;
      {
        zf::Acc acc5895(st);
        for (zf::Arcs it5892(st, t5888); it5892.next();) {
          rt.tick();
          const zf::Label h5893 = it5892.label;
          const zf::S t5894 = it5892.target;
          const zf::Path hp6002 = zf::Path::one(h5893);
          const zf::Path p6003 = zf::Path::cat(p6001, hp6002);
          zf::S s5897;
          {
            zf::Acc acc5901(st);
            for (zf::Arcs it5898(st, t5894); it5898.next();) {
              rt.tick();
              const zf::Label h5899 = it5898.label;
              const zf::S t5900 = it5898.target;
              const zf::Path hp6004 = zf::Path::one(h5899);
              const zf::Path p6005 = zf::Path::cat(p6003, hp6004);
              const zf::Path p6006 = zf::Path::cat(K2, p6005);
              const zf::S s6007 = zf::mat(st, zf::uni(zf::base(q5883), zf::single(st, p6006)));
              zf::S s5903;
              {
                zf::Acc acc5907(st);
                for (zf::Arcs it5904(st, t5900); it5904.next();) {
                  rt.tick();
                  const zf::Label h5905 = it5904.label;
                  const zf::S t5906 = it5904.target;
                  const zf::Path hp6008 = zf::Path::one(h5905);
                  zf::S s5909;
                  {
                    zf::Acc acc5913(st);
                    for (zf::Arcs it5910(st, t5906); it5910.next();) {
                      rt.tick();
                      const zf::Label h5911 = it5910.label;
                      const zf::S t5912 = it5910.target;
                      const zf::Path hp6009 = zf::Path::one(h5911);
                      const zf::Path p6010 = zf::Path::cat(hp6008, hp6009);
                      zf::S s5915;
                      {
                        zf::Acc acc5919(st);
                        for (zf::Arcs it5916(st, t5912); it5916.next();) {
                          rt.tick();
                          const zf::Label h5917 = it5916.label;
                          const zf::S t5918 = it5916.target;
                          const zf::Path hp6011 = zf::Path::one(h5917);
                          const zf::Path p6012 = zf::Path::cat(p6010, hp6011);
                          zf::S s5921;
                          {
                            zf::Acc acc5925(st);
                            for (zf::Arcs it5922(st, t5918); it5922.next();) {
                              rt.tick();
                              const zf::Label h5923 = it5922.label;
                              const zf::S t5924 = it5922.target;
                              const zf::Path hp6013 = zf::Path::one(h5923);
                              const zf::Path p6014 = zf::Path::cat(p6012, hp6013);
                              const zf::Path p6015 = zf::Path::cat(K3, p6014);
                              const zf::S s6016 = zf::mat(st, zf::uni(zf::base(s6007), zf::single(st, p6015)));
                              zf::S s5927;
                              {
                                zf::Acc acc5931(st);
                                for (zf::Arcs it5928(st, t5924); it5928.next();) {
                                  rt.tick();
                                  const zf::Label h5929 = it5928.label;
                                  const zf::S t5930 = it5928.target;
                                  const zf::Path hp6017 = zf::Path::one(h5929);
                                  zf::S s5933;
                                  {
                                    zf::Acc acc5937(st);
                                    for (zf::Arcs it5934(st, t5930); it5934.next();) {
                                      rt.tick();
                                      const zf::Label h5935 = it5934.label;
                                      const zf::S t5936 = it5934.target;
                                      const zf::Path hp6018 = zf::Path::one(h5935);
                                      const zf::Path p6019 = zf::Path::cat(hp6017, hp6018);
                                      zf::S s5939;
                                      {
                                        zf::Acc acc5943(st);
                                        for (zf::Arcs it5940(st, t5936); it5940.next();) {
                                          rt.tick();
                                          const zf::Label h5941 = it5940.label;
                                          const zf::S t5942 = it5940.target;
                                          const zf::Path hp6020 = zf::Path::one(h5941);
                                          const zf::Path p6021 = zf::Path::cat(p6019, hp6020);
                                          zf::S s5945;
                                          {
                                            zf::Acc acc5949(st);
                                            for (zf::Arcs it5946(st, t5942); it5946.next();) {
                                              rt.tick();
                                              const zf::Label h5947 = it5946.label;
                                              const zf::S t5948 = it5946.target;
                                              const zf::Path hp6022 = zf::Path::one(h5947);
                                              const zf::Path p6023 = zf::Path::cat(p6021, hp6022);
                                              const zf::Path p6024 = zf::Path::cat(K4, p6023);
                                              const zf::S s6025 = zf::mat(st, zf::uni(zf::base(s6016), zf::single(st, p6024)));
                                              zf::S s5951;
                                              {
                                                zf::Acc acc5955(st);
                                                for (zf::Arcs it5952(st, t5948); it5952.next();) {
                                                rt.tick();
                                                const zf::Label h5953 = it5952.label;
                                                const zf::S t5954 = it5952.target;
                                                const zf::Path hp6026 = zf::Path::one(h5953);
                                                zf::S s5957;
                                                {
                                                zf::Acc acc5961(st);
                                                for (zf::Arcs it5958(st, t5954); it5958.next();) {
                                                rt.tick();
                                                const zf::Label h5959 = it5958.label;
                                                const zf::S t5960 = it5958.target;
                                                const zf::Path hp6027 = zf::Path::one(h5959);
                                                const zf::Path p6028 = zf::Path::cat(hp6026, hp6027);
                                                zf::S s5963;
                                                {
                                                zf::Acc acc5967(st);
                                                for (zf::Arcs it5964(st, t5960); it5964.next();) {
                                                rt.tick();
                                                const zf::Label h5965 = it5964.label;
                                                const zf::S t5966 = it5964.target;
                                                const zf::Path hp6029 = zf::Path::one(h5965);
                                                const zf::Path p6030 = zf::Path::cat(p6028, hp6029);
                                                zf::S s5969;
                                                {
                                                zf::Acc acc5973(st);
                                                for (zf::Arcs it5970(st, t5966); it5970.next();) {
                                                rt.tick();
                                                const zf::Label h5971 = it5970.label;
                                                const zf::S t5972 = it5970.target;
                                                const zf::Path hp6031 = zf::Path::one(h5971);
                                                const zf::Path p6032 = zf::Path::cat(p6030, hp6031);
                                                const zf::Path p6033 = zf::Path::cat(K5, p6032);
                                                const zf::S s6034 = zf::mat(st, zf::uni(zf::base(s6025), zf::single(st, p6033)));
                                                zf::S s5975;
                                                {
                                                zf::Acc acc5979(st);
                                                for (zf::Arcs it5976(st, t5972); it5976.next();) {
                                                rt.tick();
                                                const zf::Label h5977 = it5976.label;
                                                const zf::S t5978 = it5976.target;
                                                const zf::Path hp6035 = zf::Path::one(h5977);
                                                zf::S s5981;
                                                {
                                                zf::Acc acc5985(st);
                                                for (zf::Arcs it5982(st, t5978); it5982.next();) {
                                                rt.tick();
                                                const zf::Label h5983 = it5982.label;
                                                const zf::S t5984 = it5982.target;
                                                const zf::Path hp6036 = zf::Path::one(h5983);
                                                const zf::Path p6037 = zf::Path::cat(hp6035, hp6036);
                                                zf::S s5987;
                                                {
                                                zf::Acc acc5991(st);
                                                for (zf::Arcs it5988(st, t5984); it5988.next();) {
                                                rt.tick();
                                                const zf::Label h5989 = it5988.label;
                                                const zf::S t5990 = it5988.target;
                                                const zf::Path hp6038 = zf::Path::one(h5989);
                                                const zf::Path p6039 = zf::Path::cat(p6037, hp6038);
                                                zf::S s5993;
                                                {
                                                zf::Acc acc5997(st);
                                                for (zf::Arcs it5994(st, t5990); it5994.next();) {
                                                rt.tick();
                                                const zf::Label h5995 = it5994.label;
                                                const zf::S t5996 = it5994.target;
                                                const zf::Path hp6040 = zf::Path::one(h5995);
                                                const zf::Path p6041 = zf::Path::cat(p6039, hp6040);
                                                const zf::Path p6042 = zf::Path::cat(K6, p6041);
                                                const zf::S s6043 = zf::mat(st, zf::uni(zf::base(s6034), zf::single(st, p6042)));
                                                const zf::S s6281 = f6045(rt, t5996, s6043);
                                                const zf::S r5998 = s6281;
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
                                                const zf::S r5968 = s5969;
                                                acc5967.add(r5968);
                                                }
                                                s5963 = acc5967.done();
                                                }
                                                const zf::S r5962 = s5963;
                                                acc5961.add(r5962);
                                                }
                                                s5957 = acc5961.done();
                                                }
                                                const zf::S r5956 = s5957;
                                                acc5955.add(r5956);
                                                }
                                                s5951 = acc5955.done();
                                              }
                                              const zf::S r5950 = s5951;
                                              acc5949.add(r5950);
                                            }
                                            s5945 = acc5949.done();
                                          }
                                          const zf::S r5944 = s5945;
                                          acc5943.add(r5944);
                                        }
                                        s5939 = acc5943.done();
                                      }
                                      const zf::S r5938 = s5939;
                                      acc5937.add(r5938);
                                    }
                                    s5933 = acc5937.done();
                                  }
                                  const zf::S r5932 = s5933;
                                  acc5931.add(r5932);
                                }
                                s5927 = acc5931.done();
                              }
                              const zf::S r5926 = s5927;
                              acc5925.add(r5926);
                            }
                            s5921 = acc5925.done();
                          }
                          const zf::S r5920 = s5921;
                          acc5919.add(r5920);
                        }
                        s5915 = acc5919.done();
                      }
                      const zf::S r5914 = s5915;
                      acc5913.add(r5914);
                    }
                    s5909 = acc5913.done();
                  }
                  const zf::S r5908 = s5909;
                  acc5907.add(r5908);
                }
                s5903 = acc5907.done();
              }
              const zf::S r5902 = s5903;
              acc5901.add(r5902);
            }
            s5897 = acc5901.done();
          }
          const zf::S r5896 = s5897;
          acc5895.add(r5896);
        }
        s5891 = acc5895.done();
      }
      const zf::S r5890 = s5891;
      acc5889.add(r5890);
    }
    s5885 = acc5889.done();
  }
  return s5885;
}
static zf::S f6712(zf::Rt& rt, zf::S q6668, const zf::Path& q6674, zf::S q6711) {
  zf::Store& st = rt.st;
  zf::S s6713;
  {
    zf::Acc acc6717(st);
    for (zf::Arcs it6714(st, q6668); it6714.next();) {
      rt.tick();
      const zf::Label h6715 = it6714.label;
      const zf::S t6716 = it6714.target;
      const zf::Path hp6776 = zf::Path::one(h6715);
      const zf::Path p6777 = zf::Path::cat(q6674, hp6776);
      const zf::Path p6778 = zf::Path::cat(K12, p6777);
      const zf::S s6779 = zf::mat(st, zf::uni(zf::base(q6711), zf::single(st, p6778)));
      zf::S s6719;
      {
        zf::Acc acc6723(st);
        for (zf::Arcs it6720(st, t6716); it6720.next();) {
          rt.tick();
          const zf::Label h6721 = it6720.label;
          const zf::S t6722 = it6720.target;
          const zf::Path hp6780 = zf::Path::one(h6721);
          zf::S s6725;
          {
            zf::Acc acc6729(st);
            for (zf::Arcs it6726(st, t6722); it6726.next();) {
              rt.tick();
              const zf::Label h6727 = it6726.label;
              const zf::S t6728 = it6726.target;
              const zf::Path hp6781 = zf::Path::one(h6727);
              const zf::Path p6782 = zf::Path::cat(hp6780, hp6781);
              zf::S s6731;
              {
                zf::Acc acc6735(st);
                for (zf::Arcs it6732(st, t6728); it6732.next();) {
                  rt.tick();
                  const zf::Label h6733 = it6732.label;
                  const zf::S t6734 = it6732.target;
                  const zf::Path hp6783 = zf::Path::one(h6733);
                  const zf::Path p6784 = zf::Path::cat(p6782, hp6783);
                  zf::S s6737;
                  {
                    zf::Acc acc6741(st);
                    for (zf::Arcs it6738(st, t6734); it6738.next();) {
                      rt.tick();
                      const zf::Label h6739 = it6738.label;
                      const zf::S t6740 = it6738.target;
                      zf::S s6743;
                      {
                        zf::Acc acc6747(st);
                        for (zf::Arcs it6744(st, t6740); it6744.next();) {
                          rt.tick();
                          const zf::Label h6745 = it6744.label;
                          const zf::S t6746 = it6744.target;
                          const zf::Path hp6767 = zf::Path::one(h6745);
                          zf::S s6749;
                          {
                            zf::Acc acc6753(st);
                            for (zf::Arcs it6750(st, t6746); it6750.next();) {
                              rt.tick();
                              const zf::Label h6751 = it6750.label;
                              const zf::S t6752 = it6750.target;
                              const zf::Path hp6768 = zf::Path::one(h6751);
                              const zf::Path p6769 = zf::Path::cat(hp6767, hp6768);
                              zf::S s6755;
                              {
                                zf::Acc acc6759(st);
                                for (zf::Arcs it6756(st, t6752); it6756.next();) {
                                  rt.tick();
                                  const zf::Label h6757 = it6756.label;
                                  const zf::S t6758 = it6756.target;
                                  const zf::Path hp6770 = zf::Path::one(h6757);
                                  const zf::Path p6771 = zf::Path::cat(p6769, hp6770);
                                  zf::S s6761;
                                  {
                                    zf::Acc acc6765(st);
                                    for (zf::Arcs it6762(st, t6758); it6762.next();) {
                                      rt.tick();
                                      const zf::Label h6763 = it6762.label;
                                      const zf::S t6764 = it6762.target;
                                      const zf::Path hp6772 = zf::Path::one(h6763);
                                      const zf::Path p6773 = zf::Path::cat(p6771, hp6772);
                                      const zf::Path p6774 = zf::Path::cat(K13, p6773);
                                      const zf::S r6766 = zf::mat(st, zf::single(st, p6774));
                                      acc6765.add(r6766);
                                    }
                                    s6761 = acc6765.done();
                                  }
                                  const zf::S r6760 = s6761;
                                  acc6759.add(r6760);
                                }
                                s6755 = acc6759.done();
                              }
                              const zf::S r6754 = s6755;
                              acc6753.add(r6754);
                            }
                            s6749 = acc6753.done();
                          }
                          const zf::S r6748 = s6749;
                          acc6747.add(r6748);
                        }
                        s6743 = acc6747.done();
                      }
                      const zf::Path hp6785 = zf::Path::one(h6739);
                      zf::S s6775 = zf::kEmpty;
                      if (zf::has_groups(st, t6740)) {
                        const zf::Path p6786 = zf::Path::cat(p6784, hp6785);
                        const zf::Path p6787 = zf::Path::cat(K14, p6786);
                        s6775 = zf::mat(st, zf::uni(zf::base(s6779), zf::single(st, p6787)));
                      }
                      const zf::S r6742 = zf::mat(st, zf::uni(zf::base(s6743), zf::base(s6775)));
                      acc6741.add(r6742);
                    }
                    s6737 = acc6741.done();
                  }
                  const zf::S r6736 = s6737;
                  acc6735.add(r6736);
                }
                s6731 = acc6735.done();
              }
              const zf::S r6730 = s6731;
              acc6729.add(r6730);
            }
            s6725 = acc6729.done();
          }
          const zf::S r6724 = s6725;
          acc6723.add(r6724);
        }
        s6719 = acc6723.done();
      }
      const zf::S r6718 = s6719;
      acc6717.add(r6718);
    }
    s6713 = acc6717.done();
  }
  return s6713;
}
static zf::S f6553(zf::Rt& rt, zf::S q6507, zf::S q6552) {
  zf::Store& st = rt.st;
  zf::S s6554;
  {
    zf::Acc acc6558(st);
    for (zf::Arcs it6555(st, q6507); it6555.next();) {
      rt.tick();
      const zf::Label h6556 = it6555.label;
      const zf::S t6557 = it6555.target;
      const zf::Path hp6675 = zf::Path::one(h6556);
      zf::S s6560;
      {
        zf::Acc acc6564(st);
        for (zf::Arcs it6561(st, t6557); it6561.next();) {
          rt.tick();
          const zf::Label h6562 = it6561.label;
          const zf::S t6563 = it6561.target;
          const zf::Path hp6676 = zf::Path::one(h6562);
          const zf::Path p6677 = zf::Path::cat(hp6675, hp6676);
          zf::S s6566;
          {
            zf::Acc acc6570(st);
            for (zf::Arcs it6567(st, t6563); it6567.next();) {
              rt.tick();
              const zf::Label h6568 = it6567.label;
              const zf::S t6569 = it6567.target;
              const zf::Path hp6678 = zf::Path::one(h6568);
              const zf::Path p6679 = zf::Path::cat(p6677, hp6678);
              zf::S s6572;
              {
                zf::Acc acc6576(st);
                for (zf::Arcs it6573(st, t6569); it6573.next();) {
                  rt.tick();
                  const zf::Label h6574 = it6573.label;
                  const zf::S t6575 = it6573.target;
                  const zf::Path hp6680 = zf::Path::one(h6574);
                  const zf::Path p6681 = zf::Path::cat(p6679, hp6680);
                  const zf::Path p6682 = zf::Path::cat(K7, p6681);
                  const zf::S s6683 = zf::mat(st, zf::uni(zf::base(q6552), zf::single(st, p6682)));
                  zf::S s6578;
                  {
                    zf::Acc acc6582(st);
                    for (zf::Arcs it6579(st, t6575); it6579.next();) {
                      rt.tick();
                      const zf::Label h6580 = it6579.label;
                      const zf::S t6581 = it6579.target;
                      const zf::Path hp6684 = zf::Path::one(h6580);
                      zf::S s6584;
                      {
                        zf::Acc acc6588(st);
                        for (zf::Arcs it6585(st, t6581); it6585.next();) {
                          rt.tick();
                          const zf::Label h6586 = it6585.label;
                          const zf::S t6587 = it6585.target;
                          const zf::Path hp6685 = zf::Path::one(h6586);
                          const zf::Path p6686 = zf::Path::cat(hp6684, hp6685);
                          zf::S s6590;
                          {
                            zf::Acc acc6594(st);
                            for (zf::Arcs it6591(st, t6587); it6591.next();) {
                              rt.tick();
                              const zf::Label h6592 = it6591.label;
                              const zf::S t6593 = it6591.target;
                              const zf::Path hp6687 = zf::Path::one(h6592);
                              const zf::Path p6688 = zf::Path::cat(p6686, hp6687);
                              zf::S s6596;
                              {
                                zf::Acc acc6600(st);
                                for (zf::Arcs it6597(st, t6593); it6597.next();) {
                                  rt.tick();
                                  const zf::Label h6598 = it6597.label;
                                  const zf::S t6599 = it6597.target;
                                  const zf::Path hp6689 = zf::Path::one(h6598);
                                  const zf::Path p6690 = zf::Path::cat(p6688, hp6689);
                                  const zf::Path p6691 = zf::Path::cat(K8, p6690);
                                  const zf::S s6692 = zf::mat(st, zf::uni(zf::base(s6683), zf::single(st, p6691)));
                                  zf::S s6602;
                                  {
                                    zf::Acc acc6606(st);
                                    for (zf::Arcs it6603(st, t6599); it6603.next();) {
                                      rt.tick();
                                      const zf::Label h6604 = it6603.label;
                                      const zf::S t6605 = it6603.target;
                                      const zf::Path hp6693 = zf::Path::one(h6604);
                                      zf::S s6608;
                                      {
                                        zf::Acc acc6612(st);
                                        for (zf::Arcs it6609(st, t6605); it6609.next();) {
                                          rt.tick();
                                          const zf::Label h6610 = it6609.label;
                                          const zf::S t6611 = it6609.target;
                                          const zf::Path hp6694 = zf::Path::one(h6610);
                                          const zf::Path p6695 = zf::Path::cat(hp6693, hp6694);
                                          zf::S s6614;
                                          {
                                            zf::Acc acc6618(st);
                                            for (zf::Arcs it6615(st, t6611); it6615.next();) {
                                              rt.tick();
                                              const zf::Label h6616 = it6615.label;
                                              const zf::S t6617 = it6615.target;
                                              const zf::Path hp6696 = zf::Path::one(h6616);
                                              const zf::Path p6697 = zf::Path::cat(p6695, hp6696);
                                              zf::S s6620;
                                              {
                                                zf::Acc acc6624(st);
                                                for (zf::Arcs it6621(st, t6617); it6621.next();) {
                                                rt.tick();
                                                const zf::Label h6622 = it6621.label;
                                                const zf::S t6623 = it6621.target;
                                                const zf::Path hp6698 = zf::Path::one(h6622);
                                                const zf::Path p6699 = zf::Path::cat(p6697, hp6698);
                                                const zf::Path p6700 = zf::Path::cat(K9, p6699);
                                                const zf::S s6701 = zf::mat(st, zf::uni(zf::base(s6692), zf::single(st, p6700)));
                                                zf::S s6626;
                                                {
                                                zf::Acc acc6630(st);
                                                for (zf::Arcs it6627(st, t6623); it6627.next();) {
                                                rt.tick();
                                                const zf::Label h6628 = it6627.label;
                                                const zf::S t6629 = it6627.target;
                                                const zf::Path hp6702 = zf::Path::one(h6628);
                                                zf::S s6632;
                                                {
                                                zf::Acc acc6636(st);
                                                for (zf::Arcs it6633(st, t6629); it6633.next();) {
                                                rt.tick();
                                                const zf::Label h6634 = it6633.label;
                                                const zf::S t6635 = it6633.target;
                                                const zf::Path hp6703 = zf::Path::one(h6634);
                                                const zf::Path p6704 = zf::Path::cat(hp6702, hp6703);
                                                zf::S s6638;
                                                {
                                                zf::Acc acc6642(st);
                                                for (zf::Arcs it6639(st, t6635); it6639.next();) {
                                                rt.tick();
                                                const zf::Label h6640 = it6639.label;
                                                const zf::S t6641 = it6639.target;
                                                const zf::Path hp6705 = zf::Path::one(h6640);
                                                const zf::Path p6706 = zf::Path::cat(p6704, hp6705);
                                                zf::S s6644;
                                                {
                                                zf::Acc acc6648(st);
                                                for (zf::Arcs it6645(st, t6641); it6645.next();) {
                                                rt.tick();
                                                const zf::Label h6646 = it6645.label;
                                                const zf::S t6647 = it6645.target;
                                                const zf::Path hp6707 = zf::Path::one(h6646);
                                                const zf::Path p6708 = zf::Path::cat(p6706, hp6707);
                                                const zf::Path p6709 = zf::Path::cat(K11, p6708);
                                                const zf::S s6710 = zf::mat(st, zf::uni(zf::base(s6701), zf::single(st, p6709)));
                                                zf::S s6650;
                                                {
                                                zf::Acc acc6654(st);
                                                for (zf::Arcs it6651(st, t6647); it6651.next();) {
                                                rt.tick();
                                                const zf::Label h6652 = it6651.label;
                                                const zf::S t6653 = it6651.target;
                                                const zf::Path hp6669 = zf::Path::one(h6652);
                                                zf::S s6656;
                                                {
                                                zf::Acc acc6660(st);
                                                for (zf::Arcs it6657(st, t6653); it6657.next();) {
                                                rt.tick();
                                                const zf::Label h6658 = it6657.label;
                                                const zf::S t6659 = it6657.target;
                                                const zf::Path hp6670 = zf::Path::one(h6658);
                                                const zf::Path p6671 = zf::Path::cat(hp6669, hp6670);
                                                zf::S s6662;
                                                {
                                                zf::Acc acc6666(st);
                                                for (zf::Arcs it6663(st, t6659); it6663.next();) {
                                                rt.tick();
                                                const zf::Label h6664 = it6663.label;
                                                const zf::S t6665 = it6663.target;
                                                const zf::Path hp6672 = zf::Path::one(h6664);
                                                const zf::Path p6673 = zf::Path::cat(p6671, hp6672);
                                                const zf::S s6788 = f6712(rt, t6665, p6673, s6710);
                                                const zf::S r6667 = s6788;
                                                acc6666.add(r6667);
                                                }
                                                s6662 = acc6666.done();
                                                }
                                                const zf::S r6661 = s6662;
                                                acc6660.add(r6661);
                                                }
                                                s6656 = acc6660.done();
                                                }
                                                const zf::S r6655 = s6656;
                                                acc6654.add(r6655);
                                                }
                                                s6650 = acc6654.done();
                                                }
                                                const zf::S r6649 = s6650;
                                                acc6648.add(r6649);
                                                }
                                                s6644 = acc6648.done();
                                                }
                                                const zf::S r6643 = s6644;
                                                acc6642.add(r6643);
                                                }
                                                s6638 = acc6642.done();
                                                }
                                                const zf::S r6637 = s6638;
                                                acc6636.add(r6637);
                                                }
                                                s6632 = acc6636.done();
                                                }
                                                const zf::S r6631 = s6632;
                                                acc6630.add(r6631);
                                                }
                                                s6626 = acc6630.done();
                                                }
                                                const zf::S r6625 = s6626;
                                                acc6624.add(r6625);
                                                }
                                                s6620 = acc6624.done();
                                              }
                                              const zf::S r6619 = s6620;
                                              acc6618.add(r6619);
                                            }
                                            s6614 = acc6618.done();
                                          }
                                          const zf::S r6613 = s6614;
                                          acc6612.add(r6613);
                                        }
                                        s6608 = acc6612.done();
                                      }
                                      const zf::S r6607 = s6608;
                                      acc6606.add(r6607);
                                    }
                                    s6602 = acc6606.done();
                                  }
                                  const zf::S r6601 = s6602;
                                  acc6600.add(r6601);
                                }
                                s6596 = acc6600.done();
                              }
                              const zf::S r6595 = s6596;
                              acc6594.add(r6595);
                            }
                            s6590 = acc6594.done();
                          }
                          const zf::S r6589 = s6590;
                          acc6588.add(r6589);
                        }
                        s6584 = acc6588.done();
                      }
                      const zf::S r6583 = s6584;
                      acc6582.add(r6583);
                    }
                    s6578 = acc6582.done();
                  }
                  const zf::S r6577 = s6578;
                  acc6576.add(r6577);
                }
                s6572 = acc6576.done();
              }
              const zf::S r6571 = s6572;
              acc6570.add(r6571);
            }
            s6566 = acc6570.done();
          }
          const zf::S r6565 = s6566;
          acc6564.add(r6565);
        }
        s6560 = acc6564.done();
      }
      const zf::S r6559 = s6560;
      acc6558.add(r6559);
    }
    s6554 = acc6558.done();
  }
  return s6554;
}
static zf::S f6392(zf::Rt& rt, zf::S q6361, const zf::Path& q6363, zf::S q6391) {
  zf::Store& st = rt.st;
  zf::S s6393;
  {
    zf::Acc acc6397(st);
    for (zf::Arcs it6394(st, q6361); it6394.next();) {
      rt.tick();
      const zf::Label h6395 = it6394.label;
      const zf::S t6396 = it6394.target;
      const zf::Path hp6508 = zf::Path::one(h6395);
      const zf::Path p6509 = zf::Path::cat(q6363, hp6508);
      zf::S s6399;
      {
        zf::Acc acc6403(st);
        for (zf::Arcs it6400(st, t6396); it6400.next();) {
          rt.tick();
          const zf::Label h6401 = it6400.label;
          const zf::S t6402 = it6400.target;
          const zf::Path hp6510 = zf::Path::one(h6401);
          const zf::Path p6511 = zf::Path::cat(p6509, hp6510);
          zf::S s6405;
          {
            zf::Acc acc6409(st);
            for (zf::Arcs it6406(st, t6402); it6406.next();) {
              rt.tick();
              const zf::Label h6407 = it6406.label;
              const zf::S t6408 = it6406.target;
              const zf::Path hp6512 = zf::Path::one(h6407);
              const zf::Path p6513 = zf::Path::cat(p6511, hp6512);
              const zf::Path p6514 = zf::Path::cat(K2, p6513);
              const zf::S s6515 = zf::mat(st, zf::uni(zf::base(q6391), zf::single(st, p6514)));
              zf::S s6411;
              {
                zf::Acc acc6415(st);
                for (zf::Arcs it6412(st, t6408); it6412.next();) {
                  rt.tick();
                  const zf::Label h6413 = it6412.label;
                  const zf::S t6414 = it6412.target;
                  const zf::Path hp6516 = zf::Path::one(h6413);
                  zf::S s6417;
                  {
                    zf::Acc acc6421(st);
                    for (zf::Arcs it6418(st, t6414); it6418.next();) {
                      rt.tick();
                      const zf::Label h6419 = it6418.label;
                      const zf::S t6420 = it6418.target;
                      const zf::Path hp6517 = zf::Path::one(h6419);
                      const zf::Path p6518 = zf::Path::cat(hp6516, hp6517);
                      zf::S s6423;
                      {
                        zf::Acc acc6427(st);
                        for (zf::Arcs it6424(st, t6420); it6424.next();) {
                          rt.tick();
                          const zf::Label h6425 = it6424.label;
                          const zf::S t6426 = it6424.target;
                          const zf::Path hp6519 = zf::Path::one(h6425);
                          const zf::Path p6520 = zf::Path::cat(p6518, hp6519);
                          zf::S s6429;
                          {
                            zf::Acc acc6433(st);
                            for (zf::Arcs it6430(st, t6426); it6430.next();) {
                              rt.tick();
                              const zf::Label h6431 = it6430.label;
                              const zf::S t6432 = it6430.target;
                              const zf::Path hp6521 = zf::Path::one(h6431);
                              const zf::Path p6522 = zf::Path::cat(p6520, hp6521);
                              const zf::Path p6523 = zf::Path::cat(K3, p6522);
                              const zf::S s6524 = zf::mat(st, zf::uni(zf::base(s6515), zf::single(st, p6523)));
                              zf::S s6435;
                              {
                                zf::Acc acc6439(st);
                                for (zf::Arcs it6436(st, t6432); it6436.next();) {
                                  rt.tick();
                                  const zf::Label h6437 = it6436.label;
                                  const zf::S t6438 = it6436.target;
                                  const zf::Path hp6525 = zf::Path::one(h6437);
                                  zf::S s6441;
                                  {
                                    zf::Acc acc6445(st);
                                    for (zf::Arcs it6442(st, t6438); it6442.next();) {
                                      rt.tick();
                                      const zf::Label h6443 = it6442.label;
                                      const zf::S t6444 = it6442.target;
                                      const zf::Path hp6526 = zf::Path::one(h6443);
                                      const zf::Path p6527 = zf::Path::cat(hp6525, hp6526);
                                      zf::S s6447;
                                      {
                                        zf::Acc acc6451(st);
                                        for (zf::Arcs it6448(st, t6444); it6448.next();) {
                                          rt.tick();
                                          const zf::Label h6449 = it6448.label;
                                          const zf::S t6450 = it6448.target;
                                          const zf::Path hp6528 = zf::Path::one(h6449);
                                          const zf::Path p6529 = zf::Path::cat(p6527, hp6528);
                                          zf::S s6453;
                                          {
                                            zf::Acc acc6457(st);
                                            for (zf::Arcs it6454(st, t6450); it6454.next();) {
                                              rt.tick();
                                              const zf::Label h6455 = it6454.label;
                                              const zf::S t6456 = it6454.target;
                                              const zf::Path hp6530 = zf::Path::one(h6455);
                                              const zf::Path p6531 = zf::Path::cat(p6529, hp6530);
                                              const zf::Path p6532 = zf::Path::cat(K4, p6531);
                                              const zf::S s6533 = zf::mat(st, zf::uni(zf::base(s6524), zf::single(st, p6532)));
                                              zf::S s6459;
                                              {
                                                zf::Acc acc6463(st);
                                                for (zf::Arcs it6460(st, t6456); it6460.next();) {
                                                rt.tick();
                                                const zf::Label h6461 = it6460.label;
                                                const zf::S t6462 = it6460.target;
                                                const zf::Path hp6534 = zf::Path::one(h6461);
                                                zf::S s6465;
                                                {
                                                zf::Acc acc6469(st);
                                                for (zf::Arcs it6466(st, t6462); it6466.next();) {
                                                rt.tick();
                                                const zf::Label h6467 = it6466.label;
                                                const zf::S t6468 = it6466.target;
                                                const zf::Path hp6535 = zf::Path::one(h6467);
                                                const zf::Path p6536 = zf::Path::cat(hp6534, hp6535);
                                                zf::S s6471;
                                                {
                                                zf::Acc acc6475(st);
                                                for (zf::Arcs it6472(st, t6468); it6472.next();) {
                                                rt.tick();
                                                const zf::Label h6473 = it6472.label;
                                                const zf::S t6474 = it6472.target;
                                                const zf::Path hp6537 = zf::Path::one(h6473);
                                                const zf::Path p6538 = zf::Path::cat(p6536, hp6537);
                                                zf::S s6477;
                                                {
                                                zf::Acc acc6481(st);
                                                for (zf::Arcs it6478(st, t6474); it6478.next();) {
                                                rt.tick();
                                                const zf::Label h6479 = it6478.label;
                                                const zf::S t6480 = it6478.target;
                                                const zf::Path hp6539 = zf::Path::one(h6479);
                                                const zf::Path p6540 = zf::Path::cat(p6538, hp6539);
                                                const zf::Path p6541 = zf::Path::cat(K5, p6540);
                                                const zf::S s6542 = zf::mat(st, zf::uni(zf::base(s6533), zf::single(st, p6541)));
                                                zf::S s6483;
                                                {
                                                zf::Acc acc6487(st);
                                                for (zf::Arcs it6484(st, t6480); it6484.next();) {
                                                rt.tick();
                                                const zf::Label h6485 = it6484.label;
                                                const zf::S t6486 = it6484.target;
                                                const zf::Path hp6543 = zf::Path::one(h6485);
                                                zf::S s6489;
                                                {
                                                zf::Acc acc6493(st);
                                                for (zf::Arcs it6490(st, t6486); it6490.next();) {
                                                rt.tick();
                                                const zf::Label h6491 = it6490.label;
                                                const zf::S t6492 = it6490.target;
                                                const zf::Path hp6544 = zf::Path::one(h6491);
                                                const zf::Path p6545 = zf::Path::cat(hp6543, hp6544);
                                                zf::S s6495;
                                                {
                                                zf::Acc acc6499(st);
                                                for (zf::Arcs it6496(st, t6492); it6496.next();) {
                                                rt.tick();
                                                const zf::Label h6497 = it6496.label;
                                                const zf::S t6498 = it6496.target;
                                                const zf::Path hp6546 = zf::Path::one(h6497);
                                                const zf::Path p6547 = zf::Path::cat(p6545, hp6546);
                                                zf::S s6501;
                                                {
                                                zf::Acc acc6505(st);
                                                for (zf::Arcs it6502(st, t6498); it6502.next();) {
                                                rt.tick();
                                                const zf::Label h6503 = it6502.label;
                                                const zf::S t6504 = it6502.target;
                                                const zf::Path hp6548 = zf::Path::one(h6503);
                                                const zf::Path p6549 = zf::Path::cat(p6547, hp6548);
                                                const zf::Path p6550 = zf::Path::cat(K6, p6549);
                                                const zf::S s6551 = zf::mat(st, zf::uni(zf::base(s6542), zf::single(st, p6550)));
                                                const zf::S s6789 = f6553(rt, t6504, s6551);
                                                const zf::S r6506 = s6789;
                                                acc6505.add(r6506);
                                                }
                                                s6501 = acc6505.done();
                                                }
                                                const zf::S r6500 = s6501;
                                                acc6499.add(r6500);
                                                }
                                                s6495 = acc6499.done();
                                                }
                                                const zf::S r6494 = s6495;
                                                acc6493.add(r6494);
                                                }
                                                s6489 = acc6493.done();
                                                }
                                                const zf::S r6488 = s6489;
                                                acc6487.add(r6488);
                                                }
                                                s6483 = acc6487.done();
                                                }
                                                const zf::S r6482 = s6483;
                                                acc6481.add(r6482);
                                                }
                                                s6477 = acc6481.done();
                                                }
                                                const zf::S r6476 = s6477;
                                                acc6475.add(r6476);
                                                }
                                                s6471 = acc6475.done();
                                                }
                                                const zf::S r6470 = s6471;
                                                acc6469.add(r6470);
                                                }
                                                s6465 = acc6469.done();
                                                }
                                                const zf::S r6464 = s6465;
                                                acc6463.add(r6464);
                                                }
                                                s6459 = acc6463.done();
                                              }
                                              const zf::S r6458 = s6459;
                                              acc6457.add(r6458);
                                            }
                                            s6453 = acc6457.done();
                                          }
                                          const zf::S r6452 = s6453;
                                          acc6451.add(r6452);
                                        }
                                        s6447 = acc6451.done();
                                      }
                                      const zf::S r6446 = s6447;
                                      acc6445.add(r6446);
                                    }
                                    s6441 = acc6445.done();
                                  }
                                  const zf::S r6440 = s6441;
                                  acc6439.add(r6440);
                                }
                                s6435 = acc6439.done();
                              }
                              const zf::S r6434 = s6435;
                              acc6433.add(r6434);
                            }
                            s6429 = acc6433.done();
                          }
                          const zf::S r6428 = s6429;
                          acc6427.add(r6428);
                        }
                        s6423 = acc6427.done();
                      }
                      const zf::S r6422 = s6423;
                      acc6421.add(r6422);
                    }
                    s6417 = acc6421.done();
                  }
                  const zf::S r6416 = s6417;
                  acc6415.add(r6416);
                }
                s6411 = acc6415.done();
              }
              const zf::S r6410 = s6411;
              acc6409.add(r6410);
            }
            s6405 = acc6409.done();
          }
          const zf::S r6404 = s6405;
          acc6403.add(r6404);
        }
        s6399 = acc6403.done();
      }
      const zf::S r6398 = s6399;
      acc6397.add(r6398);
    }
    s6393 = acc6397.done();
  }
  return s6393;
}
static zf::S f7220(zf::Rt& rt, zf::S q7176, const zf::Path& q7182, zf::S q7219) {
  zf::Store& st = rt.st;
  zf::S s7221;
  {
    zf::Acc acc7225(st);
    for (zf::Arcs it7222(st, q7176); it7222.next();) {
      rt.tick();
      const zf::Label h7223 = it7222.label;
      const zf::S t7224 = it7222.target;
      const zf::Path hp7284 = zf::Path::one(h7223);
      const zf::Path p7285 = zf::Path::cat(q7182, hp7284);
      const zf::Path p7286 = zf::Path::cat(K12, p7285);
      const zf::S s7287 = zf::mat(st, zf::uni(zf::base(q7219), zf::single(st, p7286)));
      zf::S s7227;
      {
        zf::Acc acc7231(st);
        for (zf::Arcs it7228(st, t7224); it7228.next();) {
          rt.tick();
          const zf::Label h7229 = it7228.label;
          const zf::S t7230 = it7228.target;
          const zf::Path hp7288 = zf::Path::one(h7229);
          zf::S s7233;
          {
            zf::Acc acc7237(st);
            for (zf::Arcs it7234(st, t7230); it7234.next();) {
              rt.tick();
              const zf::Label h7235 = it7234.label;
              const zf::S t7236 = it7234.target;
              const zf::Path hp7289 = zf::Path::one(h7235);
              const zf::Path p7290 = zf::Path::cat(hp7288, hp7289);
              zf::S s7239;
              {
                zf::Acc acc7243(st);
                for (zf::Arcs it7240(st, t7236); it7240.next();) {
                  rt.tick();
                  const zf::Label h7241 = it7240.label;
                  const zf::S t7242 = it7240.target;
                  const zf::Path hp7291 = zf::Path::one(h7241);
                  const zf::Path p7292 = zf::Path::cat(p7290, hp7291);
                  zf::S s7245;
                  {
                    zf::Acc acc7249(st);
                    for (zf::Arcs it7246(st, t7242); it7246.next();) {
                      rt.tick();
                      const zf::Label h7247 = it7246.label;
                      const zf::S t7248 = it7246.target;
                      zf::S s7251;
                      {
                        zf::Acc acc7255(st);
                        for (zf::Arcs it7252(st, t7248); it7252.next();) {
                          rt.tick();
                          const zf::Label h7253 = it7252.label;
                          const zf::S t7254 = it7252.target;
                          const zf::Path hp7275 = zf::Path::one(h7253);
                          zf::S s7257;
                          {
                            zf::Acc acc7261(st);
                            for (zf::Arcs it7258(st, t7254); it7258.next();) {
                              rt.tick();
                              const zf::Label h7259 = it7258.label;
                              const zf::S t7260 = it7258.target;
                              const zf::Path hp7276 = zf::Path::one(h7259);
                              const zf::Path p7277 = zf::Path::cat(hp7275, hp7276);
                              zf::S s7263;
                              {
                                zf::Acc acc7267(st);
                                for (zf::Arcs it7264(st, t7260); it7264.next();) {
                                  rt.tick();
                                  const zf::Label h7265 = it7264.label;
                                  const zf::S t7266 = it7264.target;
                                  const zf::Path hp7278 = zf::Path::one(h7265);
                                  const zf::Path p7279 = zf::Path::cat(p7277, hp7278);
                                  zf::S s7269;
                                  {
                                    zf::Acc acc7273(st);
                                    for (zf::Arcs it7270(st, t7266); it7270.next();) {
                                      rt.tick();
                                      const zf::Label h7271 = it7270.label;
                                      const zf::S t7272 = it7270.target;
                                      const zf::Path hp7280 = zf::Path::one(h7271);
                                      const zf::Path p7281 = zf::Path::cat(p7279, hp7280);
                                      const zf::Path p7282 = zf::Path::cat(K13, p7281);
                                      const zf::S r7274 = zf::mat(st, zf::single(st, p7282));
                                      acc7273.add(r7274);
                                    }
                                    s7269 = acc7273.done();
                                  }
                                  const zf::S r7268 = s7269;
                                  acc7267.add(r7268);
                                }
                                s7263 = acc7267.done();
                              }
                              const zf::S r7262 = s7263;
                              acc7261.add(r7262);
                            }
                            s7257 = acc7261.done();
                          }
                          const zf::S r7256 = s7257;
                          acc7255.add(r7256);
                        }
                        s7251 = acc7255.done();
                      }
                      const zf::Path hp7293 = zf::Path::one(h7247);
                      zf::S s7283 = zf::kEmpty;
                      if (zf::has_groups(st, t7248)) {
                        const zf::Path p7294 = zf::Path::cat(p7292, hp7293);
                        const zf::Path p7295 = zf::Path::cat(K14, p7294);
                        s7283 = zf::mat(st, zf::uni(zf::base(s7287), zf::single(st, p7295)));
                      }
                      const zf::S r7250 = zf::mat(st, zf::uni(zf::base(s7251), zf::base(s7283)));
                      acc7249.add(r7250);
                    }
                    s7245 = acc7249.done();
                  }
                  const zf::S r7244 = s7245;
                  acc7243.add(r7244);
                }
                s7239 = acc7243.done();
              }
              const zf::S r7238 = s7239;
              acc7237.add(r7238);
            }
            s7233 = acc7237.done();
          }
          const zf::S r7232 = s7233;
          acc7231.add(r7232);
        }
        s7227 = acc7231.done();
      }
      const zf::S r7226 = s7227;
      acc7225.add(r7226);
    }
    s7221 = acc7225.done();
  }
  return s7221;
}
static zf::S f7061(zf::Rt& rt, zf::S q7015, zf::S q7060) {
  zf::Store& st = rt.st;
  zf::S s7062;
  {
    zf::Acc acc7066(st);
    for (zf::Arcs it7063(st, q7015); it7063.next();) {
      rt.tick();
      const zf::Label h7064 = it7063.label;
      const zf::S t7065 = it7063.target;
      const zf::Path hp7183 = zf::Path::one(h7064);
      zf::S s7068;
      {
        zf::Acc acc7072(st);
        for (zf::Arcs it7069(st, t7065); it7069.next();) {
          rt.tick();
          const zf::Label h7070 = it7069.label;
          const zf::S t7071 = it7069.target;
          const zf::Path hp7184 = zf::Path::one(h7070);
          const zf::Path p7185 = zf::Path::cat(hp7183, hp7184);
          zf::S s7074;
          {
            zf::Acc acc7078(st);
            for (zf::Arcs it7075(st, t7071); it7075.next();) {
              rt.tick();
              const zf::Label h7076 = it7075.label;
              const zf::S t7077 = it7075.target;
              const zf::Path hp7186 = zf::Path::one(h7076);
              const zf::Path p7187 = zf::Path::cat(p7185, hp7186);
              zf::S s7080;
              {
                zf::Acc acc7084(st);
                for (zf::Arcs it7081(st, t7077); it7081.next();) {
                  rt.tick();
                  const zf::Label h7082 = it7081.label;
                  const zf::S t7083 = it7081.target;
                  const zf::Path hp7188 = zf::Path::one(h7082);
                  const zf::Path p7189 = zf::Path::cat(p7187, hp7188);
                  const zf::Path p7190 = zf::Path::cat(K7, p7189);
                  const zf::S s7191 = zf::mat(st, zf::uni(zf::base(q7060), zf::single(st, p7190)));
                  zf::S s7086;
                  {
                    zf::Acc acc7090(st);
                    for (zf::Arcs it7087(st, t7083); it7087.next();) {
                      rt.tick();
                      const zf::Label h7088 = it7087.label;
                      const zf::S t7089 = it7087.target;
                      const zf::Path hp7192 = zf::Path::one(h7088);
                      zf::S s7092;
                      {
                        zf::Acc acc7096(st);
                        for (zf::Arcs it7093(st, t7089); it7093.next();) {
                          rt.tick();
                          const zf::Label h7094 = it7093.label;
                          const zf::S t7095 = it7093.target;
                          const zf::Path hp7193 = zf::Path::one(h7094);
                          const zf::Path p7194 = zf::Path::cat(hp7192, hp7193);
                          zf::S s7098;
                          {
                            zf::Acc acc7102(st);
                            for (zf::Arcs it7099(st, t7095); it7099.next();) {
                              rt.tick();
                              const zf::Label h7100 = it7099.label;
                              const zf::S t7101 = it7099.target;
                              const zf::Path hp7195 = zf::Path::one(h7100);
                              const zf::Path p7196 = zf::Path::cat(p7194, hp7195);
                              zf::S s7104;
                              {
                                zf::Acc acc7108(st);
                                for (zf::Arcs it7105(st, t7101); it7105.next();) {
                                  rt.tick();
                                  const zf::Label h7106 = it7105.label;
                                  const zf::S t7107 = it7105.target;
                                  const zf::Path hp7197 = zf::Path::one(h7106);
                                  const zf::Path p7198 = zf::Path::cat(p7196, hp7197);
                                  const zf::Path p7199 = zf::Path::cat(K8, p7198);
                                  const zf::S s7200 = zf::mat(st, zf::uni(zf::base(s7191), zf::single(st, p7199)));
                                  zf::S s7110;
                                  {
                                    zf::Acc acc7114(st);
                                    for (zf::Arcs it7111(st, t7107); it7111.next();) {
                                      rt.tick();
                                      const zf::Label h7112 = it7111.label;
                                      const zf::S t7113 = it7111.target;
                                      const zf::Path hp7201 = zf::Path::one(h7112);
                                      zf::S s7116;
                                      {
                                        zf::Acc acc7120(st);
                                        for (zf::Arcs it7117(st, t7113); it7117.next();) {
                                          rt.tick();
                                          const zf::Label h7118 = it7117.label;
                                          const zf::S t7119 = it7117.target;
                                          const zf::Path hp7202 = zf::Path::one(h7118);
                                          const zf::Path p7203 = zf::Path::cat(hp7201, hp7202);
                                          zf::S s7122;
                                          {
                                            zf::Acc acc7126(st);
                                            for (zf::Arcs it7123(st, t7119); it7123.next();) {
                                              rt.tick();
                                              const zf::Label h7124 = it7123.label;
                                              const zf::S t7125 = it7123.target;
                                              const zf::Path hp7204 = zf::Path::one(h7124);
                                              const zf::Path p7205 = zf::Path::cat(p7203, hp7204);
                                              zf::S s7128;
                                              {
                                                zf::Acc acc7132(st);
                                                for (zf::Arcs it7129(st, t7125); it7129.next();) {
                                                rt.tick();
                                                const zf::Label h7130 = it7129.label;
                                                const zf::S t7131 = it7129.target;
                                                const zf::Path hp7206 = zf::Path::one(h7130);
                                                const zf::Path p7207 = zf::Path::cat(p7205, hp7206);
                                                const zf::Path p7208 = zf::Path::cat(K9, p7207);
                                                const zf::S s7209 = zf::mat(st, zf::uni(zf::base(s7200), zf::single(st, p7208)));
                                                zf::S s7134;
                                                {
                                                zf::Acc acc7138(st);
                                                for (zf::Arcs it7135(st, t7131); it7135.next();) {
                                                rt.tick();
                                                const zf::Label h7136 = it7135.label;
                                                const zf::S t7137 = it7135.target;
                                                const zf::Path hp7210 = zf::Path::one(h7136);
                                                zf::S s7140;
                                                {
                                                zf::Acc acc7144(st);
                                                for (zf::Arcs it7141(st, t7137); it7141.next();) {
                                                rt.tick();
                                                const zf::Label h7142 = it7141.label;
                                                const zf::S t7143 = it7141.target;
                                                const zf::Path hp7211 = zf::Path::one(h7142);
                                                const zf::Path p7212 = zf::Path::cat(hp7210, hp7211);
                                                zf::S s7146;
                                                {
                                                zf::Acc acc7150(st);
                                                for (zf::Arcs it7147(st, t7143); it7147.next();) {
                                                rt.tick();
                                                const zf::Label h7148 = it7147.label;
                                                const zf::S t7149 = it7147.target;
                                                const zf::Path hp7213 = zf::Path::one(h7148);
                                                const zf::Path p7214 = zf::Path::cat(p7212, hp7213);
                                                zf::S s7152;
                                                {
                                                zf::Acc acc7156(st);
                                                for (zf::Arcs it7153(st, t7149); it7153.next();) {
                                                rt.tick();
                                                const zf::Label h7154 = it7153.label;
                                                const zf::S t7155 = it7153.target;
                                                const zf::Path hp7215 = zf::Path::one(h7154);
                                                const zf::Path p7216 = zf::Path::cat(p7214, hp7215);
                                                const zf::Path p7217 = zf::Path::cat(K10, p7216);
                                                const zf::S s7218 = zf::mat(st, zf::uni(zf::base(s7209), zf::single(st, p7217)));
                                                zf::S s7158;
                                                {
                                                zf::Acc acc7162(st);
                                                for (zf::Arcs it7159(st, t7155); it7159.next();) {
                                                rt.tick();
                                                const zf::Label h7160 = it7159.label;
                                                const zf::S t7161 = it7159.target;
                                                const zf::Path hp7177 = zf::Path::one(h7160);
                                                zf::S s7164;
                                                {
                                                zf::Acc acc7168(st);
                                                for (zf::Arcs it7165(st, t7161); it7165.next();) {
                                                rt.tick();
                                                const zf::Label h7166 = it7165.label;
                                                const zf::S t7167 = it7165.target;
                                                const zf::Path hp7178 = zf::Path::one(h7166);
                                                const zf::Path p7179 = zf::Path::cat(hp7177, hp7178);
                                                zf::S s7170;
                                                {
                                                zf::Acc acc7174(st);
                                                for (zf::Arcs it7171(st, t7167); it7171.next();) {
                                                rt.tick();
                                                const zf::Label h7172 = it7171.label;
                                                const zf::S t7173 = it7171.target;
                                                const zf::Path hp7180 = zf::Path::one(h7172);
                                                const zf::Path p7181 = zf::Path::cat(p7179, hp7180);
                                                const zf::S s7296 = f7220(rt, t7173, p7181, s7218);
                                                const zf::S r7175 = s7296;
                                                acc7174.add(r7175);
                                                }
                                                s7170 = acc7174.done();
                                                }
                                                const zf::S r7169 = s7170;
                                                acc7168.add(r7169);
                                                }
                                                s7164 = acc7168.done();
                                                }
                                                const zf::S r7163 = s7164;
                                                acc7162.add(r7163);
                                                }
                                                s7158 = acc7162.done();
                                                }
                                                const zf::S r7157 = s7158;
                                                acc7156.add(r7157);
                                                }
                                                s7152 = acc7156.done();
                                                }
                                                const zf::S r7151 = s7152;
                                                acc7150.add(r7151);
                                                }
                                                s7146 = acc7150.done();
                                                }
                                                const zf::S r7145 = s7146;
                                                acc7144.add(r7145);
                                                }
                                                s7140 = acc7144.done();
                                                }
                                                const zf::S r7139 = s7140;
                                                acc7138.add(r7139);
                                                }
                                                s7134 = acc7138.done();
                                                }
                                                const zf::S r7133 = s7134;
                                                acc7132.add(r7133);
                                                }
                                                s7128 = acc7132.done();
                                              }
                                              const zf::S r7127 = s7128;
                                              acc7126.add(r7127);
                                            }
                                            s7122 = acc7126.done();
                                          }
                                          const zf::S r7121 = s7122;
                                          acc7120.add(r7121);
                                        }
                                        s7116 = acc7120.done();
                                      }
                                      const zf::S r7115 = s7116;
                                      acc7114.add(r7115);
                                    }
                                    s7110 = acc7114.done();
                                  }
                                  const zf::S r7109 = s7110;
                                  acc7108.add(r7109);
                                }
                                s7104 = acc7108.done();
                              }
                              const zf::S r7103 = s7104;
                              acc7102.add(r7103);
                            }
                            s7098 = acc7102.done();
                          }
                          const zf::S r7097 = s7098;
                          acc7096.add(r7097);
                        }
                        s7092 = acc7096.done();
                      }
                      const zf::S r7091 = s7092;
                      acc7090.add(r7091);
                    }
                    s7086 = acc7090.done();
                  }
                  const zf::S r7085 = s7086;
                  acc7084.add(r7085);
                }
                s7080 = acc7084.done();
              }
              const zf::S r7079 = s7080;
              acc7078.add(r7079);
            }
            s7074 = acc7078.done();
          }
          const zf::S r7073 = s7074;
          acc7072.add(r7073);
        }
        s7068 = acc7072.done();
      }
      const zf::S r7067 = s7068;
      acc7066.add(r7067);
    }
    s7062 = acc7066.done();
  }
  return s7062;
}
static zf::S f6900(zf::Rt& rt, zf::S q6869, const zf::Path& q6871, zf::S q6899) {
  zf::Store& st = rt.st;
  zf::S s6901;
  {
    zf::Acc acc6905(st);
    for (zf::Arcs it6902(st, q6869); it6902.next();) {
      rt.tick();
      const zf::Label h6903 = it6902.label;
      const zf::S t6904 = it6902.target;
      const zf::Path hp7016 = zf::Path::one(h6903);
      const zf::Path p7017 = zf::Path::cat(q6871, hp7016);
      zf::S s6907;
      {
        zf::Acc acc6911(st);
        for (zf::Arcs it6908(st, t6904); it6908.next();) {
          rt.tick();
          const zf::Label h6909 = it6908.label;
          const zf::S t6910 = it6908.target;
          const zf::Path hp7018 = zf::Path::one(h6909);
          const zf::Path p7019 = zf::Path::cat(p7017, hp7018);
          zf::S s6913;
          {
            zf::Acc acc6917(st);
            for (zf::Arcs it6914(st, t6910); it6914.next();) {
              rt.tick();
              const zf::Label h6915 = it6914.label;
              const zf::S t6916 = it6914.target;
              const zf::Path hp7020 = zf::Path::one(h6915);
              const zf::Path p7021 = zf::Path::cat(p7019, hp7020);
              const zf::Path p7022 = zf::Path::cat(K2, p7021);
              const zf::S s7023 = zf::mat(st, zf::uni(zf::base(q6899), zf::single(st, p7022)));
              zf::S s6919;
              {
                zf::Acc acc6923(st);
                for (zf::Arcs it6920(st, t6916); it6920.next();) {
                  rt.tick();
                  const zf::Label h6921 = it6920.label;
                  const zf::S t6922 = it6920.target;
                  const zf::Path hp7024 = zf::Path::one(h6921);
                  zf::S s6925;
                  {
                    zf::Acc acc6929(st);
                    for (zf::Arcs it6926(st, t6922); it6926.next();) {
                      rt.tick();
                      const zf::Label h6927 = it6926.label;
                      const zf::S t6928 = it6926.target;
                      const zf::Path hp7025 = zf::Path::one(h6927);
                      const zf::Path p7026 = zf::Path::cat(hp7024, hp7025);
                      zf::S s6931;
                      {
                        zf::Acc acc6935(st);
                        for (zf::Arcs it6932(st, t6928); it6932.next();) {
                          rt.tick();
                          const zf::Label h6933 = it6932.label;
                          const zf::S t6934 = it6932.target;
                          const zf::Path hp7027 = zf::Path::one(h6933);
                          const zf::Path p7028 = zf::Path::cat(p7026, hp7027);
                          zf::S s6937;
                          {
                            zf::Acc acc6941(st);
                            for (zf::Arcs it6938(st, t6934); it6938.next();) {
                              rt.tick();
                              const zf::Label h6939 = it6938.label;
                              const zf::S t6940 = it6938.target;
                              const zf::Path hp7029 = zf::Path::one(h6939);
                              const zf::Path p7030 = zf::Path::cat(p7028, hp7029);
                              const zf::Path p7031 = zf::Path::cat(K3, p7030);
                              const zf::S s7032 = zf::mat(st, zf::uni(zf::base(s7023), zf::single(st, p7031)));
                              zf::S s6943;
                              {
                                zf::Acc acc6947(st);
                                for (zf::Arcs it6944(st, t6940); it6944.next();) {
                                  rt.tick();
                                  const zf::Label h6945 = it6944.label;
                                  const zf::S t6946 = it6944.target;
                                  const zf::Path hp7033 = zf::Path::one(h6945);
                                  zf::S s6949;
                                  {
                                    zf::Acc acc6953(st);
                                    for (zf::Arcs it6950(st, t6946); it6950.next();) {
                                      rt.tick();
                                      const zf::Label h6951 = it6950.label;
                                      const zf::S t6952 = it6950.target;
                                      const zf::Path hp7034 = zf::Path::one(h6951);
                                      const zf::Path p7035 = zf::Path::cat(hp7033, hp7034);
                                      zf::S s6955;
                                      {
                                        zf::Acc acc6959(st);
                                        for (zf::Arcs it6956(st, t6952); it6956.next();) {
                                          rt.tick();
                                          const zf::Label h6957 = it6956.label;
                                          const zf::S t6958 = it6956.target;
                                          const zf::Path hp7036 = zf::Path::one(h6957);
                                          const zf::Path p7037 = zf::Path::cat(p7035, hp7036);
                                          zf::S s6961;
                                          {
                                            zf::Acc acc6965(st);
                                            for (zf::Arcs it6962(st, t6958); it6962.next();) {
                                              rt.tick();
                                              const zf::Label h6963 = it6962.label;
                                              const zf::S t6964 = it6962.target;
                                              const zf::Path hp7038 = zf::Path::one(h6963);
                                              const zf::Path p7039 = zf::Path::cat(p7037, hp7038);
                                              const zf::Path p7040 = zf::Path::cat(K4, p7039);
                                              const zf::S s7041 = zf::mat(st, zf::uni(zf::base(s7032), zf::single(st, p7040)));
                                              zf::S s6967;
                                              {
                                                zf::Acc acc6971(st);
                                                for (zf::Arcs it6968(st, t6964); it6968.next();) {
                                                rt.tick();
                                                const zf::Label h6969 = it6968.label;
                                                const zf::S t6970 = it6968.target;
                                                const zf::Path hp7042 = zf::Path::one(h6969);
                                                zf::S s6973;
                                                {
                                                zf::Acc acc6977(st);
                                                for (zf::Arcs it6974(st, t6970); it6974.next();) {
                                                rt.tick();
                                                const zf::Label h6975 = it6974.label;
                                                const zf::S t6976 = it6974.target;
                                                const zf::Path hp7043 = zf::Path::one(h6975);
                                                const zf::Path p7044 = zf::Path::cat(hp7042, hp7043);
                                                zf::S s6979;
                                                {
                                                zf::Acc acc6983(st);
                                                for (zf::Arcs it6980(st, t6976); it6980.next();) {
                                                rt.tick();
                                                const zf::Label h6981 = it6980.label;
                                                const zf::S t6982 = it6980.target;
                                                const zf::Path hp7045 = zf::Path::one(h6981);
                                                const zf::Path p7046 = zf::Path::cat(p7044, hp7045);
                                                zf::S s6985;
                                                {
                                                zf::Acc acc6989(st);
                                                for (zf::Arcs it6986(st, t6982); it6986.next();) {
                                                rt.tick();
                                                const zf::Label h6987 = it6986.label;
                                                const zf::S t6988 = it6986.target;
                                                const zf::Path hp7047 = zf::Path::one(h6987);
                                                const zf::Path p7048 = zf::Path::cat(p7046, hp7047);
                                                const zf::Path p7049 = zf::Path::cat(K5, p7048);
                                                const zf::S s7050 = zf::mat(st, zf::uni(zf::base(s7041), zf::single(st, p7049)));
                                                zf::S s6991;
                                                {
                                                zf::Acc acc6995(st);
                                                for (zf::Arcs it6992(st, t6988); it6992.next();) {
                                                rt.tick();
                                                const zf::Label h6993 = it6992.label;
                                                const zf::S t6994 = it6992.target;
                                                const zf::Path hp7051 = zf::Path::one(h6993);
                                                zf::S s6997;
                                                {
                                                zf::Acc acc7001(st);
                                                for (zf::Arcs it6998(st, t6994); it6998.next();) {
                                                rt.tick();
                                                const zf::Label h6999 = it6998.label;
                                                const zf::S t7000 = it6998.target;
                                                const zf::Path hp7052 = zf::Path::one(h6999);
                                                const zf::Path p7053 = zf::Path::cat(hp7051, hp7052);
                                                zf::S s7003;
                                                {
                                                zf::Acc acc7007(st);
                                                for (zf::Arcs it7004(st, t7000); it7004.next();) {
                                                rt.tick();
                                                const zf::Label h7005 = it7004.label;
                                                const zf::S t7006 = it7004.target;
                                                const zf::Path hp7054 = zf::Path::one(h7005);
                                                const zf::Path p7055 = zf::Path::cat(p7053, hp7054);
                                                zf::S s7009;
                                                {
                                                zf::Acc acc7013(st);
                                                for (zf::Arcs it7010(st, t7006); it7010.next();) {
                                                rt.tick();
                                                const zf::Label h7011 = it7010.label;
                                                const zf::S t7012 = it7010.target;
                                                const zf::Path hp7056 = zf::Path::one(h7011);
                                                const zf::Path p7057 = zf::Path::cat(p7055, hp7056);
                                                const zf::Path p7058 = zf::Path::cat(K6, p7057);
                                                const zf::S s7059 = zf::mat(st, zf::uni(zf::base(s7050), zf::single(st, p7058)));
                                                const zf::S s7297 = f7061(rt, t7012, s7059);
                                                const zf::S r7014 = s7297;
                                                acc7013.add(r7014);
                                                }
                                                s7009 = acc7013.done();
                                                }
                                                const zf::S r7008 = s7009;
                                                acc7007.add(r7008);
                                                }
                                                s7003 = acc7007.done();
                                                }
                                                const zf::S r7002 = s7003;
                                                acc7001.add(r7002);
                                                }
                                                s6997 = acc7001.done();
                                                }
                                                const zf::S r6996 = s6997;
                                                acc6995.add(r6996);
                                                }
                                                s6991 = acc6995.done();
                                                }
                                                const zf::S r6990 = s6991;
                                                acc6989.add(r6990);
                                                }
                                                s6985 = acc6989.done();
                                                }
                                                const zf::S r6984 = s6985;
                                                acc6983.add(r6984);
                                                }
                                                s6979 = acc6983.done();
                                                }
                                                const zf::S r6978 = s6979;
                                                acc6977.add(r6978);
                                                }
                                                s6973 = acc6977.done();
                                                }
                                                const zf::S r6972 = s6973;
                                                acc6971.add(r6972);
                                                }
                                                s6967 = acc6971.done();
                                              }
                                              const zf::S r6966 = s6967;
                                              acc6965.add(r6966);
                                            }
                                            s6961 = acc6965.done();
                                          }
                                          const zf::S r6960 = s6961;
                                          acc6959.add(r6960);
                                        }
                                        s6955 = acc6959.done();
                                      }
                                      const zf::S r6954 = s6955;
                                      acc6953.add(r6954);
                                    }
                                    s6949 = acc6953.done();
                                  }
                                  const zf::S r6948 = s6949;
                                  acc6947.add(r6948);
                                }
                                s6943 = acc6947.done();
                              }
                              const zf::S r6942 = s6943;
                              acc6941.add(r6942);
                            }
                            s6937 = acc6941.done();
                          }
                          const zf::S r6936 = s6937;
                          acc6935.add(r6936);
                        }
                        s6931 = acc6935.done();
                      }
                      const zf::S r6930 = s6931;
                      acc6929.add(r6930);
                    }
                    s6925 = acc6929.done();
                  }
                  const zf::S r6924 = s6925;
                  acc6923.add(r6924);
                }
                s6919 = acc6923.done();
              }
              const zf::S r6918 = s6919;
              acc6917.add(r6918);
            }
            s6913 = acc6917.done();
          }
          const zf::S r6912 = s6913;
          acc6911.add(r6912);
        }
        s6907 = acc6911.done();
      }
      const zf::S r6906 = s6907;
      acc6905.add(r6906);
    }
    s6901 = acc6905.done();
  }
  return s6901;
}
static zf::S f7728(zf::Rt& rt, zf::S q7684, const zf::Path& q7690, zf::S q7727) {
  zf::Store& st = rt.st;
  zf::S s7729;
  {
    zf::Acc acc7733(st);
    for (zf::Arcs it7730(st, q7684); it7730.next();) {
      rt.tick();
      const zf::Label h7731 = it7730.label;
      const zf::S t7732 = it7730.target;
      const zf::Path hp7792 = zf::Path::one(h7731);
      const zf::Path p7793 = zf::Path::cat(q7690, hp7792);
      const zf::Path p7794 = zf::Path::cat(K11, p7793);
      const zf::S s7795 = zf::mat(st, zf::uni(zf::base(q7727), zf::single(st, p7794)));
      zf::S s7735;
      {
        zf::Acc acc7739(st);
        for (zf::Arcs it7736(st, t7732); it7736.next();) {
          rt.tick();
          const zf::Label h7737 = it7736.label;
          const zf::S t7738 = it7736.target;
          const zf::Path hp7796 = zf::Path::one(h7737);
          zf::S s7741;
          {
            zf::Acc acc7745(st);
            for (zf::Arcs it7742(st, t7738); it7742.next();) {
              rt.tick();
              const zf::Label h7743 = it7742.label;
              const zf::S t7744 = it7742.target;
              const zf::Path hp7797 = zf::Path::one(h7743);
              const zf::Path p7798 = zf::Path::cat(hp7796, hp7797);
              zf::S s7747;
              {
                zf::Acc acc7751(st);
                for (zf::Arcs it7748(st, t7744); it7748.next();) {
                  rt.tick();
                  const zf::Label h7749 = it7748.label;
                  const zf::S t7750 = it7748.target;
                  const zf::Path hp7799 = zf::Path::one(h7749);
                  const zf::Path p7800 = zf::Path::cat(p7798, hp7799);
                  zf::S s7753;
                  {
                    zf::Acc acc7757(st);
                    for (zf::Arcs it7754(st, t7750); it7754.next();) {
                      rt.tick();
                      const zf::Label h7755 = it7754.label;
                      const zf::S t7756 = it7754.target;
                      zf::S s7759;
                      {
                        zf::Acc acc7763(st);
                        for (zf::Arcs it7760(st, t7756); it7760.next();) {
                          rt.tick();
                          const zf::Label h7761 = it7760.label;
                          const zf::S t7762 = it7760.target;
                          const zf::Path hp7783 = zf::Path::one(h7761);
                          zf::S s7765;
                          {
                            zf::Acc acc7769(st);
                            for (zf::Arcs it7766(st, t7762); it7766.next();) {
                              rt.tick();
                              const zf::Label h7767 = it7766.label;
                              const zf::S t7768 = it7766.target;
                              const zf::Path hp7784 = zf::Path::one(h7767);
                              const zf::Path p7785 = zf::Path::cat(hp7783, hp7784);
                              zf::S s7771;
                              {
                                zf::Acc acc7775(st);
                                for (zf::Arcs it7772(st, t7768); it7772.next();) {
                                  rt.tick();
                                  const zf::Label h7773 = it7772.label;
                                  const zf::S t7774 = it7772.target;
                                  const zf::Path hp7786 = zf::Path::one(h7773);
                                  const zf::Path p7787 = zf::Path::cat(p7785, hp7786);
                                  zf::S s7777;
                                  {
                                    zf::Acc acc7781(st);
                                    for (zf::Arcs it7778(st, t7774); it7778.next();) {
                                      rt.tick();
                                      const zf::Label h7779 = it7778.label;
                                      const zf::S t7780 = it7778.target;
                                      const zf::Path hp7788 = zf::Path::one(h7779);
                                      const zf::Path p7789 = zf::Path::cat(p7787, hp7788);
                                      const zf::Path p7790 = zf::Path::cat(K13, p7789);
                                      const zf::S r7782 = zf::mat(st, zf::single(st, p7790));
                                      acc7781.add(r7782);
                                    }
                                    s7777 = acc7781.done();
                                  }
                                  const zf::S r7776 = s7777;
                                  acc7775.add(r7776);
                                }
                                s7771 = acc7775.done();
                              }
                              const zf::S r7770 = s7771;
                              acc7769.add(r7770);
                            }
                            s7765 = acc7769.done();
                          }
                          const zf::S r7764 = s7765;
                          acc7763.add(r7764);
                        }
                        s7759 = acc7763.done();
                      }
                      const zf::Path hp7801 = zf::Path::one(h7755);
                      zf::S s7791 = zf::kEmpty;
                      if (zf::has_groups(st, t7756)) {
                        const zf::Path p7802 = zf::Path::cat(p7800, hp7801);
                        const zf::Path p7803 = zf::Path::cat(K14, p7802);
                        s7791 = zf::mat(st, zf::uni(zf::base(s7795), zf::single(st, p7803)));
                      }
                      const zf::S r7758 = zf::mat(st, zf::uni(zf::base(s7759), zf::base(s7791)));
                      acc7757.add(r7758);
                    }
                    s7753 = acc7757.done();
                  }
                  const zf::S r7752 = s7753;
                  acc7751.add(r7752);
                }
                s7747 = acc7751.done();
              }
              const zf::S r7746 = s7747;
              acc7745.add(r7746);
            }
            s7741 = acc7745.done();
          }
          const zf::S r7740 = s7741;
          acc7739.add(r7740);
        }
        s7735 = acc7739.done();
      }
      const zf::S r7734 = s7735;
      acc7733.add(r7734);
    }
    s7729 = acc7733.done();
  }
  return s7729;
}
static zf::S f7569(zf::Rt& rt, zf::S q7523, zf::S q7568) {
  zf::Store& st = rt.st;
  zf::S s7570;
  {
    zf::Acc acc7574(st);
    for (zf::Arcs it7571(st, q7523); it7571.next();) {
      rt.tick();
      const zf::Label h7572 = it7571.label;
      const zf::S t7573 = it7571.target;
      const zf::Path hp7691 = zf::Path::one(h7572);
      zf::S s7576;
      {
        zf::Acc acc7580(st);
        for (zf::Arcs it7577(st, t7573); it7577.next();) {
          rt.tick();
          const zf::Label h7578 = it7577.label;
          const zf::S t7579 = it7577.target;
          const zf::Path hp7692 = zf::Path::one(h7578);
          const zf::Path p7693 = zf::Path::cat(hp7691, hp7692);
          zf::S s7582;
          {
            zf::Acc acc7586(st);
            for (zf::Arcs it7583(st, t7579); it7583.next();) {
              rt.tick();
              const zf::Label h7584 = it7583.label;
              const zf::S t7585 = it7583.target;
              const zf::Path hp7694 = zf::Path::one(h7584);
              const zf::Path p7695 = zf::Path::cat(p7693, hp7694);
              zf::S s7588;
              {
                zf::Acc acc7592(st);
                for (zf::Arcs it7589(st, t7585); it7589.next();) {
                  rt.tick();
                  const zf::Label h7590 = it7589.label;
                  const zf::S t7591 = it7589.target;
                  const zf::Path hp7696 = zf::Path::one(h7590);
                  const zf::Path p7697 = zf::Path::cat(p7695, hp7696);
                  const zf::Path p7698 = zf::Path::cat(K7, p7697);
                  const zf::S s7699 = zf::mat(st, zf::uni(zf::base(q7568), zf::single(st, p7698)));
                  zf::S s7594;
                  {
                    zf::Acc acc7598(st);
                    for (zf::Arcs it7595(st, t7591); it7595.next();) {
                      rt.tick();
                      const zf::Label h7596 = it7595.label;
                      const zf::S t7597 = it7595.target;
                      const zf::Path hp7700 = zf::Path::one(h7596);
                      zf::S s7600;
                      {
                        zf::Acc acc7604(st);
                        for (zf::Arcs it7601(st, t7597); it7601.next();) {
                          rt.tick();
                          const zf::Label h7602 = it7601.label;
                          const zf::S t7603 = it7601.target;
                          const zf::Path hp7701 = zf::Path::one(h7602);
                          const zf::Path p7702 = zf::Path::cat(hp7700, hp7701);
                          zf::S s7606;
                          {
                            zf::Acc acc7610(st);
                            for (zf::Arcs it7607(st, t7603); it7607.next();) {
                              rt.tick();
                              const zf::Label h7608 = it7607.label;
                              const zf::S t7609 = it7607.target;
                              const zf::Path hp7703 = zf::Path::one(h7608);
                              const zf::Path p7704 = zf::Path::cat(p7702, hp7703);
                              zf::S s7612;
                              {
                                zf::Acc acc7616(st);
                                for (zf::Arcs it7613(st, t7609); it7613.next();) {
                                  rt.tick();
                                  const zf::Label h7614 = it7613.label;
                                  const zf::S t7615 = it7613.target;
                                  const zf::Path hp7705 = zf::Path::one(h7614);
                                  const zf::Path p7706 = zf::Path::cat(p7704, hp7705);
                                  const zf::Path p7707 = zf::Path::cat(K8, p7706);
                                  const zf::S s7708 = zf::mat(st, zf::uni(zf::base(s7699), zf::single(st, p7707)));
                                  zf::S s7618;
                                  {
                                    zf::Acc acc7622(st);
                                    for (zf::Arcs it7619(st, t7615); it7619.next();) {
                                      rt.tick();
                                      const zf::Label h7620 = it7619.label;
                                      const zf::S t7621 = it7619.target;
                                      const zf::Path hp7709 = zf::Path::one(h7620);
                                      zf::S s7624;
                                      {
                                        zf::Acc acc7628(st);
                                        for (zf::Arcs it7625(st, t7621); it7625.next();) {
                                          rt.tick();
                                          const zf::Label h7626 = it7625.label;
                                          const zf::S t7627 = it7625.target;
                                          const zf::Path hp7710 = zf::Path::one(h7626);
                                          const zf::Path p7711 = zf::Path::cat(hp7709, hp7710);
                                          zf::S s7630;
                                          {
                                            zf::Acc acc7634(st);
                                            for (zf::Arcs it7631(st, t7627); it7631.next();) {
                                              rt.tick();
                                              const zf::Label h7632 = it7631.label;
                                              const zf::S t7633 = it7631.target;
                                              const zf::Path hp7712 = zf::Path::one(h7632);
                                              const zf::Path p7713 = zf::Path::cat(p7711, hp7712);
                                              zf::S s7636;
                                              {
                                                zf::Acc acc7640(st);
                                                for (zf::Arcs it7637(st, t7633); it7637.next();) {
                                                rt.tick();
                                                const zf::Label h7638 = it7637.label;
                                                const zf::S t7639 = it7637.target;
                                                const zf::Path hp7714 = zf::Path::one(h7638);
                                                const zf::Path p7715 = zf::Path::cat(p7713, hp7714);
                                                const zf::Path p7716 = zf::Path::cat(K9, p7715);
                                                const zf::S s7717 = zf::mat(st, zf::uni(zf::base(s7708), zf::single(st, p7716)));
                                                zf::S s7642;
                                                {
                                                zf::Acc acc7646(st);
                                                for (zf::Arcs it7643(st, t7639); it7643.next();) {
                                                rt.tick();
                                                const zf::Label h7644 = it7643.label;
                                                const zf::S t7645 = it7643.target;
                                                const zf::Path hp7718 = zf::Path::one(h7644);
                                                zf::S s7648;
                                                {
                                                zf::Acc acc7652(st);
                                                for (zf::Arcs it7649(st, t7645); it7649.next();) {
                                                rt.tick();
                                                const zf::Label h7650 = it7649.label;
                                                const zf::S t7651 = it7649.target;
                                                const zf::Path hp7719 = zf::Path::one(h7650);
                                                const zf::Path p7720 = zf::Path::cat(hp7718, hp7719);
                                                zf::S s7654;
                                                {
                                                zf::Acc acc7658(st);
                                                for (zf::Arcs it7655(st, t7651); it7655.next();) {
                                                rt.tick();
                                                const zf::Label h7656 = it7655.label;
                                                const zf::S t7657 = it7655.target;
                                                const zf::Path hp7721 = zf::Path::one(h7656);
                                                const zf::Path p7722 = zf::Path::cat(p7720, hp7721);
                                                zf::S s7660;
                                                {
                                                zf::Acc acc7664(st);
                                                for (zf::Arcs it7661(st, t7657); it7661.next();) {
                                                rt.tick();
                                                const zf::Label h7662 = it7661.label;
                                                const zf::S t7663 = it7661.target;
                                                const zf::Path hp7723 = zf::Path::one(h7662);
                                                const zf::Path p7724 = zf::Path::cat(p7722, hp7723);
                                                const zf::Path p7725 = zf::Path::cat(K10, p7724);
                                                const zf::S s7726 = zf::mat(st, zf::uni(zf::base(s7717), zf::single(st, p7725)));
                                                zf::S s7666;
                                                {
                                                zf::Acc acc7670(st);
                                                for (zf::Arcs it7667(st, t7663); it7667.next();) {
                                                rt.tick();
                                                const zf::Label h7668 = it7667.label;
                                                const zf::S t7669 = it7667.target;
                                                const zf::Path hp7685 = zf::Path::one(h7668);
                                                zf::S s7672;
                                                {
                                                zf::Acc acc7676(st);
                                                for (zf::Arcs it7673(st, t7669); it7673.next();) {
                                                rt.tick();
                                                const zf::Label h7674 = it7673.label;
                                                const zf::S t7675 = it7673.target;
                                                const zf::Path hp7686 = zf::Path::one(h7674);
                                                const zf::Path p7687 = zf::Path::cat(hp7685, hp7686);
                                                zf::S s7678;
                                                {
                                                zf::Acc acc7682(st);
                                                for (zf::Arcs it7679(st, t7675); it7679.next();) {
                                                rt.tick();
                                                const zf::Label h7680 = it7679.label;
                                                const zf::S t7681 = it7679.target;
                                                const zf::Path hp7688 = zf::Path::one(h7680);
                                                const zf::Path p7689 = zf::Path::cat(p7687, hp7688);
                                                const zf::S s7804 = f7728(rt, t7681, p7689, s7726);
                                                const zf::S r7683 = s7804;
                                                acc7682.add(r7683);
                                                }
                                                s7678 = acc7682.done();
                                                }
                                                const zf::S r7677 = s7678;
                                                acc7676.add(r7677);
                                                }
                                                s7672 = acc7676.done();
                                                }
                                                const zf::S r7671 = s7672;
                                                acc7670.add(r7671);
                                                }
                                                s7666 = acc7670.done();
                                                }
                                                const zf::S r7665 = s7666;
                                                acc7664.add(r7665);
                                                }
                                                s7660 = acc7664.done();
                                                }
                                                const zf::S r7659 = s7660;
                                                acc7658.add(r7659);
                                                }
                                                s7654 = acc7658.done();
                                                }
                                                const zf::S r7653 = s7654;
                                                acc7652.add(r7653);
                                                }
                                                s7648 = acc7652.done();
                                                }
                                                const zf::S r7647 = s7648;
                                                acc7646.add(r7647);
                                                }
                                                s7642 = acc7646.done();
                                                }
                                                const zf::S r7641 = s7642;
                                                acc7640.add(r7641);
                                                }
                                                s7636 = acc7640.done();
                                              }
                                              const zf::S r7635 = s7636;
                                              acc7634.add(r7635);
                                            }
                                            s7630 = acc7634.done();
                                          }
                                          const zf::S r7629 = s7630;
                                          acc7628.add(r7629);
                                        }
                                        s7624 = acc7628.done();
                                      }
                                      const zf::S r7623 = s7624;
                                      acc7622.add(r7623);
                                    }
                                    s7618 = acc7622.done();
                                  }
                                  const zf::S r7617 = s7618;
                                  acc7616.add(r7617);
                                }
                                s7612 = acc7616.done();
                              }
                              const zf::S r7611 = s7612;
                              acc7610.add(r7611);
                            }
                            s7606 = acc7610.done();
                          }
                          const zf::S r7605 = s7606;
                          acc7604.add(r7605);
                        }
                        s7600 = acc7604.done();
                      }
                      const zf::S r7599 = s7600;
                      acc7598.add(r7599);
                    }
                    s7594 = acc7598.done();
                  }
                  const zf::S r7593 = s7594;
                  acc7592.add(r7593);
                }
                s7588 = acc7592.done();
              }
              const zf::S r7587 = s7588;
              acc7586.add(r7587);
            }
            s7582 = acc7586.done();
          }
          const zf::S r7581 = s7582;
          acc7580.add(r7581);
        }
        s7576 = acc7580.done();
      }
      const zf::S r7575 = s7576;
      acc7574.add(r7575);
    }
    s7570 = acc7574.done();
  }
  return s7570;
}
static zf::S f7408(zf::Rt& rt, zf::S q7377, const zf::Path& q7379, zf::S q7407) {
  zf::Store& st = rt.st;
  zf::S s7409;
  {
    zf::Acc acc7413(st);
    for (zf::Arcs it7410(st, q7377); it7410.next();) {
      rt.tick();
      const zf::Label h7411 = it7410.label;
      const zf::S t7412 = it7410.target;
      const zf::Path hp7524 = zf::Path::one(h7411);
      const zf::Path p7525 = zf::Path::cat(q7379, hp7524);
      zf::S s7415;
      {
        zf::Acc acc7419(st);
        for (zf::Arcs it7416(st, t7412); it7416.next();) {
          rt.tick();
          const zf::Label h7417 = it7416.label;
          const zf::S t7418 = it7416.target;
          const zf::Path hp7526 = zf::Path::one(h7417);
          const zf::Path p7527 = zf::Path::cat(p7525, hp7526);
          zf::S s7421;
          {
            zf::Acc acc7425(st);
            for (zf::Arcs it7422(st, t7418); it7422.next();) {
              rt.tick();
              const zf::Label h7423 = it7422.label;
              const zf::S t7424 = it7422.target;
              const zf::Path hp7528 = zf::Path::one(h7423);
              const zf::Path p7529 = zf::Path::cat(p7527, hp7528);
              const zf::Path p7530 = zf::Path::cat(K2, p7529);
              const zf::S s7531 = zf::mat(st, zf::uni(zf::base(q7407), zf::single(st, p7530)));
              zf::S s7427;
              {
                zf::Acc acc7431(st);
                for (zf::Arcs it7428(st, t7424); it7428.next();) {
                  rt.tick();
                  const zf::Label h7429 = it7428.label;
                  const zf::S t7430 = it7428.target;
                  const zf::Path hp7532 = zf::Path::one(h7429);
                  zf::S s7433;
                  {
                    zf::Acc acc7437(st);
                    for (zf::Arcs it7434(st, t7430); it7434.next();) {
                      rt.tick();
                      const zf::Label h7435 = it7434.label;
                      const zf::S t7436 = it7434.target;
                      const zf::Path hp7533 = zf::Path::one(h7435);
                      const zf::Path p7534 = zf::Path::cat(hp7532, hp7533);
                      zf::S s7439;
                      {
                        zf::Acc acc7443(st);
                        for (zf::Arcs it7440(st, t7436); it7440.next();) {
                          rt.tick();
                          const zf::Label h7441 = it7440.label;
                          const zf::S t7442 = it7440.target;
                          const zf::Path hp7535 = zf::Path::one(h7441);
                          const zf::Path p7536 = zf::Path::cat(p7534, hp7535);
                          zf::S s7445;
                          {
                            zf::Acc acc7449(st);
                            for (zf::Arcs it7446(st, t7442); it7446.next();) {
                              rt.tick();
                              const zf::Label h7447 = it7446.label;
                              const zf::S t7448 = it7446.target;
                              const zf::Path hp7537 = zf::Path::one(h7447);
                              const zf::Path p7538 = zf::Path::cat(p7536, hp7537);
                              const zf::Path p7539 = zf::Path::cat(K3, p7538);
                              const zf::S s7540 = zf::mat(st, zf::uni(zf::base(s7531), zf::single(st, p7539)));
                              zf::S s7451;
                              {
                                zf::Acc acc7455(st);
                                for (zf::Arcs it7452(st, t7448); it7452.next();) {
                                  rt.tick();
                                  const zf::Label h7453 = it7452.label;
                                  const zf::S t7454 = it7452.target;
                                  const zf::Path hp7541 = zf::Path::one(h7453);
                                  zf::S s7457;
                                  {
                                    zf::Acc acc7461(st);
                                    for (zf::Arcs it7458(st, t7454); it7458.next();) {
                                      rt.tick();
                                      const zf::Label h7459 = it7458.label;
                                      const zf::S t7460 = it7458.target;
                                      const zf::Path hp7542 = zf::Path::one(h7459);
                                      const zf::Path p7543 = zf::Path::cat(hp7541, hp7542);
                                      zf::S s7463;
                                      {
                                        zf::Acc acc7467(st);
                                        for (zf::Arcs it7464(st, t7460); it7464.next();) {
                                          rt.tick();
                                          const zf::Label h7465 = it7464.label;
                                          const zf::S t7466 = it7464.target;
                                          const zf::Path hp7544 = zf::Path::one(h7465);
                                          const zf::Path p7545 = zf::Path::cat(p7543, hp7544);
                                          zf::S s7469;
                                          {
                                            zf::Acc acc7473(st);
                                            for (zf::Arcs it7470(st, t7466); it7470.next();) {
                                              rt.tick();
                                              const zf::Label h7471 = it7470.label;
                                              const zf::S t7472 = it7470.target;
                                              const zf::Path hp7546 = zf::Path::one(h7471);
                                              const zf::Path p7547 = zf::Path::cat(p7545, hp7546);
                                              const zf::Path p7548 = zf::Path::cat(K4, p7547);
                                              const zf::S s7549 = zf::mat(st, zf::uni(zf::base(s7540), zf::single(st, p7548)));
                                              zf::S s7475;
                                              {
                                                zf::Acc acc7479(st);
                                                for (zf::Arcs it7476(st, t7472); it7476.next();) {
                                                rt.tick();
                                                const zf::Label h7477 = it7476.label;
                                                const zf::S t7478 = it7476.target;
                                                const zf::Path hp7550 = zf::Path::one(h7477);
                                                zf::S s7481;
                                                {
                                                zf::Acc acc7485(st);
                                                for (zf::Arcs it7482(st, t7478); it7482.next();) {
                                                rt.tick();
                                                const zf::Label h7483 = it7482.label;
                                                const zf::S t7484 = it7482.target;
                                                const zf::Path hp7551 = zf::Path::one(h7483);
                                                const zf::Path p7552 = zf::Path::cat(hp7550, hp7551);
                                                zf::S s7487;
                                                {
                                                zf::Acc acc7491(st);
                                                for (zf::Arcs it7488(st, t7484); it7488.next();) {
                                                rt.tick();
                                                const zf::Label h7489 = it7488.label;
                                                const zf::S t7490 = it7488.target;
                                                const zf::Path hp7553 = zf::Path::one(h7489);
                                                const zf::Path p7554 = zf::Path::cat(p7552, hp7553);
                                                zf::S s7493;
                                                {
                                                zf::Acc acc7497(st);
                                                for (zf::Arcs it7494(st, t7490); it7494.next();) {
                                                rt.tick();
                                                const zf::Label h7495 = it7494.label;
                                                const zf::S t7496 = it7494.target;
                                                const zf::Path hp7555 = zf::Path::one(h7495);
                                                const zf::Path p7556 = zf::Path::cat(p7554, hp7555);
                                                const zf::Path p7557 = zf::Path::cat(K5, p7556);
                                                const zf::S s7558 = zf::mat(st, zf::uni(zf::base(s7549), zf::single(st, p7557)));
                                                zf::S s7499;
                                                {
                                                zf::Acc acc7503(st);
                                                for (zf::Arcs it7500(st, t7496); it7500.next();) {
                                                rt.tick();
                                                const zf::Label h7501 = it7500.label;
                                                const zf::S t7502 = it7500.target;
                                                const zf::Path hp7559 = zf::Path::one(h7501);
                                                zf::S s7505;
                                                {
                                                zf::Acc acc7509(st);
                                                for (zf::Arcs it7506(st, t7502); it7506.next();) {
                                                rt.tick();
                                                const zf::Label h7507 = it7506.label;
                                                const zf::S t7508 = it7506.target;
                                                const zf::Path hp7560 = zf::Path::one(h7507);
                                                const zf::Path p7561 = zf::Path::cat(hp7559, hp7560);
                                                zf::S s7511;
                                                {
                                                zf::Acc acc7515(st);
                                                for (zf::Arcs it7512(st, t7508); it7512.next();) {
                                                rt.tick();
                                                const zf::Label h7513 = it7512.label;
                                                const zf::S t7514 = it7512.target;
                                                const zf::Path hp7562 = zf::Path::one(h7513);
                                                const zf::Path p7563 = zf::Path::cat(p7561, hp7562);
                                                zf::S s7517;
                                                {
                                                zf::Acc acc7521(st);
                                                for (zf::Arcs it7518(st, t7514); it7518.next();) {
                                                rt.tick();
                                                const zf::Label h7519 = it7518.label;
                                                const zf::S t7520 = it7518.target;
                                                const zf::Path hp7564 = zf::Path::one(h7519);
                                                const zf::Path p7565 = zf::Path::cat(p7563, hp7564);
                                                const zf::Path p7566 = zf::Path::cat(K6, p7565);
                                                const zf::S s7567 = zf::mat(st, zf::uni(zf::base(s7558), zf::single(st, p7566)));
                                                const zf::S s7805 = f7569(rt, t7520, s7567);
                                                const zf::S r7522 = s7805;
                                                acc7521.add(r7522);
                                                }
                                                s7517 = acc7521.done();
                                                }
                                                const zf::S r7516 = s7517;
                                                acc7515.add(r7516);
                                                }
                                                s7511 = acc7515.done();
                                                }
                                                const zf::S r7510 = s7511;
                                                acc7509.add(r7510);
                                                }
                                                s7505 = acc7509.done();
                                                }
                                                const zf::S r7504 = s7505;
                                                acc7503.add(r7504);
                                                }
                                                s7499 = acc7503.done();
                                                }
                                                const zf::S r7498 = s7499;
                                                acc7497.add(r7498);
                                                }
                                                s7493 = acc7497.done();
                                                }
                                                const zf::S r7492 = s7493;
                                                acc7491.add(r7492);
                                                }
                                                s7487 = acc7491.done();
                                                }
                                                const zf::S r7486 = s7487;
                                                acc7485.add(r7486);
                                                }
                                                s7481 = acc7485.done();
                                                }
                                                const zf::S r7480 = s7481;
                                                acc7479.add(r7480);
                                                }
                                                s7475 = acc7479.done();
                                              }
                                              const zf::S r7474 = s7475;
                                              acc7473.add(r7474);
                                            }
                                            s7469 = acc7473.done();
                                          }
                                          const zf::S r7468 = s7469;
                                          acc7467.add(r7468);
                                        }
                                        s7463 = acc7467.done();
                                      }
                                      const zf::S r7462 = s7463;
                                      acc7461.add(r7462);
                                    }
                                    s7457 = acc7461.done();
                                  }
                                  const zf::S r7456 = s7457;
                                  acc7455.add(r7456);
                                }
                                s7451 = acc7455.done();
                              }
                              const zf::S r7450 = s7451;
                              acc7449.add(r7450);
                            }
                            s7445 = acc7449.done();
                          }
                          const zf::S r7444 = s7445;
                          acc7443.add(r7444);
                        }
                        s7439 = acc7443.done();
                      }
                      const zf::S r7438 = s7439;
                      acc7437.add(r7438);
                    }
                    s7433 = acc7437.done();
                  }
                  const zf::S r7432 = s7433;
                  acc7431.add(r7432);
                }
                s7427 = acc7431.done();
              }
              const zf::S r7426 = s7427;
              acc7425.add(r7426);
            }
            s7421 = acc7425.done();
          }
          const zf::S r7420 = s7421;
          acc7419.add(r7420);
        }
        s7415 = acc7419.done();
      }
      const zf::S r7414 = s7415;
      acc7413.add(r7414);
    }
    s7409 = acc7413.done();
  }
  return s7409;
}
static zf::S f8236(zf::Rt& rt, zf::S q8192, const zf::Path& q8198, zf::S q8235) {
  zf::Store& st = rt.st;
  zf::S s8237;
  {
    zf::Acc acc8241(st);
    for (zf::Arcs it8238(st, q8192); it8238.next();) {
      rt.tick();
      const zf::Label h8239 = it8238.label;
      const zf::S t8240 = it8238.target;
      const zf::Path hp8300 = zf::Path::one(h8239);
      const zf::Path p8301 = zf::Path::cat(q8198, hp8300);
      const zf::Path p8302 = zf::Path::cat(K11, p8301);
      const zf::S s8303 = zf::mat(st, zf::uni(zf::base(q8235), zf::single(st, p8302)));
      zf::S s8243;
      {
        zf::Acc acc8247(st);
        for (zf::Arcs it8244(st, t8240); it8244.next();) {
          rt.tick();
          const zf::Label h8245 = it8244.label;
          const zf::S t8246 = it8244.target;
          const zf::Path hp8304 = zf::Path::one(h8245);
          zf::S s8249;
          {
            zf::Acc acc8253(st);
            for (zf::Arcs it8250(st, t8246); it8250.next();) {
              rt.tick();
              const zf::Label h8251 = it8250.label;
              const zf::S t8252 = it8250.target;
              const zf::Path hp8305 = zf::Path::one(h8251);
              const zf::Path p8306 = zf::Path::cat(hp8304, hp8305);
              zf::S s8255;
              {
                zf::Acc acc8259(st);
                for (zf::Arcs it8256(st, t8252); it8256.next();) {
                  rt.tick();
                  const zf::Label h8257 = it8256.label;
                  const zf::S t8258 = it8256.target;
                  const zf::Path hp8307 = zf::Path::one(h8257);
                  const zf::Path p8308 = zf::Path::cat(p8306, hp8307);
                  zf::S s8261;
                  {
                    zf::Acc acc8265(st);
                    for (zf::Arcs it8262(st, t8258); it8262.next();) {
                      rt.tick();
                      const zf::Label h8263 = it8262.label;
                      const zf::S t8264 = it8262.target;
                      zf::S s8267;
                      {
                        zf::Acc acc8271(st);
                        for (zf::Arcs it8268(st, t8264); it8268.next();) {
                          rt.tick();
                          const zf::Label h8269 = it8268.label;
                          const zf::S t8270 = it8268.target;
                          const zf::Path hp8291 = zf::Path::one(h8269);
                          zf::S s8273;
                          {
                            zf::Acc acc8277(st);
                            for (zf::Arcs it8274(st, t8270); it8274.next();) {
                              rt.tick();
                              const zf::Label h8275 = it8274.label;
                              const zf::S t8276 = it8274.target;
                              const zf::Path hp8292 = zf::Path::one(h8275);
                              const zf::Path p8293 = zf::Path::cat(hp8291, hp8292);
                              zf::S s8279;
                              {
                                zf::Acc acc8283(st);
                                for (zf::Arcs it8280(st, t8276); it8280.next();) {
                                  rt.tick();
                                  const zf::Label h8281 = it8280.label;
                                  const zf::S t8282 = it8280.target;
                                  const zf::Path hp8294 = zf::Path::one(h8281);
                                  const zf::Path p8295 = zf::Path::cat(p8293, hp8294);
                                  zf::S s8285;
                                  {
                                    zf::Acc acc8289(st);
                                    for (zf::Arcs it8286(st, t8282); it8286.next();) {
                                      rt.tick();
                                      const zf::Label h8287 = it8286.label;
                                      const zf::S t8288 = it8286.target;
                                      const zf::Path hp8296 = zf::Path::one(h8287);
                                      const zf::Path p8297 = zf::Path::cat(p8295, hp8296);
                                      const zf::Path p8298 = zf::Path::cat(K13, p8297);
                                      const zf::S r8290 = zf::mat(st, zf::single(st, p8298));
                                      acc8289.add(r8290);
                                    }
                                    s8285 = acc8289.done();
                                  }
                                  const zf::S r8284 = s8285;
                                  acc8283.add(r8284);
                                }
                                s8279 = acc8283.done();
                              }
                              const zf::S r8278 = s8279;
                              acc8277.add(r8278);
                            }
                            s8273 = acc8277.done();
                          }
                          const zf::S r8272 = s8273;
                          acc8271.add(r8272);
                        }
                        s8267 = acc8271.done();
                      }
                      const zf::Path hp8309 = zf::Path::one(h8263);
                      zf::S s8299 = zf::kEmpty;
                      if (zf::has_groups(st, t8264)) {
                        const zf::Path p8310 = zf::Path::cat(p8308, hp8309);
                        const zf::Path p8311 = zf::Path::cat(K12, p8310);
                        s8299 = zf::mat(st, zf::uni(zf::base(s8303), zf::single(st, p8311)));
                      }
                      const zf::S r8266 = zf::mat(st, zf::uni(zf::base(s8267), zf::base(s8299)));
                      acc8265.add(r8266);
                    }
                    s8261 = acc8265.done();
                  }
                  const zf::S r8260 = s8261;
                  acc8259.add(r8260);
                }
                s8255 = acc8259.done();
              }
              const zf::S r8254 = s8255;
              acc8253.add(r8254);
            }
            s8249 = acc8253.done();
          }
          const zf::S r8248 = s8249;
          acc8247.add(r8248);
        }
        s8243 = acc8247.done();
      }
      const zf::S r8242 = s8243;
      acc8241.add(r8242);
    }
    s8237 = acc8241.done();
  }
  return s8237;
}
static zf::S f8077(zf::Rt& rt, zf::S q8031, zf::S q8076) {
  zf::Store& st = rt.st;
  zf::S s8078;
  {
    zf::Acc acc8082(st);
    for (zf::Arcs it8079(st, q8031); it8079.next();) {
      rt.tick();
      const zf::Label h8080 = it8079.label;
      const zf::S t8081 = it8079.target;
      const zf::Path hp8199 = zf::Path::one(h8080);
      zf::S s8084;
      {
        zf::Acc acc8088(st);
        for (zf::Arcs it8085(st, t8081); it8085.next();) {
          rt.tick();
          const zf::Label h8086 = it8085.label;
          const zf::S t8087 = it8085.target;
          const zf::Path hp8200 = zf::Path::one(h8086);
          const zf::Path p8201 = zf::Path::cat(hp8199, hp8200);
          zf::S s8090;
          {
            zf::Acc acc8094(st);
            for (zf::Arcs it8091(st, t8087); it8091.next();) {
              rt.tick();
              const zf::Label h8092 = it8091.label;
              const zf::S t8093 = it8091.target;
              const zf::Path hp8202 = zf::Path::one(h8092);
              const zf::Path p8203 = zf::Path::cat(p8201, hp8202);
              zf::S s8096;
              {
                zf::Acc acc8100(st);
                for (zf::Arcs it8097(st, t8093); it8097.next();) {
                  rt.tick();
                  const zf::Label h8098 = it8097.label;
                  const zf::S t8099 = it8097.target;
                  const zf::Path hp8204 = zf::Path::one(h8098);
                  const zf::Path p8205 = zf::Path::cat(p8203, hp8204);
                  const zf::Path p8206 = zf::Path::cat(K7, p8205);
                  const zf::S s8207 = zf::mat(st, zf::uni(zf::base(q8076), zf::single(st, p8206)));
                  zf::S s8102;
                  {
                    zf::Acc acc8106(st);
                    for (zf::Arcs it8103(st, t8099); it8103.next();) {
                      rt.tick();
                      const zf::Label h8104 = it8103.label;
                      const zf::S t8105 = it8103.target;
                      const zf::Path hp8208 = zf::Path::one(h8104);
                      zf::S s8108;
                      {
                        zf::Acc acc8112(st);
                        for (zf::Arcs it8109(st, t8105); it8109.next();) {
                          rt.tick();
                          const zf::Label h8110 = it8109.label;
                          const zf::S t8111 = it8109.target;
                          const zf::Path hp8209 = zf::Path::one(h8110);
                          const zf::Path p8210 = zf::Path::cat(hp8208, hp8209);
                          zf::S s8114;
                          {
                            zf::Acc acc8118(st);
                            for (zf::Arcs it8115(st, t8111); it8115.next();) {
                              rt.tick();
                              const zf::Label h8116 = it8115.label;
                              const zf::S t8117 = it8115.target;
                              const zf::Path hp8211 = zf::Path::one(h8116);
                              const zf::Path p8212 = zf::Path::cat(p8210, hp8211);
                              zf::S s8120;
                              {
                                zf::Acc acc8124(st);
                                for (zf::Arcs it8121(st, t8117); it8121.next();) {
                                  rt.tick();
                                  const zf::Label h8122 = it8121.label;
                                  const zf::S t8123 = it8121.target;
                                  const zf::Path hp8213 = zf::Path::one(h8122);
                                  const zf::Path p8214 = zf::Path::cat(p8212, hp8213);
                                  const zf::Path p8215 = zf::Path::cat(K8, p8214);
                                  const zf::S s8216 = zf::mat(st, zf::uni(zf::base(s8207), zf::single(st, p8215)));
                                  zf::S s8126;
                                  {
                                    zf::Acc acc8130(st);
                                    for (zf::Arcs it8127(st, t8123); it8127.next();) {
                                      rt.tick();
                                      const zf::Label h8128 = it8127.label;
                                      const zf::S t8129 = it8127.target;
                                      const zf::Path hp8217 = zf::Path::one(h8128);
                                      zf::S s8132;
                                      {
                                        zf::Acc acc8136(st);
                                        for (zf::Arcs it8133(st, t8129); it8133.next();) {
                                          rt.tick();
                                          const zf::Label h8134 = it8133.label;
                                          const zf::S t8135 = it8133.target;
                                          const zf::Path hp8218 = zf::Path::one(h8134);
                                          const zf::Path p8219 = zf::Path::cat(hp8217, hp8218);
                                          zf::S s8138;
                                          {
                                            zf::Acc acc8142(st);
                                            for (zf::Arcs it8139(st, t8135); it8139.next();) {
                                              rt.tick();
                                              const zf::Label h8140 = it8139.label;
                                              const zf::S t8141 = it8139.target;
                                              const zf::Path hp8220 = zf::Path::one(h8140);
                                              const zf::Path p8221 = zf::Path::cat(p8219, hp8220);
                                              zf::S s8144;
                                              {
                                                zf::Acc acc8148(st);
                                                for (zf::Arcs it8145(st, t8141); it8145.next();) {
                                                rt.tick();
                                                const zf::Label h8146 = it8145.label;
                                                const zf::S t8147 = it8145.target;
                                                const zf::Path hp8222 = zf::Path::one(h8146);
                                                const zf::Path p8223 = zf::Path::cat(p8221, hp8222);
                                                const zf::Path p8224 = zf::Path::cat(K9, p8223);
                                                const zf::S s8225 = zf::mat(st, zf::uni(zf::base(s8216), zf::single(st, p8224)));
                                                zf::S s8150;
                                                {
                                                zf::Acc acc8154(st);
                                                for (zf::Arcs it8151(st, t8147); it8151.next();) {
                                                rt.tick();
                                                const zf::Label h8152 = it8151.label;
                                                const zf::S t8153 = it8151.target;
                                                const zf::Path hp8226 = zf::Path::one(h8152);
                                                zf::S s8156;
                                                {
                                                zf::Acc acc8160(st);
                                                for (zf::Arcs it8157(st, t8153); it8157.next();) {
                                                rt.tick();
                                                const zf::Label h8158 = it8157.label;
                                                const zf::S t8159 = it8157.target;
                                                const zf::Path hp8227 = zf::Path::one(h8158);
                                                const zf::Path p8228 = zf::Path::cat(hp8226, hp8227);
                                                zf::S s8162;
                                                {
                                                zf::Acc acc8166(st);
                                                for (zf::Arcs it8163(st, t8159); it8163.next();) {
                                                rt.tick();
                                                const zf::Label h8164 = it8163.label;
                                                const zf::S t8165 = it8163.target;
                                                const zf::Path hp8229 = zf::Path::one(h8164);
                                                const zf::Path p8230 = zf::Path::cat(p8228, hp8229);
                                                zf::S s8168;
                                                {
                                                zf::Acc acc8172(st);
                                                for (zf::Arcs it8169(st, t8165); it8169.next();) {
                                                rt.tick();
                                                const zf::Label h8170 = it8169.label;
                                                const zf::S t8171 = it8169.target;
                                                const zf::Path hp8231 = zf::Path::one(h8170);
                                                const zf::Path p8232 = zf::Path::cat(p8230, hp8231);
                                                const zf::Path p8233 = zf::Path::cat(K10, p8232);
                                                const zf::S s8234 = zf::mat(st, zf::uni(zf::base(s8225), zf::single(st, p8233)));
                                                zf::S s8174;
                                                {
                                                zf::Acc acc8178(st);
                                                for (zf::Arcs it8175(st, t8171); it8175.next();) {
                                                rt.tick();
                                                const zf::Label h8176 = it8175.label;
                                                const zf::S t8177 = it8175.target;
                                                const zf::Path hp8193 = zf::Path::one(h8176);
                                                zf::S s8180;
                                                {
                                                zf::Acc acc8184(st);
                                                for (zf::Arcs it8181(st, t8177); it8181.next();) {
                                                rt.tick();
                                                const zf::Label h8182 = it8181.label;
                                                const zf::S t8183 = it8181.target;
                                                const zf::Path hp8194 = zf::Path::one(h8182);
                                                const zf::Path p8195 = zf::Path::cat(hp8193, hp8194);
                                                zf::S s8186;
                                                {
                                                zf::Acc acc8190(st);
                                                for (zf::Arcs it8187(st, t8183); it8187.next();) {
                                                rt.tick();
                                                const zf::Label h8188 = it8187.label;
                                                const zf::S t8189 = it8187.target;
                                                const zf::Path hp8196 = zf::Path::one(h8188);
                                                const zf::Path p8197 = zf::Path::cat(p8195, hp8196);
                                                const zf::S s8312 = f8236(rt, t8189, p8197, s8234);
                                                const zf::S r8191 = s8312;
                                                acc8190.add(r8191);
                                                }
                                                s8186 = acc8190.done();
                                                }
                                                const zf::S r8185 = s8186;
                                                acc8184.add(r8185);
                                                }
                                                s8180 = acc8184.done();
                                                }
                                                const zf::S r8179 = s8180;
                                                acc8178.add(r8179);
                                                }
                                                s8174 = acc8178.done();
                                                }
                                                const zf::S r8173 = s8174;
                                                acc8172.add(r8173);
                                                }
                                                s8168 = acc8172.done();
                                                }
                                                const zf::S r8167 = s8168;
                                                acc8166.add(r8167);
                                                }
                                                s8162 = acc8166.done();
                                                }
                                                const zf::S r8161 = s8162;
                                                acc8160.add(r8161);
                                                }
                                                s8156 = acc8160.done();
                                                }
                                                const zf::S r8155 = s8156;
                                                acc8154.add(r8155);
                                                }
                                                s8150 = acc8154.done();
                                                }
                                                const zf::S r8149 = s8150;
                                                acc8148.add(r8149);
                                                }
                                                s8144 = acc8148.done();
                                              }
                                              const zf::S r8143 = s8144;
                                              acc8142.add(r8143);
                                            }
                                            s8138 = acc8142.done();
                                          }
                                          const zf::S r8137 = s8138;
                                          acc8136.add(r8137);
                                        }
                                        s8132 = acc8136.done();
                                      }
                                      const zf::S r8131 = s8132;
                                      acc8130.add(r8131);
                                    }
                                    s8126 = acc8130.done();
                                  }
                                  const zf::S r8125 = s8126;
                                  acc8124.add(r8125);
                                }
                                s8120 = acc8124.done();
                              }
                              const zf::S r8119 = s8120;
                              acc8118.add(r8119);
                            }
                            s8114 = acc8118.done();
                          }
                          const zf::S r8113 = s8114;
                          acc8112.add(r8113);
                        }
                        s8108 = acc8112.done();
                      }
                      const zf::S r8107 = s8108;
                      acc8106.add(r8107);
                    }
                    s8102 = acc8106.done();
                  }
                  const zf::S r8101 = s8102;
                  acc8100.add(r8101);
                }
                s8096 = acc8100.done();
              }
              const zf::S r8095 = s8096;
              acc8094.add(r8095);
            }
            s8090 = acc8094.done();
          }
          const zf::S r8089 = s8090;
          acc8088.add(r8089);
        }
        s8084 = acc8088.done();
      }
      const zf::S r8083 = s8084;
      acc8082.add(r8083);
    }
    s8078 = acc8082.done();
  }
  return s8078;
}
static zf::S f7916(zf::Rt& rt, zf::S q7885, const zf::Path& q7887, zf::S q7915) {
  zf::Store& st = rt.st;
  zf::S s7917;
  {
    zf::Acc acc7921(st);
    for (zf::Arcs it7918(st, q7885); it7918.next();) {
      rt.tick();
      const zf::Label h7919 = it7918.label;
      const zf::S t7920 = it7918.target;
      const zf::Path hp8032 = zf::Path::one(h7919);
      const zf::Path p8033 = zf::Path::cat(q7887, hp8032);
      zf::S s7923;
      {
        zf::Acc acc7927(st);
        for (zf::Arcs it7924(st, t7920); it7924.next();) {
          rt.tick();
          const zf::Label h7925 = it7924.label;
          const zf::S t7926 = it7924.target;
          const zf::Path hp8034 = zf::Path::one(h7925);
          const zf::Path p8035 = zf::Path::cat(p8033, hp8034);
          zf::S s7929;
          {
            zf::Acc acc7933(st);
            for (zf::Arcs it7930(st, t7926); it7930.next();) {
              rt.tick();
              const zf::Label h7931 = it7930.label;
              const zf::S t7932 = it7930.target;
              const zf::Path hp8036 = zf::Path::one(h7931);
              const zf::Path p8037 = zf::Path::cat(p8035, hp8036);
              const zf::Path p8038 = zf::Path::cat(K2, p8037);
              const zf::S s8039 = zf::mat(st, zf::uni(zf::base(q7915), zf::single(st, p8038)));
              zf::S s7935;
              {
                zf::Acc acc7939(st);
                for (zf::Arcs it7936(st, t7932); it7936.next();) {
                  rt.tick();
                  const zf::Label h7937 = it7936.label;
                  const zf::S t7938 = it7936.target;
                  const zf::Path hp8040 = zf::Path::one(h7937);
                  zf::S s7941;
                  {
                    zf::Acc acc7945(st);
                    for (zf::Arcs it7942(st, t7938); it7942.next();) {
                      rt.tick();
                      const zf::Label h7943 = it7942.label;
                      const zf::S t7944 = it7942.target;
                      const zf::Path hp8041 = zf::Path::one(h7943);
                      const zf::Path p8042 = zf::Path::cat(hp8040, hp8041);
                      zf::S s7947;
                      {
                        zf::Acc acc7951(st);
                        for (zf::Arcs it7948(st, t7944); it7948.next();) {
                          rt.tick();
                          const zf::Label h7949 = it7948.label;
                          const zf::S t7950 = it7948.target;
                          const zf::Path hp8043 = zf::Path::one(h7949);
                          const zf::Path p8044 = zf::Path::cat(p8042, hp8043);
                          zf::S s7953;
                          {
                            zf::Acc acc7957(st);
                            for (zf::Arcs it7954(st, t7950); it7954.next();) {
                              rt.tick();
                              const zf::Label h7955 = it7954.label;
                              const zf::S t7956 = it7954.target;
                              const zf::Path hp8045 = zf::Path::one(h7955);
                              const zf::Path p8046 = zf::Path::cat(p8044, hp8045);
                              const zf::Path p8047 = zf::Path::cat(K3, p8046);
                              const zf::S s8048 = zf::mat(st, zf::uni(zf::base(s8039), zf::single(st, p8047)));
                              zf::S s7959;
                              {
                                zf::Acc acc7963(st);
                                for (zf::Arcs it7960(st, t7956); it7960.next();) {
                                  rt.tick();
                                  const zf::Label h7961 = it7960.label;
                                  const zf::S t7962 = it7960.target;
                                  const zf::Path hp8049 = zf::Path::one(h7961);
                                  zf::S s7965;
                                  {
                                    zf::Acc acc7969(st);
                                    for (zf::Arcs it7966(st, t7962); it7966.next();) {
                                      rt.tick();
                                      const zf::Label h7967 = it7966.label;
                                      const zf::S t7968 = it7966.target;
                                      const zf::Path hp8050 = zf::Path::one(h7967);
                                      const zf::Path p8051 = zf::Path::cat(hp8049, hp8050);
                                      zf::S s7971;
                                      {
                                        zf::Acc acc7975(st);
                                        for (zf::Arcs it7972(st, t7968); it7972.next();) {
                                          rt.tick();
                                          const zf::Label h7973 = it7972.label;
                                          const zf::S t7974 = it7972.target;
                                          const zf::Path hp8052 = zf::Path::one(h7973);
                                          const zf::Path p8053 = zf::Path::cat(p8051, hp8052);
                                          zf::S s7977;
                                          {
                                            zf::Acc acc7981(st);
                                            for (zf::Arcs it7978(st, t7974); it7978.next();) {
                                              rt.tick();
                                              const zf::Label h7979 = it7978.label;
                                              const zf::S t7980 = it7978.target;
                                              const zf::Path hp8054 = zf::Path::one(h7979);
                                              const zf::Path p8055 = zf::Path::cat(p8053, hp8054);
                                              const zf::Path p8056 = zf::Path::cat(K4, p8055);
                                              const zf::S s8057 = zf::mat(st, zf::uni(zf::base(s8048), zf::single(st, p8056)));
                                              zf::S s7983;
                                              {
                                                zf::Acc acc7987(st);
                                                for (zf::Arcs it7984(st, t7980); it7984.next();) {
                                                rt.tick();
                                                const zf::Label h7985 = it7984.label;
                                                const zf::S t7986 = it7984.target;
                                                const zf::Path hp8058 = zf::Path::one(h7985);
                                                zf::S s7989;
                                                {
                                                zf::Acc acc7993(st);
                                                for (zf::Arcs it7990(st, t7986); it7990.next();) {
                                                rt.tick();
                                                const zf::Label h7991 = it7990.label;
                                                const zf::S t7992 = it7990.target;
                                                const zf::Path hp8059 = zf::Path::one(h7991);
                                                const zf::Path p8060 = zf::Path::cat(hp8058, hp8059);
                                                zf::S s7995;
                                                {
                                                zf::Acc acc7999(st);
                                                for (zf::Arcs it7996(st, t7992); it7996.next();) {
                                                rt.tick();
                                                const zf::Label h7997 = it7996.label;
                                                const zf::S t7998 = it7996.target;
                                                const zf::Path hp8061 = zf::Path::one(h7997);
                                                const zf::Path p8062 = zf::Path::cat(p8060, hp8061);
                                                zf::S s8001;
                                                {
                                                zf::Acc acc8005(st);
                                                for (zf::Arcs it8002(st, t7998); it8002.next();) {
                                                rt.tick();
                                                const zf::Label h8003 = it8002.label;
                                                const zf::S t8004 = it8002.target;
                                                const zf::Path hp8063 = zf::Path::one(h8003);
                                                const zf::Path p8064 = zf::Path::cat(p8062, hp8063);
                                                const zf::Path p8065 = zf::Path::cat(K5, p8064);
                                                const zf::S s8066 = zf::mat(st, zf::uni(zf::base(s8057), zf::single(st, p8065)));
                                                zf::S s8007;
                                                {
                                                zf::Acc acc8011(st);
                                                for (zf::Arcs it8008(st, t8004); it8008.next();) {
                                                rt.tick();
                                                const zf::Label h8009 = it8008.label;
                                                const zf::S t8010 = it8008.target;
                                                const zf::Path hp8067 = zf::Path::one(h8009);
                                                zf::S s8013;
                                                {
                                                zf::Acc acc8017(st);
                                                for (zf::Arcs it8014(st, t8010); it8014.next();) {
                                                rt.tick();
                                                const zf::Label h8015 = it8014.label;
                                                const zf::S t8016 = it8014.target;
                                                const zf::Path hp8068 = zf::Path::one(h8015);
                                                const zf::Path p8069 = zf::Path::cat(hp8067, hp8068);
                                                zf::S s8019;
                                                {
                                                zf::Acc acc8023(st);
                                                for (zf::Arcs it8020(st, t8016); it8020.next();) {
                                                rt.tick();
                                                const zf::Label h8021 = it8020.label;
                                                const zf::S t8022 = it8020.target;
                                                const zf::Path hp8070 = zf::Path::one(h8021);
                                                const zf::Path p8071 = zf::Path::cat(p8069, hp8070);
                                                zf::S s8025;
                                                {
                                                zf::Acc acc8029(st);
                                                for (zf::Arcs it8026(st, t8022); it8026.next();) {
                                                rt.tick();
                                                const zf::Label h8027 = it8026.label;
                                                const zf::S t8028 = it8026.target;
                                                const zf::Path hp8072 = zf::Path::one(h8027);
                                                const zf::Path p8073 = zf::Path::cat(p8071, hp8072);
                                                const zf::Path p8074 = zf::Path::cat(K6, p8073);
                                                const zf::S s8075 = zf::mat(st, zf::uni(zf::base(s8066), zf::single(st, p8074)));
                                                const zf::S s8313 = f8077(rt, t8028, s8075);
                                                const zf::S r8030 = s8313;
                                                acc8029.add(r8030);
                                                }
                                                s8025 = acc8029.done();
                                                }
                                                const zf::S r8024 = s8025;
                                                acc8023.add(r8024);
                                                }
                                                s8019 = acc8023.done();
                                                }
                                                const zf::S r8018 = s8019;
                                                acc8017.add(r8018);
                                                }
                                                s8013 = acc8017.done();
                                                }
                                                const zf::S r8012 = s8013;
                                                acc8011.add(r8012);
                                                }
                                                s8007 = acc8011.done();
                                                }
                                                const zf::S r8006 = s8007;
                                                acc8005.add(r8006);
                                                }
                                                s8001 = acc8005.done();
                                                }
                                                const zf::S r8000 = s8001;
                                                acc7999.add(r8000);
                                                }
                                                s7995 = acc7999.done();
                                                }
                                                const zf::S r7994 = s7995;
                                                acc7993.add(r7994);
                                                }
                                                s7989 = acc7993.done();
                                                }
                                                const zf::S r7988 = s7989;
                                                acc7987.add(r7988);
                                                }
                                                s7983 = acc7987.done();
                                              }
                                              const zf::S r7982 = s7983;
                                              acc7981.add(r7982);
                                            }
                                            s7977 = acc7981.done();
                                          }
                                          const zf::S r7976 = s7977;
                                          acc7975.add(r7976);
                                        }
                                        s7971 = acc7975.done();
                                      }
                                      const zf::S r7970 = s7971;
                                      acc7969.add(r7970);
                                    }
                                    s7965 = acc7969.done();
                                  }
                                  const zf::S r7964 = s7965;
                                  acc7963.add(r7964);
                                }
                                s7959 = acc7963.done();
                              }
                              const zf::S r7958 = s7959;
                              acc7957.add(r7958);
                            }
                            s7953 = acc7957.done();
                          }
                          const zf::S r7952 = s7953;
                          acc7951.add(r7952);
                        }
                        s7947 = acc7951.done();
                      }
                      const zf::S r7946 = s7947;
                      acc7945.add(r7946);
                    }
                    s7941 = acc7945.done();
                  }
                  const zf::S r7940 = s7941;
                  acc7939.add(r7940);
                }
                s7935 = acc7939.done();
              }
              const zf::S r7934 = s7935;
              acc7933.add(r7934);
            }
            s7929 = acc7933.done();
          }
          const zf::S r7928 = s7929;
          acc7927.add(r7928);
        }
        s7923 = acc7927.done();
      }
      const zf::S r7922 = s7923;
      acc7921.add(r7922);
    }
    s7917 = acc7921.done();
  }
  return s7917;
}
static zf::S f8744(zf::Rt& rt, zf::S q8700, const zf::Path& q8706, zf::S q8743) {
  zf::Store& st = rt.st;
  zf::S s8745;
  {
    zf::Acc acc8749(st);
    for (zf::Arcs it8746(st, q8700); it8746.next();) {
      rt.tick();
      const zf::Label h8747 = it8746.label;
      const zf::S t8748 = it8746.target;
      const zf::Path hp8808 = zf::Path::one(h8747);
      const zf::Path p8809 = zf::Path::cat(q8706, hp8808);
      const zf::Path p8810 = zf::Path::cat(K11, p8809);
      const zf::S s8811 = zf::mat(st, zf::uni(zf::base(q8743), zf::single(st, p8810)));
      zf::S s8751;
      {
        zf::Acc acc8755(st);
        for (zf::Arcs it8752(st, t8748); it8752.next();) {
          rt.tick();
          const zf::Label h8753 = it8752.label;
          const zf::S t8754 = it8752.target;
          const zf::Path hp8812 = zf::Path::one(h8753);
          zf::S s8757;
          {
            zf::Acc acc8761(st);
            for (zf::Arcs it8758(st, t8754); it8758.next();) {
              rt.tick();
              const zf::Label h8759 = it8758.label;
              const zf::S t8760 = it8758.target;
              const zf::Path hp8813 = zf::Path::one(h8759);
              const zf::Path p8814 = zf::Path::cat(hp8812, hp8813);
              zf::S s8763;
              {
                zf::Acc acc8767(st);
                for (zf::Arcs it8764(st, t8760); it8764.next();) {
                  rt.tick();
                  const zf::Label h8765 = it8764.label;
                  const zf::S t8766 = it8764.target;
                  const zf::Path hp8815 = zf::Path::one(h8765);
                  const zf::Path p8816 = zf::Path::cat(p8814, hp8815);
                  zf::S s8769;
                  {
                    zf::Acc acc8773(st);
                    for (zf::Arcs it8770(st, t8766); it8770.next();) {
                      rt.tick();
                      const zf::Label h8771 = it8770.label;
                      const zf::S t8772 = it8770.target;
                      zf::S s8775;
                      {
                        zf::Acc acc8779(st);
                        for (zf::Arcs it8776(st, t8772); it8776.next();) {
                          rt.tick();
                          const zf::Label h8777 = it8776.label;
                          const zf::S t8778 = it8776.target;
                          const zf::Path hp8799 = zf::Path::one(h8777);
                          zf::S s8781;
                          {
                            zf::Acc acc8785(st);
                            for (zf::Arcs it8782(st, t8778); it8782.next();) {
                              rt.tick();
                              const zf::Label h8783 = it8782.label;
                              const zf::S t8784 = it8782.target;
                              const zf::Path hp8800 = zf::Path::one(h8783);
                              const zf::Path p8801 = zf::Path::cat(hp8799, hp8800);
                              zf::S s8787;
                              {
                                zf::Acc acc8791(st);
                                for (zf::Arcs it8788(st, t8784); it8788.next();) {
                                  rt.tick();
                                  const zf::Label h8789 = it8788.label;
                                  const zf::S t8790 = it8788.target;
                                  const zf::Path hp8802 = zf::Path::one(h8789);
                                  const zf::Path p8803 = zf::Path::cat(p8801, hp8802);
                                  zf::S s8793;
                                  {
                                    zf::Acc acc8797(st);
                                    for (zf::Arcs it8794(st, t8790); it8794.next();) {
                                      rt.tick();
                                      const zf::Label h8795 = it8794.label;
                                      const zf::S t8796 = it8794.target;
                                      const zf::Path hp8804 = zf::Path::one(h8795);
                                      const zf::Path p8805 = zf::Path::cat(p8803, hp8804);
                                      const zf::Path p8806 = zf::Path::cat(K14, p8805);
                                      const zf::S r8798 = zf::mat(st, zf::single(st, p8806));
                                      acc8797.add(r8798);
                                    }
                                    s8793 = acc8797.done();
                                  }
                                  const zf::S r8792 = s8793;
                                  acc8791.add(r8792);
                                }
                                s8787 = acc8791.done();
                              }
                              const zf::S r8786 = s8787;
                              acc8785.add(r8786);
                            }
                            s8781 = acc8785.done();
                          }
                          const zf::S r8780 = s8781;
                          acc8779.add(r8780);
                        }
                        s8775 = acc8779.done();
                      }
                      const zf::Path hp8817 = zf::Path::one(h8771);
                      zf::S s8807 = zf::kEmpty;
                      if (zf::has_groups(st, t8772)) {
                        const zf::Path p8818 = zf::Path::cat(p8816, hp8817);
                        const zf::Path p8819 = zf::Path::cat(K12, p8818);
                        s8807 = zf::mat(st, zf::uni(zf::base(s8811), zf::single(st, p8819)));
                      }
                      const zf::S r8774 = zf::mat(st, zf::uni(zf::base(s8775), zf::base(s8807)));
                      acc8773.add(r8774);
                    }
                    s8769 = acc8773.done();
                  }
                  const zf::S r8768 = s8769;
                  acc8767.add(r8768);
                }
                s8763 = acc8767.done();
              }
              const zf::S r8762 = s8763;
              acc8761.add(r8762);
            }
            s8757 = acc8761.done();
          }
          const zf::S r8756 = s8757;
          acc8755.add(r8756);
        }
        s8751 = acc8755.done();
      }
      const zf::S r8750 = s8751;
      acc8749.add(r8750);
    }
    s8745 = acc8749.done();
  }
  return s8745;
}
static zf::S f8585(zf::Rt& rt, zf::S q8539, zf::S q8584) {
  zf::Store& st = rt.st;
  zf::S s8586;
  {
    zf::Acc acc8590(st);
    for (zf::Arcs it8587(st, q8539); it8587.next();) {
      rt.tick();
      const zf::Label h8588 = it8587.label;
      const zf::S t8589 = it8587.target;
      const zf::Path hp8707 = zf::Path::one(h8588);
      zf::S s8592;
      {
        zf::Acc acc8596(st);
        for (zf::Arcs it8593(st, t8589); it8593.next();) {
          rt.tick();
          const zf::Label h8594 = it8593.label;
          const zf::S t8595 = it8593.target;
          const zf::Path hp8708 = zf::Path::one(h8594);
          const zf::Path p8709 = zf::Path::cat(hp8707, hp8708);
          zf::S s8598;
          {
            zf::Acc acc8602(st);
            for (zf::Arcs it8599(st, t8595); it8599.next();) {
              rt.tick();
              const zf::Label h8600 = it8599.label;
              const zf::S t8601 = it8599.target;
              const zf::Path hp8710 = zf::Path::one(h8600);
              const zf::Path p8711 = zf::Path::cat(p8709, hp8710);
              zf::S s8604;
              {
                zf::Acc acc8608(st);
                for (zf::Arcs it8605(st, t8601); it8605.next();) {
                  rt.tick();
                  const zf::Label h8606 = it8605.label;
                  const zf::S t8607 = it8605.target;
                  const zf::Path hp8712 = zf::Path::one(h8606);
                  const zf::Path p8713 = zf::Path::cat(p8711, hp8712);
                  const zf::Path p8714 = zf::Path::cat(K7, p8713);
                  const zf::S s8715 = zf::mat(st, zf::uni(zf::base(q8584), zf::single(st, p8714)));
                  zf::S s8610;
                  {
                    zf::Acc acc8614(st);
                    for (zf::Arcs it8611(st, t8607); it8611.next();) {
                      rt.tick();
                      const zf::Label h8612 = it8611.label;
                      const zf::S t8613 = it8611.target;
                      const zf::Path hp8716 = zf::Path::one(h8612);
                      zf::S s8616;
                      {
                        zf::Acc acc8620(st);
                        for (zf::Arcs it8617(st, t8613); it8617.next();) {
                          rt.tick();
                          const zf::Label h8618 = it8617.label;
                          const zf::S t8619 = it8617.target;
                          const zf::Path hp8717 = zf::Path::one(h8618);
                          const zf::Path p8718 = zf::Path::cat(hp8716, hp8717);
                          zf::S s8622;
                          {
                            zf::Acc acc8626(st);
                            for (zf::Arcs it8623(st, t8619); it8623.next();) {
                              rt.tick();
                              const zf::Label h8624 = it8623.label;
                              const zf::S t8625 = it8623.target;
                              const zf::Path hp8719 = zf::Path::one(h8624);
                              const zf::Path p8720 = zf::Path::cat(p8718, hp8719);
                              zf::S s8628;
                              {
                                zf::Acc acc8632(st);
                                for (zf::Arcs it8629(st, t8625); it8629.next();) {
                                  rt.tick();
                                  const zf::Label h8630 = it8629.label;
                                  const zf::S t8631 = it8629.target;
                                  const zf::Path hp8721 = zf::Path::one(h8630);
                                  const zf::Path p8722 = zf::Path::cat(p8720, hp8721);
                                  const zf::Path p8723 = zf::Path::cat(K8, p8722);
                                  const zf::S s8724 = zf::mat(st, zf::uni(zf::base(s8715), zf::single(st, p8723)));
                                  zf::S s8634;
                                  {
                                    zf::Acc acc8638(st);
                                    for (zf::Arcs it8635(st, t8631); it8635.next();) {
                                      rt.tick();
                                      const zf::Label h8636 = it8635.label;
                                      const zf::S t8637 = it8635.target;
                                      const zf::Path hp8725 = zf::Path::one(h8636);
                                      zf::S s8640;
                                      {
                                        zf::Acc acc8644(st);
                                        for (zf::Arcs it8641(st, t8637); it8641.next();) {
                                          rt.tick();
                                          const zf::Label h8642 = it8641.label;
                                          const zf::S t8643 = it8641.target;
                                          const zf::Path hp8726 = zf::Path::one(h8642);
                                          const zf::Path p8727 = zf::Path::cat(hp8725, hp8726);
                                          zf::S s8646;
                                          {
                                            zf::Acc acc8650(st);
                                            for (zf::Arcs it8647(st, t8643); it8647.next();) {
                                              rt.tick();
                                              const zf::Label h8648 = it8647.label;
                                              const zf::S t8649 = it8647.target;
                                              const zf::Path hp8728 = zf::Path::one(h8648);
                                              const zf::Path p8729 = zf::Path::cat(p8727, hp8728);
                                              zf::S s8652;
                                              {
                                                zf::Acc acc8656(st);
                                                for (zf::Arcs it8653(st, t8649); it8653.next();) {
                                                rt.tick();
                                                const zf::Label h8654 = it8653.label;
                                                const zf::S t8655 = it8653.target;
                                                const zf::Path hp8730 = zf::Path::one(h8654);
                                                const zf::Path p8731 = zf::Path::cat(p8729, hp8730);
                                                const zf::Path p8732 = zf::Path::cat(K9, p8731);
                                                const zf::S s8733 = zf::mat(st, zf::uni(zf::base(s8724), zf::single(st, p8732)));
                                                zf::S s8658;
                                                {
                                                zf::Acc acc8662(st);
                                                for (zf::Arcs it8659(st, t8655); it8659.next();) {
                                                rt.tick();
                                                const zf::Label h8660 = it8659.label;
                                                const zf::S t8661 = it8659.target;
                                                const zf::Path hp8734 = zf::Path::one(h8660);
                                                zf::S s8664;
                                                {
                                                zf::Acc acc8668(st);
                                                for (zf::Arcs it8665(st, t8661); it8665.next();) {
                                                rt.tick();
                                                const zf::Label h8666 = it8665.label;
                                                const zf::S t8667 = it8665.target;
                                                const zf::Path hp8735 = zf::Path::one(h8666);
                                                const zf::Path p8736 = zf::Path::cat(hp8734, hp8735);
                                                zf::S s8670;
                                                {
                                                zf::Acc acc8674(st);
                                                for (zf::Arcs it8671(st, t8667); it8671.next();) {
                                                rt.tick();
                                                const zf::Label h8672 = it8671.label;
                                                const zf::S t8673 = it8671.target;
                                                const zf::Path hp8737 = zf::Path::one(h8672);
                                                const zf::Path p8738 = zf::Path::cat(p8736, hp8737);
                                                zf::S s8676;
                                                {
                                                zf::Acc acc8680(st);
                                                for (zf::Arcs it8677(st, t8673); it8677.next();) {
                                                rt.tick();
                                                const zf::Label h8678 = it8677.label;
                                                const zf::S t8679 = it8677.target;
                                                const zf::Path hp8739 = zf::Path::one(h8678);
                                                const zf::Path p8740 = zf::Path::cat(p8738, hp8739);
                                                const zf::Path p8741 = zf::Path::cat(K10, p8740);
                                                const zf::S s8742 = zf::mat(st, zf::uni(zf::base(s8733), zf::single(st, p8741)));
                                                zf::S s8682;
                                                {
                                                zf::Acc acc8686(st);
                                                for (zf::Arcs it8683(st, t8679); it8683.next();) {
                                                rt.tick();
                                                const zf::Label h8684 = it8683.label;
                                                const zf::S t8685 = it8683.target;
                                                const zf::Path hp8701 = zf::Path::one(h8684);
                                                zf::S s8688;
                                                {
                                                zf::Acc acc8692(st);
                                                for (zf::Arcs it8689(st, t8685); it8689.next();) {
                                                rt.tick();
                                                const zf::Label h8690 = it8689.label;
                                                const zf::S t8691 = it8689.target;
                                                const zf::Path hp8702 = zf::Path::one(h8690);
                                                const zf::Path p8703 = zf::Path::cat(hp8701, hp8702);
                                                zf::S s8694;
                                                {
                                                zf::Acc acc8698(st);
                                                for (zf::Arcs it8695(st, t8691); it8695.next();) {
                                                rt.tick();
                                                const zf::Label h8696 = it8695.label;
                                                const zf::S t8697 = it8695.target;
                                                const zf::Path hp8704 = zf::Path::one(h8696);
                                                const zf::Path p8705 = zf::Path::cat(p8703, hp8704);
                                                const zf::S s8820 = f8744(rt, t8697, p8705, s8742);
                                                const zf::S r8699 = s8820;
                                                acc8698.add(r8699);
                                                }
                                                s8694 = acc8698.done();
                                                }
                                                const zf::S r8693 = s8694;
                                                acc8692.add(r8693);
                                                }
                                                s8688 = acc8692.done();
                                                }
                                                const zf::S r8687 = s8688;
                                                acc8686.add(r8687);
                                                }
                                                s8682 = acc8686.done();
                                                }
                                                const zf::S r8681 = s8682;
                                                acc8680.add(r8681);
                                                }
                                                s8676 = acc8680.done();
                                                }
                                                const zf::S r8675 = s8676;
                                                acc8674.add(r8675);
                                                }
                                                s8670 = acc8674.done();
                                                }
                                                const zf::S r8669 = s8670;
                                                acc8668.add(r8669);
                                                }
                                                s8664 = acc8668.done();
                                                }
                                                const zf::S r8663 = s8664;
                                                acc8662.add(r8663);
                                                }
                                                s8658 = acc8662.done();
                                                }
                                                const zf::S r8657 = s8658;
                                                acc8656.add(r8657);
                                                }
                                                s8652 = acc8656.done();
                                              }
                                              const zf::S r8651 = s8652;
                                              acc8650.add(r8651);
                                            }
                                            s8646 = acc8650.done();
                                          }
                                          const zf::S r8645 = s8646;
                                          acc8644.add(r8645);
                                        }
                                        s8640 = acc8644.done();
                                      }
                                      const zf::S r8639 = s8640;
                                      acc8638.add(r8639);
                                    }
                                    s8634 = acc8638.done();
                                  }
                                  const zf::S r8633 = s8634;
                                  acc8632.add(r8633);
                                }
                                s8628 = acc8632.done();
                              }
                              const zf::S r8627 = s8628;
                              acc8626.add(r8627);
                            }
                            s8622 = acc8626.done();
                          }
                          const zf::S r8621 = s8622;
                          acc8620.add(r8621);
                        }
                        s8616 = acc8620.done();
                      }
                      const zf::S r8615 = s8616;
                      acc8614.add(r8615);
                    }
                    s8610 = acc8614.done();
                  }
                  const zf::S r8609 = s8610;
                  acc8608.add(r8609);
                }
                s8604 = acc8608.done();
              }
              const zf::S r8603 = s8604;
              acc8602.add(r8603);
            }
            s8598 = acc8602.done();
          }
          const zf::S r8597 = s8598;
          acc8596.add(r8597);
        }
        s8592 = acc8596.done();
      }
      const zf::S r8591 = s8592;
      acc8590.add(r8591);
    }
    s8586 = acc8590.done();
  }
  return s8586;
}
static zf::S f8424(zf::Rt& rt, zf::S q8393, const zf::Path& q8395, zf::S q8423) {
  zf::Store& st = rt.st;
  zf::S s8425;
  {
    zf::Acc acc8429(st);
    for (zf::Arcs it8426(st, q8393); it8426.next();) {
      rt.tick();
      const zf::Label h8427 = it8426.label;
      const zf::S t8428 = it8426.target;
      const zf::Path hp8540 = zf::Path::one(h8427);
      const zf::Path p8541 = zf::Path::cat(q8395, hp8540);
      zf::S s8431;
      {
        zf::Acc acc8435(st);
        for (zf::Arcs it8432(st, t8428); it8432.next();) {
          rt.tick();
          const zf::Label h8433 = it8432.label;
          const zf::S t8434 = it8432.target;
          const zf::Path hp8542 = zf::Path::one(h8433);
          const zf::Path p8543 = zf::Path::cat(p8541, hp8542);
          zf::S s8437;
          {
            zf::Acc acc8441(st);
            for (zf::Arcs it8438(st, t8434); it8438.next();) {
              rt.tick();
              const zf::Label h8439 = it8438.label;
              const zf::S t8440 = it8438.target;
              const zf::Path hp8544 = zf::Path::one(h8439);
              const zf::Path p8545 = zf::Path::cat(p8543, hp8544);
              const zf::Path p8546 = zf::Path::cat(K2, p8545);
              const zf::S s8547 = zf::mat(st, zf::uni(zf::base(q8423), zf::single(st, p8546)));
              zf::S s8443;
              {
                zf::Acc acc8447(st);
                for (zf::Arcs it8444(st, t8440); it8444.next();) {
                  rt.tick();
                  const zf::Label h8445 = it8444.label;
                  const zf::S t8446 = it8444.target;
                  const zf::Path hp8548 = zf::Path::one(h8445);
                  zf::S s8449;
                  {
                    zf::Acc acc8453(st);
                    for (zf::Arcs it8450(st, t8446); it8450.next();) {
                      rt.tick();
                      const zf::Label h8451 = it8450.label;
                      const zf::S t8452 = it8450.target;
                      const zf::Path hp8549 = zf::Path::one(h8451);
                      const zf::Path p8550 = zf::Path::cat(hp8548, hp8549);
                      zf::S s8455;
                      {
                        zf::Acc acc8459(st);
                        for (zf::Arcs it8456(st, t8452); it8456.next();) {
                          rt.tick();
                          const zf::Label h8457 = it8456.label;
                          const zf::S t8458 = it8456.target;
                          const zf::Path hp8551 = zf::Path::one(h8457);
                          const zf::Path p8552 = zf::Path::cat(p8550, hp8551);
                          zf::S s8461;
                          {
                            zf::Acc acc8465(st);
                            for (zf::Arcs it8462(st, t8458); it8462.next();) {
                              rt.tick();
                              const zf::Label h8463 = it8462.label;
                              const zf::S t8464 = it8462.target;
                              const zf::Path hp8553 = zf::Path::one(h8463);
                              const zf::Path p8554 = zf::Path::cat(p8552, hp8553);
                              const zf::Path p8555 = zf::Path::cat(K3, p8554);
                              const zf::S s8556 = zf::mat(st, zf::uni(zf::base(s8547), zf::single(st, p8555)));
                              zf::S s8467;
                              {
                                zf::Acc acc8471(st);
                                for (zf::Arcs it8468(st, t8464); it8468.next();) {
                                  rt.tick();
                                  const zf::Label h8469 = it8468.label;
                                  const zf::S t8470 = it8468.target;
                                  const zf::Path hp8557 = zf::Path::one(h8469);
                                  zf::S s8473;
                                  {
                                    zf::Acc acc8477(st);
                                    for (zf::Arcs it8474(st, t8470); it8474.next();) {
                                      rt.tick();
                                      const zf::Label h8475 = it8474.label;
                                      const zf::S t8476 = it8474.target;
                                      const zf::Path hp8558 = zf::Path::one(h8475);
                                      const zf::Path p8559 = zf::Path::cat(hp8557, hp8558);
                                      zf::S s8479;
                                      {
                                        zf::Acc acc8483(st);
                                        for (zf::Arcs it8480(st, t8476); it8480.next();) {
                                          rt.tick();
                                          const zf::Label h8481 = it8480.label;
                                          const zf::S t8482 = it8480.target;
                                          const zf::Path hp8560 = zf::Path::one(h8481);
                                          const zf::Path p8561 = zf::Path::cat(p8559, hp8560);
                                          zf::S s8485;
                                          {
                                            zf::Acc acc8489(st);
                                            for (zf::Arcs it8486(st, t8482); it8486.next();) {
                                              rt.tick();
                                              const zf::Label h8487 = it8486.label;
                                              const zf::S t8488 = it8486.target;
                                              const zf::Path hp8562 = zf::Path::one(h8487);
                                              const zf::Path p8563 = zf::Path::cat(p8561, hp8562);
                                              const zf::Path p8564 = zf::Path::cat(K4, p8563);
                                              const zf::S s8565 = zf::mat(st, zf::uni(zf::base(s8556), zf::single(st, p8564)));
                                              zf::S s8491;
                                              {
                                                zf::Acc acc8495(st);
                                                for (zf::Arcs it8492(st, t8488); it8492.next();) {
                                                rt.tick();
                                                const zf::Label h8493 = it8492.label;
                                                const zf::S t8494 = it8492.target;
                                                const zf::Path hp8566 = zf::Path::one(h8493);
                                                zf::S s8497;
                                                {
                                                zf::Acc acc8501(st);
                                                for (zf::Arcs it8498(st, t8494); it8498.next();) {
                                                rt.tick();
                                                const zf::Label h8499 = it8498.label;
                                                const zf::S t8500 = it8498.target;
                                                const zf::Path hp8567 = zf::Path::one(h8499);
                                                const zf::Path p8568 = zf::Path::cat(hp8566, hp8567);
                                                zf::S s8503;
                                                {
                                                zf::Acc acc8507(st);
                                                for (zf::Arcs it8504(st, t8500); it8504.next();) {
                                                rt.tick();
                                                const zf::Label h8505 = it8504.label;
                                                const zf::S t8506 = it8504.target;
                                                const zf::Path hp8569 = zf::Path::one(h8505);
                                                const zf::Path p8570 = zf::Path::cat(p8568, hp8569);
                                                zf::S s8509;
                                                {
                                                zf::Acc acc8513(st);
                                                for (zf::Arcs it8510(st, t8506); it8510.next();) {
                                                rt.tick();
                                                const zf::Label h8511 = it8510.label;
                                                const zf::S t8512 = it8510.target;
                                                const zf::Path hp8571 = zf::Path::one(h8511);
                                                const zf::Path p8572 = zf::Path::cat(p8570, hp8571);
                                                const zf::Path p8573 = zf::Path::cat(K5, p8572);
                                                const zf::S s8574 = zf::mat(st, zf::uni(zf::base(s8565), zf::single(st, p8573)));
                                                zf::S s8515;
                                                {
                                                zf::Acc acc8519(st);
                                                for (zf::Arcs it8516(st, t8512); it8516.next();) {
                                                rt.tick();
                                                const zf::Label h8517 = it8516.label;
                                                const zf::S t8518 = it8516.target;
                                                const zf::Path hp8575 = zf::Path::one(h8517);
                                                zf::S s8521;
                                                {
                                                zf::Acc acc8525(st);
                                                for (zf::Arcs it8522(st, t8518); it8522.next();) {
                                                rt.tick();
                                                const zf::Label h8523 = it8522.label;
                                                const zf::S t8524 = it8522.target;
                                                const zf::Path hp8576 = zf::Path::one(h8523);
                                                const zf::Path p8577 = zf::Path::cat(hp8575, hp8576);
                                                zf::S s8527;
                                                {
                                                zf::Acc acc8531(st);
                                                for (zf::Arcs it8528(st, t8524); it8528.next();) {
                                                rt.tick();
                                                const zf::Label h8529 = it8528.label;
                                                const zf::S t8530 = it8528.target;
                                                const zf::Path hp8578 = zf::Path::one(h8529);
                                                const zf::Path p8579 = zf::Path::cat(p8577, hp8578);
                                                zf::S s8533;
                                                {
                                                zf::Acc acc8537(st);
                                                for (zf::Arcs it8534(st, t8530); it8534.next();) {
                                                rt.tick();
                                                const zf::Label h8535 = it8534.label;
                                                const zf::S t8536 = it8534.target;
                                                const zf::Path hp8580 = zf::Path::one(h8535);
                                                const zf::Path p8581 = zf::Path::cat(p8579, hp8580);
                                                const zf::Path p8582 = zf::Path::cat(K6, p8581);
                                                const zf::S s8583 = zf::mat(st, zf::uni(zf::base(s8574), zf::single(st, p8582)));
                                                const zf::S s8821 = f8585(rt, t8536, s8583);
                                                const zf::S r8538 = s8821;
                                                acc8537.add(r8538);
                                                }
                                                s8533 = acc8537.done();
                                                }
                                                const zf::S r8532 = s8533;
                                                acc8531.add(r8532);
                                                }
                                                s8527 = acc8531.done();
                                                }
                                                const zf::S r8526 = s8527;
                                                acc8525.add(r8526);
                                                }
                                                s8521 = acc8525.done();
                                                }
                                                const zf::S r8520 = s8521;
                                                acc8519.add(r8520);
                                                }
                                                s8515 = acc8519.done();
                                                }
                                                const zf::S r8514 = s8515;
                                                acc8513.add(r8514);
                                                }
                                                s8509 = acc8513.done();
                                                }
                                                const zf::S r8508 = s8509;
                                                acc8507.add(r8508);
                                                }
                                                s8503 = acc8507.done();
                                                }
                                                const zf::S r8502 = s8503;
                                                acc8501.add(r8502);
                                                }
                                                s8497 = acc8501.done();
                                                }
                                                const zf::S r8496 = s8497;
                                                acc8495.add(r8496);
                                                }
                                                s8491 = acc8495.done();
                                              }
                                              const zf::S r8490 = s8491;
                                              acc8489.add(r8490);
                                            }
                                            s8485 = acc8489.done();
                                          }
                                          const zf::S r8484 = s8485;
                                          acc8483.add(r8484);
                                        }
                                        s8479 = acc8483.done();
                                      }
                                      const zf::S r8478 = s8479;
                                      acc8477.add(r8478);
                                    }
                                    s8473 = acc8477.done();
                                  }
                                  const zf::S r8472 = s8473;
                                  acc8471.add(r8472);
                                }
                                s8467 = acc8471.done();
                              }
                              const zf::S r8466 = s8467;
                              acc8465.add(r8466);
                            }
                            s8461 = acc8465.done();
                          }
                          const zf::S r8460 = s8461;
                          acc8459.add(r8460);
                        }
                        s8455 = acc8459.done();
                      }
                      const zf::S r8454 = s8455;
                      acc8453.add(r8454);
                    }
                    s8449 = acc8453.done();
                  }
                  const zf::S r8448 = s8449;
                  acc8447.add(r8448);
                }
                s8443 = acc8447.done();
              }
              const zf::S r8442 = s8443;
              acc8441.add(r8442);
            }
            s8437 = acc8441.done();
          }
          const zf::S r8436 = s8437;
          acc8435.add(r8436);
        }
        s8431 = acc8435.done();
      }
      const zf::S r8430 = s8431;
      acc8429.add(r8430);
    }
    s8425 = acc8429.done();
  }
  return s8425;
}
static zf::S f642(zf::Rt& rt, zf::S q582, const zf::Path& q586, const zf::Path& q622, zf::S q623, zf::S q624, zf::S q625, zf::S q626, zf::S q627, zf::S q628, zf::S q629, zf::S q630, zf::S q631, zf::S q632, zf::S q633, zf::S q634, zf::S q635, zf::S q636, zf::S q637, zf::S q638, zf::S q639, const zf::Path& q640, zf::S q641) {
  zf::Store& st = rt.st;
  zf::S s643;
  {
    zf::Acc acc647(st);
    for (zf::Arcs it644(st, q582); it644.next();) {
      rt.tick();
      const zf::Label h645 = it644.label;
      const zf::S t646 = it644.target;
      const zf::Path hp682 = zf::Path::one(h645);
      const zf::Path p683 = zf::Path::cat(q586, hp682);
      zf::S s649;
      {
        zf::Acc acc653(st);
        for (zf::Arcs it650(st, t646); it650.next();) {
          rt.tick();
          const zf::Label h651 = it650.label;
          const zf::S t652 = it650.target;
          const zf::Path hp684 = zf::Path::one(h651);
          const zf::Path p685 = zf::Path::cat(p683, hp684);
          const zf::Path p686 = zf::Path::cat(q622, p685);
          zf::S s655;
          {
            zf::Acc acc659(st);
            for (zf::Arcs it656(st, t652); it656.next();) {
              rt.tick();
              const zf::Label h657 = it656.label;
              const zf::S t658 = it656.target;
              const zf::Path hp687 = zf::Path::one(h657);
              zf::S s661;
              {
                zf::Acc acc665(st);
                for (zf::Arcs it662(st, t658); it662.next();) {
                  rt.tick();
                  const zf::Label h663 = it662.label;
                  const zf::S t664 = it662.target;
                  const zf::Path hp688 = zf::Path::one(h663);
                  const zf::Path p689 = zf::Path::cat(hp687, hp688);
                  zf::S s667;
                  {
                    zf::Acc acc671(st);
                    for (zf::Arcs it668(st, t664); it668.next();) {
                      rt.tick();
                      const zf::Label h669 = it668.label;
                      const zf::S t670 = it668.target;
                      const zf::Path hp690 = zf::Path::one(h669);
                      const zf::Path p691 = zf::Path::cat(p689, hp690);
                      zf::S s673;
                      {
                        zf::Acc acc677(st);
                        for (zf::Arcs it674(st, t670); it674.next();) {
                          rt.tick();
                          const zf::Label h675 = it674.label;
                          const zf::S t676 = it674.target;
                          const zf::Path hp692 = zf::Path::one(h675);
                          const zf::Path p693 = zf::Path::cat(p691, hp692);
                          const zf::Path p694 = zf::Path::cat(p686, p693);
                          const zf::S s695 = zf::mat(st, zf::single(st, p694));
                          zf::S s681;
                          {
                            zf::Acc acc699(st);
                            for (zf::Arcs it696(st, s695); it696.next();) {
                              rt.tick();
                              const zf::Label h697 = it696.label;
                              const zf::S t698 = it696.target;
                              const zf::Path hp776 = zf::Path::one(h697);
                              zf::S s701;
                              {
                                zf::Acc acc705(st);
                                for (zf::Arcs it702(st, t698); it702.next();) {
                                  rt.tick();
                                  const zf::Label h703 = it702.label;
                                  const zf::S t704 = it702.target;
                                  const zf::Path hp777 = zf::Path::one(h703);
                                  const zf::Path p778 = zf::Path::cat(hp776, hp777);
                                  zf::S s707;
                                  {
                                    zf::Acc acc711(st);
                                    for (zf::Arcs it708(st, t704); it708.next();) {
                                      rt.tick();
                                      const zf::Label h709 = it708.label;
                                      const zf::S t710 = it708.target;
                                      const zf::Path hp779 = zf::Path::one(h709);
                                      const zf::Path p780 = zf::Path::cat(p778, hp779);
                                      zf::S s713;
                                      {
                                        zf::Acc acc717(st);
                                        for (zf::Arcs it714(st, t710); it714.next();) {
                                          rt.tick();
                                          const zf::Label h715 = it714.label;
                                          const zf::S t716 = it714.target;
                                          const zf::Path hp781 = zf::Path::one(h715);
                                          const zf::Path p782 = zf::Path::cat(p780, hp781);
                                          const zf::Path p783 = zf::Path::cat(K0, p782);
                                          const zf::S s784 = zf::mat(st, zf::uni(zf::base(L0), zf::single(st, p783)));
                                          zf::S s719;
                                          {
                                            zf::Acc acc723(st);
                                            for (zf::Arcs it720(st, t716); it720.next();) {
                                              rt.tick();
                                              const zf::Label h721 = it720.label;
                                              const zf::S t722 = it720.target;
                                              const zf::Path hp785 = zf::Path::one(h721);
                                              zf::S s725;
                                              {
                                                zf::Acc acc729(st);
                                                for (zf::Arcs it726(st, t722); it726.next();) {
                                                rt.tick();
                                                const zf::Label h727 = it726.label;
                                                const zf::S t728 = it726.target;
                                                const zf::Path hp786 = zf::Path::one(h727);
                                                const zf::Path p787 = zf::Path::cat(hp785, hp786);
                                                zf::S s731;
                                                {
                                                zf::Acc acc735(st);
                                                for (zf::Arcs it732(st, t728); it732.next();) {
                                                rt.tick();
                                                const zf::Label h733 = it732.label;
                                                const zf::S t734 = it732.target;
                                                const zf::Path hp788 = zf::Path::one(h733);
                                                const zf::Path p789 = zf::Path::cat(p787, hp788);
                                                zf::S s737;
                                                {
                                                zf::Acc acc741(st);
                                                for (zf::Arcs it738(st, t734); it738.next();) {
                                                rt.tick();
                                                const zf::Label h739 = it738.label;
                                                const zf::S t740 = it738.target;
                                                const zf::Path hp790 = zf::Path::one(h739);
                                                const zf::Path p791 = zf::Path::cat(p789, hp790);
                                                const zf::Path p792 = zf::Path::cat(K1, p791);
                                                const zf::S s793 = zf::mat(st, zf::uni(zf::base(s784), zf::single(st, p792)));
                                                zf::S s743;
                                                {
                                                zf::Acc acc747(st);
                                                for (zf::Arcs it744(st, t740); it744.next();) {
                                                rt.tick();
                                                const zf::Label h745 = it744.label;
                                                const zf::S t746 = it744.target;
                                                const zf::Path hp794 = zf::Path::one(h745);
                                                zf::S s749;
                                                {
                                                zf::Acc acc753(st);
                                                for (zf::Arcs it750(st, t746); it750.next();) {
                                                rt.tick();
                                                const zf::Label h751 = it750.label;
                                                const zf::S t752 = it750.target;
                                                const zf::Path hp795 = zf::Path::one(h751);
                                                const zf::Path p796 = zf::Path::cat(hp794, hp795);
                                                zf::S s755;
                                                {
                                                zf::Acc acc759(st);
                                                for (zf::Arcs it756(st, t752); it756.next();) {
                                                rt.tick();
                                                const zf::Label h757 = it756.label;
                                                const zf::S t758 = it756.target;
                                                const zf::Path hp797 = zf::Path::one(h757);
                                                const zf::Path p798 = zf::Path::cat(p796, hp797);
                                                zf::S s761;
                                                {
                                                zf::Acc acc765(st);
                                                for (zf::Arcs it762(st, t758); it762.next();) {
                                                rt.tick();
                                                const zf::Label h763 = it762.label;
                                                const zf::S t764 = it762.target;
                                                const zf::Path hp799 = zf::Path::one(h763);
                                                const zf::Path p800 = zf::Path::cat(p798, hp799);
                                                const zf::Path p801 = zf::Path::cat(K2, p800);
                                                const zf::S s802 = zf::mat(st, zf::uni(zf::base(s793), zf::single(st, p801)));
                                                zf::S s767;
                                                {
                                                zf::Acc acc771(st);
                                                for (zf::Arcs it768(st, t764); it768.next();) {
                                                rt.tick();
                                                const zf::Label h769 = it768.label;
                                                const zf::S t770 = it768.target;
                                                const zf::Path hp774 = zf::Path::one(h769);
                                                const zf::S s1202 = f804(rt, t770, hp774, s802);
                                                const zf::S r772 = s1202;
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
                                      const zf::S r712 = s713;
                                      acc711.add(r712);
                                    }
                                    s707 = acc711.done();
                                  }
                                  const zf::S r706 = s707;
                                  acc705.add(r706);
                                }
                                s701 = acc705.done();
                              }
                              const zf::S r700 = s701;
                              acc699.add(r700);
                            }
                            s681 = acc699.done();
                          }
                          zf::S s1203;
                          {
                            zf::Acc acc1207(st);
                            for (zf::Arcs it1204(st, s695); it1204.next();) {
                              rt.tick();
                              const zf::Label h1205 = it1204.label;
                              const zf::S t1206 = it1204.target;
                              const zf::Path hp1284 = zf::Path::one(h1205);
                              zf::S s1209;
                              {
                                zf::Acc acc1213(st);
                                for (zf::Arcs it1210(st, t1206); it1210.next();) {
                                  rt.tick();
                                  const zf::Label h1211 = it1210.label;
                                  const zf::S t1212 = it1210.target;
                                  const zf::Path hp1285 = zf::Path::one(h1211);
                                  const zf::Path p1286 = zf::Path::cat(hp1284, hp1285);
                                  zf::S s1215;
                                  {
                                    zf::Acc acc1219(st);
                                    for (zf::Arcs it1216(st, t1212); it1216.next();) {
                                      rt.tick();
                                      const zf::Label h1217 = it1216.label;
                                      const zf::S t1218 = it1216.target;
                                      const zf::Path hp1287 = zf::Path::one(h1217);
                                      const zf::Path p1288 = zf::Path::cat(p1286, hp1287);
                                      zf::S s1221;
                                      {
                                        zf::Acc acc1225(st);
                                        for (zf::Arcs it1222(st, t1218); it1222.next();) {
                                          rt.tick();
                                          const zf::Label h1223 = it1222.label;
                                          const zf::S t1224 = it1222.target;
                                          const zf::Path hp1289 = zf::Path::one(h1223);
                                          const zf::Path p1290 = zf::Path::cat(p1288, hp1289);
                                          const zf::Path p1291 = zf::Path::cat(K15, p1290);
                                          const zf::S s1292 = zf::mat(st, zf::uni(zf::base(L2), zf::single(st, p1291)));
                                          zf::S s1227;
                                          {
                                            zf::Acc acc1231(st);
                                            for (zf::Arcs it1228(st, t1224); it1228.next();) {
                                              rt.tick();
                                              const zf::Label h1229 = it1228.label;
                                              const zf::S t1230 = it1228.target;
                                              const zf::Path hp1293 = zf::Path::one(h1229);
                                              zf::S s1233;
                                              {
                                                zf::Acc acc1237(st);
                                                for (zf::Arcs it1234(st, t1230); it1234.next();) {
                                                rt.tick();
                                                const zf::Label h1235 = it1234.label;
                                                const zf::S t1236 = it1234.target;
                                                const zf::Path hp1294 = zf::Path::one(h1235);
                                                const zf::Path p1295 = zf::Path::cat(hp1293, hp1294);
                                                zf::S s1239;
                                                {
                                                zf::Acc acc1243(st);
                                                for (zf::Arcs it1240(st, t1236); it1240.next();) {
                                                rt.tick();
                                                const zf::Label h1241 = it1240.label;
                                                const zf::S t1242 = it1240.target;
                                                const zf::Path hp1296 = zf::Path::one(h1241);
                                                const zf::Path p1297 = zf::Path::cat(p1295, hp1296);
                                                zf::S s1245;
                                                {
                                                zf::Acc acc1249(st);
                                                for (zf::Arcs it1246(st, t1242); it1246.next();) {
                                                rt.tick();
                                                const zf::Label h1247 = it1246.label;
                                                const zf::S t1248 = it1246.target;
                                                const zf::Path hp1298 = zf::Path::one(h1247);
                                                const zf::Path p1299 = zf::Path::cat(p1297, hp1298);
                                                const zf::Path p1300 = zf::Path::cat(K1, p1299);
                                                const zf::S s1301 = zf::mat(st, zf::uni(zf::base(s1292), zf::single(st, p1300)));
                                                zf::S s1251;
                                                {
                                                zf::Acc acc1255(st);
                                                for (zf::Arcs it1252(st, t1248); it1252.next();) {
                                                rt.tick();
                                                const zf::Label h1253 = it1252.label;
                                                const zf::S t1254 = it1252.target;
                                                const zf::Path hp1302 = zf::Path::one(h1253);
                                                zf::S s1257;
                                                {
                                                zf::Acc acc1261(st);
                                                for (zf::Arcs it1258(st, t1254); it1258.next();) {
                                                rt.tick();
                                                const zf::Label h1259 = it1258.label;
                                                const zf::S t1260 = it1258.target;
                                                const zf::Path hp1303 = zf::Path::one(h1259);
                                                const zf::Path p1304 = zf::Path::cat(hp1302, hp1303);
                                                zf::S s1263;
                                                {
                                                zf::Acc acc1267(st);
                                                for (zf::Arcs it1264(st, t1260); it1264.next();) {
                                                rt.tick();
                                                const zf::Label h1265 = it1264.label;
                                                const zf::S t1266 = it1264.target;
                                                const zf::Path hp1305 = zf::Path::one(h1265);
                                                const zf::Path p1306 = zf::Path::cat(p1304, hp1305);
                                                zf::S s1269;
                                                {
                                                zf::Acc acc1273(st);
                                                for (zf::Arcs it1270(st, t1266); it1270.next();) {
                                                rt.tick();
                                                const zf::Label h1271 = it1270.label;
                                                const zf::S t1272 = it1270.target;
                                                const zf::Path hp1307 = zf::Path::one(h1271);
                                                const zf::Path p1308 = zf::Path::cat(p1306, hp1307);
                                                const zf::Path p1309 = zf::Path::cat(K2, p1308);
                                                const zf::S s1310 = zf::mat(st, zf::uni(zf::base(s1301), zf::single(st, p1309)));
                                                zf::S s1275;
                                                {
                                                zf::Acc acc1279(st);
                                                for (zf::Arcs it1276(st, t1272); it1276.next();) {
                                                rt.tick();
                                                const zf::Label h1277 = it1276.label;
                                                const zf::S t1278 = it1276.target;
                                                const zf::Path hp1282 = zf::Path::one(h1277);
                                                const zf::S s1710 = f1312(rt, t1278, hp1282, s1310);
                                                const zf::S r1280 = s1710;
                                                acc1279.add(r1280);
                                                }
                                                s1275 = acc1279.done();
                                                }
                                                const zf::S r1274 = s1275;
                                                acc1273.add(r1274);
                                                }
                                                s1269 = acc1273.done();
                                                }
                                                const zf::S r1268 = s1269;
                                                acc1267.add(r1268);
                                                }
                                                s1263 = acc1267.done();
                                                }
                                                const zf::S r1262 = s1263;
                                                acc1261.add(r1262);
                                                }
                                                s1257 = acc1261.done();
                                                }
                                                const zf::S r1256 = s1257;
                                                acc1255.add(r1256);
                                                }
                                                s1251 = acc1255.done();
                                                }
                                                const zf::S r1250 = s1251;
                                                acc1249.add(r1250);
                                                }
                                                s1245 = acc1249.done();
                                                }
                                                const zf::S r1244 = s1245;
                                                acc1243.add(r1244);
                                                }
                                                s1239 = acc1243.done();
                                                }
                                                const zf::S r1238 = s1239;
                                                acc1237.add(r1238);
                                                }
                                                s1233 = acc1237.done();
                                              }
                                              const zf::S r1232 = s1233;
                                              acc1231.add(r1232);
                                            }
                                            s1227 = acc1231.done();
                                          }
                                          const zf::S r1226 = s1227;
                                          acc1225.add(r1226);
                                        }
                                        s1221 = acc1225.done();
                                      }
                                      const zf::S r1220 = s1221;
                                      acc1219.add(r1220);
                                    }
                                    s1215 = acc1219.done();
                                  }
                                  const zf::S r1214 = s1215;
                                  acc1213.add(r1214);
                                }
                                s1209 = acc1213.done();
                              }
                              const zf::S r1208 = s1209;
                              acc1207.add(r1208);
                            }
                            s1203 = acc1207.done();
                          }
                          zf::S s1711;
                          {
                            zf::Acc acc1715(st);
                            for (zf::Arcs it1712(st, s695); it1712.next();) {
                              rt.tick();
                              const zf::Label h1713 = it1712.label;
                              const zf::S t1714 = it1712.target;
                              const zf::Path hp1792 = zf::Path::one(h1713);
                              zf::S s1717;
                              {
                                zf::Acc acc1721(st);
                                for (zf::Arcs it1718(st, t1714); it1718.next();) {
                                  rt.tick();
                                  const zf::Label h1719 = it1718.label;
                                  const zf::S t1720 = it1718.target;
                                  const zf::Path hp1793 = zf::Path::one(h1719);
                                  const zf::Path p1794 = zf::Path::cat(hp1792, hp1793);
                                  zf::S s1723;
                                  {
                                    zf::Acc acc1727(st);
                                    for (zf::Arcs it1724(st, t1720); it1724.next();) {
                                      rt.tick();
                                      const zf::Label h1725 = it1724.label;
                                      const zf::S t1726 = it1724.target;
                                      const zf::Path hp1795 = zf::Path::one(h1725);
                                      const zf::Path p1796 = zf::Path::cat(p1794, hp1795);
                                      zf::S s1729;
                                      {
                                        zf::Acc acc1733(st);
                                        for (zf::Arcs it1730(st, t1726); it1730.next();) {
                                          rt.tick();
                                          const zf::Label h1731 = it1730.label;
                                          const zf::S t1732 = it1730.target;
                                          const zf::Path hp1797 = zf::Path::one(h1731);
                                          const zf::Path p1798 = zf::Path::cat(p1796, hp1797);
                                          const zf::Path p1799 = zf::Path::cat(K15, p1798);
                                          const zf::S s1800 = zf::mat(st, zf::uni(zf::base(L4), zf::single(st, p1799)));
                                          zf::S s1735;
                                          {
                                            zf::Acc acc1739(st);
                                            for (zf::Arcs it1736(st, t1732); it1736.next();) {
                                              rt.tick();
                                              const zf::Label h1737 = it1736.label;
                                              const zf::S t1738 = it1736.target;
                                              const zf::Path hp1801 = zf::Path::one(h1737);
                                              zf::S s1741;
                                              {
                                                zf::Acc acc1745(st);
                                                for (zf::Arcs it1742(st, t1738); it1742.next();) {
                                                rt.tick();
                                                const zf::Label h1743 = it1742.label;
                                                const zf::S t1744 = it1742.target;
                                                const zf::Path hp1802 = zf::Path::one(h1743);
                                                const zf::Path p1803 = zf::Path::cat(hp1801, hp1802);
                                                zf::S s1747;
                                                {
                                                zf::Acc acc1751(st);
                                                for (zf::Arcs it1748(st, t1744); it1748.next();) {
                                                rt.tick();
                                                const zf::Label h1749 = it1748.label;
                                                const zf::S t1750 = it1748.target;
                                                const zf::Path hp1804 = zf::Path::one(h1749);
                                                const zf::Path p1805 = zf::Path::cat(p1803, hp1804);
                                                zf::S s1753;
                                                {
                                                zf::Acc acc1757(st);
                                                for (zf::Arcs it1754(st, t1750); it1754.next();) {
                                                rt.tick();
                                                const zf::Label h1755 = it1754.label;
                                                const zf::S t1756 = it1754.target;
                                                const zf::Path hp1806 = zf::Path::one(h1755);
                                                const zf::Path p1807 = zf::Path::cat(p1805, hp1806);
                                                const zf::Path p1808 = zf::Path::cat(K0, p1807);
                                                const zf::S s1809 = zf::mat(st, zf::uni(zf::base(s1800), zf::single(st, p1808)));
                                                zf::S s1759;
                                                {
                                                zf::Acc acc1763(st);
                                                for (zf::Arcs it1760(st, t1756); it1760.next();) {
                                                rt.tick();
                                                const zf::Label h1761 = it1760.label;
                                                const zf::S t1762 = it1760.target;
                                                const zf::Path hp1810 = zf::Path::one(h1761);
                                                zf::S s1765;
                                                {
                                                zf::Acc acc1769(st);
                                                for (zf::Arcs it1766(st, t1762); it1766.next();) {
                                                rt.tick();
                                                const zf::Label h1767 = it1766.label;
                                                const zf::S t1768 = it1766.target;
                                                const zf::Path hp1811 = zf::Path::one(h1767);
                                                const zf::Path p1812 = zf::Path::cat(hp1810, hp1811);
                                                zf::S s1771;
                                                {
                                                zf::Acc acc1775(st);
                                                for (zf::Arcs it1772(st, t1768); it1772.next();) {
                                                rt.tick();
                                                const zf::Label h1773 = it1772.label;
                                                const zf::S t1774 = it1772.target;
                                                const zf::Path hp1813 = zf::Path::one(h1773);
                                                const zf::Path p1814 = zf::Path::cat(p1812, hp1813);
                                                zf::S s1777;
                                                {
                                                zf::Acc acc1781(st);
                                                for (zf::Arcs it1778(st, t1774); it1778.next();) {
                                                rt.tick();
                                                const zf::Label h1779 = it1778.label;
                                                const zf::S t1780 = it1778.target;
                                                const zf::Path hp1815 = zf::Path::one(h1779);
                                                const zf::Path p1816 = zf::Path::cat(p1814, hp1815);
                                                const zf::Path p1817 = zf::Path::cat(K2, p1816);
                                                const zf::S s1818 = zf::mat(st, zf::uni(zf::base(s1809), zf::single(st, p1817)));
                                                zf::S s1783;
                                                {
                                                zf::Acc acc1787(st);
                                                for (zf::Arcs it1784(st, t1780); it1784.next();) {
                                                rt.tick();
                                                const zf::Label h1785 = it1784.label;
                                                const zf::S t1786 = it1784.target;
                                                const zf::Path hp1790 = zf::Path::one(h1785);
                                                const zf::S s2218 = f1820(rt, t1786, hp1790, s1818);
                                                const zf::S r1788 = s2218;
                                                acc1787.add(r1788);
                                                }
                                                s1783 = acc1787.done();
                                                }
                                                const zf::S r1782 = s1783;
                                                acc1781.add(r1782);
                                                }
                                                s1777 = acc1781.done();
                                                }
                                                const zf::S r1776 = s1777;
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
                                        s1729 = acc1733.done();
                                      }
                                      const zf::S r1728 = s1729;
                                      acc1727.add(r1728);
                                    }
                                    s1723 = acc1727.done();
                                  }
                                  const zf::S r1722 = s1723;
                                  acc1721.add(r1722);
                                }
                                s1717 = acc1721.done();
                              }
                              const zf::S r1716 = s1717;
                              acc1715.add(r1716);
                            }
                            s1711 = acc1715.done();
                          }
                          zf::S s2219;
                          {
                            zf::Acc acc2223(st);
                            for (zf::Arcs it2220(st, s695); it2220.next();) {
                              rt.tick();
                              const zf::Label h2221 = it2220.label;
                              const zf::S t2222 = it2220.target;
                              const zf::Path hp2300 = zf::Path::one(h2221);
                              zf::S s2225;
                              {
                                zf::Acc acc2229(st);
                                for (zf::Arcs it2226(st, t2222); it2226.next();) {
                                  rt.tick();
                                  const zf::Label h2227 = it2226.label;
                                  const zf::S t2228 = it2226.target;
                                  const zf::Path hp2301 = zf::Path::one(h2227);
                                  const zf::Path p2302 = zf::Path::cat(hp2300, hp2301);
                                  zf::S s2231;
                                  {
                                    zf::Acc acc2235(st);
                                    for (zf::Arcs it2232(st, t2228); it2232.next();) {
                                      rt.tick();
                                      const zf::Label h2233 = it2232.label;
                                      const zf::S t2234 = it2232.target;
                                      const zf::Path hp2303 = zf::Path::one(h2233);
                                      const zf::Path p2304 = zf::Path::cat(p2302, hp2303);
                                      zf::S s2237;
                                      {
                                        zf::Acc acc2241(st);
                                        for (zf::Arcs it2238(st, t2234); it2238.next();) {
                                          rt.tick();
                                          const zf::Label h2239 = it2238.label;
                                          const zf::S t2240 = it2238.target;
                                          const zf::Path hp2305 = zf::Path::one(h2239);
                                          const zf::Path p2306 = zf::Path::cat(p2304, hp2305);
                                          const zf::Path p2307 = zf::Path::cat(K15, p2306);
                                          const zf::S s2308 = zf::mat(st, zf::uni(zf::base(L6), zf::single(st, p2307)));
                                          zf::S s2243;
                                          {
                                            zf::Acc acc2247(st);
                                            for (zf::Arcs it2244(st, t2240); it2244.next();) {
                                              rt.tick();
                                              const zf::Label h2245 = it2244.label;
                                              const zf::S t2246 = it2244.target;
                                              const zf::Path hp2309 = zf::Path::one(h2245);
                                              zf::S s2249;
                                              {
                                                zf::Acc acc2253(st);
                                                for (zf::Arcs it2250(st, t2246); it2250.next();) {
                                                rt.tick();
                                                const zf::Label h2251 = it2250.label;
                                                const zf::S t2252 = it2250.target;
                                                const zf::Path hp2310 = zf::Path::one(h2251);
                                                const zf::Path p2311 = zf::Path::cat(hp2309, hp2310);
                                                zf::S s2255;
                                                {
                                                zf::Acc acc2259(st);
                                                for (zf::Arcs it2256(st, t2252); it2256.next();) {
                                                rt.tick();
                                                const zf::Label h2257 = it2256.label;
                                                const zf::S t2258 = it2256.target;
                                                const zf::Path hp2312 = zf::Path::one(h2257);
                                                const zf::Path p2313 = zf::Path::cat(p2311, hp2312);
                                                zf::S s2261;
                                                {
                                                zf::Acc acc2265(st);
                                                for (zf::Arcs it2262(st, t2258); it2262.next();) {
                                                rt.tick();
                                                const zf::Label h2263 = it2262.label;
                                                const zf::S t2264 = it2262.target;
                                                const zf::Path hp2314 = zf::Path::one(h2263);
                                                const zf::Path p2315 = zf::Path::cat(p2313, hp2314);
                                                const zf::Path p2316 = zf::Path::cat(K0, p2315);
                                                const zf::S s2317 = zf::mat(st, zf::uni(zf::base(s2308), zf::single(st, p2316)));
                                                zf::S s2267;
                                                {
                                                zf::Acc acc2271(st);
                                                for (zf::Arcs it2268(st, t2264); it2268.next();) {
                                                rt.tick();
                                                const zf::Label h2269 = it2268.label;
                                                const zf::S t2270 = it2268.target;
                                                const zf::Path hp2318 = zf::Path::one(h2269);
                                                zf::S s2273;
                                                {
                                                zf::Acc acc2277(st);
                                                for (zf::Arcs it2274(st, t2270); it2274.next();) {
                                                rt.tick();
                                                const zf::Label h2275 = it2274.label;
                                                const zf::S t2276 = it2274.target;
                                                const zf::Path hp2319 = zf::Path::one(h2275);
                                                const zf::Path p2320 = zf::Path::cat(hp2318, hp2319);
                                                zf::S s2279;
                                                {
                                                zf::Acc acc2283(st);
                                                for (zf::Arcs it2280(st, t2276); it2280.next();) {
                                                rt.tick();
                                                const zf::Label h2281 = it2280.label;
                                                const zf::S t2282 = it2280.target;
                                                const zf::Path hp2321 = zf::Path::one(h2281);
                                                const zf::Path p2322 = zf::Path::cat(p2320, hp2321);
                                                zf::S s2285;
                                                {
                                                zf::Acc acc2289(st);
                                                for (zf::Arcs it2286(st, t2282); it2286.next();) {
                                                rt.tick();
                                                const zf::Label h2287 = it2286.label;
                                                const zf::S t2288 = it2286.target;
                                                const zf::Path hp2323 = zf::Path::one(h2287);
                                                const zf::Path p2324 = zf::Path::cat(p2322, hp2323);
                                                const zf::Path p2325 = zf::Path::cat(K1, p2324);
                                                const zf::S s2326 = zf::mat(st, zf::uni(zf::base(s2317), zf::single(st, p2325)));
                                                zf::S s2291;
                                                {
                                                zf::Acc acc2295(st);
                                                for (zf::Arcs it2292(st, t2288); it2292.next();) {
                                                rt.tick();
                                                const zf::Label h2293 = it2292.label;
                                                const zf::S t2294 = it2292.target;
                                                const zf::Path hp2298 = zf::Path::one(h2293);
                                                const zf::S s2726 = f2328(rt, t2294, hp2298, s2326);
                                                const zf::S r2296 = s2726;
                                                acc2295.add(r2296);
                                                }
                                                s2291 = acc2295.done();
                                                }
                                                const zf::S r2290 = s2291;
                                                acc2289.add(r2290);
                                                }
                                                s2285 = acc2289.done();
                                                }
                                                const zf::S r2284 = s2285;
                                                acc2283.add(r2284);
                                                }
                                                s2279 = acc2283.done();
                                                }
                                                const zf::S r2278 = s2279;
                                                acc2277.add(r2278);
                                                }
                                                s2273 = acc2277.done();
                                                }
                                                const zf::S r2272 = s2273;
                                                acc2271.add(r2272);
                                                }
                                                s2267 = acc2271.done();
                                                }
                                                const zf::S r2266 = s2267;
                                                acc2265.add(r2266);
                                                }
                                                s2261 = acc2265.done();
                                                }
                                                const zf::S r2260 = s2261;
                                                acc2259.add(r2260);
                                                }
                                                s2255 = acc2259.done();
                                                }
                                                const zf::S r2254 = s2255;
                                                acc2253.add(r2254);
                                                }
                                                s2249 = acc2253.done();
                                              }
                                              const zf::S r2248 = s2249;
                                              acc2247.add(r2248);
                                            }
                                            s2243 = acc2247.done();
                                          }
                                          const zf::S r2242 = s2243;
                                          acc2241.add(r2242);
                                        }
                                        s2237 = acc2241.done();
                                      }
                                      const zf::S r2236 = s2237;
                                      acc2235.add(r2236);
                                    }
                                    s2231 = acc2235.done();
                                  }
                                  const zf::S r2230 = s2231;
                                  acc2229.add(r2230);
                                }
                                s2225 = acc2229.done();
                              }
                              const zf::S r2224 = s2225;
                              acc2223.add(r2224);
                            }
                            s2219 = acc2223.done();
                          }
                          zf::S s2727;
                          {
                            zf::Acc acc2731(st);
                            for (zf::Arcs it2728(st, s695); it2728.next();) {
                              rt.tick();
                              const zf::Label h2729 = it2728.label;
                              const zf::S t2730 = it2728.target;
                              const zf::Path hp2808 = zf::Path::one(h2729);
                              zf::S s2733;
                              {
                                zf::Acc acc2737(st);
                                for (zf::Arcs it2734(st, t2730); it2734.next();) {
                                  rt.tick();
                                  const zf::Label h2735 = it2734.label;
                                  const zf::S t2736 = it2734.target;
                                  const zf::Path hp2809 = zf::Path::one(h2735);
                                  const zf::Path p2810 = zf::Path::cat(hp2808, hp2809);
                                  zf::S s2739;
                                  {
                                    zf::Acc acc2743(st);
                                    for (zf::Arcs it2740(st, t2736); it2740.next();) {
                                      rt.tick();
                                      const zf::Label h2741 = it2740.label;
                                      const zf::S t2742 = it2740.target;
                                      const zf::Path hp2811 = zf::Path::one(h2741);
                                      const zf::Path p2812 = zf::Path::cat(p2810, hp2811);
                                      zf::S s2745;
                                      {
                                        zf::Acc acc2749(st);
                                        for (zf::Arcs it2746(st, t2742); it2746.next();) {
                                          rt.tick();
                                          const zf::Label h2747 = it2746.label;
                                          const zf::S t2748 = it2746.target;
                                          const zf::Path hp2813 = zf::Path::one(h2747);
                                          const zf::Path p2814 = zf::Path::cat(p2812, hp2813);
                                          const zf::Path p2815 = zf::Path::cat(K15, p2814);
                                          const zf::S s2816 = zf::mat(st, zf::uni(zf::base(L8), zf::single(st, p2815)));
                                          zf::S s2751;
                                          {
                                            zf::Acc acc2755(st);
                                            for (zf::Arcs it2752(st, t2748); it2752.next();) {
                                              rt.tick();
                                              const zf::Label h2753 = it2752.label;
                                              const zf::S t2754 = it2752.target;
                                              const zf::Path hp2817 = zf::Path::one(h2753);
                                              zf::S s2757;
                                              {
                                                zf::Acc acc2761(st);
                                                for (zf::Arcs it2758(st, t2754); it2758.next();) {
                                                rt.tick();
                                                const zf::Label h2759 = it2758.label;
                                                const zf::S t2760 = it2758.target;
                                                const zf::Path hp2818 = zf::Path::one(h2759);
                                                const zf::Path p2819 = zf::Path::cat(hp2817, hp2818);
                                                zf::S s2763;
                                                {
                                                zf::Acc acc2767(st);
                                                for (zf::Arcs it2764(st, t2760); it2764.next();) {
                                                rt.tick();
                                                const zf::Label h2765 = it2764.label;
                                                const zf::S t2766 = it2764.target;
                                                const zf::Path hp2820 = zf::Path::one(h2765);
                                                const zf::Path p2821 = zf::Path::cat(p2819, hp2820);
                                                zf::S s2769;
                                                {
                                                zf::Acc acc2773(st);
                                                for (zf::Arcs it2770(st, t2766); it2770.next();) {
                                                rt.tick();
                                                const zf::Label h2771 = it2770.label;
                                                const zf::S t2772 = it2770.target;
                                                const zf::Path hp2822 = zf::Path::one(h2771);
                                                const zf::Path p2823 = zf::Path::cat(p2821, hp2822);
                                                const zf::Path p2824 = zf::Path::cat(K0, p2823);
                                                const zf::S s2825 = zf::mat(st, zf::uni(zf::base(s2816), zf::single(st, p2824)));
                                                zf::S s2775;
                                                {
                                                zf::Acc acc2779(st);
                                                for (zf::Arcs it2776(st, t2772); it2776.next();) {
                                                rt.tick();
                                                const zf::Label h2777 = it2776.label;
                                                const zf::S t2778 = it2776.target;
                                                const zf::Path hp2826 = zf::Path::one(h2777);
                                                zf::S s2781;
                                                {
                                                zf::Acc acc2785(st);
                                                for (zf::Arcs it2782(st, t2778); it2782.next();) {
                                                rt.tick();
                                                const zf::Label h2783 = it2782.label;
                                                const zf::S t2784 = it2782.target;
                                                const zf::Path hp2827 = zf::Path::one(h2783);
                                                const zf::Path p2828 = zf::Path::cat(hp2826, hp2827);
                                                zf::S s2787;
                                                {
                                                zf::Acc acc2791(st);
                                                for (zf::Arcs it2788(st, t2784); it2788.next();) {
                                                rt.tick();
                                                const zf::Label h2789 = it2788.label;
                                                const zf::S t2790 = it2788.target;
                                                const zf::Path hp2829 = zf::Path::one(h2789);
                                                const zf::Path p2830 = zf::Path::cat(p2828, hp2829);
                                                zf::S s2793;
                                                {
                                                zf::Acc acc2797(st);
                                                for (zf::Arcs it2794(st, t2790); it2794.next();) {
                                                rt.tick();
                                                const zf::Label h2795 = it2794.label;
                                                const zf::S t2796 = it2794.target;
                                                const zf::Path hp2831 = zf::Path::one(h2795);
                                                const zf::Path p2832 = zf::Path::cat(p2830, hp2831);
                                                const zf::Path p2833 = zf::Path::cat(K1, p2832);
                                                const zf::S s2834 = zf::mat(st, zf::uni(zf::base(s2825), zf::single(st, p2833)));
                                                zf::S s2799;
                                                {
                                                zf::Acc acc2803(st);
                                                for (zf::Arcs it2800(st, t2796); it2800.next();) {
                                                rt.tick();
                                                const zf::Label h2801 = it2800.label;
                                                const zf::S t2802 = it2800.target;
                                                const zf::Path hp2806 = zf::Path::one(h2801);
                                                const zf::S s3234 = f2836(rt, t2802, hp2806, s2834);
                                                const zf::S r2804 = s3234;
                                                acc2803.add(r2804);
                                                }
                                                s2799 = acc2803.done();
                                                }
                                                const zf::S r2798 = s2799;
                                                acc2797.add(r2798);
                                                }
                                                s2793 = acc2797.done();
                                                }
                                                const zf::S r2792 = s2793;
                                                acc2791.add(r2792);
                                                }
                                                s2787 = acc2791.done();
                                                }
                                                const zf::S r2786 = s2787;
                                                acc2785.add(r2786);
                                                }
                                                s2781 = acc2785.done();
                                                }
                                                const zf::S r2780 = s2781;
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
                          zf::S s3235;
                          {
                            zf::Acc acc3239(st);
                            for (zf::Arcs it3236(st, s695); it3236.next();) {
                              rt.tick();
                              const zf::Label h3237 = it3236.label;
                              const zf::S t3238 = it3236.target;
                              const zf::Path hp3316 = zf::Path::one(h3237);
                              zf::S s3241;
                              {
                                zf::Acc acc3245(st);
                                for (zf::Arcs it3242(st, t3238); it3242.next();) {
                                  rt.tick();
                                  const zf::Label h3243 = it3242.label;
                                  const zf::S t3244 = it3242.target;
                                  const zf::Path hp3317 = zf::Path::one(h3243);
                                  const zf::Path p3318 = zf::Path::cat(hp3316, hp3317);
                                  zf::S s3247;
                                  {
                                    zf::Acc acc3251(st);
                                    for (zf::Arcs it3248(st, t3244); it3248.next();) {
                                      rt.tick();
                                      const zf::Label h3249 = it3248.label;
                                      const zf::S t3250 = it3248.target;
                                      const zf::Path hp3319 = zf::Path::one(h3249);
                                      const zf::Path p3320 = zf::Path::cat(p3318, hp3319);
                                      zf::S s3253;
                                      {
                                        zf::Acc acc3257(st);
                                        for (zf::Arcs it3254(st, t3250); it3254.next();) {
                                          rt.tick();
                                          const zf::Label h3255 = it3254.label;
                                          const zf::S t3256 = it3254.target;
                                          const zf::Path hp3321 = zf::Path::one(h3255);
                                          const zf::Path p3322 = zf::Path::cat(p3320, hp3321);
                                          const zf::Path p3323 = zf::Path::cat(K15, p3322);
                                          const zf::S s3324 = zf::mat(st, zf::uni(zf::base(L10), zf::single(st, p3323)));
                                          zf::S s3259;
                                          {
                                            zf::Acc acc3263(st);
                                            for (zf::Arcs it3260(st, t3256); it3260.next();) {
                                              rt.tick();
                                              const zf::Label h3261 = it3260.label;
                                              const zf::S t3262 = it3260.target;
                                              const zf::Path hp3325 = zf::Path::one(h3261);
                                              zf::S s3265;
                                              {
                                                zf::Acc acc3269(st);
                                                for (zf::Arcs it3266(st, t3262); it3266.next();) {
                                                rt.tick();
                                                const zf::Label h3267 = it3266.label;
                                                const zf::S t3268 = it3266.target;
                                                const zf::Path hp3326 = zf::Path::one(h3267);
                                                const zf::Path p3327 = zf::Path::cat(hp3325, hp3326);
                                                zf::S s3271;
                                                {
                                                zf::Acc acc3275(st);
                                                for (zf::Arcs it3272(st, t3268); it3272.next();) {
                                                rt.tick();
                                                const zf::Label h3273 = it3272.label;
                                                const zf::S t3274 = it3272.target;
                                                const zf::Path hp3328 = zf::Path::one(h3273);
                                                const zf::Path p3329 = zf::Path::cat(p3327, hp3328);
                                                zf::S s3277;
                                                {
                                                zf::Acc acc3281(st);
                                                for (zf::Arcs it3278(st, t3274); it3278.next();) {
                                                rt.tick();
                                                const zf::Label h3279 = it3278.label;
                                                const zf::S t3280 = it3278.target;
                                                const zf::Path hp3330 = zf::Path::one(h3279);
                                                const zf::Path p3331 = zf::Path::cat(p3329, hp3330);
                                                const zf::Path p3332 = zf::Path::cat(K0, p3331);
                                                const zf::S s3333 = zf::mat(st, zf::uni(zf::base(s3324), zf::single(st, p3332)));
                                                zf::S s3283;
                                                {
                                                zf::Acc acc3287(st);
                                                for (zf::Arcs it3284(st, t3280); it3284.next();) {
                                                rt.tick();
                                                const zf::Label h3285 = it3284.label;
                                                const zf::S t3286 = it3284.target;
                                                const zf::Path hp3334 = zf::Path::one(h3285);
                                                zf::S s3289;
                                                {
                                                zf::Acc acc3293(st);
                                                for (zf::Arcs it3290(st, t3286); it3290.next();) {
                                                rt.tick();
                                                const zf::Label h3291 = it3290.label;
                                                const zf::S t3292 = it3290.target;
                                                const zf::Path hp3335 = zf::Path::one(h3291);
                                                const zf::Path p3336 = zf::Path::cat(hp3334, hp3335);
                                                zf::S s3295;
                                                {
                                                zf::Acc acc3299(st);
                                                for (zf::Arcs it3296(st, t3292); it3296.next();) {
                                                rt.tick();
                                                const zf::Label h3297 = it3296.label;
                                                const zf::S t3298 = it3296.target;
                                                const zf::Path hp3337 = zf::Path::one(h3297);
                                                const zf::Path p3338 = zf::Path::cat(p3336, hp3337);
                                                zf::S s3301;
                                                {
                                                zf::Acc acc3305(st);
                                                for (zf::Arcs it3302(st, t3298); it3302.next();) {
                                                rt.tick();
                                                const zf::Label h3303 = it3302.label;
                                                const zf::S t3304 = it3302.target;
                                                const zf::Path hp3339 = zf::Path::one(h3303);
                                                const zf::Path p3340 = zf::Path::cat(p3338, hp3339);
                                                const zf::Path p3341 = zf::Path::cat(K1, p3340);
                                                const zf::S s3342 = zf::mat(st, zf::uni(zf::base(s3333), zf::single(st, p3341)));
                                                zf::S s3307;
                                                {
                                                zf::Acc acc3311(st);
                                                for (zf::Arcs it3308(st, t3304); it3308.next();) {
                                                rt.tick();
                                                const zf::Label h3309 = it3308.label;
                                                const zf::S t3310 = it3308.target;
                                                const zf::Path hp3314 = zf::Path::one(h3309);
                                                const zf::S s3742 = f3344(rt, t3310, hp3314, s3342);
                                                const zf::S r3312 = s3742;
                                                acc3311.add(r3312);
                                                }
                                                s3307 = acc3311.done();
                                                }
                                                const zf::S r3306 = s3307;
                                                acc3305.add(r3306);
                                                }
                                                s3301 = acc3305.done();
                                                }
                                                const zf::S r3300 = s3301;
                                                acc3299.add(r3300);
                                                }
                                                s3295 = acc3299.done();
                                                }
                                                const zf::S r3294 = s3295;
                                                acc3293.add(r3294);
                                                }
                                                s3289 = acc3293.done();
                                                }
                                                const zf::S r3288 = s3289;
                                                acc3287.add(r3288);
                                                }
                                                s3283 = acc3287.done();
                                                }
                                                const zf::S r3282 = s3283;
                                                acc3281.add(r3282);
                                                }
                                                s3277 = acc3281.done();
                                                }
                                                const zf::S r3276 = s3277;
                                                acc3275.add(r3276);
                                                }
                                                s3271 = acc3275.done();
                                                }
                                                const zf::S r3270 = s3271;
                                                acc3269.add(r3270);
                                                }
                                                s3265 = acc3269.done();
                                              }
                                              const zf::S r3264 = s3265;
                                              acc3263.add(r3264);
                                            }
                                            s3259 = acc3263.done();
                                          }
                                          const zf::S r3258 = s3259;
                                          acc3257.add(r3258);
                                        }
                                        s3253 = acc3257.done();
                                      }
                                      const zf::S r3252 = s3253;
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
                          zf::S s3743;
                          {
                            zf::Acc acc3747(st);
                            for (zf::Arcs it3744(st, s695); it3744.next();) {
                              rt.tick();
                              const zf::Label h3745 = it3744.label;
                              const zf::S t3746 = it3744.target;
                              const zf::Path hp3824 = zf::Path::one(h3745);
                              zf::S s3749;
                              {
                                zf::Acc acc3753(st);
                                for (zf::Arcs it3750(st, t3746); it3750.next();) {
                                  rt.tick();
                                  const zf::Label h3751 = it3750.label;
                                  const zf::S t3752 = it3750.target;
                                  const zf::Path hp3825 = zf::Path::one(h3751);
                                  const zf::Path p3826 = zf::Path::cat(hp3824, hp3825);
                                  zf::S s3755;
                                  {
                                    zf::Acc acc3759(st);
                                    for (zf::Arcs it3756(st, t3752); it3756.next();) {
                                      rt.tick();
                                      const zf::Label h3757 = it3756.label;
                                      const zf::S t3758 = it3756.target;
                                      const zf::Path hp3827 = zf::Path::one(h3757);
                                      const zf::Path p3828 = zf::Path::cat(p3826, hp3827);
                                      zf::S s3761;
                                      {
                                        zf::Acc acc3765(st);
                                        for (zf::Arcs it3762(st, t3758); it3762.next();) {
                                          rt.tick();
                                          const zf::Label h3763 = it3762.label;
                                          const zf::S t3764 = it3762.target;
                                          const zf::Path hp3829 = zf::Path::one(h3763);
                                          const zf::Path p3830 = zf::Path::cat(p3828, hp3829);
                                          const zf::Path p3831 = zf::Path::cat(K15, p3830);
                                          const zf::S s3832 = zf::mat(st, zf::uni(zf::base(L12), zf::single(st, p3831)));
                                          zf::S s3767;
                                          {
                                            zf::Acc acc3771(st);
                                            for (zf::Arcs it3768(st, t3764); it3768.next();) {
                                              rt.tick();
                                              const zf::Label h3769 = it3768.label;
                                              const zf::S t3770 = it3768.target;
                                              const zf::Path hp3833 = zf::Path::one(h3769);
                                              zf::S s3773;
                                              {
                                                zf::Acc acc3777(st);
                                                for (zf::Arcs it3774(st, t3770); it3774.next();) {
                                                rt.tick();
                                                const zf::Label h3775 = it3774.label;
                                                const zf::S t3776 = it3774.target;
                                                const zf::Path hp3834 = zf::Path::one(h3775);
                                                const zf::Path p3835 = zf::Path::cat(hp3833, hp3834);
                                                zf::S s3779;
                                                {
                                                zf::Acc acc3783(st);
                                                for (zf::Arcs it3780(st, t3776); it3780.next();) {
                                                rt.tick();
                                                const zf::Label h3781 = it3780.label;
                                                const zf::S t3782 = it3780.target;
                                                const zf::Path hp3836 = zf::Path::one(h3781);
                                                const zf::Path p3837 = zf::Path::cat(p3835, hp3836);
                                                zf::S s3785;
                                                {
                                                zf::Acc acc3789(st);
                                                for (zf::Arcs it3786(st, t3782); it3786.next();) {
                                                rt.tick();
                                                const zf::Label h3787 = it3786.label;
                                                const zf::S t3788 = it3786.target;
                                                const zf::Path hp3838 = zf::Path::one(h3787);
                                                const zf::Path p3839 = zf::Path::cat(p3837, hp3838);
                                                const zf::Path p3840 = zf::Path::cat(K0, p3839);
                                                const zf::S s3841 = zf::mat(st, zf::uni(zf::base(s3832), zf::single(st, p3840)));
                                                zf::S s3791;
                                                {
                                                zf::Acc acc3795(st);
                                                for (zf::Arcs it3792(st, t3788); it3792.next();) {
                                                rt.tick();
                                                const zf::Label h3793 = it3792.label;
                                                const zf::S t3794 = it3792.target;
                                                const zf::Path hp3842 = zf::Path::one(h3793);
                                                zf::S s3797;
                                                {
                                                zf::Acc acc3801(st);
                                                for (zf::Arcs it3798(st, t3794); it3798.next();) {
                                                rt.tick();
                                                const zf::Label h3799 = it3798.label;
                                                const zf::S t3800 = it3798.target;
                                                const zf::Path hp3843 = zf::Path::one(h3799);
                                                const zf::Path p3844 = zf::Path::cat(hp3842, hp3843);
                                                zf::S s3803;
                                                {
                                                zf::Acc acc3807(st);
                                                for (zf::Arcs it3804(st, t3800); it3804.next();) {
                                                rt.tick();
                                                const zf::Label h3805 = it3804.label;
                                                const zf::S t3806 = it3804.target;
                                                const zf::Path hp3845 = zf::Path::one(h3805);
                                                const zf::Path p3846 = zf::Path::cat(p3844, hp3845);
                                                zf::S s3809;
                                                {
                                                zf::Acc acc3813(st);
                                                for (zf::Arcs it3810(st, t3806); it3810.next();) {
                                                rt.tick();
                                                const zf::Label h3811 = it3810.label;
                                                const zf::S t3812 = it3810.target;
                                                const zf::Path hp3847 = zf::Path::one(h3811);
                                                const zf::Path p3848 = zf::Path::cat(p3846, hp3847);
                                                const zf::Path p3849 = zf::Path::cat(K1, p3848);
                                                const zf::S s3850 = zf::mat(st, zf::uni(zf::base(s3841), zf::single(st, p3849)));
                                                zf::S s3815;
                                                {
                                                zf::Acc acc3819(st);
                                                for (zf::Arcs it3816(st, t3812); it3816.next();) {
                                                rt.tick();
                                                const zf::Label h3817 = it3816.label;
                                                const zf::S t3818 = it3816.target;
                                                const zf::Path hp3822 = zf::Path::one(h3817);
                                                const zf::S s4250 = f3852(rt, t3818, hp3822, s3850);
                                                const zf::S r3820 = s4250;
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
                                              const zf::S r3772 = s3773;
                                              acc3771.add(r3772);
                                            }
                                            s3767 = acc3771.done();
                                          }
                                          const zf::S r3766 = s3767;
                                          acc3765.add(r3766);
                                        }
                                        s3761 = acc3765.done();
                                      }
                                      const zf::S r3760 = s3761;
                                      acc3759.add(r3760);
                                    }
                                    s3755 = acc3759.done();
                                  }
                                  const zf::S r3754 = s3755;
                                  acc3753.add(r3754);
                                }
                                s3749 = acc3753.done();
                              }
                              const zf::S r3748 = s3749;
                              acc3747.add(r3748);
                            }
                            s3743 = acc3747.done();
                          }
                          zf::S s4251;
                          {
                            zf::Acc acc4255(st);
                            for (zf::Arcs it4252(st, s695); it4252.next();) {
                              rt.tick();
                              const zf::Label h4253 = it4252.label;
                              const zf::S t4254 = it4252.target;
                              const zf::Path hp4332 = zf::Path::one(h4253);
                              zf::S s4257;
                              {
                                zf::Acc acc4261(st);
                                for (zf::Arcs it4258(st, t4254); it4258.next();) {
                                  rt.tick();
                                  const zf::Label h4259 = it4258.label;
                                  const zf::S t4260 = it4258.target;
                                  const zf::Path hp4333 = zf::Path::one(h4259);
                                  const zf::Path p4334 = zf::Path::cat(hp4332, hp4333);
                                  zf::S s4263;
                                  {
                                    zf::Acc acc4267(st);
                                    for (zf::Arcs it4264(st, t4260); it4264.next();) {
                                      rt.tick();
                                      const zf::Label h4265 = it4264.label;
                                      const zf::S t4266 = it4264.target;
                                      const zf::Path hp4335 = zf::Path::one(h4265);
                                      const zf::Path p4336 = zf::Path::cat(p4334, hp4335);
                                      zf::S s4269;
                                      {
                                        zf::Acc acc4273(st);
                                        for (zf::Arcs it4270(st, t4266); it4270.next();) {
                                          rt.tick();
                                          const zf::Label h4271 = it4270.label;
                                          const zf::S t4272 = it4270.target;
                                          const zf::Path hp4337 = zf::Path::one(h4271);
                                          const zf::Path p4338 = zf::Path::cat(p4336, hp4337);
                                          const zf::Path p4339 = zf::Path::cat(K15, p4338);
                                          const zf::S s4340 = zf::mat(st, zf::uni(zf::base(L14), zf::single(st, p4339)));
                                          zf::S s4275;
                                          {
                                            zf::Acc acc4279(st);
                                            for (zf::Arcs it4276(st, t4272); it4276.next();) {
                                              rt.tick();
                                              const zf::Label h4277 = it4276.label;
                                              const zf::S t4278 = it4276.target;
                                              const zf::Path hp4341 = zf::Path::one(h4277);
                                              zf::S s4281;
                                              {
                                                zf::Acc acc4285(st);
                                                for (zf::Arcs it4282(st, t4278); it4282.next();) {
                                                rt.tick();
                                                const zf::Label h4283 = it4282.label;
                                                const zf::S t4284 = it4282.target;
                                                const zf::Path hp4342 = zf::Path::one(h4283);
                                                const zf::Path p4343 = zf::Path::cat(hp4341, hp4342);
                                                zf::S s4287;
                                                {
                                                zf::Acc acc4291(st);
                                                for (zf::Arcs it4288(st, t4284); it4288.next();) {
                                                rt.tick();
                                                const zf::Label h4289 = it4288.label;
                                                const zf::S t4290 = it4288.target;
                                                const zf::Path hp4344 = zf::Path::one(h4289);
                                                const zf::Path p4345 = zf::Path::cat(p4343, hp4344);
                                                zf::S s4293;
                                                {
                                                zf::Acc acc4297(st);
                                                for (zf::Arcs it4294(st, t4290); it4294.next();) {
                                                rt.tick();
                                                const zf::Label h4295 = it4294.label;
                                                const zf::S t4296 = it4294.target;
                                                const zf::Path hp4346 = zf::Path::one(h4295);
                                                const zf::Path p4347 = zf::Path::cat(p4345, hp4346);
                                                const zf::Path p4348 = zf::Path::cat(K0, p4347);
                                                const zf::S s4349 = zf::mat(st, zf::uni(zf::base(s4340), zf::single(st, p4348)));
                                                zf::S s4299;
                                                {
                                                zf::Acc acc4303(st);
                                                for (zf::Arcs it4300(st, t4296); it4300.next();) {
                                                rt.tick();
                                                const zf::Label h4301 = it4300.label;
                                                const zf::S t4302 = it4300.target;
                                                const zf::Path hp4350 = zf::Path::one(h4301);
                                                zf::S s4305;
                                                {
                                                zf::Acc acc4309(st);
                                                for (zf::Arcs it4306(st, t4302); it4306.next();) {
                                                rt.tick();
                                                const zf::Label h4307 = it4306.label;
                                                const zf::S t4308 = it4306.target;
                                                const zf::Path hp4351 = zf::Path::one(h4307);
                                                const zf::Path p4352 = zf::Path::cat(hp4350, hp4351);
                                                zf::S s4311;
                                                {
                                                zf::Acc acc4315(st);
                                                for (zf::Arcs it4312(st, t4308); it4312.next();) {
                                                rt.tick();
                                                const zf::Label h4313 = it4312.label;
                                                const zf::S t4314 = it4312.target;
                                                const zf::Path hp4353 = zf::Path::one(h4313);
                                                const zf::Path p4354 = zf::Path::cat(p4352, hp4353);
                                                zf::S s4317;
                                                {
                                                zf::Acc acc4321(st);
                                                for (zf::Arcs it4318(st, t4314); it4318.next();) {
                                                rt.tick();
                                                const zf::Label h4319 = it4318.label;
                                                const zf::S t4320 = it4318.target;
                                                const zf::Path hp4355 = zf::Path::one(h4319);
                                                const zf::Path p4356 = zf::Path::cat(p4354, hp4355);
                                                const zf::Path p4357 = zf::Path::cat(K1, p4356);
                                                const zf::S s4358 = zf::mat(st, zf::uni(zf::base(s4349), zf::single(st, p4357)));
                                                zf::S s4323;
                                                {
                                                zf::Acc acc4327(st);
                                                for (zf::Arcs it4324(st, t4320); it4324.next();) {
                                                rt.tick();
                                                const zf::Label h4325 = it4324.label;
                                                const zf::S t4326 = it4324.target;
                                                const zf::Path hp4330 = zf::Path::one(h4325);
                                                const zf::S s4758 = f4360(rt, t4326, hp4330, s4358);
                                                const zf::S r4328 = s4758;
                                                acc4327.add(r4328);
                                                }
                                                s4323 = acc4327.done();
                                                }
                                                const zf::S r4322 = s4323;
                                                acc4321.add(r4322);
                                                }
                                                s4317 = acc4321.done();
                                                }
                                                const zf::S r4316 = s4317;
                                                acc4315.add(r4316);
                                                }
                                                s4311 = acc4315.done();
                                                }
                                                const zf::S r4310 = s4311;
                                                acc4309.add(r4310);
                                                }
                                                s4305 = acc4309.done();
                                                }
                                                const zf::S r4304 = s4305;
                                                acc4303.add(r4304);
                                                }
                                                s4299 = acc4303.done();
                                                }
                                                const zf::S r4298 = s4299;
                                                acc4297.add(r4298);
                                                }
                                                s4293 = acc4297.done();
                                                }
                                                const zf::S r4292 = s4293;
                                                acc4291.add(r4292);
                                                }
                                                s4287 = acc4291.done();
                                                }
                                                const zf::S r4286 = s4287;
                                                acc4285.add(r4286);
                                                }
                                                s4281 = acc4285.done();
                                              }
                                              const zf::S r4280 = s4281;
                                              acc4279.add(r4280);
                                            }
                                            s4275 = acc4279.done();
                                          }
                                          const zf::S r4274 = s4275;
                                          acc4273.add(r4274);
                                        }
                                        s4269 = acc4273.done();
                                      }
                                      const zf::S r4268 = s4269;
                                      acc4267.add(r4268);
                                    }
                                    s4263 = acc4267.done();
                                  }
                                  const zf::S r4262 = s4263;
                                  acc4261.add(r4262);
                                }
                                s4257 = acc4261.done();
                              }
                              const zf::S r4256 = s4257;
                              acc4255.add(r4256);
                            }
                            s4251 = acc4255.done();
                          }
                          zf::S s4759;
                          {
                            zf::Acc acc4763(st);
                            for (zf::Arcs it4760(st, s695); it4760.next();) {
                              rt.tick();
                              const zf::Label h4761 = it4760.label;
                              const zf::S t4762 = it4760.target;
                              const zf::Path hp4840 = zf::Path::one(h4761);
                              zf::S s4765;
                              {
                                zf::Acc acc4769(st);
                                for (zf::Arcs it4766(st, t4762); it4766.next();) {
                                  rt.tick();
                                  const zf::Label h4767 = it4766.label;
                                  const zf::S t4768 = it4766.target;
                                  const zf::Path hp4841 = zf::Path::one(h4767);
                                  const zf::Path p4842 = zf::Path::cat(hp4840, hp4841);
                                  zf::S s4771;
                                  {
                                    zf::Acc acc4775(st);
                                    for (zf::Arcs it4772(st, t4768); it4772.next();) {
                                      rt.tick();
                                      const zf::Label h4773 = it4772.label;
                                      const zf::S t4774 = it4772.target;
                                      const zf::Path hp4843 = zf::Path::one(h4773);
                                      const zf::Path p4844 = zf::Path::cat(p4842, hp4843);
                                      zf::S s4777;
                                      {
                                        zf::Acc acc4781(st);
                                        for (zf::Arcs it4778(st, t4774); it4778.next();) {
                                          rt.tick();
                                          const zf::Label h4779 = it4778.label;
                                          const zf::S t4780 = it4778.target;
                                          const zf::Path hp4845 = zf::Path::one(h4779);
                                          const zf::Path p4846 = zf::Path::cat(p4844, hp4845);
                                          const zf::Path p4847 = zf::Path::cat(K15, p4846);
                                          const zf::S s4848 = zf::mat(st, zf::uni(zf::base(L16), zf::single(st, p4847)));
                                          zf::S s4783;
                                          {
                                            zf::Acc acc4787(st);
                                            for (zf::Arcs it4784(st, t4780); it4784.next();) {
                                              rt.tick();
                                              const zf::Label h4785 = it4784.label;
                                              const zf::S t4786 = it4784.target;
                                              const zf::Path hp4849 = zf::Path::one(h4785);
                                              zf::S s4789;
                                              {
                                                zf::Acc acc4793(st);
                                                for (zf::Arcs it4790(st, t4786); it4790.next();) {
                                                rt.tick();
                                                const zf::Label h4791 = it4790.label;
                                                const zf::S t4792 = it4790.target;
                                                const zf::Path hp4850 = zf::Path::one(h4791);
                                                const zf::Path p4851 = zf::Path::cat(hp4849, hp4850);
                                                zf::S s4795;
                                                {
                                                zf::Acc acc4799(st);
                                                for (zf::Arcs it4796(st, t4792); it4796.next();) {
                                                rt.tick();
                                                const zf::Label h4797 = it4796.label;
                                                const zf::S t4798 = it4796.target;
                                                const zf::Path hp4852 = zf::Path::one(h4797);
                                                const zf::Path p4853 = zf::Path::cat(p4851, hp4852);
                                                zf::S s4801;
                                                {
                                                zf::Acc acc4805(st);
                                                for (zf::Arcs it4802(st, t4798); it4802.next();) {
                                                rt.tick();
                                                const zf::Label h4803 = it4802.label;
                                                const zf::S t4804 = it4802.target;
                                                const zf::Path hp4854 = zf::Path::one(h4803);
                                                const zf::Path p4855 = zf::Path::cat(p4853, hp4854);
                                                const zf::Path p4856 = zf::Path::cat(K0, p4855);
                                                const zf::S s4857 = zf::mat(st, zf::uni(zf::base(s4848), zf::single(st, p4856)));
                                                zf::S s4807;
                                                {
                                                zf::Acc acc4811(st);
                                                for (zf::Arcs it4808(st, t4804); it4808.next();) {
                                                rt.tick();
                                                const zf::Label h4809 = it4808.label;
                                                const zf::S t4810 = it4808.target;
                                                const zf::Path hp4858 = zf::Path::one(h4809);
                                                zf::S s4813;
                                                {
                                                zf::Acc acc4817(st);
                                                for (zf::Arcs it4814(st, t4810); it4814.next();) {
                                                rt.tick();
                                                const zf::Label h4815 = it4814.label;
                                                const zf::S t4816 = it4814.target;
                                                const zf::Path hp4859 = zf::Path::one(h4815);
                                                const zf::Path p4860 = zf::Path::cat(hp4858, hp4859);
                                                zf::S s4819;
                                                {
                                                zf::Acc acc4823(st);
                                                for (zf::Arcs it4820(st, t4816); it4820.next();) {
                                                rt.tick();
                                                const zf::Label h4821 = it4820.label;
                                                const zf::S t4822 = it4820.target;
                                                const zf::Path hp4861 = zf::Path::one(h4821);
                                                const zf::Path p4862 = zf::Path::cat(p4860, hp4861);
                                                zf::S s4825;
                                                {
                                                zf::Acc acc4829(st);
                                                for (zf::Arcs it4826(st, t4822); it4826.next();) {
                                                rt.tick();
                                                const zf::Label h4827 = it4826.label;
                                                const zf::S t4828 = it4826.target;
                                                const zf::Path hp4863 = zf::Path::one(h4827);
                                                const zf::Path p4864 = zf::Path::cat(p4862, hp4863);
                                                const zf::Path p4865 = zf::Path::cat(K1, p4864);
                                                const zf::S s4866 = zf::mat(st, zf::uni(zf::base(s4857), zf::single(st, p4865)));
                                                zf::S s4831;
                                                {
                                                zf::Acc acc4835(st);
                                                for (zf::Arcs it4832(st, t4828); it4832.next();) {
                                                rt.tick();
                                                const zf::Label h4833 = it4832.label;
                                                const zf::S t4834 = it4832.target;
                                                const zf::Path hp4838 = zf::Path::one(h4833);
                                                const zf::S s5266 = f4868(rt, t4834, hp4838, s4866);
                                                const zf::S r4836 = s5266;
                                                acc4835.add(r4836);
                                                }
                                                s4831 = acc4835.done();
                                                }
                                                const zf::S r4830 = s4831;
                                                acc4829.add(r4830);
                                                }
                                                s4825 = acc4829.done();
                                                }
                                                const zf::S r4824 = s4825;
                                                acc4823.add(r4824);
                                                }
                                                s4819 = acc4823.done();
                                                }
                                                const zf::S r4818 = s4819;
                                                acc4817.add(r4818);
                                                }
                                                s4813 = acc4817.done();
                                                }
                                                const zf::S r4812 = s4813;
                                                acc4811.add(r4812);
                                                }
                                                s4807 = acc4811.done();
                                                }
                                                const zf::S r4806 = s4807;
                                                acc4805.add(r4806);
                                                }
                                                s4801 = acc4805.done();
                                                }
                                                const zf::S r4800 = s4801;
                                                acc4799.add(r4800);
                                                }
                                                s4795 = acc4799.done();
                                                }
                                                const zf::S r4794 = s4795;
                                                acc4793.add(r4794);
                                                }
                                                s4789 = acc4793.done();
                                              }
                                              const zf::S r4788 = s4789;
                                              acc4787.add(r4788);
                                            }
                                            s4783 = acc4787.done();
                                          }
                                          const zf::S r4782 = s4783;
                                          acc4781.add(r4782);
                                        }
                                        s4777 = acc4781.done();
                                      }
                                      const zf::S r4776 = s4777;
                                      acc4775.add(r4776);
                                    }
                                    s4771 = acc4775.done();
                                  }
                                  const zf::S r4770 = s4771;
                                  acc4769.add(r4770);
                                }
                                s4765 = acc4769.done();
                              }
                              const zf::S r4764 = s4765;
                              acc4763.add(r4764);
                            }
                            s4759 = acc4763.done();
                          }
                          zf::S s5267;
                          {
                            zf::Acc acc5271(st);
                            for (zf::Arcs it5268(st, s695); it5268.next();) {
                              rt.tick();
                              const zf::Label h5269 = it5268.label;
                              const zf::S t5270 = it5268.target;
                              const zf::Path hp5348 = zf::Path::one(h5269);
                              zf::S s5273;
                              {
                                zf::Acc acc5277(st);
                                for (zf::Arcs it5274(st, t5270); it5274.next();) {
                                  rt.tick();
                                  const zf::Label h5275 = it5274.label;
                                  const zf::S t5276 = it5274.target;
                                  const zf::Path hp5349 = zf::Path::one(h5275);
                                  const zf::Path p5350 = zf::Path::cat(hp5348, hp5349);
                                  zf::S s5279;
                                  {
                                    zf::Acc acc5283(st);
                                    for (zf::Arcs it5280(st, t5276); it5280.next();) {
                                      rt.tick();
                                      const zf::Label h5281 = it5280.label;
                                      const zf::S t5282 = it5280.target;
                                      const zf::Path hp5351 = zf::Path::one(h5281);
                                      const zf::Path p5352 = zf::Path::cat(p5350, hp5351);
                                      zf::S s5285;
                                      {
                                        zf::Acc acc5289(st);
                                        for (zf::Arcs it5286(st, t5282); it5286.next();) {
                                          rt.tick();
                                          const zf::Label h5287 = it5286.label;
                                          const zf::S t5288 = it5286.target;
                                          const zf::Path hp5353 = zf::Path::one(h5287);
                                          const zf::Path p5354 = zf::Path::cat(p5352, hp5353);
                                          const zf::Path p5355 = zf::Path::cat(K15, p5354);
                                          const zf::S s5356 = zf::mat(st, zf::uni(zf::base(L18), zf::single(st, p5355)));
                                          zf::S s5291;
                                          {
                                            zf::Acc acc5295(st);
                                            for (zf::Arcs it5292(st, t5288); it5292.next();) {
                                              rt.tick();
                                              const zf::Label h5293 = it5292.label;
                                              const zf::S t5294 = it5292.target;
                                              const zf::Path hp5357 = zf::Path::one(h5293);
                                              zf::S s5297;
                                              {
                                                zf::Acc acc5301(st);
                                                for (zf::Arcs it5298(st, t5294); it5298.next();) {
                                                rt.tick();
                                                const zf::Label h5299 = it5298.label;
                                                const zf::S t5300 = it5298.target;
                                                const zf::Path hp5358 = zf::Path::one(h5299);
                                                const zf::Path p5359 = zf::Path::cat(hp5357, hp5358);
                                                zf::S s5303;
                                                {
                                                zf::Acc acc5307(st);
                                                for (zf::Arcs it5304(st, t5300); it5304.next();) {
                                                rt.tick();
                                                const zf::Label h5305 = it5304.label;
                                                const zf::S t5306 = it5304.target;
                                                const zf::Path hp5360 = zf::Path::one(h5305);
                                                const zf::Path p5361 = zf::Path::cat(p5359, hp5360);
                                                zf::S s5309;
                                                {
                                                zf::Acc acc5313(st);
                                                for (zf::Arcs it5310(st, t5306); it5310.next();) {
                                                rt.tick();
                                                const zf::Label h5311 = it5310.label;
                                                const zf::S t5312 = it5310.target;
                                                const zf::Path hp5362 = zf::Path::one(h5311);
                                                const zf::Path p5363 = zf::Path::cat(p5361, hp5362);
                                                const zf::Path p5364 = zf::Path::cat(K0, p5363);
                                                const zf::S s5365 = zf::mat(st, zf::uni(zf::base(s5356), zf::single(st, p5364)));
                                                zf::S s5315;
                                                {
                                                zf::Acc acc5319(st);
                                                for (zf::Arcs it5316(st, t5312); it5316.next();) {
                                                rt.tick();
                                                const zf::Label h5317 = it5316.label;
                                                const zf::S t5318 = it5316.target;
                                                const zf::Path hp5366 = zf::Path::one(h5317);
                                                zf::S s5321;
                                                {
                                                zf::Acc acc5325(st);
                                                for (zf::Arcs it5322(st, t5318); it5322.next();) {
                                                rt.tick();
                                                const zf::Label h5323 = it5322.label;
                                                const zf::S t5324 = it5322.target;
                                                const zf::Path hp5367 = zf::Path::one(h5323);
                                                const zf::Path p5368 = zf::Path::cat(hp5366, hp5367);
                                                zf::S s5327;
                                                {
                                                zf::Acc acc5331(st);
                                                for (zf::Arcs it5328(st, t5324); it5328.next();) {
                                                rt.tick();
                                                const zf::Label h5329 = it5328.label;
                                                const zf::S t5330 = it5328.target;
                                                const zf::Path hp5369 = zf::Path::one(h5329);
                                                const zf::Path p5370 = zf::Path::cat(p5368, hp5369);
                                                zf::S s5333;
                                                {
                                                zf::Acc acc5337(st);
                                                for (zf::Arcs it5334(st, t5330); it5334.next();) {
                                                rt.tick();
                                                const zf::Label h5335 = it5334.label;
                                                const zf::S t5336 = it5334.target;
                                                const zf::Path hp5371 = zf::Path::one(h5335);
                                                const zf::Path p5372 = zf::Path::cat(p5370, hp5371);
                                                const zf::Path p5373 = zf::Path::cat(K1, p5372);
                                                const zf::S s5374 = zf::mat(st, zf::uni(zf::base(s5365), zf::single(st, p5373)));
                                                zf::S s5339;
                                                {
                                                zf::Acc acc5343(st);
                                                for (zf::Arcs it5340(st, t5336); it5340.next();) {
                                                rt.tick();
                                                const zf::Label h5341 = it5340.label;
                                                const zf::S t5342 = it5340.target;
                                                const zf::Path hp5346 = zf::Path::one(h5341);
                                                const zf::S s5774 = f5376(rt, t5342, hp5346, s5374);
                                                const zf::S r5344 = s5774;
                                                acc5343.add(r5344);
                                                }
                                                s5339 = acc5343.done();
                                                }
                                                const zf::S r5338 = s5339;
                                                acc5337.add(r5338);
                                                }
                                                s5333 = acc5337.done();
                                                }
                                                const zf::S r5332 = s5333;
                                                acc5331.add(r5332);
                                                }
                                                s5327 = acc5331.done();
                                                }
                                                const zf::S r5326 = s5327;
                                                acc5325.add(r5326);
                                                }
                                                s5321 = acc5325.done();
                                                }
                                                const zf::S r5320 = s5321;
                                                acc5319.add(r5320);
                                                }
                                                s5315 = acc5319.done();
                                                }
                                                const zf::S r5314 = s5315;
                                                acc5313.add(r5314);
                                                }
                                                s5309 = acc5313.done();
                                                }
                                                const zf::S r5308 = s5309;
                                                acc5307.add(r5308);
                                                }
                                                s5303 = acc5307.done();
                                                }
                                                const zf::S r5302 = s5303;
                                                acc5301.add(r5302);
                                                }
                                                s5297 = acc5301.done();
                                              }
                                              const zf::S r5296 = s5297;
                                              acc5295.add(r5296);
                                            }
                                            s5291 = acc5295.done();
                                          }
                                          const zf::S r5290 = s5291;
                                          acc5289.add(r5290);
                                        }
                                        s5285 = acc5289.done();
                                      }
                                      const zf::S r5284 = s5285;
                                      acc5283.add(r5284);
                                    }
                                    s5279 = acc5283.done();
                                  }
                                  const zf::S r5278 = s5279;
                                  acc5277.add(r5278);
                                }
                                s5273 = acc5277.done();
                              }
                              const zf::S r5272 = s5273;
                              acc5271.add(r5272);
                            }
                            s5267 = acc5271.done();
                          }
                          zf::S s5775;
                          {
                            zf::Acc acc5779(st);
                            for (zf::Arcs it5776(st, s695); it5776.next();) {
                              rt.tick();
                              const zf::Label h5777 = it5776.label;
                              const zf::S t5778 = it5776.target;
                              const zf::Path hp5856 = zf::Path::one(h5777);
                              zf::S s5781;
                              {
                                zf::Acc acc5785(st);
                                for (zf::Arcs it5782(st, t5778); it5782.next();) {
                                  rt.tick();
                                  const zf::Label h5783 = it5782.label;
                                  const zf::S t5784 = it5782.target;
                                  const zf::Path hp5857 = zf::Path::one(h5783);
                                  const zf::Path p5858 = zf::Path::cat(hp5856, hp5857);
                                  zf::S s5787;
                                  {
                                    zf::Acc acc5791(st);
                                    for (zf::Arcs it5788(st, t5784); it5788.next();) {
                                      rt.tick();
                                      const zf::Label h5789 = it5788.label;
                                      const zf::S t5790 = it5788.target;
                                      const zf::Path hp5859 = zf::Path::one(h5789);
                                      const zf::Path p5860 = zf::Path::cat(p5858, hp5859);
                                      zf::S s5793;
                                      {
                                        zf::Acc acc5797(st);
                                        for (zf::Arcs it5794(st, t5790); it5794.next();) {
                                          rt.tick();
                                          const zf::Label h5795 = it5794.label;
                                          const zf::S t5796 = it5794.target;
                                          const zf::Path hp5861 = zf::Path::one(h5795);
                                          const zf::Path p5862 = zf::Path::cat(p5860, hp5861);
                                          const zf::Path p5863 = zf::Path::cat(K15, p5862);
                                          const zf::S s5864 = zf::mat(st, zf::uni(zf::base(L20), zf::single(st, p5863)));
                                          zf::S s5799;
                                          {
                                            zf::Acc acc5803(st);
                                            for (zf::Arcs it5800(st, t5796); it5800.next();) {
                                              rt.tick();
                                              const zf::Label h5801 = it5800.label;
                                              const zf::S t5802 = it5800.target;
                                              const zf::Path hp5865 = zf::Path::one(h5801);
                                              zf::S s5805;
                                              {
                                                zf::Acc acc5809(st);
                                                for (zf::Arcs it5806(st, t5802); it5806.next();) {
                                                rt.tick();
                                                const zf::Label h5807 = it5806.label;
                                                const zf::S t5808 = it5806.target;
                                                const zf::Path hp5866 = zf::Path::one(h5807);
                                                const zf::Path p5867 = zf::Path::cat(hp5865, hp5866);
                                                zf::S s5811;
                                                {
                                                zf::Acc acc5815(st);
                                                for (zf::Arcs it5812(st, t5808); it5812.next();) {
                                                rt.tick();
                                                const zf::Label h5813 = it5812.label;
                                                const zf::S t5814 = it5812.target;
                                                const zf::Path hp5868 = zf::Path::one(h5813);
                                                const zf::Path p5869 = zf::Path::cat(p5867, hp5868);
                                                zf::S s5817;
                                                {
                                                zf::Acc acc5821(st);
                                                for (zf::Arcs it5818(st, t5814); it5818.next();) {
                                                rt.tick();
                                                const zf::Label h5819 = it5818.label;
                                                const zf::S t5820 = it5818.target;
                                                const zf::Path hp5870 = zf::Path::one(h5819);
                                                const zf::Path p5871 = zf::Path::cat(p5869, hp5870);
                                                const zf::Path p5872 = zf::Path::cat(K0, p5871);
                                                const zf::S s5873 = zf::mat(st, zf::uni(zf::base(s5864), zf::single(st, p5872)));
                                                zf::S s5823;
                                                {
                                                zf::Acc acc5827(st);
                                                for (zf::Arcs it5824(st, t5820); it5824.next();) {
                                                rt.tick();
                                                const zf::Label h5825 = it5824.label;
                                                const zf::S t5826 = it5824.target;
                                                const zf::Path hp5874 = zf::Path::one(h5825);
                                                zf::S s5829;
                                                {
                                                zf::Acc acc5833(st);
                                                for (zf::Arcs it5830(st, t5826); it5830.next();) {
                                                rt.tick();
                                                const zf::Label h5831 = it5830.label;
                                                const zf::S t5832 = it5830.target;
                                                const zf::Path hp5875 = zf::Path::one(h5831);
                                                const zf::Path p5876 = zf::Path::cat(hp5874, hp5875);
                                                zf::S s5835;
                                                {
                                                zf::Acc acc5839(st);
                                                for (zf::Arcs it5836(st, t5832); it5836.next();) {
                                                rt.tick();
                                                const zf::Label h5837 = it5836.label;
                                                const zf::S t5838 = it5836.target;
                                                const zf::Path hp5877 = zf::Path::one(h5837);
                                                const zf::Path p5878 = zf::Path::cat(p5876, hp5877);
                                                zf::S s5841;
                                                {
                                                zf::Acc acc5845(st);
                                                for (zf::Arcs it5842(st, t5838); it5842.next();) {
                                                rt.tick();
                                                const zf::Label h5843 = it5842.label;
                                                const zf::S t5844 = it5842.target;
                                                const zf::Path hp5879 = zf::Path::one(h5843);
                                                const zf::Path p5880 = zf::Path::cat(p5878, hp5879);
                                                const zf::Path p5881 = zf::Path::cat(K1, p5880);
                                                const zf::S s5882 = zf::mat(st, zf::uni(zf::base(s5873), zf::single(st, p5881)));
                                                zf::S s5847;
                                                {
                                                zf::Acc acc5851(st);
                                                for (zf::Arcs it5848(st, t5844); it5848.next();) {
                                                rt.tick();
                                                const zf::Label h5849 = it5848.label;
                                                const zf::S t5850 = it5848.target;
                                                const zf::Path hp5854 = zf::Path::one(h5849);
                                                const zf::S s6282 = f5884(rt, t5850, hp5854, s5882);
                                                const zf::S r5852 = s6282;
                                                acc5851.add(r5852);
                                                }
                                                s5847 = acc5851.done();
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
                                          const zf::S r5798 = s5799;
                                          acc5797.add(r5798);
                                        }
                                        s5793 = acc5797.done();
                                      }
                                      const zf::S r5792 = s5793;
                                      acc5791.add(r5792);
                                    }
                                    s5787 = acc5791.done();
                                  }
                                  const zf::S r5786 = s5787;
                                  acc5785.add(r5786);
                                }
                                s5781 = acc5785.done();
                              }
                              const zf::S r5780 = s5781;
                              acc5779.add(r5780);
                            }
                            s5775 = acc5779.done();
                          }
                          zf::S s6283;
                          {
                            zf::Acc acc6287(st);
                            for (zf::Arcs it6284(st, s695); it6284.next();) {
                              rt.tick();
                              const zf::Label h6285 = it6284.label;
                              const zf::S t6286 = it6284.target;
                              const zf::Path hp6364 = zf::Path::one(h6285);
                              zf::S s6289;
                              {
                                zf::Acc acc6293(st);
                                for (zf::Arcs it6290(st, t6286); it6290.next();) {
                                  rt.tick();
                                  const zf::Label h6291 = it6290.label;
                                  const zf::S t6292 = it6290.target;
                                  const zf::Path hp6365 = zf::Path::one(h6291);
                                  const zf::Path p6366 = zf::Path::cat(hp6364, hp6365);
                                  zf::S s6295;
                                  {
                                    zf::Acc acc6299(st);
                                    for (zf::Arcs it6296(st, t6292); it6296.next();) {
                                      rt.tick();
                                      const zf::Label h6297 = it6296.label;
                                      const zf::S t6298 = it6296.target;
                                      const zf::Path hp6367 = zf::Path::one(h6297);
                                      const zf::Path p6368 = zf::Path::cat(p6366, hp6367);
                                      zf::S s6301;
                                      {
                                        zf::Acc acc6305(st);
                                        for (zf::Arcs it6302(st, t6298); it6302.next();) {
                                          rt.tick();
                                          const zf::Label h6303 = it6302.label;
                                          const zf::S t6304 = it6302.target;
                                          const zf::Path hp6369 = zf::Path::one(h6303);
                                          const zf::Path p6370 = zf::Path::cat(p6368, hp6369);
                                          const zf::Path p6371 = zf::Path::cat(K15, p6370);
                                          const zf::S s6372 = zf::mat(st, zf::uni(zf::base(L22), zf::single(st, p6371)));
                                          zf::S s6307;
                                          {
                                            zf::Acc acc6311(st);
                                            for (zf::Arcs it6308(st, t6304); it6308.next();) {
                                              rt.tick();
                                              const zf::Label h6309 = it6308.label;
                                              const zf::S t6310 = it6308.target;
                                              const zf::Path hp6373 = zf::Path::one(h6309);
                                              zf::S s6313;
                                              {
                                                zf::Acc acc6317(st);
                                                for (zf::Arcs it6314(st, t6310); it6314.next();) {
                                                rt.tick();
                                                const zf::Label h6315 = it6314.label;
                                                const zf::S t6316 = it6314.target;
                                                const zf::Path hp6374 = zf::Path::one(h6315);
                                                const zf::Path p6375 = zf::Path::cat(hp6373, hp6374);
                                                zf::S s6319;
                                                {
                                                zf::Acc acc6323(st);
                                                for (zf::Arcs it6320(st, t6316); it6320.next();) {
                                                rt.tick();
                                                const zf::Label h6321 = it6320.label;
                                                const zf::S t6322 = it6320.target;
                                                const zf::Path hp6376 = zf::Path::one(h6321);
                                                const zf::Path p6377 = zf::Path::cat(p6375, hp6376);
                                                zf::S s6325;
                                                {
                                                zf::Acc acc6329(st);
                                                for (zf::Arcs it6326(st, t6322); it6326.next();) {
                                                rt.tick();
                                                const zf::Label h6327 = it6326.label;
                                                const zf::S t6328 = it6326.target;
                                                const zf::Path hp6378 = zf::Path::one(h6327);
                                                const zf::Path p6379 = zf::Path::cat(p6377, hp6378);
                                                const zf::Path p6380 = zf::Path::cat(K0, p6379);
                                                const zf::S s6381 = zf::mat(st, zf::uni(zf::base(s6372), zf::single(st, p6380)));
                                                zf::S s6331;
                                                {
                                                zf::Acc acc6335(st);
                                                for (zf::Arcs it6332(st, t6328); it6332.next();) {
                                                rt.tick();
                                                const zf::Label h6333 = it6332.label;
                                                const zf::S t6334 = it6332.target;
                                                const zf::Path hp6382 = zf::Path::one(h6333);
                                                zf::S s6337;
                                                {
                                                zf::Acc acc6341(st);
                                                for (zf::Arcs it6338(st, t6334); it6338.next();) {
                                                rt.tick();
                                                const zf::Label h6339 = it6338.label;
                                                const zf::S t6340 = it6338.target;
                                                const zf::Path hp6383 = zf::Path::one(h6339);
                                                const zf::Path p6384 = zf::Path::cat(hp6382, hp6383);
                                                zf::S s6343;
                                                {
                                                zf::Acc acc6347(st);
                                                for (zf::Arcs it6344(st, t6340); it6344.next();) {
                                                rt.tick();
                                                const zf::Label h6345 = it6344.label;
                                                const zf::S t6346 = it6344.target;
                                                const zf::Path hp6385 = zf::Path::one(h6345);
                                                const zf::Path p6386 = zf::Path::cat(p6384, hp6385);
                                                zf::S s6349;
                                                {
                                                zf::Acc acc6353(st);
                                                for (zf::Arcs it6350(st, t6346); it6350.next();) {
                                                rt.tick();
                                                const zf::Label h6351 = it6350.label;
                                                const zf::S t6352 = it6350.target;
                                                const zf::Path hp6387 = zf::Path::one(h6351);
                                                const zf::Path p6388 = zf::Path::cat(p6386, hp6387);
                                                const zf::Path p6389 = zf::Path::cat(K1, p6388);
                                                const zf::S s6390 = zf::mat(st, zf::uni(zf::base(s6381), zf::single(st, p6389)));
                                                zf::S s6355;
                                                {
                                                zf::Acc acc6359(st);
                                                for (zf::Arcs it6356(st, t6352); it6356.next();) {
                                                rt.tick();
                                                const zf::Label h6357 = it6356.label;
                                                const zf::S t6358 = it6356.target;
                                                const zf::Path hp6362 = zf::Path::one(h6357);
                                                const zf::S s6790 = f6392(rt, t6358, hp6362, s6390);
                                                const zf::S r6360 = s6790;
                                                acc6359.add(r6360);
                                                }
                                                s6355 = acc6359.done();
                                                }
                                                const zf::S r6354 = s6355;
                                                acc6353.add(r6354);
                                                }
                                                s6349 = acc6353.done();
                                                }
                                                const zf::S r6348 = s6349;
                                                acc6347.add(r6348);
                                                }
                                                s6343 = acc6347.done();
                                                }
                                                const zf::S r6342 = s6343;
                                                acc6341.add(r6342);
                                                }
                                                s6337 = acc6341.done();
                                                }
                                                const zf::S r6336 = s6337;
                                                acc6335.add(r6336);
                                                }
                                                s6331 = acc6335.done();
                                                }
                                                const zf::S r6330 = s6331;
                                                acc6329.add(r6330);
                                                }
                                                s6325 = acc6329.done();
                                                }
                                                const zf::S r6324 = s6325;
                                                acc6323.add(r6324);
                                                }
                                                s6319 = acc6323.done();
                                                }
                                                const zf::S r6318 = s6319;
                                                acc6317.add(r6318);
                                                }
                                                s6313 = acc6317.done();
                                              }
                                              const zf::S r6312 = s6313;
                                              acc6311.add(r6312);
                                            }
                                            s6307 = acc6311.done();
                                          }
                                          const zf::S r6306 = s6307;
                                          acc6305.add(r6306);
                                        }
                                        s6301 = acc6305.done();
                                      }
                                      const zf::S r6300 = s6301;
                                      acc6299.add(r6300);
                                    }
                                    s6295 = acc6299.done();
                                  }
                                  const zf::S r6294 = s6295;
                                  acc6293.add(r6294);
                                }
                                s6289 = acc6293.done();
                              }
                              const zf::S r6288 = s6289;
                              acc6287.add(r6288);
                            }
                            s6283 = acc6287.done();
                          }
                          zf::S s6791;
                          {
                            zf::Acc acc6795(st);
                            for (zf::Arcs it6792(st, s695); it6792.next();) {
                              rt.tick();
                              const zf::Label h6793 = it6792.label;
                              const zf::S t6794 = it6792.target;
                              const zf::Path hp6872 = zf::Path::one(h6793);
                              zf::S s6797;
                              {
                                zf::Acc acc6801(st);
                                for (zf::Arcs it6798(st, t6794); it6798.next();) {
                                  rt.tick();
                                  const zf::Label h6799 = it6798.label;
                                  const zf::S t6800 = it6798.target;
                                  const zf::Path hp6873 = zf::Path::one(h6799);
                                  const zf::Path p6874 = zf::Path::cat(hp6872, hp6873);
                                  zf::S s6803;
                                  {
                                    zf::Acc acc6807(st);
                                    for (zf::Arcs it6804(st, t6800); it6804.next();) {
                                      rt.tick();
                                      const zf::Label h6805 = it6804.label;
                                      const zf::S t6806 = it6804.target;
                                      const zf::Path hp6875 = zf::Path::one(h6805);
                                      const zf::Path p6876 = zf::Path::cat(p6874, hp6875);
                                      zf::S s6809;
                                      {
                                        zf::Acc acc6813(st);
                                        for (zf::Arcs it6810(st, t6806); it6810.next();) {
                                          rt.tick();
                                          const zf::Label h6811 = it6810.label;
                                          const zf::S t6812 = it6810.target;
                                          const zf::Path hp6877 = zf::Path::one(h6811);
                                          const zf::Path p6878 = zf::Path::cat(p6876, hp6877);
                                          const zf::Path p6879 = zf::Path::cat(K15, p6878);
                                          const zf::S s6880 = zf::mat(st, zf::uni(zf::base(L24), zf::single(st, p6879)));
                                          zf::S s6815;
                                          {
                                            zf::Acc acc6819(st);
                                            for (zf::Arcs it6816(st, t6812); it6816.next();) {
                                              rt.tick();
                                              const zf::Label h6817 = it6816.label;
                                              const zf::S t6818 = it6816.target;
                                              const zf::Path hp6881 = zf::Path::one(h6817);
                                              zf::S s6821;
                                              {
                                                zf::Acc acc6825(st);
                                                for (zf::Arcs it6822(st, t6818); it6822.next();) {
                                                rt.tick();
                                                const zf::Label h6823 = it6822.label;
                                                const zf::S t6824 = it6822.target;
                                                const zf::Path hp6882 = zf::Path::one(h6823);
                                                const zf::Path p6883 = zf::Path::cat(hp6881, hp6882);
                                                zf::S s6827;
                                                {
                                                zf::Acc acc6831(st);
                                                for (zf::Arcs it6828(st, t6824); it6828.next();) {
                                                rt.tick();
                                                const zf::Label h6829 = it6828.label;
                                                const zf::S t6830 = it6828.target;
                                                const zf::Path hp6884 = zf::Path::one(h6829);
                                                const zf::Path p6885 = zf::Path::cat(p6883, hp6884);
                                                zf::S s6833;
                                                {
                                                zf::Acc acc6837(st);
                                                for (zf::Arcs it6834(st, t6830); it6834.next();) {
                                                rt.tick();
                                                const zf::Label h6835 = it6834.label;
                                                const zf::S t6836 = it6834.target;
                                                const zf::Path hp6886 = zf::Path::one(h6835);
                                                const zf::Path p6887 = zf::Path::cat(p6885, hp6886);
                                                const zf::Path p6888 = zf::Path::cat(K0, p6887);
                                                const zf::S s6889 = zf::mat(st, zf::uni(zf::base(s6880), zf::single(st, p6888)));
                                                zf::S s6839;
                                                {
                                                zf::Acc acc6843(st);
                                                for (zf::Arcs it6840(st, t6836); it6840.next();) {
                                                rt.tick();
                                                const zf::Label h6841 = it6840.label;
                                                const zf::S t6842 = it6840.target;
                                                const zf::Path hp6890 = zf::Path::one(h6841);
                                                zf::S s6845;
                                                {
                                                zf::Acc acc6849(st);
                                                for (zf::Arcs it6846(st, t6842); it6846.next();) {
                                                rt.tick();
                                                const zf::Label h6847 = it6846.label;
                                                const zf::S t6848 = it6846.target;
                                                const zf::Path hp6891 = zf::Path::one(h6847);
                                                const zf::Path p6892 = zf::Path::cat(hp6890, hp6891);
                                                zf::S s6851;
                                                {
                                                zf::Acc acc6855(st);
                                                for (zf::Arcs it6852(st, t6848); it6852.next();) {
                                                rt.tick();
                                                const zf::Label h6853 = it6852.label;
                                                const zf::S t6854 = it6852.target;
                                                const zf::Path hp6893 = zf::Path::one(h6853);
                                                const zf::Path p6894 = zf::Path::cat(p6892, hp6893);
                                                zf::S s6857;
                                                {
                                                zf::Acc acc6861(st);
                                                for (zf::Arcs it6858(st, t6854); it6858.next();) {
                                                rt.tick();
                                                const zf::Label h6859 = it6858.label;
                                                const zf::S t6860 = it6858.target;
                                                const zf::Path hp6895 = zf::Path::one(h6859);
                                                const zf::Path p6896 = zf::Path::cat(p6894, hp6895);
                                                const zf::Path p6897 = zf::Path::cat(K1, p6896);
                                                const zf::S s6898 = zf::mat(st, zf::uni(zf::base(s6889), zf::single(st, p6897)));
                                                zf::S s6863;
                                                {
                                                zf::Acc acc6867(st);
                                                for (zf::Arcs it6864(st, t6860); it6864.next();) {
                                                rt.tick();
                                                const zf::Label h6865 = it6864.label;
                                                const zf::S t6866 = it6864.target;
                                                const zf::Path hp6870 = zf::Path::one(h6865);
                                                const zf::S s7298 = f6900(rt, t6866, hp6870, s6898);
                                                const zf::S r6868 = s7298;
                                                acc6867.add(r6868);
                                                }
                                                s6863 = acc6867.done();
                                                }
                                                const zf::S r6862 = s6863;
                                                acc6861.add(r6862);
                                                }
                                                s6857 = acc6861.done();
                                                }
                                                const zf::S r6856 = s6857;
                                                acc6855.add(r6856);
                                                }
                                                s6851 = acc6855.done();
                                                }
                                                const zf::S r6850 = s6851;
                                                acc6849.add(r6850);
                                                }
                                                s6845 = acc6849.done();
                                                }
                                                const zf::S r6844 = s6845;
                                                acc6843.add(r6844);
                                                }
                                                s6839 = acc6843.done();
                                                }
                                                const zf::S r6838 = s6839;
                                                acc6837.add(r6838);
                                                }
                                                s6833 = acc6837.done();
                                                }
                                                const zf::S r6832 = s6833;
                                                acc6831.add(r6832);
                                                }
                                                s6827 = acc6831.done();
                                                }
                                                const zf::S r6826 = s6827;
                                                acc6825.add(r6826);
                                                }
                                                s6821 = acc6825.done();
                                              }
                                              const zf::S r6820 = s6821;
                                              acc6819.add(r6820);
                                            }
                                            s6815 = acc6819.done();
                                          }
                                          const zf::S r6814 = s6815;
                                          acc6813.add(r6814);
                                        }
                                        s6809 = acc6813.done();
                                      }
                                      const zf::S r6808 = s6809;
                                      acc6807.add(r6808);
                                    }
                                    s6803 = acc6807.done();
                                  }
                                  const zf::S r6802 = s6803;
                                  acc6801.add(r6802);
                                }
                                s6797 = acc6801.done();
                              }
                              const zf::S r6796 = s6797;
                              acc6795.add(r6796);
                            }
                            s6791 = acc6795.done();
                          }
                          zf::S s7299;
                          {
                            zf::Acc acc7303(st);
                            for (zf::Arcs it7300(st, s695); it7300.next();) {
                              rt.tick();
                              const zf::Label h7301 = it7300.label;
                              const zf::S t7302 = it7300.target;
                              const zf::Path hp7380 = zf::Path::one(h7301);
                              zf::S s7305;
                              {
                                zf::Acc acc7309(st);
                                for (zf::Arcs it7306(st, t7302); it7306.next();) {
                                  rt.tick();
                                  const zf::Label h7307 = it7306.label;
                                  const zf::S t7308 = it7306.target;
                                  const zf::Path hp7381 = zf::Path::one(h7307);
                                  const zf::Path p7382 = zf::Path::cat(hp7380, hp7381);
                                  zf::S s7311;
                                  {
                                    zf::Acc acc7315(st);
                                    for (zf::Arcs it7312(st, t7308); it7312.next();) {
                                      rt.tick();
                                      const zf::Label h7313 = it7312.label;
                                      const zf::S t7314 = it7312.target;
                                      const zf::Path hp7383 = zf::Path::one(h7313);
                                      const zf::Path p7384 = zf::Path::cat(p7382, hp7383);
                                      zf::S s7317;
                                      {
                                        zf::Acc acc7321(st);
                                        for (zf::Arcs it7318(st, t7314); it7318.next();) {
                                          rt.tick();
                                          const zf::Label h7319 = it7318.label;
                                          const zf::S t7320 = it7318.target;
                                          const zf::Path hp7385 = zf::Path::one(h7319);
                                          const zf::Path p7386 = zf::Path::cat(p7384, hp7385);
                                          const zf::Path p7387 = zf::Path::cat(K15, p7386);
                                          const zf::S s7388 = zf::mat(st, zf::uni(zf::base(L26), zf::single(st, p7387)));
                                          zf::S s7323;
                                          {
                                            zf::Acc acc7327(st);
                                            for (zf::Arcs it7324(st, t7320); it7324.next();) {
                                              rt.tick();
                                              const zf::Label h7325 = it7324.label;
                                              const zf::S t7326 = it7324.target;
                                              const zf::Path hp7389 = zf::Path::one(h7325);
                                              zf::S s7329;
                                              {
                                                zf::Acc acc7333(st);
                                                for (zf::Arcs it7330(st, t7326); it7330.next();) {
                                                rt.tick();
                                                const zf::Label h7331 = it7330.label;
                                                const zf::S t7332 = it7330.target;
                                                const zf::Path hp7390 = zf::Path::one(h7331);
                                                const zf::Path p7391 = zf::Path::cat(hp7389, hp7390);
                                                zf::S s7335;
                                                {
                                                zf::Acc acc7339(st);
                                                for (zf::Arcs it7336(st, t7332); it7336.next();) {
                                                rt.tick();
                                                const zf::Label h7337 = it7336.label;
                                                const zf::S t7338 = it7336.target;
                                                const zf::Path hp7392 = zf::Path::one(h7337);
                                                const zf::Path p7393 = zf::Path::cat(p7391, hp7392);
                                                zf::S s7341;
                                                {
                                                zf::Acc acc7345(st);
                                                for (zf::Arcs it7342(st, t7338); it7342.next();) {
                                                rt.tick();
                                                const zf::Label h7343 = it7342.label;
                                                const zf::S t7344 = it7342.target;
                                                const zf::Path hp7394 = zf::Path::one(h7343);
                                                const zf::Path p7395 = zf::Path::cat(p7393, hp7394);
                                                const zf::Path p7396 = zf::Path::cat(K0, p7395);
                                                const zf::S s7397 = zf::mat(st, zf::uni(zf::base(s7388), zf::single(st, p7396)));
                                                zf::S s7347;
                                                {
                                                zf::Acc acc7351(st);
                                                for (zf::Arcs it7348(st, t7344); it7348.next();) {
                                                rt.tick();
                                                const zf::Label h7349 = it7348.label;
                                                const zf::S t7350 = it7348.target;
                                                const zf::Path hp7398 = zf::Path::one(h7349);
                                                zf::S s7353;
                                                {
                                                zf::Acc acc7357(st);
                                                for (zf::Arcs it7354(st, t7350); it7354.next();) {
                                                rt.tick();
                                                const zf::Label h7355 = it7354.label;
                                                const zf::S t7356 = it7354.target;
                                                const zf::Path hp7399 = zf::Path::one(h7355);
                                                const zf::Path p7400 = zf::Path::cat(hp7398, hp7399);
                                                zf::S s7359;
                                                {
                                                zf::Acc acc7363(st);
                                                for (zf::Arcs it7360(st, t7356); it7360.next();) {
                                                rt.tick();
                                                const zf::Label h7361 = it7360.label;
                                                const zf::S t7362 = it7360.target;
                                                const zf::Path hp7401 = zf::Path::one(h7361);
                                                const zf::Path p7402 = zf::Path::cat(p7400, hp7401);
                                                zf::S s7365;
                                                {
                                                zf::Acc acc7369(st);
                                                for (zf::Arcs it7366(st, t7362); it7366.next();) {
                                                rt.tick();
                                                const zf::Label h7367 = it7366.label;
                                                const zf::S t7368 = it7366.target;
                                                const zf::Path hp7403 = zf::Path::one(h7367);
                                                const zf::Path p7404 = zf::Path::cat(p7402, hp7403);
                                                const zf::Path p7405 = zf::Path::cat(K1, p7404);
                                                const zf::S s7406 = zf::mat(st, zf::uni(zf::base(s7397), zf::single(st, p7405)));
                                                zf::S s7371;
                                                {
                                                zf::Acc acc7375(st);
                                                for (zf::Arcs it7372(st, t7368); it7372.next();) {
                                                rt.tick();
                                                const zf::Label h7373 = it7372.label;
                                                const zf::S t7374 = it7372.target;
                                                const zf::Path hp7378 = zf::Path::one(h7373);
                                                const zf::S s7806 = f7408(rt, t7374, hp7378, s7406);
                                                const zf::S r7376 = s7806;
                                                acc7375.add(r7376);
                                                }
                                                s7371 = acc7375.done();
                                                }
                                                const zf::S r7370 = s7371;
                                                acc7369.add(r7370);
                                                }
                                                s7365 = acc7369.done();
                                                }
                                                const zf::S r7364 = s7365;
                                                acc7363.add(r7364);
                                                }
                                                s7359 = acc7363.done();
                                                }
                                                const zf::S r7358 = s7359;
                                                acc7357.add(r7358);
                                                }
                                                s7353 = acc7357.done();
                                                }
                                                const zf::S r7352 = s7353;
                                                acc7351.add(r7352);
                                                }
                                                s7347 = acc7351.done();
                                                }
                                                const zf::S r7346 = s7347;
                                                acc7345.add(r7346);
                                                }
                                                s7341 = acc7345.done();
                                                }
                                                const zf::S r7340 = s7341;
                                                acc7339.add(r7340);
                                                }
                                                s7335 = acc7339.done();
                                                }
                                                const zf::S r7334 = s7335;
                                                acc7333.add(r7334);
                                                }
                                                s7329 = acc7333.done();
                                              }
                                              const zf::S r7328 = s7329;
                                              acc7327.add(r7328);
                                            }
                                            s7323 = acc7327.done();
                                          }
                                          const zf::S r7322 = s7323;
                                          acc7321.add(r7322);
                                        }
                                        s7317 = acc7321.done();
                                      }
                                      const zf::S r7316 = s7317;
                                      acc7315.add(r7316);
                                    }
                                    s7311 = acc7315.done();
                                  }
                                  const zf::S r7310 = s7311;
                                  acc7309.add(r7310);
                                }
                                s7305 = acc7309.done();
                              }
                              const zf::S r7304 = s7305;
                              acc7303.add(r7304);
                            }
                            s7299 = acc7303.done();
                          }
                          zf::S s7807;
                          {
                            zf::Acc acc7811(st);
                            for (zf::Arcs it7808(st, s695); it7808.next();) {
                              rt.tick();
                              const zf::Label h7809 = it7808.label;
                              const zf::S t7810 = it7808.target;
                              const zf::Path hp7888 = zf::Path::one(h7809);
                              zf::S s7813;
                              {
                                zf::Acc acc7817(st);
                                for (zf::Arcs it7814(st, t7810); it7814.next();) {
                                  rt.tick();
                                  const zf::Label h7815 = it7814.label;
                                  const zf::S t7816 = it7814.target;
                                  const zf::Path hp7889 = zf::Path::one(h7815);
                                  const zf::Path p7890 = zf::Path::cat(hp7888, hp7889);
                                  zf::S s7819;
                                  {
                                    zf::Acc acc7823(st);
                                    for (zf::Arcs it7820(st, t7816); it7820.next();) {
                                      rt.tick();
                                      const zf::Label h7821 = it7820.label;
                                      const zf::S t7822 = it7820.target;
                                      const zf::Path hp7891 = zf::Path::one(h7821);
                                      const zf::Path p7892 = zf::Path::cat(p7890, hp7891);
                                      zf::S s7825;
                                      {
                                        zf::Acc acc7829(st);
                                        for (zf::Arcs it7826(st, t7822); it7826.next();) {
                                          rt.tick();
                                          const zf::Label h7827 = it7826.label;
                                          const zf::S t7828 = it7826.target;
                                          const zf::Path hp7893 = zf::Path::one(h7827);
                                          const zf::Path p7894 = zf::Path::cat(p7892, hp7893);
                                          const zf::Path p7895 = zf::Path::cat(K15, p7894);
                                          const zf::S s7896 = zf::mat(st, zf::uni(zf::base(L28), zf::single(st, p7895)));
                                          zf::S s7831;
                                          {
                                            zf::Acc acc7835(st);
                                            for (zf::Arcs it7832(st, t7828); it7832.next();) {
                                              rt.tick();
                                              const zf::Label h7833 = it7832.label;
                                              const zf::S t7834 = it7832.target;
                                              const zf::Path hp7897 = zf::Path::one(h7833);
                                              zf::S s7837;
                                              {
                                                zf::Acc acc7841(st);
                                                for (zf::Arcs it7838(st, t7834); it7838.next();) {
                                                rt.tick();
                                                const zf::Label h7839 = it7838.label;
                                                const zf::S t7840 = it7838.target;
                                                const zf::Path hp7898 = zf::Path::one(h7839);
                                                const zf::Path p7899 = zf::Path::cat(hp7897, hp7898);
                                                zf::S s7843;
                                                {
                                                zf::Acc acc7847(st);
                                                for (zf::Arcs it7844(st, t7840); it7844.next();) {
                                                rt.tick();
                                                const zf::Label h7845 = it7844.label;
                                                const zf::S t7846 = it7844.target;
                                                const zf::Path hp7900 = zf::Path::one(h7845);
                                                const zf::Path p7901 = zf::Path::cat(p7899, hp7900);
                                                zf::S s7849;
                                                {
                                                zf::Acc acc7853(st);
                                                for (zf::Arcs it7850(st, t7846); it7850.next();) {
                                                rt.tick();
                                                const zf::Label h7851 = it7850.label;
                                                const zf::S t7852 = it7850.target;
                                                const zf::Path hp7902 = zf::Path::one(h7851);
                                                const zf::Path p7903 = zf::Path::cat(p7901, hp7902);
                                                const zf::Path p7904 = zf::Path::cat(K0, p7903);
                                                const zf::S s7905 = zf::mat(st, zf::uni(zf::base(s7896), zf::single(st, p7904)));
                                                zf::S s7855;
                                                {
                                                zf::Acc acc7859(st);
                                                for (zf::Arcs it7856(st, t7852); it7856.next();) {
                                                rt.tick();
                                                const zf::Label h7857 = it7856.label;
                                                const zf::S t7858 = it7856.target;
                                                const zf::Path hp7906 = zf::Path::one(h7857);
                                                zf::S s7861;
                                                {
                                                zf::Acc acc7865(st);
                                                for (zf::Arcs it7862(st, t7858); it7862.next();) {
                                                rt.tick();
                                                const zf::Label h7863 = it7862.label;
                                                const zf::S t7864 = it7862.target;
                                                const zf::Path hp7907 = zf::Path::one(h7863);
                                                const zf::Path p7908 = zf::Path::cat(hp7906, hp7907);
                                                zf::S s7867;
                                                {
                                                zf::Acc acc7871(st);
                                                for (zf::Arcs it7868(st, t7864); it7868.next();) {
                                                rt.tick();
                                                const zf::Label h7869 = it7868.label;
                                                const zf::S t7870 = it7868.target;
                                                const zf::Path hp7909 = zf::Path::one(h7869);
                                                const zf::Path p7910 = zf::Path::cat(p7908, hp7909);
                                                zf::S s7873;
                                                {
                                                zf::Acc acc7877(st);
                                                for (zf::Arcs it7874(st, t7870); it7874.next();) {
                                                rt.tick();
                                                const zf::Label h7875 = it7874.label;
                                                const zf::S t7876 = it7874.target;
                                                const zf::Path hp7911 = zf::Path::one(h7875);
                                                const zf::Path p7912 = zf::Path::cat(p7910, hp7911);
                                                const zf::Path p7913 = zf::Path::cat(K1, p7912);
                                                const zf::S s7914 = zf::mat(st, zf::uni(zf::base(s7905), zf::single(st, p7913)));
                                                zf::S s7879;
                                                {
                                                zf::Acc acc7883(st);
                                                for (zf::Arcs it7880(st, t7876); it7880.next();) {
                                                rt.tick();
                                                const zf::Label h7881 = it7880.label;
                                                const zf::S t7882 = it7880.target;
                                                const zf::Path hp7886 = zf::Path::one(h7881);
                                                const zf::S s8314 = f7916(rt, t7882, hp7886, s7914);
                                                const zf::S r7884 = s8314;
                                                acc7883.add(r7884);
                                                }
                                                s7879 = acc7883.done();
                                                }
                                                const zf::S r7878 = s7879;
                                                acc7877.add(r7878);
                                                }
                                                s7873 = acc7877.done();
                                                }
                                                const zf::S r7872 = s7873;
                                                acc7871.add(r7872);
                                                }
                                                s7867 = acc7871.done();
                                                }
                                                const zf::S r7866 = s7867;
                                                acc7865.add(r7866);
                                                }
                                                s7861 = acc7865.done();
                                                }
                                                const zf::S r7860 = s7861;
                                                acc7859.add(r7860);
                                                }
                                                s7855 = acc7859.done();
                                                }
                                                const zf::S r7854 = s7855;
                                                acc7853.add(r7854);
                                                }
                                                s7849 = acc7853.done();
                                                }
                                                const zf::S r7848 = s7849;
                                                acc7847.add(r7848);
                                                }
                                                s7843 = acc7847.done();
                                                }
                                                const zf::S r7842 = s7843;
                                                acc7841.add(r7842);
                                                }
                                                s7837 = acc7841.done();
                                              }
                                              const zf::S r7836 = s7837;
                                              acc7835.add(r7836);
                                            }
                                            s7831 = acc7835.done();
                                          }
                                          const zf::S r7830 = s7831;
                                          acc7829.add(r7830);
                                        }
                                        s7825 = acc7829.done();
                                      }
                                      const zf::S r7824 = s7825;
                                      acc7823.add(r7824);
                                    }
                                    s7819 = acc7823.done();
                                  }
                                  const zf::S r7818 = s7819;
                                  acc7817.add(r7818);
                                }
                                s7813 = acc7817.done();
                              }
                              const zf::S r7812 = s7813;
                              acc7811.add(r7812);
                            }
                            s7807 = acc7811.done();
                          }
                          zf::S s8315;
                          {
                            zf::Acc acc8319(st);
                            for (zf::Arcs it8316(st, s695); it8316.next();) {
                              rt.tick();
                              const zf::Label h8317 = it8316.label;
                              const zf::S t8318 = it8316.target;
                              const zf::Path hp8396 = zf::Path::one(h8317);
                              zf::S s8321;
                              {
                                zf::Acc acc8325(st);
                                for (zf::Arcs it8322(st, t8318); it8322.next();) {
                                  rt.tick();
                                  const zf::Label h8323 = it8322.label;
                                  const zf::S t8324 = it8322.target;
                                  const zf::Path hp8397 = zf::Path::one(h8323);
                                  const zf::Path p8398 = zf::Path::cat(hp8396, hp8397);
                                  zf::S s8327;
                                  {
                                    zf::Acc acc8331(st);
                                    for (zf::Arcs it8328(st, t8324); it8328.next();) {
                                      rt.tick();
                                      const zf::Label h8329 = it8328.label;
                                      const zf::S t8330 = it8328.target;
                                      const zf::Path hp8399 = zf::Path::one(h8329);
                                      const zf::Path p8400 = zf::Path::cat(p8398, hp8399);
                                      zf::S s8333;
                                      {
                                        zf::Acc acc8337(st);
                                        for (zf::Arcs it8334(st, t8330); it8334.next();) {
                                          rt.tick();
                                          const zf::Label h8335 = it8334.label;
                                          const zf::S t8336 = it8334.target;
                                          const zf::Path hp8401 = zf::Path::one(h8335);
                                          const zf::Path p8402 = zf::Path::cat(p8400, hp8401);
                                          const zf::Path p8403 = zf::Path::cat(K15, p8402);
                                          const zf::S s8404 = zf::mat(st, zf::uni(zf::base(L30), zf::single(st, p8403)));
                                          zf::S s8339;
                                          {
                                            zf::Acc acc8343(st);
                                            for (zf::Arcs it8340(st, t8336); it8340.next();) {
                                              rt.tick();
                                              const zf::Label h8341 = it8340.label;
                                              const zf::S t8342 = it8340.target;
                                              const zf::Path hp8405 = zf::Path::one(h8341);
                                              zf::S s8345;
                                              {
                                                zf::Acc acc8349(st);
                                                for (zf::Arcs it8346(st, t8342); it8346.next();) {
                                                rt.tick();
                                                const zf::Label h8347 = it8346.label;
                                                const zf::S t8348 = it8346.target;
                                                const zf::Path hp8406 = zf::Path::one(h8347);
                                                const zf::Path p8407 = zf::Path::cat(hp8405, hp8406);
                                                zf::S s8351;
                                                {
                                                zf::Acc acc8355(st);
                                                for (zf::Arcs it8352(st, t8348); it8352.next();) {
                                                rt.tick();
                                                const zf::Label h8353 = it8352.label;
                                                const zf::S t8354 = it8352.target;
                                                const zf::Path hp8408 = zf::Path::one(h8353);
                                                const zf::Path p8409 = zf::Path::cat(p8407, hp8408);
                                                zf::S s8357;
                                                {
                                                zf::Acc acc8361(st);
                                                for (zf::Arcs it8358(st, t8354); it8358.next();) {
                                                rt.tick();
                                                const zf::Label h8359 = it8358.label;
                                                const zf::S t8360 = it8358.target;
                                                const zf::Path hp8410 = zf::Path::one(h8359);
                                                const zf::Path p8411 = zf::Path::cat(p8409, hp8410);
                                                const zf::Path p8412 = zf::Path::cat(K0, p8411);
                                                const zf::S s8413 = zf::mat(st, zf::uni(zf::base(s8404), zf::single(st, p8412)));
                                                zf::S s8363;
                                                {
                                                zf::Acc acc8367(st);
                                                for (zf::Arcs it8364(st, t8360); it8364.next();) {
                                                rt.tick();
                                                const zf::Label h8365 = it8364.label;
                                                const zf::S t8366 = it8364.target;
                                                const zf::Path hp8414 = zf::Path::one(h8365);
                                                zf::S s8369;
                                                {
                                                zf::Acc acc8373(st);
                                                for (zf::Arcs it8370(st, t8366); it8370.next();) {
                                                rt.tick();
                                                const zf::Label h8371 = it8370.label;
                                                const zf::S t8372 = it8370.target;
                                                const zf::Path hp8415 = zf::Path::one(h8371);
                                                const zf::Path p8416 = zf::Path::cat(hp8414, hp8415);
                                                zf::S s8375;
                                                {
                                                zf::Acc acc8379(st);
                                                for (zf::Arcs it8376(st, t8372); it8376.next();) {
                                                rt.tick();
                                                const zf::Label h8377 = it8376.label;
                                                const zf::S t8378 = it8376.target;
                                                const zf::Path hp8417 = zf::Path::one(h8377);
                                                const zf::Path p8418 = zf::Path::cat(p8416, hp8417);
                                                zf::S s8381;
                                                {
                                                zf::Acc acc8385(st);
                                                for (zf::Arcs it8382(st, t8378); it8382.next();) {
                                                rt.tick();
                                                const zf::Label h8383 = it8382.label;
                                                const zf::S t8384 = it8382.target;
                                                const zf::Path hp8419 = zf::Path::one(h8383);
                                                const zf::Path p8420 = zf::Path::cat(p8418, hp8419);
                                                const zf::Path p8421 = zf::Path::cat(K1, p8420);
                                                const zf::S s8422 = zf::mat(st, zf::uni(zf::base(s8413), zf::single(st, p8421)));
                                                zf::S s8387;
                                                {
                                                zf::Acc acc8391(st);
                                                for (zf::Arcs it8388(st, t8384); it8388.next();) {
                                                rt.tick();
                                                const zf::Label h8389 = it8388.label;
                                                const zf::S t8390 = it8388.target;
                                                const zf::Path hp8394 = zf::Path::one(h8389);
                                                const zf::S s8822 = f8424(rt, t8390, hp8394, s8422);
                                                const zf::S r8392 = s8822;
                                                acc8391.add(r8392);
                                                }
                                                s8387 = acc8391.done();
                                                }
                                                const zf::S r8386 = s8387;
                                                acc8385.add(r8386);
                                                }
                                                s8381 = acc8385.done();
                                                }
                                                const zf::S r8380 = s8381;
                                                acc8379.add(r8380);
                                                }
                                                s8375 = acc8379.done();
                                                }
                                                const zf::S r8374 = s8375;
                                                acc8373.add(r8374);
                                                }
                                                s8369 = acc8373.done();
                                                }
                                                const zf::S r8368 = s8369;
                                                acc8367.add(r8368);
                                                }
                                                s8363 = acc8367.done();
                                                }
                                                const zf::S r8362 = s8363;
                                                acc8361.add(r8362);
                                                }
                                                s8357 = acc8361.done();
                                                }
                                                const zf::S r8356 = s8357;
                                                acc8355.add(r8356);
                                                }
                                                s8351 = acc8355.done();
                                                }
                                                const zf::S r8350 = s8351;
                                                acc8349.add(r8350);
                                                }
                                                s8345 = acc8349.done();
                                              }
                                              const zf::S r8344 = s8345;
                                              acc8343.add(r8344);
                                            }
                                            s8339 = acc8343.done();
                                          }
                                          const zf::S r8338 = s8339;
                                          acc8337.add(r8338);
                                        }
                                        s8333 = acc8337.done();
                                      }
                                      const zf::S r8332 = s8333;
                                      acc8331.add(r8332);
                                    }
                                    s8327 = acc8331.done();
                                  }
                                  const zf::S r8326 = s8327;
                                  acc8325.add(r8326);
                                }
                                s8321 = acc8325.done();
                              }
                              const zf::S r8320 = s8321;
                              acc8319.add(r8320);
                            }
                            s8315 = acc8319.done();
                          }
                          const zf::S s8823 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(q623), s681)), zf::mat(st, zf::cat(zf::base(q624), s1203)), zf::mat(st, zf::cat(zf::base(q625), s1711)), zf::mat(st, zf::cat(zf::base(q626), s2219)), zf::mat(st, zf::cat(zf::base(q627), s2727)), zf::mat(st, zf::cat(zf::base(q628), s3235)), zf::mat(st, zf::cat(zf::base(q629), s3743)), zf::mat(st, zf::cat(zf::base(q630), s4251)), zf::mat(st, zf::cat(zf::base(q631), s4759)), zf::mat(st, zf::cat(zf::base(q632), s5267)), zf::mat(st, zf::cat(zf::base(q633), s5775)), zf::mat(st, zf::cat(zf::base(q634), s6283)), zf::mat(st, zf::cat(zf::base(q635), s6791)), zf::mat(st, zf::cat(zf::base(q636), s7299)), zf::mat(st, zf::cat(zf::base(q637), s7807)), zf::mat(st, zf::cat(zf::base(q638), s8315))}));
                          zf::S s680;
                          {
                            zf::Acc acc8827(st);
                            for (zf::Arcs it8824(st, s8823); it8824.next();) {
                              rt.tick();
                              const zf::Label h8825 = it8824.label;
                              const zf::S t8826 = it8824.target;
                              const zf::Path hp8871 = zf::Path::one(h8825);
                              zf::S s8829;
                              {
                                zf::Acc acc8833(st);
                                for (zf::Arcs it8830(st, t8826); it8830.next();) {
                                  rt.tick();
                                  const zf::Label h8831 = it8830.label;
                                  const zf::S t8832 = it8830.target;
                                  const zf::Path hp8872 = zf::Path::one(h8831);
                                  const zf::Path p8873 = zf::Path::cat(hp8871, hp8872);
                                  zf::S s8835;
                                  {
                                    zf::Acc acc8839(st);
                                    for (zf::Arcs it8836(st, t8832); it8836.next();) {
                                      rt.tick();
                                      const zf::Label h8837 = it8836.label;
                                      const zf::S t8838 = it8836.target;
                                      const zf::Path hp8874 = zf::Path::one(h8837);
                                      const zf::Path p8875 = zf::Path::cat(p8873, hp8874);
                                      zf::S s8841;
                                      {
                                        zf::Acc acc8845(st);
                                        for (zf::Arcs it8842(st, t8838); it8842.next();) {
                                          rt.tick();
                                          const zf::Label h8843 = it8842.label;
                                          const zf::S t8844 = it8842.target;
                                          const zf::Path hp8876 = zf::Path::one(h8843);
                                          const zf::Path p8877 = zf::Path::cat(p8875, hp8876);
                                          zf::S s8847;
                                          {
                                            zf::Acc acc8851(st);
                                            for (zf::Arcs it8848(st, q639); it8848.next();) {
                                              rt.tick();
                                              const zf::Label h8849 = it8848.label;
                                              const zf::S t8850 = it8848.target;
                                              const zf::Path hp8879 = zf::Path::one(h8849);
                                              zf::S s8853;
                                              {
                                                zf::Acc acc8857(st);
                                                for (zf::Arcs it8854(st, t8850); it8854.next();) {
                                                rt.tick();
                                                const zf::Label h8855 = it8854.label;
                                                const zf::S t8856 = it8854.target;
                                                const zf::Path hp8880 = zf::Path::one(h8855);
                                                const zf::Path p8881 = zf::Path::cat(hp8879, hp8880);
                                                zf::S s8859;
                                                {
                                                zf::Acc acc8863(st);
                                                for (zf::Arcs it8860(st, t8856); it8860.next();) {
                                                rt.tick();
                                                const zf::Label h8861 = it8860.label;
                                                const zf::S t8862 = it8860.target;
                                                const zf::Path hp8882 = zf::Path::one(h8861);
                                                const zf::Path p8883 = zf::Path::cat(p8881, hp8882);
                                                zf::S s8865;
                                                {
                                                zf::Acc acc8869(st);
                                                for (zf::Arcs it8866(st, t8862); it8866.next();) {
                                                rt.tick();
                                                const zf::Label h8867 = it8866.label;
                                                const zf::S t8868 = it8866.target;
                                                const zf::S s8878 = st.unwrap(t8868, p8877);
                                                const zf::Path hp8884 = zf::Path::one(h8867);
                                                const zf::Path p8885 = zf::Path::cat(p8883, hp8884);
                                                const zf::S r8870 = zf::mat(st, zf::wrap(zf::base(s8878), p8885));
                                                acc8869.add(r8870);
                                                }
                                                s8865 = acc8869.done();
                                                }
                                                const zf::S r8864 = s8865;
                                                acc8863.add(r8864);
                                                }
                                                s8859 = acc8863.done();
                                                }
                                                const zf::S r8858 = s8859;
                                                acc8857.add(r8858);
                                                }
                                                s8853 = acc8857.done();
                                              }
                                              const zf::S r8852 = s8853;
                                              acc8851.add(r8852);
                                            }
                                            s8847 = acc8851.done();
                                          }
                                          const zf::S r8846 = zf::mat(st, zf::cat(zf::base(s8847), t8844));
                                          acc8845.add(r8846);
                                        }
                                        s8841 = acc8845.done();
                                      }
                                      const zf::S r8840 = s8841;
                                      acc8839.add(r8840);
                                    }
                                    s8835 = acc8839.done();
                                  }
                                  const zf::S r8834 = s8835;
                                  acc8833.add(r8834);
                                }
                                s8829 = acc8833.done();
                              }
                              const zf::S r8828 = s8829;
                              acc8827.add(r8828);
                            }
                            s680 = acc8827.done();
                          }
                          zf::S s679;
                          {
                            zf::Acc acc8889(st);
                            for (zf::Arcs it8886(st, s680); it8886.next();) {
                              rt.tick();
                              const zf::Label h8887 = it8886.label;
                              const zf::S t8888 = it8886.target;
                              const zf::Path hp8910 = zf::Path::one(h8887);
                              zf::S s8891;
                              {
                                zf::Acc acc8895(st);
                                for (zf::Arcs it8892(st, t8888); it8892.next();) {
                                  rt.tick();
                                  const zf::Label h8893 = it8892.label;
                                  const zf::S t8894 = it8892.target;
                                  const zf::Path hp8911 = zf::Path::one(h8893);
                                  const zf::Path p8912 = zf::Path::cat(hp8910, hp8911);
                                  zf::S s8897;
                                  {
                                    zf::Acc acc8901(st);
                                    for (zf::Arcs it8898(st, t8894); it8898.next();) {
                                      rt.tick();
                                      const zf::Label h8899 = it8898.label;
                                      const zf::S t8900 = it8898.target;
                                      const zf::Path hp8913 = zf::Path::one(h8899);
                                      const zf::Path p8914 = zf::Path::cat(p8912, hp8913);
                                      zf::S s8903;
                                      {
                                        zf::Acc acc8907(st);
                                        for (zf::Arcs it8904(st, t8900); it8904.next();) {
                                          rt.tick();
                                          const zf::Label h8905 = it8904.label;
                                          const zf::S t8906 = it8904.target;
                                          const zf::Path hp8915 = zf::Path::one(h8905);
                                          const zf::Path p8916 = zf::Path::cat(p8914, hp8915);
                                          const zf::Path p8917 = zf::Path::cat(q640, p8916);
                                          const zf::Path p8918 = zf::Path::cat(p8917, q640);
                                          const zf::S s8919 = st.unwrap(q641, p8918);
                                          const zf::S s8951 = st.unwrap(t8906, K0);
                                          const zf::S s8952 = st.unwrap(t8906, K1);
                                          const zf::S s8953 = st.unwrap(t8906, K2);
                                          const zf::S s8954 = st.unwrap(t8906, K3);
                                          const zf::S s8955 = st.unwrap(t8906, K4);
                                          const zf::S s8956 = st.unwrap(t8906, K5);
                                          const zf::S s8957 = st.unwrap(t8906, K6);
                                          const zf::S s8958 = st.unwrap(t8906, K7);
                                          const zf::S s8959 = st.unwrap(t8906, K8);
                                          const zf::S s8960 = st.unwrap(t8906, K9);
                                          const zf::S s8961 = st.unwrap(t8906, K10);
                                          const zf::S s8962 = st.unwrap(t8906, K11);
                                          const zf::S s8963 = st.unwrap(t8906, K12);
                                          const zf::S s8964 = st.unwrap(t8906, K14);
                                          const zf::S s8965 = st.unwrap(t8906, K13);
                                          const zf::S s8966 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8951), s8952), s8953), s8954), s8955), s8956), s8957), s8958), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8967 = st.unwrap(t8906, K15);
                                          const zf::S s8968 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8967), s8952), s8953), s8954), s8955), s8956), s8957), s8958), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8969 = zf::mat(st, zf::cat(zf::base(s8967), s8951));
                                          const zf::S s8970 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8969), s8953), s8954), s8955), s8956), s8957), s8958), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8971 = zf::mat(st, zf::cat(zf::base(s8969), s8952));
                                          const zf::S s8972 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8971), s8954), s8955), s8956), s8957), s8958), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8973 = zf::mat(st, zf::cat(zf::base(s8971), s8953));
                                          const zf::S s8974 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8973), s8955), s8956), s8957), s8958), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8975 = zf::mat(st, zf::cat(zf::base(s8973), s8954));
                                          const zf::S s8976 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8975), s8956), s8957), s8958), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8977 = zf::mat(st, zf::cat(zf::base(s8975), s8955));
                                          const zf::S s8978 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8977), s8957), s8958), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8979 = zf::mat(st, zf::cat(zf::base(s8977), s8956));
                                          const zf::S s8980 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8979), s8958), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8981 = zf::mat(st, zf::cat(zf::base(s8979), s8957));
                                          const zf::S s8982 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8981), s8959), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8983 = zf::mat(st, zf::cat(zf::base(s8981), s8958));
                                          const zf::S s8984 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8983), s8960), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8985 = zf::mat(st, zf::cat(zf::base(s8983), s8959));
                                          const zf::S s8986 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8985), s8961), s8962), s8963), s8964), s8965));
                                          const zf::S s8987 = zf::mat(st, zf::cat(zf::base(s8985), s8960));
                                          const zf::S s8988 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s8987), s8962), s8963), s8964), s8965));
                                          const zf::S s8989 = zf::mat(st, zf::cat(zf::base(s8987), s8961));
                                          const zf::S s8990 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::base(s8989), s8963), s8964), s8965));
                                          const zf::S s8991 = zf::mat(st, zf::cat(zf::base(s8989), s8962));
                                          const zf::S s8992 = zf::mat(st, zf::cat(zf::cat(zf::base(s8991), s8964), s8965));
                                          const zf::S s8993 = zf::mat(st, zf::cat(zf::base(s8991), s8963));
                                          const zf::S s8994 = zf::mat(st, zf::cat(zf::base(s8993), s8965));
                                          const zf::S s8995 = zf::mat(st, zf::cat(zf::base(s8993), s8964));
                                          zf::S s8909;
                                          {
                                            zf::Acc acc8923(st);
                                            for (zf::Arcs it8920(st, s8919); it8920.next();) {
                                              rt.tick();
                                              const zf::Label h8921 = it8920.label;
                                              const zf::S t8922 = it8920.target;
                                              const zf::Path hp8943 = zf::Path::one(h8921);
                                              zf::S s8925;
                                              {
                                                zf::Acc acc8929(st);
                                                for (zf::Arcs it8926(st, t8922); it8926.next();) {
                                                rt.tick();
                                                const zf::Label h8927 = it8926.label;
                                                const zf::S t8928 = it8926.target;
                                                const zf::Path hp8944 = zf::Path::one(h8927);
                                                const zf::Path p8945 = zf::Path::cat(hp8943, hp8944);
                                                zf::S s8931;
                                                {
                                                zf::Acc acc8935(st);
                                                for (zf::Arcs it8932(st, t8928); it8932.next();) {
                                                rt.tick();
                                                const zf::Label h8933 = it8932.label;
                                                const zf::S t8934 = it8932.target;
                                                const zf::Path hp8946 = zf::Path::one(h8933);
                                                const zf::Path p8947 = zf::Path::cat(p8945, hp8946);
                                                zf::S s8937;
                                                {
                                                zf::Acc acc8941(st);
                                                for (zf::Arcs it8938(st, t8934); it8938.next();) {
                                                rt.tick();
                                                const zf::Label h8939 = it8938.label;
                                                const zf::S t8940 = it8938.target;
                                                const zf::Path hp8948 = zf::Path::one(h8939);
                                                const zf::Path p8949 = zf::Path::cat(p8947, hp8948);
                                                const zf::S s8950 = zf::mat(st, zf::single(st, p8949));
                                                const zf::S r8942 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L1)), s8966)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L3)), s8968)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L5)), s8970)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L7)), s8972)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L9)), s8974)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L11)), s8976)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L13)), s8978)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L15)), s8980)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L17)), s8982)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L19)), s8984)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L21)), s8986)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L23)), s8988)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L25)), s8990)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L27)), s8992)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L29)), s8994)), zf::mat(st, zf::cat(zf::inter(zf::base(s8950), zf::base(L31)), s8995))}));
                                                acc8941.add(r8942);
                                                }
                                                s8937 = acc8941.done();
                                                }
                                                const zf::S r8936 = s8937;
                                                acc8935.add(r8936);
                                                }
                                                s8931 = acc8935.done();
                                                }
                                                const zf::S r8930 = s8931;
                                                acc8929.add(r8930);
                                                }
                                                s8925 = acc8929.done();
                                              }
                                              const zf::S r8924 = s8925;
                                              acc8923.add(r8924);
                                            }
                                            s8909 = acc8923.done();
                                          }
                                          const zf::S r8908 = s8909;
                                          acc8907.add(r8908);
                                        }
                                        s8903 = acc8907.done();
                                      }
                                      const zf::S r8902 = s8903;
                                      acc8901.add(r8902);
                                    }
                                    s8897 = acc8901.done();
                                  }
                                  const zf::S r8896 = s8897;
                                  acc8895.add(r8896);
                                }
                                s8891 = acc8895.done();
                              }
                              const zf::S r8890 = s8891;
                              acc8889.add(r8890);
                            }
                            s679 = acc8889.done();
                          }
                          const zf::S r678 = s679;
                          acc677.add(r678);
                        }
                        s673 = acc677.done();
                      }
                      const zf::S r672 = s673;
                      acc671.add(r672);
                    }
                    s667 = acc671.done();
                  }
                  const zf::S r666 = s667;
                  acc665.add(r666);
                }
                s661 = acc665.done();
              }
              const zf::S r660 = s661;
              acc659.add(r660);
            }
            s655 = acc659.done();
          }
          const zf::S r654 = s655;
          acc653.add(r654);
        }
        s649 = acc653.done();
      }
      const zf::S r648 = s649;
      acc647.add(r648);
    }
    s643 = acc647.done();
  }
  return s643;
}
static zf::S f467(zf::Rt& rt, zf::S q408, const zf::Path& q414, const zf::Path& q447, zf::S q448, zf::S q449, zf::S q450, zf::S q451, zf::S q452, zf::S q453, zf::S q454, zf::S q455, zf::S q456, zf::S q457, zf::S q458, zf::S q459, zf::S q460, zf::S q461, zf::S q462, zf::S q463, zf::S q464, const zf::Path& q465, zf::S q466) {
  zf::Store& st = rt.st;
  zf::S s468;
  {
    zf::Acc acc472(st);
    for (zf::Arcs it469(st, q408); it469.next();) {
      rt.tick();
      const zf::Label h470 = it469.label;
      const zf::S t471 = it469.target;
      const zf::Path hp587 = zf::Path::one(h470);
      const zf::Path p588 = zf::Path::cat(q414, hp587);
      const zf::Path p589 = zf::Path::cat(q447, p588);
      zf::S s474;
      {
        zf::Acc acc478(st);
        for (zf::Arcs it475(st, t471); it475.next();) {
          rt.tick();
          const zf::Label h476 = it475.label;
          const zf::S t477 = it475.target;
          const zf::Path hp590 = zf::Path::one(h476);
          zf::S s480;
          {
            zf::Acc acc484(st);
            for (zf::Arcs it481(st, t477); it481.next();) {
              rt.tick();
              const zf::Label h482 = it481.label;
              const zf::S t483 = it481.target;
              const zf::Path hp591 = zf::Path::one(h482);
              const zf::Path p592 = zf::Path::cat(hp590, hp591);
              zf::S s486;
              {
                zf::Acc acc490(st);
                for (zf::Arcs it487(st, t483); it487.next();) {
                  rt.tick();
                  const zf::Label h488 = it487.label;
                  const zf::S t489 = it487.target;
                  const zf::Path hp593 = zf::Path::one(h488);
                  const zf::Path p594 = zf::Path::cat(p592, hp593);
                  zf::S s492;
                  {
                    zf::Acc acc496(st);
                    for (zf::Arcs it493(st, t489); it493.next();) {
                      rt.tick();
                      const zf::Label h494 = it493.label;
                      const zf::S t495 = it493.target;
                      const zf::Path hp595 = zf::Path::one(h494);
                      const zf::Path p596 = zf::Path::cat(p594, hp595);
                      const zf::Path p597 = zf::Path::cat(p589, p596);
                      zf::S s498;
                      {
                        zf::Acc acc502(st);
                        for (zf::Arcs it499(st, t495); it499.next();) {
                          rt.tick();
                          const zf::Label h500 = it499.label;
                          const zf::S t501 = it499.target;
                          const zf::Path hp598 = zf::Path::one(h500);
                          zf::S s504;
                          {
                            zf::Acc acc508(st);
                            for (zf::Arcs it505(st, t501); it505.next();) {
                              rt.tick();
                              const zf::Label h506 = it505.label;
                              const zf::S t507 = it505.target;
                              const zf::Path hp599 = zf::Path::one(h506);
                              const zf::Path p600 = zf::Path::cat(hp598, hp599);
                              zf::S s510;
                              {
                                zf::Acc acc514(st);
                                for (zf::Arcs it511(st, t507); it511.next();) {
                                  rt.tick();
                                  const zf::Label h512 = it511.label;
                                  const zf::S t513 = it511.target;
                                  const zf::Path hp601 = zf::Path::one(h512);
                                  const zf::Path p602 = zf::Path::cat(p600, hp601);
                                  zf::S s516;
                                  {
                                    zf::Acc acc520(st);
                                    for (zf::Arcs it517(st, t513); it517.next();) {
                                      rt.tick();
                                      const zf::Label h518 = it517.label;
                                      const zf::S t519 = it517.target;
                                      const zf::Path hp603 = zf::Path::one(h518);
                                      const zf::Path p604 = zf::Path::cat(p602, hp603);
                                      const zf::Path p605 = zf::Path::cat(p597, p604);
                                      zf::S s522;
                                      {
                                        zf::Acc acc526(st);
                                        for (zf::Arcs it523(st, t519); it523.next();) {
                                          rt.tick();
                                          const zf::Label h524 = it523.label;
                                          const zf::S t525 = it523.target;
                                          const zf::Path hp606 = zf::Path::one(h524);
                                          zf::S s528;
                                          {
                                            zf::Acc acc532(st);
                                            for (zf::Arcs it529(st, t525); it529.next();) {
                                              rt.tick();
                                              const zf::Label h530 = it529.label;
                                              const zf::S t531 = it529.target;
                                              const zf::Path hp607 = zf::Path::one(h530);
                                              const zf::Path p608 = zf::Path::cat(hp606, hp607);
                                              zf::S s534;
                                              {
                                                zf::Acc acc538(st);
                                                for (zf::Arcs it535(st, t531); it535.next();) {
                                                rt.tick();
                                                const zf::Label h536 = it535.label;
                                                const zf::S t537 = it535.target;
                                                const zf::Path hp609 = zf::Path::one(h536);
                                                const zf::Path p610 = zf::Path::cat(p608, hp609);
                                                zf::S s540;
                                                {
                                                zf::Acc acc544(st);
                                                for (zf::Arcs it541(st, t537); it541.next();) {
                                                rt.tick();
                                                const zf::Label h542 = it541.label;
                                                const zf::S t543 = it541.target;
                                                const zf::Path hp611 = zf::Path::one(h542);
                                                const zf::Path p612 = zf::Path::cat(p610, hp611);
                                                const zf::Path p613 = zf::Path::cat(p605, p612);
                                                zf::S s546;
                                                {
                                                zf::Acc acc550(st);
                                                for (zf::Arcs it547(st, t543); it547.next();) {
                                                rt.tick();
                                                const zf::Label h548 = it547.label;
                                                const zf::S t549 = it547.target;
                                                const zf::Path hp614 = zf::Path::one(h548);
                                                zf::S s552;
                                                {
                                                zf::Acc acc556(st);
                                                for (zf::Arcs it553(st, t549); it553.next();) {
                                                rt.tick();
                                                const zf::Label h554 = it553.label;
                                                const zf::S t555 = it553.target;
                                                const zf::Path hp615 = zf::Path::one(h554);
                                                const zf::Path p616 = zf::Path::cat(hp614, hp615);
                                                zf::S s558;
                                                {
                                                zf::Acc acc562(st);
                                                for (zf::Arcs it559(st, t555); it559.next();) {
                                                rt.tick();
                                                const zf::Label h560 = it559.label;
                                                const zf::S t561 = it559.target;
                                                const zf::Path hp617 = zf::Path::one(h560);
                                                const zf::Path p618 = zf::Path::cat(p616, hp617);
                                                zf::S s564;
                                                {
                                                zf::Acc acc568(st);
                                                for (zf::Arcs it565(st, t561); it565.next();) {
                                                rt.tick();
                                                const zf::Label h566 = it565.label;
                                                const zf::S t567 = it565.target;
                                                const zf::Path hp619 = zf::Path::one(h566);
                                                const zf::Path p620 = zf::Path::cat(p618, hp619);
                                                const zf::Path p621 = zf::Path::cat(p613, p620);
                                                zf::S s570;
                                                {
                                                zf::Acc acc574(st);
                                                for (zf::Arcs it571(st, t567); it571.next();) {
                                                rt.tick();
                                                const zf::Label h572 = it571.label;
                                                const zf::S t573 = it571.target;
                                                const zf::Path hp583 = zf::Path::one(h572);
                                                zf::S s576;
                                                {
                                                zf::Acc acc580(st);
                                                for (zf::Arcs it577(st, t573); it577.next();) {
                                                rt.tick();
                                                const zf::Label h578 = it577.label;
                                                const zf::S t579 = it577.target;
                                                const zf::Path hp584 = zf::Path::one(h578);
                                                const zf::Path p585 = zf::Path::cat(hp583, hp584);
                                                const zf::S s8996 = f642(rt, t579, p585, p621, q448, q449, q450, q451, q452, q453, q454, q455, q456, q457, q458, q459, q460, q461, q462, q463, q464, q465, q466);
                                                const zf::S r581 = s8996;
                                                acc580.add(r581);
                                                }
                                                s576 = acc580.done();
                                                }
                                                const zf::S r575 = s576;
                                                acc574.add(r575);
                                                }
                                                s570 = acc574.done();
                                                }
                                                const zf::S r569 = s570;
                                                acc568.add(r569);
                                                }
                                                s564 = acc568.done();
                                                }
                                                const zf::S r563 = s564;
                                                acc562.add(r563);
                                                }
                                                s558 = acc562.done();
                                                }
                                                const zf::S r557 = s558;
                                                acc556.add(r557);
                                                }
                                                s552 = acc556.done();
                                                }
                                                const zf::S r551 = s552;
                                                acc550.add(r551);
                                                }
                                                s546 = acc550.done();
                                                }
                                                const zf::S r545 = s546;
                                                acc544.add(r545);
                                                }
                                                s540 = acc544.done();
                                                }
                                                const zf::S r539 = s540;
                                                acc538.add(r539);
                                                }
                                                s534 = acc538.done();
                                              }
                                              const zf::S r533 = s534;
                                              acc532.add(r533);
                                            }
                                            s528 = acc532.done();
                                          }
                                          const zf::S r527 = s528;
                                          acc526.add(r527);
                                        }
                                        s522 = acc526.done();
                                      }
                                      const zf::S r521 = s522;
                                      acc520.add(r521);
                                    }
                                    s516 = acc520.done();
                                  }
                                  const zf::S r515 = s516;
                                  acc514.add(r515);
                                }
                                s510 = acc514.done();
                              }
                              const zf::S r509 = s510;
                              acc508.add(r509);
                            }
                            s504 = acc508.done();
                          }
                          const zf::S r503 = s504;
                          acc502.add(r503);
                        }
                        s498 = acc502.done();
                      }
                      const zf::S r497 = s498;
                      acc496.add(r497);
                    }
                    s492 = acc496.done();
                  }
                  const zf::S r491 = s492;
                  acc490.add(r491);
                }
                s486 = acc490.done();
              }
              const zf::S r485 = s486;
              acc484.add(r485);
            }
            s480 = acc484.done();
          }
          const zf::S r479 = s480;
          acc478.add(r479);
        }
        s474 = acc478.done();
      }
      const zf::S r473 = s474;
      acc472.add(r473);
    }
    s468 = acc472.done();
  }
  return s468;
}
static zf::S f293(zf::Rt& rt, zf::S q121, const zf::Path& q153, zf::S q163, zf::S q165, zf::S q167, zf::S q169, zf::S q171, zf::S q173, zf::S q175, zf::S q177, zf::S q179, zf::S q181, zf::S q183, zf::S q185, zf::S q187, zf::S q189, zf::S q191, zf::S q193, zf::S q290, const zf::Path& q291, zf::S q292) {
  zf::Store& st = rt.st;
  zf::S s294;
  {
    zf::Acc acc298(st);
    for (zf::Arcs it295(st, q121); it295.next();) {
      rt.tick();
      const zf::Label h296 = it295.label;
      const zf::S t297 = it295.target;
      const zf::Path hp415 = zf::Path::one(h296);
      zf::S s300;
      {
        zf::Acc acc304(st);
        for (zf::Arcs it301(st, t297); it301.next();) {
          rt.tick();
          const zf::Label h302 = it301.label;
          const zf::S t303 = it301.target;
          const zf::Path hp416 = zf::Path::one(h302);
          const zf::Path p417 = zf::Path::cat(hp415, hp416);
          zf::S s306;
          {
            zf::Acc acc310(st);
            for (zf::Arcs it307(st, t303); it307.next();) {
              rt.tick();
              const zf::Label h308 = it307.label;
              const zf::S t309 = it307.target;
              const zf::Path hp418 = zf::Path::one(h308);
              const zf::Path p419 = zf::Path::cat(p417, hp418);
              zf::S s312;
              {
                zf::Acc acc316(st);
                for (zf::Arcs it313(st, t309); it313.next();) {
                  rt.tick();
                  const zf::Label h314 = it313.label;
                  const zf::S t315 = it313.target;
                  const zf::Path hp420 = zf::Path::one(h314);
                  const zf::Path p421 = zf::Path::cat(p419, hp420);
                  const zf::Path p422 = zf::Path::cat(q153, p421);
                  zf::S s318;
                  {
                    zf::Acc acc322(st);
                    for (zf::Arcs it319(st, t315); it319.next();) {
                      rt.tick();
                      const zf::Label h320 = it319.label;
                      const zf::S t321 = it319.target;
                      const zf::Path hp423 = zf::Path::one(h320);
                      zf::S s324;
                      {
                        zf::Acc acc328(st);
                        for (zf::Arcs it325(st, t321); it325.next();) {
                          rt.tick();
                          const zf::Label h326 = it325.label;
                          const zf::S t327 = it325.target;
                          const zf::Path hp424 = zf::Path::one(h326);
                          const zf::Path p425 = zf::Path::cat(hp423, hp424);
                          zf::S s330;
                          {
                            zf::Acc acc334(st);
                            for (zf::Arcs it331(st, t327); it331.next();) {
                              rt.tick();
                              const zf::Label h332 = it331.label;
                              const zf::S t333 = it331.target;
                              const zf::Path hp426 = zf::Path::one(h332);
                              const zf::Path p427 = zf::Path::cat(p425, hp426);
                              zf::S s336;
                              {
                                zf::Acc acc340(st);
                                for (zf::Arcs it337(st, t333); it337.next();) {
                                  rt.tick();
                                  const zf::Label h338 = it337.label;
                                  const zf::S t339 = it337.target;
                                  const zf::Path hp428 = zf::Path::one(h338);
                                  const zf::Path p429 = zf::Path::cat(p427, hp428);
                                  const zf::Path p430 = zf::Path::cat(p422, p429);
                                  zf::S s342;
                                  {
                                    zf::Acc acc346(st);
                                    for (zf::Arcs it343(st, t339); it343.next();) {
                                      rt.tick();
                                      const zf::Label h344 = it343.label;
                                      const zf::S t345 = it343.target;
                                      const zf::Path hp431 = zf::Path::one(h344);
                                      zf::S s348;
                                      {
                                        zf::Acc acc352(st);
                                        for (zf::Arcs it349(st, t345); it349.next();) {
                                          rt.tick();
                                          const zf::Label h350 = it349.label;
                                          const zf::S t351 = it349.target;
                                          const zf::Path hp432 = zf::Path::one(h350);
                                          const zf::Path p433 = zf::Path::cat(hp431, hp432);
                                          zf::S s354;
                                          {
                                            zf::Acc acc358(st);
                                            for (zf::Arcs it355(st, t351); it355.next();) {
                                              rt.tick();
                                              const zf::Label h356 = it355.label;
                                              const zf::S t357 = it355.target;
                                              const zf::Path hp434 = zf::Path::one(h356);
                                              const zf::Path p435 = zf::Path::cat(p433, hp434);
                                              zf::S s360;
                                              {
                                                zf::Acc acc364(st);
                                                for (zf::Arcs it361(st, t357); it361.next();) {
                                                rt.tick();
                                                const zf::Label h362 = it361.label;
                                                const zf::S t363 = it361.target;
                                                const zf::Path hp436 = zf::Path::one(h362);
                                                const zf::Path p437 = zf::Path::cat(p435, hp436);
                                                const zf::Path p438 = zf::Path::cat(p430, p437);
                                                zf::S s366;
                                                {
                                                zf::Acc acc370(st);
                                                for (zf::Arcs it367(st, t363); it367.next();) {
                                                rt.tick();
                                                const zf::Label h368 = it367.label;
                                                const zf::S t369 = it367.target;
                                                const zf::Path hp439 = zf::Path::one(h368);
                                                zf::S s372;
                                                {
                                                zf::Acc acc376(st);
                                                for (zf::Arcs it373(st, t369); it373.next();) {
                                                rt.tick();
                                                const zf::Label h374 = it373.label;
                                                const zf::S t375 = it373.target;
                                                const zf::Path hp440 = zf::Path::one(h374);
                                                const zf::Path p441 = zf::Path::cat(hp439, hp440);
                                                zf::S s378;
                                                {
                                                zf::Acc acc382(st);
                                                for (zf::Arcs it379(st, t375); it379.next();) {
                                                rt.tick();
                                                const zf::Label h380 = it379.label;
                                                const zf::S t381 = it379.target;
                                                const zf::Path hp442 = zf::Path::one(h380);
                                                const zf::Path p443 = zf::Path::cat(p441, hp442);
                                                zf::S s384;
                                                {
                                                zf::Acc acc388(st);
                                                for (zf::Arcs it385(st, t381); it385.next();) {
                                                rt.tick();
                                                const zf::Label h386 = it385.label;
                                                const zf::S t387 = it385.target;
                                                const zf::Path hp444 = zf::Path::one(h386);
                                                const zf::Path p445 = zf::Path::cat(p443, hp444);
                                                const zf::Path p446 = zf::Path::cat(p438, p445);
                                                zf::S s390;
                                                {
                                                zf::Acc acc394(st);
                                                for (zf::Arcs it391(st, t387); it391.next();) {
                                                rt.tick();
                                                const zf::Label h392 = it391.label;
                                                const zf::S t393 = it391.target;
                                                const zf::Path hp409 = zf::Path::one(h392);
                                                zf::S s396;
                                                {
                                                zf::Acc acc400(st);
                                                for (zf::Arcs it397(st, t393); it397.next();) {
                                                rt.tick();
                                                const zf::Label h398 = it397.label;
                                                const zf::S t399 = it397.target;
                                                const zf::Path hp410 = zf::Path::one(h398);
                                                const zf::Path p411 = zf::Path::cat(hp409, hp410);
                                                zf::S s402;
                                                {
                                                zf::Acc acc406(st);
                                                for (zf::Arcs it403(st, t399); it403.next();) {
                                                rt.tick();
                                                const zf::Label h404 = it403.label;
                                                const zf::S t405 = it403.target;
                                                const zf::Path hp412 = zf::Path::one(h404);
                                                const zf::Path p413 = zf::Path::cat(p411, hp412);
                                                const zf::S s8997 = f467(rt, t405, p413, p446, q163, q165, q167, q169, q171, q173, q175, q177, q179, q181, q183, q185, q187, q189, q191, q193, q290, q291, q292);
                                                const zf::S r407 = s8997;
                                                acc406.add(r407);
                                                }
                                                s402 = acc406.done();
                                                }
                                                const zf::S r401 = s402;
                                                acc400.add(r401);
                                                }
                                                s396 = acc400.done();
                                                }
                                                const zf::S r395 = s396;
                                                acc394.add(r395);
                                                }
                                                s390 = acc394.done();
                                                }
                                                const zf::S r389 = s390;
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
  return s294;
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 1);
  L2 = rt.st.lit(L2d, L2e, 1);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 1);
  L5 = rt.st.lit(L5d, L5e, 1);
  L6 = rt.st.lit(L6d, L6e, 1);
  L7 = rt.st.lit(L7d, L7e, 1);
  L8 = rt.st.lit(L8d, L8e, 1);
  L9 = rt.st.lit(L9d, L9e, 1);
  L10 = rt.st.lit(L10d, L10e, 1);
  L11 = rt.st.lit(L11d, L11e, 1);
  L12 = rt.st.lit(L12d, L12e, 1);
  L13 = rt.st.lit(L13d, L13e, 1);
  L14 = rt.st.lit(L14d, L14e, 1);
  L15 = rt.st.lit(L15d, L15e, 1);
  L16 = rt.st.lit(L16d, L16e, 1);
  L17 = rt.st.lit(L17d, L17e, 1);
  L18 = rt.st.lit(L18d, L18e, 1);
  L19 = rt.st.lit(L19d, L19e, 1);
  L20 = rt.st.lit(L20d, L20e, 1);
  L21 = rt.st.lit(L21d, L21e, 1);
  L22 = rt.st.lit(L22d, L22e, 1);
  L23 = rt.st.lit(L23d, L23e, 1);
  L24 = rt.st.lit(L24d, L24e, 1);
  L25 = rt.st.lit(L25d, L25e, 1);
  L26 = rt.st.lit(L26d, L26e, 1);
  L27 = rt.st.lit(L27d, L27e, 1);
  L28 = rt.st.lit(L28d, L28e, 1);
  L29 = rt.st.lit(L29d, L29e, 1);
  L30 = rt.st.lit(L30d, L30e, 1);
  L31 = rt.st.lit(L31d, L31e, 1);
  L32 = rt.st.lit(L32d, L32e, 96);
  L33 = rt.st.lit(L33d, L33e, 16);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s194;
  {
    zf::Acc acc198(st);
    for (zf::Arcs it195(st, L32); it195.next();) {
      rt.tick();
      const zf::Label h196 = it195.label;
      const zf::S t197 = it195.target;
      const zf::Path hp274 = zf::Path::one(h196);
      zf::S s200;
      {
        zf::Acc acc204(st);
        for (zf::Arcs it201(st, t197); it201.next();) {
          rt.tick();
          const zf::Label h202 = it201.label;
          const zf::S t203 = it201.target;
          const zf::Path hp275 = zf::Path::one(h202);
          const zf::Path p276 = zf::Path::cat(hp274, hp275);
          zf::S s206;
          {
            zf::Acc acc210(st);
            for (zf::Arcs it207(st, t203); it207.next();) {
              rt.tick();
              const zf::Label h208 = it207.label;
              const zf::S t209 = it207.target;
              const zf::Path hp277 = zf::Path::one(h208);
              const zf::Path p278 = zf::Path::cat(p276, hp277);
              zf::S s212;
              {
                zf::Acc acc216(st);
                for (zf::Arcs it213(st, t209); it213.next();) {
                  rt.tick();
                  const zf::Label h214 = it213.label;
                  const zf::S t215 = it213.target;
                  const zf::Path hp279 = zf::Path::one(h214);
                  const zf::Path p280 = zf::Path::cat(p278, hp279);
                  zf::S s218;
                  {
                    zf::Acc acc222(st);
                    for (zf::Arcs it219(st, t215); it219.next();) {
                      rt.tick();
                      const zf::Label h220 = it219.label;
                      const zf::S t221 = it219.target;
                      const zf::Path hp281 = zf::Path::one(h220);
                      zf::S s224;
                      {
                        zf::Acc acc228(st);
                        for (zf::Arcs it225(st, t221); it225.next();) {
                          rt.tick();
                          const zf::Label h226 = it225.label;
                          const zf::S t227 = it225.target;
                          const zf::Path hp282 = zf::Path::one(h226);
                          const zf::Path p283 = zf::Path::cat(hp281, hp282);
                          zf::S s230;
                          {
                            zf::Acc acc234(st);
                            for (zf::Arcs it231(st, t227); it231.next();) {
                              rt.tick();
                              const zf::Label h232 = it231.label;
                              const zf::S t233 = it231.target;
                              const zf::Path hp284 = zf::Path::one(h232);
                              const zf::Path p285 = zf::Path::cat(p283, hp284);
                              zf::S s236;
                              {
                                zf::Acc acc240(st);
                                for (zf::Arcs it237(st, t233); it237.next();) {
                                  rt.tick();
                                  const zf::Label h238 = it237.label;
                                  const zf::S t239 = it237.target;
                                  zf::S s242;
                                  {
                                    zf::Acc acc246(st);
                                    for (zf::Arcs it243(st, t239); it243.next();) {
                                      rt.tick();
                                      const zf::Label h244 = it243.label;
                                      const zf::S t245 = it243.target;
                                      const zf::Path hp266 = zf::Path::one(h244);
                                      zf::S s248;
                                      {
                                        zf::Acc acc252(st);
                                        for (zf::Arcs it249(st, t245); it249.next();) {
                                          rt.tick();
                                          const zf::Label h250 = it249.label;
                                          const zf::S t251 = it249.target;
                                          const zf::Path hp267 = zf::Path::one(h250);
                                          const zf::Path p268 = zf::Path::cat(hp266, hp267);
                                          zf::S s254;
                                          {
                                            zf::Acc acc258(st);
                                            for (zf::Arcs it255(st, t251); it255.next();) {
                                              rt.tick();
                                              const zf::Label h256 = it255.label;
                                              const zf::S t257 = it255.target;
                                              const zf::Path hp269 = zf::Path::one(h256);
                                              const zf::Path p270 = zf::Path::cat(p268, hp269);
                                              zf::S s260;
                                              {
                                                zf::Acc acc264(st);
                                                for (zf::Arcs it261(st, t257); it261.next();) {
                                                rt.tick();
                                                const zf::Label h262 = it261.label;
                                                const zf::S t263 = it261.target;
                                                const zf::Path hp271 = zf::Path::one(h262);
                                                const zf::Path p272 = zf::Path::cat(p270, hp271);
                                                const zf::S r265 = zf::mat(st, zf::single(st, p272));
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
                                  const zf::S s273 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L33), zf::base(s242)), zf::base(t239)));
                                  const zf::Path hp286 = zf::Path::one(h238);
                                  const zf::Path p287 = zf::Path::cat(p285, hp286);
                                  const zf::Path p288 = zf::Path::cat(p280, p287);
                                  const zf::S r241 = zf::mat(st, zf::wrap(zf::base(s273), p288));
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
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      const zf::Path hp154 = zf::Path::one(h3);
      zf::S s7;
      {
        zf::Acc acc11(st);
        for (zf::Arcs it8(st, t4); it8.next();) {
          rt.tick();
          const zf::Label h9 = it8.label;
          const zf::S t10 = it8.target;
          const zf::Path hp155 = zf::Path::one(h9);
          const zf::Path p156 = zf::Path::cat(hp154, hp155);
          zf::S s13;
          {
            zf::Acc acc17(st);
            for (zf::Arcs it14(st, t10); it14.next();) {
              rt.tick();
              const zf::Label h15 = it14.label;
              const zf::S t16 = it14.target;
              const zf::Path hp157 = zf::Path::one(h15);
              const zf::Path p158 = zf::Path::cat(p156, hp157);
              zf::S s19;
              {
                zf::Acc acc23(st);
                for (zf::Arcs it20(st, t16); it20.next();) {
                  rt.tick();
                  const zf::Label h21 = it20.label;
                  const zf::S t22 = it20.target;
                  const zf::Path hp159 = zf::Path::one(h21);
                  const zf::Path p160 = zf::Path::cat(p158, hp159);
                  const zf::S s161 = zf::mat(st, zf::single(st, p160));
                  const zf::S s162 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L1)))))));
                  const zf::S s164 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L3)))))));
                  const zf::S s166 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L5)))))));
                  const zf::S s168 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L7)))))));
                  const zf::S s170 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L9)))))));
                  const zf::S s172 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L11)))))));
                  const zf::S s174 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L13)))))));
                  const zf::S s176 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L15)))))));
                  const zf::S s178 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L17)))))));
                  const zf::S s180 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L19)))))));
                  const zf::S s182 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L21)))))));
                  const zf::S s184 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L23)))))));
                  const zf::S s186 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L25)))))));
                  const zf::S s188 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L27)))))));
                  const zf::S s190 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L29)))))));
                  const zf::S s192 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s161), zf::base(L31)))))));
                  const zf::S s289 = st.unwrap(s194, p160);
                  zf::S s25;
                  {
                    zf::Acc acc29(st);
                    for (zf::Arcs it26(st, t22); it26.next();) {
                      rt.tick();
                      const zf::Label h27 = it26.label;
                      const zf::S t28 = it26.target;
                      const zf::Path hp122 = zf::Path::one(h27);
                      zf::S s31;
                      {
                        zf::Acc acc35(st);
                        for (zf::Arcs it32(st, t28); it32.next();) {
                          rt.tick();
                          const zf::Label h33 = it32.label;
                          const zf::S t34 = it32.target;
                          const zf::Path hp123 = zf::Path::one(h33);
                          const zf::Path p124 = zf::Path::cat(hp122, hp123);
                          zf::S s37;
                          {
                            zf::Acc acc41(st);
                            for (zf::Arcs it38(st, t34); it38.next();) {
                              rt.tick();
                              const zf::Label h39 = it38.label;
                              const zf::S t40 = it38.target;
                              const zf::Path hp125 = zf::Path::one(h39);
                              const zf::Path p126 = zf::Path::cat(p124, hp125);
                              zf::S s43;
                              {
                                zf::Acc acc47(st);
                                for (zf::Arcs it44(st, t40); it44.next();) {
                                  rt.tick();
                                  const zf::Label h45 = it44.label;
                                  const zf::S t46 = it44.target;
                                  const zf::Path hp127 = zf::Path::one(h45);
                                  const zf::Path p128 = zf::Path::cat(p126, hp127);
                                  zf::S s49;
                                  {
                                    zf::Acc acc53(st);
                                    for (zf::Arcs it50(st, t46); it50.next();) {
                                      rt.tick();
                                      const zf::Label h51 = it50.label;
                                      const zf::S t52 = it50.target;
                                      const zf::Path hp129 = zf::Path::one(h51);
                                      zf::S s55;
                                      {
                                        zf::Acc acc59(st);
                                        for (zf::Arcs it56(st, t52); it56.next();) {
                                          rt.tick();
                                          const zf::Label h57 = it56.label;
                                          const zf::S t58 = it56.target;
                                          const zf::Path hp130 = zf::Path::one(h57);
                                          const zf::Path p131 = zf::Path::cat(hp129, hp130);
                                          zf::S s61;
                                          {
                                            zf::Acc acc65(st);
                                            for (zf::Arcs it62(st, t58); it62.next();) {
                                              rt.tick();
                                              const zf::Label h63 = it62.label;
                                              const zf::S t64 = it62.target;
                                              const zf::Path hp132 = zf::Path::one(h63);
                                              const zf::Path p133 = zf::Path::cat(p131, hp132);
                                              zf::S s67;
                                              {
                                                zf::Acc acc71(st);
                                                for (zf::Arcs it68(st, t64); it68.next();) {
                                                rt.tick();
                                                const zf::Label h69 = it68.label;
                                                const zf::S t70 = it68.target;
                                                const zf::Path hp134 = zf::Path::one(h69);
                                                const zf::Path p135 = zf::Path::cat(p133, hp134);
                                                const zf::Path p136 = zf::Path::cat(p128, p135);
                                                zf::S s73;
                                                {
                                                zf::Acc acc77(st);
                                                for (zf::Arcs it74(st, t70); it74.next();) {
                                                rt.tick();
                                                const zf::Label h75 = it74.label;
                                                const zf::S t76 = it74.target;
                                                const zf::Path hp137 = zf::Path::one(h75);
                                                zf::S s79;
                                                {
                                                zf::Acc acc83(st);
                                                for (zf::Arcs it80(st, t76); it80.next();) {
                                                rt.tick();
                                                const zf::Label h81 = it80.label;
                                                const zf::S t82 = it80.target;
                                                const zf::Path hp138 = zf::Path::one(h81);
                                                const zf::Path p139 = zf::Path::cat(hp137, hp138);
                                                zf::S s85;
                                                {
                                                zf::Acc acc89(st);
                                                for (zf::Arcs it86(st, t82); it86.next();) {
                                                rt.tick();
                                                const zf::Label h87 = it86.label;
                                                const zf::S t88 = it86.target;
                                                const zf::Path hp140 = zf::Path::one(h87);
                                                const zf::Path p141 = zf::Path::cat(p139, hp140);
                                                zf::S s91;
                                                {
                                                zf::Acc acc95(st);
                                                for (zf::Arcs it92(st, t88); it92.next();) {
                                                rt.tick();
                                                const zf::Label h93 = it92.label;
                                                const zf::S t94 = it92.target;
                                                const zf::Path hp142 = zf::Path::one(h93);
                                                const zf::Path p143 = zf::Path::cat(p141, hp142);
                                                const zf::Path p144 = zf::Path::cat(p136, p143);
                                                zf::S s97;
                                                {
                                                zf::Acc acc101(st);
                                                for (zf::Arcs it98(st, t94); it98.next();) {
                                                rt.tick();
                                                const zf::Label h99 = it98.label;
                                                const zf::S t100 = it98.target;
                                                const zf::Path hp145 = zf::Path::one(h99);
                                                zf::S s103;
                                                {
                                                zf::Acc acc107(st);
                                                for (zf::Arcs it104(st, t100); it104.next();) {
                                                rt.tick();
                                                const zf::Label h105 = it104.label;
                                                const zf::S t106 = it104.target;
                                                const zf::Path hp146 = zf::Path::one(h105);
                                                const zf::Path p147 = zf::Path::cat(hp145, hp146);
                                                zf::S s109;
                                                {
                                                zf::Acc acc113(st);
                                                for (zf::Arcs it110(st, t106); it110.next();) {
                                                rt.tick();
                                                const zf::Label h111 = it110.label;
                                                const zf::S t112 = it110.target;
                                                const zf::Path hp148 = zf::Path::one(h111);
                                                const zf::Path p149 = zf::Path::cat(p147, hp148);
                                                zf::S s115;
                                                {
                                                zf::Acc acc119(st);
                                                for (zf::Arcs it116(st, t112); it116.next();) {
                                                rt.tick();
                                                const zf::Label h117 = it116.label;
                                                const zf::S t118 = it116.target;
                                                const zf::Path hp150 = zf::Path::one(h117);
                                                const zf::Path p151 = zf::Path::cat(p149, hp150);
                                                const zf::Path p152 = zf::Path::cat(p144, p151);
                                                const zf::S s8998 = f293(rt, t118, p152, s162, s164, s166, s168, s170, s172, s174, s176, s178, s180, s182, s184, s186, s188, s190, s192, s289, p160, s194);
                                                const zf::S r120 = s8998;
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
                                                s79 = acc83.done();
                                                }
                                                const zf::S r78 = s79;
                                                acc77.add(r78);
                                                }
                                                s73 = acc77.done();
                                                }
                                                const zf::S r72 = s73;
                                                acc71.add(r72);
                                                }
                                                s67 = acc71.done();
                                              }
                                              const zf::S r66 = s67;
                                              acc65.add(r66);
                                            }
                                            s61 = acc65.done();
                                          }
                                          const zf::S r60 = s61;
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
            s13 = acc17.done();
          }
          const zf::S r12 = s13;
          acc11.add(r12);
        }
        s7 = acc11.done();
      }
      const zf::S r6 = s7;
      acc5.add(r6);
    }
    s1 = acc5.done();
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"7d6d8a8ab40488c5fdc7", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
