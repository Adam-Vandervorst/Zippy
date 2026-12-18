// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 98f0a03e37483e304c86
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1};
static const zf::Path K2{2};
static const zf::Path K3{1, 1, 1, 2, 2};
static const zf::Path K4{1, 1, 2, 2};
static const zf::Path K5{1, 2, 1, 2, 2};
static const zf::Path K6{1, 2, 2};
static const zf::Label L0d[] = {1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2};
static const uint32_t L0e[] = {5, 9, 14, 17};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 1, 2, 2};
static const uint32_t L1e[] = {9, 18, 26, 35};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2};
static const uint32_t L2e[] = {11};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2};
static const uint32_t L3e[] = {14, 28, 41, 55, 69, 80, 95, 107, 120, 135, 150, 162, 176, 188, 200, 208};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 2, 2};
static const uint32_t L4e[] = {16, 30, 44, 58, 72, 88, 101, 112, 125, 137};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2};
static const uint32_t L5e[] = {10, 19, 29, 37, 46, 54, 63, 70, 80, 89, 99, 107, 115, 122, 130, 136};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2};
static const uint32_t L6e[] = {10, 17, 28, 36};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2};
static const uint32_t L7e[] = {10, 20};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2};
static const uint32_t L8e[] = {8, 18, 28, 35};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 1, 2, 2};
static const uint32_t L9e[] = {9, 18, 29};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {1, 1, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2};
static const uint32_t L10e[] = {11, 20, 29, 34};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 2, 2};
static const uint32_t L11e[] = {10, 18, 28, 37};
static zf::S L11 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s5;
  {
    zf::Acc acc9(st);
    for (zf::Arcs it6(st, b0); it6.next();) {
      if (!(it6.label == 1)) continue;
      rt.tick();
      const zf::Label h7 = it6.label;
      const zf::S t8 = it6.target;
      const zf::Path p11 = zf::Path::cat(a0, K1);
      const zf::S s12 = r0(rt, p11, t8);
      const zf::S r10 = s12;
      acc9.add(r10);
    }
    s5 = acc9.done();
  }
  zf::S s13;
  {
    zf::Acc acc17(st);
    for (zf::Arcs it14(st, b0); it14.next();) {
      if (!(it14.label == 2)) continue;
      rt.tick();
      const zf::Label h15 = it14.label;
      const zf::S t16 = it14.target;
      const zf::Path p19 = zf::Path::cat(a0, K2);
      const zf::S s20 = r4(rt, p19, t16);
      const zf::S r18 = s20;
      acc17.add(r18);
    }
    s13 = acc17.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s13)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s21;
  {
    zf::Acc acc25(st);
    for (zf::Arcs it22(st, b0); it22.next();) {
      if (!(it22.label == 1)) continue;
      rt.tick();
      const zf::Label h23 = it22.label;
      const zf::S t24 = it22.target;
      const zf::Path p27 = zf::Path::cat(a0, K1);
      const zf::S s28 = r1(rt, p27, t24);
      const zf::S r26 = s28;
      acc25.add(r26);
    }
    s21 = acc25.done();
  }
  zf::S s29;
  {
    zf::Acc acc33(st);
    for (zf::Arcs it30(st, b0); it30.next();) {
      if (!(it30.label == 2)) continue;
      rt.tick();
      const zf::Label h31 = it30.label;
      const zf::S t32 = it30.target;
      const zf::Path p35 = zf::Path::cat(a0, K2);
      const zf::S s36 = r5(rt, p35, t32);
      const zf::S r34 = s36;
      acc33.add(r34);
    }
    s29 = acc33.done();
  }
  return zf::mat(st, zf::uni(zf::base(s21), zf::base(s29)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s37;
  {
    zf::Acc acc41(st);
    for (zf::Arcs it38(st, b0); it38.next();) {
      if (!(it38.label == 1)) continue;
      rt.tick();
      const zf::Label h39 = it38.label;
      const zf::S t40 = it38.target;
      const zf::Path p43 = zf::Path::cat(a0, K1);
      const zf::S s44 = r2(rt, p43, t40);
      const zf::S r42 = s44;
      acc41.add(r42);
    }
    s37 = acc41.done();
  }
  zf::S s45;
  {
    zf::Acc acc49(st);
    for (zf::Arcs it46(st, b0); it46.next();) {
      if (!(it46.label == 2)) continue;
      rt.tick();
      const zf::Label h47 = it46.label;
      const zf::S t48 = it46.target;
      const zf::Path p51 = zf::Path::cat(a0, K2);
      const zf::S s52 = r6(rt, p51, t48);
      const zf::S r50 = s52;
      acc49.add(r50);
    }
    s45 = acc49.done();
  }
  return zf::mat(st, zf::uni(zf::base(s37), zf::base(s45)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s53;
  {
    zf::Acc acc57(st);
    for (zf::Arcs it54(st, b0); it54.next();) {
      if (!(it54.label == 1)) continue;
      rt.tick();
      const zf::Label h55 = it54.label;
      const zf::S t56 = it54.target;
      const zf::Path p59 = zf::Path::cat(a0, K1);
      const zf::S s60 = r3(rt, p59, t56);
      const zf::S r58 = s60;
      acc57.add(r58);
    }
    s53 = acc57.done();
  }
  zf::S s61;
  {
    zf::Acc acc65(st);
    for (zf::Arcs it62(st, b0); it62.next();) {
      if (!(it62.label == 2)) continue;
      rt.tick();
      const zf::Label h63 = it62.label;
      const zf::S t64 = it62.target;
      const zf::Path p67 = zf::Path::cat(a0, K2);
      const zf::S s68 = r7(rt, p67, t64);
      const zf::S r66 = s68;
      acc65.add(r66);
    }
    s61 = acc65.done();
  }
  return zf::mat(st, zf::uni(zf::base(s53), zf::base(s61)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s69;
  {
    zf::Acc acc73(st);
    for (zf::Arcs it70(st, b0); it70.next();) {
      if (!(it70.label == 1)) continue;
      rt.tick();
      const zf::Label h71 = it70.label;
      const zf::S t72 = it70.target;
      const zf::Path p75 = zf::Path::cat(a0, K1);
      const zf::S s76 = r0(rt, p75, t72);
      const zf::S r74 = s76;
      acc73.add(r74);
    }
    s69 = acc73.done();
  }
  zf::S s77 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p78 = zf::Path::cat(a0, K2);
    const zf::S s79 = st.unwrap(L3, p78);
    const zf::S s80 = st.unwrap(L4, p78);
    const zf::S s81 = r8(rt, K0, K3, p78, L0, L1, L2, s79, s80);
    const zf::S s82 = zf::mat(st, zf::inter(zf::base(s81), zf::base(L5)));
    s77 = zf::mat(st, zf::wrap(zf::base(s82), p78));
  }
  return zf::mat(st, zf::uni(zf::base(s69), zf::base(s77)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s83;
  {
    zf::Acc acc87(st);
    for (zf::Arcs it84(st, b0); it84.next();) {
      if (!(it84.label == 1)) continue;
      rt.tick();
      const zf::Label h85 = it84.label;
      const zf::S t86 = it84.target;
      const zf::Path p89 = zf::Path::cat(a0, K1);
      const zf::S s90 = r1(rt, p89, t86);
      const zf::S r88 = s90;
      acc87.add(r88);
    }
    s83 = acc87.done();
  }
  zf::S s91;
  {
    zf::Acc acc95(st);
    for (zf::Arcs it92(st, b0); it92.next();) {
      if (!(it92.label == 2)) continue;
      rt.tick();
      const zf::Label h93 = it92.label;
      const zf::S t94 = it92.target;
      const zf::Path p97 = zf::Path::cat(a0, K2);
      const zf::S s98 = st.unwrap(t94, K4);
      const zf::S s99 = r9(rt, K0, p97, zf::mat(st, zf::sub(zf::base(L0), zf::base(s98))), t94, L0, L6, L7, L5);
      const zf::S r96 = s99;
      acc95.add(r96);
    }
    s91 = acc95.done();
  }
  return zf::mat(st, zf::uni(zf::base(s83), zf::base(s91)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s100;
  {
    zf::Acc acc104(st);
    for (zf::Arcs it101(st, b0); it101.next();) {
      if (!(it101.label == 1)) continue;
      rt.tick();
      const zf::Label h102 = it101.label;
      const zf::S t103 = it101.target;
      const zf::Path p106 = zf::Path::cat(a0, K1);
      const zf::S s107 = r2(rt, p106, t103);
      const zf::S r105 = s107;
      acc104.add(r105);
    }
    s100 = acc104.done();
  }
  zf::S s108;
  {
    zf::Acc acc112(st);
    for (zf::Arcs it109(st, b0); it109.next();) {
      if (!(it109.label == 2)) continue;
      rt.tick();
      const zf::Label h110 = it109.label;
      const zf::S t111 = it109.target;
      const zf::Path p114 = zf::Path::cat(a0, K2);
      const zf::S s115 = r10(rt, K0, p114, t111, L0, L8, L9, L5);
      const zf::S r113 = s115;
      acc112.add(r113);
    }
    s108 = acc112.done();
  }
  return zf::mat(st, zf::uni(zf::base(s100), zf::base(s108)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s116;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, b0); it117.next();) {
      if (!(it117.label == 1)) continue;
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      const zf::Path p122 = zf::Path::cat(a0, K1);
      const zf::S s123 = r3(rt, p122, t119);
      const zf::S r121 = s123;
      acc120.add(r121);
    }
    s116 = acc120.done();
  }
  zf::S s124;
  {
    zf::Acc acc128(st);
    for (zf::Arcs it125(st, b0); it125.next();) {
      if (!(it125.label == 2)) continue;
      rt.tick();
      const zf::Label h126 = it125.label;
      const zf::S t127 = it125.target;
      const zf::Path p130 = zf::Path::cat(a0, K2);
      const zf::S s131 = r11(rt, K0, p130, t127, L0, L10, L11, L5);
      const zf::S r129 = s131;
      acc128.add(r129);
    }
    s124 = acc128.done();
  }
  return zf::mat(st, zf::uni(zf::base(s116), zf::base(s124)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s132;
  {
    zf::Acc acc136(st);
    for (zf::Arcs it133(st, b0); it133.next();) {
      if (!(it133.label == 1)) continue;
      rt.tick();
      const zf::Label h134 = it133.label;
      const zf::S t135 = it133.target;
      const zf::Path p138 = zf::Path::cat(a0, K1);
      const zf::S s139 = r8(rt, p138, a1, a2, t135, b1, b2, b3, b4);
      const zf::S r137 = s139;
      acc136.add(r137);
    }
    s132 = acc136.done();
  }
  zf::S s140;
  {
    zf::Acc acc144(st);
    for (zf::Arcs it141(st, b0); it141.next();) {
      if (!(it141.label == 2)) continue;
      rt.tick();
      const zf::Label h142 = it141.label;
      const zf::S t143 = it141.target;
      const zf::Path p146 = zf::Path::cat(a0, K2);
      const zf::S s147 = r12(rt, p146, a1, a2, t143, b1, b2, b3, b4);
      const zf::S r145 = s147;
      acc144.add(r145);
    }
    s140 = acc144.done();
  }
  return zf::mat(st, zf::uni(zf::base(s132), zf::base(s140)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s148;
  {
    zf::Acc acc152(st);
    for (zf::Arcs it149(st, b0); it149.next();) {
      if (!(it149.label == 1)) continue;
      rt.tick();
      const zf::Label h150 = it149.label;
      const zf::S t151 = it149.target;
      const zf::Path p154 = zf::Path::cat(a0, K1);
      const zf::S s155 = r9(rt, p154, a1, t151, b1, b2, b3, b4, b5);
      const zf::S r153 = s155;
      acc152.add(r153);
    }
    s148 = acc152.done();
  }
  zf::S s156;
  {
    zf::Acc acc160(st);
    for (zf::Arcs it157(st, b0); it157.next();) {
      if (!(it157.label == 2)) continue;
      rt.tick();
      const zf::Label h158 = it157.label;
      const zf::S t159 = it157.target;
      const zf::Path p162 = zf::Path::cat(a0, K2);
      const zf::S s163 = r13(rt, p162, a1, t159, b1, b2, b3, b4, b5);
      const zf::S r161 = s163;
      acc160.add(r161);
    }
    s156 = acc160.done();
  }
  return zf::mat(st, zf::uni(zf::base(s148), zf::base(s156)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s164;
  {
    zf::Acc acc168(st);
    for (zf::Arcs it165(st, b0); it165.next();) {
      if (!(it165.label == 1)) continue;
      rt.tick();
      const zf::Label h166 = it165.label;
      const zf::S t167 = it165.target;
      const zf::Path p170 = zf::Path::cat(a0, K1);
      const zf::S s171 = r10(rt, p170, a1, t167, b1, b2, b3, b4);
      const zf::S r169 = s171;
      acc168.add(r169);
    }
    s164 = acc168.done();
  }
  zf::S s172;
  {
    zf::Acc acc176(st);
    for (zf::Arcs it173(st, b0); it173.next();) {
      if (!(it173.label == 2)) continue;
      rt.tick();
      const zf::Label h174 = it173.label;
      const zf::S t175 = it173.target;
      const zf::Path p178 = zf::Path::cat(a0, K2);
      const zf::S s179 = r14(rt, p178, a1, t175, b1, b2, b3, b4);
      const zf::S r177 = s179;
      acc176.add(r177);
    }
    s172 = acc176.done();
  }
  return zf::mat(st, zf::uni(zf::base(s164), zf::base(s172)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s180;
  {
    zf::Acc acc184(st);
    for (zf::Arcs it181(st, b0); it181.next();) {
      if (!(it181.label == 1)) continue;
      rt.tick();
      const zf::Label h182 = it181.label;
      const zf::S t183 = it181.target;
      const zf::Path p186 = zf::Path::cat(a0, K1);
      const zf::S s187 = r11(rt, p186, a1, t183, b1, b2, b3, b4);
      const zf::S r185 = s187;
      acc184.add(r185);
    }
    s180 = acc184.done();
  }
  zf::S s188;
  {
    zf::Acc acc192(st);
    for (zf::Arcs it189(st, b0); it189.next();) {
      if (!(it189.label == 2)) continue;
      rt.tick();
      const zf::Label h190 = it189.label;
      const zf::S t191 = it189.target;
      const zf::Path p194 = zf::Path::cat(a0, K2);
      const zf::S s195 = r15(rt, p194, a1, t191, b1, b2, b3, b4);
      const zf::S r193 = s195;
      acc192.add(r193);
    }
    s188 = acc192.done();
  }
  return zf::mat(st, zf::uni(zf::base(s180), zf::base(s188)));
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s196;
  {
    zf::Acc acc200(st);
    for (zf::Arcs it197(st, b0); it197.next();) {
      if (!(it197.label == 1)) continue;
      rt.tick();
      const zf::Label h198 = it197.label;
      const zf::S t199 = it197.target;
      const zf::Path p202 = zf::Path::cat(a0, K1);
      const zf::S s203 = r8(rt, p202, a1, a2, t199, b1, b2, b3, b4);
      const zf::S r201 = s203;
      acc200.add(r201);
    }
    s196 = acc200.done();
  }
  zf::S s204 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p205 = zf::Path::cat(a0, K2);
    const zf::S s206 = zf::mat(st, zf::single(st, p205));
    const zf::S s207 = zf::mat(st, zf::single(st, a2));
    const zf::S s208 = st.unwrap(b1, p205);
    const zf::S s209 = st.unwrap(b2, p205);
    const zf::S s210 = st.unwrap(b3, p205);
    const zf::S s211 = st.unwrap(b4, p205);
    s204 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s206), a1)), zf::mat(st, zf::wrap(zf::base(s207), p205)), zf::mat(st, zf::cat(zf::uni(zf::base(s208), zf::base(s209)), zf::mat(st, zf::uni(zf::base(s210), zf::base(s211)))))}));
  }
  return zf::mat(st, zf::uni(zf::base(s196), zf::base(s204)));
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s212;
  {
    zf::Acc acc216(st);
    for (zf::Arcs it213(st, b0); it213.next();) {
      if (!(it213.label == 1)) continue;
      rt.tick();
      const zf::Label h214 = it213.label;
      const zf::S t215 = it213.target;
      const zf::Path p218 = zf::Path::cat(a0, K1);
      const zf::S s219 = r9(rt, p218, a1, t215, b1, b2, b3, b4, b5);
      const zf::S r217 = s219;
      acc216.add(r217);
    }
    s212 = acc216.done();
  }
  zf::S s220 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p221 = zf::Path::cat(a0, K2);
    const zf::S s222 = st.unwrap(L3, p221);
    const zf::S s223 = st.unwrap(L4, p221);
    const zf::S s224 = r8(rt, K0, K4, p221, b2, b3, b4, s222, s223);
    const zf::S s225 = zf::mat(st, zf::uni(zf::inter(zf::base(s224), zf::base(b5)), zf::base(b1)));
    const zf::Path p226 = zf::Path::cat(p221, a1);
    s220 = zf::mat(st, zf::wrap(zf::base(s225), p226));
  }
  return zf::mat(st, zf::uni(zf::base(s212), zf::base(s220)));
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s227;
  {
    zf::Acc acc231(st);
    for (zf::Arcs it228(st, b0); it228.next();) {
      if (!(it228.label == 1)) continue;
      rt.tick();
      const zf::Label h229 = it228.label;
      const zf::S t230 = it228.target;
      const zf::Path p233 = zf::Path::cat(a0, K1);
      const zf::S s234 = r10(rt, p233, a1, t230, b1, b2, b3, b4);
      const zf::S r232 = s234;
      acc231.add(r232);
    }
    s227 = acc231.done();
  }
  zf::S s235;
  {
    zf::Acc acc239(st);
    for (zf::Arcs it236(st, b0); it236.next();) {
      if (!(it236.label == 2)) continue;
      rt.tick();
      const zf::Label h237 = it236.label;
      const zf::S t238 = it236.target;
      const zf::Path p241 = zf::Path::cat(a0, K2);
      const zf::S s242 = st.unwrap(t238, K5);
      const zf::S s243 = r16(rt, K0, a1, p241, zf::mat(st, zf::sub(zf::base(L0), zf::base(s242))), t238, b1, b2, b3, b4);
      const zf::S r240 = s243;
      acc239.add(r240);
    }
    s235 = acc239.done();
  }
  return zf::mat(st, zf::uni(zf::base(s227), zf::base(s235)));
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s244;
  {
    zf::Acc acc248(st);
    for (zf::Arcs it245(st, b0); it245.next();) {
      if (!(it245.label == 1)) continue;
      rt.tick();
      const zf::Label h246 = it245.label;
      const zf::S t247 = it245.target;
      const zf::Path p250 = zf::Path::cat(a0, K1);
      const zf::S s251 = r11(rt, p250, a1, t247, b1, b2, b3, b4);
      const zf::S r249 = s251;
      acc248.add(r249);
    }
    s244 = acc248.done();
  }
  zf::S s252;
  {
    zf::Acc acc256(st);
    for (zf::Arcs it253(st, b0); it253.next();) {
      if (!(it253.label == 2)) continue;
      rt.tick();
      const zf::Label h254 = it253.label;
      const zf::S t255 = it253.target;
      const zf::Path p258 = zf::Path::cat(a0, K2);
      const zf::S s259 = r17(rt, K0, a1, p258, t255, b1, b2, b3, b4);
      const zf::S r257 = s259;
      acc256.add(r257);
    }
    s252 = acc256.done();
  }
  return zf::mat(st, zf::uni(zf::base(s244), zf::base(s252)));
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s260;
  {
    zf::Acc acc264(st);
    for (zf::Arcs it261(st, b0); it261.next();) {
      if (!(it261.label == 1)) continue;
      rt.tick();
      const zf::Label h262 = it261.label;
      const zf::S t263 = it261.target;
      const zf::Path p266 = zf::Path::cat(a0, K1);
      const zf::S s267 = r16(rt, p266, a1, a2, t263, b1, b2, b3, b4, b5);
      const zf::S r265 = s267;
      acc264.add(r265);
    }
    s260 = acc264.done();
  }
  zf::S s268;
  {
    zf::Acc acc272(st);
    for (zf::Arcs it269(st, b0); it269.next();) {
      if (!(it269.label == 2)) continue;
      rt.tick();
      const zf::Label h270 = it269.label;
      const zf::S t271 = it269.target;
      const zf::Path p274 = zf::Path::cat(a0, K2);
      const zf::S s275 = r18(rt, p274, a1, a2, t271, b1, b2, b3, b4, b5);
      const zf::S r273 = s275;
      acc272.add(r273);
    }
    s268 = acc272.done();
  }
  return zf::mat(st, zf::uni(zf::base(s260), zf::base(s268)));
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s276;
  {
    zf::Acc acc280(st);
    for (zf::Arcs it277(st, b0); it277.next();) {
      if (!(it277.label == 1)) continue;
      rt.tick();
      const zf::Label h278 = it277.label;
      const zf::S t279 = it277.target;
      const zf::Path p282 = zf::Path::cat(a0, K1);
      const zf::S s283 = r17(rt, p282, a1, a2, t279, b1, b2, b3, b4);
      const zf::S r281 = s283;
      acc280.add(r281);
    }
    s276 = acc280.done();
  }
  zf::S s284;
  {
    zf::Acc acc288(st);
    for (zf::Arcs it285(st, b0); it285.next();) {
      if (!(it285.label == 2)) continue;
      rt.tick();
      const zf::Label h286 = it285.label;
      const zf::S t287 = it285.target;
      const zf::Path p290 = zf::Path::cat(a0, K2);
      const zf::S s291 = r19(rt, p290, a1, a2, t287, b1, b2, b3, b4);
      const zf::S r289 = s291;
      acc288.add(r289);
    }
    s284 = acc288.done();
  }
  return zf::mat(st, zf::uni(zf::base(s276), zf::base(s284)));
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s292;
  {
    zf::Acc acc296(st);
    for (zf::Arcs it293(st, b0); it293.next();) {
      if (!(it293.label == 1)) continue;
      rt.tick();
      const zf::Label h294 = it293.label;
      const zf::S t295 = it293.target;
      const zf::Path p298 = zf::Path::cat(a0, K1);
      const zf::S s299 = r16(rt, p298, a1, a2, t295, b1, b2, b3, b4, b5);
      const zf::S r297 = s299;
      acc296.add(r297);
    }
    s292 = acc296.done();
  }
  zf::S s300 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p301 = zf::Path::cat(a0, K2);
    const zf::S s302 = st.unwrap(L3, p301);
    const zf::S s303 = st.unwrap(L4, p301);
    const zf::S s304 = r8(rt, K0, K5, p301, b2, b3, b4, s302, s303);
    const zf::S s305 = zf::mat(st, zf::uni(zf::inter(zf::base(s304), zf::base(b5)), zf::base(b1)));
    const zf::Path p306 = zf::Path::cat(a1, a2);
    const zf::Path p307 = zf::Path::cat(p301, p306);
    s300 = zf::mat(st, zf::wrap(zf::base(s305), p307));
  }
  return zf::mat(st, zf::uni(zf::base(s292), zf::base(s300)));
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s308;
  {
    zf::Acc acc312(st);
    for (zf::Arcs it309(st, b0); it309.next();) {
      if (!(it309.label == 1)) continue;
      rt.tick();
      const zf::Label h310 = it309.label;
      const zf::S t311 = it309.target;
      const zf::Path p314 = zf::Path::cat(a0, K1);
      const zf::S s315 = r17(rt, p314, a1, a2, t311, b1, b2, b3, b4);
      const zf::S r313 = s315;
      acc312.add(r313);
    }
    s308 = acc312.done();
  }
  zf::S s316;
  {
    zf::Acc acc320(st);
    for (zf::Arcs it317(st, b0); it317.next();) {
      if (!(it317.label == 2)) continue;
      rt.tick();
      const zf::Label h318 = it317.label;
      const zf::S t319 = it317.target;
      const zf::Path p322 = zf::Path::cat(a0, K2);
      const zf::S s323 = st.unwrap(t319, K6);
      const zf::S s324 = r20(rt, K0, a1, a2, p322, zf::mat(st, zf::sub(zf::base(L0), zf::base(s323))), t319, b1, b2, b3, b4);
      const zf::S r321 = s324;
      acc320.add(r321);
    }
    s316 = acc320.done();
  }
  return zf::mat(st, zf::uni(zf::base(s308), zf::base(s316)));
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s325;
  {
    zf::Acc acc329(st);
    for (zf::Arcs it326(st, b0); it326.next();) {
      if (!(it326.label == 1)) continue;
      rt.tick();
      const zf::Label h327 = it326.label;
      const zf::S t328 = it326.target;
      const zf::Path p331 = zf::Path::cat(a0, K1);
      const zf::S s332 = r20(rt, p331, a1, a2, a3, t328, b1, b2, b3, b4, b5);
      const zf::S r330 = s332;
      acc329.add(r330);
    }
    s325 = acc329.done();
  }
  zf::S s333;
  {
    zf::Acc acc337(st);
    for (zf::Arcs it334(st, b0); it334.next();) {
      if (!(it334.label == 2)) continue;
      rt.tick();
      const zf::Label h335 = it334.label;
      const zf::S t336 = it334.target;
      const zf::Path p339 = zf::Path::cat(a0, K2);
      const zf::S s340 = r21(rt, p339, a1, a2, a3, t336, b1, b2, b3, b4, b5);
      const zf::S r338 = s340;
      acc337.add(r338);
    }
    s333 = acc337.done();
  }
  return zf::mat(st, zf::uni(zf::base(s325), zf::base(s333)));
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s341;
  {
    zf::Acc acc345(st);
    for (zf::Arcs it342(st, b0); it342.next();) {
      if (!(it342.label == 1)) continue;
      rt.tick();
      const zf::Label h343 = it342.label;
      const zf::S t344 = it342.target;
      const zf::Path p347 = zf::Path::cat(a0, K1);
      const zf::S s348 = r20(rt, p347, a1, a2, a3, t344, b1, b2, b3, b4, b5);
      const zf::S r346 = s348;
      acc345.add(r346);
    }
    s341 = acc345.done();
  }
  zf::S s349 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p350 = zf::Path::cat(a0, K2);
    const zf::S s351 = st.unwrap(L3, p350);
    const zf::S s352 = st.unwrap(L4, p350);
    const zf::S s353 = r8(rt, K0, K6, p350, b2, b3, b4, s351, s352);
    const zf::S s354 = zf::mat(st, zf::uni(zf::inter(zf::base(s353), zf::base(b5)), zf::base(b1)));
    const zf::Path p355 = zf::Path::cat(a1, a2);
    const zf::Path p356 = zf::Path::cat(p355, a3);
    const zf::Path p357 = zf::Path::cat(p350, p356);
    s349 = zf::mat(st, zf::wrap(zf::base(s354), p357));
  }
  return zf::mat(st, zf::uni(zf::base(s341), zf::base(s349)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 4);
  L1 = rt.st.lit(L1d, L1e, 4);
  L2 = rt.st.lit(L2d, L2e, 1);
  L3 = rt.st.lit(L3d, L3e, 16);
  L4 = rt.st.lit(L4d, L4e, 10);
  L5 = rt.st.lit(L5d, L5e, 16);
  L6 = rt.st.lit(L6d, L6e, 4);
  L7 = rt.st.lit(L7d, L7e, 2);
  L8 = rt.st.lit(L8d, L8e, 4);
  L9 = rt.st.lit(L9d, L9e, 3);
  L10 = rt.st.lit(L10d, L10e, 4);
  L11 = rt.st.lit(L11d, L11e, 4);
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
  {"98f0a03e37483e304c86", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
