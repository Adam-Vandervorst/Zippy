// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 7214e716fded31de0b86
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1};
static const zf::Path K1{};
static const zf::Path K2{1, 2, 1, 1, 2, 2};
static const zf::Path K3{1, 2, 1, 2, 2};
static const zf::Path K4{1, 2, 2};
static const zf::Path K5{2, 1};
static const zf::Path K6{2, 2};
static const zf::Path K7{1, 1, 2, 2};
static const zf::Path K8{2, 1, 2, 2};
static const zf::Path K9{1, 2, 1};
static const zf::Path K10{2, 1, 1, 2, 2};
static const zf::Path K11{1};
static const zf::Label L0d[] = {1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2};
static const uint32_t L0e[] = {18};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2};
static const uint32_t L1e[] = {16, 32, 46, 60, 76, 92, 106, 120, 134, 148, 160, 172, 186, 200, 212, 224};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 2, 2};
static const uint32_t L2e[] = {3};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {2, 1, 1, 2, 2};
static const uint32_t L3e[] = {5};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {2, 1, 2, 2};
static const uint32_t L4e[] = {4};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {2, 2};
static const uint32_t L5e[] = {2};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1};
static const uint32_t L6e[] = {1};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {2};
static const uint32_t L7e[] = {1};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2};
static const uint32_t L8e[] = {6, 16, 24, 28};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {0};
static const uint32_t L9e[] = {0};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {1, 2, 1, 1, 2, 2};
static const uint32_t L10e[] = {6};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {1, 2, 1, 2, 2};
static const uint32_t L11e[] = {5};
static zf::S L11 = zf::kEmpty;
static const zf::Label L12d[] = {2, 2, 1, 2, 1, 1, 2, 2};
static const uint32_t L12e[] = {8};
static zf::S L12 = zf::kEmpty;
static const zf::Label L13d[] = {2, 2, 1, 2, 1, 2, 2};
static const uint32_t L13e[] = {7};
static zf::S L13 = zf::kEmpty;
static const zf::Label L14d[] = {2, 2, 1, 2, 2};
static const uint32_t L14e[] = {5};
static zf::S L14 = zf::kEmpty;
static const zf::Label L15d[] = {2, 2, 2, 2};
static const uint32_t L15e[] = {4};
static zf::S L15 = zf::kEmpty;
static const zf::Label L16d[] = {1, 2, 2, 1, 2, 1, 2, 2};
static const uint32_t L16e[] = {8};
static zf::S L16 = zf::kEmpty;
static const zf::Label L17d[] = {2, 1, 1, 2, 2, 1, 2, 1, 2, 2};
static const uint32_t L17e[] = {10};
static zf::S L17 = zf::kEmpty;
static const zf::Label L18d[] = {2, 1, 2, 2, 1, 2, 1, 2, 2};
static const uint32_t L18e[] = {9};
static zf::S L18 = zf::kEmpty;
static const zf::Label L19d[] = {2, 1, 2, 2, 1, 2, 1, 1, 2, 2};
static const uint32_t L19e[] = {10};
static zf::S L19 = zf::kEmpty;
static const zf::Label L20d[] = {2, 1, 2, 2, 1, 2, 2};
static const uint32_t L20e[] = {7};
static zf::S L20 = zf::kEmpty;
static const zf::Label L21d[] = {2, 1, 2, 2, 2, 2};
static const uint32_t L21e[] = {6};
static zf::S L21 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r10(zf::Rt& rt, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r42(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s92;
  {
    zf::Acc acc96(st);
    for (zf::Arcs it93(st, b0); it93.next();) {
      if (!(it93.label == 1)) continue;
      rt.tick();
      const zf::Label h94 = it93.label;
      const zf::S t95 = it93.target;
      zf::S s98;
      {
        zf::Acc acc102(st);
        for (zf::Arcs it99(st, t95); it99.next();) {
          if (!(it99.label == 1)) continue;
          rt.tick();
          const zf::Label h100 = it99.label;
          const zf::S t101 = it99.target;
          const zf::Path p104 = zf::Path::cat(a0, K0);
          const zf::S s105 = r3(rt, p104, t101);
          const zf::S r103 = s105;
          acc102.add(r103);
        }
        s98 = acc102.done();
      }
      zf::S s106;
      {
        zf::Acc acc110(st);
        for (zf::Arcs it107(st, t95); it107.next();) {
          if (!(it107.label == 2)) continue;
          rt.tick();
          const zf::Label h108 = it107.label;
          const zf::S t109 = it107.target;
          zf::S s112;
          {
            zf::Acc acc116(st);
            for (zf::Arcs it113(st, t109); it113.next();) {
              if (!(it113.label == 1)) continue;
              rt.tick();
              const zf::Label h114 = it113.label;
              const zf::S t115 = it113.target;
              zf::S s118;
              {
                zf::Acc acc122(st);
                for (zf::Arcs it119(st, t115); it119.next();) {
                  if (!(it119.label == 1)) continue;
                  rt.tick();
                  const zf::Label h120 = it119.label;
                  const zf::S t121 = it119.target;
                  zf::S s124;
                  {
                    zf::Acc acc128(st);
                    for (zf::Arcs it125(st, t121); it125.next();) {
                      if (!(it125.label == 2)) continue;
                      rt.tick();
                      const zf::Label h126 = it125.label;
                      const zf::S t127 = it125.target;
                      zf::S s130;
                      {
                        zf::Acc acc134(st);
                        for (zf::Arcs it131(st, t127); it131.next();) {
                          if (!(it131.label == 2)) continue;
                          rt.tick();
                          const zf::Label h132 = it131.label;
                          const zf::S t133 = it131.target;
                          const zf::Path p136 = zf::Path::cat(a0, K2);
                          const zf::S s137 = r4(rt, p136, t133);
                          const zf::S r135 = s137;
                          acc134.add(r135);
                        }
                        s130 = acc134.done();
                      }
                      const zf::S r129 = s130;
                      acc128.add(r129);
                    }
                    s124 = acc128.done();
                  }
                  const zf::S r123 = s124;
                  acc122.add(r123);
                }
                s118 = acc122.done();
              }
              zf::S s138;
              {
                zf::Acc acc142(st);
                for (zf::Arcs it139(st, t115); it139.next();) {
                  if (!(it139.label == 2)) continue;
                  rt.tick();
                  const zf::Label h140 = it139.label;
                  const zf::S t141 = it139.target;
                  zf::S s144;
                  {
                    zf::Acc acc148(st);
                    for (zf::Arcs it145(st, t141); it145.next();) {
                      if (!(it145.label == 2)) continue;
                      rt.tick();
                      const zf::Label h146 = it145.label;
                      const zf::S t147 = it145.target;
                      const zf::Path p150 = zf::Path::cat(a0, K3);
                      const zf::S s151 = r4(rt, p150, t147);
                      const zf::S r149 = s151;
                      acc148.add(r149);
                    }
                    s144 = acc148.done();
                  }
                  const zf::S r143 = s144;
                  acc142.add(r143);
                }
                s138 = acc142.done();
              }
              const zf::S r117 = zf::mat(st, zf::uni(zf::base(s118), zf::base(s138)));
              acc116.add(r117);
            }
            s112 = acc116.done();
          }
          zf::S s152;
          {
            zf::Acc acc156(st);
            for (zf::Arcs it153(st, t109); it153.next();) {
              if (!(it153.label == 2)) continue;
              rt.tick();
              const zf::Label h154 = it153.label;
              const zf::S t155 = it153.target;
              const zf::Path p158 = zf::Path::cat(a0, K4);
              const zf::S s159 = r4(rt, p158, t155);
              const zf::S r157 = s159;
              acc156.add(r157);
            }
            s152 = acc156.done();
          }
          const zf::S r111 = zf::mat(st, zf::uni(zf::base(s112), zf::base(s152)));
          acc110.add(r111);
        }
        s106 = acc110.done();
      }
      const zf::S r97 = zf::mat(st, zf::uni(zf::base(s98), zf::base(s106)));
      acc96.add(r97);
    }
    s92 = acc96.done();
  }
  zf::S s160;
  {
    zf::Acc acc164(st);
    for (zf::Arcs it161(st, b0); it161.next();) {
      if (!(it161.label == 2)) continue;
      rt.tick();
      const zf::Label h162 = it161.label;
      const zf::S t163 = it161.target;
      zf::S s166;
      {
        zf::Acc acc170(st);
        for (zf::Arcs it167(st, t163); it167.next();) {
          if (!(it167.label == 1)) continue;
          rt.tick();
          const zf::Label h168 = it167.label;
          const zf::S t169 = it167.target;
          const zf::Path p172 = zf::Path::cat(a0, K5);
          const zf::S s173 = r3(rt, p172, t169);
          const zf::S r171 = s173;
          acc170.add(r171);
        }
        s166 = acc170.done();
      }
      zf::S s174;
      {
        zf::Acc acc178(st);
        for (zf::Arcs it175(st, t163); it175.next();) {
          if (!(it175.label == 2)) continue;
          rt.tick();
          const zf::Label h176 = it175.label;
          const zf::S t177 = it175.target;
          const zf::Path p180 = zf::Path::cat(a0, K6);
          const zf::S s181 = r4(rt, p180, t177);
          const zf::S r179 = s181;
          acc178.add(r179);
        }
        s174 = acc178.done();
      }
      const zf::S r165 = zf::mat(st, zf::uni(zf::base(s166), zf::base(s174)));
      acc164.add(r165);
    }
    s160 = acc164.done();
  }
  return zf::mat(st, zf::uni(zf::base(s92), zf::base(s160)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s182;
  {
    zf::Acc acc186(st);
    for (zf::Arcs it183(st, b0); it183.next();) {
      if (!(it183.label == 1)) continue;
      rt.tick();
      const zf::Label h184 = it183.label;
      const zf::S t185 = it183.target;
      zf::S s188;
      {
        zf::Acc acc192(st);
        for (zf::Arcs it189(st, t185); it189.next();) {
          if (!(it189.label == 1)) continue;
          rt.tick();
          const zf::Label h190 = it189.label;
          const zf::S t191 = it189.target;
          zf::S s194;
          {
            zf::Acc acc198(st);
            for (zf::Arcs it195(st, t191); it195.next();) {
              if (!(it195.label == 2)) continue;
              rt.tick();
              const zf::Label h196 = it195.label;
              const zf::S t197 = it195.target;
              zf::S s200;
              {
                zf::Acc acc204(st);
                for (zf::Arcs it201(st, t197); it201.next();) {
                  if (!(it201.label == 2)) continue;
                  rt.tick();
                  const zf::Label h202 = it201.label;
                  const zf::S t203 = it201.target;
                  const zf::Path p206 = zf::Path::cat(a0, K7);
                  const zf::S s207 = r2(rt, p206, t203, b1);
                  const zf::S r205 = s207;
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
      zf::S s208;
      {
        zf::Acc acc212(st);
        for (zf::Arcs it209(st, t185); it209.next();) {
          if (!(it209.label == 2)) continue;
          rt.tick();
          const zf::Label h210 = it209.label;
          const zf::S t211 = it209.target;
          zf::S s214;
          {
            zf::Acc acc218(st);
            for (zf::Arcs it215(st, t211); it215.next();) {
              if (!(it215.label == 2)) continue;
              rt.tick();
              const zf::Label h216 = it215.label;
              const zf::S t217 = it215.target;
              const zf::Path p220 = zf::Path::cat(a0, K4);
              const zf::S s221 = r2(rt, p220, t217, b1);
              const zf::S r219 = s221;
              acc218.add(r219);
            }
            s214 = acc218.done();
          }
          const zf::S r213 = s214;
          acc212.add(r213);
        }
        s208 = acc212.done();
      }
      const zf::S r187 = zf::mat(st, zf::uni(zf::base(s188), zf::base(s208)));
      acc186.add(r187);
    }
    s182 = acc186.done();
  }
  zf::S s222;
  {
    zf::Acc acc226(st);
    for (zf::Arcs it223(st, b0); it223.next();) {
      if (!(it223.label == 2)) continue;
      rt.tick();
      const zf::Label h224 = it223.label;
      const zf::S t225 = it223.target;
      zf::S s228;
      {
        zf::Acc acc232(st);
        for (zf::Arcs it229(st, t225); it229.next();) {
          if (!(it229.label == 1)) continue;
          rt.tick();
          const zf::Label h230 = it229.label;
          const zf::S t231 = it229.target;
          zf::S s234;
          {
            zf::Acc acc238(st);
            for (zf::Arcs it235(st, t231); it235.next();) {
              if (!(it235.label == 2)) continue;
              rt.tick();
              const zf::Label h236 = it235.label;
              const zf::S t237 = it235.target;
              zf::S s240;
              {
                zf::Acc acc244(st);
                for (zf::Arcs it241(st, t237); it241.next();) {
                  if (!(it241.label == 2)) continue;
                  rt.tick();
                  const zf::Label h242 = it241.label;
                  const zf::S t243 = it241.target;
                  const zf::Path p246 = zf::Path::cat(a0, K8);
                  const zf::S s247 = r2(rt, p246, t243, b1);
                  const zf::S r245 = s247;
                  acc244.add(r245);
                }
                s240 = acc244.done();
              }
              const zf::S r239 = s240;
              acc238.add(r239);
            }
            s234 = acc238.done();
          }
          const zf::S r233 = s234;
          acc232.add(r233);
        }
        s228 = acc232.done();
      }
      zf::S s248;
      {
        zf::Acc acc252(st);
        for (zf::Arcs it249(st, t225); it249.next();) {
          if (!(it249.label == 2)) continue;
          rt.tick();
          const zf::Label h250 = it249.label;
          const zf::S t251 = it249.target;
          const zf::Path p254 = zf::Path::cat(a0, K6);
          const zf::S s255 = r2(rt, p254, t251, b1);
          const zf::S r253 = s255;
          acc252.add(r253);
        }
        s248 = acc252.done();
      }
      const zf::S r227 = zf::mat(st, zf::uni(zf::base(s228), zf::base(s248)));
      acc226.add(r227);
    }
    s222 = acc226.done();
  }
  return zf::mat(st, zf::uni(zf::base(s182), zf::base(s222)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m268 = zf::kUnset;
  auto mk269 = [&]() -> zf::S {
    const zf::S s270 = zf::mat(st, zf::single(st, a0));
    const zf::S s271 = r5(rt, zf::mat(st, zf::inter(zf::base(s270), zf::base(L2))));
    return s271;
  };
  zf::S m272 = zf::kUnset;
  auto mk273 = [&]() -> zf::S {
    const zf::S s274 = zf::mat(st, zf::single(st, a0));
    const zf::S s275 = r5(rt, zf::mat(st, zf::inter(zf::base(s274), zf::base(L3))));
    return s275;
  };
  zf::S m276 = zf::kUnset;
  auto mk277 = [&]() -> zf::S {
    const zf::S s278 = zf::mat(st, zf::single(st, a0));
    const zf::S s279 = r5(rt, zf::mat(st, zf::inter(zf::base(s278), zf::base(L4))));
    return s279;
  };
  zf::S m280 = zf::kUnset;
  auto mk281 = [&]() -> zf::S {
    const zf::S s282 = zf::mat(st, zf::single(st, a0));
    const zf::S s283 = r5(rt, zf::mat(st, zf::inter(zf::base(s282), zf::base(L5))));
    return s283;
  };
  zf::S m284 = zf::kUnset;
  auto mk285 = [&]() -> zf::S {
    const zf::S s286 = st.unwrap(b1, a0);
    const zf::S s287 = zf::mat(st, zf::res(st, zf::base(s286), zf::base(L6)));
    return s287;
  };
  zf::S m288 = zf::kUnset;
  auto mk289 = [&]() -> zf::S {
    const zf::S s290 = st.unwrap(b1, a0);
    const zf::S s291 = zf::mat(st, zf::res(st, zf::base(s290), zf::base(L7)));
    return s291;
  };
  zf::S s256;
  {
    zf::Acc acc260(st);
    for (zf::Arcs it257(st, b0); it257.next();) {
      if (!(it257.label == 1)) continue;
      rt.tick();
      const zf::Label h258 = it257.label;
      const zf::S t259 = it257.target;
      zf::S s262;
      {
        zf::Acc acc266(st);
        for (zf::Arcs it263(st, t259); it263.next();) {
          if (!(it263.label == 1)) continue;
          rt.tick();
          const zf::Label h264 = it263.label;
          const zf::S t265 = it263.target;
          if (m268 == zf::kUnset) m268 = mk269();
          if (m272 == zf::kUnset) m272 = mk273();
          if (m276 == zf::kUnset) m276 = mk277();
          if (m280 == zf::kUnset) m280 = mk281();
          if (m284 == zf::kUnset) m284 = mk285();
          if (m288 == zf::kUnset) m288 = mk289();
          const zf::S s292 = r6(rt, K0, a0, t265, m268, m272, m276, m280, m284, m288, b1);
          const zf::S r267 = s292;
          acc266.add(r267);
        }
        s262 = acc266.done();
      }
      zf::S s293;
      {
        zf::Acc acc297(st);
        for (zf::Arcs it294(st, t259); it294.next();) {
          if (!(it294.label == 2)) continue;
          rt.tick();
          const zf::Label h295 = it294.label;
          const zf::S t296 = it294.target;
          zf::S s299;
          {
            zf::Acc acc303(st);
            for (zf::Arcs it300(st, t296); it300.next();) {
              if (!(it300.label == 1)) continue;
              rt.tick();
              const zf::Label h301 = it300.label;
              const zf::S t302 = it300.target;
              zf::S s305;
              {
                zf::Acc acc309(st);
                for (zf::Arcs it306(st, t302); it306.next();) {
                  if (!(it306.label == 1)) continue;
                  rt.tick();
                  const zf::Label h307 = it306.label;
                  const zf::S t308 = it306.target;
                  zf::S s311;
                  {
                    zf::Acc acc315(st);
                    for (zf::Arcs it312(st, t308); it312.next();) {
                      if (!(it312.label == 2)) continue;
                      rt.tick();
                      const zf::Label h313 = it312.label;
                      const zf::S t314 = it312.target;
                      zf::S s317;
                      {
                        zf::Acc acc321(st);
                        for (zf::Arcs it318(st, t314); it318.next();) {
                          if (!(it318.label == 2)) continue;
                          rt.tick();
                          const zf::Label h319 = it318.label;
                          const zf::S t320 = it318.target;
                          if (m268 == zf::kUnset) m268 = mk269();
                          if (m272 == zf::kUnset) m272 = mk273();
                          if (m276 == zf::kUnset) m276 = mk277();
                          if (m280 == zf::kUnset) m280 = mk281();
                          if (m284 == zf::kUnset) m284 = mk285();
                          if (m288 == zf::kUnset) m288 = mk289();
                          const zf::S s323 = r7(rt, K2, a0, t320, m268, m272, m276, m280, m284, m288, b1);
                          const zf::S r322 = s323;
                          acc321.add(r322);
                        }
                        s317 = acc321.done();
                      }
                      const zf::S r316 = s317;
                      acc315.add(r316);
                    }
                    s311 = acc315.done();
                  }
                  const zf::S r310 = s311;
                  acc309.add(r310);
                }
                s305 = acc309.done();
              }
              zf::S s324;
              {
                zf::Acc acc328(st);
                for (zf::Arcs it325(st, t302); it325.next();) {
                  if (!(it325.label == 2)) continue;
                  rt.tick();
                  const zf::Label h326 = it325.label;
                  const zf::S t327 = it325.target;
                  zf::S s330;
                  {
                    zf::Acc acc334(st);
                    for (zf::Arcs it331(st, t327); it331.next();) {
                      if (!(it331.label == 2)) continue;
                      rt.tick();
                      const zf::Label h332 = it331.label;
                      const zf::S t333 = it331.target;
                      if (m268 == zf::kUnset) m268 = mk269();
                      if (m272 == zf::kUnset) m272 = mk273();
                      if (m276 == zf::kUnset) m276 = mk277();
                      if (m280 == zf::kUnset) m280 = mk281();
                      if (m284 == zf::kUnset) m284 = mk285();
                      if (m288 == zf::kUnset) m288 = mk289();
                      const zf::S s336 = r7(rt, K3, a0, t333, m268, m272, m276, m280, m284, m288, b1);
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
              const zf::S r304 = zf::mat(st, zf::uni(zf::base(s305), zf::base(s324)));
              acc303.add(r304);
            }
            s299 = acc303.done();
          }
          zf::S s337;
          {
            zf::Acc acc341(st);
            for (zf::Arcs it338(st, t296); it338.next();) {
              if (!(it338.label == 2)) continue;
              rt.tick();
              const zf::Label h339 = it338.label;
              const zf::S t340 = it338.target;
              if (m268 == zf::kUnset) m268 = mk269();
              if (m272 == zf::kUnset) m272 = mk273();
              if (m276 == zf::kUnset) m276 = mk277();
              if (m280 == zf::kUnset) m280 = mk281();
              if (m284 == zf::kUnset) m284 = mk285();
              if (m288 == zf::kUnset) m288 = mk289();
              const zf::S s343 = r7(rt, K4, a0, t340, m268, m272, m276, m280, m284, m288, b1);
              const zf::S r342 = s343;
              acc341.add(r342);
            }
            s337 = acc341.done();
          }
          const zf::S r298 = zf::mat(st, zf::uni(zf::base(s299), zf::base(s337)));
          acc297.add(r298);
        }
        s293 = acc297.done();
      }
      const zf::S r261 = zf::mat(st, zf::uni(zf::base(s262), zf::base(s293)));
      acc260.add(r261);
    }
    s256 = acc260.done();
  }
  zf::S s344;
  {
    zf::Acc acc348(st);
    for (zf::Arcs it345(st, b0); it345.next();) {
      if (!(it345.label == 2)) continue;
      rt.tick();
      const zf::Label h346 = it345.label;
      const zf::S t347 = it345.target;
      zf::S s350;
      {
        zf::Acc acc354(st);
        for (zf::Arcs it351(st, t347); it351.next();) {
          if (!(it351.label == 1)) continue;
          rt.tick();
          const zf::Label h352 = it351.label;
          const zf::S t353 = it351.target;
          if (m268 == zf::kUnset) m268 = mk269();
          if (m272 == zf::kUnset) m272 = mk273();
          if (m276 == zf::kUnset) m276 = mk277();
          if (m280 == zf::kUnset) m280 = mk281();
          if (m284 == zf::kUnset) m284 = mk285();
          if (m288 == zf::kUnset) m288 = mk289();
          const zf::S s356 = r6(rt, K5, a0, t353, m268, m272, m276, m280, m284, m288, b1);
          const zf::S r355 = s356;
          acc354.add(r355);
        }
        s350 = acc354.done();
      }
      zf::S s357;
      {
        zf::Acc acc361(st);
        for (zf::Arcs it358(st, t347); it358.next();) {
          if (!(it358.label == 2)) continue;
          rt.tick();
          const zf::Label h359 = it358.label;
          const zf::S t360 = it358.target;
          if (m268 == zf::kUnset) m268 = mk269();
          if (m272 == zf::kUnset) m272 = mk273();
          if (m276 == zf::kUnset) m276 = mk277();
          if (m280 == zf::kUnset) m280 = mk281();
          if (m284 == zf::kUnset) m284 = mk285();
          if (m288 == zf::kUnset) m288 = mk289();
          const zf::S s363 = r7(rt, K6, a0, t360, m268, m272, m276, m280, m284, m288, b1);
          const zf::S r362 = s363;
          acc361.add(r362);
        }
        s357 = acc361.done();
      }
      const zf::S r349 = zf::mat(st, zf::uni(zf::base(s350), zf::base(s357)));
      acc348.add(r349);
    }
    s344 = acc348.done();
  }
  return zf::mat(st, zf::uni(zf::base(s256), zf::base(s344)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s364;
  {
    zf::Acc acc368(st);
    for (zf::Arcs it365(st, b0); it365.next();) {
      if (!(it365.label == 1)) continue;
      rt.tick();
      const zf::Label h366 = it365.label;
      const zf::S t367 = it365.target;
      zf::S s370;
      {
        zf::Acc acc374(st);
        for (zf::Arcs it371(st, t367); it371.next();) {
          if (!(it371.label == 1)) continue;
          rt.tick();
          const zf::Label h372 = it371.label;
          const zf::S t373 = it371.target;
          zf::S s376;
          {
            zf::Acc acc380(st);
            for (zf::Arcs it377(st, t373); it377.next();) {
              if (!(it377.label == 2)) continue;
              rt.tick();
              const zf::Label h378 = it377.label;
              const zf::S t379 = it377.target;
              zf::S s382;
              {
                zf::Acc acc386(st);
                for (zf::Arcs it383(st, t379); it383.next();) {
                  if (!(it383.label == 2)) continue;
                  rt.tick();
                  const zf::Label h384 = it383.label;
                  const zf::S t385 = it383.target;
                  const zf::Path p388 = zf::Path::cat(a0, K7);
                  const zf::S s389 = r4(rt, p388, t385);
                  const zf::S r387 = s389;
                  acc386.add(r387);
                }
                s382 = acc386.done();
              }
              const zf::S r381 = s382;
              acc380.add(r381);
            }
            s376 = acc380.done();
          }
          const zf::S r375 = s376;
          acc374.add(r375);
        }
        s370 = acc374.done();
      }
      zf::S s390;
      {
        zf::Acc acc394(st);
        for (zf::Arcs it391(st, t367); it391.next();) {
          if (!(it391.label == 2)) continue;
          rt.tick();
          const zf::Label h392 = it391.label;
          const zf::S t393 = it391.target;
          zf::S s396;
          {
            zf::Acc acc400(st);
            for (zf::Arcs it397(st, t393); it397.next();) {
              if (!(it397.label == 2)) continue;
              rt.tick();
              const zf::Label h398 = it397.label;
              const zf::S t399 = it397.target;
              const zf::Path p402 = zf::Path::cat(a0, K4);
              const zf::S s403 = r4(rt, p402, t399);
              const zf::S r401 = s403;
              acc400.add(r401);
            }
            s396 = acc400.done();
          }
          const zf::S r395 = s396;
          acc394.add(r395);
        }
        s390 = acc394.done();
      }
      const zf::S r369 = zf::mat(st, zf::uni(zf::base(s370), zf::base(s390)));
      acc368.add(r369);
    }
    s364 = acc368.done();
  }
  zf::S s404;
  {
    zf::Acc acc408(st);
    for (zf::Arcs it405(st, b0); it405.next();) {
      if (!(it405.label == 2)) continue;
      rt.tick();
      const zf::Label h406 = it405.label;
      const zf::S t407 = it405.target;
      zf::S s410;
      {
        zf::Acc acc414(st);
        for (zf::Arcs it411(st, t407); it411.next();) {
          if (!(it411.label == 1)) continue;
          rt.tick();
          const zf::Label h412 = it411.label;
          const zf::S t413 = it411.target;
          zf::S s416;
          {
            zf::Acc acc420(st);
            for (zf::Arcs it417(st, t413); it417.next();) {
              if (!(it417.label == 2)) continue;
              rt.tick();
              const zf::Label h418 = it417.label;
              const zf::S t419 = it417.target;
              zf::S s422;
              {
                zf::Acc acc426(st);
                for (zf::Arcs it423(st, t419); it423.next();) {
                  if (!(it423.label == 2)) continue;
                  rt.tick();
                  const zf::Label h424 = it423.label;
                  const zf::S t425 = it423.target;
                  const zf::Path p428 = zf::Path::cat(a0, K8);
                  const zf::S s429 = r4(rt, p428, t425);
                  const zf::S r427 = s429;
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
      zf::S s430;
      {
        zf::Acc acc434(st);
        for (zf::Arcs it431(st, t407); it431.next();) {
          if (!(it431.label == 2)) continue;
          rt.tick();
          const zf::Label h432 = it431.label;
          const zf::S t433 = it431.target;
          const zf::Path p436 = zf::Path::cat(a0, K6);
          const zf::S s437 = r4(rt, p436, t433);
          const zf::S r435 = s437;
          acc434.add(r435);
        }
        s430 = acc434.done();
      }
      const zf::S r409 = zf::mat(st, zf::uni(zf::base(s410), zf::base(s430)));
      acc408.add(r409);
    }
    s404 = acc408.done();
  }
  return zf::mat(st, zf::uni(zf::base(s364), zf::base(s404)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s438;
  {
    zf::Acc acc442(st);
    for (zf::Arcs it439(st, b0); it439.next();) {
      if (!(it439.label == 1)) continue;
      rt.tick();
      const zf::Label h440 = it439.label;
      const zf::S t441 = it439.target;
      zf::S s444;
      {
        zf::Acc acc448(st);
        for (zf::Arcs it445(st, t441); it445.next();) {
          if (!(it445.label == 1)) continue;
          rt.tick();
          const zf::Label h446 = it445.label;
          const zf::S t447 = it445.target;
          const zf::S s450 = r8(rt, K0, a0, t447);
          const zf::S r449 = s450;
          acc448.add(r449);
        }
        s444 = acc448.done();
      }
      zf::S s451;
      {
        zf::Acc acc455(st);
        for (zf::Arcs it452(st, t441); it452.next();) {
          if (!(it452.label == 2)) continue;
          rt.tick();
          const zf::Label h453 = it452.label;
          const zf::S t454 = it452.target;
          zf::S s457;
          {
            zf::Acc acc461(st);
            for (zf::Arcs it458(st, t454); it458.next();) {
              if (!(it458.label == 1)) continue;
              rt.tick();
              const zf::Label h459 = it458.label;
              const zf::S t460 = it458.target;
              zf::S s463;
              {
                zf::Acc acc467(st);
                for (zf::Arcs it464(st, t460); it464.next();) {
                  if (!(it464.label == 1)) continue;
                  rt.tick();
                  const zf::Label h465 = it464.label;
                  const zf::S t466 = it464.target;
                  zf::S s469;
                  {
                    zf::Acc acc473(st);
                    for (zf::Arcs it470(st, t466); it470.next();) {
                      if (!(it470.label == 2)) continue;
                      rt.tick();
                      const zf::Label h471 = it470.label;
                      const zf::S t472 = it470.target;
                      zf::S s475;
                      {
                        zf::Acc acc479(st);
                        for (zf::Arcs it476(st, t472); it476.next();) {
                          if (!(it476.label == 2)) continue;
                          rt.tick();
                          const zf::Label h477 = it476.label;
                          const zf::S t478 = it476.target;
                          const zf::S s481 = r9(rt, K2, a0, t478);
                          const zf::S r480 = s481;
                          acc479.add(r480);
                        }
                        s475 = acc479.done();
                      }
                      const zf::S r474 = s475;
                      acc473.add(r474);
                    }
                    s469 = acc473.done();
                  }
                  const zf::S r468 = s469;
                  acc467.add(r468);
                }
                s463 = acc467.done();
              }
              zf::S s482;
              {
                zf::Acc acc486(st);
                for (zf::Arcs it483(st, t460); it483.next();) {
                  if (!(it483.label == 2)) continue;
                  rt.tick();
                  const zf::Label h484 = it483.label;
                  const zf::S t485 = it483.target;
                  zf::S s488;
                  {
                    zf::Acc acc492(st);
                    for (zf::Arcs it489(st, t485); it489.next();) {
                      if (!(it489.label == 2)) continue;
                      rt.tick();
                      const zf::Label h490 = it489.label;
                      const zf::S t491 = it489.target;
                      const zf::S s494 = r9(rt, K3, a0, t491);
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
              const zf::S r462 = zf::mat(st, zf::uni(zf::base(s463), zf::base(s482)));
              acc461.add(r462);
            }
            s457 = acc461.done();
          }
          zf::S s495;
          {
            zf::Acc acc499(st);
            for (zf::Arcs it496(st, t454); it496.next();) {
              if (!(it496.label == 2)) continue;
              rt.tick();
              const zf::Label h497 = it496.label;
              const zf::S t498 = it496.target;
              const zf::S s501 = r9(rt, K4, a0, t498);
              const zf::S r500 = s501;
              acc499.add(r500);
            }
            s495 = acc499.done();
          }
          const zf::S r456 = zf::mat(st, zf::uni(zf::base(s457), zf::base(s495)));
          acc455.add(r456);
        }
        s451 = acc455.done();
      }
      const zf::S r443 = zf::mat(st, zf::uni(zf::base(s444), zf::base(s451)));
      acc442.add(r443);
    }
    s438 = acc442.done();
  }
  zf::S s502;
  {
    zf::Acc acc506(st);
    for (zf::Arcs it503(st, b0); it503.next();) {
      if (!(it503.label == 2)) continue;
      rt.tick();
      const zf::Label h504 = it503.label;
      const zf::S t505 = it503.target;
      zf::S s508;
      {
        zf::Acc acc512(st);
        for (zf::Arcs it509(st, t505); it509.next();) {
          if (!(it509.label == 1)) continue;
          rt.tick();
          const zf::Label h510 = it509.label;
          const zf::S t511 = it509.target;
          const zf::S s514 = r8(rt, K5, a0, t511);
          const zf::S r513 = s514;
          acc512.add(r513);
        }
        s508 = acc512.done();
      }
      zf::S s515;
      {
        zf::Acc acc519(st);
        for (zf::Arcs it516(st, t505); it516.next();) {
          if (!(it516.label == 2)) continue;
          rt.tick();
          const zf::Label h517 = it516.label;
          const zf::S t518 = it516.target;
          const zf::S s521 = r9(rt, K6, a0, t518);
          const zf::S r520 = s521;
          acc519.add(r520);
        }
        s515 = acc519.done();
      }
      const zf::S r507 = zf::mat(st, zf::uni(zf::base(s508), zf::base(s515)));
      acc506.add(r507);
    }
    s502 = acc506.done();
  }
  return zf::mat(st, zf::uni(zf::base(s438), zf::base(s502)));
}
static zf::S r5(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s522;
  {
    zf::Acc acc526(st);
    for (zf::Arcs it523(st, b0); it523.next();) {
      if (!(it523.label == 1)) continue;
      rt.tick();
      const zf::Label h524 = it523.label;
      const zf::S t525 = it523.target;
      zf::S s528;
      {
        zf::Acc acc532(st);
        for (zf::Arcs it529(st, t525); it529.next();) {
          if (!(it529.label == 1)) continue;
          rt.tick();
          const zf::Label h530 = it529.label;
          const zf::S t531 = it529.target;
          const zf::S s534 = r10(rt, t531);
          const zf::S r533 = s534;
          acc532.add(r533);
        }
        s528 = acc532.done();
      }
      zf::S s535;
      {
        zf::Acc acc539(st);
        for (zf::Arcs it536(st, t525); it536.next();) {
          if (!(it536.label == 2)) continue;
          rt.tick();
          const zf::Label h537 = it536.label;
          const zf::S t538 = it536.target;
          zf::S s541;
          {
            zf::Acc acc545(st);
            for (zf::Arcs it542(st, t538); it542.next();) {
              if (!(it542.label == 1)) continue;
              rt.tick();
              const zf::Label h543 = it542.label;
              const zf::S t544 = it542.target;
              zf::S s547;
              {
                zf::Acc acc551(st);
                for (zf::Arcs it548(st, t544); it548.next();) {
                  if (!(it548.label == 1)) continue;
                  rt.tick();
                  const zf::Label h549 = it548.label;
                  const zf::S t550 = it548.target;
                  zf::S s553;
                  {
                    zf::Acc acc557(st);
                    for (zf::Arcs it554(st, t550); it554.next();) {
                      if (!(it554.label == 2)) continue;
                      rt.tick();
                      const zf::Label h555 = it554.label;
                      const zf::S t556 = it554.target;
                      zf::S s559;
                      {
                        zf::Acc acc563(st);
                        for (zf::Arcs it560(st, t556); it560.next();) {
                          if (!(it560.label == 2)) continue;
                          rt.tick();
                          const zf::Label h561 = it560.label;
                          const zf::S t562 = it560.target;
                          const zf::S r564 = t562;
                          acc563.add(r564);
                        }
                        s559 = acc563.done();
                      }
                      const zf::S r558 = s559;
                      acc557.add(r558);
                    }
                    s553 = acc557.done();
                  }
                  const zf::S r552 = s553;
                  acc551.add(r552);
                }
                s547 = acc551.done();
              }
              zf::S s565;
              {
                zf::Acc acc569(st);
                for (zf::Arcs it566(st, t544); it566.next();) {
                  if (!(it566.label == 2)) continue;
                  rt.tick();
                  const zf::Label h567 = it566.label;
                  const zf::S t568 = it566.target;
                  zf::S s571;
                  {
                    zf::Acc acc575(st);
                    for (zf::Arcs it572(st, t568); it572.next();) {
                      if (!(it572.label == 2)) continue;
                      rt.tick();
                      const zf::Label h573 = it572.label;
                      const zf::S t574 = it572.target;
                      const zf::S r576 = t574;
                      acc575.add(r576);
                    }
                    s571 = acc575.done();
                  }
                  const zf::S r570 = s571;
                  acc569.add(r570);
                }
                s565 = acc569.done();
              }
              const zf::S r546 = zf::mat(st, zf::uni(zf::base(s547), zf::base(s565)));
              acc545.add(r546);
            }
            s541 = acc545.done();
          }
          zf::S s577;
          {
            zf::Acc acc581(st);
            for (zf::Arcs it578(st, t538); it578.next();) {
              if (!(it578.label == 2)) continue;
              rt.tick();
              const zf::Label h579 = it578.label;
              const zf::S t580 = it578.target;
              const zf::S r582 = t580;
              acc581.add(r582);
            }
            s577 = acc581.done();
          }
          const zf::S r540 = zf::mat(st, zf::uni(zf::base(s541), zf::base(s577)));
          acc539.add(r540);
        }
        s535 = acc539.done();
      }
      const zf::S r527 = zf::mat(st, zf::uni(zf::base(s528), zf::base(s535)));
      acc526.add(r527);
    }
    s522 = acc526.done();
  }
  zf::S s583;
  {
    zf::Acc acc587(st);
    for (zf::Arcs it584(st, b0); it584.next();) {
      if (!(it584.label == 2)) continue;
      rt.tick();
      const zf::Label h585 = it584.label;
      const zf::S t586 = it584.target;
      zf::S s589;
      {
        zf::Acc acc593(st);
        for (zf::Arcs it590(st, t586); it590.next();) {
          if (!(it590.label == 1)) continue;
          rt.tick();
          const zf::Label h591 = it590.label;
          const zf::S t592 = it590.target;
          const zf::S s595 = r10(rt, t592);
          const zf::S r594 = s595;
          acc593.add(r594);
        }
        s589 = acc593.done();
      }
      zf::S s596;
      {
        zf::Acc acc600(st);
        for (zf::Arcs it597(st, t586); it597.next();) {
          if (!(it597.label == 2)) continue;
          rt.tick();
          const zf::Label h598 = it597.label;
          const zf::S t599 = it597.target;
          const zf::S r601 = t599;
          acc600.add(r601);
        }
        s596 = acc600.done();
      }
      const zf::S r588 = zf::mat(st, zf::uni(zf::base(s589), zf::base(s596)));
      acc587.add(r588);
    }
    s583 = acc587.done();
  }
  return zf::mat(st, zf::uni(zf::base(s522), zf::base(s583)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s602;
  {
    zf::Acc acc606(st);
    for (zf::Arcs it603(st, b0); it603.next();) {
      if (!(it603.label == 1)) continue;
      rt.tick();
      const zf::Label h604 = it603.label;
      const zf::S t605 = it603.target;
      zf::S s608;
      {
        zf::Acc acc612(st);
        for (zf::Arcs it609(st, t605); it609.next();) {
          if (!(it609.label == 1)) continue;
          rt.tick();
          const zf::Label h610 = it609.label;
          const zf::S t611 = it609.target;
          zf::S s614;
          {
            zf::Acc acc618(st);
            for (zf::Arcs it615(st, t611); it615.next();) {
              if (!(it615.label == 2)) continue;
              rt.tick();
              const zf::Label h616 = it615.label;
              const zf::S t617 = it615.target;
              zf::S s620;
              {
                zf::Acc acc624(st);
                for (zf::Arcs it621(st, t617); it621.next();) {
                  if (!(it621.label == 2)) continue;
                  rt.tick();
                  const zf::Label h622 = it621.label;
                  const zf::S t623 = it621.target;
                  const zf::Path p626 = zf::Path::cat(a0, K7);
                  const zf::S s627 = r7(rt, p626, a1, t623, b1, b2, b3, b4, b5, b6, b7);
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
      zf::S s628;
      {
        zf::Acc acc632(st);
        for (zf::Arcs it629(st, t605); it629.next();) {
          if (!(it629.label == 2)) continue;
          rt.tick();
          const zf::Label h630 = it629.label;
          const zf::S t631 = it629.target;
          zf::S s634;
          {
            zf::Acc acc638(st);
            for (zf::Arcs it635(st, t631); it635.next();) {
              if (!(it635.label == 2)) continue;
              rt.tick();
              const zf::Label h636 = it635.label;
              const zf::S t637 = it635.target;
              const zf::Path p640 = zf::Path::cat(a0, K4);
              const zf::S s641 = r7(rt, p640, a1, t637, b1, b2, b3, b4, b5, b6, b7);
              const zf::S r639 = s641;
              acc638.add(r639);
            }
            s634 = acc638.done();
          }
          const zf::S r633 = s634;
          acc632.add(r633);
        }
        s628 = acc632.done();
      }
      const zf::S r607 = zf::mat(st, zf::uni(zf::base(s608), zf::base(s628)));
      acc606.add(r607);
    }
    s602 = acc606.done();
  }
  zf::S s642;
  {
    zf::Acc acc646(st);
    for (zf::Arcs it643(st, b0); it643.next();) {
      if (!(it643.label == 2)) continue;
      rt.tick();
      const zf::Label h644 = it643.label;
      const zf::S t645 = it643.target;
      zf::S s648;
      {
        zf::Acc acc652(st);
        for (zf::Arcs it649(st, t645); it649.next();) {
          if (!(it649.label == 1)) continue;
          rt.tick();
          const zf::Label h650 = it649.label;
          const zf::S t651 = it649.target;
          zf::S s654;
          {
            zf::Acc acc658(st);
            for (zf::Arcs it655(st, t651); it655.next();) {
              if (!(it655.label == 2)) continue;
              rt.tick();
              const zf::Label h656 = it655.label;
              const zf::S t657 = it655.target;
              zf::S s660;
              {
                zf::Acc acc664(st);
                for (zf::Arcs it661(st, t657); it661.next();) {
                  if (!(it661.label == 2)) continue;
                  rt.tick();
                  const zf::Label h662 = it661.label;
                  const zf::S t663 = it661.target;
                  const zf::Path p666 = zf::Path::cat(a0, K8);
                  const zf::S s667 = r7(rt, p666, a1, t663, b1, b2, b3, b4, b5, b6, b7);
                  const zf::S r665 = s667;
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
      zf::S s668;
      {
        zf::Acc acc672(st);
        for (zf::Arcs it669(st, t645); it669.next();) {
          if (!(it669.label == 2)) continue;
          rt.tick();
          const zf::Label h670 = it669.label;
          const zf::S t671 = it669.target;
          const zf::Path p674 = zf::Path::cat(a0, K6);
          const zf::S s675 = r7(rt, p674, a1, t671, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r673 = s675;
          acc672.add(r673);
        }
        s668 = acc672.done();
      }
      const zf::S r647 = zf::mat(st, zf::uni(zf::base(s648), zf::base(s668)));
      acc646.add(r647);
    }
    s642 = acc646.done();
  }
  return zf::mat(st, zf::uni(zf::base(s602), zf::base(s642)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s676;
  {
    zf::Acc acc680(st);
    for (zf::Arcs it677(st, b0); it677.next();) {
      if (!(it677.label == 1)) continue;
      rt.tick();
      const zf::Label h678 = it677.label;
      const zf::S t679 = it677.target;
      zf::S s682;
      {
        zf::Acc acc686(st);
        for (zf::Arcs it683(st, t679); it683.next();) {
          if (!(it683.label == 1)) continue;
          rt.tick();
          const zf::Label h684 = it683.label;
          const zf::S t685 = it683.target;
          const zf::S s688 = r11(rt, K0, a0, a1, t685, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r687 = s688;
          acc686.add(r687);
        }
        s682 = acc686.done();
      }
      zf::S s689;
      {
        zf::Acc acc693(st);
        for (zf::Arcs it690(st, t679); it690.next();) {
          if (!(it690.label == 2)) continue;
          rt.tick();
          const zf::Label h691 = it690.label;
          const zf::S t692 = it690.target;
          zf::S s695;
          {
            zf::Acc acc699(st);
            for (zf::Arcs it696(st, t692); it696.next();) {
              if (!(it696.label == 1)) continue;
              rt.tick();
              const zf::Label h697 = it696.label;
              const zf::S t698 = it696.target;
              zf::S s701;
              {
                zf::Acc acc705(st);
                for (zf::Arcs it702(st, t698); it702.next();) {
                  if (!(it702.label == 1)) continue;
                  rt.tick();
                  const zf::Label h703 = it702.label;
                  const zf::S t704 = it702.target;
                  zf::S s707;
                  {
                    zf::Acc acc711(st);
                    for (zf::Arcs it708(st, t704); it708.next();) {
                      if (!(it708.label == 2)) continue;
                      rt.tick();
                      const zf::Label h709 = it708.label;
                      const zf::S t710 = it708.target;
                      zf::S s713;
                      {
                        zf::Acc acc717(st);
                        for (zf::Arcs it714(st, t710); it714.next();) {
                          if (!(it714.label == 2)) continue;
                          rt.tick();
                          const zf::Label h715 = it714.label;
                          const zf::S t716 = it714.target;
                          const zf::S s719 = r12(rt, K2, a0, a1, t716, b1, b2, b3, b4, b5, b6, b7);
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
              zf::S s720;
              {
                zf::Acc acc724(st);
                for (zf::Arcs it721(st, t698); it721.next();) {
                  if (!(it721.label == 2)) continue;
                  rt.tick();
                  const zf::Label h722 = it721.label;
                  const zf::S t723 = it721.target;
                  zf::S s726;
                  {
                    zf::Acc acc730(st);
                    for (zf::Arcs it727(st, t723); it727.next();) {
                      if (!(it727.label == 2)) continue;
                      rt.tick();
                      const zf::Label h728 = it727.label;
                      const zf::S t729 = it727.target;
                      const zf::S s732 = r12(rt, K3, a0, a1, t729, b1, b2, b3, b4, b5, b6, b7);
                      const zf::S r731 = s732;
                      acc730.add(r731);
                    }
                    s726 = acc730.done();
                  }
                  const zf::S r725 = s726;
                  acc724.add(r725);
                }
                s720 = acc724.done();
              }
              const zf::S r700 = zf::mat(st, zf::uni(zf::base(s701), zf::base(s720)));
              acc699.add(r700);
            }
            s695 = acc699.done();
          }
          zf::S s733;
          {
            zf::Acc acc737(st);
            for (zf::Arcs it734(st, t692); it734.next();) {
              if (!(it734.label == 2)) continue;
              rt.tick();
              const zf::Label h735 = it734.label;
              const zf::S t736 = it734.target;
              const zf::S s739 = r12(rt, K4, a0, a1, t736, b1, b2, b3, b4, b5, b6, b7);
              const zf::S r738 = s739;
              acc737.add(r738);
            }
            s733 = acc737.done();
          }
          const zf::S r694 = zf::mat(st, zf::uni(zf::base(s695), zf::base(s733)));
          acc693.add(r694);
        }
        s689 = acc693.done();
      }
      const zf::S r681 = zf::mat(st, zf::uni(zf::base(s682), zf::base(s689)));
      acc680.add(r681);
    }
    s676 = acc680.done();
  }
  zf::S s740;
  {
    zf::Acc acc744(st);
    for (zf::Arcs it741(st, b0); it741.next();) {
      if (!(it741.label == 2)) continue;
      rt.tick();
      const zf::Label h742 = it741.label;
      const zf::S t743 = it741.target;
      zf::S s746;
      {
        zf::Acc acc750(st);
        for (zf::Arcs it747(st, t743); it747.next();) {
          if (!(it747.label == 1)) continue;
          rt.tick();
          const zf::Label h748 = it747.label;
          const zf::S t749 = it747.target;
          const zf::S s752 = r11(rt, K5, a0, a1, t749, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r751 = s752;
          acc750.add(r751);
        }
        s746 = acc750.done();
      }
      zf::S s753;
      {
        zf::Acc acc757(st);
        for (zf::Arcs it754(st, t743); it754.next();) {
          if (!(it754.label == 2)) continue;
          rt.tick();
          const zf::Label h755 = it754.label;
          const zf::S t756 = it754.target;
          const zf::S s759 = r12(rt, K6, a0, a1, t756, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r758 = s759;
          acc757.add(r758);
        }
        s753 = acc757.done();
      }
      const zf::S r745 = zf::mat(st, zf::uni(zf::base(s746), zf::base(s753)));
      acc744.add(r745);
    }
    s740 = acc744.done();
  }
  return zf::mat(st, zf::uni(zf::base(s676), zf::base(s740)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s760;
  {
    zf::Acc acc764(st);
    for (zf::Arcs it761(st, b0); it761.next();) {
      if (!(it761.label == 1)) continue;
      rt.tick();
      const zf::Label h762 = it761.label;
      const zf::S t763 = it761.target;
      zf::S s766;
      {
        zf::Acc acc770(st);
        for (zf::Arcs it767(st, t763); it767.next();) {
          if (!(it767.label == 1)) continue;
          rt.tick();
          const zf::Label h768 = it767.label;
          const zf::S t769 = it767.target;
          zf::S s772;
          {
            zf::Acc acc776(st);
            for (zf::Arcs it773(st, t769); it773.next();) {
              if (!(it773.label == 2)) continue;
              rt.tick();
              const zf::Label h774 = it773.label;
              const zf::S t775 = it773.target;
              zf::S s778;
              {
                zf::Acc acc782(st);
                for (zf::Arcs it779(st, t775); it779.next();) {
                  if (!(it779.label == 2)) continue;
                  rt.tick();
                  const zf::Label h780 = it779.label;
                  const zf::S t781 = it779.target;
                  const zf::Path p784 = zf::Path::cat(a0, K7);
                  const zf::S s785 = r9(rt, p784, a1, t781);
                  const zf::S r783 = s785;
                  acc782.add(r783);
                }
                s778 = acc782.done();
              }
              const zf::S r777 = s778;
              acc776.add(r777);
            }
            s772 = acc776.done();
          }
          const zf::S r771 = s772;
          acc770.add(r771);
        }
        s766 = acc770.done();
      }
      zf::S s786;
      {
        zf::Acc acc790(st);
        for (zf::Arcs it787(st, t763); it787.next();) {
          if (!(it787.label == 2)) continue;
          rt.tick();
          const zf::Label h788 = it787.label;
          const zf::S t789 = it787.target;
          zf::S s792;
          {
            zf::Acc acc796(st);
            for (zf::Arcs it793(st, t789); it793.next();) {
              if (!(it793.label == 2)) continue;
              rt.tick();
              const zf::Label h794 = it793.label;
              const zf::S t795 = it793.target;
              const zf::Path p798 = zf::Path::cat(a0, K4);
              const zf::S s799 = r9(rt, p798, a1, t795);
              const zf::S r797 = s799;
              acc796.add(r797);
            }
            s792 = acc796.done();
          }
          const zf::S r791 = s792;
          acc790.add(r791);
        }
        s786 = acc790.done();
      }
      const zf::S r765 = zf::mat(st, zf::uni(zf::base(s766), zf::base(s786)));
      acc764.add(r765);
    }
    s760 = acc764.done();
  }
  zf::S s800;
  {
    zf::Acc acc804(st);
    for (zf::Arcs it801(st, b0); it801.next();) {
      if (!(it801.label == 2)) continue;
      rt.tick();
      const zf::Label h802 = it801.label;
      const zf::S t803 = it801.target;
      zf::S s806;
      {
        zf::Acc acc810(st);
        for (zf::Arcs it807(st, t803); it807.next();) {
          if (!(it807.label == 1)) continue;
          rt.tick();
          const zf::Label h808 = it807.label;
          const zf::S t809 = it807.target;
          zf::S s812;
          {
            zf::Acc acc816(st);
            for (zf::Arcs it813(st, t809); it813.next();) {
              if (!(it813.label == 2)) continue;
              rt.tick();
              const zf::Label h814 = it813.label;
              const zf::S t815 = it813.target;
              zf::S s818;
              {
                zf::Acc acc822(st);
                for (zf::Arcs it819(st, t815); it819.next();) {
                  if (!(it819.label == 2)) continue;
                  rt.tick();
                  const zf::Label h820 = it819.label;
                  const zf::S t821 = it819.target;
                  const zf::Path p824 = zf::Path::cat(a0, K8);
                  const zf::S s825 = r9(rt, p824, a1, t821);
                  const zf::S r823 = s825;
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
      zf::S s826;
      {
        zf::Acc acc830(st);
        for (zf::Arcs it827(st, t803); it827.next();) {
          if (!(it827.label == 2)) continue;
          rt.tick();
          const zf::Label h828 = it827.label;
          const zf::S t829 = it827.target;
          const zf::Path p832 = zf::Path::cat(a0, K6);
          const zf::S s833 = r9(rt, p832, a1, t829);
          const zf::S r831 = s833;
          acc830.add(r831);
        }
        s826 = acc830.done();
      }
      const zf::S r805 = zf::mat(st, zf::uni(zf::base(s806), zf::base(s826)));
      acc804.add(r805);
    }
    s800 = acc804.done();
  }
  return zf::mat(st, zf::uni(zf::base(s760), zf::base(s800)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s834;
  {
    zf::Acc acc838(st);
    for (zf::Arcs it835(st, b0); it835.next();) {
      if (!(it835.label == 1)) continue;
      rt.tick();
      const zf::Label h836 = it835.label;
      const zf::S t837 = it835.target;
      zf::S s840;
      {
        zf::Acc acc844(st);
        for (zf::Arcs it841(st, t837); it841.next();) {
          if (!(it841.label == 1)) continue;
          rt.tick();
          const zf::Label h842 = it841.label;
          const zf::S t843 = it841.target;
          const zf::S s846 = r13(rt, K0, t843);
          const zf::S r845 = s846;
          acc844.add(r845);
        }
        s840 = acc844.done();
      }
      zf::S s847;
      {
        zf::Acc acc851(st);
        for (zf::Arcs it848(st, t837); it848.next();) {
          if (!(it848.label == 2)) continue;
          rt.tick();
          const zf::Label h849 = it848.label;
          const zf::S t850 = it848.target;
          zf::S s853;
          {
            zf::Acc acc857(st);
            for (zf::Arcs it854(st, t850); it854.next();) {
              if (!(it854.label == 1)) continue;
              rt.tick();
              const zf::Label h855 = it854.label;
              const zf::S t856 = it854.target;
              zf::S s859;
              {
                zf::Acc acc863(st);
                for (zf::Arcs it860(st, t856); it860.next();) {
                  if (!(it860.label == 1)) continue;
                  rt.tick();
                  const zf::Label h861 = it860.label;
                  const zf::S t862 = it860.target;
                  zf::S s865;
                  {
                    zf::Acc acc869(st);
                    for (zf::Arcs it866(st, t862); it866.next();) {
                      if (!(it866.label == 2)) continue;
                      rt.tick();
                      const zf::Label h867 = it866.label;
                      const zf::S t868 = it866.target;
                      const zf::S s871 = zf::has_depth_in(st, t868, 1, {2}, true) ? L9 : zf::kEmpty;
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
              zf::S s872;
              {
                zf::Acc acc876(st);
                for (zf::Arcs it873(st, t856); it873.next();) {
                  if (!(it873.label == 2)) continue;
                  rt.tick();
                  const zf::Label h874 = it873.label;
                  const zf::S t875 = it873.target;
                  const zf::S s878 = zf::has_depth_in(st, t875, 1, {2}, true) ? L9 : zf::kEmpty;
                  const zf::S r877 = s878;
                  acc876.add(r877);
                }
                s872 = acc876.done();
              }
              const zf::S r858 = zf::mat(st, zf::uni(zf::cat(zf::base(s859), L10), zf::cat(zf::base(s872), L11)));
              acc857.add(r858);
            }
            s853 = acc857.done();
          }
          const zf::S s879 = zf::has_depth_in(st, t850, 1, {2}, true) ? L2 : zf::kEmpty;
          const zf::S r852 = zf::mat(st, zf::uni(zf::base(s853), zf::base(s879)));
          acc851.add(r852);
        }
        s847 = acc851.done();
      }
      const zf::S r839 = zf::mat(st, zf::uni(zf::base(s840), zf::base(s847)));
      acc838.add(r839);
    }
    s834 = acc838.done();
  }
  zf::S s880;
  {
    zf::Acc acc884(st);
    for (zf::Arcs it881(st, b0); it881.next();) {
      if (!(it881.label == 2)) continue;
      rt.tick();
      const zf::Label h882 = it881.label;
      const zf::S t883 = it881.target;
      zf::S s886;
      {
        zf::Acc acc890(st);
        for (zf::Arcs it887(st, t883); it887.next();) {
          if (!(it887.label == 1)) continue;
          rt.tick();
          const zf::Label h888 = it887.label;
          const zf::S t889 = it887.target;
          const zf::S s892 = r13(rt, K5, t889);
          const zf::S r891 = s892;
          acc890.add(r891);
        }
        s886 = acc890.done();
      }
      const zf::S s893 = zf::has_depth_in(st, t883, 1, {2}, true) ? L5 : zf::kEmpty;
      const zf::S r885 = zf::mat(st, zf::uni(zf::base(s886), zf::base(s893)));
      acc884.add(r885);
    }
    s880 = acc884.done();
  }
  const zf::S s894 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L8), zf::uni(zf::base(s834), zf::base(s880))), zf::base(b0)));
  const zf::Path p895 = zf::Path::cat(a1, a0);
  return zf::mat(st, zf::wrap(zf::base(s894), p895));
}
static zf::S r10(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s896;
  {
    zf::Acc acc900(st);
    for (zf::Arcs it897(st, b0); it897.next();) {
      if (!(it897.label == 1)) continue;
      rt.tick();
      const zf::Label h898 = it897.label;
      const zf::S t899 = it897.target;
      zf::S s902;
      {
        zf::Acc acc906(st);
        for (zf::Arcs it903(st, t899); it903.next();) {
          if (!(it903.label == 1)) continue;
          rt.tick();
          const zf::Label h904 = it903.label;
          const zf::S t905 = it903.target;
          zf::S s908;
          {
            zf::Acc acc912(st);
            for (zf::Arcs it909(st, t905); it909.next();) {
              if (!(it909.label == 2)) continue;
              rt.tick();
              const zf::Label h910 = it909.label;
              const zf::S t911 = it909.target;
              zf::S s914;
              {
                zf::Acc acc918(st);
                for (zf::Arcs it915(st, t911); it915.next();) {
                  if (!(it915.label == 2)) continue;
                  rt.tick();
                  const zf::Label h916 = it915.label;
                  const zf::S t917 = it915.target;
                  const zf::S r919 = t917;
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
      zf::S s920;
      {
        zf::Acc acc924(st);
        for (zf::Arcs it921(st, t899); it921.next();) {
          if (!(it921.label == 2)) continue;
          rt.tick();
          const zf::Label h922 = it921.label;
          const zf::S t923 = it921.target;
          zf::S s926;
          {
            zf::Acc acc930(st);
            for (zf::Arcs it927(st, t923); it927.next();) {
              if (!(it927.label == 2)) continue;
              rt.tick();
              const zf::Label h928 = it927.label;
              const zf::S t929 = it927.target;
              const zf::S r931 = t929;
              acc930.add(r931);
            }
            s926 = acc930.done();
          }
          const zf::S r925 = s926;
          acc924.add(r925);
        }
        s920 = acc924.done();
      }
      const zf::S r901 = zf::mat(st, zf::uni(zf::base(s902), zf::base(s920)));
      acc900.add(r901);
    }
    s896 = acc900.done();
  }
  zf::S s932;
  {
    zf::Acc acc936(st);
    for (zf::Arcs it933(st, b0); it933.next();) {
      if (!(it933.label == 2)) continue;
      rt.tick();
      const zf::Label h934 = it933.label;
      const zf::S t935 = it933.target;
      zf::S s938;
      {
        zf::Acc acc942(st);
        for (zf::Arcs it939(st, t935); it939.next();) {
          if (!(it939.label == 1)) continue;
          rt.tick();
          const zf::Label h940 = it939.label;
          const zf::S t941 = it939.target;
          zf::S s944;
          {
            zf::Acc acc948(st);
            for (zf::Arcs it945(st, t941); it945.next();) {
              if (!(it945.label == 2)) continue;
              rt.tick();
              const zf::Label h946 = it945.label;
              const zf::S t947 = it945.target;
              zf::S s950;
              {
                zf::Acc acc954(st);
                for (zf::Arcs it951(st, t947); it951.next();) {
                  if (!(it951.label == 2)) continue;
                  rt.tick();
                  const zf::Label h952 = it951.label;
                  const zf::S t953 = it951.target;
                  const zf::S r955 = t953;
                  acc954.add(r955);
                }
                s950 = acc954.done();
              }
              const zf::S r949 = s950;
              acc948.add(r949);
            }
            s944 = acc948.done();
          }
          const zf::S r943 = s944;
          acc942.add(r943);
        }
        s938 = acc942.done();
      }
      zf::S s956;
      {
        zf::Acc acc960(st);
        for (zf::Arcs it957(st, t935); it957.next();) {
          if (!(it957.label == 2)) continue;
          rt.tick();
          const zf::Label h958 = it957.label;
          const zf::S t959 = it957.target;
          const zf::S r961 = t959;
          acc960.add(r961);
        }
        s956 = acc960.done();
      }
      const zf::S r937 = zf::mat(st, zf::uni(zf::base(s938), zf::base(s956)));
      acc936.add(r937);
    }
    s932 = acc936.done();
  }
  return zf::mat(st, zf::uni(zf::base(s896), zf::base(s932)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s962;
  {
    zf::Acc acc966(st);
    for (zf::Arcs it963(st, b0); it963.next();) {
      if (!(it963.label == 1)) continue;
      rt.tick();
      const zf::Label h964 = it963.label;
      const zf::S t965 = it963.target;
      zf::S s968;
      {
        zf::Acc acc972(st);
        for (zf::Arcs it969(st, t965); it969.next();) {
          if (!(it969.label == 1)) continue;
          rt.tick();
          const zf::Label h970 = it969.label;
          const zf::S t971 = it969.target;
          zf::S s974;
          {
            zf::Acc acc978(st);
            for (zf::Arcs it975(st, t971); it975.next();) {
              if (!(it975.label == 2)) continue;
              rt.tick();
              const zf::Label h976 = it975.label;
              const zf::S t977 = it975.target;
              zf::S s980;
              {
                zf::Acc acc984(st);
                for (zf::Arcs it981(st, t977); it981.next();) {
                  if (!(it981.label == 2)) continue;
                  rt.tick();
                  const zf::Label h982 = it981.label;
                  const zf::S t983 = it981.target;
                  const zf::Path p986 = zf::Path::cat(a0, K7);
                  const zf::S s987 = r12(rt, p986, a1, a2, t983, b1, b2, b3, b4, b5, b6, b7);
                  const zf::S r985 = s987;
                  acc984.add(r985);
                }
                s980 = acc984.done();
              }
              const zf::S r979 = s980;
              acc978.add(r979);
            }
            s974 = acc978.done();
          }
          const zf::S r973 = s974;
          acc972.add(r973);
        }
        s968 = acc972.done();
      }
      zf::S s988;
      {
        zf::Acc acc992(st);
        for (zf::Arcs it989(st, t965); it989.next();) {
          if (!(it989.label == 2)) continue;
          rt.tick();
          const zf::Label h990 = it989.label;
          const zf::S t991 = it989.target;
          zf::S s994;
          {
            zf::Acc acc998(st);
            for (zf::Arcs it995(st, t991); it995.next();) {
              if (!(it995.label == 2)) continue;
              rt.tick();
              const zf::Label h996 = it995.label;
              const zf::S t997 = it995.target;
              const zf::Path p1000 = zf::Path::cat(a0, K4);
              const zf::S s1001 = r12(rt, p1000, a1, a2, t997, b1, b2, b3, b4, b5, b6, b7);
              const zf::S r999 = s1001;
              acc998.add(r999);
            }
            s994 = acc998.done();
          }
          const zf::S r993 = s994;
          acc992.add(r993);
        }
        s988 = acc992.done();
      }
      const zf::S r967 = zf::mat(st, zf::uni(zf::base(s968), zf::base(s988)));
      acc966.add(r967);
    }
    s962 = acc966.done();
  }
  zf::S s1002;
  {
    zf::Acc acc1006(st);
    for (zf::Arcs it1003(st, b0); it1003.next();) {
      if (!(it1003.label == 2)) continue;
      rt.tick();
      const zf::Label h1004 = it1003.label;
      const zf::S t1005 = it1003.target;
      zf::S s1008;
      {
        zf::Acc acc1012(st);
        for (zf::Arcs it1009(st, t1005); it1009.next();) {
          if (!(it1009.label == 1)) continue;
          rt.tick();
          const zf::Label h1010 = it1009.label;
          const zf::S t1011 = it1009.target;
          zf::S s1014;
          {
            zf::Acc acc1018(st);
            for (zf::Arcs it1015(st, t1011); it1015.next();) {
              if (!(it1015.label == 2)) continue;
              rt.tick();
              const zf::Label h1016 = it1015.label;
              const zf::S t1017 = it1015.target;
              zf::S s1020;
              {
                zf::Acc acc1024(st);
                for (zf::Arcs it1021(st, t1017); it1021.next();) {
                  if (!(it1021.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1022 = it1021.label;
                  const zf::S t1023 = it1021.target;
                  const zf::Path p1026 = zf::Path::cat(a0, K8);
                  const zf::S s1027 = r12(rt, p1026, a1, a2, t1023, b1, b2, b3, b4, b5, b6, b7);
                  const zf::S r1025 = s1027;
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
      zf::S s1028;
      {
        zf::Acc acc1032(st);
        for (zf::Arcs it1029(st, t1005); it1029.next();) {
          if (!(it1029.label == 2)) continue;
          rt.tick();
          const zf::Label h1030 = it1029.label;
          const zf::S t1031 = it1029.target;
          const zf::Path p1034 = zf::Path::cat(a0, K6);
          const zf::S s1035 = r12(rt, p1034, a1, a2, t1031, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r1033 = s1035;
          acc1032.add(r1033);
        }
        s1028 = acc1032.done();
      }
      const zf::S r1007 = zf::mat(st, zf::uni(zf::base(s1008), zf::base(s1028)));
      acc1006.add(r1007);
    }
    s1002 = acc1006.done();
  }
  return zf::mat(st, zf::uni(zf::base(s962), zf::base(s1002)));
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1036;
  {
    zf::Acc acc1040(st);
    for (zf::Arcs it1037(st, b0); it1037.next();) {
      if (!(it1037.label == 1)) continue;
      rt.tick();
      const zf::Label h1038 = it1037.label;
      const zf::S t1039 = it1037.target;
      zf::S s1042;
      {
        zf::Acc acc1046(st);
        for (zf::Arcs it1043(st, t1039); it1043.next();) {
          if (!(it1043.label == 1)) continue;
          rt.tick();
          const zf::Label h1044 = it1043.label;
          const zf::S t1045 = it1043.target;
          const zf::S s1048 = r14(rt, K0, a1, a0, a2, t1045, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r1047 = s1048;
          acc1046.add(r1047);
        }
        s1042 = acc1046.done();
      }
      zf::S s1049;
      {
        zf::Acc acc1053(st);
        for (zf::Arcs it1050(st, t1039); it1050.next();) {
          if (!(it1050.label == 2)) continue;
          rt.tick();
          const zf::Label h1051 = it1050.label;
          const zf::S t1052 = it1050.target;
          zf::S s1055;
          {
            zf::Acc acc1059(st);
            for (zf::Arcs it1056(st, t1052); it1056.next();) {
              if (!(it1056.label == 1)) continue;
              rt.tick();
              const zf::Label h1057 = it1056.label;
              const zf::S t1058 = it1056.target;
              zf::S s1061;
              {
                zf::Acc acc1065(st);
                for (zf::Arcs it1062(st, t1058); it1062.next();) {
                  if (!(it1062.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1063 = it1062.label;
                  const zf::S t1064 = it1062.target;
                  zf::S s1067;
                  {
                    zf::Acc acc1071(st);
                    for (zf::Arcs it1068(st, t1064); it1068.next();) {
                      if (!(it1068.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1069 = it1068.label;
                      const zf::S t1070 = it1068.target;
                      zf::S s1073;
                      {
                        zf::Acc acc1077(st);
                        for (zf::Arcs it1074(st, t1070); it1074.next();) {
                          if (!(it1074.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1075 = it1074.label;
                          const zf::S t1076 = it1074.target;
                          const zf::S s1079 = r15(rt, K2, a1, a0, a2, t1076, b1, b2, b3, b4, b5, b6, b7);
                          const zf::S r1078 = s1079;
                          acc1077.add(r1078);
                        }
                        s1073 = acc1077.done();
                      }
                      const zf::S r1072 = s1073;
                      acc1071.add(r1072);
                    }
                    s1067 = acc1071.done();
                  }
                  const zf::S r1066 = s1067;
                  acc1065.add(r1066);
                }
                s1061 = acc1065.done();
              }
              zf::S s1080;
              {
                zf::Acc acc1084(st);
                for (zf::Arcs it1081(st, t1058); it1081.next();) {
                  if (!(it1081.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1082 = it1081.label;
                  const zf::S t1083 = it1081.target;
                  zf::S s1086;
                  {
                    zf::Acc acc1090(st);
                    for (zf::Arcs it1087(st, t1083); it1087.next();) {
                      if (!(it1087.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1088 = it1087.label;
                      const zf::S t1089 = it1087.target;
                      const zf::S s1092 = r15(rt, K3, a1, a0, a2, t1089, b1, b2, b3, b4, b5, b6, b7);
                      const zf::S r1091 = s1092;
                      acc1090.add(r1091);
                    }
                    s1086 = acc1090.done();
                  }
                  const zf::S r1085 = s1086;
                  acc1084.add(r1085);
                }
                s1080 = acc1084.done();
              }
              const zf::S r1060 = zf::mat(st, zf::uni(zf::base(s1061), zf::base(s1080)));
              acc1059.add(r1060);
            }
            s1055 = acc1059.done();
          }
          zf::S s1093;
          {
            zf::Acc acc1097(st);
            for (zf::Arcs it1094(st, t1052); it1094.next();) {
              if (!(it1094.label == 2)) continue;
              rt.tick();
              const zf::Label h1095 = it1094.label;
              const zf::S t1096 = it1094.target;
              const zf::S s1099 = r15(rt, K4, a1, a0, a2, t1096, b1, b2, b3, b4, b5, b6, b7);
              const zf::S r1098 = s1099;
              acc1097.add(r1098);
            }
            s1093 = acc1097.done();
          }
          const zf::S r1054 = zf::mat(st, zf::uni(zf::base(s1055), zf::base(s1093)));
          acc1053.add(r1054);
        }
        s1049 = acc1053.done();
      }
      const zf::S r1041 = zf::mat(st, zf::uni(zf::base(s1042), zf::base(s1049)));
      acc1040.add(r1041);
    }
    s1036 = acc1040.done();
  }
  zf::S s1100;
  {
    zf::Acc acc1104(st);
    for (zf::Arcs it1101(st, b0); it1101.next();) {
      if (!(it1101.label == 2)) continue;
      rt.tick();
      const zf::Label h1102 = it1101.label;
      const zf::S t1103 = it1101.target;
      zf::S s1106;
      {
        zf::Acc acc1110(st);
        for (zf::Arcs it1107(st, t1103); it1107.next();) {
          if (!(it1107.label == 1)) continue;
          rt.tick();
          const zf::Label h1108 = it1107.label;
          const zf::S t1109 = it1107.target;
          const zf::S s1112 = r14(rt, K5, a1, a0, a2, t1109, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r1111 = s1112;
          acc1110.add(r1111);
        }
        s1106 = acc1110.done();
      }
      zf::S s1113;
      {
        zf::Acc acc1117(st);
        for (zf::Arcs it1114(st, t1103); it1114.next();) {
          if (!(it1114.label == 2)) continue;
          rt.tick();
          const zf::Label h1115 = it1114.label;
          const zf::S t1116 = it1114.target;
          const zf::S s1119 = r15(rt, K6, a1, a0, a2, t1116, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r1118 = s1119;
          acc1117.add(r1118);
        }
        s1113 = acc1117.done();
      }
      const zf::S r1105 = zf::mat(st, zf::uni(zf::base(s1106), zf::base(s1113)));
      acc1104.add(r1105);
    }
    s1100 = acc1104.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1036), zf::base(s1100)));
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1120;
  {
    zf::Acc acc1124(st);
    for (zf::Arcs it1121(st, b0); it1121.next();) {
      if (!(it1121.label == 1)) continue;
      rt.tick();
      const zf::Label h1122 = it1121.label;
      const zf::S t1123 = it1121.target;
      zf::S s1126;
      {
        zf::Acc acc1130(st);
        for (zf::Arcs it1127(st, t1123); it1127.next();) {
          if (!(it1127.label == 1)) continue;
          rt.tick();
          const zf::Label h1128 = it1127.label;
          const zf::S t1129 = it1127.target;
          zf::S s1132;
          {
            zf::Acc acc1136(st);
            for (zf::Arcs it1133(st, t1129); it1133.next();) {
              if (!(it1133.label == 2)) continue;
              rt.tick();
              const zf::Label h1134 = it1133.label;
              const zf::S t1135 = it1133.target;
              const zf::S s1138 = zf::has_depth_in(st, t1135, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r1137 = s1138;
              acc1136.add(r1137);
            }
            s1132 = acc1136.done();
          }
          const zf::S r1131 = s1132;
          acc1130.add(r1131);
        }
        s1126 = acc1130.done();
      }
      const zf::Path p1139 = zf::Path::cat(a0, K7);
      zf::S s1140;
      {
        zf::Acc acc1144(st);
        for (zf::Arcs it1141(st, t1123); it1141.next();) {
          if (!(it1141.label == 2)) continue;
          rt.tick();
          const zf::Label h1142 = it1141.label;
          const zf::S t1143 = it1141.target;
          const zf::S s1146 = zf::has_depth_in(st, t1143, 1, {2}, true) ? L9 : zf::kEmpty;
          const zf::S r1145 = s1146;
          acc1144.add(r1145);
        }
        s1140 = acc1144.done();
      }
      const zf::Path p1147 = zf::Path::cat(a0, K4);
      const zf::S r1125 = zf::mat(st, zf::uni(zf::cat(zf::base(s1126), zf::mat(st, zf::single(st, p1139))), zf::cat(zf::base(s1140), zf::mat(st, zf::single(st, p1147)))));
      acc1124.add(r1125);
    }
    s1120 = acc1124.done();
  }
  zf::S s1148;
  {
    zf::Acc acc1152(st);
    for (zf::Arcs it1149(st, b0); it1149.next();) {
      if (!(it1149.label == 2)) continue;
      rt.tick();
      const zf::Label h1150 = it1149.label;
      const zf::S t1151 = it1149.target;
      zf::S s1154;
      {
        zf::Acc acc1158(st);
        for (zf::Arcs it1155(st, t1151); it1155.next();) {
          if (!(it1155.label == 1)) continue;
          rt.tick();
          const zf::Label h1156 = it1155.label;
          const zf::S t1157 = it1155.target;
          zf::S s1160;
          {
            zf::Acc acc1164(st);
            for (zf::Arcs it1161(st, t1157); it1161.next();) {
              if (!(it1161.label == 2)) continue;
              rt.tick();
              const zf::Label h1162 = it1161.label;
              const zf::S t1163 = it1161.target;
              const zf::S s1166 = zf::has_depth_in(st, t1163, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r1165 = s1166;
              acc1164.add(r1165);
            }
            s1160 = acc1164.done();
          }
          const zf::S r1159 = s1160;
          acc1158.add(r1159);
        }
        s1154 = acc1158.done();
      }
      const zf::Path p1167 = zf::Path::cat(a0, K8);
      zf::S s1168 = zf::kEmpty;
      if (zf::has_depth_in(st, t1151, 1, {2}, true)) {
        const zf::Path p1169 = zf::Path::cat(a0, K6);
        s1168 = zf::mat(st, zf::single(st, p1169));
      }
      const zf::S r1153 = zf::mat(st, zf::uni(zf::cat(zf::base(s1154), zf::mat(st, zf::single(st, p1167))), zf::base(s1168)));
      acc1152.add(r1153);
    }
    s1148 = acc1152.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1120), zf::base(s1148)));
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1170;
  {
    zf::Acc acc1174(st);
    for (zf::Arcs it1171(st, b0); it1171.next();) {
      if (!(it1171.label == 1)) continue;
      rt.tick();
      const zf::Label h1172 = it1171.label;
      const zf::S t1173 = it1171.target;
      zf::S s1176;
      {
        zf::Acc acc1180(st);
        for (zf::Arcs it1177(st, t1173); it1177.next();) {
          if (!(it1177.label == 1)) continue;
          rt.tick();
          const zf::Label h1178 = it1177.label;
          const zf::S t1179 = it1177.target;
          zf::S s1182;
          {
            zf::Acc acc1186(st);
            for (zf::Arcs it1183(st, t1179); it1183.next();) {
              if (!(it1183.label == 2)) continue;
              rt.tick();
              const zf::Label h1184 = it1183.label;
              const zf::S t1185 = it1183.target;
              zf::S s1188;
              {
                zf::Acc acc1192(st);
                for (zf::Arcs it1189(st, t1185); it1189.next();) {
                  if (!(it1189.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1190 = it1189.label;
                  const zf::S t1191 = it1189.target;
                  const zf::Path p1194 = zf::Path::cat(a0, K7);
                  const zf::S s1195 = r15(rt, p1194, a1, a2, a3, t1191, b1, b2, b3, b4, b5, b6, b7);
                  const zf::S r1193 = s1195;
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
      zf::S s1196;
      {
        zf::Acc acc1200(st);
        for (zf::Arcs it1197(st, t1173); it1197.next();) {
          if (!(it1197.label == 2)) continue;
          rt.tick();
          const zf::Label h1198 = it1197.label;
          const zf::S t1199 = it1197.target;
          zf::S s1202;
          {
            zf::Acc acc1206(st);
            for (zf::Arcs it1203(st, t1199); it1203.next();) {
              if (!(it1203.label == 2)) continue;
              rt.tick();
              const zf::Label h1204 = it1203.label;
              const zf::S t1205 = it1203.target;
              const zf::Path p1208 = zf::Path::cat(a0, K4);
              const zf::S s1209 = r15(rt, p1208, a1, a2, a3, t1205, b1, b2, b3, b4, b5, b6, b7);
              const zf::S r1207 = s1209;
              acc1206.add(r1207);
            }
            s1202 = acc1206.done();
          }
          const zf::S r1201 = s1202;
          acc1200.add(r1201);
        }
        s1196 = acc1200.done();
      }
      const zf::S r1175 = zf::mat(st, zf::uni(zf::base(s1176), zf::base(s1196)));
      acc1174.add(r1175);
    }
    s1170 = acc1174.done();
  }
  zf::S s1210;
  {
    zf::Acc acc1214(st);
    for (zf::Arcs it1211(st, b0); it1211.next();) {
      if (!(it1211.label == 2)) continue;
      rt.tick();
      const zf::Label h1212 = it1211.label;
      const zf::S t1213 = it1211.target;
      zf::S s1216;
      {
        zf::Acc acc1220(st);
        for (zf::Arcs it1217(st, t1213); it1217.next();) {
          if (!(it1217.label == 1)) continue;
          rt.tick();
          const zf::Label h1218 = it1217.label;
          const zf::S t1219 = it1217.target;
          zf::S s1222;
          {
            zf::Acc acc1226(st);
            for (zf::Arcs it1223(st, t1219); it1223.next();) {
              if (!(it1223.label == 2)) continue;
              rt.tick();
              const zf::Label h1224 = it1223.label;
              const zf::S t1225 = it1223.target;
              zf::S s1228;
              {
                zf::Acc acc1232(st);
                for (zf::Arcs it1229(st, t1225); it1229.next();) {
                  if (!(it1229.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1230 = it1229.label;
                  const zf::S t1231 = it1229.target;
                  const zf::Path p1234 = zf::Path::cat(a0, K8);
                  const zf::S s1235 = r15(rt, p1234, a1, a2, a3, t1231, b1, b2, b3, b4, b5, b6, b7);
                  const zf::S r1233 = s1235;
                  acc1232.add(r1233);
                }
                s1228 = acc1232.done();
              }
              const zf::S r1227 = s1228;
              acc1226.add(r1227);
            }
            s1222 = acc1226.done();
          }
          const zf::S r1221 = s1222;
          acc1220.add(r1221);
        }
        s1216 = acc1220.done();
      }
      zf::S s1236;
      {
        zf::Acc acc1240(st);
        for (zf::Arcs it1237(st, t1213); it1237.next();) {
          if (!(it1237.label == 2)) continue;
          rt.tick();
          const zf::Label h1238 = it1237.label;
          const zf::S t1239 = it1237.target;
          const zf::Path p1242 = zf::Path::cat(a0, K6);
          const zf::S s1243 = r15(rt, p1242, a1, a2, a3, t1239, b1, b2, b3, b4, b5, b6, b7);
          const zf::S r1241 = s1243;
          acc1240.add(r1241);
        }
        s1236 = acc1240.done();
      }
      const zf::S r1215 = zf::mat(st, zf::uni(zf::base(s1216), zf::base(s1236)));
      acc1214.add(r1215);
    }
    s1210 = acc1214.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1170), zf::base(s1210)));
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p1247 = zf::Path::cat(a1, a2);
  const zf::Path p1248 = zf::Path::cat(p1247, a0);
  const zf::S s1249 = zf::mat(st, zf::single(st, p1248));
  zf::S s1246;
  {
    zf::Acc acc1253(st);
    for (zf::Arcs it1250(st, s1249); it1250.next();) {
      if (!(it1250.label == 1)) continue;
      rt.tick();
      const zf::Label h1251 = it1250.label;
      const zf::S t1252 = it1250.target;
      zf::S s1255;
      {
        zf::Acc acc1259(st);
        for (zf::Arcs it1256(st, t1252); it1256.next();) {
          if (!(it1256.label == 1)) continue;
          rt.tick();
          const zf::Label h1257 = it1256.label;
          const zf::S t1258 = it1256.target;
          const zf::S s1261 = r16(rt, K0, t1258);
          const zf::S r1260 = s1261;
          acc1259.add(r1260);
        }
        s1255 = acc1259.done();
      }
      zf::S s1262;
      {
        zf::Acc acc1266(st);
        for (zf::Arcs it1263(st, t1252); it1263.next();) {
          if (!(it1263.label == 2)) continue;
          rt.tick();
          const zf::Label h1264 = it1263.label;
          const zf::S t1265 = it1263.target;
          zf::S s1268;
          {
            zf::Acc acc1272(st);
            for (zf::Arcs it1269(st, t1265); it1269.next();) {
              if (!(it1269.label == 1)) continue;
              rt.tick();
              const zf::Label h1270 = it1269.label;
              const zf::S t1271 = it1269.target;
              zf::S s1274;
              {
                zf::Acc acc1278(st);
                for (zf::Arcs it1275(st, t1271); it1275.next();) {
                  if (!(it1275.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1276 = it1275.label;
                  const zf::S t1277 = it1275.target;
                  zf::S s1280;
                  {
                    zf::Acc acc1284(st);
                    for (zf::Arcs it1281(st, t1277); it1281.next();) {
                      if (!(it1281.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1282 = it1281.label;
                      const zf::S t1283 = it1281.target;
                      zf::S s1286;
                      {
                        zf::Acc acc1290(st);
                        for (zf::Arcs it1287(st, t1283); it1287.next();) {
                          if (!(it1287.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1288 = it1287.label;
                          const zf::S t1289 = it1287.target;
                          const zf::S s1292 = r17(rt, K2, t1289);
                          const zf::S r1291 = s1292;
                          acc1290.add(r1291);
                        }
                        s1286 = acc1290.done();
                      }
                      const zf::S r1285 = s1286;
                      acc1284.add(r1285);
                    }
                    s1280 = acc1284.done();
                  }
                  const zf::S r1279 = s1280;
                  acc1278.add(r1279);
                }
                s1274 = acc1278.done();
              }
              zf::S s1293;
              {
                zf::Acc acc1297(st);
                for (zf::Arcs it1294(st, t1271); it1294.next();) {
                  if (!(it1294.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1295 = it1294.label;
                  const zf::S t1296 = it1294.target;
                  zf::S s1299;
                  {
                    zf::Acc acc1303(st);
                    for (zf::Arcs it1300(st, t1296); it1300.next();) {
                      if (!(it1300.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1301 = it1300.label;
                      const zf::S t1302 = it1300.target;
                      const zf::S s1305 = r17(rt, K3, t1302);
                      const zf::S r1304 = s1305;
                      acc1303.add(r1304);
                    }
                    s1299 = acc1303.done();
                  }
                  const zf::S r1298 = s1299;
                  acc1297.add(r1298);
                }
                s1293 = acc1297.done();
              }
              const zf::S r1273 = zf::mat(st, zf::uni(zf::base(s1274), zf::base(s1293)));
              acc1272.add(r1273);
            }
            s1268 = acc1272.done();
          }
          zf::S s1306;
          {
            zf::Acc acc1310(st);
            for (zf::Arcs it1307(st, t1265); it1307.next();) {
              if (!(it1307.label == 2)) continue;
              rt.tick();
              const zf::Label h1308 = it1307.label;
              const zf::S t1309 = it1307.target;
              const zf::S s1312 = r17(rt, K4, t1309);
              const zf::S r1311 = s1312;
              acc1310.add(r1311);
            }
            s1306 = acc1310.done();
          }
          const zf::S r1267 = zf::mat(st, zf::uni(zf::base(s1268), zf::base(s1306)));
          acc1266.add(r1267);
        }
        s1262 = acc1266.done();
      }
      const zf::S r1254 = zf::mat(st, zf::uni(zf::base(s1255), zf::base(s1262)));
      acc1253.add(r1254);
    }
    s1246 = acc1253.done();
  }
  zf::S s1313;
  {
    zf::Acc acc1317(st);
    for (zf::Arcs it1314(st, s1249); it1314.next();) {
      if (!(it1314.label == 2)) continue;
      rt.tick();
      const zf::Label h1315 = it1314.label;
      const zf::S t1316 = it1314.target;
      zf::S s1319;
      {
        zf::Acc acc1323(st);
        for (zf::Arcs it1320(st, t1316); it1320.next();) {
          if (!(it1320.label == 1)) continue;
          rt.tick();
          const zf::Label h1321 = it1320.label;
          const zf::S t1322 = it1320.target;
          const zf::S s1325 = r16(rt, K5, t1322);
          const zf::S r1324 = s1325;
          acc1323.add(r1324);
        }
        s1319 = acc1323.done();
      }
      zf::S s1326;
      {
        zf::Acc acc1330(st);
        for (zf::Arcs it1327(st, t1316); it1327.next();) {
          if (!(it1327.label == 2)) continue;
          rt.tick();
          const zf::Label h1328 = it1327.label;
          const zf::S t1329 = it1327.target;
          const zf::S s1332 = r17(rt, K6, t1329);
          const zf::S r1331 = s1332;
          acc1330.add(r1331);
        }
        s1326 = acc1330.done();
      }
      const zf::S r1318 = zf::mat(st, zf::uni(zf::base(s1319), zf::base(s1326)));
      acc1317.add(r1318);
    }
    s1313 = acc1317.done();
  }
  zf::S s1333;
  {
    zf::Acc acc1337(st);
    for (zf::Arcs it1334(st, s1249); it1334.next();) {
      if (!(it1334.label == 1)) continue;
      rt.tick();
      const zf::Label h1335 = it1334.label;
      const zf::S t1336 = it1334.target;
      zf::S s1339;
      {
        zf::Acc acc1343(st);
        for (zf::Arcs it1340(st, t1336); it1340.next();) {
          if (!(it1340.label == 1)) continue;
          rt.tick();
          const zf::Label h1341 = it1340.label;
          const zf::S t1342 = it1340.target;
          const zf::S s1345 = r18(rt, K0, t1342);
          const zf::S r1344 = s1345;
          acc1343.add(r1344);
        }
        s1339 = acc1343.done();
      }
      zf::S s1346;
      {
        zf::Acc acc1350(st);
        for (zf::Arcs it1347(st, t1336); it1347.next();) {
          if (!(it1347.label == 2)) continue;
          rt.tick();
          const zf::Label h1348 = it1347.label;
          const zf::S t1349 = it1347.target;
          zf::S s1352;
          {
            zf::Acc acc1356(st);
            for (zf::Arcs it1353(st, t1349); it1353.next();) {
              if (!(it1353.label == 1)) continue;
              rt.tick();
              const zf::Label h1354 = it1353.label;
              const zf::S t1355 = it1353.target;
              zf::S s1358;
              {
                zf::Acc acc1362(st);
                for (zf::Arcs it1359(st, t1355); it1359.next();) {
                  if (!(it1359.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1360 = it1359.label;
                  const zf::S t1361 = it1359.target;
                  zf::S s1364;
                  {
                    zf::Acc acc1368(st);
                    for (zf::Arcs it1365(st, t1361); it1365.next();) {
                      if (!(it1365.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1366 = it1365.label;
                      const zf::S t1367 = it1365.target;
                      zf::S s1370;
                      {
                        zf::Acc acc1374(st);
                        for (zf::Arcs it1371(st, t1367); it1371.next();) {
                          if (!(it1371.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1372 = it1371.label;
                          const zf::S t1373 = it1371.target;
                          const zf::S s1376 = r19(rt, K2, t1373);
                          const zf::S r1375 = s1376;
                          acc1374.add(r1375);
                        }
                        s1370 = acc1374.done();
                      }
                      const zf::S r1369 = s1370;
                      acc1368.add(r1369);
                    }
                    s1364 = acc1368.done();
                  }
                  const zf::S r1363 = s1364;
                  acc1362.add(r1363);
                }
                s1358 = acc1362.done();
              }
              zf::S s1377;
              {
                zf::Acc acc1381(st);
                for (zf::Arcs it1378(st, t1355); it1378.next();) {
                  if (!(it1378.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1379 = it1378.label;
                  const zf::S t1380 = it1378.target;
                  zf::S s1383;
                  {
                    zf::Acc acc1387(st);
                    for (zf::Arcs it1384(st, t1380); it1384.next();) {
                      if (!(it1384.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1385 = it1384.label;
                      const zf::S t1386 = it1384.target;
                      const zf::S s1389 = r19(rt, K3, t1386);
                      const zf::S r1388 = s1389;
                      acc1387.add(r1388);
                    }
                    s1383 = acc1387.done();
                  }
                  const zf::S r1382 = s1383;
                  acc1381.add(r1382);
                }
                s1377 = acc1381.done();
              }
              const zf::S r1357 = zf::mat(st, zf::uni(zf::base(s1358), zf::base(s1377)));
              acc1356.add(r1357);
            }
            s1352 = acc1356.done();
          }
          zf::S s1390;
          {
            zf::Acc acc1394(st);
            for (zf::Arcs it1391(st, t1349); it1391.next();) {
              if (!(it1391.label == 2)) continue;
              rt.tick();
              const zf::Label h1392 = it1391.label;
              const zf::S t1393 = it1391.target;
              const zf::S s1396 = r19(rt, K4, t1393);
              const zf::S r1395 = s1396;
              acc1394.add(r1395);
            }
            s1390 = acc1394.done();
          }
          const zf::S r1351 = zf::mat(st, zf::uni(zf::base(s1352), zf::base(s1390)));
          acc1350.add(r1351);
        }
        s1346 = acc1350.done();
      }
      const zf::S r1338 = zf::mat(st, zf::uni(zf::base(s1339), zf::base(s1346)));
      acc1337.add(r1338);
    }
    s1333 = acc1337.done();
  }
  zf::S s1397;
  {
    zf::Acc acc1401(st);
    for (zf::Arcs it1398(st, s1249); it1398.next();) {
      if (!(it1398.label == 2)) continue;
      rt.tick();
      const zf::Label h1399 = it1398.label;
      const zf::S t1400 = it1398.target;
      zf::S s1403;
      {
        zf::Acc acc1407(st);
        for (zf::Arcs it1404(st, t1400); it1404.next();) {
          if (!(it1404.label == 1)) continue;
          rt.tick();
          const zf::Label h1405 = it1404.label;
          const zf::S t1406 = it1404.target;
          const zf::S s1409 = r18(rt, K5, t1406);
          const zf::S r1408 = s1409;
          acc1407.add(r1408);
        }
        s1403 = acc1407.done();
      }
      zf::S s1410;
      {
        zf::Acc acc1414(st);
        for (zf::Arcs it1411(st, t1400); it1411.next();) {
          if (!(it1411.label == 2)) continue;
          rt.tick();
          const zf::Label h1412 = it1411.label;
          const zf::S t1413 = it1411.target;
          const zf::S s1416 = r19(rt, K6, t1413);
          const zf::S r1415 = s1416;
          acc1414.add(r1415);
        }
        s1410 = acc1414.done();
      }
      const zf::S r1402 = zf::mat(st, zf::uni(zf::base(s1403), zf::base(s1410)));
      acc1401.add(r1402);
    }
    s1397 = acc1401.done();
  }
  zf::S s1417;
  {
    zf::Acc acc1421(st);
    for (zf::Arcs it1418(st, s1249); it1418.next();) {
      if (!(it1418.label == 1)) continue;
      rt.tick();
      const zf::Label h1419 = it1418.label;
      const zf::S t1420 = it1418.target;
      zf::S s1423;
      {
        zf::Acc acc1427(st);
        for (zf::Arcs it1424(st, t1420); it1424.next();) {
          if (!(it1424.label == 1)) continue;
          rt.tick();
          const zf::Label h1425 = it1424.label;
          const zf::S t1426 = it1424.target;
          const zf::S s1429 = r20(rt, K0, t1426);
          const zf::S r1428 = s1429;
          acc1427.add(r1428);
        }
        s1423 = acc1427.done();
      }
      zf::S s1430;
      {
        zf::Acc acc1434(st);
        for (zf::Arcs it1431(st, t1420); it1431.next();) {
          if (!(it1431.label == 2)) continue;
          rt.tick();
          const zf::Label h1432 = it1431.label;
          const zf::S t1433 = it1431.target;
          zf::S s1436;
          {
            zf::Acc acc1440(st);
            for (zf::Arcs it1437(st, t1433); it1437.next();) {
              if (!(it1437.label == 1)) continue;
              rt.tick();
              const zf::Label h1438 = it1437.label;
              const zf::S t1439 = it1437.target;
              zf::S s1442;
              {
                zf::Acc acc1446(st);
                for (zf::Arcs it1443(st, t1439); it1443.next();) {
                  if (!(it1443.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1444 = it1443.label;
                  const zf::S t1445 = it1443.target;
                  zf::S s1448;
                  {
                    zf::Acc acc1452(st);
                    for (zf::Arcs it1449(st, t1445); it1449.next();) {
                      if (!(it1449.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1450 = it1449.label;
                      const zf::S t1451 = it1449.target;
                      zf::S s1454;
                      {
                        zf::Acc acc1458(st);
                        for (zf::Arcs it1455(st, t1451); it1455.next();) {
                          if (!(it1455.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1456 = it1455.label;
                          const zf::S t1457 = it1455.target;
                          const zf::S s1460 = r21(rt, K2, t1457);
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
              zf::S s1461;
              {
                zf::Acc acc1465(st);
                for (zf::Arcs it1462(st, t1439); it1462.next();) {
                  if (!(it1462.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1463 = it1462.label;
                  const zf::S t1464 = it1462.target;
                  zf::S s1467;
                  {
                    zf::Acc acc1471(st);
                    for (zf::Arcs it1468(st, t1464); it1468.next();) {
                      if (!(it1468.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1469 = it1468.label;
                      const zf::S t1470 = it1468.target;
                      const zf::S s1473 = r21(rt, K3, t1470);
                      const zf::S r1472 = s1473;
                      acc1471.add(r1472);
                    }
                    s1467 = acc1471.done();
                  }
                  const zf::S r1466 = s1467;
                  acc1465.add(r1466);
                }
                s1461 = acc1465.done();
              }
              const zf::S r1441 = zf::mat(st, zf::uni(zf::base(s1442), zf::base(s1461)));
              acc1440.add(r1441);
            }
            s1436 = acc1440.done();
          }
          zf::S s1474;
          {
            zf::Acc acc1478(st);
            for (zf::Arcs it1475(st, t1433); it1475.next();) {
              if (!(it1475.label == 2)) continue;
              rt.tick();
              const zf::Label h1476 = it1475.label;
              const zf::S t1477 = it1475.target;
              const zf::S s1480 = r21(rt, K4, t1477);
              const zf::S r1479 = s1480;
              acc1478.add(r1479);
            }
            s1474 = acc1478.done();
          }
          const zf::S r1435 = zf::mat(st, zf::uni(zf::base(s1436), zf::base(s1474)));
          acc1434.add(r1435);
        }
        s1430 = acc1434.done();
      }
      const zf::S r1422 = zf::mat(st, zf::uni(zf::base(s1423), zf::base(s1430)));
      acc1421.add(r1422);
    }
    s1417 = acc1421.done();
  }
  zf::S s1481;
  {
    zf::Acc acc1485(st);
    for (zf::Arcs it1482(st, s1249); it1482.next();) {
      if (!(it1482.label == 2)) continue;
      rt.tick();
      const zf::Label h1483 = it1482.label;
      const zf::S t1484 = it1482.target;
      zf::S s1487;
      {
        zf::Acc acc1491(st);
        for (zf::Arcs it1488(st, t1484); it1488.next();) {
          if (!(it1488.label == 1)) continue;
          rt.tick();
          const zf::Label h1489 = it1488.label;
          const zf::S t1490 = it1488.target;
          const zf::S s1493 = r20(rt, K5, t1490);
          const zf::S r1492 = s1493;
          acc1491.add(r1492);
        }
        s1487 = acc1491.done();
      }
      zf::S s1494;
      {
        zf::Acc acc1498(st);
        for (zf::Arcs it1495(st, t1484); it1495.next();) {
          if (!(it1495.label == 2)) continue;
          rt.tick();
          const zf::Label h1496 = it1495.label;
          const zf::S t1497 = it1495.target;
          const zf::S s1500 = r21(rt, K6, t1497);
          const zf::S r1499 = s1500;
          acc1498.add(r1499);
        }
        s1494 = acc1498.done();
      }
      const zf::S r1486 = zf::mat(st, zf::uni(zf::base(s1487), zf::base(s1494)));
      acc1485.add(r1486);
    }
    s1481 = acc1485.done();
  }
  zf::S s1501;
  {
    zf::Acc acc1505(st);
    for (zf::Arcs it1502(st, s1249); it1502.next();) {
      if (!(it1502.label == 1)) continue;
      rt.tick();
      const zf::Label h1503 = it1502.label;
      const zf::S t1504 = it1502.target;
      zf::S s1507;
      {
        zf::Acc acc1511(st);
        for (zf::Arcs it1508(st, t1504); it1508.next();) {
          if (!(it1508.label == 1)) continue;
          rt.tick();
          const zf::Label h1509 = it1508.label;
          const zf::S t1510 = it1508.target;
          const zf::S s1513 = r22(rt, K0, t1510);
          const zf::S r1512 = s1513;
          acc1511.add(r1512);
        }
        s1507 = acc1511.done();
      }
      zf::S s1514;
      {
        zf::Acc acc1518(st);
        for (zf::Arcs it1515(st, t1504); it1515.next();) {
          if (!(it1515.label == 2)) continue;
          rt.tick();
          const zf::Label h1516 = it1515.label;
          const zf::S t1517 = it1515.target;
          zf::S s1520;
          {
            zf::Acc acc1524(st);
            for (zf::Arcs it1521(st, t1517); it1521.next();) {
              if (!(it1521.label == 1)) continue;
              rt.tick();
              const zf::Label h1522 = it1521.label;
              const zf::S t1523 = it1521.target;
              zf::S s1526;
              {
                zf::Acc acc1530(st);
                for (zf::Arcs it1527(st, t1523); it1527.next();) {
                  if (!(it1527.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1528 = it1527.label;
                  const zf::S t1529 = it1527.target;
                  zf::S s1532;
                  {
                    zf::Acc acc1536(st);
                    for (zf::Arcs it1533(st, t1529); it1533.next();) {
                      if (!(it1533.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1534 = it1533.label;
                      const zf::S t1535 = it1533.target;
                      zf::S s1538;
                      {
                        zf::Acc acc1542(st);
                        for (zf::Arcs it1539(st, t1535); it1539.next();) {
                          if (!(it1539.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1540 = it1539.label;
                          const zf::S t1541 = it1539.target;
                          const zf::S s1544 = r23(rt, K2, t1541);
                          const zf::S r1543 = s1544;
                          acc1542.add(r1543);
                        }
                        s1538 = acc1542.done();
                      }
                      const zf::S r1537 = s1538;
                      acc1536.add(r1537);
                    }
                    s1532 = acc1536.done();
                  }
                  const zf::S r1531 = s1532;
                  acc1530.add(r1531);
                }
                s1526 = acc1530.done();
              }
              zf::S s1545;
              {
                zf::Acc acc1549(st);
                for (zf::Arcs it1546(st, t1523); it1546.next();) {
                  if (!(it1546.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1547 = it1546.label;
                  const zf::S t1548 = it1546.target;
                  zf::S s1551;
                  {
                    zf::Acc acc1555(st);
                    for (zf::Arcs it1552(st, t1548); it1552.next();) {
                      if (!(it1552.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1553 = it1552.label;
                      const zf::S t1554 = it1552.target;
                      const zf::S s1557 = r23(rt, K3, t1554);
                      const zf::S r1556 = s1557;
                      acc1555.add(r1556);
                    }
                    s1551 = acc1555.done();
                  }
                  const zf::S r1550 = s1551;
                  acc1549.add(r1550);
                }
                s1545 = acc1549.done();
              }
              const zf::S r1525 = zf::mat(st, zf::uni(zf::base(s1526), zf::base(s1545)));
              acc1524.add(r1525);
            }
            s1520 = acc1524.done();
          }
          zf::S s1558;
          {
            zf::Acc acc1562(st);
            for (zf::Arcs it1559(st, t1517); it1559.next();) {
              if (!(it1559.label == 2)) continue;
              rt.tick();
              const zf::Label h1560 = it1559.label;
              const zf::S t1561 = it1559.target;
              const zf::S s1564 = r23(rt, K4, t1561);
              const zf::S r1563 = s1564;
              acc1562.add(r1563);
            }
            s1558 = acc1562.done();
          }
          const zf::S r1519 = zf::mat(st, zf::uni(zf::base(s1520), zf::base(s1558)));
          acc1518.add(r1519);
        }
        s1514 = acc1518.done();
      }
      const zf::S r1506 = zf::mat(st, zf::uni(zf::base(s1507), zf::base(s1514)));
      acc1505.add(r1506);
    }
    s1501 = acc1505.done();
  }
  zf::S s1565;
  {
    zf::Acc acc1569(st);
    for (zf::Arcs it1566(st, s1249); it1566.next();) {
      if (!(it1566.label == 2)) continue;
      rt.tick();
      const zf::Label h1567 = it1566.label;
      const zf::S t1568 = it1566.target;
      zf::S s1571;
      {
        zf::Acc acc1575(st);
        for (zf::Arcs it1572(st, t1568); it1572.next();) {
          if (!(it1572.label == 1)) continue;
          rt.tick();
          const zf::Label h1573 = it1572.label;
          const zf::S t1574 = it1572.target;
          const zf::S s1577 = r22(rt, K5, t1574);
          const zf::S r1576 = s1577;
          acc1575.add(r1576);
        }
        s1571 = acc1575.done();
      }
      zf::S s1578;
      {
        zf::Acc acc1582(st);
        for (zf::Arcs it1579(st, t1568); it1579.next();) {
          if (!(it1579.label == 2)) continue;
          rt.tick();
          const zf::Label h1580 = it1579.label;
          const zf::S t1581 = it1579.target;
          const zf::S s1584 = r23(rt, K6, t1581);
          const zf::S r1583 = s1584;
          acc1582.add(r1583);
        }
        s1578 = acc1582.done();
      }
      const zf::S r1570 = zf::mat(st, zf::uni(zf::base(s1571), zf::base(s1578)));
      acc1569.add(r1570);
    }
    s1565 = acc1569.done();
  }
  const zf::S s1585 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(b1), zf::mat(st, zf::uni(zf::base(s1246), zf::base(s1313))))), zf::mat(st, zf::cat(zf::base(b2), zf::mat(st, zf::uni(zf::base(s1333), zf::base(s1397))))), zf::mat(st, zf::cat(zf::base(b3), zf::mat(st, zf::uni(zf::base(s1417), zf::base(s1481))))), zf::mat(st, zf::cat(zf::base(b4), zf::mat(st, zf::uni(zf::base(s1501), zf::base(s1565)))))}));
  zf::S s1245;
  {
    zf::Acc acc1589(st);
    for (zf::Arcs it1586(st, s1585); it1586.next();) {
      if (!(it1586.label == 1)) continue;
      rt.tick();
      const zf::Label h1587 = it1586.label;
      const zf::S t1588 = it1586.target;
      zf::S s1591;
      {
        zf::Acc acc1595(st);
        for (zf::Arcs it1592(st, t1588); it1592.next();) {
          if (!(it1592.label == 1)) continue;
          rt.tick();
          const zf::Label h1593 = it1592.label;
          const zf::S t1594 = it1592.target;
          const zf::S s1597 = r24(rt, K0, a3, t1594, b5, b6);
          const zf::S r1596 = s1597;
          acc1595.add(r1596);
        }
        s1591 = acc1595.done();
      }
      zf::S s1598;
      {
        zf::Acc acc1602(st);
        for (zf::Arcs it1599(st, t1588); it1599.next();) {
          if (!(it1599.label == 2)) continue;
          rt.tick();
          const zf::Label h1600 = it1599.label;
          const zf::S t1601 = it1599.target;
          zf::S s1604;
          {
            zf::Acc acc1608(st);
            for (zf::Arcs it1605(st, t1601); it1605.next();) {
              if (!(it1605.label == 1)) continue;
              rt.tick();
              const zf::Label h1606 = it1605.label;
              const zf::S t1607 = it1605.target;
              zf::S s1610;
              {
                zf::Acc acc1614(st);
                for (zf::Arcs it1611(st, t1607); it1611.next();) {
                  if (!(it1611.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1612 = it1611.label;
                  const zf::S t1613 = it1611.target;
                  zf::S s1616;
                  {
                    zf::Acc acc1620(st);
                    for (zf::Arcs it1617(st, t1613); it1617.next();) {
                      if (!(it1617.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1618 = it1617.label;
                      const zf::S t1619 = it1617.target;
                      zf::S s1622;
                      {
                        zf::Acc acc1626(st);
                        for (zf::Arcs it1623(st, t1619); it1623.next();) {
                          if (!(it1623.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1624 = it1623.label;
                          const zf::S t1625 = it1623.target;
                          const zf::S s1628 = r25(rt, K2, a3, t1625, b5, b6);
                          const zf::S r1627 = s1628;
                          acc1626.add(r1627);
                        }
                        s1622 = acc1626.done();
                      }
                      const zf::S r1621 = s1622;
                      acc1620.add(r1621);
                    }
                    s1616 = acc1620.done();
                  }
                  const zf::S r1615 = s1616;
                  acc1614.add(r1615);
                }
                s1610 = acc1614.done();
              }
              zf::S s1629;
              {
                zf::Acc acc1633(st);
                for (zf::Arcs it1630(st, t1607); it1630.next();) {
                  if (!(it1630.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1631 = it1630.label;
                  const zf::S t1632 = it1630.target;
                  zf::S s1635;
                  {
                    zf::Acc acc1639(st);
                    for (zf::Arcs it1636(st, t1632); it1636.next();) {
                      if (!(it1636.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1637 = it1636.label;
                      const zf::S t1638 = it1636.target;
                      const zf::S s1641 = r25(rt, K3, a3, t1638, b5, b6);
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
              const zf::S r1609 = zf::mat(st, zf::uni(zf::base(s1610), zf::base(s1629)));
              acc1608.add(r1609);
            }
            s1604 = acc1608.done();
          }
          zf::S s1642;
          {
            zf::Acc acc1646(st);
            for (zf::Arcs it1643(st, t1601); it1643.next();) {
              if (!(it1643.label == 2)) continue;
              rt.tick();
              const zf::Label h1644 = it1643.label;
              const zf::S t1645 = it1643.target;
              const zf::S s1648 = r25(rt, K4, a3, t1645, b5, b6);
              const zf::S r1647 = s1648;
              acc1646.add(r1647);
            }
            s1642 = acc1646.done();
          }
          const zf::S r1603 = zf::mat(st, zf::uni(zf::base(s1604), zf::base(s1642)));
          acc1602.add(r1603);
        }
        s1598 = acc1602.done();
      }
      const zf::S r1590 = zf::mat(st, zf::uni(zf::base(s1591), zf::base(s1598)));
      acc1589.add(r1590);
    }
    s1245 = acc1589.done();
  }
  zf::S s1649;
  {
    zf::Acc acc1653(st);
    for (zf::Arcs it1650(st, s1585); it1650.next();) {
      if (!(it1650.label == 2)) continue;
      rt.tick();
      const zf::Label h1651 = it1650.label;
      const zf::S t1652 = it1650.target;
      zf::S s1655;
      {
        zf::Acc acc1659(st);
        for (zf::Arcs it1656(st, t1652); it1656.next();) {
          if (!(it1656.label == 1)) continue;
          rt.tick();
          const zf::Label h1657 = it1656.label;
          const zf::S t1658 = it1656.target;
          const zf::S s1661 = r24(rt, K5, a3, t1658, b5, b6);
          const zf::S r1660 = s1661;
          acc1659.add(r1660);
        }
        s1655 = acc1659.done();
      }
      zf::S s1662;
      {
        zf::Acc acc1666(st);
        for (zf::Arcs it1663(st, t1652); it1663.next();) {
          if (!(it1663.label == 2)) continue;
          rt.tick();
          const zf::Label h1664 = it1663.label;
          const zf::S t1665 = it1663.target;
          const zf::S s1668 = r25(rt, K6, a3, t1665, b5, b6);
          const zf::S r1667 = s1668;
          acc1666.add(r1667);
        }
        s1662 = acc1666.done();
      }
      const zf::S r1654 = zf::mat(st, zf::uni(zf::base(s1655), zf::base(s1662)));
      acc1653.add(r1654);
    }
    s1649 = acc1653.done();
  }
  const zf::S s1669 = zf::mat(st, zf::uni(zf::base(s1245), zf::base(s1649)));
  zf::S s1244;
  {
    zf::Acc acc1673(st);
    for (zf::Arcs it1670(st, s1669); it1670.next();) {
      if (!(it1670.label == 1)) continue;
      rt.tick();
      const zf::Label h1671 = it1670.label;
      const zf::S t1672 = it1670.target;
      zf::S s1675;
      {
        zf::Acc acc1679(st);
        for (zf::Arcs it1676(st, t1672); it1676.next();) {
          if (!(it1676.label == 1)) continue;
          rt.tick();
          const zf::Label h1677 = it1676.label;
          const zf::S t1678 = it1676.target;
          const zf::S s1681 = r26(rt, K0, a3, t1678, b7);
          const zf::S r1680 = s1681;
          acc1679.add(r1680);
        }
        s1675 = acc1679.done();
      }
      zf::S s1682;
      {
        zf::Acc acc1686(st);
        for (zf::Arcs it1683(st, t1672); it1683.next();) {
          if (!(it1683.label == 2)) continue;
          rt.tick();
          const zf::Label h1684 = it1683.label;
          const zf::S t1685 = it1683.target;
          zf::S s1688;
          {
            zf::Acc acc1692(st);
            for (zf::Arcs it1689(st, t1685); it1689.next();) {
              if (!(it1689.label == 1)) continue;
              rt.tick();
              const zf::Label h1690 = it1689.label;
              const zf::S t1691 = it1689.target;
              zf::S s1694;
              {
                zf::Acc acc1698(st);
                for (zf::Arcs it1695(st, t1691); it1695.next();) {
                  if (!(it1695.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1696 = it1695.label;
                  const zf::S t1697 = it1695.target;
                  zf::S s1700;
                  {
                    zf::Acc acc1704(st);
                    for (zf::Arcs it1701(st, t1697); it1701.next();) {
                      if (!(it1701.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1702 = it1701.label;
                      const zf::S t1703 = it1701.target;
                      zf::S s1706;
                      {
                        zf::Acc acc1710(st);
                        for (zf::Arcs it1707(st, t1703); it1707.next();) {
                          if (!(it1707.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1708 = it1707.label;
                          const zf::S t1709 = it1707.target;
                          const zf::S s1712 = r27(rt, K2, a3, t1709, b7);
                          const zf::S r1711 = s1712;
                          acc1710.add(r1711);
                        }
                        s1706 = acc1710.done();
                      }
                      const zf::S r1705 = s1706;
                      acc1704.add(r1705);
                    }
                    s1700 = acc1704.done();
                  }
                  const zf::S r1699 = s1700;
                  acc1698.add(r1699);
                }
                s1694 = acc1698.done();
              }
              zf::S s1713;
              {
                zf::Acc acc1717(st);
                for (zf::Arcs it1714(st, t1691); it1714.next();) {
                  if (!(it1714.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1715 = it1714.label;
                  const zf::S t1716 = it1714.target;
                  zf::S s1719;
                  {
                    zf::Acc acc1723(st);
                    for (zf::Arcs it1720(st, t1716); it1720.next();) {
                      if (!(it1720.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1721 = it1720.label;
                      const zf::S t1722 = it1720.target;
                      const zf::S s1725 = r27(rt, K3, a3, t1722, b7);
                      const zf::S r1724 = s1725;
                      acc1723.add(r1724);
                    }
                    s1719 = acc1723.done();
                  }
                  const zf::S r1718 = s1719;
                  acc1717.add(r1718);
                }
                s1713 = acc1717.done();
              }
              const zf::S r1693 = zf::mat(st, zf::uni(zf::base(s1694), zf::base(s1713)));
              acc1692.add(r1693);
            }
            s1688 = acc1692.done();
          }
          zf::S s1726;
          {
            zf::Acc acc1730(st);
            for (zf::Arcs it1727(st, t1685); it1727.next();) {
              if (!(it1727.label == 2)) continue;
              rt.tick();
              const zf::Label h1728 = it1727.label;
              const zf::S t1729 = it1727.target;
              const zf::S s1732 = r27(rt, K4, a3, t1729, b7);
              const zf::S r1731 = s1732;
              acc1730.add(r1731);
            }
            s1726 = acc1730.done();
          }
          const zf::S r1687 = zf::mat(st, zf::uni(zf::base(s1688), zf::base(s1726)));
          acc1686.add(r1687);
        }
        s1682 = acc1686.done();
      }
      const zf::S r1674 = zf::mat(st, zf::uni(zf::base(s1675), zf::base(s1682)));
      acc1673.add(r1674);
    }
    s1244 = acc1673.done();
  }
  zf::S s1733;
  {
    zf::Acc acc1737(st);
    for (zf::Arcs it1734(st, s1669); it1734.next();) {
      if (!(it1734.label == 2)) continue;
      rt.tick();
      const zf::Label h1735 = it1734.label;
      const zf::S t1736 = it1734.target;
      zf::S s1739;
      {
        zf::Acc acc1743(st);
        for (zf::Arcs it1740(st, t1736); it1740.next();) {
          if (!(it1740.label == 1)) continue;
          rt.tick();
          const zf::Label h1741 = it1740.label;
          const zf::S t1742 = it1740.target;
          const zf::S s1745 = r26(rt, K5, a3, t1742, b7);
          const zf::S r1744 = s1745;
          acc1743.add(r1744);
        }
        s1739 = acc1743.done();
      }
      zf::S s1746;
      {
        zf::Acc acc1750(st);
        for (zf::Arcs it1747(st, t1736); it1747.next();) {
          if (!(it1747.label == 2)) continue;
          rt.tick();
          const zf::Label h1748 = it1747.label;
          const zf::S t1749 = it1747.target;
          const zf::S s1752 = r27(rt, K6, a3, t1749, b7);
          const zf::S r1751 = s1752;
          acc1750.add(r1751);
        }
        s1746 = acc1750.done();
      }
      const zf::S r1738 = zf::mat(st, zf::uni(zf::base(s1739), zf::base(s1746)));
      acc1737.add(r1738);
    }
    s1733 = acc1737.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1244), zf::base(s1733)));
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1753;
  {
    zf::Acc acc1757(st);
    for (zf::Arcs it1754(st, b0); it1754.next();) {
      if (!(it1754.label == 1)) continue;
      rt.tick();
      const zf::Label h1755 = it1754.label;
      const zf::S t1756 = it1754.target;
      zf::S s1759;
      {
        zf::Acc acc1763(st);
        for (zf::Arcs it1760(st, t1756); it1760.next();) {
          if (!(it1760.label == 1)) continue;
          rt.tick();
          const zf::Label h1761 = it1760.label;
          const zf::S t1762 = it1760.target;
          zf::S s1765;
          {
            zf::Acc acc1769(st);
            for (zf::Arcs it1766(st, t1762); it1766.next();) {
              if (!(it1766.label == 2)) continue;
              rt.tick();
              const zf::Label h1767 = it1766.label;
              const zf::S t1768 = it1766.target;
              zf::S s1771;
              {
                zf::Acc acc1775(st);
                for (zf::Arcs it1772(st, t1768); it1772.next();) {
                  if (!(it1772.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1773 = it1772.label;
                  const zf::S t1774 = it1772.target;
                  const zf::Path p1777 = zf::Path::cat(a0, K7);
                  const zf::S s1778 = r17(rt, p1777, t1774);
                  const zf::S r1776 = s1778;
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
      zf::S s1779;
      {
        zf::Acc acc1783(st);
        for (zf::Arcs it1780(st, t1756); it1780.next();) {
          if (!(it1780.label == 2)) continue;
          rt.tick();
          const zf::Label h1781 = it1780.label;
          const zf::S t1782 = it1780.target;
          zf::S s1785;
          {
            zf::Acc acc1789(st);
            for (zf::Arcs it1786(st, t1782); it1786.next();) {
              if (!(it1786.label == 2)) continue;
              rt.tick();
              const zf::Label h1787 = it1786.label;
              const zf::S t1788 = it1786.target;
              const zf::Path p1791 = zf::Path::cat(a0, K4);
              const zf::S s1792 = r17(rt, p1791, t1788);
              const zf::S r1790 = s1792;
              acc1789.add(r1790);
            }
            s1785 = acc1789.done();
          }
          const zf::S r1784 = s1785;
          acc1783.add(r1784);
        }
        s1779 = acc1783.done();
      }
      const zf::S r1758 = zf::mat(st, zf::uni(zf::base(s1759), zf::base(s1779)));
      acc1757.add(r1758);
    }
    s1753 = acc1757.done();
  }
  zf::S s1793;
  {
    zf::Acc acc1797(st);
    for (zf::Arcs it1794(st, b0); it1794.next();) {
      if (!(it1794.label == 2)) continue;
      rt.tick();
      const zf::Label h1795 = it1794.label;
      const zf::S t1796 = it1794.target;
      zf::S s1799;
      {
        zf::Acc acc1803(st);
        for (zf::Arcs it1800(st, t1796); it1800.next();) {
          if (!(it1800.label == 1)) continue;
          rt.tick();
          const zf::Label h1801 = it1800.label;
          const zf::S t1802 = it1800.target;
          zf::S s1805;
          {
            zf::Acc acc1809(st);
            for (zf::Arcs it1806(st, t1802); it1806.next();) {
              if (!(it1806.label == 2)) continue;
              rt.tick();
              const zf::Label h1807 = it1806.label;
              const zf::S t1808 = it1806.target;
              zf::S s1811;
              {
                zf::Acc acc1815(st);
                for (zf::Arcs it1812(st, t1808); it1812.next();) {
                  if (!(it1812.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1813 = it1812.label;
                  const zf::S t1814 = it1812.target;
                  const zf::Path p1817 = zf::Path::cat(a0, K8);
                  const zf::S s1818 = r17(rt, p1817, t1814);
                  const zf::S r1816 = s1818;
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
      zf::S s1819;
      {
        zf::Acc acc1823(st);
        for (zf::Arcs it1820(st, t1796); it1820.next();) {
          if (!(it1820.label == 2)) continue;
          rt.tick();
          const zf::Label h1821 = it1820.label;
          const zf::S t1822 = it1820.target;
          const zf::Path p1825 = zf::Path::cat(a0, K6);
          const zf::S s1826 = r17(rt, p1825, t1822);
          const zf::S r1824 = s1826;
          acc1823.add(r1824);
        }
        s1819 = acc1823.done();
      }
      const zf::S r1798 = zf::mat(st, zf::uni(zf::base(s1799), zf::base(s1819)));
      acc1797.add(r1798);
    }
    s1793 = acc1797.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1753), zf::base(s1793)));
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1827;
  {
    zf::Acc acc1831(st);
    for (zf::Arcs it1828(st, b0); it1828.next();) {
      if (!(it1828.label == 1)) continue;
      rt.tick();
      const zf::Label h1829 = it1828.label;
      const zf::S t1830 = it1828.target;
      zf::S s1833;
      {
        zf::Acc acc1837(st);
        for (zf::Arcs it1834(st, t1830); it1834.next();) {
          if (!(it1834.label == 1)) continue;
          rt.tick();
          const zf::Label h1835 = it1834.label;
          const zf::S t1836 = it1834.target;
          const zf::S s1839 = r28(rt, K0, a0, t1836);
          const zf::S r1838 = s1839;
          acc1837.add(r1838);
        }
        s1833 = acc1837.done();
      }
      zf::S s1840;
      {
        zf::Acc acc1844(st);
        for (zf::Arcs it1841(st, t1830); it1841.next();) {
          if (!(it1841.label == 2)) continue;
          rt.tick();
          const zf::Label h1842 = it1841.label;
          const zf::S t1843 = it1841.target;
          zf::S s1846;
          {
            zf::Acc acc1850(st);
            for (zf::Arcs it1847(st, t1843); it1847.next();) {
              if (!(it1847.label == 1)) continue;
              rt.tick();
              const zf::Label h1848 = it1847.label;
              const zf::S t1849 = it1847.target;
              zf::S s1852;
              {
                zf::Acc acc1856(st);
                for (zf::Arcs it1853(st, t1849); it1853.next();) {
                  if (!(it1853.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1854 = it1853.label;
                  const zf::S t1855 = it1853.target;
                  zf::S s1858;
                  {
                    zf::Acc acc1862(st);
                    for (zf::Arcs it1859(st, t1855); it1859.next();) {
                      if (!(it1859.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1860 = it1859.label;
                      const zf::S t1861 = it1859.target;
                      zf::S s1864;
                      {
                        zf::Acc acc1868(st);
                        for (zf::Arcs it1865(st, t1861); it1865.next();) {
                          if (!(it1865.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1866 = it1865.label;
                          const zf::S t1867 = it1865.target;
                          const zf::S s1870 = r29(rt, K2, a0, t1867);
                          const zf::S r1869 = s1870;
                          acc1868.add(r1869);
                        }
                        s1864 = acc1868.done();
                      }
                      const zf::S r1863 = s1864;
                      acc1862.add(r1863);
                    }
                    s1858 = acc1862.done();
                  }
                  const zf::S r1857 = s1858;
                  acc1856.add(r1857);
                }
                s1852 = acc1856.done();
              }
              zf::S s1871;
              {
                zf::Acc acc1875(st);
                for (zf::Arcs it1872(st, t1849); it1872.next();) {
                  if (!(it1872.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1873 = it1872.label;
                  const zf::S t1874 = it1872.target;
                  zf::S s1877;
                  {
                    zf::Acc acc1881(st);
                    for (zf::Arcs it1878(st, t1874); it1878.next();) {
                      if (!(it1878.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1879 = it1878.label;
                      const zf::S t1880 = it1878.target;
                      const zf::S s1883 = r29(rt, K3, a0, t1880);
                      const zf::S r1882 = s1883;
                      acc1881.add(r1882);
                    }
                    s1877 = acc1881.done();
                  }
                  const zf::S r1876 = s1877;
                  acc1875.add(r1876);
                }
                s1871 = acc1875.done();
              }
              const zf::S r1851 = zf::mat(st, zf::uni(zf::base(s1852), zf::base(s1871)));
              acc1850.add(r1851);
            }
            s1846 = acc1850.done();
          }
          zf::S s1884;
          {
            zf::Acc acc1888(st);
            for (zf::Arcs it1885(st, t1843); it1885.next();) {
              if (!(it1885.label == 2)) continue;
              rt.tick();
              const zf::Label h1886 = it1885.label;
              const zf::S t1887 = it1885.target;
              const zf::S s1890 = r29(rt, K4, a0, t1887);
              const zf::S r1889 = s1890;
              acc1888.add(r1889);
            }
            s1884 = acc1888.done();
          }
          const zf::S r1845 = zf::mat(st, zf::uni(zf::base(s1846), zf::base(s1884)));
          acc1844.add(r1845);
        }
        s1840 = acc1844.done();
      }
      const zf::S r1832 = zf::mat(st, zf::uni(zf::base(s1833), zf::base(s1840)));
      acc1831.add(r1832);
    }
    s1827 = acc1831.done();
  }
  zf::S s1891;
  {
    zf::Acc acc1895(st);
    for (zf::Arcs it1892(st, b0); it1892.next();) {
      if (!(it1892.label == 2)) continue;
      rt.tick();
      const zf::Label h1893 = it1892.label;
      const zf::S t1894 = it1892.target;
      zf::S s1897;
      {
        zf::Acc acc1901(st);
        for (zf::Arcs it1898(st, t1894); it1898.next();) {
          if (!(it1898.label == 1)) continue;
          rt.tick();
          const zf::Label h1899 = it1898.label;
          const zf::S t1900 = it1898.target;
          const zf::S s1903 = r28(rt, K5, a0, t1900);
          const zf::S r1902 = s1903;
          acc1901.add(r1902);
        }
        s1897 = acc1901.done();
      }
      zf::S s1904;
      {
        zf::Acc acc1908(st);
        for (zf::Arcs it1905(st, t1894); it1905.next();) {
          if (!(it1905.label == 2)) continue;
          rt.tick();
          const zf::Label h1906 = it1905.label;
          const zf::S t1907 = it1905.target;
          const zf::S s1910 = r29(rt, K6, a0, t1907);
          const zf::S r1909 = s1910;
          acc1908.add(r1909);
        }
        s1904 = acc1908.done();
      }
      const zf::S r1896 = zf::mat(st, zf::uni(zf::base(s1897), zf::base(s1904)));
      acc1895.add(r1896);
    }
    s1891 = acc1895.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1827), zf::base(s1891)));
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1911;
  {
    zf::Acc acc1915(st);
    for (zf::Arcs it1912(st, b0); it1912.next();) {
      if (!(it1912.label == 1)) continue;
      rt.tick();
      const zf::Label h1913 = it1912.label;
      const zf::S t1914 = it1912.target;
      zf::S s1917;
      {
        zf::Acc acc1921(st);
        for (zf::Arcs it1918(st, t1914); it1918.next();) {
          if (!(it1918.label == 1)) continue;
          rt.tick();
          const zf::Label h1919 = it1918.label;
          const zf::S t1920 = it1918.target;
          zf::S s1923;
          {
            zf::Acc acc1927(st);
            for (zf::Arcs it1924(st, t1920); it1924.next();) {
              if (!(it1924.label == 2)) continue;
              rt.tick();
              const zf::Label h1925 = it1924.label;
              const zf::S t1926 = it1924.target;
              zf::S s1929;
              {
                zf::Acc acc1933(st);
                for (zf::Arcs it1930(st, t1926); it1930.next();) {
                  if (!(it1930.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1931 = it1930.label;
                  const zf::S t1932 = it1930.target;
                  const zf::Path p1935 = zf::Path::cat(a0, K7);
                  const zf::S s1936 = r19(rt, p1935, t1932);
                  const zf::S r1934 = s1936;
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
      zf::S s1937;
      {
        zf::Acc acc1941(st);
        for (zf::Arcs it1938(st, t1914); it1938.next();) {
          if (!(it1938.label == 2)) continue;
          rt.tick();
          const zf::Label h1939 = it1938.label;
          const zf::S t1940 = it1938.target;
          zf::S s1943;
          {
            zf::Acc acc1947(st);
            for (zf::Arcs it1944(st, t1940); it1944.next();) {
              if (!(it1944.label == 2)) continue;
              rt.tick();
              const zf::Label h1945 = it1944.label;
              const zf::S t1946 = it1944.target;
              const zf::Path p1949 = zf::Path::cat(a0, K4);
              const zf::S s1950 = r19(rt, p1949, t1946);
              const zf::S r1948 = s1950;
              acc1947.add(r1948);
            }
            s1943 = acc1947.done();
          }
          const zf::S r1942 = s1943;
          acc1941.add(r1942);
        }
        s1937 = acc1941.done();
      }
      const zf::S r1916 = zf::mat(st, zf::uni(zf::base(s1917), zf::base(s1937)));
      acc1915.add(r1916);
    }
    s1911 = acc1915.done();
  }
  zf::S s1951;
  {
    zf::Acc acc1955(st);
    for (zf::Arcs it1952(st, b0); it1952.next();) {
      if (!(it1952.label == 2)) continue;
      rt.tick();
      const zf::Label h1953 = it1952.label;
      const zf::S t1954 = it1952.target;
      zf::S s1957;
      {
        zf::Acc acc1961(st);
        for (zf::Arcs it1958(st, t1954); it1958.next();) {
          if (!(it1958.label == 1)) continue;
          rt.tick();
          const zf::Label h1959 = it1958.label;
          const zf::S t1960 = it1958.target;
          zf::S s1963;
          {
            zf::Acc acc1967(st);
            for (zf::Arcs it1964(st, t1960); it1964.next();) {
              if (!(it1964.label == 2)) continue;
              rt.tick();
              const zf::Label h1965 = it1964.label;
              const zf::S t1966 = it1964.target;
              zf::S s1969;
              {
                zf::Acc acc1973(st);
                for (zf::Arcs it1970(st, t1966); it1970.next();) {
                  if (!(it1970.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1971 = it1970.label;
                  const zf::S t1972 = it1970.target;
                  const zf::Path p1975 = zf::Path::cat(a0, K8);
                  const zf::S s1976 = r19(rt, p1975, t1972);
                  const zf::S r1974 = s1976;
                  acc1973.add(r1974);
                }
                s1969 = acc1973.done();
              }
              const zf::S r1968 = s1969;
              acc1967.add(r1968);
            }
            s1963 = acc1967.done();
          }
          const zf::S r1962 = s1963;
          acc1961.add(r1962);
        }
        s1957 = acc1961.done();
      }
      zf::S s1977;
      {
        zf::Acc acc1981(st);
        for (zf::Arcs it1978(st, t1954); it1978.next();) {
          if (!(it1978.label == 2)) continue;
          rt.tick();
          const zf::Label h1979 = it1978.label;
          const zf::S t1980 = it1978.target;
          const zf::Path p1983 = zf::Path::cat(a0, K6);
          const zf::S s1984 = r19(rt, p1983, t1980);
          const zf::S r1982 = s1984;
          acc1981.add(r1982);
        }
        s1977 = acc1981.done();
      }
      const zf::S r1956 = zf::mat(st, zf::uni(zf::base(s1957), zf::base(s1977)));
      acc1955.add(r1956);
    }
    s1951 = acc1955.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1911), zf::base(s1951)));
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1985;
  {
    zf::Acc acc1989(st);
    for (zf::Arcs it1986(st, b0); it1986.next();) {
      if (!(it1986.label == 1)) continue;
      rt.tick();
      const zf::Label h1987 = it1986.label;
      const zf::S t1988 = it1986.target;
      zf::S s1991;
      {
        zf::Acc acc1995(st);
        for (zf::Arcs it1992(st, t1988); it1992.next();) {
          if (!(it1992.label == 1)) continue;
          rt.tick();
          const zf::Label h1993 = it1992.label;
          const zf::S t1994 = it1992.target;
          const zf::S s1997 = r30(rt, K0, a0, t1994);
          const zf::S r1996 = s1997;
          acc1995.add(r1996);
        }
        s1991 = acc1995.done();
      }
      zf::S s1998;
      {
        zf::Acc acc2002(st);
        for (zf::Arcs it1999(st, t1988); it1999.next();) {
          if (!(it1999.label == 2)) continue;
          rt.tick();
          const zf::Label h2000 = it1999.label;
          const zf::S t2001 = it1999.target;
          zf::S s2004;
          {
            zf::Acc acc2008(st);
            for (zf::Arcs it2005(st, t2001); it2005.next();) {
              if (!(it2005.label == 1)) continue;
              rt.tick();
              const zf::Label h2006 = it2005.label;
              const zf::S t2007 = it2005.target;
              zf::S s2010;
              {
                zf::Acc acc2014(st);
                for (zf::Arcs it2011(st, t2007); it2011.next();) {
                  if (!(it2011.label == 1)) continue;
                  rt.tick();
                  const zf::Label h2012 = it2011.label;
                  const zf::S t2013 = it2011.target;
                  zf::S s2016;
                  {
                    zf::Acc acc2020(st);
                    for (zf::Arcs it2017(st, t2013); it2017.next();) {
                      if (!(it2017.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2018 = it2017.label;
                      const zf::S t2019 = it2017.target;
                      zf::S s2022;
                      {
                        zf::Acc acc2026(st);
                        for (zf::Arcs it2023(st, t2019); it2023.next();) {
                          if (!(it2023.label == 2)) continue;
                          rt.tick();
                          const zf::Label h2024 = it2023.label;
                          const zf::S t2025 = it2023.target;
                          const zf::S s2028 = r31(rt, K2, a0, t2025);
                          const zf::S r2027 = s2028;
                          acc2026.add(r2027);
                        }
                        s2022 = acc2026.done();
                      }
                      const zf::S r2021 = s2022;
                      acc2020.add(r2021);
                    }
                    s2016 = acc2020.done();
                  }
                  const zf::S r2015 = s2016;
                  acc2014.add(r2015);
                }
                s2010 = acc2014.done();
              }
              zf::S s2029;
              {
                zf::Acc acc2033(st);
                for (zf::Arcs it2030(st, t2007); it2030.next();) {
                  if (!(it2030.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2031 = it2030.label;
                  const zf::S t2032 = it2030.target;
                  zf::S s2035;
                  {
                    zf::Acc acc2039(st);
                    for (zf::Arcs it2036(st, t2032); it2036.next();) {
                      if (!(it2036.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2037 = it2036.label;
                      const zf::S t2038 = it2036.target;
                      const zf::S s2041 = r31(rt, K3, a0, t2038);
                      const zf::S r2040 = s2041;
                      acc2039.add(r2040);
                    }
                    s2035 = acc2039.done();
                  }
                  const zf::S r2034 = s2035;
                  acc2033.add(r2034);
                }
                s2029 = acc2033.done();
              }
              const zf::S r2009 = zf::mat(st, zf::uni(zf::base(s2010), zf::base(s2029)));
              acc2008.add(r2009);
            }
            s2004 = acc2008.done();
          }
          zf::S s2042;
          {
            zf::Acc acc2046(st);
            for (zf::Arcs it2043(st, t2001); it2043.next();) {
              if (!(it2043.label == 2)) continue;
              rt.tick();
              const zf::Label h2044 = it2043.label;
              const zf::S t2045 = it2043.target;
              const zf::S s2048 = r31(rt, K4, a0, t2045);
              const zf::S r2047 = s2048;
              acc2046.add(r2047);
            }
            s2042 = acc2046.done();
          }
          const zf::S r2003 = zf::mat(st, zf::uni(zf::base(s2004), zf::base(s2042)));
          acc2002.add(r2003);
        }
        s1998 = acc2002.done();
      }
      const zf::S r1990 = zf::mat(st, zf::uni(zf::base(s1991), zf::base(s1998)));
      acc1989.add(r1990);
    }
    s1985 = acc1989.done();
  }
  zf::S s2049;
  {
    zf::Acc acc2053(st);
    for (zf::Arcs it2050(st, b0); it2050.next();) {
      if (!(it2050.label == 2)) continue;
      rt.tick();
      const zf::Label h2051 = it2050.label;
      const zf::S t2052 = it2050.target;
      zf::S s2055;
      {
        zf::Acc acc2059(st);
        for (zf::Arcs it2056(st, t2052); it2056.next();) {
          if (!(it2056.label == 1)) continue;
          rt.tick();
          const zf::Label h2057 = it2056.label;
          const zf::S t2058 = it2056.target;
          const zf::S s2061 = r30(rt, K5, a0, t2058);
          const zf::S r2060 = s2061;
          acc2059.add(r2060);
        }
        s2055 = acc2059.done();
      }
      zf::S s2062;
      {
        zf::Acc acc2066(st);
        for (zf::Arcs it2063(st, t2052); it2063.next();) {
          if (!(it2063.label == 2)) continue;
          rt.tick();
          const zf::Label h2064 = it2063.label;
          const zf::S t2065 = it2063.target;
          const zf::S s2068 = r31(rt, K6, a0, t2065);
          const zf::S r2067 = s2068;
          acc2066.add(r2067);
        }
        s2062 = acc2066.done();
      }
      const zf::S r2054 = zf::mat(st, zf::uni(zf::base(s2055), zf::base(s2062)));
      acc2053.add(r2054);
    }
    s2049 = acc2053.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1985), zf::base(s2049)));
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2069;
  {
    zf::Acc acc2073(st);
    for (zf::Arcs it2070(st, b0); it2070.next();) {
      if (!(it2070.label == 1)) continue;
      rt.tick();
      const zf::Label h2071 = it2070.label;
      const zf::S t2072 = it2070.target;
      zf::S s2075;
      {
        zf::Acc acc2079(st);
        for (zf::Arcs it2076(st, t2072); it2076.next();) {
          if (!(it2076.label == 1)) continue;
          rt.tick();
          const zf::Label h2077 = it2076.label;
          const zf::S t2078 = it2076.target;
          zf::S s2081;
          {
            zf::Acc acc2085(st);
            for (zf::Arcs it2082(st, t2078); it2082.next();) {
              if (!(it2082.label == 2)) continue;
              rt.tick();
              const zf::Label h2083 = it2082.label;
              const zf::S t2084 = it2082.target;
              zf::S s2087;
              {
                zf::Acc acc2091(st);
                for (zf::Arcs it2088(st, t2084); it2088.next();) {
                  if (!(it2088.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2089 = it2088.label;
                  const zf::S t2090 = it2088.target;
                  const zf::Path p2093 = zf::Path::cat(a0, K7);
                  const zf::S s2094 = r21(rt, p2093, t2090);
                  const zf::S r2092 = s2094;
                  acc2091.add(r2092);
                }
                s2087 = acc2091.done();
              }
              const zf::S r2086 = s2087;
              acc2085.add(r2086);
            }
            s2081 = acc2085.done();
          }
          const zf::S r2080 = s2081;
          acc2079.add(r2080);
        }
        s2075 = acc2079.done();
      }
      zf::S s2095;
      {
        zf::Acc acc2099(st);
        for (zf::Arcs it2096(st, t2072); it2096.next();) {
          if (!(it2096.label == 2)) continue;
          rt.tick();
          const zf::Label h2097 = it2096.label;
          const zf::S t2098 = it2096.target;
          zf::S s2101;
          {
            zf::Acc acc2105(st);
            for (zf::Arcs it2102(st, t2098); it2102.next();) {
              if (!(it2102.label == 2)) continue;
              rt.tick();
              const zf::Label h2103 = it2102.label;
              const zf::S t2104 = it2102.target;
              const zf::Path p2107 = zf::Path::cat(a0, K4);
              const zf::S s2108 = r21(rt, p2107, t2104);
              const zf::S r2106 = s2108;
              acc2105.add(r2106);
            }
            s2101 = acc2105.done();
          }
          const zf::S r2100 = s2101;
          acc2099.add(r2100);
        }
        s2095 = acc2099.done();
      }
      const zf::S r2074 = zf::mat(st, zf::uni(zf::base(s2075), zf::base(s2095)));
      acc2073.add(r2074);
    }
    s2069 = acc2073.done();
  }
  zf::S s2109;
  {
    zf::Acc acc2113(st);
    for (zf::Arcs it2110(st, b0); it2110.next();) {
      if (!(it2110.label == 2)) continue;
      rt.tick();
      const zf::Label h2111 = it2110.label;
      const zf::S t2112 = it2110.target;
      zf::S s2115;
      {
        zf::Acc acc2119(st);
        for (zf::Arcs it2116(st, t2112); it2116.next();) {
          if (!(it2116.label == 1)) continue;
          rt.tick();
          const zf::Label h2117 = it2116.label;
          const zf::S t2118 = it2116.target;
          zf::S s2121;
          {
            zf::Acc acc2125(st);
            for (zf::Arcs it2122(st, t2118); it2122.next();) {
              if (!(it2122.label == 2)) continue;
              rt.tick();
              const zf::Label h2123 = it2122.label;
              const zf::S t2124 = it2122.target;
              zf::S s2127;
              {
                zf::Acc acc2131(st);
                for (zf::Arcs it2128(st, t2124); it2128.next();) {
                  if (!(it2128.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2129 = it2128.label;
                  const zf::S t2130 = it2128.target;
                  const zf::Path p2133 = zf::Path::cat(a0, K8);
                  const zf::S s2134 = r21(rt, p2133, t2130);
                  const zf::S r2132 = s2134;
                  acc2131.add(r2132);
                }
                s2127 = acc2131.done();
              }
              const zf::S r2126 = s2127;
              acc2125.add(r2126);
            }
            s2121 = acc2125.done();
          }
          const zf::S r2120 = s2121;
          acc2119.add(r2120);
        }
        s2115 = acc2119.done();
      }
      zf::S s2135;
      {
        zf::Acc acc2139(st);
        for (zf::Arcs it2136(st, t2112); it2136.next();) {
          if (!(it2136.label == 2)) continue;
          rt.tick();
          const zf::Label h2137 = it2136.label;
          const zf::S t2138 = it2136.target;
          const zf::Path p2141 = zf::Path::cat(a0, K6);
          const zf::S s2142 = r21(rt, p2141, t2138);
          const zf::S r2140 = s2142;
          acc2139.add(r2140);
        }
        s2135 = acc2139.done();
      }
      const zf::S r2114 = zf::mat(st, zf::uni(zf::base(s2115), zf::base(s2135)));
      acc2113.add(r2114);
    }
    s2109 = acc2113.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2069), zf::base(s2109)));
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2143;
  {
    zf::Acc acc2147(st);
    for (zf::Arcs it2144(st, b0); it2144.next();) {
      if (!(it2144.label == 1)) continue;
      rt.tick();
      const zf::Label h2145 = it2144.label;
      const zf::S t2146 = it2144.target;
      zf::S s2149;
      {
        zf::Acc acc2153(st);
        for (zf::Arcs it2150(st, t2146); it2150.next();) {
          if (!(it2150.label == 1)) continue;
          rt.tick();
          const zf::Label h2151 = it2150.label;
          const zf::S t2152 = it2150.target;
          const zf::S s2155 = r32(rt, K0, a0, t2152);
          const zf::S r2154 = s2155;
          acc2153.add(r2154);
        }
        s2149 = acc2153.done();
      }
      zf::S s2156;
      {
        zf::Acc acc2160(st);
        for (zf::Arcs it2157(st, t2146); it2157.next();) {
          if (!(it2157.label == 2)) continue;
          rt.tick();
          const zf::Label h2158 = it2157.label;
          const zf::S t2159 = it2157.target;
          zf::S s2162;
          {
            zf::Acc acc2166(st);
            for (zf::Arcs it2163(st, t2159); it2163.next();) {
              if (!(it2163.label == 1)) continue;
              rt.tick();
              const zf::Label h2164 = it2163.label;
              const zf::S t2165 = it2163.target;
              zf::S s2168;
              {
                zf::Acc acc2172(st);
                for (zf::Arcs it2169(st, t2165); it2169.next();) {
                  if (!(it2169.label == 1)) continue;
                  rt.tick();
                  const zf::Label h2170 = it2169.label;
                  const zf::S t2171 = it2169.target;
                  zf::S s2174;
                  {
                    zf::Acc acc2178(st);
                    for (zf::Arcs it2175(st, t2171); it2175.next();) {
                      if (!(it2175.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2176 = it2175.label;
                      const zf::S t2177 = it2175.target;
                      zf::S s2180;
                      {
                        zf::Acc acc2184(st);
                        for (zf::Arcs it2181(st, t2177); it2181.next();) {
                          if (!(it2181.label == 2)) continue;
                          rt.tick();
                          const zf::Label h2182 = it2181.label;
                          const zf::S t2183 = it2181.target;
                          const zf::S s2186 = r33(rt, K2, a0, t2183);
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
              zf::S s2187;
              {
                zf::Acc acc2191(st);
                for (zf::Arcs it2188(st, t2165); it2188.next();) {
                  if (!(it2188.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2189 = it2188.label;
                  const zf::S t2190 = it2188.target;
                  zf::S s2193;
                  {
                    zf::Acc acc2197(st);
                    for (zf::Arcs it2194(st, t2190); it2194.next();) {
                      if (!(it2194.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2195 = it2194.label;
                      const zf::S t2196 = it2194.target;
                      const zf::S s2199 = r33(rt, K3, a0, t2196);
                      const zf::S r2198 = s2199;
                      acc2197.add(r2198);
                    }
                    s2193 = acc2197.done();
                  }
                  const zf::S r2192 = s2193;
                  acc2191.add(r2192);
                }
                s2187 = acc2191.done();
              }
              const zf::S r2167 = zf::mat(st, zf::uni(zf::base(s2168), zf::base(s2187)));
              acc2166.add(r2167);
            }
            s2162 = acc2166.done();
          }
          zf::S s2200;
          {
            zf::Acc acc2204(st);
            for (zf::Arcs it2201(st, t2159); it2201.next();) {
              if (!(it2201.label == 2)) continue;
              rt.tick();
              const zf::Label h2202 = it2201.label;
              const zf::S t2203 = it2201.target;
              const zf::S s2206 = r33(rt, K4, a0, t2203);
              const zf::S r2205 = s2206;
              acc2204.add(r2205);
            }
            s2200 = acc2204.done();
          }
          const zf::S r2161 = zf::mat(st, zf::uni(zf::base(s2162), zf::base(s2200)));
          acc2160.add(r2161);
        }
        s2156 = acc2160.done();
      }
      const zf::S r2148 = zf::mat(st, zf::uni(zf::base(s2149), zf::base(s2156)));
      acc2147.add(r2148);
    }
    s2143 = acc2147.done();
  }
  zf::S s2207;
  {
    zf::Acc acc2211(st);
    for (zf::Arcs it2208(st, b0); it2208.next();) {
      if (!(it2208.label == 2)) continue;
      rt.tick();
      const zf::Label h2209 = it2208.label;
      const zf::S t2210 = it2208.target;
      zf::S s2213;
      {
        zf::Acc acc2217(st);
        for (zf::Arcs it2214(st, t2210); it2214.next();) {
          if (!(it2214.label == 1)) continue;
          rt.tick();
          const zf::Label h2215 = it2214.label;
          const zf::S t2216 = it2214.target;
          const zf::S s2219 = r32(rt, K5, a0, t2216);
          const zf::S r2218 = s2219;
          acc2217.add(r2218);
        }
        s2213 = acc2217.done();
      }
      zf::S s2220;
      {
        zf::Acc acc2224(st);
        for (zf::Arcs it2221(st, t2210); it2221.next();) {
          if (!(it2221.label == 2)) continue;
          rt.tick();
          const zf::Label h2222 = it2221.label;
          const zf::S t2223 = it2221.target;
          const zf::S s2226 = r33(rt, K6, a0, t2223);
          const zf::S r2225 = s2226;
          acc2224.add(r2225);
        }
        s2220 = acc2224.done();
      }
      const zf::S r2212 = zf::mat(st, zf::uni(zf::base(s2213), zf::base(s2220)));
      acc2211.add(r2212);
    }
    s2207 = acc2211.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2143), zf::base(s2207)));
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2227;
  {
    zf::Acc acc2231(st);
    for (zf::Arcs it2228(st, b0); it2228.next();) {
      if (!(it2228.label == 1)) continue;
      rt.tick();
      const zf::Label h2229 = it2228.label;
      const zf::S t2230 = it2228.target;
      zf::S s2233;
      {
        zf::Acc acc2237(st);
        for (zf::Arcs it2234(st, t2230); it2234.next();) {
          if (!(it2234.label == 1)) continue;
          rt.tick();
          const zf::Label h2235 = it2234.label;
          const zf::S t2236 = it2234.target;
          zf::S s2239;
          {
            zf::Acc acc2243(st);
            for (zf::Arcs it2240(st, t2236); it2240.next();) {
              if (!(it2240.label == 2)) continue;
              rt.tick();
              const zf::Label h2241 = it2240.label;
              const zf::S t2242 = it2240.target;
              zf::S s2245;
              {
                zf::Acc acc2249(st);
                for (zf::Arcs it2246(st, t2242); it2246.next();) {
                  if (!(it2246.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2247 = it2246.label;
                  const zf::S t2248 = it2246.target;
                  const zf::Path p2251 = zf::Path::cat(a0, K7);
                  const zf::S s2252 = r23(rt, p2251, t2248);
                  const zf::S r2250 = s2252;
                  acc2249.add(r2250);
                }
                s2245 = acc2249.done();
              }
              const zf::S r2244 = s2245;
              acc2243.add(r2244);
            }
            s2239 = acc2243.done();
          }
          const zf::S r2238 = s2239;
          acc2237.add(r2238);
        }
        s2233 = acc2237.done();
      }
      zf::S s2253;
      {
        zf::Acc acc2257(st);
        for (zf::Arcs it2254(st, t2230); it2254.next();) {
          if (!(it2254.label == 2)) continue;
          rt.tick();
          const zf::Label h2255 = it2254.label;
          const zf::S t2256 = it2254.target;
          zf::S s2259;
          {
            zf::Acc acc2263(st);
            for (zf::Arcs it2260(st, t2256); it2260.next();) {
              if (!(it2260.label == 2)) continue;
              rt.tick();
              const zf::Label h2261 = it2260.label;
              const zf::S t2262 = it2260.target;
              const zf::Path p2265 = zf::Path::cat(a0, K4);
              const zf::S s2266 = r23(rt, p2265, t2262);
              const zf::S r2264 = s2266;
              acc2263.add(r2264);
            }
            s2259 = acc2263.done();
          }
          const zf::S r2258 = s2259;
          acc2257.add(r2258);
        }
        s2253 = acc2257.done();
      }
      const zf::S r2232 = zf::mat(st, zf::uni(zf::base(s2233), zf::base(s2253)));
      acc2231.add(r2232);
    }
    s2227 = acc2231.done();
  }
  zf::S s2267;
  {
    zf::Acc acc2271(st);
    for (zf::Arcs it2268(st, b0); it2268.next();) {
      if (!(it2268.label == 2)) continue;
      rt.tick();
      const zf::Label h2269 = it2268.label;
      const zf::S t2270 = it2268.target;
      zf::S s2273;
      {
        zf::Acc acc2277(st);
        for (zf::Arcs it2274(st, t2270); it2274.next();) {
          if (!(it2274.label == 1)) continue;
          rt.tick();
          const zf::Label h2275 = it2274.label;
          const zf::S t2276 = it2274.target;
          zf::S s2279;
          {
            zf::Acc acc2283(st);
            for (zf::Arcs it2280(st, t2276); it2280.next();) {
              if (!(it2280.label == 2)) continue;
              rt.tick();
              const zf::Label h2281 = it2280.label;
              const zf::S t2282 = it2280.target;
              zf::S s2285;
              {
                zf::Acc acc2289(st);
                for (zf::Arcs it2286(st, t2282); it2286.next();) {
                  if (!(it2286.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2287 = it2286.label;
                  const zf::S t2288 = it2286.target;
                  const zf::Path p2291 = zf::Path::cat(a0, K8);
                  const zf::S s2292 = r23(rt, p2291, t2288);
                  const zf::S r2290 = s2292;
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
      zf::S s2293;
      {
        zf::Acc acc2297(st);
        for (zf::Arcs it2294(st, t2270); it2294.next();) {
          if (!(it2294.label == 2)) continue;
          rt.tick();
          const zf::Label h2295 = it2294.label;
          const zf::S t2296 = it2294.target;
          const zf::Path p2299 = zf::Path::cat(a0, K6);
          const zf::S s2300 = r23(rt, p2299, t2296);
          const zf::S r2298 = s2300;
          acc2297.add(r2298);
        }
        s2293 = acc2297.done();
      }
      const zf::S r2272 = zf::mat(st, zf::uni(zf::base(s2273), zf::base(s2293)));
      acc2271.add(r2272);
    }
    s2267 = acc2271.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2227), zf::base(s2267)));
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2301;
  {
    zf::Acc acc2305(st);
    for (zf::Arcs it2302(st, b0); it2302.next();) {
      if (!(it2302.label == 1)) continue;
      rt.tick();
      const zf::Label h2303 = it2302.label;
      const zf::S t2304 = it2302.target;
      zf::S s2307;
      {
        zf::Acc acc2311(st);
        for (zf::Arcs it2308(st, t2304); it2308.next();) {
          if (!(it2308.label == 1)) continue;
          rt.tick();
          const zf::Label h2309 = it2308.label;
          const zf::S t2310 = it2308.target;
          const zf::S s2313 = r34(rt, K0, a0, t2310);
          const zf::S r2312 = s2313;
          acc2311.add(r2312);
        }
        s2307 = acc2311.done();
      }
      zf::S s2314;
      {
        zf::Acc acc2318(st);
        for (zf::Arcs it2315(st, t2304); it2315.next();) {
          if (!(it2315.label == 2)) continue;
          rt.tick();
          const zf::Label h2316 = it2315.label;
          const zf::S t2317 = it2315.target;
          zf::S s2320;
          {
            zf::Acc acc2324(st);
            for (zf::Arcs it2321(st, t2317); it2321.next();) {
              if (!(it2321.label == 1)) continue;
              rt.tick();
              const zf::Label h2322 = it2321.label;
              const zf::S t2323 = it2321.target;
              zf::S s2326;
              {
                zf::Acc acc2330(st);
                for (zf::Arcs it2327(st, t2323); it2327.next();) {
                  if (!(it2327.label == 1)) continue;
                  rt.tick();
                  const zf::Label h2328 = it2327.label;
                  const zf::S t2329 = it2327.target;
                  zf::S s2332;
                  {
                    zf::Acc acc2336(st);
                    for (zf::Arcs it2333(st, t2329); it2333.next();) {
                      if (!(it2333.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2334 = it2333.label;
                      const zf::S t2335 = it2333.target;
                      zf::S s2338;
                      {
                        zf::Acc acc2342(st);
                        for (zf::Arcs it2339(st, t2335); it2339.next();) {
                          if (!(it2339.label == 2)) continue;
                          rt.tick();
                          const zf::Label h2340 = it2339.label;
                          const zf::S t2341 = it2339.target;
                          const zf::S s2344 = r35(rt, K2, a0, t2341);
                          const zf::S r2343 = s2344;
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
              zf::S s2345;
              {
                zf::Acc acc2349(st);
                for (zf::Arcs it2346(st, t2323); it2346.next();) {
                  if (!(it2346.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2347 = it2346.label;
                  const zf::S t2348 = it2346.target;
                  zf::S s2351;
                  {
                    zf::Acc acc2355(st);
                    for (zf::Arcs it2352(st, t2348); it2352.next();) {
                      if (!(it2352.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2353 = it2352.label;
                      const zf::S t2354 = it2352.target;
                      const zf::S s2357 = r35(rt, K3, a0, t2354);
                      const zf::S r2356 = s2357;
                      acc2355.add(r2356);
                    }
                    s2351 = acc2355.done();
                  }
                  const zf::S r2350 = s2351;
                  acc2349.add(r2350);
                }
                s2345 = acc2349.done();
              }
              const zf::S r2325 = zf::mat(st, zf::uni(zf::base(s2326), zf::base(s2345)));
              acc2324.add(r2325);
            }
            s2320 = acc2324.done();
          }
          zf::S s2358;
          {
            zf::Acc acc2362(st);
            for (zf::Arcs it2359(st, t2317); it2359.next();) {
              if (!(it2359.label == 2)) continue;
              rt.tick();
              const zf::Label h2360 = it2359.label;
              const zf::S t2361 = it2359.target;
              const zf::S s2364 = r35(rt, K4, a0, t2361);
              const zf::S r2363 = s2364;
              acc2362.add(r2363);
            }
            s2358 = acc2362.done();
          }
          const zf::S r2319 = zf::mat(st, zf::uni(zf::base(s2320), zf::base(s2358)));
          acc2318.add(r2319);
        }
        s2314 = acc2318.done();
      }
      const zf::S r2306 = zf::mat(st, zf::uni(zf::base(s2307), zf::base(s2314)));
      acc2305.add(r2306);
    }
    s2301 = acc2305.done();
  }
  zf::S s2365;
  {
    zf::Acc acc2369(st);
    for (zf::Arcs it2366(st, b0); it2366.next();) {
      if (!(it2366.label == 2)) continue;
      rt.tick();
      const zf::Label h2367 = it2366.label;
      const zf::S t2368 = it2366.target;
      zf::S s2371;
      {
        zf::Acc acc2375(st);
        for (zf::Arcs it2372(st, t2368); it2372.next();) {
          if (!(it2372.label == 1)) continue;
          rt.tick();
          const zf::Label h2373 = it2372.label;
          const zf::S t2374 = it2372.target;
          const zf::S s2377 = r34(rt, K5, a0, t2374);
          const zf::S r2376 = s2377;
          acc2375.add(r2376);
        }
        s2371 = acc2375.done();
      }
      zf::S s2378;
      {
        zf::Acc acc2382(st);
        for (zf::Arcs it2379(st, t2368); it2379.next();) {
          if (!(it2379.label == 2)) continue;
          rt.tick();
          const zf::Label h2380 = it2379.label;
          const zf::S t2381 = it2379.target;
          const zf::S s2384 = r35(rt, K6, a0, t2381);
          const zf::S r2383 = s2384;
          acc2382.add(r2383);
        }
        s2378 = acc2382.done();
      }
      const zf::S r2370 = zf::mat(st, zf::uni(zf::base(s2371), zf::base(s2378)));
      acc2369.add(r2370);
    }
    s2365 = acc2369.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2301), zf::base(s2365)));
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2385;
  {
    zf::Acc acc2389(st);
    for (zf::Arcs it2386(st, b0); it2386.next();) {
      if (!(it2386.label == 1)) continue;
      rt.tick();
      const zf::Label h2387 = it2386.label;
      const zf::S t2388 = it2386.target;
      zf::S s2391;
      {
        zf::Acc acc2395(st);
        for (zf::Arcs it2392(st, t2388); it2392.next();) {
          if (!(it2392.label == 1)) continue;
          rt.tick();
          const zf::Label h2393 = it2392.label;
          const zf::S t2394 = it2392.target;
          zf::S s2397;
          {
            zf::Acc acc2401(st);
            for (zf::Arcs it2398(st, t2394); it2398.next();) {
              if (!(it2398.label == 2)) continue;
              rt.tick();
              const zf::Label h2399 = it2398.label;
              const zf::S t2400 = it2398.target;
              zf::S s2403;
              {
                zf::Acc acc2407(st);
                for (zf::Arcs it2404(st, t2400); it2404.next();) {
                  if (!(it2404.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2405 = it2404.label;
                  const zf::S t2406 = it2404.target;
                  const zf::Path p2409 = zf::Path::cat(a0, K7);
                  const zf::S s2410 = r25(rt, p2409, a1, t2406, b1, b2);
                  const zf::S r2408 = s2410;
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
      zf::S s2411;
      {
        zf::Acc acc2415(st);
        for (zf::Arcs it2412(st, t2388); it2412.next();) {
          if (!(it2412.label == 2)) continue;
          rt.tick();
          const zf::Label h2413 = it2412.label;
          const zf::S t2414 = it2412.target;
          zf::S s2417;
          {
            zf::Acc acc2421(st);
            for (zf::Arcs it2418(st, t2414); it2418.next();) {
              if (!(it2418.label == 2)) continue;
              rt.tick();
              const zf::Label h2419 = it2418.label;
              const zf::S t2420 = it2418.target;
              const zf::Path p2423 = zf::Path::cat(a0, K4);
              const zf::S s2424 = r25(rt, p2423, a1, t2420, b1, b2);
              const zf::S r2422 = s2424;
              acc2421.add(r2422);
            }
            s2417 = acc2421.done();
          }
          const zf::S r2416 = s2417;
          acc2415.add(r2416);
        }
        s2411 = acc2415.done();
      }
      const zf::S r2390 = zf::mat(st, zf::uni(zf::base(s2391), zf::base(s2411)));
      acc2389.add(r2390);
    }
    s2385 = acc2389.done();
  }
  zf::S s2425;
  {
    zf::Acc acc2429(st);
    for (zf::Arcs it2426(st, b0); it2426.next();) {
      if (!(it2426.label == 2)) continue;
      rt.tick();
      const zf::Label h2427 = it2426.label;
      const zf::S t2428 = it2426.target;
      zf::S s2431;
      {
        zf::Acc acc2435(st);
        for (zf::Arcs it2432(st, t2428); it2432.next();) {
          if (!(it2432.label == 1)) continue;
          rt.tick();
          const zf::Label h2433 = it2432.label;
          const zf::S t2434 = it2432.target;
          zf::S s2437;
          {
            zf::Acc acc2441(st);
            for (zf::Arcs it2438(st, t2434); it2438.next();) {
              if (!(it2438.label == 2)) continue;
              rt.tick();
              const zf::Label h2439 = it2438.label;
              const zf::S t2440 = it2438.target;
              zf::S s2443;
              {
                zf::Acc acc2447(st);
                for (zf::Arcs it2444(st, t2440); it2444.next();) {
                  if (!(it2444.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2445 = it2444.label;
                  const zf::S t2446 = it2444.target;
                  const zf::Path p2449 = zf::Path::cat(a0, K8);
                  const zf::S s2450 = r25(rt, p2449, a1, t2446, b1, b2);
                  const zf::S r2448 = s2450;
                  acc2447.add(r2448);
                }
                s2443 = acc2447.done();
              }
              const zf::S r2442 = s2443;
              acc2441.add(r2442);
            }
            s2437 = acc2441.done();
          }
          const zf::S r2436 = s2437;
          acc2435.add(r2436);
        }
        s2431 = acc2435.done();
      }
      zf::S s2451;
      {
        zf::Acc acc2455(st);
        for (zf::Arcs it2452(st, t2428); it2452.next();) {
          if (!(it2452.label == 2)) continue;
          rt.tick();
          const zf::Label h2453 = it2452.label;
          const zf::S t2454 = it2452.target;
          const zf::Path p2457 = zf::Path::cat(a0, K6);
          const zf::S s2458 = r25(rt, p2457, a1, t2454, b1, b2);
          const zf::S r2456 = s2458;
          acc2455.add(r2456);
        }
        s2451 = acc2455.done();
      }
      const zf::S r2430 = zf::mat(st, zf::uni(zf::base(s2431), zf::base(s2451)));
      acc2429.add(r2430);
    }
    s2425 = acc2429.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2385), zf::base(s2425)));
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2459;
  {
    zf::Acc acc2463(st);
    for (zf::Arcs it2460(st, b1); it2460.next();) {
      rt.tick();
      const zf::Label h2461 = it2460.label;
      const zf::S t2462 = it2460.target;
      zf::S s2465;
      {
        zf::Acc acc2469(st);
        for (zf::Arcs it2466(st, t2462); it2466.next();) {
          if (!(it2466.label == 1)) continue;
          rt.tick();
          const zf::Label h2467 = it2466.label;
          const zf::S t2468 = it2466.target;
          const zf::S s2471 = r36(rt, K0, a0, t2468);
          const zf::S r2470 = s2471;
          acc2469.add(r2470);
        }
        s2465 = acc2469.done();
      }
      zf::S s2472;
      {
        zf::Acc acc2476(st);
        for (zf::Arcs it2473(st, t2462); it2473.next();) {
          if (!(it2473.label == 2)) continue;
          rt.tick();
          const zf::Label h2474 = it2473.label;
          const zf::S t2475 = it2473.target;
          zf::S s2478;
          {
            zf::Acc acc2482(st);
            for (zf::Arcs it2479(st, t2475); it2479.next();) {
              if (!(it2479.label == 1)) continue;
              rt.tick();
              const zf::Label h2480 = it2479.label;
              const zf::S t2481 = it2479.target;
              zf::S s2484;
              {
                zf::Acc acc2488(st);
                for (zf::Arcs it2485(st, t2481); it2485.next();) {
                  if (!(it2485.label == 1)) continue;
                  rt.tick();
                  const zf::Label h2486 = it2485.label;
                  const zf::S t2487 = it2485.target;
                  zf::S s2490;
                  {
                    zf::Acc acc2494(st);
                    for (zf::Arcs it2491(st, t2487); it2491.next();) {
                      if (!(it2491.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2492 = it2491.label;
                      const zf::S t2493 = it2491.target;
                      zf::S s2496;
                      {
                        zf::Acc acc2500(st);
                        for (zf::Arcs it2497(st, t2493); it2497.next();) {
                          if (!(it2497.label == 2)) continue;
                          rt.tick();
                          const zf::Label h2498 = it2497.label;
                          const zf::S t2499 = it2497.target;
                          const zf::S s2502 = st.unwrap(t2499, a0);
                          const zf::S r2501 = zf::mat(st, zf::wrap(zf::base(s2502), K2));
                          acc2500.add(r2501);
                        }
                        s2496 = acc2500.done();
                      }
                      const zf::S r2495 = s2496;
                      acc2494.add(r2495);
                    }
                    s2490 = acc2494.done();
                  }
                  const zf::S r2489 = s2490;
                  acc2488.add(r2489);
                }
                s2484 = acc2488.done();
              }
              zf::S s2503;
              {
                zf::Acc acc2507(st);
                for (zf::Arcs it2504(st, t2481); it2504.next();) {
                  if (!(it2504.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2505 = it2504.label;
                  const zf::S t2506 = it2504.target;
                  zf::S s2509;
                  {
                    zf::Acc acc2513(st);
                    for (zf::Arcs it2510(st, t2506); it2510.next();) {
                      if (!(it2510.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2511 = it2510.label;
                      const zf::S t2512 = it2510.target;
                      const zf::S s2515 = st.unwrap(t2512, a0);
                      const zf::S r2514 = zf::mat(st, zf::wrap(zf::base(s2515), K3));
                      acc2513.add(r2514);
                    }
                    s2509 = acc2513.done();
                  }
                  const zf::S r2508 = s2509;
                  acc2507.add(r2508);
                }
                s2503 = acc2507.done();
              }
              const zf::S r2483 = zf::mat(st, zf::uni(zf::base(s2484), zf::base(s2503)));
              acc2482.add(r2483);
            }
            s2478 = acc2482.done();
          }
          zf::S s2516;
          {
            zf::Acc acc2520(st);
            for (zf::Arcs it2517(st, t2475); it2517.next();) {
              if (!(it2517.label == 2)) continue;
              rt.tick();
              const zf::Label h2518 = it2517.label;
              const zf::S t2519 = it2517.target;
              const zf::S s2522 = st.unwrap(t2519, a0);
              const zf::S r2521 = zf::mat(st, zf::wrap(zf::base(s2522), K4));
              acc2520.add(r2521);
            }
            s2516 = acc2520.done();
          }
          const zf::S r2477 = zf::mat(st, zf::uni(zf::base(s2478), zf::base(s2516)));
          acc2476.add(r2477);
        }
        s2472 = acc2476.done();
      }
      const zf::S r2464 = zf::mat(st, zf::uni(zf::base(s2465), zf::base(s2472)));
      acc2463.add(r2464);
    }
    s2459 = acc2463.done();
  }
  zf::S s2523;
  {
    zf::Acc acc2527(st);
    for (zf::Arcs it2524(st, b2); it2524.next();) {
      rt.tick();
      const zf::Label h2525 = it2524.label;
      const zf::S t2526 = it2524.target;
      zf::S s2529;
      {
        zf::Acc acc2533(st);
        for (zf::Arcs it2530(st, t2526); it2530.next();) {
          if (!(it2530.label == 1)) continue;
          rt.tick();
          const zf::Label h2531 = it2530.label;
          const zf::S t2532 = it2530.target;
          const zf::S s2535 = r36(rt, K5, a0, t2532);
          const zf::S r2534 = s2535;
          acc2533.add(r2534);
        }
        s2529 = acc2533.done();
      }
      zf::S s2536;
      {
        zf::Acc acc2540(st);
        for (zf::Arcs it2537(st, t2526); it2537.next();) {
          if (!(it2537.label == 2)) continue;
          rt.tick();
          const zf::Label h2538 = it2537.label;
          const zf::S t2539 = it2537.target;
          const zf::S s2542 = st.unwrap(t2539, a0);
          const zf::S r2541 = zf::mat(st, zf::wrap(zf::base(s2542), K6));
          acc2540.add(r2541);
        }
        s2536 = acc2540.done();
      }
      const zf::S r2528 = zf::mat(st, zf::uni(zf::base(s2529), zf::base(s2536)));
      acc2527.add(r2528);
    }
    s2523 = acc2527.done();
  }
  return zf::mat(st, zf::cat(zf::uni(zf::base(s2459), zf::base(s2523)), b0));
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2543;
  {
    zf::Acc acc2547(st);
    for (zf::Arcs it2544(st, b0); it2544.next();) {
      if (!(it2544.label == 1)) continue;
      rt.tick();
      const zf::Label h2545 = it2544.label;
      const zf::S t2546 = it2544.target;
      zf::S s2549;
      {
        zf::Acc acc2553(st);
        for (zf::Arcs it2550(st, t2546); it2550.next();) {
          if (!(it2550.label == 1)) continue;
          rt.tick();
          const zf::Label h2551 = it2550.label;
          const zf::S t2552 = it2550.target;
          zf::S s2555;
          {
            zf::Acc acc2559(st);
            for (zf::Arcs it2556(st, t2552); it2556.next();) {
              if (!(it2556.label == 2)) continue;
              rt.tick();
              const zf::Label h2557 = it2556.label;
              const zf::S t2558 = it2556.target;
              zf::S s2561;
              {
                zf::Acc acc2565(st);
                for (zf::Arcs it2562(st, t2558); it2562.next();) {
                  if (!(it2562.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2563 = it2562.label;
                  const zf::S t2564 = it2562.target;
                  const zf::Path p2567 = zf::Path::cat(a0, K7);
                  const zf::S s2568 = r27(rt, p2567, a1, t2564, b1);
                  const zf::S r2566 = s2568;
                  acc2565.add(r2566);
                }
                s2561 = acc2565.done();
              }
              const zf::S r2560 = s2561;
              acc2559.add(r2560);
            }
            s2555 = acc2559.done();
          }
          const zf::S r2554 = s2555;
          acc2553.add(r2554);
        }
        s2549 = acc2553.done();
      }
      zf::S s2569;
      {
        zf::Acc acc2573(st);
        for (zf::Arcs it2570(st, t2546); it2570.next();) {
          if (!(it2570.label == 2)) continue;
          rt.tick();
          const zf::Label h2571 = it2570.label;
          const zf::S t2572 = it2570.target;
          zf::S s2575;
          {
            zf::Acc acc2579(st);
            for (zf::Arcs it2576(st, t2572); it2576.next();) {
              if (!(it2576.label == 2)) continue;
              rt.tick();
              const zf::Label h2577 = it2576.label;
              const zf::S t2578 = it2576.target;
              const zf::Path p2581 = zf::Path::cat(a0, K4);
              const zf::S s2582 = r27(rt, p2581, a1, t2578, b1);
              const zf::S r2580 = s2582;
              acc2579.add(r2580);
            }
            s2575 = acc2579.done();
          }
          const zf::S r2574 = s2575;
          acc2573.add(r2574);
        }
        s2569 = acc2573.done();
      }
      const zf::S r2548 = zf::mat(st, zf::uni(zf::base(s2549), zf::base(s2569)));
      acc2547.add(r2548);
    }
    s2543 = acc2547.done();
  }
  zf::S s2583;
  {
    zf::Acc acc2587(st);
    for (zf::Arcs it2584(st, b0); it2584.next();) {
      if (!(it2584.label == 2)) continue;
      rt.tick();
      const zf::Label h2585 = it2584.label;
      const zf::S t2586 = it2584.target;
      zf::S s2589;
      {
        zf::Acc acc2593(st);
        for (zf::Arcs it2590(st, t2586); it2590.next();) {
          if (!(it2590.label == 1)) continue;
          rt.tick();
          const zf::Label h2591 = it2590.label;
          const zf::S t2592 = it2590.target;
          zf::S s2595;
          {
            zf::Acc acc2599(st);
            for (zf::Arcs it2596(st, t2592); it2596.next();) {
              if (!(it2596.label == 2)) continue;
              rt.tick();
              const zf::Label h2597 = it2596.label;
              const zf::S t2598 = it2596.target;
              zf::S s2601;
              {
                zf::Acc acc2605(st);
                for (zf::Arcs it2602(st, t2598); it2602.next();) {
                  if (!(it2602.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2603 = it2602.label;
                  const zf::S t2604 = it2602.target;
                  const zf::Path p2607 = zf::Path::cat(a0, K8);
                  const zf::S s2608 = r27(rt, p2607, a1, t2604, b1);
                  const zf::S r2606 = s2608;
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
      zf::S s2609;
      {
        zf::Acc acc2613(st);
        for (zf::Arcs it2610(st, t2586); it2610.next();) {
          if (!(it2610.label == 2)) continue;
          rt.tick();
          const zf::Label h2611 = it2610.label;
          const zf::S t2612 = it2610.target;
          const zf::Path p2615 = zf::Path::cat(a0, K6);
          const zf::S s2616 = r27(rt, p2615, a1, t2612, b1);
          const zf::S r2614 = s2616;
          acc2613.add(r2614);
        }
        s2609 = acc2613.done();
      }
      const zf::S r2588 = zf::mat(st, zf::uni(zf::base(s2589), zf::base(s2609)));
      acc2587.add(r2588);
    }
    s2583 = acc2587.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2543), zf::base(s2583)));
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p2618 = zf::Path::cat(a1, a0);
  const zf::Path p2619 = zf::Path::cat(p2618, a1);
  const zf::S s2620 = st.unwrap(b1, p2619);
  zf::S m2647 = zf::kUnset;
  auto mk2648 = [&]() -> zf::S {
    const zf::S s2649 = st.unwrap(b0, K10);
    return s2649;
  };
  zf::S m2650 = zf::kUnset;
  auto mk2651 = [&]() -> zf::S {
    const zf::S s2652 = st.unwrap(b0, K8);
    return s2652;
  };
  zf::S s2617;
  {
    zf::Acc acc2624(st);
    for (zf::Arcs it2621(st, s2620); it2621.next();) {
      if (!(it2621.label == 1)) continue;
      rt.tick();
      const zf::Label h2622 = it2621.label;
      const zf::S t2623 = it2621.target;
      zf::S s2626;
      {
        zf::Acc acc2630(st);
        for (zf::Arcs it2627(st, t2623); it2627.next();) {
          if (!(it2627.label == 1)) continue;
          rt.tick();
          const zf::Label h2628 = it2627.label;
          const zf::S t2629 = it2627.target;
          const zf::S s2632 = r37(rt, K0, t2629, b0);
          const zf::S r2631 = s2632;
          acc2630.add(r2631);
        }
        s2626 = acc2630.done();
      }
      zf::S s2633;
      {
        zf::Acc acc2637(st);
        for (zf::Arcs it2634(st, t2623); it2634.next();) {
          if (!(it2634.label == 2)) continue;
          rt.tick();
          const zf::Label h2635 = it2634.label;
          const zf::S t2636 = it2634.target;
          zf::S s2639;
          {
            zf::Acc acc2643(st);
            for (zf::Arcs it2640(st, t2636); it2640.next();) {
              if (!(it2640.label == 1)) continue;
              rt.tick();
              const zf::Label h2641 = it2640.label;
              const zf::S t2642 = it2640.target;
              const zf::S s2645 = r38(rt, K9, t2642, b0);
              const zf::S r2644 = s2645;
              acc2643.add(r2644);
            }
            s2639 = acc2643.done();
          }
          zf::S s2646 = zf::kEmpty;
          if (zf::has_depth_in(st, t2636, 1, {2}, true)) {
            if (m2647 == zf::kUnset) m2647 = mk2648();
            if (m2650 == zf::kUnset) m2650 = mk2651();
            const zf::S s2653 = st.unwrap(b0, K6);
            s2646 = zf::mat(st, zf::cat(zf::base(L2), zf::mat(st, zf::cat(zf::cat(zf::base(m2647), m2650), s2653))));
          }
          const zf::S r2638 = zf::mat(st, zf::uni(zf::base(s2639), zf::base(s2646)));
          acc2637.add(r2638);
        }
        s2633 = acc2637.done();
      }
      const zf::S r2625 = zf::mat(st, zf::uni(zf::base(s2626), zf::base(s2633)));
      acc2624.add(r2625);
    }
    s2617 = acc2624.done();
  }
  zf::S s2654;
  {
    zf::Acc acc2658(st);
    for (zf::Arcs it2655(st, s2620); it2655.next();) {
      if (!(it2655.label == 2)) continue;
      rt.tick();
      const zf::Label h2656 = it2655.label;
      const zf::S t2657 = it2655.target;
      zf::S s2660;
      {
        zf::Acc acc2664(st);
        for (zf::Arcs it2661(st, t2657); it2661.next();) {
          if (!(it2661.label == 1)) continue;
          rt.tick();
          const zf::Label h2662 = it2661.label;
          const zf::S t2663 = it2661.target;
          const zf::S s2666 = r37(rt, K5, t2663, b0);
          const zf::S r2665 = s2666;
          acc2664.add(r2665);
        }
        s2660 = acc2664.done();
      }
      zf::S s2667 = zf::kEmpty;
      if (zf::has_depth_in(st, t2657, 1, {2}, true)) {
        const zf::S s2668 = st.unwrap(b0, K4);
        if (m2647 == zf::kUnset) m2647 = mk2648();
        if (m2650 == zf::kUnset) m2650 = mk2651();
        s2667 = zf::mat(st, zf::cat(zf::base(L5), zf::mat(st, zf::cat(zf::cat(zf::base(s2668), m2647), m2650))));
      }
      const zf::S r2659 = zf::mat(st, zf::uni(zf::base(s2660), zf::base(s2667)));
      acc2658.add(r2659);
    }
    s2654 = acc2658.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2617), zf::base(s2654)));
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2669;
  {
    zf::Acc acc2673(st);
    for (zf::Arcs it2670(st, b0); it2670.next();) {
      if (!(it2670.label == 1)) continue;
      rt.tick();
      const zf::Label h2671 = it2670.label;
      const zf::S t2672 = it2670.target;
      zf::S s2675;
      {
        zf::Acc acc2679(st);
        for (zf::Arcs it2676(st, t2672); it2676.next();) {
          if (!(it2676.label == 1)) continue;
          rt.tick();
          const zf::Label h2677 = it2676.label;
          const zf::S t2678 = it2676.target;
          zf::S s2681;
          {
            zf::Acc acc2685(st);
            for (zf::Arcs it2682(st, t2678); it2682.next();) {
              if (!(it2682.label == 2)) continue;
              rt.tick();
              const zf::Label h2683 = it2682.label;
              const zf::S t2684 = it2682.target;
              zf::S s2687;
              {
                zf::Acc acc2691(st);
                for (zf::Arcs it2688(st, t2684); it2688.next();) {
                  if (!(it2688.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2689 = it2688.label;
                  const zf::S t2690 = it2688.target;
                  const zf::Path p2693 = zf::Path::cat(a0, K7);
                  const zf::S s2694 = r29(rt, p2693, a1, t2690);
                  const zf::S r2692 = s2694;
                  acc2691.add(r2692);
                }
                s2687 = acc2691.done();
              }
              const zf::S r2686 = s2687;
              acc2685.add(r2686);
            }
            s2681 = acc2685.done();
          }
          const zf::S r2680 = s2681;
          acc2679.add(r2680);
        }
        s2675 = acc2679.done();
      }
      zf::S s2695;
      {
        zf::Acc acc2699(st);
        for (zf::Arcs it2696(st, t2672); it2696.next();) {
          if (!(it2696.label == 2)) continue;
          rt.tick();
          const zf::Label h2697 = it2696.label;
          const zf::S t2698 = it2696.target;
          zf::S s2701;
          {
            zf::Acc acc2705(st);
            for (zf::Arcs it2702(st, t2698); it2702.next();) {
              if (!(it2702.label == 2)) continue;
              rt.tick();
              const zf::Label h2703 = it2702.label;
              const zf::S t2704 = it2702.target;
              const zf::Path p2707 = zf::Path::cat(a0, K4);
              const zf::S s2708 = r29(rt, p2707, a1, t2704);
              const zf::S r2706 = s2708;
              acc2705.add(r2706);
            }
            s2701 = acc2705.done();
          }
          const zf::S r2700 = s2701;
          acc2699.add(r2700);
        }
        s2695 = acc2699.done();
      }
      const zf::S r2674 = zf::mat(st, zf::uni(zf::base(s2675), zf::base(s2695)));
      acc2673.add(r2674);
    }
    s2669 = acc2673.done();
  }
  zf::S s2709;
  {
    zf::Acc acc2713(st);
    for (zf::Arcs it2710(st, b0); it2710.next();) {
      if (!(it2710.label == 2)) continue;
      rt.tick();
      const zf::Label h2711 = it2710.label;
      const zf::S t2712 = it2710.target;
      zf::S s2715;
      {
        zf::Acc acc2719(st);
        for (zf::Arcs it2716(st, t2712); it2716.next();) {
          if (!(it2716.label == 1)) continue;
          rt.tick();
          const zf::Label h2717 = it2716.label;
          const zf::S t2718 = it2716.target;
          zf::S s2721;
          {
            zf::Acc acc2725(st);
            for (zf::Arcs it2722(st, t2718); it2722.next();) {
              if (!(it2722.label == 2)) continue;
              rt.tick();
              const zf::Label h2723 = it2722.label;
              const zf::S t2724 = it2722.target;
              zf::S s2727;
              {
                zf::Acc acc2731(st);
                for (zf::Arcs it2728(st, t2724); it2728.next();) {
                  if (!(it2728.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2729 = it2728.label;
                  const zf::S t2730 = it2728.target;
                  const zf::Path p2733 = zf::Path::cat(a0, K8);
                  const zf::S s2734 = r29(rt, p2733, a1, t2730);
                  const zf::S r2732 = s2734;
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
      zf::S s2735;
      {
        zf::Acc acc2739(st);
        for (zf::Arcs it2736(st, t2712); it2736.next();) {
          if (!(it2736.label == 2)) continue;
          rt.tick();
          const zf::Label h2737 = it2736.label;
          const zf::S t2738 = it2736.target;
          const zf::Path p2741 = zf::Path::cat(a0, K6);
          const zf::S s2742 = r29(rt, p2741, a1, t2738);
          const zf::S r2740 = s2742;
          acc2739.add(r2740);
        }
        s2735 = acc2739.done();
      }
      const zf::S r2714 = zf::mat(st, zf::uni(zf::base(s2715), zf::base(s2735)));
      acc2713.add(r2714);
    }
    s2709 = acc2713.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2669), zf::base(s2709)));
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2743;
  {
    zf::Acc acc2747(st);
    for (zf::Arcs it2744(st, b0); it2744.next();) {
      if (!(it2744.label == 1)) continue;
      rt.tick();
      const zf::Label h2745 = it2744.label;
      const zf::S t2746 = it2744.target;
      zf::S s2749;
      {
        zf::Acc acc2753(st);
        for (zf::Arcs it2750(st, t2746); it2750.next();) {
          if (!(it2750.label == 1)) continue;
          rt.tick();
          const zf::Label h2751 = it2750.label;
          const zf::S t2752 = it2750.target;
          const zf::S s2755 = r39(rt, K0, t2752);
          const zf::S r2754 = s2755;
          acc2753.add(r2754);
        }
        s2749 = acc2753.done();
      }
      zf::S s2756;
      {
        zf::Acc acc2760(st);
        for (zf::Arcs it2757(st, t2746); it2757.next();) {
          if (!(it2757.label == 2)) continue;
          rt.tick();
          const zf::Label h2758 = it2757.label;
          const zf::S t2759 = it2757.target;
          zf::S s2762;
          {
            zf::Acc acc2766(st);
            for (zf::Arcs it2763(st, t2759); it2763.next();) {
              if (!(it2763.label == 1)) continue;
              rt.tick();
              const zf::Label h2764 = it2763.label;
              const zf::S t2765 = it2763.target;
              zf::S s2768;
              {
                zf::Acc acc2772(st);
                for (zf::Arcs it2769(st, t2765); it2769.next();) {
                  if (!(it2769.label == 1)) continue;
                  rt.tick();
                  const zf::Label h2770 = it2769.label;
                  const zf::S t2771 = it2769.target;
                  zf::S s2774;
                  {
                    zf::Acc acc2778(st);
                    for (zf::Arcs it2775(st, t2771); it2775.next();) {
                      if (!(it2775.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2776 = it2775.label;
                      const zf::S t2777 = it2775.target;
                      const zf::S s2780 = zf::has_depth_in(st, t2777, 1, {2}, true) ? L9 : zf::kEmpty;
                      const zf::S r2779 = s2780;
                      acc2778.add(r2779);
                    }
                    s2774 = acc2778.done();
                  }
                  const zf::S r2773 = s2774;
                  acc2772.add(r2773);
                }
                s2768 = acc2772.done();
              }
              zf::S s2781;
              {
                zf::Acc acc2785(st);
                for (zf::Arcs it2782(st, t2765); it2782.next();) {
                  if (!(it2782.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2783 = it2782.label;
                  const zf::S t2784 = it2782.target;
                  const zf::S s2787 = zf::has_depth_in(st, t2784, 1, {2}, true) ? L9 : zf::kEmpty;
                  const zf::S r2786 = s2787;
                  acc2785.add(r2786);
                }
                s2781 = acc2785.done();
              }
              const zf::S r2767 = zf::mat(st, zf::uni(zf::cat(zf::base(s2768), L12), zf::cat(zf::base(s2781), L13)));
              acc2766.add(r2767);
            }
            s2762 = acc2766.done();
          }
          const zf::S s2788 = zf::has_depth_in(st, t2759, 1, {2}, true) ? L14 : zf::kEmpty;
          const zf::S r2761 = zf::mat(st, zf::uni(zf::base(s2762), zf::base(s2788)));
          acc2760.add(r2761);
        }
        s2756 = acc2760.done();
      }
      const zf::S r2748 = zf::mat(st, zf::uni(zf::base(s2749), zf::base(s2756)));
      acc2747.add(r2748);
    }
    s2743 = acc2747.done();
  }
  zf::S s2789;
  {
    zf::Acc acc2793(st);
    for (zf::Arcs it2790(st, b0); it2790.next();) {
      if (!(it2790.label == 2)) continue;
      rt.tick();
      const zf::Label h2791 = it2790.label;
      const zf::S t2792 = it2790.target;
      zf::S s2795;
      {
        zf::Acc acc2799(st);
        for (zf::Arcs it2796(st, t2792); it2796.next();) {
          if (!(it2796.label == 1)) continue;
          rt.tick();
          const zf::Label h2797 = it2796.label;
          const zf::S t2798 = it2796.target;
          const zf::S s2801 = r39(rt, K5, t2798);
          const zf::S r2800 = s2801;
          acc2799.add(r2800);
        }
        s2795 = acc2799.done();
      }
      const zf::S s2802 = zf::has_depth_in(st, t2792, 1, {2}, true) ? L15 : zf::kEmpty;
      const zf::S r2794 = zf::mat(st, zf::uni(zf::base(s2795), zf::base(s2802)));
      acc2793.add(r2794);
    }
    s2789 = acc2793.done();
  }
  zf::S s2803 = zf::kEmpty;
  if (zf::has_groups(st, b0)) {
    const zf::Path p2804 = zf::Path::cat(K10, a1);
    const zf::Path p2805 = zf::Path::cat(K8, a0);
    s2803 = zf::mat(st, zf::union_of({L16, zf::mat(st, zf::single(st, p2804)), zf::mat(st, zf::single(st, p2805))}));
  }
  return zf::mat(st, zf::union_of({s2743, s2789, s2803}));
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2806;
  {
    zf::Acc acc2810(st);
    for (zf::Arcs it2807(st, b0); it2807.next();) {
      if (!(it2807.label == 1)) continue;
      rt.tick();
      const zf::Label h2808 = it2807.label;
      const zf::S t2809 = it2807.target;
      zf::S s2812;
      {
        zf::Acc acc2816(st);
        for (zf::Arcs it2813(st, t2809); it2813.next();) {
          if (!(it2813.label == 1)) continue;
          rt.tick();
          const zf::Label h2814 = it2813.label;
          const zf::S t2815 = it2813.target;
          zf::S s2818;
          {
            zf::Acc acc2822(st);
            for (zf::Arcs it2819(st, t2815); it2819.next();) {
              if (!(it2819.label == 2)) continue;
              rt.tick();
              const zf::Label h2820 = it2819.label;
              const zf::S t2821 = it2819.target;
              zf::S s2824;
              {
                zf::Acc acc2828(st);
                for (zf::Arcs it2825(st, t2821); it2825.next();) {
                  if (!(it2825.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2826 = it2825.label;
                  const zf::S t2827 = it2825.target;
                  const zf::Path p2830 = zf::Path::cat(a0, K7);
                  const zf::S s2831 = r31(rt, p2830, a1, t2827);
                  const zf::S r2829 = s2831;
                  acc2828.add(r2829);
                }
                s2824 = acc2828.done();
              }
              const zf::S r2823 = s2824;
              acc2822.add(r2823);
            }
            s2818 = acc2822.done();
          }
          const zf::S r2817 = s2818;
          acc2816.add(r2817);
        }
        s2812 = acc2816.done();
      }
      zf::S s2832;
      {
        zf::Acc acc2836(st);
        for (zf::Arcs it2833(st, t2809); it2833.next();) {
          if (!(it2833.label == 2)) continue;
          rt.tick();
          const zf::Label h2834 = it2833.label;
          const zf::S t2835 = it2833.target;
          zf::S s2838;
          {
            zf::Acc acc2842(st);
            for (zf::Arcs it2839(st, t2835); it2839.next();) {
              if (!(it2839.label == 2)) continue;
              rt.tick();
              const zf::Label h2840 = it2839.label;
              const zf::S t2841 = it2839.target;
              const zf::Path p2844 = zf::Path::cat(a0, K4);
              const zf::S s2845 = r31(rt, p2844, a1, t2841);
              const zf::S r2843 = s2845;
              acc2842.add(r2843);
            }
            s2838 = acc2842.done();
          }
          const zf::S r2837 = s2838;
          acc2836.add(r2837);
        }
        s2832 = acc2836.done();
      }
      const zf::S r2811 = zf::mat(st, zf::uni(zf::base(s2812), zf::base(s2832)));
      acc2810.add(r2811);
    }
    s2806 = acc2810.done();
  }
  zf::S s2846;
  {
    zf::Acc acc2850(st);
    for (zf::Arcs it2847(st, b0); it2847.next();) {
      if (!(it2847.label == 2)) continue;
      rt.tick();
      const zf::Label h2848 = it2847.label;
      const zf::S t2849 = it2847.target;
      zf::S s2852;
      {
        zf::Acc acc2856(st);
        for (zf::Arcs it2853(st, t2849); it2853.next();) {
          if (!(it2853.label == 1)) continue;
          rt.tick();
          const zf::Label h2854 = it2853.label;
          const zf::S t2855 = it2853.target;
          zf::S s2858;
          {
            zf::Acc acc2862(st);
            for (zf::Arcs it2859(st, t2855); it2859.next();) {
              if (!(it2859.label == 2)) continue;
              rt.tick();
              const zf::Label h2860 = it2859.label;
              const zf::S t2861 = it2859.target;
              zf::S s2864;
              {
                zf::Acc acc2868(st);
                for (zf::Arcs it2865(st, t2861); it2865.next();) {
                  if (!(it2865.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2866 = it2865.label;
                  const zf::S t2867 = it2865.target;
                  const zf::Path p2870 = zf::Path::cat(a0, K8);
                  const zf::S s2871 = r31(rt, p2870, a1, t2867);
                  const zf::S r2869 = s2871;
                  acc2868.add(r2869);
                }
                s2864 = acc2868.done();
              }
              const zf::S r2863 = s2864;
              acc2862.add(r2863);
            }
            s2858 = acc2862.done();
          }
          const zf::S r2857 = s2858;
          acc2856.add(r2857);
        }
        s2852 = acc2856.done();
      }
      zf::S s2872;
      {
        zf::Acc acc2876(st);
        for (zf::Arcs it2873(st, t2849); it2873.next();) {
          if (!(it2873.label == 2)) continue;
          rt.tick();
          const zf::Label h2874 = it2873.label;
          const zf::S t2875 = it2873.target;
          const zf::Path p2878 = zf::Path::cat(a0, K6);
          const zf::S s2879 = r31(rt, p2878, a1, t2875);
          const zf::S r2877 = s2879;
          acc2876.add(r2877);
        }
        s2872 = acc2876.done();
      }
      const zf::S r2851 = zf::mat(st, zf::uni(zf::base(s2852), zf::base(s2872)));
      acc2850.add(r2851);
    }
    s2846 = acc2850.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2806), zf::base(s2846)));
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2880;
  {
    zf::Acc acc2884(st);
    for (zf::Arcs it2881(st, b0); it2881.next();) {
      if (!(it2881.label == 1)) continue;
      rt.tick();
      const zf::Label h2882 = it2881.label;
      const zf::S t2883 = it2881.target;
      zf::S s2886;
      {
        zf::Acc acc2890(st);
        for (zf::Arcs it2887(st, t2883); it2887.next();) {
          if (!(it2887.label == 1)) continue;
          rt.tick();
          const zf::Label h2888 = it2887.label;
          const zf::S t2889 = it2887.target;
          const zf::S s2892 = r40(rt, K0, t2889);
          const zf::S r2891 = s2892;
          acc2890.add(r2891);
        }
        s2886 = acc2890.done();
      }
      zf::S s2893;
      {
        zf::Acc acc2897(st);
        for (zf::Arcs it2894(st, t2883); it2894.next();) {
          if (!(it2894.label == 2)) continue;
          rt.tick();
          const zf::Label h2895 = it2894.label;
          const zf::S t2896 = it2894.target;
          zf::S s2899;
          {
            zf::Acc acc2903(st);
            for (zf::Arcs it2900(st, t2896); it2900.next();) {
              if (!(it2900.label == 1)) continue;
              rt.tick();
              const zf::Label h2901 = it2900.label;
              const zf::S t2902 = it2900.target;
              zf::S s2905;
              {
                zf::Acc acc2909(st);
                for (zf::Arcs it2906(st, t2902); it2906.next();) {
                  if (!(it2906.label == 1)) continue;
                  rt.tick();
                  const zf::Label h2907 = it2906.label;
                  const zf::S t2908 = it2906.target;
                  zf::S s2911;
                  {
                    zf::Acc acc2915(st);
                    for (zf::Arcs it2912(st, t2908); it2912.next();) {
                      if (!(it2912.label == 2)) continue;
                      rt.tick();
                      const zf::Label h2913 = it2912.label;
                      const zf::S t2914 = it2912.target;
                      const zf::S s2917 = zf::has_depth_in(st, t2914, 1, {2}, true) ? L9 : zf::kEmpty;
                      const zf::S r2916 = s2917;
                      acc2915.add(r2916);
                    }
                    s2911 = acc2915.done();
                  }
                  const zf::S r2910 = s2911;
                  acc2909.add(r2910);
                }
                s2905 = acc2909.done();
              }
              zf::S s2918;
              {
                zf::Acc acc2922(st);
                for (zf::Arcs it2919(st, t2902); it2919.next();) {
                  if (!(it2919.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2920 = it2919.label;
                  const zf::S t2921 = it2919.target;
                  const zf::S s2924 = zf::has_depth_in(st, t2921, 1, {2}, true) ? L9 : zf::kEmpty;
                  const zf::S r2923 = s2924;
                  acc2922.add(r2923);
                }
                s2918 = acc2922.done();
              }
              const zf::S r2904 = zf::mat(st, zf::uni(zf::cat(zf::base(s2905), L12), zf::cat(zf::base(s2918), L13)));
              acc2903.add(r2904);
            }
            s2899 = acc2903.done();
          }
          const zf::S s2925 = zf::has_depth_in(st, t2896, 1, {2}, true) ? L14 : zf::kEmpty;
          const zf::S r2898 = zf::mat(st, zf::uni(zf::base(s2899), zf::base(s2925)));
          acc2897.add(r2898);
        }
        s2893 = acc2897.done();
      }
      const zf::S r2885 = zf::mat(st, zf::uni(zf::base(s2886), zf::base(s2893)));
      acc2884.add(r2885);
    }
    s2880 = acc2884.done();
  }
  zf::S s2926;
  {
    zf::Acc acc2930(st);
    for (zf::Arcs it2927(st, b0); it2927.next();) {
      if (!(it2927.label == 2)) continue;
      rt.tick();
      const zf::Label h2928 = it2927.label;
      const zf::S t2929 = it2927.target;
      zf::S s2932;
      {
        zf::Acc acc2936(st);
        for (zf::Arcs it2933(st, t2929); it2933.next();) {
          if (!(it2933.label == 1)) continue;
          rt.tick();
          const zf::Label h2934 = it2933.label;
          const zf::S t2935 = it2933.target;
          const zf::S s2938 = r40(rt, K5, t2935);
          const zf::S r2937 = s2938;
          acc2936.add(r2937);
        }
        s2932 = acc2936.done();
      }
      const zf::S s2939 = zf::has_depth_in(st, t2929, 1, {2}, true) ? L15 : zf::kEmpty;
      const zf::S r2931 = zf::mat(st, zf::uni(zf::base(s2932), zf::base(s2939)));
      acc2930.add(r2931);
    }
    s2926 = acc2930.done();
  }
  zf::S s2940 = zf::kEmpty;
  if (zf::has_groups(st, b0)) {
    const zf::Path p2941 = zf::Path::cat(K4, a1);
    const zf::Path p2942 = zf::Path::cat(K8, a0);
    s2940 = zf::mat(st, zf::union_of({L17, zf::mat(st, zf::single(st, p2941)), zf::mat(st, zf::single(st, p2942))}));
  }
  return zf::mat(st, zf::union_of({s2880, s2926, s2940}));
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2943;
  {
    zf::Acc acc2947(st);
    for (zf::Arcs it2944(st, b0); it2944.next();) {
      if (!(it2944.label == 1)) continue;
      rt.tick();
      const zf::Label h2945 = it2944.label;
      const zf::S t2946 = it2944.target;
      zf::S s2949;
      {
        zf::Acc acc2953(st);
        for (zf::Arcs it2950(st, t2946); it2950.next();) {
          if (!(it2950.label == 1)) continue;
          rt.tick();
          const zf::Label h2951 = it2950.label;
          const zf::S t2952 = it2950.target;
          zf::S s2955;
          {
            zf::Acc acc2959(st);
            for (zf::Arcs it2956(st, t2952); it2956.next();) {
              if (!(it2956.label == 2)) continue;
              rt.tick();
              const zf::Label h2957 = it2956.label;
              const zf::S t2958 = it2956.target;
              zf::S s2961;
              {
                zf::Acc acc2965(st);
                for (zf::Arcs it2962(st, t2958); it2962.next();) {
                  if (!(it2962.label == 2)) continue;
                  rt.tick();
                  const zf::Label h2963 = it2962.label;
                  const zf::S t2964 = it2962.target;
                  const zf::Path p2967 = zf::Path::cat(a0, K7);
                  const zf::S s2968 = r33(rt, p2967, a1, t2964);
                  const zf::S r2966 = s2968;
                  acc2965.add(r2966);
                }
                s2961 = acc2965.done();
              }
              const zf::S r2960 = s2961;
              acc2959.add(r2960);
            }
            s2955 = acc2959.done();
          }
          const zf::S r2954 = s2955;
          acc2953.add(r2954);
        }
        s2949 = acc2953.done();
      }
      zf::S s2969;
      {
        zf::Acc acc2973(st);
        for (zf::Arcs it2970(st, t2946); it2970.next();) {
          if (!(it2970.label == 2)) continue;
          rt.tick();
          const zf::Label h2971 = it2970.label;
          const zf::S t2972 = it2970.target;
          zf::S s2975;
          {
            zf::Acc acc2979(st);
            for (zf::Arcs it2976(st, t2972); it2976.next();) {
              if (!(it2976.label == 2)) continue;
              rt.tick();
              const zf::Label h2977 = it2976.label;
              const zf::S t2978 = it2976.target;
              const zf::Path p2981 = zf::Path::cat(a0, K4);
              const zf::S s2982 = r33(rt, p2981, a1, t2978);
              const zf::S r2980 = s2982;
              acc2979.add(r2980);
            }
            s2975 = acc2979.done();
          }
          const zf::S r2974 = s2975;
          acc2973.add(r2974);
        }
        s2969 = acc2973.done();
      }
      const zf::S r2948 = zf::mat(st, zf::uni(zf::base(s2949), zf::base(s2969)));
      acc2947.add(r2948);
    }
    s2943 = acc2947.done();
  }
  zf::S s2983;
  {
    zf::Acc acc2987(st);
    for (zf::Arcs it2984(st, b0); it2984.next();) {
      if (!(it2984.label == 2)) continue;
      rt.tick();
      const zf::Label h2985 = it2984.label;
      const zf::S t2986 = it2984.target;
      zf::S s2989;
      {
        zf::Acc acc2993(st);
        for (zf::Arcs it2990(st, t2986); it2990.next();) {
          if (!(it2990.label == 1)) continue;
          rt.tick();
          const zf::Label h2991 = it2990.label;
          const zf::S t2992 = it2990.target;
          zf::S s2995;
          {
            zf::Acc acc2999(st);
            for (zf::Arcs it2996(st, t2992); it2996.next();) {
              if (!(it2996.label == 2)) continue;
              rt.tick();
              const zf::Label h2997 = it2996.label;
              const zf::S t2998 = it2996.target;
              zf::S s3001;
              {
                zf::Acc acc3005(st);
                for (zf::Arcs it3002(st, t2998); it3002.next();) {
                  if (!(it3002.label == 2)) continue;
                  rt.tick();
                  const zf::Label h3003 = it3002.label;
                  const zf::S t3004 = it3002.target;
                  const zf::Path p3007 = zf::Path::cat(a0, K8);
                  const zf::S s3008 = r33(rt, p3007, a1, t3004);
                  const zf::S r3006 = s3008;
                  acc3005.add(r3006);
                }
                s3001 = acc3005.done();
              }
              const zf::S r3000 = s3001;
              acc2999.add(r3000);
            }
            s2995 = acc2999.done();
          }
          const zf::S r2994 = s2995;
          acc2993.add(r2994);
        }
        s2989 = acc2993.done();
      }
      zf::S s3009;
      {
        zf::Acc acc3013(st);
        for (zf::Arcs it3010(st, t2986); it3010.next();) {
          if (!(it3010.label == 2)) continue;
          rt.tick();
          const zf::Label h3011 = it3010.label;
          const zf::S t3012 = it3010.target;
          const zf::Path p3015 = zf::Path::cat(a0, K6);
          const zf::S s3016 = r33(rt, p3015, a1, t3012);
          const zf::S r3014 = s3016;
          acc3013.add(r3014);
        }
        s3009 = acc3013.done();
      }
      const zf::S r2988 = zf::mat(st, zf::uni(zf::base(s2989), zf::base(s3009)));
      acc2987.add(r2988);
    }
    s2983 = acc2987.done();
  }
  return zf::mat(st, zf::uni(zf::base(s2943), zf::base(s2983)));
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3017;
  {
    zf::Acc acc3021(st);
    for (zf::Arcs it3018(st, b0); it3018.next();) {
      if (!(it3018.label == 1)) continue;
      rt.tick();
      const zf::Label h3019 = it3018.label;
      const zf::S t3020 = it3018.target;
      zf::S s3023;
      {
        zf::Acc acc3027(st);
        for (zf::Arcs it3024(st, t3020); it3024.next();) {
          if (!(it3024.label == 1)) continue;
          rt.tick();
          const zf::Label h3025 = it3024.label;
          const zf::S t3026 = it3024.target;
          const zf::S s3029 = r41(rt, K0, t3026);
          const zf::S r3028 = s3029;
          acc3027.add(r3028);
        }
        s3023 = acc3027.done();
      }
      zf::S s3030;
      {
        zf::Acc acc3034(st);
        for (zf::Arcs it3031(st, t3020); it3031.next();) {
          if (!(it3031.label == 2)) continue;
          rt.tick();
          const zf::Label h3032 = it3031.label;
          const zf::S t3033 = it3031.target;
          zf::S s3036;
          {
            zf::Acc acc3040(st);
            for (zf::Arcs it3037(st, t3033); it3037.next();) {
              if (!(it3037.label == 1)) continue;
              rt.tick();
              const zf::Label h3038 = it3037.label;
              const zf::S t3039 = it3037.target;
              zf::S s3042;
              {
                zf::Acc acc3046(st);
                for (zf::Arcs it3043(st, t3039); it3043.next();) {
                  if (!(it3043.label == 1)) continue;
                  rt.tick();
                  const zf::Label h3044 = it3043.label;
                  const zf::S t3045 = it3043.target;
                  zf::S s3048;
                  {
                    zf::Acc acc3052(st);
                    for (zf::Arcs it3049(st, t3045); it3049.next();) {
                      if (!(it3049.label == 2)) continue;
                      rt.tick();
                      const zf::Label h3050 = it3049.label;
                      const zf::S t3051 = it3049.target;
                      const zf::S s3054 = zf::has_depth_in(st, t3051, 1, {2}, true) ? L9 : zf::kEmpty;
                      const zf::S r3053 = s3054;
                      acc3052.add(r3053);
                    }
                    s3048 = acc3052.done();
                  }
                  const zf::S r3047 = s3048;
                  acc3046.add(r3047);
                }
                s3042 = acc3046.done();
              }
              zf::S s3055;
              {
                zf::Acc acc3059(st);
                for (zf::Arcs it3056(st, t3039); it3056.next();) {
                  if (!(it3056.label == 2)) continue;
                  rt.tick();
                  const zf::Label h3057 = it3056.label;
                  const zf::S t3058 = it3056.target;
                  const zf::S s3061 = zf::has_depth_in(st, t3058, 1, {2}, true) ? L9 : zf::kEmpty;
                  const zf::S r3060 = s3061;
                  acc3059.add(r3060);
                }
                s3055 = acc3059.done();
              }
              const zf::S r3041 = zf::mat(st, zf::uni(zf::cat(zf::base(s3042), L12), zf::cat(zf::base(s3055), L13)));
              acc3040.add(r3041);
            }
            s3036 = acc3040.done();
          }
          const zf::S s3062 = zf::has_depth_in(st, t3033, 1, {2}, true) ? L14 : zf::kEmpty;
          const zf::S r3035 = zf::mat(st, zf::uni(zf::base(s3036), zf::base(s3062)));
          acc3034.add(r3035);
        }
        s3030 = acc3034.done();
      }
      const zf::S r3022 = zf::mat(st, zf::uni(zf::base(s3023), zf::base(s3030)));
      acc3021.add(r3022);
    }
    s3017 = acc3021.done();
  }
  zf::S s3063;
  {
    zf::Acc acc3067(st);
    for (zf::Arcs it3064(st, b0); it3064.next();) {
      if (!(it3064.label == 2)) continue;
      rt.tick();
      const zf::Label h3065 = it3064.label;
      const zf::S t3066 = it3064.target;
      zf::S s3069;
      {
        zf::Acc acc3073(st);
        for (zf::Arcs it3070(st, t3066); it3070.next();) {
          if (!(it3070.label == 1)) continue;
          rt.tick();
          const zf::Label h3071 = it3070.label;
          const zf::S t3072 = it3070.target;
          const zf::S s3075 = r41(rt, K5, t3072);
          const zf::S r3074 = s3075;
          acc3073.add(r3074);
        }
        s3069 = acc3073.done();
      }
      const zf::S s3076 = zf::has_depth_in(st, t3066, 1, {2}, true) ? L15 : zf::kEmpty;
      const zf::S r3068 = zf::mat(st, zf::uni(zf::base(s3069), zf::base(s3076)));
      acc3067.add(r3068);
    }
    s3063 = acc3067.done();
  }
  zf::S s3077 = zf::kEmpty;
  if (zf::has_groups(st, b0)) {
    const zf::Path p3078 = zf::Path::cat(K4, a1);
    const zf::Path p3079 = zf::Path::cat(K10, a0);
    s3077 = zf::mat(st, zf::union_of({L18, zf::mat(st, zf::single(st, p3078)), zf::mat(st, zf::single(st, p3079))}));
  }
  return zf::mat(st, zf::union_of({s3017, s3063, s3077}));
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3080;
  {
    zf::Acc acc3084(st);
    for (zf::Arcs it3081(st, b0); it3081.next();) {
      if (!(it3081.label == 1)) continue;
      rt.tick();
      const zf::Label h3082 = it3081.label;
      const zf::S t3083 = it3081.target;
      zf::S s3086;
      {
        zf::Acc acc3090(st);
        for (zf::Arcs it3087(st, t3083); it3087.next();) {
          if (!(it3087.label == 1)) continue;
          rt.tick();
          const zf::Label h3088 = it3087.label;
          const zf::S t3089 = it3087.target;
          zf::S s3092;
          {
            zf::Acc acc3096(st);
            for (zf::Arcs it3093(st, t3089); it3093.next();) {
              if (!(it3093.label == 2)) continue;
              rt.tick();
              const zf::Label h3094 = it3093.label;
              const zf::S t3095 = it3093.target;
              zf::S s3098;
              {
                zf::Acc acc3102(st);
                for (zf::Arcs it3099(st, t3095); it3099.next();) {
                  if (!(it3099.label == 2)) continue;
                  rt.tick();
                  const zf::Label h3100 = it3099.label;
                  const zf::S t3101 = it3099.target;
                  const zf::Path p3104 = zf::Path::cat(a0, K7);
                  const zf::S s3105 = r35(rt, p3104, a1, t3101);
                  const zf::S r3103 = s3105;
                  acc3102.add(r3103);
                }
                s3098 = acc3102.done();
              }
              const zf::S r3097 = s3098;
              acc3096.add(r3097);
            }
            s3092 = acc3096.done();
          }
          const zf::S r3091 = s3092;
          acc3090.add(r3091);
        }
        s3086 = acc3090.done();
      }
      zf::S s3106;
      {
        zf::Acc acc3110(st);
        for (zf::Arcs it3107(st, t3083); it3107.next();) {
          if (!(it3107.label == 2)) continue;
          rt.tick();
          const zf::Label h3108 = it3107.label;
          const zf::S t3109 = it3107.target;
          zf::S s3112;
          {
            zf::Acc acc3116(st);
            for (zf::Arcs it3113(st, t3109); it3113.next();) {
              if (!(it3113.label == 2)) continue;
              rt.tick();
              const zf::Label h3114 = it3113.label;
              const zf::S t3115 = it3113.target;
              const zf::Path p3118 = zf::Path::cat(a0, K4);
              const zf::S s3119 = r35(rt, p3118, a1, t3115);
              const zf::S r3117 = s3119;
              acc3116.add(r3117);
            }
            s3112 = acc3116.done();
          }
          const zf::S r3111 = s3112;
          acc3110.add(r3111);
        }
        s3106 = acc3110.done();
      }
      const zf::S r3085 = zf::mat(st, zf::uni(zf::base(s3086), zf::base(s3106)));
      acc3084.add(r3085);
    }
    s3080 = acc3084.done();
  }
  zf::S s3120;
  {
    zf::Acc acc3124(st);
    for (zf::Arcs it3121(st, b0); it3121.next();) {
      if (!(it3121.label == 2)) continue;
      rt.tick();
      const zf::Label h3122 = it3121.label;
      const zf::S t3123 = it3121.target;
      zf::S s3126;
      {
        zf::Acc acc3130(st);
        for (zf::Arcs it3127(st, t3123); it3127.next();) {
          if (!(it3127.label == 1)) continue;
          rt.tick();
          const zf::Label h3128 = it3127.label;
          const zf::S t3129 = it3127.target;
          zf::S s3132;
          {
            zf::Acc acc3136(st);
            for (zf::Arcs it3133(st, t3129); it3133.next();) {
              if (!(it3133.label == 2)) continue;
              rt.tick();
              const zf::Label h3134 = it3133.label;
              const zf::S t3135 = it3133.target;
              zf::S s3138;
              {
                zf::Acc acc3142(st);
                for (zf::Arcs it3139(st, t3135); it3139.next();) {
                  if (!(it3139.label == 2)) continue;
                  rt.tick();
                  const zf::Label h3140 = it3139.label;
                  const zf::S t3141 = it3139.target;
                  const zf::Path p3144 = zf::Path::cat(a0, K8);
                  const zf::S s3145 = r35(rt, p3144, a1, t3141);
                  const zf::S r3143 = s3145;
                  acc3142.add(r3143);
                }
                s3138 = acc3142.done();
              }
              const zf::S r3137 = s3138;
              acc3136.add(r3137);
            }
            s3132 = acc3136.done();
          }
          const zf::S r3131 = s3132;
          acc3130.add(r3131);
        }
        s3126 = acc3130.done();
      }
      zf::S s3146;
      {
        zf::Acc acc3150(st);
        for (zf::Arcs it3147(st, t3123); it3147.next();) {
          if (!(it3147.label == 2)) continue;
          rt.tick();
          const zf::Label h3148 = it3147.label;
          const zf::S t3149 = it3147.target;
          const zf::Path p3152 = zf::Path::cat(a0, K6);
          const zf::S s3153 = r35(rt, p3152, a1, t3149);
          const zf::S r3151 = s3153;
          acc3150.add(r3151);
        }
        s3146 = acc3150.done();
      }
      const zf::S r3125 = zf::mat(st, zf::uni(zf::base(s3126), zf::base(s3146)));
      acc3124.add(r3125);
    }
    s3120 = acc3124.done();
  }
  return zf::mat(st, zf::uni(zf::base(s3080), zf::base(s3120)));
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3154;
  {
    zf::Acc acc3158(st);
    for (zf::Arcs it3155(st, b0); it3155.next();) {
      if (!(it3155.label == 1)) continue;
      rt.tick();
      const zf::Label h3156 = it3155.label;
      const zf::S t3157 = it3155.target;
      zf::S s3160;
      {
        zf::Acc acc3164(st);
        for (zf::Arcs it3161(st, t3157); it3161.next();) {
          if (!(it3161.label == 1)) continue;
          rt.tick();
          const zf::Label h3162 = it3161.label;
          const zf::S t3163 = it3161.target;
          const zf::S s3166 = r42(rt, K0, t3163);
          const zf::S r3165 = s3166;
          acc3164.add(r3165);
        }
        s3160 = acc3164.done();
      }
      zf::S s3167;
      {
        zf::Acc acc3171(st);
        for (zf::Arcs it3168(st, t3157); it3168.next();) {
          if (!(it3168.label == 2)) continue;
          rt.tick();
          const zf::Label h3169 = it3168.label;
          const zf::S t3170 = it3168.target;
          zf::S s3173;
          {
            zf::Acc acc3177(st);
            for (zf::Arcs it3174(st, t3170); it3174.next();) {
              if (!(it3174.label == 1)) continue;
              rt.tick();
              const zf::Label h3175 = it3174.label;
              const zf::S t3176 = it3174.target;
              zf::S s3179;
              {
                zf::Acc acc3183(st);
                for (zf::Arcs it3180(st, t3176); it3180.next();) {
                  if (!(it3180.label == 1)) continue;
                  rt.tick();
                  const zf::Label h3181 = it3180.label;
                  const zf::S t3182 = it3180.target;
                  zf::S s3185;
                  {
                    zf::Acc acc3189(st);
                    for (zf::Arcs it3186(st, t3182); it3186.next();) {
                      if (!(it3186.label == 2)) continue;
                      rt.tick();
                      const zf::Label h3187 = it3186.label;
                      const zf::S t3188 = it3186.target;
                      const zf::S s3191 = zf::has_depth_in(st, t3188, 1, {2}, true) ? L9 : zf::kEmpty;
                      const zf::S r3190 = s3191;
                      acc3189.add(r3190);
                    }
                    s3185 = acc3189.done();
                  }
                  const zf::S r3184 = s3185;
                  acc3183.add(r3184);
                }
                s3179 = acc3183.done();
              }
              zf::S s3192;
              {
                zf::Acc acc3196(st);
                for (zf::Arcs it3193(st, t3176); it3193.next();) {
                  if (!(it3193.label == 2)) continue;
                  rt.tick();
                  const zf::Label h3194 = it3193.label;
                  const zf::S t3195 = it3193.target;
                  const zf::S s3198 = zf::has_depth_in(st, t3195, 1, {2}, true) ? L9 : zf::kEmpty;
                  const zf::S r3197 = s3198;
                  acc3196.add(r3197);
                }
                s3192 = acc3196.done();
              }
              const zf::S r3178 = zf::mat(st, zf::uni(zf::cat(zf::base(s3179), L19), zf::cat(zf::base(s3192), L18)));
              acc3177.add(r3178);
            }
            s3173 = acc3177.done();
          }
          const zf::S s3199 = zf::has_depth_in(st, t3170, 1, {2}, true) ? L20 : zf::kEmpty;
          const zf::S r3172 = zf::mat(st, zf::uni(zf::base(s3173), zf::base(s3199)));
          acc3171.add(r3172);
        }
        s3167 = acc3171.done();
      }
      const zf::S r3159 = zf::mat(st, zf::uni(zf::base(s3160), zf::base(s3167)));
      acc3158.add(r3159);
    }
    s3154 = acc3158.done();
  }
  zf::S s3200;
  {
    zf::Acc acc3204(st);
    for (zf::Arcs it3201(st, b0); it3201.next();) {
      if (!(it3201.label == 2)) continue;
      rt.tick();
      const zf::Label h3202 = it3201.label;
      const zf::S t3203 = it3201.target;
      zf::S s3206;
      {
        zf::Acc acc3210(st);
        for (zf::Arcs it3207(st, t3203); it3207.next();) {
          if (!(it3207.label == 1)) continue;
          rt.tick();
          const zf::Label h3208 = it3207.label;
          const zf::S t3209 = it3207.target;
          const zf::S s3212 = r42(rt, K5, t3209);
          const zf::S r3211 = s3212;
          acc3210.add(r3211);
        }
        s3206 = acc3210.done();
      }
      const zf::S s3213 = zf::has_depth_in(st, t3203, 1, {2}, true) ? L21 : zf::kEmpty;
      const zf::S r3205 = zf::mat(st, zf::uni(zf::base(s3206), zf::base(s3213)));
      acc3204.add(r3205);
    }
    s3200 = acc3204.done();
  }
  zf::S s3214 = zf::kEmpty;
  if (zf::has_groups(st, b0)) {
    const zf::Path p3215 = zf::Path::cat(K4, a1);
    const zf::Path p3216 = zf::Path::cat(K10, a0);
    s3214 = zf::mat(st, zf::union_of({L13, zf::mat(st, zf::single(st, p3215)), zf::mat(st, zf::single(st, p3216))}));
  }
  return zf::mat(st, zf::union_of({s3154, s3200, s3214}));
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3217;
  {
    zf::Acc acc3221(st);
    for (zf::Arcs it3218(st, b0); it3218.next();) {
      if (!(it3218.label == 1)) continue;
      rt.tick();
      const zf::Label h3219 = it3218.label;
      const zf::S t3220 = it3218.target;
      zf::S s3223;
      {
        zf::Acc acc3227(st);
        for (zf::Arcs it3224(st, t3220); it3224.next();) {
          if (!(it3224.label == 1)) continue;
          rt.tick();
          const zf::Label h3225 = it3224.label;
          const zf::S t3226 = it3224.target;
          zf::S s3229;
          {
            zf::Acc acc3233(st);
            for (zf::Arcs it3230(st, t3226); it3230.next();) {
              if (!(it3230.label == 2)) continue;
              rt.tick();
              const zf::Label h3231 = it3230.label;
              const zf::S t3232 = it3230.target;
              zf::S s3235;
              {
                zf::Acc acc3239(st);
                for (zf::Arcs it3236(st, t3232); it3236.next();) {
                  if (!(it3236.label == 2)) continue;
                  rt.tick();
                  const zf::Label h3237 = it3236.label;
                  const zf::S t3238 = it3236.target;
                  const zf::S s3241 = st.unwrap(t3238, a1);
                  const zf::Path p3242 = zf::Path::cat(a0, K7);
                  const zf::S r3240 = zf::mat(st, zf::wrap(zf::base(s3241), p3242));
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
      zf::S s3243;
      {
        zf::Acc acc3247(st);
        for (zf::Arcs it3244(st, t3220); it3244.next();) {
          if (!(it3244.label == 2)) continue;
          rt.tick();
          const zf::Label h3245 = it3244.label;
          const zf::S t3246 = it3244.target;
          zf::S s3249;
          {
            zf::Acc acc3253(st);
            for (zf::Arcs it3250(st, t3246); it3250.next();) {
              if (!(it3250.label == 2)) continue;
              rt.tick();
              const zf::Label h3251 = it3250.label;
              const zf::S t3252 = it3250.target;
              const zf::S s3255 = st.unwrap(t3252, a1);
              const zf::Path p3256 = zf::Path::cat(a0, K4);
              const zf::S r3254 = zf::mat(st, zf::wrap(zf::base(s3255), p3256));
              acc3253.add(r3254);
            }
            s3249 = acc3253.done();
          }
          const zf::S r3248 = s3249;
          acc3247.add(r3248);
        }
        s3243 = acc3247.done();
      }
      const zf::S r3222 = zf::mat(st, zf::uni(zf::base(s3223), zf::base(s3243)));
      acc3221.add(r3222);
    }
    s3217 = acc3221.done();
  }
  zf::S s3257;
  {
    zf::Acc acc3261(st);
    for (zf::Arcs it3258(st, b0); it3258.next();) {
      if (!(it3258.label == 2)) continue;
      rt.tick();
      const zf::Label h3259 = it3258.label;
      const zf::S t3260 = it3258.target;
      zf::S s3263;
      {
        zf::Acc acc3267(st);
        for (zf::Arcs it3264(st, t3260); it3264.next();) {
          if (!(it3264.label == 1)) continue;
          rt.tick();
          const zf::Label h3265 = it3264.label;
          const zf::S t3266 = it3264.target;
          zf::S s3269;
          {
            zf::Acc acc3273(st);
            for (zf::Arcs it3270(st, t3266); it3270.next();) {
              if (!(it3270.label == 2)) continue;
              rt.tick();
              const zf::Label h3271 = it3270.label;
              const zf::S t3272 = it3270.target;
              zf::S s3275;
              {
                zf::Acc acc3279(st);
                for (zf::Arcs it3276(st, t3272); it3276.next();) {
                  if (!(it3276.label == 2)) continue;
                  rt.tick();
                  const zf::Label h3277 = it3276.label;
                  const zf::S t3278 = it3276.target;
                  const zf::S s3281 = st.unwrap(t3278, a1);
                  const zf::Path p3282 = zf::Path::cat(a0, K8);
                  const zf::S r3280 = zf::mat(st, zf::wrap(zf::base(s3281), p3282));
                  acc3279.add(r3280);
                }
                s3275 = acc3279.done();
              }
              const zf::S r3274 = s3275;
              acc3273.add(r3274);
            }
            s3269 = acc3273.done();
          }
          const zf::S r3268 = s3269;
          acc3267.add(r3268);
        }
        s3263 = acc3267.done();
      }
      zf::S s3283;
      {
        zf::Acc acc3287(st);
        for (zf::Arcs it3284(st, t3260); it3284.next();) {
          if (!(it3284.label == 2)) continue;
          rt.tick();
          const zf::Label h3285 = it3284.label;
          const zf::S t3286 = it3284.target;
          const zf::S s3289 = st.unwrap(t3286, a1);
          const zf::Path p3290 = zf::Path::cat(a0, K6);
          const zf::S r3288 = zf::mat(st, zf::wrap(zf::base(s3289), p3290));
          acc3287.add(r3288);
        }
        s3283 = acc3287.done();
      }
      const zf::S r3262 = zf::mat(st, zf::uni(zf::base(s3263), zf::base(s3283)));
      acc3261.add(r3262);
    }
    s3257 = acc3261.done();
  }
  return zf::mat(st, zf::uni(zf::base(s3217), zf::base(s3257)));
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3291;
  {
    zf::Acc acc3295(st);
    for (zf::Arcs it3292(st, b0); it3292.next();) {
      if (!(it3292.label == 1)) continue;
      rt.tick();
      const zf::Label h3293 = it3292.label;
      const zf::S t3294 = it3292.target;
      const zf::Path p3297 = zf::Path::cat(a0, K11);
      const zf::S s3298 = r38(rt, p3297, t3294, b1);
      const zf::S r3296 = s3298;
      acc3295.add(r3296);
    }
    s3291 = acc3295.done();
  }
  zf::S s3299;
  {
    zf::Acc acc3303(st);
    for (zf::Arcs it3300(st, b0); it3300.next();) {
      if (!(it3300.label == 2)) continue;
      rt.tick();
      const zf::Label h3301 = it3300.label;
      const zf::S t3302 = it3300.target;
      zf::S s3305;
      {
        zf::Acc acc3309(st);
        for (zf::Arcs it3306(st, t3302); it3306.next();) {
          if (!(it3306.label == 1)) continue;
          rt.tick();
          const zf::Label h3307 = it3306.label;
          const zf::S t3308 = it3306.target;
          const zf::Path p3311 = zf::Path::cat(a0, K5);
          const zf::S s3312 = r43(rt, p3311, t3308, b1);
          const zf::S r3310 = s3312;
          acc3309.add(r3310);
        }
        s3305 = acc3309.done();
      }
      zf::S s3313 = zf::kEmpty;
      if (zf::has_depth_in(st, t3302, 1, {2}, true)) {
        const zf::Path p3314 = zf::Path::cat(a0, K6);
        const zf::S s3315 = zf::mat(st, zf::single(st, p3314));
        const zf::S s3316 = st.unwrap(b1, K10);
        const zf::S s3317 = st.unwrap(b1, K8);
        const zf::S s3318 = st.unwrap(b1, K6);
        const zf::S s3319 = st.unwrap(b1, K4);
        const zf::S s3320 = zf::mat(st, zf::cat(zf::base(s3319), s3316));
        s3313 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s3315), zf::base(L2)), zf::mat(st, zf::cat(zf::cat(zf::base(s3316), s3317), s3318)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3315), zf::base(L3)), zf::mat(st, zf::cat(zf::cat(zf::base(s3319), s3317), s3318)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3315), zf::base(L4)), zf::mat(st, zf::cat(zf::base(s3320), s3318)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3315), zf::base(L5)), zf::mat(st, zf::cat(zf::base(s3320), s3317))))}));
      }
      const zf::S r3304 = zf::mat(st, zf::uni(zf::base(s3305), zf::base(s3313)));
      acc3303.add(r3304);
    }
    s3299 = acc3303.done();
  }
  return zf::mat(st, zf::uni(zf::base(s3291), zf::base(s3299)));
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3321;
  {
    zf::Acc acc3325(st);
    for (zf::Arcs it3322(st, b0); it3322.next();) {
      if (!(it3322.label == 1)) continue;
      rt.tick();
      const zf::Label h3323 = it3322.label;
      const zf::S t3324 = it3322.target;
      const zf::Path p3327 = zf::Path::cat(a0, K11);
      const zf::S s3328 = r43(rt, p3327, t3324, b1);
      const zf::S r3326 = s3328;
      acc3325.add(r3326);
    }
    s3321 = acc3325.done();
  }
  zf::S s3329;
  {
    zf::Acc acc3333(st);
    for (zf::Arcs it3330(st, b0); it3330.next();) {
      if (!(it3330.label == 2)) continue;
      rt.tick();
      const zf::Label h3331 = it3330.label;
      const zf::S t3332 = it3330.target;
      const zf::S s3335 = zf::has_depth_in(st, t3332, 1, {2}, true) ? L9 : zf::kEmpty;
      const zf::S r3334 = s3335;
      acc3333.add(r3334);
    }
    s3329 = acc3333.done();
  }
  const zf::Path p3336 = zf::Path::cat(a0, K6);
  const zf::S s3337 = zf::mat(st, zf::single(st, p3336));
  const zf::S s3338 = st.unwrap(b1, K10);
  const zf::S s3339 = st.unwrap(b1, K8);
  const zf::S s3340 = st.unwrap(b1, K6);
  const zf::S s3341 = st.unwrap(b1, K4);
  const zf::S s3342 = zf::mat(st, zf::cat(zf::base(s3341), s3338));
  return zf::mat(st, zf::uni(zf::base(s3321), zf::cat(zf::base(s3329), zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s3337), zf::base(L2)), zf::mat(st, zf::cat(zf::cat(zf::base(s3338), s3339), s3340)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3337), zf::base(L3)), zf::mat(st, zf::cat(zf::cat(zf::base(s3341), s3339), s3340)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3337), zf::base(L4)), zf::mat(st, zf::cat(zf::base(s3342), s3340)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3337), zf::base(L5)), zf::mat(st, zf::cat(zf::base(s3342), s3339))))})))));
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3343;
  {
    zf::Acc acc3347(st);
    for (zf::Arcs it3344(st, b0); it3344.next();) {
      if (!(it3344.label == 1)) continue;
      rt.tick();
      const zf::Label h3345 = it3344.label;
      const zf::S t3346 = it3344.target;
      zf::S s3349;
      {
        zf::Acc acc3353(st);
        for (zf::Arcs it3350(st, t3346); it3350.next();) {
          if (!(it3350.label == 1)) continue;
          rt.tick();
          const zf::Label h3351 = it3350.label;
          const zf::S t3352 = it3350.target;
          zf::S s3355;
          {
            zf::Acc acc3359(st);
            for (zf::Arcs it3356(st, t3352); it3356.next();) {
              if (!(it3356.label == 2)) continue;
              rt.tick();
              const zf::Label h3357 = it3356.label;
              const zf::S t3358 = it3356.target;
              const zf::S s3361 = zf::has_depth_in(st, t3358, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r3360 = s3361;
              acc3359.add(r3360);
            }
            s3355 = acc3359.done();
          }
          const zf::S r3354 = s3355;
          acc3353.add(r3354);
        }
        s3349 = acc3353.done();
      }
      const zf::Path p3362 = zf::Path::cat(a0, K7);
      const zf::Path p3363 = zf::Path::cat(K6, p3362);
      zf::S s3364;
      {
        zf::Acc acc3368(st);
        for (zf::Arcs it3365(st, t3346); it3365.next();) {
          if (!(it3365.label == 2)) continue;
          rt.tick();
          const zf::Label h3366 = it3365.label;
          const zf::S t3367 = it3365.target;
          const zf::S s3370 = zf::has_depth_in(st, t3367, 1, {2}, true) ? L9 : zf::kEmpty;
          const zf::S r3369 = s3370;
          acc3368.add(r3369);
        }
        s3364 = acc3368.done();
      }
      const zf::Path p3371 = zf::Path::cat(a0, K4);
      const zf::Path p3372 = zf::Path::cat(K6, p3371);
      const zf::S r3348 = zf::mat(st, zf::uni(zf::cat(zf::base(s3349), zf::mat(st, zf::single(st, p3363))), zf::cat(zf::base(s3364), zf::mat(st, zf::single(st, p3372)))));
      acc3347.add(r3348);
    }
    s3343 = acc3347.done();
  }
  zf::S s3373;
  {
    zf::Acc acc3377(st);
    for (zf::Arcs it3374(st, b0); it3374.next();) {
      if (!(it3374.label == 2)) continue;
      rt.tick();
      const zf::Label h3375 = it3374.label;
      const zf::S t3376 = it3374.target;
      zf::S s3379;
      {
        zf::Acc acc3383(st);
        for (zf::Arcs it3380(st, t3376); it3380.next();) {
          if (!(it3380.label == 1)) continue;
          rt.tick();
          const zf::Label h3381 = it3380.label;
          const zf::S t3382 = it3380.target;
          zf::S s3385;
          {
            zf::Acc acc3389(st);
            for (zf::Arcs it3386(st, t3382); it3386.next();) {
              if (!(it3386.label == 2)) continue;
              rt.tick();
              const zf::Label h3387 = it3386.label;
              const zf::S t3388 = it3386.target;
              const zf::S s3391 = zf::has_depth_in(st, t3388, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r3390 = s3391;
              acc3389.add(r3390);
            }
            s3385 = acc3389.done();
          }
          const zf::S r3384 = s3385;
          acc3383.add(r3384);
        }
        s3379 = acc3383.done();
      }
      const zf::Path p3392 = zf::Path::cat(a0, K8);
      const zf::Path p3393 = zf::Path::cat(K6, p3392);
      zf::S s3394 = zf::kEmpty;
      if (zf::has_depth_in(st, t3376, 1, {2}, true)) {
        const zf::Path p3395 = zf::Path::cat(a0, K6);
        const zf::Path p3396 = zf::Path::cat(K6, p3395);
        s3394 = zf::mat(st, zf::single(st, p3396));
      }
      const zf::S r3378 = zf::mat(st, zf::uni(zf::cat(zf::base(s3379), zf::mat(st, zf::single(st, p3393))), zf::base(s3394)));
      acc3377.add(r3378);
    }
    s3373 = acc3377.done();
  }
  return zf::mat(st, zf::uni(zf::base(s3343), zf::base(s3373)));
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3397;
  {
    zf::Acc acc3401(st);
    for (zf::Arcs it3398(st, b0); it3398.next();) {
      if (!(it3398.label == 1)) continue;
      rt.tick();
      const zf::Label h3399 = it3398.label;
      const zf::S t3400 = it3398.target;
      zf::S s3403;
      {
        zf::Acc acc3407(st);
        for (zf::Arcs it3404(st, t3400); it3404.next();) {
          if (!(it3404.label == 1)) continue;
          rt.tick();
          const zf::Label h3405 = it3404.label;
          const zf::S t3406 = it3404.target;
          zf::S s3409;
          {
            zf::Acc acc3413(st);
            for (zf::Arcs it3410(st, t3406); it3410.next();) {
              if (!(it3410.label == 2)) continue;
              rt.tick();
              const zf::Label h3411 = it3410.label;
              const zf::S t3412 = it3410.target;
              const zf::S s3415 = zf::has_depth_in(st, t3412, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r3414 = s3415;
              acc3413.add(r3414);
            }
            s3409 = acc3413.done();
          }
          const zf::S r3408 = s3409;
          acc3407.add(r3408);
        }
        s3403 = acc3407.done();
      }
      const zf::Path p3416 = zf::Path::cat(a0, K7);
      const zf::Path p3417 = zf::Path::cat(K6, p3416);
      zf::S s3418;
      {
        zf::Acc acc3422(st);
        for (zf::Arcs it3419(st, t3400); it3419.next();) {
          if (!(it3419.label == 2)) continue;
          rt.tick();
          const zf::Label h3420 = it3419.label;
          const zf::S t3421 = it3419.target;
          const zf::S s3424 = zf::has_depth_in(st, t3421, 1, {2}, true) ? L9 : zf::kEmpty;
          const zf::S r3423 = s3424;
          acc3422.add(r3423);
        }
        s3418 = acc3422.done();
      }
      const zf::Path p3425 = zf::Path::cat(a0, K4);
      const zf::Path p3426 = zf::Path::cat(K6, p3425);
      const zf::S r3402 = zf::mat(st, zf::uni(zf::cat(zf::base(s3403), zf::mat(st, zf::single(st, p3417))), zf::cat(zf::base(s3418), zf::mat(st, zf::single(st, p3426)))));
      acc3401.add(r3402);
    }
    s3397 = acc3401.done();
  }
  zf::S s3427;
  {
    zf::Acc acc3431(st);
    for (zf::Arcs it3428(st, b0); it3428.next();) {
      if (!(it3428.label == 2)) continue;
      rt.tick();
      const zf::Label h3429 = it3428.label;
      const zf::S t3430 = it3428.target;
      zf::S s3433;
      {
        zf::Acc acc3437(st);
        for (zf::Arcs it3434(st, t3430); it3434.next();) {
          if (!(it3434.label == 1)) continue;
          rt.tick();
          const zf::Label h3435 = it3434.label;
          const zf::S t3436 = it3434.target;
          zf::S s3439;
          {
            zf::Acc acc3443(st);
            for (zf::Arcs it3440(st, t3436); it3440.next();) {
              if (!(it3440.label == 2)) continue;
              rt.tick();
              const zf::Label h3441 = it3440.label;
              const zf::S t3442 = it3440.target;
              const zf::S s3445 = zf::has_depth_in(st, t3442, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r3444 = s3445;
              acc3443.add(r3444);
            }
            s3439 = acc3443.done();
          }
          const zf::S r3438 = s3439;
          acc3437.add(r3438);
        }
        s3433 = acc3437.done();
      }
      const zf::Path p3446 = zf::Path::cat(a0, K8);
      const zf::Path p3447 = zf::Path::cat(K6, p3446);
      zf::S s3448 = zf::kEmpty;
      if (zf::has_depth_in(st, t3430, 1, {2}, true)) {
        const zf::Path p3449 = zf::Path::cat(a0, K6);
        const zf::Path p3450 = zf::Path::cat(K6, p3449);
        s3448 = zf::mat(st, zf::single(st, p3450));
      }
      const zf::S r3432 = zf::mat(st, zf::uni(zf::cat(zf::base(s3433), zf::mat(st, zf::single(st, p3447))), zf::base(s3448)));
      acc3431.add(r3432);
    }
    s3427 = acc3431.done();
  }
  return zf::mat(st, zf::uni(zf::base(s3397), zf::base(s3427)));
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3451;
  {
    zf::Acc acc3455(st);
    for (zf::Arcs it3452(st, b0); it3452.next();) {
      if (!(it3452.label == 1)) continue;
      rt.tick();
      const zf::Label h3453 = it3452.label;
      const zf::S t3454 = it3452.target;
      zf::S s3457;
      {
        zf::Acc acc3461(st);
        for (zf::Arcs it3458(st, t3454); it3458.next();) {
          if (!(it3458.label == 1)) continue;
          rt.tick();
          const zf::Label h3459 = it3458.label;
          const zf::S t3460 = it3458.target;
          zf::S s3463;
          {
            zf::Acc acc3467(st);
            for (zf::Arcs it3464(st, t3460); it3464.next();) {
              if (!(it3464.label == 2)) continue;
              rt.tick();
              const zf::Label h3465 = it3464.label;
              const zf::S t3466 = it3464.target;
              const zf::S s3469 = zf::has_depth_in(st, t3466, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r3468 = s3469;
              acc3467.add(r3468);
            }
            s3463 = acc3467.done();
          }
          const zf::S r3462 = s3463;
          acc3461.add(r3462);
        }
        s3457 = acc3461.done();
      }
      const zf::Path p3470 = zf::Path::cat(a0, K7);
      const zf::Path p3471 = zf::Path::cat(K6, p3470);
      zf::S s3472;
      {
        zf::Acc acc3476(st);
        for (zf::Arcs it3473(st, t3454); it3473.next();) {
          if (!(it3473.label == 2)) continue;
          rt.tick();
          const zf::Label h3474 = it3473.label;
          const zf::S t3475 = it3473.target;
          const zf::S s3478 = zf::has_depth_in(st, t3475, 1, {2}, true) ? L9 : zf::kEmpty;
          const zf::S r3477 = s3478;
          acc3476.add(r3477);
        }
        s3472 = acc3476.done();
      }
      const zf::Path p3479 = zf::Path::cat(a0, K4);
      const zf::Path p3480 = zf::Path::cat(K6, p3479);
      const zf::S r3456 = zf::mat(st, zf::uni(zf::cat(zf::base(s3457), zf::mat(st, zf::single(st, p3471))), zf::cat(zf::base(s3472), zf::mat(st, zf::single(st, p3480)))));
      acc3455.add(r3456);
    }
    s3451 = acc3455.done();
  }
  zf::S s3481;
  {
    zf::Acc acc3485(st);
    for (zf::Arcs it3482(st, b0); it3482.next();) {
      if (!(it3482.label == 2)) continue;
      rt.tick();
      const zf::Label h3483 = it3482.label;
      const zf::S t3484 = it3482.target;
      zf::S s3487;
      {
        zf::Acc acc3491(st);
        for (zf::Arcs it3488(st, t3484); it3488.next();) {
          if (!(it3488.label == 1)) continue;
          rt.tick();
          const zf::Label h3489 = it3488.label;
          const zf::S t3490 = it3488.target;
          zf::S s3493;
          {
            zf::Acc acc3497(st);
            for (zf::Arcs it3494(st, t3490); it3494.next();) {
              if (!(it3494.label == 2)) continue;
              rt.tick();
              const zf::Label h3495 = it3494.label;
              const zf::S t3496 = it3494.target;
              const zf::S s3499 = zf::has_depth_in(st, t3496, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r3498 = s3499;
              acc3497.add(r3498);
            }
            s3493 = acc3497.done();
          }
          const zf::S r3492 = s3493;
          acc3491.add(r3492);
        }
        s3487 = acc3491.done();
      }
      const zf::Path p3500 = zf::Path::cat(a0, K8);
      const zf::Path p3501 = zf::Path::cat(K6, p3500);
      zf::S s3502 = zf::kEmpty;
      if (zf::has_depth_in(st, t3484, 1, {2}, true)) {
        const zf::Path p3503 = zf::Path::cat(a0, K6);
        const zf::Path p3504 = zf::Path::cat(K6, p3503);
        s3502 = zf::mat(st, zf::single(st, p3504));
      }
      const zf::S r3486 = zf::mat(st, zf::uni(zf::cat(zf::base(s3487), zf::mat(st, zf::single(st, p3501))), zf::base(s3502)));
      acc3485.add(r3486);
    }
    s3481 = acc3485.done();
  }
  return zf::mat(st, zf::uni(zf::base(s3451), zf::base(s3481)));
}
static zf::S r42(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3505;
  {
    zf::Acc acc3509(st);
    for (zf::Arcs it3506(st, b0); it3506.next();) {
      if (!(it3506.label == 1)) continue;
      rt.tick();
      const zf::Label h3507 = it3506.label;
      const zf::S t3508 = it3506.target;
      zf::S s3511;
      {
        zf::Acc acc3515(st);
        for (zf::Arcs it3512(st, t3508); it3512.next();) {
          if (!(it3512.label == 1)) continue;
          rt.tick();
          const zf::Label h3513 = it3512.label;
          const zf::S t3514 = it3512.target;
          zf::S s3517;
          {
            zf::Acc acc3521(st);
            for (zf::Arcs it3518(st, t3514); it3518.next();) {
              if (!(it3518.label == 2)) continue;
              rt.tick();
              const zf::Label h3519 = it3518.label;
              const zf::S t3520 = it3518.target;
              const zf::S s3523 = zf::has_depth_in(st, t3520, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r3522 = s3523;
              acc3521.add(r3522);
            }
            s3517 = acc3521.done();
          }
          const zf::S r3516 = s3517;
          acc3515.add(r3516);
        }
        s3511 = acc3515.done();
      }
      const zf::Path p3524 = zf::Path::cat(a0, K7);
      const zf::Path p3525 = zf::Path::cat(K8, p3524);
      zf::S s3526;
      {
        zf::Acc acc3530(st);
        for (zf::Arcs it3527(st, t3508); it3527.next();) {
          if (!(it3527.label == 2)) continue;
          rt.tick();
          const zf::Label h3528 = it3527.label;
          const zf::S t3529 = it3527.target;
          const zf::S s3532 = zf::has_depth_in(st, t3529, 1, {2}, true) ? L9 : zf::kEmpty;
          const zf::S r3531 = s3532;
          acc3530.add(r3531);
        }
        s3526 = acc3530.done();
      }
      const zf::Path p3533 = zf::Path::cat(a0, K4);
      const zf::Path p3534 = zf::Path::cat(K8, p3533);
      const zf::S r3510 = zf::mat(st, zf::uni(zf::cat(zf::base(s3511), zf::mat(st, zf::single(st, p3525))), zf::cat(zf::base(s3526), zf::mat(st, zf::single(st, p3534)))));
      acc3509.add(r3510);
    }
    s3505 = acc3509.done();
  }
  zf::S s3535;
  {
    zf::Acc acc3539(st);
    for (zf::Arcs it3536(st, b0); it3536.next();) {
      if (!(it3536.label == 2)) continue;
      rt.tick();
      const zf::Label h3537 = it3536.label;
      const zf::S t3538 = it3536.target;
      zf::S s3541;
      {
        zf::Acc acc3545(st);
        for (zf::Arcs it3542(st, t3538); it3542.next();) {
          if (!(it3542.label == 1)) continue;
          rt.tick();
          const zf::Label h3543 = it3542.label;
          const zf::S t3544 = it3542.target;
          zf::S s3547;
          {
            zf::Acc acc3551(st);
            for (zf::Arcs it3548(st, t3544); it3548.next();) {
              if (!(it3548.label == 2)) continue;
              rt.tick();
              const zf::Label h3549 = it3548.label;
              const zf::S t3550 = it3548.target;
              const zf::S s3553 = zf::has_depth_in(st, t3550, 1, {2}, true) ? L9 : zf::kEmpty;
              const zf::S r3552 = s3553;
              acc3551.add(r3552);
            }
            s3547 = acc3551.done();
          }
          const zf::S r3546 = s3547;
          acc3545.add(r3546);
        }
        s3541 = acc3545.done();
      }
      const zf::Path p3554 = zf::Path::cat(a0, K8);
      const zf::Path p3555 = zf::Path::cat(K8, p3554);
      zf::S s3556 = zf::kEmpty;
      if (zf::has_depth_in(st, t3538, 1, {2}, true)) {
        const zf::Path p3557 = zf::Path::cat(a0, K6);
        const zf::Path p3558 = zf::Path::cat(K8, p3557);
        s3556 = zf::mat(st, zf::single(st, p3558));
      }
      const zf::S r3540 = zf::mat(st, zf::uni(zf::cat(zf::base(s3541), zf::mat(st, zf::single(st, p3555))), zf::base(s3556)));
      acc3539.add(r3540);
    }
    s3535 = acc3539.done();
  }
  return zf::mat(st, zf::uni(zf::base(s3505), zf::base(s3535)));
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s3559;
  {
    zf::Acc acc3563(st);
    for (zf::Arcs it3560(st, b0); it3560.next();) {
      if (!(it3560.label == 2)) continue;
      rt.tick();
      const zf::Label h3561 = it3560.label;
      const zf::S t3562 = it3560.target;
      const zf::S s3565 = zf::has_depth_in(st, t3562, 1, {2}, true) ? L9 : zf::kEmpty;
      const zf::S r3564 = s3565;
      acc3563.add(r3564);
    }
    s3559 = acc3563.done();
  }
  const zf::Path p3566 = zf::Path::cat(a0, K6);
  const zf::S s3567 = zf::mat(st, zf::single(st, p3566));
  const zf::S s3568 = st.unwrap(b1, K10);
  const zf::S s3569 = st.unwrap(b1, K8);
  const zf::S s3570 = st.unwrap(b1, K6);
  const zf::S s3571 = st.unwrap(b1, K4);
  const zf::S s3572 = zf::mat(st, zf::cat(zf::base(s3571), s3568));
  return zf::mat(st, zf::cat(zf::base(s3559), zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s3567), zf::base(L2)), zf::mat(st, zf::cat(zf::cat(zf::base(s3568), s3569), s3570)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3567), zf::base(L3)), zf::mat(st, zf::cat(zf::cat(zf::base(s3571), s3569), s3570)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3567), zf::base(L4)), zf::mat(st, zf::cat(zf::base(s3572), s3570)))), zf::mat(st, zf::cat(zf::inter(zf::base(s3567), zf::base(L5)), zf::mat(st, zf::cat(zf::base(s3572), s3569))))}))));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 16);
  L2 = rt.st.lit(L2d, L2e, 1);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 1);
  L5 = rt.st.lit(L5d, L5e, 1);
  L6 = rt.st.lit(L6d, L6e, 1);
  L7 = rt.st.lit(L7d, L7e, 1);
  L8 = rt.st.lit(L8d, L8e, 4);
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
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S m17 = zf::kUnset;
  auto mk18 = [&]() -> zf::S {
    const zf::S s19 = r0(rt, K1, L1);
    return s19;
  };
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
          if (!(it6.label == 1)) continue;
          rt.tick();
          const zf::Label h7 = it6.label;
          const zf::S t8 = it6.target;
          zf::S s11;
          {
            zf::Acc acc15(st);
            for (zf::Arcs it12(st, t8); it12.next();) {
              if (!(it12.label == 1)) continue;
              rt.tick();
              const zf::Label h13 = it12.label;
              const zf::S t14 = it12.target;
              if (m17 == zf::kUnset) m17 = mk18();
              const zf::S s20 = r1(rt, K0, t14, m17);
              const zf::S r16 = s20;
              acc15.add(r16);
            }
            s11 = acc15.done();
          }
          zf::S s21;
          {
            zf::Acc acc25(st);
            for (zf::Arcs it22(st, t8); it22.next();) {
              if (!(it22.label == 2)) continue;
              rt.tick();
              const zf::Label h23 = it22.label;
              const zf::S t24 = it22.target;
              zf::S s27;
              {
                zf::Acc acc31(st);
                for (zf::Arcs it28(st, t24); it28.next();) {
                  if (!(it28.label == 1)) continue;
                  rt.tick();
                  const zf::Label h29 = it28.label;
                  const zf::S t30 = it28.target;
                  zf::S s33;
                  {
                    zf::Acc acc37(st);
                    for (zf::Arcs it34(st, t30); it34.next();) {
                      if (!(it34.label == 1)) continue;
                      rt.tick();
                      const zf::Label h35 = it34.label;
                      const zf::S t36 = it34.target;
                      zf::S s39;
                      {
                        zf::Acc acc43(st);
                        for (zf::Arcs it40(st, t36); it40.next();) {
                          if (!(it40.label == 2)) continue;
                          rt.tick();
                          const zf::Label h41 = it40.label;
                          const zf::S t42 = it40.target;
                          zf::S s45;
                          {
                            zf::Acc acc49(st);
                            for (zf::Arcs it46(st, t42); it46.next();) {
                              if (!(it46.label == 2)) continue;
                              rt.tick();
                              const zf::Label h47 = it46.label;
                              const zf::S t48 = it46.target;
                              if (m17 == zf::kUnset) m17 = mk18();
                              const zf::S s51 = r2(rt, K2, t48, m17);
                              const zf::S r50 = s51;
                              acc49.add(r50);
                            }
                            s45 = acc49.done();
                          }
                          const zf::S r44 = s45;
                          acc43.add(r44);
                        }
                        s39 = acc43.done();
                      }
                      const zf::S r38 = s39;
                      acc37.add(r38);
                    }
                    s33 = acc37.done();
                  }
                  zf::S s52;
                  {
                    zf::Acc acc56(st);
                    for (zf::Arcs it53(st, t30); it53.next();) {
                      if (!(it53.label == 2)) continue;
                      rt.tick();
                      const zf::Label h54 = it53.label;
                      const zf::S t55 = it53.target;
                      zf::S s58;
                      {
                        zf::Acc acc62(st);
                        for (zf::Arcs it59(st, t55); it59.next();) {
                          if (!(it59.label == 2)) continue;
                          rt.tick();
                          const zf::Label h60 = it59.label;
                          const zf::S t61 = it59.target;
                          if (m17 == zf::kUnset) m17 = mk18();
                          const zf::S s64 = r2(rt, K3, t61, m17);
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
                  const zf::S r32 = zf::mat(st, zf::uni(zf::base(s33), zf::base(s52)));
                  acc31.add(r32);
                }
                s27 = acc31.done();
              }
              zf::S s65;
              {
                zf::Acc acc69(st);
                for (zf::Arcs it66(st, t24); it66.next();) {
                  if (!(it66.label == 2)) continue;
                  rt.tick();
                  const zf::Label h67 = it66.label;
                  const zf::S t68 = it66.target;
                  if (m17 == zf::kUnset) m17 = mk18();
                  const zf::S s71 = r2(rt, K4, t68, m17);
                  const zf::S r70 = s71;
                  acc69.add(r70);
                }
                s65 = acc69.done();
              }
              const zf::S r26 = zf::mat(st, zf::uni(zf::base(s27), zf::base(s65)));
              acc25.add(r26);
            }
            s21 = acc25.done();
          }
          const zf::S r10 = zf::mat(st, zf::uni(zf::base(s11), zf::base(s21)));
          acc9.add(r10);
        }
        s5 = acc9.done();
      }
      zf::S s72;
      {
        zf::Acc acc76(st);
        for (zf::Arcs it73(st, delta3); it73.next();) {
          if (!(it73.label == 2)) continue;
          rt.tick();
          const zf::Label h74 = it73.label;
          const zf::S t75 = it73.target;
          zf::S s78;
          {
            zf::Acc acc82(st);
            for (zf::Arcs it79(st, t75); it79.next();) {
              if (!(it79.label == 1)) continue;
              rt.tick();
              const zf::Label h80 = it79.label;
              const zf::S t81 = it79.target;
              if (m17 == zf::kUnset) m17 = mk18();
              const zf::S s84 = r1(rt, K5, t81, m17);
              const zf::S r83 = s84;
              acc82.add(r83);
            }
            s78 = acc82.done();
          }
          zf::S s85;
          {
            zf::Acc acc89(st);
            for (zf::Arcs it86(st, t75); it86.next();) {
              if (!(it86.label == 2)) continue;
              rt.tick();
              const zf::Label h87 = it86.label;
              const zf::S t88 = it86.target;
              if (m17 == zf::kUnset) m17 = mk18();
              const zf::S s91 = r2(rt, K6, t88, m17);
              const zf::S r90 = s91;
              acc89.add(r90);
            }
            s85 = acc89.done();
          }
          const zf::S r77 = zf::mat(st, zf::uni(zf::base(s78), zf::base(s85)));
          acc76.add(r77);
        }
        s72 = acc76.done();
      }
      const zf::S step4 = zf::mat(st, zf::union_of({delta3, s5, s72}));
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
  {"7214e716fded31de0b86", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
