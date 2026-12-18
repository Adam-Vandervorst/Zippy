// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 3d1048fe862ce776b125
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 01-symbols.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{5};
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s21 = st.take(b2, 0, 1u);
  zf::S s20;
  {
    zf::Acc acc25(st);
    for (zf::Arcs it22(st, s21); it22.next();) {
      rt.tick();
      const zf::Label h23 = it22.label;
      const zf::S t24 = it22.target;
      const zf::Path hp28 = zf::Path::one(h23);
      const zf::S s29 = zf::mat(st, zf::single(st, hp28));
      zf::S s27;
      {
        zf::S cur30 = s29;
        zf::S delta31 = s29;
        for (;;) {
          rt.tick();
          const zf::S step32 = zf::mat(st, zf::inter(zf::uni(zf::base(delta31), zf::tails_union(st, zf::res(st, zf::base(b0), zf::inter(zf::base(delta31), zf::base(b2))))), zf::base(b2)));
          delta31 = st.sub(step32, cur30);
          if (delta31 == zf::kEmpty) break;
          cur30 = st.uni(cur30, delta31);
        }
        s27 = cur30;
      }
      zf::S s33;
      {
        zf::S cur34 = s29;
        zf::S delta35 = s29;
        for (;;) {
          rt.tick();
          const zf::S step36 = zf::mat(st, zf::inter(zf::uni(zf::base(delta35), zf::tails_union(st, zf::res(st, zf::base(b1), zf::inter(zf::base(delta35), zf::base(b2))))), zf::base(b2)));
          delta35 = st.sub(step36, cur34);
          if (delta35 == zf::kEmpty) break;
          cur34 = st.uni(cur34, delta35);
        }
        s33 = cur34;
      }
      const zf::S s37 = zf::mat(st, zf::sub(zf::inter(zf::base(s27), zf::base(s33)), zf::base(s29)));
      const zf::S s38 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::base(s27), zf::base(s33))));
      const zf::S s39 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::base(s33), zf::base(s27))));
      const zf::S s40 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b2), zf::base(s27)), zf::base(s33))));
      const zf::S r26 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s37), hp28)), s38, s39, s40}));
      acc25.add(r26);
    }
    s20 = acc25.done();
  }
  return s20;
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K0);
  zf::S s2;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s1); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp15 = zf::Path::one(h4);
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp14 = zf::Path::one(h10);
          const zf::Path p16 = zf::Path::cat(hp14, hp15);
          const zf::S r13 = zf::mat(st, zf::single(st, p16));
          acc12.add(r13);
        }
        s8 = acc12.done();
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s2 = acc6.done();
  }
  const zf::S s17 = st.heads(s1);
  const zf::S s18 = st.heads(s2);
  const zf::S s19 = r0(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s17), zf::base(s18))));
  return s19;
}
}

static const zf::Program programs[] = {
  {"3d1048fe862ce776b125", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
