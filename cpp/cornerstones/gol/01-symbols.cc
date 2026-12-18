// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key cb7d21d06a392775b68e
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 01-symbols.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{8};
static const zf::Label L0d[] = {1, 2, 3, 1, 4, 3, 5, 4, 6, 5, 7, 6};
static const uint32_t L0e[] = {2, 4, 6, 8, 10, 12};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7};
static const uint32_t L1e[] = {2, 4, 6, 8, 10, 12, 14};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 3, 2, 1, 3, 4, 4, 5, 5, 6, 6, 7};
static const uint32_t L2e[] = {2, 4, 6, 8, 10, 12};
static zf::S L2 = zf::kEmpty;
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 6);
  L1 = rt.st.lit(L1d, L1e, 7);
  L2 = rt.st.lit(L2d, L2e, 6);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = st.unwrap(M[0], K0);
  zf::S s1;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s2); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp14 = zf::Path::one(h4);
      const zf::S s15 = st.unwrap(L0, hp14);
      const zf::S s16 = st.unwrap(L1, hp14);
      const zf::S s17 = st.unwrap(L2, hp14);
      const zf::S s18 = zf::mat(st, zf::union_of({s15, s16, s17}));
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp19 = zf::Path::one(h10);
          const zf::S s20 = st.unwrap(L0, hp19);
          const zf::S s21 = st.unwrap(L1, hp19);
          const zf::S s22 = st.unwrap(L2, hp19);
          const zf::S s23 = zf::mat(st, zf::single(st, hp19));
          const zf::S s24 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(s18), zf::mat(st, zf::union_of({s20, s21, s22}))), zf::wrap(zf::base(s23), hp14)), zf::base(s2)));
          const zf::S s25 = st.take(s24, 1, 2u);
          const zf::Path p26 = zf::Path::cat(hp14, hp19);
          const zf::S s27 = zf::mat(st, zf::single(st, p26));
          const zf::S s28 = zf::has_groups(st, s25) ? s27 : zf::kEmpty;
          const zf::S s29 = st.take(s24, 2, 3u);
          const zf::S s30 = zf::has_groups(st, s29) ? s27 : zf::kEmpty;
          const zf::S r13 = zf::mat(st, zf::sub(zf::base(s28), zf::base(s30)));
          acc12.add(r13);
        }
        s8 = acc12.done();
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s1 = acc6.done();
  }
  zf::S s32;
  {
    zf::Acc acc36(st);
    for (zf::Arcs it33(st, s2); it33.next();) {
      rt.tick();
      const zf::Label h34 = it33.label;
      const zf::S t35 = it33.target;
      const zf::Path hp44 = zf::Path::one(h34);
      const zf::S s45 = st.unwrap(L0, hp44);
      const zf::S s46 = st.unwrap(L1, hp44);
      const zf::S s47 = st.unwrap(L2, hp44);
      const zf::S s48 = zf::mat(st, zf::union_of({s45, s46, s47}));
      zf::S s38;
      {
        zf::Acc acc42(st);
        for (zf::Arcs it39(st, t35); it39.next();) {
          rt.tick();
          const zf::Label h40 = it39.label;
          const zf::S t41 = it39.target;
          const zf::Path hp49 = zf::Path::one(h40);
          const zf::S s50 = st.unwrap(L0, hp49);
          const zf::S s51 = st.unwrap(L1, hp49);
          const zf::S s52 = st.unwrap(L2, hp49);
          const zf::S s53 = zf::mat(st, zf::single(st, hp49));
          const zf::S r43 = zf::mat(st, zf::sub(zf::cat(zf::base(s48), zf::mat(st, zf::union_of({s50, s51, s52}))), zf::wrap(zf::base(s53), hp44)));
          acc42.add(r43);
        }
        s38 = acc42.done();
      }
      const zf::S r37 = s38;
      acc36.add(r37);
    }
    s32 = acc36.done();
  }
  zf::S s31;
  {
    zf::Acc acc57(st);
    for (zf::Arcs it54(st, s32); it54.next();) {
      rt.tick();
      const zf::Label h55 = it54.label;
      const zf::S t56 = it54.target;
      const zf::Path hp65 = zf::Path::one(h55);
      const zf::S s66 = st.unwrap(L0, hp65);
      const zf::S s67 = st.unwrap(L1, hp65);
      const zf::S s68 = st.unwrap(L2, hp65);
      const zf::S s69 = zf::mat(st, zf::union_of({s66, s67, s68}));
      zf::S s59;
      {
        zf::Acc acc63(st);
        for (zf::Arcs it60(st, t56); it60.next();) {
          rt.tick();
          const zf::Label h61 = it60.label;
          const zf::S t62 = it60.target;
          const zf::Path hp70 = zf::Path::one(h61);
          const zf::S s71 = st.unwrap(L0, hp70);
          const zf::S s72 = st.unwrap(L1, hp70);
          const zf::S s73 = st.unwrap(L2, hp70);
          const zf::S s74 = zf::mat(st, zf::single(st, hp70));
          const zf::S s75 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(s69), zf::mat(st, zf::union_of({s71, s72, s73}))), zf::wrap(zf::base(s74), hp65)), zf::base(s2)));
          const zf::S s76 = st.take(s75, 2, 3u);
          const zf::Path p77 = zf::Path::cat(hp65, hp70);
          const zf::S s78 = zf::mat(st, zf::single(st, p77));
          const zf::S s79 = zf::has_groups(st, s76) ? s78 : zf::kEmpty;
          const zf::S s80 = st.take(s75, 3, 4u);
          const zf::S s81 = zf::has_groups(st, s80) ? s78 : zf::kEmpty;
          const zf::S r64 = zf::mat(st, zf::sub(zf::base(s79), zf::base(s81)));
          acc63.add(r64);
        }
        s59 = acc63.done();
      }
      const zf::S r58 = s59;
      acc57.add(r58);
    }
    s31 = acc57.done();
  }
  const zf::S s82 = zf::mat(st, zf::uni(zf::base(s1), zf::base(s31)));
  return zf::mat(st, zf::wrap(zf::base(s82), K0));
}
}

static const zf::Program programs[] = {
  {"cb7d21d06a392775b68e", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
