// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target cstring (bytes dialect), compiled from the optimized graph in 04-cstring.graph; program key ae62921f4529af34b2ff
// constants and literals are in the code; inputs, bound by position from 04-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 04-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 04-cstring
// run:   ./04-cstring 04-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{50, 1};
static const zf::Path K2{1};
static const zf::Path K3{51, 1};
static const zf::Path K4{52, 1};
static const zf::Path K5{53, 1};
static const zf::Label L0d[] = {50, 1, 51, 1, 52, 1, 53, 1};
static const uint32_t L0e[] = {2, 4, 6, 8};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {50, 1, 51, 1, 51, 1, 52, 1, 52, 1, 53, 1, 53, 1, 54, 1};
static const uint32_t L1e[] = {4, 8, 12, 16};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {50, 1, 49, 1};
static const uint32_t L2e[] = {4};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {50, 1, 50, 1, 51, 1, 50, 1, 51, 1, 52, 1, 50, 1, 52, 1, 53, 1, 50, 1, 53, 1, 54, 1, 51, 1, 50, 1, 52, 1, 51, 1, 51, 1, 53, 1, 51, 1, 52, 1, 54, 1, 51, 1, 53, 1, 55, 1, 52, 1, 50, 1, 53, 1, 52, 1, 51, 1, 54, 1, 52, 1, 52, 1, 55, 1, 52, 1, 53, 1, 56, 1, 53, 1, 50, 1, 54, 1, 53, 1, 51, 1, 55, 1, 53, 1, 52, 1, 56, 1, 53, 1, 53, 1, 57, 1};
static const uint32_t L3e[] = {6, 12, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72, 78, 84, 90, 96};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {50, 1, 50, 1, 49, 1, 51, 1, 50, 1, 50, 1, 51, 1, 51, 1, 49, 1, 52, 1, 50, 1, 51, 1, 52, 1, 51, 1, 50, 1, 52, 1, 52, 1, 49, 1, 53, 1, 50, 1, 52, 1, 53, 1, 51, 1, 51, 1, 53, 1, 52, 1, 50, 1, 53, 1, 53, 1, 49, 1};
static const uint32_t L4e[] = {6, 12, 18, 24, 30, 36, 42, 48, 54, 60};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {50, 1, 50, 1, 50, 1, 51, 1, 50, 1, 52, 1, 50, 1, 53, 1, 51, 1, 50, 1, 51, 1, 51, 1, 51, 1, 52, 1, 51, 1, 53, 1, 52, 1, 50, 1, 52, 1, 51, 1, 52, 1, 52, 1, 52, 1, 53, 1, 53, 1, 50, 1, 53, 1, 51, 1, 53, 1, 52, 1, 53, 1, 53, 1};
static const uint32_t L5e[] = {4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 64};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {50, 1, 52, 1, 51, 1, 53, 1, 52, 1, 54, 1, 53, 1, 55, 1};
static const uint32_t L6e[] = {4, 8, 12, 16};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {50, 1, 50, 1, 51, 1, 49, 1};
static const uint32_t L7e[] = {4, 8};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {50, 1, 53, 1, 51, 1, 54, 1, 52, 1, 55, 1, 53, 1, 56, 1};
static const uint32_t L8e[] = {4, 8, 12, 16};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {50, 1, 51, 1, 51, 1, 50, 1, 52, 1, 49, 1};
static const uint32_t L9e[] = {4, 8, 12};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {50, 1, 54, 1, 51, 1, 55, 1, 52, 1, 56, 1, 53, 1, 57, 1};
static const uint32_t L10e[] = {4, 8, 12, 16};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {50, 1, 52, 1, 51, 1, 51, 1, 52, 1, 50, 1, 53, 1, 49, 1};
static const uint32_t L11e[] = {4, 8, 12, 16};
static zf::S L11 = zf::kEmpty;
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
  zf::S s5 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p6 = zf::Path::cat(a0, K2);
    const zf::S s7 = st.unwrap(L3, p6);
    const zf::S s8 = st.unwrap(L4, p6);
    const zf::S s9 = r4(rt, K0, K1, p6, L0, L1, L2, s7, s8);
    const zf::S s10 = zf::mat(st, zf::inter(zf::base(s9), zf::base(L5)));
    s5 = zf::mat(st, zf::wrap(zf::base(s10), p6));
  }
  zf::S s11;
  {
    zf::Acc acc15(st);
    for (zf::Arcs it12(st, b0); it12.next();) {
      if (it12.label == 1) continue;
      rt.tick();
      const zf::Label h13 = it12.label;
      const zf::S t14 = it12.target;
      const zf::Path hp17 = zf::Path::one(h13);
      const zf::Path p18 = zf::Path::cat(a0, hp17);
      const zf::S s19 = r0(rt, p18, t14);
      const zf::S r16 = s19;
      acc15.add(r16);
    }
    s11 = acc15.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s11)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s20;
  {
    zf::Acc acc24(st);
    for (zf::Arcs it21(st, b0); it21.next();) {
      if (!(it21.label == 1)) continue;
      rt.tick();
      const zf::Label h22 = it21.label;
      const zf::S t23 = it21.target;
      const zf::Path p26 = zf::Path::cat(a0, K2);
      const zf::S s27 = st.unwrap(t23, K3);
      const zf::S s28 = r5(rt, K0, p26, zf::mat(st, zf::sub(zf::base(L0), zf::base(s27))), t23, L0, L6, L7, L5);
      const zf::S r25 = s28;
      acc24.add(r25);
    }
    s20 = acc24.done();
  }
  zf::S s29;
  {
    zf::Acc acc33(st);
    for (zf::Arcs it30(st, b0); it30.next();) {
      if (it30.label == 1) continue;
      rt.tick();
      const zf::Label h31 = it30.label;
      const zf::S t32 = it30.target;
      const zf::Path hp35 = zf::Path::one(h31);
      const zf::Path p36 = zf::Path::cat(a0, hp35);
      const zf::S s37 = r1(rt, p36, t32);
      const zf::S r34 = s37;
      acc33.add(r34);
    }
    s29 = acc33.done();
  }
  return zf::mat(st, zf::uni(zf::base(s20), zf::base(s29)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s38;
  {
    zf::Acc acc42(st);
    for (zf::Arcs it39(st, b0); it39.next();) {
      if (!(it39.label == 1)) continue;
      rt.tick();
      const zf::Label h40 = it39.label;
      const zf::S t41 = it39.target;
      const zf::Path p44 = zf::Path::cat(a0, K2);
      const zf::S s45 = r6(rt, K0, p44, t41, L0, L8, L9, L5);
      const zf::S r43 = s45;
      acc42.add(r43);
    }
    s38 = acc42.done();
  }
  zf::S s46;
  {
    zf::Acc acc50(st);
    for (zf::Arcs it47(st, b0); it47.next();) {
      if (it47.label == 1) continue;
      rt.tick();
      const zf::Label h48 = it47.label;
      const zf::S t49 = it47.target;
      const zf::Path hp52 = zf::Path::one(h48);
      const zf::Path p53 = zf::Path::cat(a0, hp52);
      const zf::S s54 = r2(rt, p53, t49);
      const zf::S r51 = s54;
      acc50.add(r51);
    }
    s46 = acc50.done();
  }
  return zf::mat(st, zf::uni(zf::base(s38), zf::base(s46)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s55;
  {
    zf::Acc acc59(st);
    for (zf::Arcs it56(st, b0); it56.next();) {
      if (!(it56.label == 1)) continue;
      rt.tick();
      const zf::Label h57 = it56.label;
      const zf::S t58 = it56.target;
      const zf::Path p61 = zf::Path::cat(a0, K2);
      const zf::S s62 = r7(rt, K0, p61, t58, L0, L10, L11, L5);
      const zf::S r60 = s62;
      acc59.add(r60);
    }
    s55 = acc59.done();
  }
  zf::S s63;
  {
    zf::Acc acc67(st);
    for (zf::Arcs it64(st, b0); it64.next();) {
      if (it64.label == 1) continue;
      rt.tick();
      const zf::Label h65 = it64.label;
      const zf::S t66 = it64.target;
      const zf::Path hp69 = zf::Path::one(h65);
      const zf::Path p70 = zf::Path::cat(a0, hp69);
      const zf::S s71 = r3(rt, p70, t66);
      const zf::S r68 = s71;
      acc67.add(r68);
    }
    s63 = acc67.done();
  }
  return zf::mat(st, zf::uni(zf::base(s55), zf::base(s63)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s72 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p73 = zf::Path::cat(a0, K2);
    const zf::S s74 = zf::mat(st, zf::single(st, p73));
    const zf::S s75 = zf::mat(st, zf::single(st, a2));
    const zf::S s76 = st.unwrap(b1, p73);
    const zf::S s77 = st.unwrap(b2, p73);
    const zf::S s78 = st.unwrap(b3, p73);
    const zf::S s79 = st.unwrap(b4, p73);
    s72 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s74), a1)), zf::mat(st, zf::wrap(zf::base(s75), p73)), zf::mat(st, zf::cat(zf::uni(zf::base(s76), zf::base(s77)), zf::mat(st, zf::uni(zf::base(s78), zf::base(s79)))))}));
  }
  zf::S s80;
  {
    zf::Acc acc84(st);
    for (zf::Arcs it81(st, b0); it81.next();) {
      if (it81.label == 1) continue;
      rt.tick();
      const zf::Label h82 = it81.label;
      const zf::S t83 = it81.target;
      const zf::Path hp86 = zf::Path::one(h82);
      const zf::Path p87 = zf::Path::cat(a0, hp86);
      const zf::S s88 = r4(rt, p87, a1, a2, t83, b1, b2, b3, b4);
      const zf::S r85 = s88;
      acc84.add(r85);
    }
    s80 = acc84.done();
  }
  return zf::mat(st, zf::uni(zf::base(s72), zf::base(s80)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s89 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p90 = zf::Path::cat(a0, K2);
    const zf::S s91 = st.unwrap(L3, p90);
    const zf::S s92 = st.unwrap(L4, p90);
    const zf::S s93 = r4(rt, K0, K3, p90, b2, b3, b4, s91, s92);
    const zf::S s94 = zf::mat(st, zf::uni(zf::inter(zf::base(s93), zf::base(b5)), zf::base(b1)));
    const zf::Path p95 = zf::Path::cat(p90, a1);
    s89 = zf::mat(st, zf::wrap(zf::base(s94), p95));
  }
  zf::S s96;
  {
    zf::Acc acc100(st);
    for (zf::Arcs it97(st, b0); it97.next();) {
      if (it97.label == 1) continue;
      rt.tick();
      const zf::Label h98 = it97.label;
      const zf::S t99 = it97.target;
      const zf::Path hp102 = zf::Path::one(h98);
      const zf::Path p103 = zf::Path::cat(a0, hp102);
      const zf::S s104 = r5(rt, p103, a1, t99, b1, b2, b3, b4, b5);
      const zf::S r101 = s104;
      acc100.add(r101);
    }
    s96 = acc100.done();
  }
  return zf::mat(st, zf::uni(zf::base(s89), zf::base(s96)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s105;
  {
    zf::Acc acc109(st);
    for (zf::Arcs it106(st, b0); it106.next();) {
      if (!(it106.label == 1)) continue;
      rt.tick();
      const zf::Label h107 = it106.label;
      const zf::S t108 = it106.target;
      const zf::Path p111 = zf::Path::cat(a0, K2);
      const zf::S s112 = st.unwrap(t108, K4);
      const zf::S s113 = r8(rt, K0, a1, p111, zf::mat(st, zf::sub(zf::base(L0), zf::base(s112))), t108, b1, b2, b3, b4);
      const zf::S r110 = s113;
      acc109.add(r110);
    }
    s105 = acc109.done();
  }
  zf::S s114;
  {
    zf::Acc acc118(st);
    for (zf::Arcs it115(st, b0); it115.next();) {
      if (it115.label == 1) continue;
      rt.tick();
      const zf::Label h116 = it115.label;
      const zf::S t117 = it115.target;
      const zf::Path hp120 = zf::Path::one(h116);
      const zf::Path p121 = zf::Path::cat(a0, hp120);
      const zf::S s122 = r6(rt, p121, a1, t117, b1, b2, b3, b4);
      const zf::S r119 = s122;
      acc118.add(r119);
    }
    s114 = acc118.done();
  }
  return zf::mat(st, zf::uni(zf::base(s105), zf::base(s114)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s123;
  {
    zf::Acc acc127(st);
    for (zf::Arcs it124(st, b0); it124.next();) {
      if (!(it124.label == 1)) continue;
      rt.tick();
      const zf::Label h125 = it124.label;
      const zf::S t126 = it124.target;
      const zf::Path p129 = zf::Path::cat(a0, K2);
      const zf::S s130 = r9(rt, K0, a1, p129, t126, b1, b2, b3, b4);
      const zf::S r128 = s130;
      acc127.add(r128);
    }
    s123 = acc127.done();
  }
  zf::S s131;
  {
    zf::Acc acc135(st);
    for (zf::Arcs it132(st, b0); it132.next();) {
      if (it132.label == 1) continue;
      rt.tick();
      const zf::Label h133 = it132.label;
      const zf::S t134 = it132.target;
      const zf::Path hp137 = zf::Path::one(h133);
      const zf::Path p138 = zf::Path::cat(a0, hp137);
      const zf::S s139 = r7(rt, p138, a1, t134, b1, b2, b3, b4);
      const zf::S r136 = s139;
      acc135.add(r136);
    }
    s131 = acc135.done();
  }
  return zf::mat(st, zf::uni(zf::base(s123), zf::base(s131)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s140 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p141 = zf::Path::cat(a0, K2);
    const zf::S s142 = st.unwrap(L3, p141);
    const zf::S s143 = st.unwrap(L4, p141);
    const zf::S s144 = r4(rt, K0, K4, p141, b2, b3, b4, s142, s143);
    const zf::S s145 = zf::mat(st, zf::uni(zf::inter(zf::base(s144), zf::base(b5)), zf::base(b1)));
    const zf::Path p146 = zf::Path::cat(a1, a2);
    const zf::Path p147 = zf::Path::cat(p141, p146);
    s140 = zf::mat(st, zf::wrap(zf::base(s145), p147));
  }
  zf::S s148;
  {
    zf::Acc acc152(st);
    for (zf::Arcs it149(st, b0); it149.next();) {
      if (it149.label == 1) continue;
      rt.tick();
      const zf::Label h150 = it149.label;
      const zf::S t151 = it149.target;
      const zf::Path hp154 = zf::Path::one(h150);
      const zf::Path p155 = zf::Path::cat(a0, hp154);
      const zf::S s156 = r8(rt, p155, a1, a2, t151, b1, b2, b3, b4, b5);
      const zf::S r153 = s156;
      acc152.add(r153);
    }
    s148 = acc152.done();
  }
  return zf::mat(st, zf::uni(zf::base(s140), zf::base(s148)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s157;
  {
    zf::Acc acc161(st);
    for (zf::Arcs it158(st, b0); it158.next();) {
      if (!(it158.label == 1)) continue;
      rt.tick();
      const zf::Label h159 = it158.label;
      const zf::S t160 = it158.target;
      const zf::Path p163 = zf::Path::cat(a0, K2);
      const zf::S s164 = st.unwrap(t160, K5);
      const zf::S s165 = r10(rt, K0, a1, a2, p163, zf::mat(st, zf::sub(zf::base(L0), zf::base(s164))), t160, b1, b2, b3, b4);
      const zf::S r162 = s165;
      acc161.add(r162);
    }
    s157 = acc161.done();
  }
  zf::S s166;
  {
    zf::Acc acc170(st);
    for (zf::Arcs it167(st, b0); it167.next();) {
      if (it167.label == 1) continue;
      rt.tick();
      const zf::Label h168 = it167.label;
      const zf::S t169 = it167.target;
      const zf::Path hp172 = zf::Path::one(h168);
      const zf::Path p173 = zf::Path::cat(a0, hp172);
      const zf::S s174 = r9(rt, p173, a1, a2, t169, b1, b2, b3, b4);
      const zf::S r171 = s174;
      acc170.add(r171);
    }
    s166 = acc170.done();
  }
  return zf::mat(st, zf::uni(zf::base(s157), zf::base(s166)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s175 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p176 = zf::Path::cat(a0, K2);
    const zf::S s177 = st.unwrap(L3, p176);
    const zf::S s178 = st.unwrap(L4, p176);
    const zf::S s179 = r4(rt, K0, K5, p176, b2, b3, b4, s177, s178);
    const zf::S s180 = zf::mat(st, zf::uni(zf::inter(zf::base(s179), zf::base(b5)), zf::base(b1)));
    const zf::Path p181 = zf::Path::cat(a1, a2);
    const zf::Path p182 = zf::Path::cat(p181, a3);
    const zf::Path p183 = zf::Path::cat(p176, p182);
    s175 = zf::mat(st, zf::wrap(zf::base(s180), p183));
  }
  zf::S s184;
  {
    zf::Acc acc188(st);
    for (zf::Arcs it185(st, b0); it185.next();) {
      if (it185.label == 1) continue;
      rt.tick();
      const zf::Label h186 = it185.label;
      const zf::S t187 = it185.target;
      const zf::Path hp190 = zf::Path::one(h186);
      const zf::Path p191 = zf::Path::cat(a0, hp190);
      const zf::S s192 = r10(rt, p191, a1, a2, a3, t187, b1, b2, b3, b4, b5);
      const zf::S r189 = s192;
      acc188.add(r189);
    }
    s184 = acc188.done();
  }
  return zf::mat(st, zf::uni(zf::base(s175), zf::base(s184)));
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
  {"ae62921f4529af34b2ff", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
