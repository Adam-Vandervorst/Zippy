// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key 94f3b7e4d204c8583d57
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "07"
//   L[0] = a literal, 6 paths
//   L[1] = a literal, 7 paths
//   L[2] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k86(-1);
  k86.add(a0);
  k86.add(a1);
  zf::S res87;
  if (rt.look(k86, res87)) return res87;
  const zf::S s88 = st.unwrap(L[0], a0);
  const zf::S s89 = st.unwrap(L[0], a1);
  const zf::S s90 = st.unwrap(L[1], a1);
  const zf::S s91 = st.unwrap(L[2], a1);
  const zf::S s92 = st.unwrap(L[1], a0);
  const zf::S s93 = st.unwrap(L[2], a0);
  res87 = zf::mat(st, zf::sub(zf::union_of({zf::mat(st, zf::cat(zf::base(s88), s89)), zf::mat(st, zf::cat(zf::base(s88), s90)), zf::mat(st, zf::cat(zf::base(s88), s91)), zf::mat(st, zf::cat(zf::base(s92), s89)), zf::mat(st, zf::cat(zf::base(s92), s90)), zf::mat(st, zf::cat(zf::base(s92), s91)), zf::mat(st, zf::cat(zf::base(s93), s89)), zf::mat(st, zf::cat(zf::base(s93), s90)), zf::mat(st, zf::cat(zf::base(s93), s91))}), zf::wrap(zf::single(st, a1), a0)));
  rt.keep(k86, res87);
  return res87;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = st.unwrap(M[0], K[0]);
  zf::S s1;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s2); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp15 = zf::Path::one(h4);
      zf::S s8;
      zf::Key k35(-982342504);
      k35.add(-2073430856);
      k35.add(t5);
      k35.add(hp15);
      k35.add(s2);
      if (!rt.look(k35, s8)) {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp16 = zf::Path::one(h10);
          const zf::S s17 = r0(rt, hp15, hp16);
          const zf::S s18 = zf::mat(st, zf::inter(zf::base(s17), zf::base(s2)));
          const zf::S s19 = st.range(s18, 2, 3);
          const zf::Path p25 = zf::Path::cat(hp15, hp16);
          zf::S s14;
          zf::Key k26(1177191106);
          k26.add(-1378938600);
          k26.add(s19);
          k26.add(p25);
          if (!rt.look(k26, s14)) {
            zf::Acc acc23(st);
            for (zf::Arcs it20(st, s19); it20.next();) {
              rt.tick();
              const zf::Label h21 = it20.label;
              const zf::S t22 = it20.target;
              const zf::S r24 = zf::mat(st, zf::single(st, p25));
              acc23.add(r24);
            }
            s14 = acc23.done();
            rt.keep(k26, s14);
          }
          const zf::S s28 = st.range(s18, 3, 4);
          zf::S s27;
          zf::Key k34(388006932);
          k34.add(14033085);
          k34.add(s28);
          k34.add(p25);
          if (!rt.look(k34, s27)) {
            zf::Acc acc32(st);
            for (zf::Arcs it29(st, s28); it29.next();) {
              rt.tick();
              const zf::Label h30 = it29.label;
              const zf::S t31 = it29.target;
              const zf::S r33 = zf::mat(st, zf::single(st, p25));
              acc32.add(r33);
            }
            s27 = acc32.done();
            rt.keep(k34, s27);
          }
          const zf::S r13 = zf::mat(st, zf::sub(zf::base(s14), zf::base(s27)));
          acc12.add(r13);
        }
        s8 = acc12.done();
        rt.keep(k35, s8);
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s1 = acc6.done();
  }
  zf::S s37;
  {
    zf::Acc acc41(st);
    for (zf::Arcs it38(st, s2); it38.next();) {
      rt.tick();
      const zf::Label h39 = it38.label;
      const zf::S t40 = it38.target;
      const zf::Path hp49 = zf::Path::one(h39);
      zf::S s43;
      zf::Key k52(-1094590747);
      k52.add(232466615);
      k52.add(t40);
      k52.add(hp49);
      if (!rt.look(k52, s43)) {
        zf::Acc acc47(st);
        for (zf::Arcs it44(st, t40); it44.next();) {
          rt.tick();
          const zf::Label h45 = it44.label;
          const zf::S t46 = it44.target;
          const zf::Path hp50 = zf::Path::one(h45);
          const zf::S s51 = r0(rt, hp49, hp50);
          const zf::S r48 = s51;
          acc47.add(r48);
        }
        s43 = acc47.done();
        rt.keep(k52, s43);
      }
      const zf::S r42 = s43;
      acc41.add(r42);
    }
    s37 = acc41.done();
  }
  zf::S s36;
  {
    zf::Acc acc56(st);
    for (zf::Arcs it53(st, s37); it53.next();) {
      rt.tick();
      const zf::Label h54 = it53.label;
      const zf::S t55 = it53.target;
      const zf::Path hp65 = zf::Path::one(h54);
      zf::S s58;
      zf::Key k85(476054627);
      k85.add(-245485648);
      k85.add(t55);
      k85.add(hp65);
      k85.add(s2);
      if (!rt.look(k85, s58)) {
        zf::Acc acc62(st);
        for (zf::Arcs it59(st, t55); it59.next();) {
          rt.tick();
          const zf::Label h60 = it59.label;
          const zf::S t61 = it59.target;
          const zf::Path hp66 = zf::Path::one(h60);
          const zf::S s67 = r0(rt, hp65, hp66);
          const zf::S s68 = zf::mat(st, zf::inter(zf::base(s67), zf::base(s2)));
          const zf::S s69 = st.range(s68, 3, 4);
          const zf::Path p75 = zf::Path::cat(hp65, hp66);
          zf::S s64;
          zf::Key k76(1177191106);
          k76.add(-1378938600);
          k76.add(s69);
          k76.add(p75);
          if (!rt.look(k76, s64)) {
            zf::Acc acc73(st);
            for (zf::Arcs it70(st, s69); it70.next();) {
              rt.tick();
              const zf::Label h71 = it70.label;
              const zf::S t72 = it70.target;
              const zf::S r74 = zf::mat(st, zf::single(st, p75));
              acc73.add(r74);
            }
            s64 = acc73.done();
            rt.keep(k76, s64);
          }
          const zf::S s78 = st.range(s68, 4, 5);
          zf::S s77;
          zf::Key k84(388006932);
          k84.add(14033085);
          k84.add(s78);
          k84.add(p75);
          if (!rt.look(k84, s77)) {
            zf::Acc acc82(st);
            for (zf::Arcs it79(st, s78); it79.next();) {
              rt.tick();
              const zf::Label h80 = it79.label;
              const zf::S t81 = it79.target;
              const zf::S r83 = zf::mat(st, zf::single(st, p75));
              acc82.add(r83);
            }
            s77 = acc82.done();
            rt.keep(k84, s77);
          }
          const zf::S r63 = zf::mat(st, zf::sub(zf::base(s64), zf::base(s77)));
          acc62.add(r63);
        }
        s58 = acc62.done();
        rt.keep(k85, s58);
      }
      const zf::S r57 = s58;
      acc56.add(r57);
    }
    s36 = acc56.done();
  }
  return zf::mat(st, zf::wrap(zf::uni(zf::base(s1), zf::base(s36)), K[0]));
}
}

static const zf::Program programs[] = {
  {"94f3b7e4d204c8583d57", &p0::run, 1, 3, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
