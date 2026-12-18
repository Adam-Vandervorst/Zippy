// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 82a6ba144a2379302034
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1};
static const zf::Path K2{2};
static const zf::Path K3{2, 1, 1, 2, 2};
static const zf::Path K4{1, 2, 2};
static const zf::Path K5{2, 1, 2, 2};
static const zf::Path K6{2, 2};
static const zf::Label L0d[] = {1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2};
static const uint32_t L0e[] = {18};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 2, 2};
static const uint32_t L1e[] = {3};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {2, 1, 1, 2, 2};
static const uint32_t L2e[] = {5};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {2, 1, 2, 2};
static const uint32_t L3e[] = {4};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {2, 2};
static const uint32_t L4e[] = {2};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2};
static const uint32_t L5e[] = {16, 32, 46, 60, 76, 92, 106, 120, 134, 148, 160, 172, 186, 200, 212, 224};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2};
static const uint32_t L6e[] = {6, 16, 24, 28};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {1, 2, 2, 1, 2, 1, 2, 2};
static const uint32_t L7e[] = {8};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {2, 1, 1, 2, 2, 1, 2, 1, 2, 2};
static const uint32_t L8e[] = {10};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {2, 1, 2, 2, 1, 2, 1, 2, 2};
static const uint32_t L9e[] = {9};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {2, 2, 1, 2, 1, 2, 2};
static const uint32_t L10e[] = {7};
static zf::S L10 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r5(zf::Rt& rt, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r42(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r44(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r46(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r47(zf::Rt& rt, const zf::Path& a0, zf::S b0);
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
      const zf::S s13 = r0(rt, p12, t9);
      const zf::S r11 = s13;
      acc10.add(r11);
    }
    s6 = acc10.done();
  }
  zf::S s14;
  {
    zf::Acc acc18(st);
    for (zf::Arcs it15(st, b0); it15.next();) {
      if (!(it15.label == 2)) continue;
      rt.tick();
      const zf::Label h16 = it15.label;
      const zf::S t17 = it15.target;
      const zf::Path p20 = zf::Path::cat(a0, K2);
      const zf::S s21 = r1(rt, p20, t17);
      const zf::S r19 = s21;
      acc18.add(r19);
    }
    s14 = acc18.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s14)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s22;
  {
    zf::Acc acc26(st);
    for (zf::Arcs it23(st, b0); it23.next();) {
      if (!(it23.label == 1)) continue;
      rt.tick();
      const zf::Label h24 = it23.label;
      const zf::S t25 = it23.target;
      const zf::Path p28 = zf::Path::cat(a0, K1);
      const zf::S s29 = r0(rt, p28, t25);
      const zf::S r27 = s29;
      acc26.add(r27);
    }
    s22 = acc26.done();
  }
  zf::S s30;
  {
    zf::Acc acc34(st);
    for (zf::Arcs it31(st, b0); it31.next();) {
      if (!(it31.label == 2)) continue;
      rt.tick();
      const zf::Label h32 = it31.label;
      const zf::S t33 = it31.target;
      const zf::Path p36 = zf::Path::cat(a0, K2);
      const zf::S s37 = zf::mat(st, zf::single(st, p36));
      const zf::S s38 = r2(rt, zf::mat(st, zf::inter(zf::base(s37), zf::base(L1))));
      const zf::S s39 = r2(rt, zf::mat(st, zf::inter(zf::base(s37), zf::base(L2))));
      const zf::S s40 = r2(rt, zf::mat(st, zf::inter(zf::base(s37), zf::base(L3))));
      const zf::S s41 = r2(rt, zf::mat(st, zf::inter(zf::base(s37), zf::base(L4))));
      const zf::S s42 = r3(rt, K0, L5);
      const zf::S s43 = st.unwrap(s42, p36);
      const zf::S s44 = r4(rt, K0, p36, t33, s38, s39, s40, s41, s43, s42);
      const zf::S r35 = s44;
      acc34.add(r35);
    }
    s30 = acc34.done();
  }
  return zf::mat(st, zf::uni(zf::base(s22), zf::base(s30)));
}
static zf::S r2(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s45;
  {
    zf::Acc acc49(st);
    for (zf::Arcs it46(st, b0); it46.next();) {
      if (!(it46.label == 1)) continue;
      rt.tick();
      const zf::Label h47 = it46.label;
      const zf::S t48 = it46.target;
      const zf::S s51 = r2(rt, t48);
      const zf::S r50 = s51;
      acc49.add(r50);
    }
    s45 = acc49.done();
  }
  zf::S s52;
  {
    zf::Acc acc56(st);
    for (zf::Arcs it53(st, b0); it53.next();) {
      if (!(it53.label == 2)) continue;
      rt.tick();
      const zf::Label h54 = it53.label;
      const zf::S t55 = it53.target;
      const zf::S s58 = r5(rt, t55);
      const zf::S r57 = s58;
      acc56.add(r57);
    }
    s52 = acc56.done();
  }
  return zf::mat(st, zf::uni(zf::base(s45), zf::base(s52)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s59;
  {
    zf::Acc acc63(st);
    for (zf::Arcs it60(st, b0); it60.next();) {
      if (!(it60.label == 1)) continue;
      rt.tick();
      const zf::Label h61 = it60.label;
      const zf::S t62 = it60.target;
      const zf::Path p65 = zf::Path::cat(a0, K1);
      const zf::S s66 = r3(rt, p65, t62);
      const zf::S r64 = s66;
      acc63.add(r64);
    }
    s59 = acc63.done();
  }
  zf::S s67;
  {
    zf::Acc acc71(st);
    for (zf::Arcs it68(st, b0); it68.next();) {
      if (!(it68.label == 2)) continue;
      rt.tick();
      const zf::Label h69 = it68.label;
      const zf::S t70 = it68.target;
      const zf::Path p73 = zf::Path::cat(a0, K2);
      const zf::S s74 = r6(rt, p73, t70);
      const zf::S r72 = s74;
      acc71.add(r72);
    }
    s67 = acc71.done();
  }
  return zf::mat(st, zf::uni(zf::base(s59), zf::base(s67)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s75;
  {
    zf::Acc acc79(st);
    for (zf::Arcs it76(st, b0); it76.next();) {
      if (!(it76.label == 1)) continue;
      rt.tick();
      const zf::Label h77 = it76.label;
      const zf::S t78 = it76.target;
      const zf::Path p81 = zf::Path::cat(a0, K1);
      const zf::S s82 = r4(rt, p81, a1, t78, b1, b2, b3, b4, b5, b6);
      const zf::S r80 = s82;
      acc79.add(r80);
    }
    s75 = acc79.done();
  }
  zf::S s83;
  {
    zf::Acc acc87(st);
    for (zf::Arcs it84(st, b0); it84.next();) {
      if (!(it84.label == 2)) continue;
      rt.tick();
      const zf::Label h85 = it84.label;
      const zf::S t86 = it84.target;
      const zf::Path p89 = zf::Path::cat(a0, K2);
      const zf::S s90 = r7(rt, p89, a1, t86, b1, b2, b3, b4, b5, b6);
      const zf::S r88 = s90;
      acc87.add(r88);
    }
    s83 = acc87.done();
  }
  return zf::mat(st, zf::uni(zf::base(s75), zf::base(s83)));
}
static zf::S r5(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s91;
  {
    zf::Acc acc95(st);
    for (zf::Arcs it92(st, b0); it92.next();) {
      if (!(it92.label == 1)) continue;
      rt.tick();
      const zf::Label h93 = it92.label;
      const zf::S t94 = it92.target;
      const zf::S s97 = r2(rt, t94);
      const zf::S r96 = s97;
      acc95.add(r96);
    }
    s91 = acc95.done();
  }
  zf::S s98;
  {
    zf::Acc acc102(st);
    for (zf::Arcs it99(st, b0); it99.next();) {
      if (!(it99.label == 2)) continue;
      rt.tick();
      const zf::Label h100 = it99.label;
      const zf::S t101 = it99.target;
      const zf::S r103 = t101;
      acc102.add(r103);
    }
    s98 = acc102.done();
  }
  return zf::mat(st, zf::uni(zf::base(s91), zf::base(s98)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s104;
  {
    zf::Acc acc108(st);
    for (zf::Arcs it105(st, b0); it105.next();) {
      if (!(it105.label == 1)) continue;
      rt.tick();
      const zf::Label h106 = it105.label;
      const zf::S t107 = it105.target;
      const zf::Path p110 = zf::Path::cat(a0, K1);
      const zf::S s111 = r3(rt, p110, t107);
      const zf::S r109 = s111;
      acc108.add(r109);
    }
    s104 = acc108.done();
  }
  zf::S s112;
  {
    zf::Acc acc116(st);
    for (zf::Arcs it113(st, b0); it113.next();) {
      if (!(it113.label == 2)) continue;
      rt.tick();
      const zf::Label h114 = it113.label;
      const zf::S t115 = it113.target;
      const zf::Path p118 = zf::Path::cat(a0, K2);
      const zf::S s119 = r8(rt, K0, p118, t115);
      const zf::S r117 = s119;
      acc116.add(r117);
    }
    s112 = acc116.done();
  }
  return zf::mat(st, zf::uni(zf::base(s104), zf::base(s112)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s120;
  {
    zf::Acc acc124(st);
    for (zf::Arcs it121(st, b0); it121.next();) {
      if (!(it121.label == 1)) continue;
      rt.tick();
      const zf::Label h122 = it121.label;
      const zf::S t123 = it121.target;
      const zf::Path p126 = zf::Path::cat(a0, K1);
      const zf::S s127 = r4(rt, p126, a1, t123, b1, b2, b3, b4, b5, b6);
      const zf::S r125 = s127;
      acc124.add(r125);
    }
    s120 = acc124.done();
  }
  zf::S s128;
  {
    zf::Acc acc132(st);
    for (zf::Arcs it129(st, b0); it129.next();) {
      if (!(it129.label == 2)) continue;
      rt.tick();
      const zf::Label h130 = it129.label;
      const zf::S t131 = it129.target;
      const zf::Path p134 = zf::Path::cat(a0, K2);
      const zf::S s135 = r9(rt, K0, p134, a1, t131, b1, b2, b3, b4, b5, b6);
      const zf::S r133 = s135;
      acc132.add(r133);
    }
    s128 = acc132.done();
  }
  return zf::mat(st, zf::uni(zf::base(s120), zf::base(s128)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s136;
  {
    zf::Acc acc140(st);
    for (zf::Arcs it137(st, b0); it137.next();) {
      if (!(it137.label == 1)) continue;
      rt.tick();
      const zf::Label h138 = it137.label;
      const zf::S t139 = it137.target;
      const zf::Path p142 = zf::Path::cat(a0, K1);
      const zf::S s143 = r8(rt, p142, a1, t139);
      const zf::S r141 = s143;
      acc140.add(r141);
    }
    s136 = acc140.done();
  }
  zf::S s144;
  {
    zf::Acc acc148(st);
    for (zf::Arcs it145(st, b0); it145.next();) {
      if (!(it145.label == 2)) continue;
      rt.tick();
      const zf::Label h146 = it145.label;
      const zf::S t147 = it145.target;
      const zf::Path p150 = zf::Path::cat(a0, K2);
      const zf::S s151 = r10(rt, p150, a1, t147);
      const zf::S r149 = s151;
      acc148.add(r149);
    }
    s144 = acc148.done();
  }
  return zf::mat(st, zf::uni(zf::base(s136), zf::base(s144)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s152;
  {
    zf::Acc acc156(st);
    for (zf::Arcs it153(st, b0); it153.next();) {
      if (!(it153.label == 1)) continue;
      rt.tick();
      const zf::Label h154 = it153.label;
      const zf::S t155 = it153.target;
      const zf::Path p158 = zf::Path::cat(a0, K1);
      const zf::S s159 = r9(rt, p158, a1, a2, t155, b1, b2, b3, b4, b5, b6);
      const zf::S r157 = s159;
      acc156.add(r157);
    }
    s152 = acc156.done();
  }
  zf::S s160;
  {
    zf::Acc acc164(st);
    for (zf::Arcs it161(st, b0); it161.next();) {
      if (!(it161.label == 2)) continue;
      rt.tick();
      const zf::Label h162 = it161.label;
      const zf::S t163 = it161.target;
      const zf::Path p166 = zf::Path::cat(a0, K2);
      const zf::S s167 = r11(rt, p166, a1, a2, t163, b1, b2, b3, b4, b5, b6);
      const zf::S r165 = s167;
      acc164.add(r165);
    }
    s160 = acc164.done();
  }
  return zf::mat(st, zf::uni(zf::base(s152), zf::base(s160)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s168;
  {
    zf::Acc acc172(st);
    for (zf::Arcs it169(st, b0); it169.next();) {
      if (!(it169.label == 1)) continue;
      rt.tick();
      const zf::Label h170 = it169.label;
      const zf::S t171 = it169.target;
      const zf::Path p174 = zf::Path::cat(a0, K1);
      const zf::S s175 = r8(rt, p174, a1, t171);
      const zf::S r173 = s175;
      acc172.add(r173);
    }
    s168 = acc172.done();
  }
  zf::S s176;
  {
    zf::Acc acc180(st);
    for (zf::Arcs it177(st, b0); it177.next();) {
      if (!(it177.label == 2)) continue;
      rt.tick();
      const zf::Label h178 = it177.label;
      const zf::S t179 = it177.target;
      const zf::S s182 = r12(rt, K0, t179);
      const zf::S s183 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L6), zf::base(s182)), zf::base(t179)));
      const zf::Path p184 = zf::Path::cat(a0, K2);
      const zf::Path p185 = zf::Path::cat(a1, p184);
      const zf::S r181 = zf::mat(st, zf::wrap(zf::base(s183), p185));
      acc180.add(r181);
    }
    s176 = acc180.done();
  }
  return zf::mat(st, zf::uni(zf::base(s168), zf::base(s176)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s186;
  {
    zf::Acc acc190(st);
    for (zf::Arcs it187(st, b0); it187.next();) {
      if (!(it187.label == 1)) continue;
      rt.tick();
      const zf::Label h188 = it187.label;
      const zf::S t189 = it187.target;
      const zf::Path p192 = zf::Path::cat(a0, K1);
      const zf::S s193 = r9(rt, p192, a1, a2, t189, b1, b2, b3, b4, b5, b6);
      const zf::S r191 = s193;
      acc190.add(r191);
    }
    s186 = acc190.done();
  }
  zf::S s194;
  {
    zf::Acc acc198(st);
    for (zf::Arcs it195(st, b0); it195.next();) {
      if (!(it195.label == 2)) continue;
      rt.tick();
      const zf::Label h196 = it195.label;
      const zf::S t197 = it195.target;
      const zf::Path p200 = zf::Path::cat(a0, K2);
      const zf::S s201 = r13(rt, K0, a1, p200, a2, t197, b1, b2, b3, b4, b5, b6);
      const zf::S r199 = s201;
      acc198.add(r199);
    }
    s194 = acc198.done();
  }
  return zf::mat(st, zf::uni(zf::base(s186), zf::base(s194)));
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s202;
  {
    zf::Acc acc206(st);
    for (zf::Arcs it203(st, b0); it203.next();) {
      if (!(it203.label == 1)) continue;
      rt.tick();
      const zf::Label h204 = it203.label;
      const zf::S t205 = it203.target;
      const zf::Path p208 = zf::Path::cat(a0, K1);
      const zf::S s209 = r12(rt, p208, t205);
      const zf::S r207 = s209;
      acc206.add(r207);
    }
    s202 = acc206.done();
  }
  zf::S s210;
  {
    zf::Acc acc214(st);
    for (zf::Arcs it211(st, b0); it211.next();) {
      if (!(it211.label == 2)) continue;
      rt.tick();
      const zf::Label h212 = it211.label;
      const zf::S t213 = it211.target;
      const zf::Path p216 = zf::Path::cat(a0, K2);
      const zf::S s217 = r14(rt, p216, t213);
      const zf::S r215 = s217;
      acc214.add(r215);
    }
    s210 = acc214.done();
  }
  return zf::mat(st, zf::uni(zf::base(s202), zf::base(s210)));
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s218;
  {
    zf::Acc acc222(st);
    for (zf::Arcs it219(st, b0); it219.next();) {
      if (!(it219.label == 1)) continue;
      rt.tick();
      const zf::Label h220 = it219.label;
      const zf::S t221 = it219.target;
      const zf::Path p224 = zf::Path::cat(a0, K1);
      const zf::S s225 = r13(rt, p224, a1, a2, a3, t221, b1, b2, b3, b4, b5, b6);
      const zf::S r223 = s225;
      acc222.add(r223);
    }
    s218 = acc222.done();
  }
  zf::S s226;
  {
    zf::Acc acc230(st);
    for (zf::Arcs it227(st, b0); it227.next();) {
      if (!(it227.label == 2)) continue;
      rt.tick();
      const zf::Label h228 = it227.label;
      const zf::S t229 = it227.target;
      const zf::Path p232 = zf::Path::cat(a0, K2);
      const zf::S s233 = r15(rt, p232, a1, a2, a3, t229, b1, b2, b3, b4, b5, b6);
      const zf::S r231 = s233;
      acc230.add(r231);
    }
    s226 = acc230.done();
  }
  return zf::mat(st, zf::uni(zf::base(s218), zf::base(s226)));
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s234;
  {
    zf::Acc acc238(st);
    for (zf::Arcs it235(st, b0); it235.next();) {
      if (!(it235.label == 1)) continue;
      rt.tick();
      const zf::Label h236 = it235.label;
      const zf::S t237 = it235.target;
      const zf::Path p240 = zf::Path::cat(a0, K1);
      const zf::S s241 = r12(rt, p240, t237);
      const zf::S r239 = s241;
      acc238.add(r239);
    }
    s234 = acc238.done();
  }
  zf::S s242 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p243 = zf::Path::cat(a0, K2);
    s242 = zf::mat(st, zf::single(st, p243));
  }
  return zf::mat(st, zf::uni(zf::base(s234), zf::base(s242)));
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6) {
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
      const zf::S s251 = r13(rt, p250, a1, a2, a3, t247, b1, b2, b3, b4, b5, b6);
      const zf::S r249 = s251;
      acc248.add(r249);
    }
    s244 = acc248.done();
  }
  zf::S s252 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p253 = zf::Path::cat(a1, a2);
    const zf::Path p254 = zf::Path::cat(a0, K2);
    const zf::Path p255 = zf::Path::cat(p253, p254);
    const zf::S s256 = zf::mat(st, zf::single(st, p255));
    const zf::S s257 = r16(rt, K0, s256);
    const zf::S s258 = r17(rt, K0, s256);
    const zf::S s259 = r18(rt, K0, s256);
    const zf::S s260 = r19(rt, K0, s256);
    const zf::S s261 = r20(rt, K0, a3, zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(b1), s257)), zf::mat(st, zf::cat(zf::base(b2), s258)), zf::mat(st, zf::cat(zf::base(b3), s259)), zf::mat(st, zf::cat(zf::base(b4), s260))})), b5);
    const zf::S s262 = r21(rt, K0, a3, s261, b6);
    s252 = s262;
  }
  return zf::mat(st, zf::uni(zf::base(s244), zf::base(s252)));
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s263;
  {
    zf::Acc acc267(st);
    for (zf::Arcs it264(st, b0); it264.next();) {
      if (!(it264.label == 1)) continue;
      rt.tick();
      const zf::Label h265 = it264.label;
      const zf::S t266 = it264.target;
      const zf::Path p269 = zf::Path::cat(a0, K1);
      const zf::S s270 = r16(rt, p269, t266);
      const zf::S r268 = s270;
      acc267.add(r268);
    }
    s263 = acc267.done();
  }
  zf::S s271;
  {
    zf::Acc acc275(st);
    for (zf::Arcs it272(st, b0); it272.next();) {
      if (!(it272.label == 2)) continue;
      rt.tick();
      const zf::Label h273 = it272.label;
      const zf::S t274 = it272.target;
      const zf::Path p277 = zf::Path::cat(a0, K2);
      const zf::S s278 = r22(rt, p277, t274);
      const zf::S r276 = s278;
      acc275.add(r276);
    }
    s271 = acc275.done();
  }
  return zf::mat(st, zf::uni(zf::base(s263), zf::base(s271)));
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s279;
  {
    zf::Acc acc283(st);
    for (zf::Arcs it280(st, b0); it280.next();) {
      if (!(it280.label == 1)) continue;
      rt.tick();
      const zf::Label h281 = it280.label;
      const zf::S t282 = it280.target;
      const zf::Path p285 = zf::Path::cat(a0, K1);
      const zf::S s286 = r17(rt, p285, t282);
      const zf::S r284 = s286;
      acc283.add(r284);
    }
    s279 = acc283.done();
  }
  zf::S s287;
  {
    zf::Acc acc291(st);
    for (zf::Arcs it288(st, b0); it288.next();) {
      if (!(it288.label == 2)) continue;
      rt.tick();
      const zf::Label h289 = it288.label;
      const zf::S t290 = it288.target;
      const zf::Path p293 = zf::Path::cat(a0, K2);
      const zf::S s294 = r23(rt, p293, t290);
      const zf::S r292 = s294;
      acc291.add(r292);
    }
    s287 = acc291.done();
  }
  return zf::mat(st, zf::uni(zf::base(s279), zf::base(s287)));
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s295;
  {
    zf::Acc acc299(st);
    for (zf::Arcs it296(st, b0); it296.next();) {
      if (!(it296.label == 1)) continue;
      rt.tick();
      const zf::Label h297 = it296.label;
      const zf::S t298 = it296.target;
      const zf::Path p301 = zf::Path::cat(a0, K1);
      const zf::S s302 = r18(rt, p301, t298);
      const zf::S r300 = s302;
      acc299.add(r300);
    }
    s295 = acc299.done();
  }
  zf::S s303;
  {
    zf::Acc acc307(st);
    for (zf::Arcs it304(st, b0); it304.next();) {
      if (!(it304.label == 2)) continue;
      rt.tick();
      const zf::Label h305 = it304.label;
      const zf::S t306 = it304.target;
      const zf::Path p309 = zf::Path::cat(a0, K2);
      const zf::S s310 = r24(rt, p309, t306);
      const zf::S r308 = s310;
      acc307.add(r308);
    }
    s303 = acc307.done();
  }
  return zf::mat(st, zf::uni(zf::base(s295), zf::base(s303)));
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s311;
  {
    zf::Acc acc315(st);
    for (zf::Arcs it312(st, b0); it312.next();) {
      if (!(it312.label == 1)) continue;
      rt.tick();
      const zf::Label h313 = it312.label;
      const zf::S t314 = it312.target;
      const zf::Path p317 = zf::Path::cat(a0, K1);
      const zf::S s318 = r19(rt, p317, t314);
      const zf::S r316 = s318;
      acc315.add(r316);
    }
    s311 = acc315.done();
  }
  zf::S s319;
  {
    zf::Acc acc323(st);
    for (zf::Arcs it320(st, b0); it320.next();) {
      if (!(it320.label == 2)) continue;
      rt.tick();
      const zf::Label h321 = it320.label;
      const zf::S t322 = it320.target;
      const zf::Path p325 = zf::Path::cat(a0, K2);
      const zf::S s326 = r25(rt, p325, t322);
      const zf::S r324 = s326;
      acc323.add(r324);
    }
    s319 = acc323.done();
  }
  return zf::mat(st, zf::uni(zf::base(s311), zf::base(s319)));
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s327;
  {
    zf::Acc acc331(st);
    for (zf::Arcs it328(st, b0); it328.next();) {
      if (!(it328.label == 1)) continue;
      rt.tick();
      const zf::Label h329 = it328.label;
      const zf::S t330 = it328.target;
      const zf::Path p333 = zf::Path::cat(a0, K1);
      const zf::S s334 = r20(rt, p333, a1, t330, b1);
      const zf::S r332 = s334;
      acc331.add(r332);
    }
    s327 = acc331.done();
  }
  zf::S s335;
  {
    zf::Acc acc339(st);
    for (zf::Arcs it336(st, b0); it336.next();) {
      if (!(it336.label == 2)) continue;
      rt.tick();
      const zf::Label h337 = it336.label;
      const zf::S t338 = it336.target;
      const zf::Path p341 = zf::Path::cat(a0, K2);
      const zf::S s342 = r26(rt, p341, a1, t338, b1);
      const zf::S r340 = s342;
      acc339.add(r340);
    }
    s335 = acc339.done();
  }
  return zf::mat(st, zf::uni(zf::base(s327), zf::base(s335)));
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s343;
  {
    zf::Acc acc347(st);
    for (zf::Arcs it344(st, b0); it344.next();) {
      if (!(it344.label == 1)) continue;
      rt.tick();
      const zf::Label h345 = it344.label;
      const zf::S t346 = it344.target;
      const zf::Path p349 = zf::Path::cat(a0, K1);
      const zf::S s350 = r21(rt, p349, a1, t346, b1);
      const zf::S r348 = s350;
      acc347.add(r348);
    }
    s343 = acc347.done();
  }
  zf::S s351;
  {
    zf::Acc acc355(st);
    for (zf::Arcs it352(st, b0); it352.next();) {
      if (!(it352.label == 2)) continue;
      rt.tick();
      const zf::Label h353 = it352.label;
      const zf::S t354 = it352.target;
      const zf::Path p357 = zf::Path::cat(a0, K2);
      const zf::S s358 = r27(rt, p357, a1, t354, b1);
      const zf::S r356 = s358;
      acc355.add(r356);
    }
    s351 = acc355.done();
  }
  return zf::mat(st, zf::uni(zf::base(s343), zf::base(s351)));
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s359;
  {
    zf::Acc acc363(st);
    for (zf::Arcs it360(st, b0); it360.next();) {
      if (!(it360.label == 1)) continue;
      rt.tick();
      const zf::Label h361 = it360.label;
      const zf::S t362 = it360.target;
      const zf::Path p365 = zf::Path::cat(a0, K1);
      const zf::S s366 = r16(rt, p365, t362);
      const zf::S r364 = s366;
      acc363.add(r364);
    }
    s359 = acc363.done();
  }
  zf::S s367;
  {
    zf::Acc acc371(st);
    for (zf::Arcs it368(st, b0); it368.next();) {
      if (!(it368.label == 2)) continue;
      rt.tick();
      const zf::Label h369 = it368.label;
      const zf::S t370 = it368.target;
      const zf::Path p373 = zf::Path::cat(a0, K2);
      const zf::Path p374 = zf::Path::cat(K3, p373);
      const zf::S s375 = r28(rt, K0, p373, t370, zf::mat(st, zf::uni(zf::base(L7), zf::single(st, p374))));
      const zf::S r372 = s375;
      acc371.add(r372);
    }
    s367 = acc371.done();
  }
  return zf::mat(st, zf::uni(zf::base(s359), zf::base(s367)));
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s376;
  {
    zf::Acc acc380(st);
    for (zf::Arcs it377(st, b0); it377.next();) {
      if (!(it377.label == 1)) continue;
      rt.tick();
      const zf::Label h378 = it377.label;
      const zf::S t379 = it377.target;
      const zf::Path p382 = zf::Path::cat(a0, K1);
      const zf::S s383 = r17(rt, p382, t379);
      const zf::S r381 = s383;
      acc380.add(r381);
    }
    s376 = acc380.done();
  }
  zf::S s384;
  {
    zf::Acc acc388(st);
    for (zf::Arcs it385(st, b0); it385.next();) {
      if (!(it385.label == 2)) continue;
      rt.tick();
      const zf::Label h386 = it385.label;
      const zf::S t387 = it385.target;
      const zf::Path p390 = zf::Path::cat(a0, K2);
      const zf::Path p391 = zf::Path::cat(K4, p390);
      const zf::S s392 = r29(rt, K0, p390, t387, zf::mat(st, zf::uni(zf::base(L8), zf::single(st, p391))));
      const zf::S r389 = s392;
      acc388.add(r389);
    }
    s384 = acc388.done();
  }
  return zf::mat(st, zf::uni(zf::base(s376), zf::base(s384)));
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s393;
  {
    zf::Acc acc397(st);
    for (zf::Arcs it394(st, b0); it394.next();) {
      if (!(it394.label == 1)) continue;
      rt.tick();
      const zf::Label h395 = it394.label;
      const zf::S t396 = it394.target;
      const zf::Path p399 = zf::Path::cat(a0, K1);
      const zf::S s400 = r18(rt, p399, t396);
      const zf::S r398 = s400;
      acc397.add(r398);
    }
    s393 = acc397.done();
  }
  zf::S s401;
  {
    zf::Acc acc405(st);
    for (zf::Arcs it402(st, b0); it402.next();) {
      if (!(it402.label == 2)) continue;
      rt.tick();
      const zf::Label h403 = it402.label;
      const zf::S t404 = it402.target;
      const zf::Path p407 = zf::Path::cat(a0, K2);
      const zf::Path p408 = zf::Path::cat(K4, p407);
      const zf::S s409 = r30(rt, K0, p407, t404, zf::mat(st, zf::uni(zf::base(L9), zf::single(st, p408))));
      const zf::S r406 = s409;
      acc405.add(r406);
    }
    s401 = acc405.done();
  }
  return zf::mat(st, zf::uni(zf::base(s393), zf::base(s401)));
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s410;
  {
    zf::Acc acc414(st);
    for (zf::Arcs it411(st, b0); it411.next();) {
      if (!(it411.label == 1)) continue;
      rt.tick();
      const zf::Label h412 = it411.label;
      const zf::S t413 = it411.target;
      const zf::Path p416 = zf::Path::cat(a0, K1);
      const zf::S s417 = r19(rt, p416, t413);
      const zf::S r415 = s417;
      acc414.add(r415);
    }
    s410 = acc414.done();
  }
  zf::S s418;
  {
    zf::Acc acc422(st);
    for (zf::Arcs it419(st, b0); it419.next();) {
      if (!(it419.label == 2)) continue;
      rt.tick();
      const zf::Label h420 = it419.label;
      const zf::S t421 = it419.target;
      const zf::Path p424 = zf::Path::cat(a0, K2);
      const zf::Path p425 = zf::Path::cat(K4, p424);
      const zf::S s426 = r31(rt, K0, p424, t421, zf::mat(st, zf::uni(zf::base(L10), zf::single(st, p425))));
      const zf::S r423 = s426;
      acc422.add(r423);
    }
    s418 = acc422.done();
  }
  return zf::mat(st, zf::uni(zf::base(s410), zf::base(s418)));
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s427;
  {
    zf::Acc acc431(st);
    for (zf::Arcs it428(st, b0); it428.next();) {
      if (!(it428.label == 1)) continue;
      rt.tick();
      const zf::Label h429 = it428.label;
      const zf::S t430 = it428.target;
      const zf::Path p433 = zf::Path::cat(a0, K1);
      const zf::S s434 = r20(rt, p433, a1, t430, b1);
      const zf::S r432 = s434;
      acc431.add(r432);
    }
    s427 = acc431.done();
  }
  const zf::Path p435 = zf::Path::cat(a0, K2);
  const zf::S s436 = r32(rt, K0, p435, b1);
  zf::S s437;
  {
    zf::Acc acc441(st);
    for (zf::Arcs it438(st, b0); it438.next();) {
      if (!(it438.label == 2)) continue;
      rt.tick();
      const zf::Label h439 = it438.label;
      const zf::S t440 = it438.target;
      const zf::S r442 = t440;
      acc441.add(r442);
    }
    s437 = acc441.done();
  }
  return zf::mat(st, zf::uni(zf::base(s427), zf::cat(zf::base(s436), s437)));
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s443;
  {
    zf::Acc acc447(st);
    for (zf::Arcs it444(st, b0); it444.next();) {
      if (!(it444.label == 1)) continue;
      rt.tick();
      const zf::Label h445 = it444.label;
      const zf::S t446 = it444.target;
      const zf::Path p449 = zf::Path::cat(a0, K1);
      const zf::S s450 = r21(rt, p449, a1, t446, b1);
      const zf::S r448 = s450;
      acc447.add(r448);
    }
    s443 = acc447.done();
  }
  zf::S s451;
  {
    zf::Acc acc455(st);
    for (zf::Arcs it452(st, b0); it452.next();) {
      if (!(it452.label == 2)) continue;
      rt.tick();
      const zf::Label h453 = it452.label;
      const zf::S t454 = it452.target;
      const zf::Path p457 = zf::Path::cat(a0, K2);
      const zf::Path p458 = zf::Path::cat(a1, p457);
      const zf::Path p459 = zf::Path::cat(p458, a1);
      const zf::S s460 = st.unwrap(b1, p459);
      const zf::S s461 = st.unwrap(t454, K3);
      const zf::S s462 = st.unwrap(t454, K5);
      const zf::S s463 = st.unwrap(t454, K6);
      const zf::S s464 = st.unwrap(t454, K4);
      const zf::S s465 = zf::mat(st, zf::cat(zf::base(s464), s461));
      const zf::S s466 = r33(rt, K0, s460, t454, zf::mat(st, zf::cat(zf::cat(zf::base(s461), s462), s463)), zf::mat(st, zf::cat(zf::cat(zf::base(s464), s462), s463)), zf::mat(st, zf::cat(zf::base(s465), s463)), zf::mat(st, zf::cat(zf::base(s465), s462)));
      const zf::S r456 = s466;
      acc455.add(r456);
    }
    s451 = acc455.done();
  }
  return zf::mat(st, zf::uni(zf::base(s443), zf::base(s451)));
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s467;
  {
    zf::Acc acc471(st);
    for (zf::Arcs it468(st, b0); it468.next();) {
      if (!(it468.label == 1)) continue;
      rt.tick();
      const zf::Label h469 = it468.label;
      const zf::S t470 = it468.target;
      const zf::Path p473 = zf::Path::cat(a0, K1);
      const zf::S s474 = r28(rt, p473, a1, t470, b1);
      const zf::S r472 = s474;
      acc471.add(r472);
    }
    s467 = acc471.done();
  }
  zf::S s475;
  {
    zf::Acc acc479(st);
    for (zf::Arcs it476(st, b0); it476.next();) {
      if (!(it476.label == 2)) continue;
      rt.tick();
      const zf::Label h477 = it476.label;
      const zf::S t478 = it476.target;
      const zf::Path p481 = zf::Path::cat(a0, K2);
      const zf::S s482 = r34(rt, p481, a1, t478, b1);
      const zf::S r480 = s482;
      acc479.add(r480);
    }
    s475 = acc479.done();
  }
  return zf::mat(st, zf::uni(zf::base(s467), zf::base(s475)));
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s483;
  {
    zf::Acc acc487(st);
    for (zf::Arcs it484(st, b0); it484.next();) {
      if (!(it484.label == 1)) continue;
      rt.tick();
      const zf::Label h485 = it484.label;
      const zf::S t486 = it484.target;
      const zf::Path p489 = zf::Path::cat(a0, K1);
      const zf::S s490 = r29(rt, p489, a1, t486, b1);
      const zf::S r488 = s490;
      acc487.add(r488);
    }
    s483 = acc487.done();
  }
  zf::S s491;
  {
    zf::Acc acc495(st);
    for (zf::Arcs it492(st, b0); it492.next();) {
      if (!(it492.label == 2)) continue;
      rt.tick();
      const zf::Label h493 = it492.label;
      const zf::S t494 = it492.target;
      const zf::Path p497 = zf::Path::cat(a0, K2);
      const zf::S s498 = r35(rt, p497, a1, t494, b1);
      const zf::S r496 = s498;
      acc495.add(r496);
    }
    s491 = acc495.done();
  }
  return zf::mat(st, zf::uni(zf::base(s483), zf::base(s491)));
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s499;
  {
    zf::Acc acc503(st);
    for (zf::Arcs it500(st, b0); it500.next();) {
      if (!(it500.label == 1)) continue;
      rt.tick();
      const zf::Label h501 = it500.label;
      const zf::S t502 = it500.target;
      const zf::Path p505 = zf::Path::cat(a0, K1);
      const zf::S s506 = r30(rt, p505, a1, t502, b1);
      const zf::S r504 = s506;
      acc503.add(r504);
    }
    s499 = acc503.done();
  }
  zf::S s507;
  {
    zf::Acc acc511(st);
    for (zf::Arcs it508(st, b0); it508.next();) {
      if (!(it508.label == 2)) continue;
      rt.tick();
      const zf::Label h509 = it508.label;
      const zf::S t510 = it508.target;
      const zf::Path p513 = zf::Path::cat(a0, K2);
      const zf::S s514 = r36(rt, p513, a1, t510, b1);
      const zf::S r512 = s514;
      acc511.add(r512);
    }
    s507 = acc511.done();
  }
  return zf::mat(st, zf::uni(zf::base(s499), zf::base(s507)));
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s515;
  {
    zf::Acc acc519(st);
    for (zf::Arcs it516(st, b0); it516.next();) {
      if (!(it516.label == 1)) continue;
      rt.tick();
      const zf::Label h517 = it516.label;
      const zf::S t518 = it516.target;
      const zf::Path p521 = zf::Path::cat(a0, K1);
      const zf::S s522 = r31(rt, p521, a1, t518, b1);
      const zf::S r520 = s522;
      acc519.add(r520);
    }
    s515 = acc519.done();
  }
  zf::S s523;
  {
    zf::Acc acc527(st);
    for (zf::Arcs it524(st, b0); it524.next();) {
      if (!(it524.label == 2)) continue;
      rt.tick();
      const zf::Label h525 = it524.label;
      const zf::S t526 = it524.target;
      const zf::Path p529 = zf::Path::cat(a0, K2);
      const zf::S s530 = r37(rt, p529, a1, t526, b1);
      const zf::S r528 = s530;
      acc527.add(r528);
    }
    s523 = acc527.done();
  }
  return zf::mat(st, zf::uni(zf::base(s515), zf::base(s523)));
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s531;
  {
    zf::Acc acc535(st);
    for (zf::Arcs it532(st, b0); it532.next();) {
      if (!(it532.label == 1)) continue;
      rt.tick();
      const zf::Label h533 = it532.label;
      const zf::S t534 = it532.target;
      const zf::Path p537 = zf::Path::cat(a0, K1);
      const zf::S s538 = r32(rt, p537, a1, t534);
      const zf::S r536 = s538;
      acc535.add(r536);
    }
    s531 = acc535.done();
  }
  zf::S s539;
  {
    zf::Acc acc543(st);
    for (zf::Arcs it540(st, b0); it540.next();) {
      if (!(it540.label == 2)) continue;
      rt.tick();
      const zf::Label h541 = it540.label;
      const zf::S t542 = it540.target;
      const zf::Path p545 = zf::Path::cat(a0, K2);
      const zf::S s546 = r38(rt, p545, a1, t542);
      const zf::S r544 = s546;
      acc543.add(r544);
    }
    s539 = acc543.done();
  }
  return zf::mat(st, zf::uni(zf::base(s531), zf::base(s539)));
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s547;
  {
    zf::Acc acc551(st);
    for (zf::Arcs it548(st, b0); it548.next();) {
      if (!(it548.label == 1)) continue;
      rt.tick();
      const zf::Label h549 = it548.label;
      const zf::S t550 = it548.target;
      const zf::Path p553 = zf::Path::cat(a0, K1);
      const zf::S s554 = r33(rt, p553, t550, b1, b2, b3, b4, b5);
      const zf::S r552 = s554;
      acc551.add(r552);
    }
    s547 = acc551.done();
  }
  zf::S s555;
  {
    zf::Acc acc559(st);
    for (zf::Arcs it556(st, b0); it556.next();) {
      if (!(it556.label == 2)) continue;
      rt.tick();
      const zf::Label h557 = it556.label;
      const zf::S t558 = it556.target;
      const zf::Path p561 = zf::Path::cat(a0, K2);
      const zf::S s562 = r39(rt, p561, t558, b1, b2, b3, b4, b5);
      const zf::S r560 = s562;
      acc559.add(r560);
    }
    s555 = acc559.done();
  }
  return zf::mat(st, zf::uni(zf::base(s547), zf::base(s555)));
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s563;
  {
    zf::Acc acc567(st);
    for (zf::Arcs it564(st, b0); it564.next();) {
      if (!(it564.label == 1)) continue;
      rt.tick();
      const zf::Label h565 = it564.label;
      const zf::S t566 = it564.target;
      const zf::Path p569 = zf::Path::cat(a0, K1);
      const zf::S s570 = r28(rt, p569, a1, t566, b1);
      const zf::S r568 = s570;
      acc567.add(r568);
    }
    s563 = acc567.done();
  }
  zf::S s571;
  {
    zf::Acc acc575(st);
    for (zf::Arcs it572(st, b0); it572.next();) {
      if (!(it572.label == 2)) continue;
      rt.tick();
      const zf::Label h573 = it572.label;
      const zf::S t574 = it572.target;
      const zf::S s577 = r40(rt, K0, t574);
      zf::S s578 = zf::kEmpty;
      if (zf::has_groups(st, t574)) {
        const zf::Path p579 = zf::Path::cat(a0, K2);
        const zf::Path p580 = zf::Path::cat(K5, p579);
        s578 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p580)));
      }
      const zf::S r576 = zf::mat(st, zf::uni(zf::base(s577), zf::base(s578)));
      acc575.add(r576);
    }
    s571 = acc575.done();
  }
  return zf::mat(st, zf::uni(zf::base(s563), zf::base(s571)));
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s581;
  {
    zf::Acc acc585(st);
    for (zf::Arcs it582(st, b0); it582.next();) {
      if (!(it582.label == 1)) continue;
      rt.tick();
      const zf::Label h583 = it582.label;
      const zf::S t584 = it582.target;
      const zf::Path p587 = zf::Path::cat(a0, K1);
      const zf::S s588 = r29(rt, p587, a1, t584, b1);
      const zf::S r586 = s588;
      acc585.add(r586);
    }
    s581 = acc585.done();
  }
  zf::S s589;
  {
    zf::Acc acc593(st);
    for (zf::Arcs it590(st, b0); it590.next();) {
      if (!(it590.label == 2)) continue;
      rt.tick();
      const zf::Label h591 = it590.label;
      const zf::S t592 = it590.target;
      const zf::S s595 = r41(rt, K0, t592);
      zf::S s596 = zf::kEmpty;
      if (zf::has_groups(st, t592)) {
        const zf::Path p597 = zf::Path::cat(a0, K2);
        const zf::Path p598 = zf::Path::cat(K5, p597);
        s596 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p598)));
      }
      const zf::S r594 = zf::mat(st, zf::uni(zf::base(s595), zf::base(s596)));
      acc593.add(r594);
    }
    s589 = acc593.done();
  }
  return zf::mat(st, zf::uni(zf::base(s581), zf::base(s589)));
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s599;
  {
    zf::Acc acc603(st);
    for (zf::Arcs it600(st, b0); it600.next();) {
      if (!(it600.label == 1)) continue;
      rt.tick();
      const zf::Label h601 = it600.label;
      const zf::S t602 = it600.target;
      const zf::Path p605 = zf::Path::cat(a0, K1);
      const zf::S s606 = r30(rt, p605, a1, t602, b1);
      const zf::S r604 = s606;
      acc603.add(r604);
    }
    s599 = acc603.done();
  }
  zf::S s607;
  {
    zf::Acc acc611(st);
    for (zf::Arcs it608(st, b0); it608.next();) {
      if (!(it608.label == 2)) continue;
      rt.tick();
      const zf::Label h609 = it608.label;
      const zf::S t610 = it608.target;
      const zf::S s613 = r42(rt, K0, t610);
      zf::S s614 = zf::kEmpty;
      if (zf::has_groups(st, t610)) {
        const zf::Path p615 = zf::Path::cat(a0, K2);
        const zf::Path p616 = zf::Path::cat(K3, p615);
        s614 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p616)));
      }
      const zf::S r612 = zf::mat(st, zf::uni(zf::base(s613), zf::base(s614)));
      acc611.add(r612);
    }
    s607 = acc611.done();
  }
  return zf::mat(st, zf::uni(zf::base(s599), zf::base(s607)));
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s617;
  {
    zf::Acc acc621(st);
    for (zf::Arcs it618(st, b0); it618.next();) {
      if (!(it618.label == 1)) continue;
      rt.tick();
      const zf::Label h619 = it618.label;
      const zf::S t620 = it618.target;
      const zf::Path p623 = zf::Path::cat(a0, K1);
      const zf::S s624 = r31(rt, p623, a1, t620, b1);
      const zf::S r622 = s624;
      acc621.add(r622);
    }
    s617 = acc621.done();
  }
  zf::S s625;
  {
    zf::Acc acc629(st);
    for (zf::Arcs it626(st, b0); it626.next();) {
      if (!(it626.label == 2)) continue;
      rt.tick();
      const zf::Label h627 = it626.label;
      const zf::S t628 = it626.target;
      const zf::S s631 = r43(rt, K0, t628);
      zf::S s632 = zf::kEmpty;
      if (zf::has_groups(st, t628)) {
        const zf::Path p633 = zf::Path::cat(a0, K2);
        const zf::Path p634 = zf::Path::cat(K3, p633);
        s632 = zf::mat(st, zf::uni(zf::base(b1), zf::single(st, p634)));
      }
      const zf::S r630 = zf::mat(st, zf::uni(zf::base(s631), zf::base(s632)));
      acc629.add(r630);
    }
    s625 = acc629.done();
  }
  return zf::mat(st, zf::uni(zf::base(s617), zf::base(s625)));
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s635;
  {
    zf::Acc acc639(st);
    for (zf::Arcs it636(st, b0); it636.next();) {
      if (!(it636.label == 1)) continue;
      rt.tick();
      const zf::Label h637 = it636.label;
      const zf::S t638 = it636.target;
      const zf::Path p641 = zf::Path::cat(a0, K1);
      const zf::S s642 = r32(rt, p641, a1, t638);
      const zf::S r640 = s642;
      acc639.add(r640);
    }
    s635 = acc639.done();
  }
  zf::S s643;
  {
    zf::Acc acc647(st);
    for (zf::Arcs it644(st, b0); it644.next();) {
      if (!(it644.label == 2)) continue;
      rt.tick();
      const zf::Label h645 = it644.label;
      const zf::S t646 = it644.target;
      const zf::S s649 = st.unwrap(t646, a1);
      const zf::Path p650 = zf::Path::cat(a0, K2);
      const zf::S r648 = zf::mat(st, zf::wrap(zf::base(s649), p650));
      acc647.add(r648);
    }
    s643 = acc647.done();
  }
  return zf::mat(st, zf::uni(zf::base(s635), zf::base(s643)));
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s651;
  {
    zf::Acc acc655(st);
    for (zf::Arcs it652(st, b0); it652.next();) {
      if (!(it652.label == 1)) continue;
      rt.tick();
      const zf::Label h653 = it652.label;
      const zf::S t654 = it652.target;
      const zf::Path p657 = zf::Path::cat(a0, K1);
      const zf::S s658 = r33(rt, p657, t654, b1, b2, b3, b4, b5);
      const zf::S r656 = s658;
      acc655.add(r656);
    }
    s651 = acc655.done();
  }
  zf::S s659 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p660 = zf::Path::cat(a0, K2);
    const zf::S s661 = zf::mat(st, zf::single(st, p660));
    s659 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s661), zf::base(L1)), b2)), zf::mat(st, zf::cat(zf::inter(zf::base(s661), zf::base(L2)), b3)), zf::mat(st, zf::cat(zf::inter(zf::base(s661), zf::base(L3)), b4)), zf::mat(st, zf::cat(zf::inter(zf::base(s661), zf::base(L4)), b5))}));
  }
  return zf::mat(st, zf::uni(zf::base(s651), zf::base(s659)));
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s662;
  {
    zf::Acc acc666(st);
    for (zf::Arcs it663(st, b0); it663.next();) {
      if (!(it663.label == 1)) continue;
      rt.tick();
      const zf::Label h664 = it663.label;
      const zf::S t665 = it663.target;
      const zf::Path p668 = zf::Path::cat(a0, K1);
      const zf::S s669 = r40(rt, p668, t665);
      const zf::S r667 = s669;
      acc666.add(r667);
    }
    s662 = acc666.done();
  }
  zf::S s670;
  {
    zf::Acc acc674(st);
    for (zf::Arcs it671(st, b0); it671.next();) {
      if (!(it671.label == 2)) continue;
      rt.tick();
      const zf::Label h672 = it671.label;
      const zf::S t673 = it671.target;
      const zf::Path p676 = zf::Path::cat(a0, K2);
      const zf::S s677 = r44(rt, p676, t673);
      const zf::S r675 = s677;
      acc674.add(r675);
    }
    s670 = acc674.done();
  }
  return zf::mat(st, zf::uni(zf::base(s662), zf::base(s670)));
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s678;
  {
    zf::Acc acc682(st);
    for (zf::Arcs it679(st, b0); it679.next();) {
      if (!(it679.label == 1)) continue;
      rt.tick();
      const zf::Label h680 = it679.label;
      const zf::S t681 = it679.target;
      const zf::Path p684 = zf::Path::cat(a0, K1);
      const zf::S s685 = r41(rt, p684, t681);
      const zf::S r683 = s685;
      acc682.add(r683);
    }
    s678 = acc682.done();
  }
  zf::S s686;
  {
    zf::Acc acc690(st);
    for (zf::Arcs it687(st, b0); it687.next();) {
      if (!(it687.label == 2)) continue;
      rt.tick();
      const zf::Label h688 = it687.label;
      const zf::S t689 = it687.target;
      const zf::Path p692 = zf::Path::cat(a0, K2);
      const zf::S s693 = r45(rt, p692, t689);
      const zf::S r691 = s693;
      acc690.add(r691);
    }
    s686 = acc690.done();
  }
  return zf::mat(st, zf::uni(zf::base(s678), zf::base(s686)));
}
static zf::S r42(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s694;
  {
    zf::Acc acc698(st);
    for (zf::Arcs it695(st, b0); it695.next();) {
      if (!(it695.label == 1)) continue;
      rt.tick();
      const zf::Label h696 = it695.label;
      const zf::S t697 = it695.target;
      const zf::Path p700 = zf::Path::cat(a0, K1);
      const zf::S s701 = r42(rt, p700, t697);
      const zf::S r699 = s701;
      acc698.add(r699);
    }
    s694 = acc698.done();
  }
  zf::S s702;
  {
    zf::Acc acc706(st);
    for (zf::Arcs it703(st, b0); it703.next();) {
      if (!(it703.label == 2)) continue;
      rt.tick();
      const zf::Label h704 = it703.label;
      const zf::S t705 = it703.target;
      const zf::Path p708 = zf::Path::cat(a0, K2);
      const zf::S s709 = r46(rt, p708, t705);
      const zf::S r707 = s709;
      acc706.add(r707);
    }
    s702 = acc706.done();
  }
  return zf::mat(st, zf::uni(zf::base(s694), zf::base(s702)));
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s710;
  {
    zf::Acc acc714(st);
    for (zf::Arcs it711(st, b0); it711.next();) {
      if (!(it711.label == 1)) continue;
      rt.tick();
      const zf::Label h712 = it711.label;
      const zf::S t713 = it711.target;
      const zf::Path p716 = zf::Path::cat(a0, K1);
      const zf::S s717 = r43(rt, p716, t713);
      const zf::S r715 = s717;
      acc714.add(r715);
    }
    s710 = acc714.done();
  }
  zf::S s718;
  {
    zf::Acc acc722(st);
    for (zf::Arcs it719(st, b0); it719.next();) {
      if (!(it719.label == 2)) continue;
      rt.tick();
      const zf::Label h720 = it719.label;
      const zf::S t721 = it719.target;
      const zf::Path p724 = zf::Path::cat(a0, K2);
      const zf::S s725 = r47(rt, p724, t721);
      const zf::S r723 = s725;
      acc722.add(r723);
    }
    s718 = acc722.done();
  }
  return zf::mat(st, zf::uni(zf::base(s710), zf::base(s718)));
}
static zf::S r44(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s726;
  {
    zf::Acc acc730(st);
    for (zf::Arcs it727(st, b0); it727.next();) {
      if (!(it727.label == 1)) continue;
      rt.tick();
      const zf::Label h728 = it727.label;
      const zf::S t729 = it727.target;
      const zf::Path p732 = zf::Path::cat(a0, K1);
      const zf::S s733 = r40(rt, p732, t729);
      const zf::S r731 = s733;
      acc730.add(r731);
    }
    s726 = acc730.done();
  }
  zf::S s734 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p735 = zf::Path::cat(a0, K2);
    const zf::Path p736 = zf::Path::cat(K6, p735);
    s734 = zf::mat(st, zf::single(st, p736));
  }
  return zf::mat(st, zf::uni(zf::base(s726), zf::base(s734)));
}
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s737;
  {
    zf::Acc acc741(st);
    for (zf::Arcs it738(st, b0); it738.next();) {
      if (!(it738.label == 1)) continue;
      rt.tick();
      const zf::Label h739 = it738.label;
      const zf::S t740 = it738.target;
      const zf::Path p743 = zf::Path::cat(a0, K1);
      const zf::S s744 = r41(rt, p743, t740);
      const zf::S r742 = s744;
      acc741.add(r742);
    }
    s737 = acc741.done();
  }
  zf::S s745 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p746 = zf::Path::cat(a0, K2);
    const zf::Path p747 = zf::Path::cat(K6, p746);
    s745 = zf::mat(st, zf::single(st, p747));
  }
  return zf::mat(st, zf::uni(zf::base(s737), zf::base(s745)));
}
static zf::S r46(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s748;
  {
    zf::Acc acc752(st);
    for (zf::Arcs it749(st, b0); it749.next();) {
      if (!(it749.label == 1)) continue;
      rt.tick();
      const zf::Label h750 = it749.label;
      const zf::S t751 = it749.target;
      const zf::Path p754 = zf::Path::cat(a0, K1);
      const zf::S s755 = r42(rt, p754, t751);
      const zf::S r753 = s755;
      acc752.add(r753);
    }
    s748 = acc752.done();
  }
  zf::S s756 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p757 = zf::Path::cat(a0, K2);
    const zf::Path p758 = zf::Path::cat(K6, p757);
    s756 = zf::mat(st, zf::single(st, p758));
  }
  return zf::mat(st, zf::uni(zf::base(s748), zf::base(s756)));
}
static zf::S r47(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s759;
  {
    zf::Acc acc763(st);
    for (zf::Arcs it760(st, b0); it760.next();) {
      if (!(it760.label == 1)) continue;
      rt.tick();
      const zf::Label h761 = it760.label;
      const zf::S t762 = it760.target;
      const zf::Path p765 = zf::Path::cat(a0, K1);
      const zf::S s766 = r43(rt, p765, t762);
      const zf::S r764 = s766;
      acc763.add(r764);
    }
    s759 = acc763.done();
  }
  zf::S s767 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p768 = zf::Path::cat(a0, K2);
    const zf::Path p769 = zf::Path::cat(K5, p768);
    s767 = zf::mat(st, zf::single(st, p769));
  }
  return zf::mat(st, zf::uni(zf::base(s759), zf::base(s767)));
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
  {"82a6ba144a2379302034", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
