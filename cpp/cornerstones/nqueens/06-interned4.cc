// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 94486ec05cb1f90f5345
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 2};
static const zf::Path K1{1, 1, 1, 3};
static const zf::Path K2{1, 1, 1, 4};
static const zf::Path K3{1, 1, 1, 5};
static const zf::Label L0d[] = {1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 5};
static const uint32_t L0e[] = {4, 8, 12, 16};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 4, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 6};
static const uint32_t L1e[] = {8, 16, 24, 32};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 2, 1, 1, 1, 1};
static const uint32_t L2e[] = {8};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 5, 1, 1, 1, 2, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 3, 1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 5, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 6, 1, 1, 1, 3, 1, 1, 1, 5, 1, 1, 1, 7, 1, 1, 1, 4, 1, 1, 1, 2, 1, 1, 1, 5, 1, 1, 1, 4, 1, 1, 1, 3, 1, 1, 1, 6, 1, 1, 1, 4, 1, 1, 1, 4, 1, 1, 1, 7, 1, 1, 1, 4, 1, 1, 1, 5, 1, 1, 1, 8, 1, 1, 1, 5, 1, 1, 1, 2, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 3, 1, 1, 1, 7, 1, 1, 1, 5, 1, 1, 1, 4, 1, 1, 1, 8, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 9};
static const uint32_t L3e[] = {12, 24, 36, 48, 60, 72, 84, 96, 108, 120, 132, 144, 156, 168, 180, 192};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 3, 1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 4, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 3, 1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 4, 1, 1, 1, 1, 1, 1, 1, 5, 1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 5, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 5, 1, 1, 1, 4, 1, 1, 1, 2, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 1};
static const uint32_t L4e[] = {12, 24, 36, 48, 60, 72, 84, 96, 108, 120};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 2, 1, 1, 1, 5, 1, 1, 1, 3, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 3, 1, 1, 1, 5, 1, 1, 1, 4, 1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 4, 1, 1, 1, 4, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 2, 1, 1, 1, 5, 1, 1, 1, 3, 1, 1, 1, 5, 1, 1, 1, 4, 1, 1, 1, 5, 1, 1, 1, 5};
static const uint32_t L5e[] = {8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 3, 1, 1, 1, 5, 1, 1, 1, 4, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 7};
static const uint32_t L6e[] = {8, 16, 24, 32};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 1};
static const uint32_t L7e[] = {8, 16};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {1, 1, 1, 2, 1, 1, 1, 5, 1, 1, 1, 3, 1, 1, 1, 6, 1, 1, 1, 4, 1, 1, 1, 7, 1, 1, 1, 5, 1, 1, 1, 8};
static const uint32_t L8e[] = {8, 16, 24, 32};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 1};
static const uint32_t L9e[] = {8, 16, 24};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {1, 1, 1, 2, 1, 1, 1, 6, 1, 1, 1, 3, 1, 1, 1, 7, 1, 1, 1, 4, 1, 1, 1, 8, 1, 1, 1, 5, 1, 1, 1, 9};
static const uint32_t L10e[] = {8, 16, 24, 32};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {1, 1, 1, 2, 1, 1, 1, 4, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 2, 1, 1, 1, 5, 1, 1, 1, 1};
static const uint32_t L11e[] = {8, 16, 24, 32};
static zf::S L11 = zf::kEmpty;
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
  zf::S s4;
  {
    zf::Acc acc8(st);
    for (zf::Arcs it5(st, L0); it5.next();) {
      rt.tick();
      const zf::Label h6 = it5.label;
      const zf::S t7 = it5.target;
      const zf::Path hp60 = zf::Path::one(h6);
      zf::S s10;
      {
        zf::Acc acc14(st);
        for (zf::Arcs it11(st, t7); it11.next();) {
          rt.tick();
          const zf::Label h12 = it11.label;
          const zf::S t13 = it11.target;
          const zf::Path hp61 = zf::Path::one(h12);
          const zf::Path p62 = zf::Path::cat(hp60, hp61);
          zf::S s16;
          {
            zf::Acc acc20(st);
            for (zf::Arcs it17(st, t13); it17.next();) {
              rt.tick();
              const zf::Label h18 = it17.label;
              const zf::S t19 = it17.target;
              const zf::Path hp63 = zf::Path::one(h18);
              const zf::Path p64 = zf::Path::cat(p62, hp63);
              zf::S s22;
              {
                zf::Acc acc26(st);
                for (zf::Arcs it23(st, t19); it23.next();) {
                  rt.tick();
                  const zf::Label h24 = it23.label;
                  const zf::S t25 = it23.target;
                  const zf::Path hp65 = zf::Path::one(h24);
                  const zf::Path p66 = zf::Path::cat(p64, hp65);
                  zf::S s28;
                  {
                    zf::Acc acc32(st);
                    for (zf::Arcs it29(st, L0); it29.next();) {
                      rt.tick();
                      const zf::Label h30 = it29.label;
                      const zf::S t31 = it29.target;
                      const zf::Path hp52 = zf::Path::one(h30);
                      const zf::S s67 = zf::mat(st, zf::single(st, p66));
                      const zf::S s70 = st.unwrap(L3, p66);
                      const zf::S s72 = st.unwrap(L4, p66);
                      zf::S s34;
                      {
                        zf::Acc acc38(st);
                        for (zf::Arcs it35(st, t31); it35.next();) {
                          rt.tick();
                          const zf::Label h36 = it35.label;
                          const zf::S t37 = it35.target;
                          const zf::Path hp53 = zf::Path::one(h36);
                          const zf::Path p54 = zf::Path::cat(hp52, hp53);
                          zf::S s40;
                          {
                            zf::Acc acc44(st);
                            for (zf::Arcs it41(st, t37); it41.next();) {
                              rt.tick();
                              const zf::Label h42 = it41.label;
                              const zf::S t43 = it41.target;
                              const zf::Path hp55 = zf::Path::one(h42);
                              const zf::Path p56 = zf::Path::cat(p54, hp55);
                              zf::S s46;
                              {
                                zf::Acc acc50(st);
                                for (zf::Arcs it47(st, t43); it47.next();) {
                                  rt.tick();
                                  const zf::Label h48 = it47.label;
                                  const zf::S t49 = it47.target;
                                  const zf::Path hp57 = zf::Path::one(h48);
                                  const zf::Path p58 = zf::Path::cat(p56, hp57);
                                  const zf::Path p59 = zf::Path::cat(K0, p58);
                                  const zf::S s68 = st.unwrap(L1, p58);
                                  const zf::S s69 = st.unwrap(L2, p58);
                                  const zf::S s71 = st.unwrap(s70, p58);
                                  const zf::S s73 = st.unwrap(s72, p58);
                                  const zf::S r51 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, p59)), zf::mat(st, zf::wrap(zf::base(s67), p58)), zf::mat(st, zf::cat(zf::uni(zf::base(s68), zf::base(s69)), zf::mat(st, zf::uni(zf::base(s71), zf::base(s73)))))}));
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
                  const zf::S s74 = zf::mat(st, zf::inter(zf::base(s28), zf::base(L5)));
                  const zf::S r27 = zf::mat(st, zf::wrap(zf::base(s74), p66));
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
  zf::S s124;
  {
    zf::Acc acc128(st);
    for (zf::Arcs it125(st, L0); it125.next();) {
      rt.tick();
      const zf::Label h126 = it125.label;
      const zf::S t127 = it125.target;
      const zf::Path hp180 = zf::Path::one(h126);
      zf::S s130;
      {
        zf::Acc acc134(st);
        for (zf::Arcs it131(st, t127); it131.next();) {
          rt.tick();
          const zf::Label h132 = it131.label;
          const zf::S t133 = it131.target;
          const zf::Path hp181 = zf::Path::one(h132);
          const zf::Path p182 = zf::Path::cat(hp180, hp181);
          zf::S s136;
          {
            zf::Acc acc140(st);
            for (zf::Arcs it137(st, t133); it137.next();) {
              rt.tick();
              const zf::Label h138 = it137.label;
              const zf::S t139 = it137.target;
              const zf::Path hp183 = zf::Path::one(h138);
              const zf::Path p184 = zf::Path::cat(p182, hp183);
              zf::S s142;
              {
                zf::Acc acc146(st);
                for (zf::Arcs it143(st, t139); it143.next();) {
                  rt.tick();
                  const zf::Label h144 = it143.label;
                  const zf::S t145 = it143.target;
                  const zf::Path hp185 = zf::Path::one(h144);
                  const zf::Path p186 = zf::Path::cat(p184, hp185);
                  zf::S s148;
                  {
                    zf::Acc acc152(st);
                    for (zf::Arcs it149(st, L0); it149.next();) {
                      rt.tick();
                      const zf::Label h150 = it149.label;
                      const zf::S t151 = it149.target;
                      const zf::Path hp172 = zf::Path::one(h150);
                      const zf::S s187 = zf::mat(st, zf::single(st, p186));
                      const zf::S s190 = st.unwrap(L3, p186);
                      const zf::S s192 = st.unwrap(L4, p186);
                      zf::S s154;
                      {
                        zf::Acc acc158(st);
                        for (zf::Arcs it155(st, t151); it155.next();) {
                          rt.tick();
                          const zf::Label h156 = it155.label;
                          const zf::S t157 = it155.target;
                          const zf::Path hp173 = zf::Path::one(h156);
                          const zf::Path p174 = zf::Path::cat(hp172, hp173);
                          zf::S s160;
                          {
                            zf::Acc acc164(st);
                            for (zf::Arcs it161(st, t157); it161.next();) {
                              rt.tick();
                              const zf::Label h162 = it161.label;
                              const zf::S t163 = it161.target;
                              const zf::Path hp175 = zf::Path::one(h162);
                              const zf::Path p176 = zf::Path::cat(p174, hp175);
                              zf::S s166;
                              {
                                zf::Acc acc170(st);
                                for (zf::Arcs it167(st, t163); it167.next();) {
                                  rt.tick();
                                  const zf::Label h168 = it167.label;
                                  const zf::S t169 = it167.target;
                                  const zf::Path hp177 = zf::Path::one(h168);
                                  const zf::Path p178 = zf::Path::cat(p176, hp177);
                                  const zf::Path p179 = zf::Path::cat(K1, p178);
                                  const zf::S s188 = st.unwrap(L6, p178);
                                  const zf::S s189 = st.unwrap(L7, p178);
                                  const zf::S s191 = st.unwrap(s190, p178);
                                  const zf::S s193 = st.unwrap(s192, p178);
                                  const zf::S r171 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, p179)), zf::mat(st, zf::wrap(zf::base(s187), p178)), zf::mat(st, zf::cat(zf::uni(zf::base(s188), zf::base(s189)), zf::mat(st, zf::uni(zf::base(s191), zf::base(s193)))))}));
                                  acc170.add(r171);
                                }
                                s166 = acc170.done();
                              }
                              const zf::S r165 = s166;
                              acc164.add(r165);
                            }
                            s160 = acc164.done();
                          }
                          const zf::S r159 = s160;
                          acc158.add(r159);
                        }
                        s154 = acc158.done();
                      }
                      const zf::S r153 = s154;
                      acc152.add(r153);
                    }
                    s148 = acc152.done();
                  }
                  const zf::S s194 = zf::mat(st, zf::inter(zf::base(s148), zf::base(L5)));
                  const zf::S r147 = zf::mat(st, zf::wrap(zf::base(s194), p186));
                  acc146.add(r147);
                }
                s142 = acc146.done();
              }
              const zf::S r141 = s142;
              acc140.add(r141);
            }
            s136 = acc140.done();
          }
          const zf::S r135 = s136;
          acc134.add(r135);
        }
        s130 = acc134.done();
      }
      const zf::S r129 = s130;
      acc128.add(r129);
    }
    s124 = acc128.done();
  }
  zf::S s3;
  {
    zf::Acc acc78(st);
    for (zf::Arcs it75(st, s4); it75.next();) {
      rt.tick();
      const zf::Label h76 = it75.label;
      const zf::S t77 = it75.target;
      const zf::Path hp204 = zf::Path::one(h76);
      zf::S s80;
      {
        zf::Acc acc84(st);
        for (zf::Arcs it81(st, t77); it81.next();) {
          rt.tick();
          const zf::Label h82 = it81.label;
          const zf::S t83 = it81.target;
          const zf::Path hp205 = zf::Path::one(h82);
          const zf::Path p206 = zf::Path::cat(hp204, hp205);
          zf::S s86;
          {
            zf::Acc acc90(st);
            for (zf::Arcs it87(st, t83); it87.next();) {
              rt.tick();
              const zf::Label h88 = it87.label;
              const zf::S t89 = it87.target;
              const zf::Path hp207 = zf::Path::one(h88);
              const zf::Path p208 = zf::Path::cat(p206, hp207);
              zf::S s92;
              {
                zf::Acc acc96(st);
                for (zf::Arcs it93(st, t89); it93.next();) {
                  rt.tick();
                  const zf::Label h94 = it93.label;
                  const zf::S t95 = it93.target;
                  const zf::S s99 = st.unwrap(t95, K1);
                  const zf::S s100 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s99)));
                  const zf::Path hp209 = zf::Path::one(h94);
                  const zf::Path p210 = zf::Path::cat(p208, hp209);
                  zf::S s98;
                  {
                    zf::Acc acc104(st);
                    for (zf::Arcs it101(st, s100); it101.next();) {
                      rt.tick();
                      const zf::Label h102 = it101.label;
                      const zf::S t103 = it101.target;
                      const zf::Path hp195 = zf::Path::one(h102);
                      zf::S s106;
                      {
                        zf::Acc acc110(st);
                        for (zf::Arcs it107(st, t103); it107.next();) {
                          rt.tick();
                          const zf::Label h108 = it107.label;
                          const zf::S t109 = it107.target;
                          const zf::Path hp196 = zf::Path::one(h108);
                          const zf::Path p197 = zf::Path::cat(hp195, hp196);
                          zf::S s112;
                          {
                            zf::Acc acc116(st);
                            for (zf::Arcs it113(st, t109); it113.next();) {
                              rt.tick();
                              const zf::Label h114 = it113.label;
                              const zf::S t115 = it113.target;
                              const zf::Path hp198 = zf::Path::one(h114);
                              const zf::Path p199 = zf::Path::cat(p197, hp198);
                              zf::S s118;
                              {
                                zf::Acc acc122(st);
                                for (zf::Arcs it119(st, t115); it119.next();) {
                                  rt.tick();
                                  const zf::Label h120 = it119.label;
                                  const zf::S t121 = it119.target;
                                  const zf::Path hp200 = zf::Path::one(h120);
                                  const zf::Path p201 = zf::Path::cat(p199, hp200);
                                  const zf::S s202 = st.unwrap(s124, p201);
                                  const zf::S s203 = zf::mat(st, zf::uni(zf::base(s202), zf::base(t95)));
                                  const zf::Path p211 = zf::Path::cat(p201, p210);
                                  const zf::S r123 = zf::mat(st, zf::wrap(zf::base(s203), p211));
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
                    s98 = acc104.done();
                  }
                  const zf::S r97 = s98;
                  acc96.add(r97);
                }
                s92 = acc96.done();
              }
              const zf::S r91 = s92;
              acc90.add(r91);
            }
            s86 = acc90.done();
          }
          const zf::S r85 = s86;
          acc84.add(r85);
        }
        s80 = acc84.done();
      }
      const zf::S r79 = s80;
      acc78.add(r79);
    }
    s3 = acc78.done();
  }
  zf::S s285;
  {
    zf::Acc acc289(st);
    for (zf::Arcs it286(st, L0); it286.next();) {
      rt.tick();
      const zf::Label h287 = it286.label;
      const zf::S t288 = it286.target;
      const zf::Path hp341 = zf::Path::one(h287);
      zf::S s291;
      {
        zf::Acc acc295(st);
        for (zf::Arcs it292(st, t288); it292.next();) {
          rt.tick();
          const zf::Label h293 = it292.label;
          const zf::S t294 = it292.target;
          const zf::Path hp342 = zf::Path::one(h293);
          const zf::Path p343 = zf::Path::cat(hp341, hp342);
          zf::S s297;
          {
            zf::Acc acc301(st);
            for (zf::Arcs it298(st, t294); it298.next();) {
              rt.tick();
              const zf::Label h299 = it298.label;
              const zf::S t300 = it298.target;
              const zf::Path hp344 = zf::Path::one(h299);
              const zf::Path p345 = zf::Path::cat(p343, hp344);
              zf::S s303;
              {
                zf::Acc acc307(st);
                for (zf::Arcs it304(st, t300); it304.next();) {
                  rt.tick();
                  const zf::Label h305 = it304.label;
                  const zf::S t306 = it304.target;
                  const zf::Path hp346 = zf::Path::one(h305);
                  const zf::Path p347 = zf::Path::cat(p345, hp346);
                  zf::S s309;
                  {
                    zf::Acc acc313(st);
                    for (zf::Arcs it310(st, L0); it310.next();) {
                      rt.tick();
                      const zf::Label h311 = it310.label;
                      const zf::S t312 = it310.target;
                      const zf::Path hp333 = zf::Path::one(h311);
                      const zf::S s348 = zf::mat(st, zf::single(st, p347));
                      const zf::S s351 = st.unwrap(L3, p347);
                      const zf::S s353 = st.unwrap(L4, p347);
                      zf::S s315;
                      {
                        zf::Acc acc319(st);
                        for (zf::Arcs it316(st, t312); it316.next();) {
                          rt.tick();
                          const zf::Label h317 = it316.label;
                          const zf::S t318 = it316.target;
                          const zf::Path hp334 = zf::Path::one(h317);
                          const zf::Path p335 = zf::Path::cat(hp333, hp334);
                          zf::S s321;
                          {
                            zf::Acc acc325(st);
                            for (zf::Arcs it322(st, t318); it322.next();) {
                              rt.tick();
                              const zf::Label h323 = it322.label;
                              const zf::S t324 = it322.target;
                              const zf::Path hp336 = zf::Path::one(h323);
                              const zf::Path p337 = zf::Path::cat(p335, hp336);
                              zf::S s327;
                              {
                                zf::Acc acc331(st);
                                for (zf::Arcs it328(st, t324); it328.next();) {
                                  rt.tick();
                                  const zf::Label h329 = it328.label;
                                  const zf::S t330 = it328.target;
                                  const zf::Path hp338 = zf::Path::one(h329);
                                  const zf::Path p339 = zf::Path::cat(p337, hp338);
                                  const zf::Path p340 = zf::Path::cat(K2, p339);
                                  const zf::S s349 = st.unwrap(L8, p339);
                                  const zf::S s350 = st.unwrap(L9, p339);
                                  const zf::S s352 = st.unwrap(s351, p339);
                                  const zf::S s354 = st.unwrap(s353, p339);
                                  const zf::S r332 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, p340)), zf::mat(st, zf::wrap(zf::base(s348), p339)), zf::mat(st, zf::cat(zf::uni(zf::base(s349), zf::base(s350)), zf::mat(st, zf::uni(zf::base(s352), zf::base(s354)))))}));
                                  acc331.add(r332);
                                }
                                s327 = acc331.done();
                              }
                              const zf::S r326 = s327;
                              acc325.add(r326);
                            }
                            s321 = acc325.done();
                          }
                          const zf::S r320 = s321;
                          acc319.add(r320);
                        }
                        s315 = acc319.done();
                      }
                      const zf::S r314 = s315;
                      acc313.add(r314);
                    }
                    s309 = acc313.done();
                  }
                  const zf::S s355 = zf::mat(st, zf::inter(zf::base(s309), zf::base(L5)));
                  const zf::S r308 = zf::mat(st, zf::wrap(zf::base(s355), p347));
                  acc307.add(r308);
                }
                s303 = acc307.done();
              }
              const zf::S r302 = s303;
              acc301.add(r302);
            }
            s297 = acc301.done();
          }
          const zf::S r296 = s297;
          acc295.add(r296);
        }
        s291 = acc295.done();
      }
      const zf::S r290 = s291;
      acc289.add(r290);
    }
    s285 = acc289.done();
  }
  zf::S s2;
  {
    zf::Acc acc215(st);
    for (zf::Arcs it212(st, s3); it212.next();) {
      rt.tick();
      const zf::Label h213 = it212.label;
      const zf::S t214 = it212.target;
      const zf::Path hp365 = zf::Path::one(h213);
      zf::S s217;
      {
        zf::Acc acc221(st);
        for (zf::Arcs it218(st, t214); it218.next();) {
          rt.tick();
          const zf::Label h219 = it218.label;
          const zf::S t220 = it218.target;
          const zf::Path hp366 = zf::Path::one(h219);
          const zf::Path p367 = zf::Path::cat(hp365, hp366);
          zf::S s223;
          {
            zf::Acc acc227(st);
            for (zf::Arcs it224(st, t220); it224.next();) {
              rt.tick();
              const zf::Label h225 = it224.label;
              const zf::S t226 = it224.target;
              const zf::Path hp368 = zf::Path::one(h225);
              const zf::Path p369 = zf::Path::cat(p367, hp368);
              zf::S s229;
              {
                zf::Acc acc233(st);
                for (zf::Arcs it230(st, t226); it230.next();) {
                  rt.tick();
                  const zf::Label h231 = it230.label;
                  const zf::S t232 = it230.target;
                  const zf::Path hp370 = zf::Path::one(h231);
                  const zf::Path p371 = zf::Path::cat(p369, hp370);
                  zf::S s235;
                  {
                    zf::Acc acc239(st);
                    for (zf::Arcs it236(st, t232); it236.next();) {
                      rt.tick();
                      const zf::Label h237 = it236.label;
                      const zf::S t238 = it236.target;
                      const zf::Path hp372 = zf::Path::one(h237);
                      zf::S s241;
                      {
                        zf::Acc acc245(st);
                        for (zf::Arcs it242(st, t238); it242.next();) {
                          rt.tick();
                          const zf::Label h243 = it242.label;
                          const zf::S t244 = it242.target;
                          const zf::Path hp373 = zf::Path::one(h243);
                          const zf::Path p374 = zf::Path::cat(hp372, hp373);
                          zf::S s247;
                          {
                            zf::Acc acc251(st);
                            for (zf::Arcs it248(st, t244); it248.next();) {
                              rt.tick();
                              const zf::Label h249 = it248.label;
                              const zf::S t250 = it248.target;
                              const zf::Path hp375 = zf::Path::one(h249);
                              const zf::Path p376 = zf::Path::cat(p374, hp375);
                              zf::S s253;
                              {
                                zf::Acc acc257(st);
                                for (zf::Arcs it254(st, t250); it254.next();) {
                                  rt.tick();
                                  const zf::Label h255 = it254.label;
                                  const zf::S t256 = it254.target;
                                  const zf::S s260 = st.unwrap(t256, K2);
                                  const zf::S s261 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s260)));
                                  const zf::Path hp377 = zf::Path::one(h255);
                                  const zf::Path p378 = zf::Path::cat(p376, hp377);
                                  const zf::Path p379 = zf::Path::cat(p371, p378);
                                  zf::S s259;
                                  {
                                    zf::Acc acc265(st);
                                    for (zf::Arcs it262(st, s261); it262.next();) {
                                      rt.tick();
                                      const zf::Label h263 = it262.label;
                                      const zf::S t264 = it262.target;
                                      const zf::Path hp356 = zf::Path::one(h263);
                                      zf::S s267;
                                      {
                                        zf::Acc acc271(st);
                                        for (zf::Arcs it268(st, t264); it268.next();) {
                                          rt.tick();
                                          const zf::Label h269 = it268.label;
                                          const zf::S t270 = it268.target;
                                          const zf::Path hp357 = zf::Path::one(h269);
                                          const zf::Path p358 = zf::Path::cat(hp356, hp357);
                                          zf::S s273;
                                          {
                                            zf::Acc acc277(st);
                                            for (zf::Arcs it274(st, t270); it274.next();) {
                                              rt.tick();
                                              const zf::Label h275 = it274.label;
                                              const zf::S t276 = it274.target;
                                              const zf::Path hp359 = zf::Path::one(h275);
                                              const zf::Path p360 = zf::Path::cat(p358, hp359);
                                              zf::S s279;
                                              {
                                                zf::Acc acc283(st);
                                                for (zf::Arcs it280(st, t276); it280.next();) {
                                                rt.tick();
                                                const zf::Label h281 = it280.label;
                                                const zf::S t282 = it280.target;
                                                const zf::Path hp361 = zf::Path::one(h281);
                                                const zf::Path p362 = zf::Path::cat(p360, hp361);
                                                const zf::S s363 = st.unwrap(s285, p362);
                                                const zf::S s364 = zf::mat(st, zf::uni(zf::base(s363), zf::base(t256)));
                                                const zf::Path p380 = zf::Path::cat(p362, p379);
                                                const zf::S r284 = zf::mat(st, zf::wrap(zf::base(s364), p380));
                                                acc283.add(r284);
                                                }
                                                s279 = acc283.done();
                                              }
                                              const zf::S r278 = s279;
                                              acc277.add(r278);
                                            }
                                            s273 = acc277.done();
                                          }
                                          const zf::S r272 = s273;
                                          acc271.add(r272);
                                        }
                                        s267 = acc271.done();
                                      }
                                      const zf::S r266 = s267;
                                      acc265.add(r266);
                                    }
                                    s259 = acc265.done();
                                  }
                                  const zf::S r258 = s259;
                                  acc257.add(r258);
                                }
                                s253 = acc257.done();
                              }
                              const zf::S r252 = s253;
                              acc251.add(r252);
                            }
                            s247 = acc251.done();
                          }
                          const zf::S r246 = s247;
                          acc245.add(r246);
                        }
                        s241 = acc245.done();
                      }
                      const zf::S r240 = s241;
                      acc239.add(r240);
                    }
                    s235 = acc239.done();
                  }
                  const zf::S r234 = s235;
                  acc233.add(r234);
                }
                s229 = acc233.done();
              }
              const zf::S r228 = s229;
              acc227.add(r228);
            }
            s223 = acc227.done();
          }
          const zf::S r222 = s223;
          acc221.add(r222);
        }
        s217 = acc221.done();
      }
      const zf::S r216 = s217;
      acc215.add(r216);
    }
    s2 = acc215.done();
  }
  zf::S s478;
  {
    zf::Acc acc482(st);
    for (zf::Arcs it479(st, L0); it479.next();) {
      rt.tick();
      const zf::Label h480 = it479.label;
      const zf::S t481 = it479.target;
      const zf::Path hp534 = zf::Path::one(h480);
      zf::S s484;
      {
        zf::Acc acc488(st);
        for (zf::Arcs it485(st, t481); it485.next();) {
          rt.tick();
          const zf::Label h486 = it485.label;
          const zf::S t487 = it485.target;
          const zf::Path hp535 = zf::Path::one(h486);
          const zf::Path p536 = zf::Path::cat(hp534, hp535);
          zf::S s490;
          {
            zf::Acc acc494(st);
            for (zf::Arcs it491(st, t487); it491.next();) {
              rt.tick();
              const zf::Label h492 = it491.label;
              const zf::S t493 = it491.target;
              const zf::Path hp537 = zf::Path::one(h492);
              const zf::Path p538 = zf::Path::cat(p536, hp537);
              zf::S s496;
              {
                zf::Acc acc500(st);
                for (zf::Arcs it497(st, t493); it497.next();) {
                  rt.tick();
                  const zf::Label h498 = it497.label;
                  const zf::S t499 = it497.target;
                  const zf::Path hp539 = zf::Path::one(h498);
                  const zf::Path p540 = zf::Path::cat(p538, hp539);
                  zf::S s502;
                  {
                    zf::Acc acc506(st);
                    for (zf::Arcs it503(st, L0); it503.next();) {
                      rt.tick();
                      const zf::Label h504 = it503.label;
                      const zf::S t505 = it503.target;
                      const zf::Path hp526 = zf::Path::one(h504);
                      const zf::S s541 = zf::mat(st, zf::single(st, p540));
                      const zf::S s544 = st.unwrap(L3, p540);
                      const zf::S s546 = st.unwrap(L4, p540);
                      zf::S s508;
                      {
                        zf::Acc acc512(st);
                        for (zf::Arcs it509(st, t505); it509.next();) {
                          rt.tick();
                          const zf::Label h510 = it509.label;
                          const zf::S t511 = it509.target;
                          const zf::Path hp527 = zf::Path::one(h510);
                          const zf::Path p528 = zf::Path::cat(hp526, hp527);
                          zf::S s514;
                          {
                            zf::Acc acc518(st);
                            for (zf::Arcs it515(st, t511); it515.next();) {
                              rt.tick();
                              const zf::Label h516 = it515.label;
                              const zf::S t517 = it515.target;
                              const zf::Path hp529 = zf::Path::one(h516);
                              const zf::Path p530 = zf::Path::cat(p528, hp529);
                              zf::S s520;
                              {
                                zf::Acc acc524(st);
                                for (zf::Arcs it521(st, t517); it521.next();) {
                                  rt.tick();
                                  const zf::Label h522 = it521.label;
                                  const zf::S t523 = it521.target;
                                  const zf::Path hp531 = zf::Path::one(h522);
                                  const zf::Path p532 = zf::Path::cat(p530, hp531);
                                  const zf::Path p533 = zf::Path::cat(K3, p532);
                                  const zf::S s542 = st.unwrap(L10, p532);
                                  const zf::S s543 = st.unwrap(L11, p532);
                                  const zf::S s545 = st.unwrap(s544, p532);
                                  const zf::S s547 = st.unwrap(s546, p532);
                                  const zf::S r525 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, p533)), zf::mat(st, zf::wrap(zf::base(s541), p532)), zf::mat(st, zf::cat(zf::uni(zf::base(s542), zf::base(s543)), zf::mat(st, zf::uni(zf::base(s545), zf::base(s547)))))}));
                                  acc524.add(r525);
                                }
                                s520 = acc524.done();
                              }
                              const zf::S r519 = s520;
                              acc518.add(r519);
                            }
                            s514 = acc518.done();
                          }
                          const zf::S r513 = s514;
                          acc512.add(r513);
                        }
                        s508 = acc512.done();
                      }
                      const zf::S r507 = s508;
                      acc506.add(r507);
                    }
                    s502 = acc506.done();
                  }
                  const zf::S s548 = zf::mat(st, zf::inter(zf::base(s502), zf::base(L5)));
                  const zf::S r501 = zf::mat(st, zf::wrap(zf::base(s548), p540));
                  acc500.add(r501);
                }
                s496 = acc500.done();
              }
              const zf::S r495 = s496;
              acc494.add(r495);
            }
            s490 = acc494.done();
          }
          const zf::S r489 = s490;
          acc488.add(r489);
        }
        s484 = acc488.done();
      }
      const zf::S r483 = s484;
      acc482.add(r483);
    }
    s478 = acc482.done();
  }
  zf::S s1;
  {
    zf::Acc acc384(st);
    for (zf::Arcs it381(st, s2); it381.next();) {
      rt.tick();
      const zf::Label h382 = it381.label;
      const zf::S t383 = it381.target;
      const zf::Path hp558 = zf::Path::one(h382);
      zf::S s386;
      {
        zf::Acc acc390(st);
        for (zf::Arcs it387(st, t383); it387.next();) {
          rt.tick();
          const zf::Label h388 = it387.label;
          const zf::S t389 = it387.target;
          const zf::Path hp559 = zf::Path::one(h388);
          const zf::Path p560 = zf::Path::cat(hp558, hp559);
          zf::S s392;
          {
            zf::Acc acc396(st);
            for (zf::Arcs it393(st, t389); it393.next();) {
              rt.tick();
              const zf::Label h394 = it393.label;
              const zf::S t395 = it393.target;
              const zf::Path hp561 = zf::Path::one(h394);
              const zf::Path p562 = zf::Path::cat(p560, hp561);
              zf::S s398;
              {
                zf::Acc acc402(st);
                for (zf::Arcs it399(st, t395); it399.next();) {
                  rt.tick();
                  const zf::Label h400 = it399.label;
                  const zf::S t401 = it399.target;
                  const zf::Path hp563 = zf::Path::one(h400);
                  const zf::Path p564 = zf::Path::cat(p562, hp563);
                  zf::S s404;
                  {
                    zf::Acc acc408(st);
                    for (zf::Arcs it405(st, t401); it405.next();) {
                      rt.tick();
                      const zf::Label h406 = it405.label;
                      const zf::S t407 = it405.target;
                      const zf::Path hp565 = zf::Path::one(h406);
                      zf::S s410;
                      {
                        zf::Acc acc414(st);
                        for (zf::Arcs it411(st, t407); it411.next();) {
                          rt.tick();
                          const zf::Label h412 = it411.label;
                          const zf::S t413 = it411.target;
                          const zf::Path hp566 = zf::Path::one(h412);
                          const zf::Path p567 = zf::Path::cat(hp565, hp566);
                          zf::S s416;
                          {
                            zf::Acc acc420(st);
                            for (zf::Arcs it417(st, t413); it417.next();) {
                              rt.tick();
                              const zf::Label h418 = it417.label;
                              const zf::S t419 = it417.target;
                              const zf::Path hp568 = zf::Path::one(h418);
                              const zf::Path p569 = zf::Path::cat(p567, hp568);
                              zf::S s422;
                              {
                                zf::Acc acc426(st);
                                for (zf::Arcs it423(st, t419); it423.next();) {
                                  rt.tick();
                                  const zf::Label h424 = it423.label;
                                  const zf::S t425 = it423.target;
                                  const zf::Path hp570 = zf::Path::one(h424);
                                  const zf::Path p571 = zf::Path::cat(p569, hp570);
                                  const zf::Path p572 = zf::Path::cat(p564, p571);
                                  zf::S s428;
                                  {
                                    zf::Acc acc432(st);
                                    for (zf::Arcs it429(st, t425); it429.next();) {
                                      rt.tick();
                                      const zf::Label h430 = it429.label;
                                      const zf::S t431 = it429.target;
                                      const zf::Path hp573 = zf::Path::one(h430);
                                      zf::S s434;
                                      {
                                        zf::Acc acc438(st);
                                        for (zf::Arcs it435(st, t431); it435.next();) {
                                          rt.tick();
                                          const zf::Label h436 = it435.label;
                                          const zf::S t437 = it435.target;
                                          const zf::Path hp574 = zf::Path::one(h436);
                                          const zf::Path p575 = zf::Path::cat(hp573, hp574);
                                          zf::S s440;
                                          {
                                            zf::Acc acc444(st);
                                            for (zf::Arcs it441(st, t437); it441.next();) {
                                              rt.tick();
                                              const zf::Label h442 = it441.label;
                                              const zf::S t443 = it441.target;
                                              const zf::Path hp576 = zf::Path::one(h442);
                                              const zf::Path p577 = zf::Path::cat(p575, hp576);
                                              zf::S s446;
                                              {
                                                zf::Acc acc450(st);
                                                for (zf::Arcs it447(st, t443); it447.next();) {
                                                rt.tick();
                                                const zf::Label h448 = it447.label;
                                                const zf::S t449 = it447.target;
                                                const zf::S s453 = st.unwrap(t449, K3);
                                                const zf::S s454 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s453)));
                                                const zf::Path hp578 = zf::Path::one(h448);
                                                const zf::Path p579 = zf::Path::cat(p577, hp578);
                                                const zf::Path p580 = zf::Path::cat(p572, p579);
                                                zf::S s452;
                                                {
                                                zf::Acc acc458(st);
                                                for (zf::Arcs it455(st, s454); it455.next();) {
                                                rt.tick();
                                                const zf::Label h456 = it455.label;
                                                const zf::S t457 = it455.target;
                                                const zf::Path hp549 = zf::Path::one(h456);
                                                zf::S s460;
                                                {
                                                zf::Acc acc464(st);
                                                for (zf::Arcs it461(st, t457); it461.next();) {
                                                rt.tick();
                                                const zf::Label h462 = it461.label;
                                                const zf::S t463 = it461.target;
                                                const zf::Path hp550 = zf::Path::one(h462);
                                                const zf::Path p551 = zf::Path::cat(hp549, hp550);
                                                zf::S s466;
                                                {
                                                zf::Acc acc470(st);
                                                for (zf::Arcs it467(st, t463); it467.next();) {
                                                rt.tick();
                                                const zf::Label h468 = it467.label;
                                                const zf::S t469 = it467.target;
                                                const zf::Path hp552 = zf::Path::one(h468);
                                                const zf::Path p553 = zf::Path::cat(p551, hp552);
                                                zf::S s472;
                                                {
                                                zf::Acc acc476(st);
                                                for (zf::Arcs it473(st, t469); it473.next();) {
                                                rt.tick();
                                                const zf::Label h474 = it473.label;
                                                const zf::S t475 = it473.target;
                                                const zf::Path hp554 = zf::Path::one(h474);
                                                const zf::Path p555 = zf::Path::cat(p553, hp554);
                                                const zf::S s556 = st.unwrap(s478, p555);
                                                const zf::S s557 = zf::mat(st, zf::uni(zf::base(s556), zf::base(t449)));
                                                const zf::Path p581 = zf::Path::cat(p555, p580);
                                                const zf::S r477 = zf::mat(st, zf::wrap(zf::base(s557), p581));
                                                acc476.add(r477);
                                                }
                                                s472 = acc476.done();
                                                }
                                                const zf::S r471 = s472;
                                                acc470.add(r471);
                                                }
                                                s466 = acc470.done();
                                                }
                                                const zf::S r465 = s466;
                                                acc464.add(r465);
                                                }
                                                s460 = acc464.done();
                                                }
                                                const zf::S r459 = s460;
                                                acc458.add(r459);
                                                }
                                                s452 = acc458.done();
                                                }
                                                const zf::S r451 = s452;
                                                acc450.add(r451);
                                                }
                                                s446 = acc450.done();
                                              }
                                              const zf::S r445 = s446;
                                              acc444.add(r445);
                                            }
                                            s440 = acc444.done();
                                          }
                                          const zf::S r439 = s440;
                                          acc438.add(r439);
                                        }
                                        s434 = acc438.done();
                                      }
                                      const zf::S r433 = s434;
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
    s1 = acc384.done();
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"94486ec05cb1f90f5345", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
