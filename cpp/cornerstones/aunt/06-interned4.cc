// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 835f7936d0260a9059d4
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.00.0b"
//   K[1] = "00.00.00.08"
//   K[2] = "00.00.00.09"
//   K[3] = "00.00.00.01"
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s25 = st.unwrap(M[1], K[0]);
  const zf::S s26 = st.unwrap(M[1], K[1]);
  const zf::S s36 = st.unwrap(M[1], K[2]);
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      const zf::Path hp27 = zf::Path::one(h3);
      zf::S s7;
      zf::Key k39(406371180);
      k39.add(-2098732757);
      k39.add(t4);
      k39.add(hp27);
      k39.add(M[1]);
      k39.add(s26);
      k39.add(s25);
      k39.add(s36);
      if (!rt.look(k39, s7)) {
        zf::Acc acc11(st);
        for (zf::Arcs it8(st, t4); it8.next();) {
          rt.tick();
          const zf::Label h9 = it8.label;
          const zf::S t10 = it8.target;
          const zf::Path hp28 = zf::Path::one(h9);
          const zf::Path p29 = zf::Path::cat(hp27, hp28);
          zf::S s13;
          zf::Key k38(1801245289);
          k38.add(-717907805);
          k38.add(t10);
          k38.add(p29);
          k38.add(M[1]);
          k38.add(s26);
          k38.add(s25);
          k38.add(s36);
          if (!rt.look(k38, s13)) {
            zf::Acc acc17(st);
            for (zf::Arcs it14(st, t10); it14.next();) {
              rt.tick();
              const zf::Label h15 = it14.label;
              const zf::S t16 = it14.target;
              const zf::Path hp30 = zf::Path::one(h15);
              const zf::Path p31 = zf::Path::cat(p29, hp30);
              zf::S s19;
              zf::Key k37(268458206);
              k37.add(1662751371);
              k37.add(t16);
              k37.add(p31);
              k37.add(M[1]);
              k37.add(s26);
              k37.add(s25);
              k37.add(s36);
              if (!rt.look(k37, s19)) {
                zf::Acc acc23(st);
                for (zf::Arcs it20(st, t16); it20.next();) {
                  rt.tick();
                  const zf::Label h21 = it20.label;
                  const zf::S t22 = it20.target;
                  const zf::Path hp32 = zf::Path::one(h21);
                  const zf::Path p33 = zf::Path::cat(p31, hp32);
                  const zf::Path p34 = zf::Path::cat(K[1], p33);
                  const zf::S s35 = st.unwrap(M[1], p34);
                  const zf::S r24 = zf::mat(st, zf::wrap(zf::inter(zf::sub(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(s25), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(s26), zf::base(s35))))))))))), zf::base(s35)), zf::base(s36)), p33));
                  acc23.add(r24);
                }
                s19 = acc23.done();
                rt.keep(k37, s19);
              }
              const zf::S r18 = s19;
              acc17.add(r18);
            }
            s13 = acc17.done();
            rt.keep(k38, s13);
          }
          const zf::S r12 = s13;
          acc11.add(r12);
        }
        s7 = acc11.done();
        rt.keep(k39, s7);
      }
      const zf::S r6 = s7;
      acc5.add(r6);
    }
    s1 = acc5.done();
  }
  return zf::mat(st, zf::wrap(zf::base(s1), K[3]));
}
}

static const zf::Program programs[] = {
  {"835f7936d0260a9059d4", &p0::run, 4, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
