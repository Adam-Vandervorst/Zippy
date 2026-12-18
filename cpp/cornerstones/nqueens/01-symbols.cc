// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 7970aeb08bc2f83c3438
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 01-symbols.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{2};
static const zf::Path K1{3};
static const zf::Path K2{4};
static const zf::Path K3{5};
static const zf::Label L0d[] = {2, 3, 4, 5};
static const uint32_t L0e[] = {1, 2, 3, 4};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {2, 3, 3, 4, 4, 5, 5, 6};
static const uint32_t L1e[] = {2, 4, 6, 8};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {2, 1};
static const uint32_t L2e[] = {2};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {2, 2, 3, 2, 3, 4, 2, 4, 5, 2, 5, 6, 3, 2, 4, 3, 3, 5, 3, 4, 6, 3, 5, 7, 4, 2, 5, 4, 3, 6, 4, 4, 7, 4, 5, 8, 5, 2, 6, 5, 3, 7, 5, 4, 8, 5, 5, 9};
static const uint32_t L3e[] = {3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45, 48};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {2, 2, 1, 3, 2, 2, 3, 3, 1, 4, 2, 3, 4, 3, 2, 4, 4, 1, 5, 2, 4, 5, 3, 3, 5, 4, 2, 5, 5, 1};
static const uint32_t L4e[] = {3, 6, 9, 12, 15, 18, 21, 24, 27, 30};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {2, 2, 2, 3, 2, 4, 2, 5, 3, 2, 3, 3, 3, 4, 3, 5, 4, 2, 4, 3, 4, 4, 4, 5, 5, 2, 5, 3, 5, 4, 5, 5};
static const uint32_t L5e[] = {2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 32};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {2, 4, 3, 5, 4, 6, 5, 7};
static const uint32_t L6e[] = {2, 4, 6, 8};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {2, 2, 3, 1};
static const uint32_t L7e[] = {2, 4};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {2, 5, 3, 6, 4, 7, 5, 8};
static const uint32_t L8e[] = {2, 4, 6, 8};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {2, 3, 3, 2, 4, 1};
static const uint32_t L9e[] = {2, 4, 6};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {2, 6, 3, 7, 4, 8, 5, 9};
static const uint32_t L10e[] = {2, 4, 6, 8};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {2, 4, 3, 3, 4, 2, 5, 1};
static const uint32_t L11e[] = {2, 4, 6, 8};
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
      const zf::Path hp18 = zf::Path::one(h6);
      const zf::S s19 = zf::mat(st, zf::single(st, hp18));
      const zf::S s22 = st.unwrap(L3, hp18);
      const zf::S s24 = st.unwrap(L4, hp18);
      zf::S s10;
      {
        zf::Acc acc14(st);
        for (zf::Arcs it11(st, L0); it11.next();) {
          rt.tick();
          const zf::Label h12 = it11.label;
          const zf::S t13 = it11.target;
          const zf::Path hp16 = zf::Path::one(h12);
          const zf::Path p17 = zf::Path::cat(K0, hp16);
          const zf::S s20 = st.unwrap(L1, hp16);
          const zf::S s21 = st.unwrap(L2, hp16);
          const zf::S s23 = st.unwrap(s22, hp16);
          const zf::S s25 = st.unwrap(s24, hp16);
          const zf::S r15 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, p17)), zf::mat(st, zf::wrap(zf::base(s19), hp16)), zf::mat(st, zf::cat(zf::uni(zf::base(s20), zf::base(s21)), zf::mat(st, zf::uni(zf::base(s23), zf::base(s25)))))}));
          acc14.add(r15);
        }
        s10 = acc14.done();
      }
      const zf::S r9 = zf::mat(st, zf::inter(zf::base(s10), zf::base(L5)));
      acc8.arc(h6, r9);
    }
    s4 = acc8.done();
  }
  zf::S s39;
  {
    zf::Acc acc43(st);
    for (zf::Arcs it40(st, L0); it40.next();) {
      rt.tick();
      const zf::Label h41 = it40.label;
      const zf::S t42 = it40.target;
      const zf::Path hp53 = zf::Path::one(h41);
      const zf::S s54 = zf::mat(st, zf::single(st, hp53));
      const zf::S s57 = st.unwrap(L3, hp53);
      const zf::S s59 = st.unwrap(L4, hp53);
      zf::S s45;
      {
        zf::Acc acc49(st);
        for (zf::Arcs it46(st, L0); it46.next();) {
          rt.tick();
          const zf::Label h47 = it46.label;
          const zf::S t48 = it46.target;
          const zf::Path hp51 = zf::Path::one(h47);
          const zf::Path p52 = zf::Path::cat(K1, hp51);
          const zf::S s55 = st.unwrap(L6, hp51);
          const zf::S s56 = st.unwrap(L7, hp51);
          const zf::S s58 = st.unwrap(s57, hp51);
          const zf::S s60 = st.unwrap(s59, hp51);
          const zf::S r50 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, p52)), zf::mat(st, zf::wrap(zf::base(s54), hp51)), zf::mat(st, zf::cat(zf::uni(zf::base(s55), zf::base(s56)), zf::mat(st, zf::uni(zf::base(s58), zf::base(s60)))))}));
          acc49.add(r50);
        }
        s45 = acc49.done();
      }
      const zf::S r44 = zf::mat(st, zf::inter(zf::base(s45), zf::base(L5)));
      acc43.arc(h41, r44);
    }
    s39 = acc43.done();
  }
  zf::S s3;
  {
    zf::Acc acc29(st);
    for (zf::Arcs it26(st, s4); it26.next();) {
      rt.tick();
      const zf::Label h27 = it26.label;
      const zf::S t28 = it26.target;
      const zf::S s32 = st.unwrap(t28, K1);
      const zf::S s33 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s32)));
      const zf::Path hp64 = zf::Path::one(h27);
      zf::S s31;
      {
        zf::Acc acc37(st);
        for (zf::Arcs it34(st, s33); it34.next();) {
          rt.tick();
          const zf::Label h35 = it34.label;
          const zf::S t36 = it34.target;
          const zf::Path hp61 = zf::Path::one(h35);
          const zf::S s62 = st.unwrap(s39, hp61);
          const zf::S s63 = zf::mat(st, zf::uni(zf::base(s62), zf::base(t28)));
          const zf::Path p65 = zf::Path::cat(hp61, hp64);
          const zf::S r38 = zf::mat(st, zf::wrap(zf::base(s63), p65));
          acc37.add(r38);
        }
        s31 = acc37.done();
      }
      const zf::S r30 = s31;
      acc29.add(r30);
    }
    s3 = acc29.done();
  }
  zf::S s85;
  {
    zf::Acc acc89(st);
    for (zf::Arcs it86(st, L0); it86.next();) {
      rt.tick();
      const zf::Label h87 = it86.label;
      const zf::S t88 = it86.target;
      const zf::Path hp99 = zf::Path::one(h87);
      const zf::S s100 = zf::mat(st, zf::single(st, hp99));
      const zf::S s103 = st.unwrap(L3, hp99);
      const zf::S s105 = st.unwrap(L4, hp99);
      zf::S s91;
      {
        zf::Acc acc95(st);
        for (zf::Arcs it92(st, L0); it92.next();) {
          rt.tick();
          const zf::Label h93 = it92.label;
          const zf::S t94 = it92.target;
          const zf::Path hp97 = zf::Path::one(h93);
          const zf::Path p98 = zf::Path::cat(K2, hp97);
          const zf::S s101 = st.unwrap(L8, hp97);
          const zf::S s102 = st.unwrap(L9, hp97);
          const zf::S s104 = st.unwrap(s103, hp97);
          const zf::S s106 = st.unwrap(s105, hp97);
          const zf::S r96 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, p98)), zf::mat(st, zf::wrap(zf::base(s100), hp97)), zf::mat(st, zf::cat(zf::uni(zf::base(s101), zf::base(s102)), zf::mat(st, zf::uni(zf::base(s104), zf::base(s106)))))}));
          acc95.add(r96);
        }
        s91 = acc95.done();
      }
      const zf::S r90 = zf::mat(st, zf::inter(zf::base(s91), zf::base(L5)));
      acc89.arc(h87, r90);
    }
    s85 = acc89.done();
  }
  zf::S s2;
  {
    zf::Acc acc69(st);
    for (zf::Arcs it66(st, s3); it66.next();) {
      rt.tick();
      const zf::Label h67 = it66.label;
      const zf::S t68 = it66.target;
      const zf::Path hp110 = zf::Path::one(h67);
      zf::S s71;
      {
        zf::Acc acc75(st);
        for (zf::Arcs it72(st, t68); it72.next();) {
          rt.tick();
          const zf::Label h73 = it72.label;
          const zf::S t74 = it72.target;
          const zf::S s78 = st.unwrap(t74, K2);
          const zf::S s79 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s78)));
          const zf::Path hp111 = zf::Path::one(h73);
          const zf::Path p112 = zf::Path::cat(hp110, hp111);
          zf::S s77;
          {
            zf::Acc acc83(st);
            for (zf::Arcs it80(st, s79); it80.next();) {
              rt.tick();
              const zf::Label h81 = it80.label;
              const zf::S t82 = it80.target;
              const zf::Path hp107 = zf::Path::one(h81);
              const zf::S s108 = st.unwrap(s85, hp107);
              const zf::S s109 = zf::mat(st, zf::uni(zf::base(s108), zf::base(t74)));
              const zf::Path p113 = zf::Path::cat(hp107, p112);
              const zf::S r84 = zf::mat(st, zf::wrap(zf::base(s109), p113));
              acc83.add(r84);
            }
            s77 = acc83.done();
          }
          const zf::S r76 = s77;
          acc75.add(r76);
        }
        s71 = acc75.done();
      }
      const zf::S r70 = s71;
      acc69.add(r70);
    }
    s2 = acc69.done();
  }
  zf::S s139;
  {
    zf::Acc acc143(st);
    for (zf::Arcs it140(st, L0); it140.next();) {
      rt.tick();
      const zf::Label h141 = it140.label;
      const zf::S t142 = it140.target;
      const zf::Path hp153 = zf::Path::one(h141);
      const zf::S s154 = zf::mat(st, zf::single(st, hp153));
      const zf::S s157 = st.unwrap(L3, hp153);
      const zf::S s159 = st.unwrap(L4, hp153);
      zf::S s145;
      {
        zf::Acc acc149(st);
        for (zf::Arcs it146(st, L0); it146.next();) {
          rt.tick();
          const zf::Label h147 = it146.label;
          const zf::S t148 = it146.target;
          const zf::Path hp151 = zf::Path::one(h147);
          const zf::Path p152 = zf::Path::cat(K3, hp151);
          const zf::S s155 = st.unwrap(L10, hp151);
          const zf::S s156 = st.unwrap(L11, hp151);
          const zf::S s158 = st.unwrap(s157, hp151);
          const zf::S s160 = st.unwrap(s159, hp151);
          const zf::S r150 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, p152)), zf::mat(st, zf::wrap(zf::base(s154), hp151)), zf::mat(st, zf::cat(zf::uni(zf::base(s155), zf::base(s156)), zf::mat(st, zf::uni(zf::base(s158), zf::base(s160)))))}));
          acc149.add(r150);
        }
        s145 = acc149.done();
      }
      const zf::S r144 = zf::mat(st, zf::inter(zf::base(s145), zf::base(L5)));
      acc143.arc(h141, r144);
    }
    s139 = acc143.done();
  }
  zf::S s1;
  {
    zf::Acc acc117(st);
    for (zf::Arcs it114(st, s2); it114.next();) {
      rt.tick();
      const zf::Label h115 = it114.label;
      const zf::S t116 = it114.target;
      const zf::Path hp164 = zf::Path::one(h115);
      zf::S s119;
      {
        zf::Acc acc123(st);
        for (zf::Arcs it120(st, t116); it120.next();) {
          rt.tick();
          const zf::Label h121 = it120.label;
          const zf::S t122 = it120.target;
          const zf::Path hp165 = zf::Path::one(h121);
          const zf::Path p166 = zf::Path::cat(hp164, hp165);
          zf::S s125;
          {
            zf::Acc acc129(st);
            for (zf::Arcs it126(st, t122); it126.next();) {
              rt.tick();
              const zf::Label h127 = it126.label;
              const zf::S t128 = it126.target;
              const zf::S s132 = st.unwrap(t128, K3);
              const zf::S s133 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s132)));
              const zf::Path hp167 = zf::Path::one(h127);
              const zf::Path p168 = zf::Path::cat(p166, hp167);
              zf::S s131;
              {
                zf::Acc acc137(st);
                for (zf::Arcs it134(st, s133); it134.next();) {
                  rt.tick();
                  const zf::Label h135 = it134.label;
                  const zf::S t136 = it134.target;
                  const zf::Path hp161 = zf::Path::one(h135);
                  const zf::S s162 = st.unwrap(s139, hp161);
                  const zf::S s163 = zf::mat(st, zf::uni(zf::base(s162), zf::base(t128)));
                  const zf::Path p169 = zf::Path::cat(hp161, p168);
                  const zf::S r138 = zf::mat(st, zf::wrap(zf::base(s163), p169));
                  acc137.add(r138);
                }
                s131 = acc137.done();
              }
              const zf::S r130 = s131;
              acc129.add(r130);
            }
            s125 = acc129.done();
          }
          const zf::S r124 = s125;
          acc123.add(r124);
        }
        s119 = acc123.done();
      }
      const zf::S r118 = s119;
      acc117.add(r118);
    }
    s1 = acc117.done();
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"7970aeb08bc2f83c3438", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
