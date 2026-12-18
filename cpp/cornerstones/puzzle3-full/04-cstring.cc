// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target cstring (bytes dialect), compiled from the optimized graph in 04-cstring.graph; program key 5a11812ba70cb0281790
// constants and literals are in the code; inputs, bound by position from 04-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 04-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 04-cstring
// run:   ./04-cstring 04-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1};
static const zf::Path K2{100, 50, 1};
static const zf::Path K3{100, 49, 1};
static const zf::Path K4{100, 51, 1};
static const zf::Path K5{100, 52, 1};
static const zf::Label L0d[] = {100, 49, 1, 50, 1, 51, 1, 52, 1};
static const uint32_t L0e[] = {9};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {100, 49, 1};
static const uint32_t L1e[] = {3};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {100, 50, 1};
static const uint32_t L2e[] = {3};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {100, 51, 1};
static const uint32_t L3e[] = {3};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {100, 52, 1};
static const uint32_t L4e[] = {3};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {100, 49, 1, 100, 50, 1, 100, 49, 1, 100, 50, 1, 100, 49, 1, 100, 50, 1, 100, 50, 1, 100, 49, 1, 100, 49, 1, 100, 51, 1, 100, 49, 1, 100, 51, 1, 100, 49, 1, 100, 51, 1, 100, 51, 1, 100, 49, 1, 100, 50, 1, 100, 49, 1, 100, 49, 1, 100, 50, 1, 100, 50, 1, 100, 49, 1, 100, 50, 1, 100, 49, 1, 100, 50, 1, 100, 52, 1, 100, 50, 1, 100, 52, 1, 100, 50, 1, 100, 52, 1, 100, 52, 1, 100, 50, 1, 100, 51, 1, 100, 49, 1, 100, 49, 1, 100, 51, 1, 100, 51, 1, 100, 49, 1, 100, 51, 1, 100, 49, 1, 100, 51, 1, 100, 52, 1, 100, 51, 1, 100, 52, 1, 100, 51, 1, 100, 52, 1, 100, 52, 1, 100, 51, 1, 100, 52, 1, 100, 50, 1, 100, 50, 1, 100, 52, 1, 100, 52, 1, 100, 50, 1, 100, 52, 1, 100, 50, 1, 100, 52, 1, 100, 51, 1, 100, 51, 1, 100, 52, 1, 100, 52, 1, 100, 51, 1, 100, 52, 1, 100, 51, 1};
static const uint32_t L5e[] = {12, 24, 36, 48, 60, 72, 84, 96, 108, 120, 132, 144, 156, 168, 180, 192};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {100, 49, 1, 100, 49, 1, 100, 50, 1, 100, 50, 1, 100, 51, 1, 100, 51, 1, 100, 52, 1, 100, 52, 1};
static const uint32_t L6e[] = {6, 12, 18, 24};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {100, 49, 1, 96, 1};
static const uint32_t L7e[] = {5};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {100, 50, 1, 96, 1};
static const uint32_t L8e[] = {5};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {100, 51, 1, 96, 1};
static const uint32_t L9e[] = {5};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {100, 52, 1, 96, 1};
static const uint32_t L10e[] = {5};
static zf::S L10 = zf::kEmpty;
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
  zf::S s6;
  {
    zf::Acc acc10(st);
    for (zf::Arcs it7(st, b0); it7.next();) {
      if (!(it7.label == 1)) continue;
      rt.tick();
      const zf::Label h8 = it7.label;
      const zf::S t9 = it7.target;
      const zf::Path p12 = zf::Path::cat(a0, K1);
      const zf::S s13 = zf::mat(st, zf::single(st, p12));
      const zf::S s14 = r1(rt, zf::mat(st, zf::inter(zf::base(s13), zf::base(L1))));
      const zf::S s15 = r1(rt, zf::mat(st, zf::inter(zf::base(s13), zf::base(L2))));
      const zf::S s16 = r1(rt, zf::mat(st, zf::inter(zf::base(s13), zf::base(L3))));
      const zf::S s17 = r1(rt, zf::mat(st, zf::inter(zf::base(s13), zf::base(L4))));
      const zf::S s18 = r2(rt, K0, L5);
      const zf::S s19 = st.unwrap(s18, p12);
      const zf::S s20 = r3(rt, K0, p12, t9, s14, s15, s16, s17, s19, s18);
      const zf::S r11 = s20;
      acc10.add(r11);
    }
    s6 = acc10.done();
  }
  zf::S s21;
  {
    zf::Acc acc25(st);
    for (zf::Arcs it22(st, b0); it22.next();) {
      if (it22.label == 1) continue;
      rt.tick();
      const zf::Label h23 = it22.label;
      const zf::S t24 = it22.target;
      const zf::Path hp27 = zf::Path::one(h23);
      const zf::Path p28 = zf::Path::cat(a0, hp27);
      const zf::S s29 = r0(rt, p28, t24);
      const zf::S r26 = s29;
      acc25.add(r26);
    }
    s21 = acc25.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s21)));
}
static zf::S r1(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s30;
  {
    zf::Acc acc34(st);
    for (zf::Arcs it31(st, b0); it31.next();) {
      if (!(it31.label == 1)) continue;
      rt.tick();
      const zf::Label h32 = it31.label;
      const zf::S t33 = it31.target;
      const zf::S r35 = t33;
      acc34.add(r35);
    }
    s30 = acc34.done();
  }
  zf::S s36;
  {
    zf::Acc acc40(st);
    for (zf::Arcs it37(st, b0); it37.next();) {
      if (it37.label == 1) continue;
      rt.tick();
      const zf::Label h38 = it37.label;
      const zf::S t39 = it37.target;
      const zf::S s42 = r1(rt, t39);
      const zf::S r41 = s42;
      acc40.add(r41);
    }
    s36 = acc40.done();
  }
  return zf::mat(st, zf::uni(zf::base(s30), zf::base(s36)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s43;
  {
    zf::Acc acc47(st);
    for (zf::Arcs it44(st, b0); it44.next();) {
      if (!(it44.label == 1)) continue;
      rt.tick();
      const zf::Label h45 = it44.label;
      const zf::S t46 = it44.target;
      const zf::Path p49 = zf::Path::cat(a0, K1);
      const zf::S s50 = r4(rt, K0, p49, t46);
      const zf::S r48 = s50;
      acc47.add(r48);
    }
    s43 = acc47.done();
  }
  zf::S s51;
  {
    zf::Acc acc55(st);
    for (zf::Arcs it52(st, b0); it52.next();) {
      if (it52.label == 1) continue;
      rt.tick();
      const zf::Label h53 = it52.label;
      const zf::S t54 = it52.target;
      const zf::Path hp57 = zf::Path::one(h53);
      const zf::Path p58 = zf::Path::cat(a0, hp57);
      const zf::S s59 = r2(rt, p58, t54);
      const zf::S r56 = s59;
      acc55.add(r56);
    }
    s51 = acc55.done();
  }
  return zf::mat(st, zf::uni(zf::base(s43), zf::base(s51)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s60;
  {
    zf::Acc acc64(st);
    for (zf::Arcs it61(st, b0); it61.next();) {
      if (!(it61.label == 1)) continue;
      rt.tick();
      const zf::Label h62 = it61.label;
      const zf::S t63 = it61.target;
      const zf::Path p66 = zf::Path::cat(a0, K1);
      const zf::S s67 = r5(rt, K0, p66, a1, t63, b1, b2, b3, b4, b5, b6);
      const zf::S r65 = s67;
      acc64.add(r65);
    }
    s60 = acc64.done();
  }
  zf::S s68;
  {
    zf::Acc acc72(st);
    for (zf::Arcs it69(st, b0); it69.next();) {
      if (it69.label == 1) continue;
      rt.tick();
      const zf::Label h70 = it69.label;
      const zf::S t71 = it69.target;
      const zf::Path hp74 = zf::Path::one(h70);
      const zf::Path p75 = zf::Path::cat(a0, hp74);
      const zf::S s76 = r3(rt, p75, a1, t71, b1, b2, b3, b4, b5, b6);
      const zf::S r73 = s76;
      acc72.add(r73);
    }
    s68 = acc72.done();
  }
  return zf::mat(st, zf::uni(zf::base(s60), zf::base(s68)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s77;
  {
    zf::Acc acc81(st);
    for (zf::Arcs it78(st, b0); it78.next();) {
      if (!(it78.label == 1)) continue;
      rt.tick();
      const zf::Label h79 = it78.label;
      const zf::S t80 = it78.target;
      const zf::S s83 = r6(rt, K0, t80);
      const zf::S s84 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L6), zf::base(s83)), zf::base(t80)));
      const zf::Path p85 = zf::Path::cat(a0, K1);
      const zf::Path p86 = zf::Path::cat(a1, p85);
      const zf::S r82 = zf::mat(st, zf::wrap(zf::base(s84), p86));
      acc81.add(r82);
    }
    s77 = acc81.done();
  }
  zf::S s87;
  {
    zf::Acc acc91(st);
    for (zf::Arcs it88(st, b0); it88.next();) {
      if (it88.label == 1) continue;
      rt.tick();
      const zf::Label h89 = it88.label;
      const zf::S t90 = it88.target;
      const zf::Path hp93 = zf::Path::one(h89);
      const zf::Path p94 = zf::Path::cat(a0, hp93);
      const zf::S s95 = r4(rt, p94, a1, t90);
      const zf::S r92 = s95;
      acc91.add(r92);
    }
    s87 = acc91.done();
  }
  return zf::mat(st, zf::uni(zf::base(s77), zf::base(s87)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s96;
  {
    zf::Acc acc100(st);
    for (zf::Arcs it97(st, b0); it97.next();) {
      if (!(it97.label == 1)) continue;
      rt.tick();
      const zf::Label h98 = it97.label;
      const zf::S t99 = it97.target;
      const zf::Path p102 = zf::Path::cat(a0, K1);
      const zf::S s103 = r7(rt, K0, a1, p102, a2, t99, b1, b2, b3, b4, b5, b6);
      const zf::S r101 = s103;
      acc100.add(r101);
    }
    s96 = acc100.done();
  }
  zf::S s104;
  {
    zf::Acc acc108(st);
    for (zf::Arcs it105(st, b0); it105.next();) {
      if (it105.label == 1) continue;
      rt.tick();
      const zf::Label h106 = it105.label;
      const zf::S t107 = it105.target;
      const zf::Path hp110 = zf::Path::one(h106);
      const zf::Path p111 = zf::Path::cat(a0, hp110);
      const zf::S s112 = r5(rt, p111, a1, a2, t107, b1, b2, b3, b4, b5, b6);
      const zf::S r109 = s112;
      acc108.add(r109);
    }
    s104 = acc108.done();
  }
  return zf::mat(st, zf::uni(zf::base(s96), zf::base(s104)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s113 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p114 = zf::Path::cat(a0, K1);
    s113 = zf::mat(st, zf::single(st, p114));
  }
  zf::S s115;
  {
    zf::Acc acc119(st);
    for (zf::Arcs it116(st, b0); it116.next();) {
      if (it116.label == 1) continue;
      rt.tick();
      const zf::Label h117 = it116.label;
      const zf::S t118 = it116.target;
      const zf::Path hp121 = zf::Path::one(h117);
      const zf::Path p122 = zf::Path::cat(a0, hp121);
      const zf::S s123 = r6(rt, p122, t118);
      const zf::S r120 = s123;
      acc119.add(r120);
    }
    s115 = acc119.done();
  }
  return zf::mat(st, zf::uni(zf::base(s113), zf::base(s115)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s124 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p125 = zf::Path::cat(a1, a2);
    const zf::Path p126 = zf::Path::cat(a0, K1);
    const zf::Path p127 = zf::Path::cat(p125, p126);
    const zf::S s128 = zf::mat(st, zf::single(st, p127));
    const zf::S s129 = r8(rt, K0, s128);
    const zf::S s130 = r9(rt, K0, s128);
    const zf::S s131 = r10(rt, K0, s128);
    const zf::S s132 = r11(rt, K0, s128);
    const zf::S s133 = r12(rt, K0, a3, zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(b1), s129)), zf::mat(st, zf::cat(zf::base(b2), s130)), zf::mat(st, zf::cat(zf::base(b3), s131)), zf::mat(st, zf::cat(zf::base(b4), s132))})), b5);
    const zf::S s134 = r13(rt, K0, a3, s133, b6);
    s124 = s134;
  }
  zf::S s135;
  {
    zf::Acc acc139(st);
    for (zf::Arcs it136(st, b0); it136.next();) {
      if (it136.label == 1) continue;
      rt.tick();
      const zf::Label h137 = it136.label;
      const zf::S t138 = it136.target;
      const zf::Path hp141 = zf::Path::one(h137);
      const zf::Path p142 = zf::Path::cat(a0, hp141);
      const zf::S s143 = r7(rt, p142, a1, a2, a3, t138, b1, b2, b3, b4, b5, b6);
      const zf::S r140 = s143;
      acc139.add(r140);
    }
    s135 = acc139.done();
  }
  return zf::mat(st, zf::uni(zf::base(s124), zf::base(s135)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s144;
  {
    zf::Acc acc148(st);
    for (zf::Arcs it145(st, b0); it145.next();) {
      if (!(it145.label == 1)) continue;
      rt.tick();
      const zf::Label h146 = it145.label;
      const zf::S t147 = it145.target;
      const zf::Path p150 = zf::Path::cat(a0, K1);
      const zf::Path p151 = zf::Path::cat(K2, p150);
      const zf::S s152 = r14(rt, K0, p150, t147, zf::mat(st, zf::uni(zf::base(L7), zf::single(st, p151))));
      const zf::S r149 = s152;
      acc148.add(r149);
    }
    s144 = acc148.done();
  }
  zf::S s153;
  {
    zf::Acc acc157(st);
    for (zf::Arcs it154(st, b0); it154.next();) {
      if (it154.label == 1) continue;
      rt.tick();
      const zf::Label h155 = it154.label;
      const zf::S t156 = it154.target;
      const zf::Path hp159 = zf::Path::one(h155);
      const zf::Path p160 = zf::Path::cat(a0, hp159);
      const zf::S s161 = r8(rt, p160, t156);
      const zf::S r158 = s161;
      acc157.add(r158);
    }
    s153 = acc157.done();
  }
  return zf::mat(st, zf::uni(zf::base(s144), zf::base(s153)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s162;
  {
    zf::Acc acc166(st);
    for (zf::Arcs it163(st, b0); it163.next();) {
      if (!(it163.label == 1)) continue;
      rt.tick();
      const zf::Label h164 = it163.label;
      const zf::S t165 = it163.target;
      const zf::Path p168 = zf::Path::cat(a0, K1);
      const zf::Path p169 = zf::Path::cat(K3, p168);
      const zf::S s170 = r15(rt, K0, p168, t165, zf::mat(st, zf::uni(zf::base(L8), zf::single(st, p169))));
      const zf::S r167 = s170;
      acc166.add(r167);
    }
    s162 = acc166.done();
  }
  zf::S s171;
  {
    zf::Acc acc175(st);
    for (zf::Arcs it172(st, b0); it172.next();) {
      if (it172.label == 1) continue;
      rt.tick();
      const zf::Label h173 = it172.label;
      const zf::S t174 = it172.target;
      const zf::Path hp177 = zf::Path::one(h173);
      const zf::Path p178 = zf::Path::cat(a0, hp177);
      const zf::S s179 = r9(rt, p178, t174);
      const zf::S r176 = s179;
      acc175.add(r176);
    }
    s171 = acc175.done();
  }
  return zf::mat(st, zf::uni(zf::base(s162), zf::base(s171)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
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
      const zf::Path p187 = zf::Path::cat(K3, p186);
      const zf::S s188 = r16(rt, K0, p186, t183, zf::mat(st, zf::uni(zf::base(L9), zf::single(st, p187))));
      const zf::S r185 = s188;
      acc184.add(r185);
    }
    s180 = acc184.done();
  }
  zf::S s189;
  {
    zf::Acc acc193(st);
    for (zf::Arcs it190(st, b0); it190.next();) {
      if (it190.label == 1) continue;
      rt.tick();
      const zf::Label h191 = it190.label;
      const zf::S t192 = it190.target;
      const zf::Path hp195 = zf::Path::one(h191);
      const zf::Path p196 = zf::Path::cat(a0, hp195);
      const zf::S s197 = r10(rt, p196, t192);
      const zf::S r194 = s197;
      acc193.add(r194);
    }
    s189 = acc193.done();
  }
  return zf::mat(st, zf::uni(zf::base(s180), zf::base(s189)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s198;
  {
    zf::Acc acc202(st);
    for (zf::Arcs it199(st, b0); it199.next();) {
      if (!(it199.label == 1)) continue;
      rt.tick();
      const zf::Label h200 = it199.label;
      const zf::S t201 = it199.target;
      const zf::Path p204 = zf::Path::cat(a0, K1);
      const zf::Path p205 = zf::Path::cat(K3, p204);
      const zf::S s206 = r17(rt, K0, p204, t201, zf::mat(st, zf::uni(zf::base(L10), zf::single(st, p205))));
      const zf::S r203 = s206;
      acc202.add(r203);
    }
    s198 = acc202.done();
  }
  zf::S s207;
  {
    zf::Acc acc211(st);
    for (zf::Arcs it208(st, b0); it208.next();) {
      if (it208.label == 1) continue;
      rt.tick();
      const zf::Label h209 = it208.label;
      const zf::S t210 = it208.target;
      const zf::Path hp213 = zf::Path::one(h209);
      const zf::Path p214 = zf::Path::cat(a0, hp213);
      const zf::S s215 = r11(rt, p214, t210);
      const zf::S r212 = s215;
      acc211.add(r212);
    }
    s207 = acc211.done();
  }
  return zf::mat(st, zf::uni(zf::base(s198), zf::base(s207)));
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p216 = zf::Path::cat(a0, K1);
  const zf::S s217 = r18(rt, K0, p216, b1);
  zf::S s218;
  {
    zf::Acc acc222(st);
    for (zf::Arcs it219(st, b0); it219.next();) {
      if (!(it219.label == 1)) continue;
      rt.tick();
      const zf::Label h220 = it219.label;
      const zf::S t221 = it219.target;
      const zf::S r223 = t221;
      acc222.add(r223);
    }
    s218 = acc222.done();
  }
  zf::S s224;
  {
    zf::Acc acc228(st);
    for (zf::Arcs it225(st, b0); it225.next();) {
      if (it225.label == 1) continue;
      rt.tick();
      const zf::Label h226 = it225.label;
      const zf::S t227 = it225.target;
      const zf::Path hp230 = zf::Path::one(h226);
      const zf::Path p231 = zf::Path::cat(a0, hp230);
      const zf::S s232 = r12(rt, p231, a1, t227, b1);
      const zf::S r229 = s232;
      acc228.add(r229);
    }
    s224 = acc228.done();
  }
  return zf::mat(st, zf::uni(zf::cat(zf::base(s217), s218), zf::base(s224)));
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s233;
  {
    zf::Acc acc237(st);
    for (zf::Arcs it234(st, b0); it234.next();) {
      if (!(it234.label == 1)) continue;
      rt.tick();
      const zf::Label h235 = it234.label;
      const zf::S t236 = it234.target;
      const zf::Path p239 = zf::Path::cat(a0, K1);
      const zf::Path p240 = zf::Path::cat(a1, p239);
      const zf::Path p241 = zf::Path::cat(p240, a1);
      const zf::S s242 = st.unwrap(b1, p241);
      const zf::S s243 = st.unwrap(t236, K2);
      const zf::S s244 = st.unwrap(t236, K4);
      const zf::S s245 = st.unwrap(t236, K5);
      const zf::S s246 = st.unwrap(t236, K3);
      const zf::S s247 = zf::mat(st, zf::cat(zf::base(s246), s243));
      const zf::S s248 = r19(rt, K0, s242, t236, zf::mat(st, zf::cat(zf::cat(zf::base(s243), s244), s245)), zf::mat(st, zf::cat(zf::cat(zf::base(s246), s244), s245)), zf::mat(st, zf::cat(zf::base(s247), s245)), zf::mat(st, zf::cat(zf::base(s247), s244)));
      const zf::S r238 = s248;
      acc237.add(r238);
    }
    s233 = acc237.done();
  }
  zf::S s249;
  {
    zf::Acc acc253(st);
    for (zf::Arcs it250(st, b0); it250.next();) {
      if (it250.label == 1) continue;
      rt.tick();
      const zf::Label h251 = it250.label;
      const zf::S t252 = it250.target;
      const zf::Path hp255 = zf::Path::one(h251);
      const zf::Path p256 = zf::Path::cat(a0, hp255);
      const zf::S s257 = r13(rt, p256, a1, t252, b1);
      const zf::S r254 = s257;
      acc253.add(r254);
    }
    s249 = acc253.done();
  }
  return zf::mat(st, zf::uni(zf::base(s233), zf::base(s249)));
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s258;
  {
    zf::Acc acc262(st);
    for (zf::Arcs it259(st, b0); it259.next();) {
      if (!(it259.label == 1)) continue;
      rt.tick();
      const zf::Label h260 = it259.label;
      const zf::S t261 = it259.target;
      const zf::S s264 = r20(rt, K0, t261);
      zf::S s265 = zf::kEmpty;
      if (zf::has_groups(st, t261)) {
        const zf::Path p266 = zf::Path::cat(a0, K1);
        const zf::Path p267 = zf::Path::cat(K4, p266);
        s265 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p267)));
      }
      const zf::S r263 = zf::mat(st, zf::uni(zf::base(s264), zf::base(s265)));
      acc262.add(r263);
    }
    s258 = acc262.done();
  }
  zf::S s268;
  {
    zf::Acc acc272(st);
    for (zf::Arcs it269(st, b0); it269.next();) {
      if (it269.label == 1) continue;
      rt.tick();
      const zf::Label h270 = it269.label;
      const zf::S t271 = it269.target;
      const zf::Path hp274 = zf::Path::one(h270);
      const zf::Path p275 = zf::Path::cat(a0, hp274);
      const zf::S s276 = r14(rt, p275, a1, t271, b1);
      const zf::S r273 = s276;
      acc272.add(r273);
    }
    s268 = acc272.done();
  }
  return zf::mat(st, zf::uni(zf::base(s258), zf::base(s268)));
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s277;
  {
    zf::Acc acc281(st);
    for (zf::Arcs it278(st, b0); it278.next();) {
      if (!(it278.label == 1)) continue;
      rt.tick();
      const zf::Label h279 = it278.label;
      const zf::S t280 = it278.target;
      const zf::S s283 = r21(rt, K0, t280);
      zf::S s284 = zf::kEmpty;
      if (zf::has_groups(st, t280)) {
        const zf::Path p285 = zf::Path::cat(a0, K1);
        const zf::Path p286 = zf::Path::cat(K4, p285);
        s284 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p286)));
      }
      const zf::S r282 = zf::mat(st, zf::uni(zf::base(s283), zf::base(s284)));
      acc281.add(r282);
    }
    s277 = acc281.done();
  }
  zf::S s287;
  {
    zf::Acc acc291(st);
    for (zf::Arcs it288(st, b0); it288.next();) {
      if (it288.label == 1) continue;
      rt.tick();
      const zf::Label h289 = it288.label;
      const zf::S t290 = it288.target;
      const zf::Path hp293 = zf::Path::one(h289);
      const zf::Path p294 = zf::Path::cat(a0, hp293);
      const zf::S s295 = r15(rt, p294, a1, t290, b1);
      const zf::S r292 = s295;
      acc291.add(r292);
    }
    s287 = acc291.done();
  }
  return zf::mat(st, zf::uni(zf::base(s277), zf::base(s287)));
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s296;
  {
    zf::Acc acc300(st);
    for (zf::Arcs it297(st, b0); it297.next();) {
      if (!(it297.label == 1)) continue;
      rt.tick();
      const zf::Label h298 = it297.label;
      const zf::S t299 = it297.target;
      const zf::S s302 = r22(rt, K0, t299);
      zf::S s303 = zf::kEmpty;
      if (zf::has_groups(st, t299)) {
        const zf::Path p304 = zf::Path::cat(a0, K1);
        const zf::Path p305 = zf::Path::cat(K2, p304);
        s303 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p305)));
      }
      const zf::S r301 = zf::mat(st, zf::uni(zf::base(s302), zf::base(s303)));
      acc300.add(r301);
    }
    s296 = acc300.done();
  }
  zf::S s306;
  {
    zf::Acc acc310(st);
    for (zf::Arcs it307(st, b0); it307.next();) {
      if (it307.label == 1) continue;
      rt.tick();
      const zf::Label h308 = it307.label;
      const zf::S t309 = it307.target;
      const zf::Path hp312 = zf::Path::one(h308);
      const zf::Path p313 = zf::Path::cat(a0, hp312);
      const zf::S s314 = r16(rt, p313, a1, t309, b1);
      const zf::S r311 = s314;
      acc310.add(r311);
    }
    s306 = acc310.done();
  }
  return zf::mat(st, zf::uni(zf::base(s296), zf::base(s306)));
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s315;
  {
    zf::Acc acc319(st);
    for (zf::Arcs it316(st, b0); it316.next();) {
      if (!(it316.label == 1)) continue;
      rt.tick();
      const zf::Label h317 = it316.label;
      const zf::S t318 = it316.target;
      const zf::S s321 = r23(rt, K0, t318);
      zf::S s322 = zf::kEmpty;
      if (zf::has_groups(st, t318)) {
        const zf::Path p323 = zf::Path::cat(a0, K1);
        const zf::Path p324 = zf::Path::cat(K2, p323);
        s322 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p324)));
      }
      const zf::S r320 = zf::mat(st, zf::uni(zf::base(s321), zf::base(s322)));
      acc319.add(r320);
    }
    s315 = acc319.done();
  }
  zf::S s325;
  {
    zf::Acc acc329(st);
    for (zf::Arcs it326(st, b0); it326.next();) {
      if (it326.label == 1) continue;
      rt.tick();
      const zf::Label h327 = it326.label;
      const zf::S t328 = it326.target;
      const zf::Path hp331 = zf::Path::one(h327);
      const zf::Path p332 = zf::Path::cat(a0, hp331);
      const zf::S s333 = r17(rt, p332, a1, t328, b1);
      const zf::S r330 = s333;
      acc329.add(r330);
    }
    s325 = acc329.done();
  }
  return zf::mat(st, zf::uni(zf::base(s315), zf::base(s325)));
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s334;
  {
    zf::Acc acc338(st);
    for (zf::Arcs it335(st, b0); it335.next();) {
      if (!(it335.label == 1)) continue;
      rt.tick();
      const zf::Label h336 = it335.label;
      const zf::S t337 = it335.target;
      const zf::S s340 = st.unwrap(t337, a1);
      const zf::Path p341 = zf::Path::cat(a0, K1);
      const zf::S r339 = zf::mat(st, zf::wrap(zf::base(s340), p341));
      acc338.add(r339);
    }
    s334 = acc338.done();
  }
  zf::S s342;
  {
    zf::Acc acc346(st);
    for (zf::Arcs it343(st, b0); it343.next();) {
      if (it343.label == 1) continue;
      rt.tick();
      const zf::Label h344 = it343.label;
      const zf::S t345 = it343.target;
      const zf::Path hp348 = zf::Path::one(h344);
      const zf::Path p349 = zf::Path::cat(a0, hp348);
      const zf::S s350 = r18(rt, p349, a1, t345);
      const zf::S r347 = s350;
      acc346.add(r347);
    }
    s342 = acc346.done();
  }
  return zf::mat(st, zf::uni(zf::base(s334), zf::base(s342)));
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s351 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p352 = zf::Path::cat(a0, K1);
    const zf::S s353 = zf::mat(st, zf::single(st, p352));
    s351 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s353), zf::base(L1)), b2)), zf::mat(st, zf::cat(zf::inter(zf::base(s353), zf::base(L2)), b3)), zf::mat(st, zf::cat(zf::inter(zf::base(s353), zf::base(L3)), b4)), zf::mat(st, zf::cat(zf::inter(zf::base(s353), zf::base(L4)), b5))}));
  }
  zf::S s354;
  {
    zf::Acc acc358(st);
    for (zf::Arcs it355(st, b0); it355.next();) {
      if (it355.label == 1) continue;
      rt.tick();
      const zf::Label h356 = it355.label;
      const zf::S t357 = it355.target;
      const zf::Path hp360 = zf::Path::one(h356);
      const zf::Path p361 = zf::Path::cat(a0, hp360);
      const zf::S s362 = r19(rt, p361, t357, b1, b2, b3, b4, b5);
      const zf::S r359 = s362;
      acc358.add(r359);
    }
    s354 = acc358.done();
  }
  return zf::mat(st, zf::uni(zf::base(s351), zf::base(s354)));
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s363 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p364 = zf::Path::cat(a0, K1);
    const zf::Path p365 = zf::Path::cat(K5, p364);
    s363 = zf::mat(st, zf::single(st, p365));
  }
  zf::S s366;
  {
    zf::Acc acc370(st);
    for (zf::Arcs it367(st, b0); it367.next();) {
      if (it367.label == 1) continue;
      rt.tick();
      const zf::Label h368 = it367.label;
      const zf::S t369 = it367.target;
      const zf::Path hp372 = zf::Path::one(h368);
      const zf::Path p373 = zf::Path::cat(a0, hp372);
      const zf::S s374 = r20(rt, p373, t369);
      const zf::S r371 = s374;
      acc370.add(r371);
    }
    s366 = acc370.done();
  }
  return zf::mat(st, zf::uni(zf::base(s363), zf::base(s366)));
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s375 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p376 = zf::Path::cat(a0, K1);
    const zf::Path p377 = zf::Path::cat(K5, p376);
    s375 = zf::mat(st, zf::single(st, p377));
  }
  zf::S s378;
  {
    zf::Acc acc382(st);
    for (zf::Arcs it379(st, b0); it379.next();) {
      if (it379.label == 1) continue;
      rt.tick();
      const zf::Label h380 = it379.label;
      const zf::S t381 = it379.target;
      const zf::Path hp384 = zf::Path::one(h380);
      const zf::Path p385 = zf::Path::cat(a0, hp384);
      const zf::S s386 = r21(rt, p385, t381);
      const zf::S r383 = s386;
      acc382.add(r383);
    }
    s378 = acc382.done();
  }
  return zf::mat(st, zf::uni(zf::base(s375), zf::base(s378)));
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s387 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p388 = zf::Path::cat(a0, K1);
    const zf::Path p389 = zf::Path::cat(K5, p388);
    s387 = zf::mat(st, zf::single(st, p389));
  }
  zf::S s390;
  {
    zf::Acc acc394(st);
    for (zf::Arcs it391(st, b0); it391.next();) {
      if (it391.label == 1) continue;
      rt.tick();
      const zf::Label h392 = it391.label;
      const zf::S t393 = it391.target;
      const zf::Path hp396 = zf::Path::one(h392);
      const zf::Path p397 = zf::Path::cat(a0, hp396);
      const zf::S s398 = r22(rt, p397, t393);
      const zf::S r395 = s398;
      acc394.add(r395);
    }
    s390 = acc394.done();
  }
  return zf::mat(st, zf::uni(zf::base(s387), zf::base(s390)));
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s399 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p400 = zf::Path::cat(a0, K1);
    const zf::Path p401 = zf::Path::cat(K4, p400);
    s399 = zf::mat(st, zf::single(st, p401));
  }
  zf::S s402;
  {
    zf::Acc acc406(st);
    for (zf::Arcs it403(st, b0); it403.next();) {
      if (it403.label == 1) continue;
      rt.tick();
      const zf::Label h404 = it403.label;
      const zf::S t405 = it403.target;
      const zf::Path hp408 = zf::Path::one(h404);
      const zf::Path p409 = zf::Path::cat(a0, hp408);
      const zf::S s410 = r23(rt, p409, t405);
      const zf::S r407 = s410;
      acc406.add(r407);
    }
    s402 = acc406.done();
  }
  return zf::mat(st, zf::uni(zf::base(s399), zf::base(s402)));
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
  {"5a11812ba70cb0281790", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
