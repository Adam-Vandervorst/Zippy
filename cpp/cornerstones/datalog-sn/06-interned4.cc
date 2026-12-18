// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 15b7800280886db0d47b
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, b2); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp27 = zf::Path::one(h4);
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp28 = zf::Path::one(h10);
          const zf::Path p29 = zf::Path::cat(hp27, hp28);
          zf::S s14;
          {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp30 = zf::Path::one(h16);
              const zf::Path p31 = zf::Path::cat(p29, hp30);
              zf::S s20;
              {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::S s26 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::base(t23)))))));
                  const zf::Path hp32 = zf::Path::one(h22);
                  const zf::Path p33 = zf::Path::cat(p31, hp32);
                  const zf::S r25 = zf::mat(st, zf::wrap(zf::base(s26), p33));
                  acc24.add(r25);
                }
                s20 = acc24.done();
              }
              const zf::S r19 = s20;
              acc18.add(r19);
            }
            s14 = acc18.done();
          }
          const zf::S r13 = s14;
          acc12.add(r13);
        }
        s8 = acc12.done();
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s2 = acc6.done();
  }
  const zf::S s34 = zf::mat(st, zf::sub(zf::base(s2), zf::base(b1)));
  const zf::S s35 = (zf::mat(st, zf::uni(zf::base(b1), zf::base(s34))) == b1 && s34 == b2) ? zf::kEmpty : r0(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s34))), s34);
  return zf::mat(st, zf::uni(zf::base(b1), zf::base(s35)));
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, M[0], M[0], M[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"15b7800280886db0d47b", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
