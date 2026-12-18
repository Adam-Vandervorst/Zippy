// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 1ec85c7e502dd55a2440
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 12};
static const zf::Path K1{1, 1, 1, 9};
static const zf::Path K2{1, 1, 1, 10};
static const zf::Path K3{1, 1, 1, 2};
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s25 = st.unwrap(M[1], K0);
  const zf::S s26 = st.unwrap(M[1], K1);
  const zf::S s36 = st.unwrap(M[1], K2);
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      const zf::Path hp27 = zf::Path::one(h3);
      zf::S s7;
      {
        zf::Acc acc11(st);
        for (zf::Arcs it8(st, t4); it8.next();) {
          rt.tick();
          const zf::Label h9 = it8.label;
          const zf::S t10 = it8.target;
          const zf::Path hp28 = zf::Path::one(h9);
          const zf::Path p29 = zf::Path::cat(hp27, hp28);
          zf::S s13;
          {
            zf::Acc acc17(st);
            for (zf::Arcs it14(st, t10); it14.next();) {
              rt.tick();
              const zf::Label h15 = it14.label;
              const zf::S t16 = it14.target;
              const zf::Path hp30 = zf::Path::one(h15);
              const zf::Path p31 = zf::Path::cat(p29, hp30);
              zf::S s19;
              {
                zf::Acc acc23(st);
                for (zf::Arcs it20(st, t16); it20.next();) {
                  rt.tick();
                  const zf::Label h21 = it20.label;
                  const zf::S t22 = it20.target;
                  const zf::Path hp32 = zf::Path::one(h21);
                  const zf::Path p33 = zf::Path::cat(p31, hp32);
                  const zf::Path p34 = zf::Path::cat(K1, p33);
                  const zf::S s35 = st.unwrap(M[1], p34);
                  const zf::S s37 = zf::mat(st, zf::inter(zf::sub(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(s25), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(s26), zf::base(s35))))))))))), zf::base(s35)), zf::base(s36)));
                  const zf::S r24 = zf::mat(st, zf::wrap(zf::base(s37), p33));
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
  return zf::mat(st, zf::wrap(zf::base(s1), K3));
}
}

static const zf::Program programs[] = {
  {"1ec85c7e502dd55a2440", &p0::init, &p0::run, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
