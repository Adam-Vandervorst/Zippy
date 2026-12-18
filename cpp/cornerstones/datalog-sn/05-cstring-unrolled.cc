// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 25adb8283c186059a39a
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1};
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2 = r1(rt, K0, b2, b0);
  const zf::S s3 = zf::mat(st, zf::sub(zf::base(s2), zf::base(b1)));
  const zf::S s4 = (zf::mat(st, zf::uni(zf::base(b1), zf::base(s3))) == b1 && s3 == b2) ? zf::kEmpty : r0(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s3))), s3);
  return zf::mat(st, zf::uni(zf::base(b1), zf::base(s4)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s5;
  {
    zf::Acc acc9(st);
    for (zf::Arcs it6(st, b0); it6.next();) {
      if (!(it6.label == 1)) continue;
      rt.tick();
      const zf::Label h7 = it6.label;
      const zf::S t8 = it6.target;
      const zf::S s12 = zf::mat(st, zf::res(st, zf::base(b1), zf::base(t8)));
      zf::S s11;
      {
        zf::Acc acc16(st);
        for (zf::Arcs it13(st, s12); it13.next();) {
          if (!(it13.label == 1)) continue;
          rt.tick();
          const zf::Label h14 = it13.label;
          const zf::S t15 = it13.target;
          const zf::S r17 = t15;
          acc16.add(r17);
        }
        s11 = acc16.done();
      }
      zf::S s18;
      {
        zf::Acc acc22(st);
        for (zf::Arcs it19(st, s12); it19.next();) {
          if (it19.label == 1) continue;
          rt.tick();
          const zf::Label h20 = it19.label;
          const zf::S t21 = it19.target;
          zf::S s24;
          {
            zf::Acc acc28(st);
            for (zf::Arcs it25(st, t21); it25.next();) {
              if (!(it25.label == 1)) continue;
              rt.tick();
              const zf::Label h26 = it25.label;
              const zf::S t27 = it25.target;
              const zf::S r29 = t27;
              acc28.add(r29);
            }
            s24 = acc28.done();
          }
          const zf::S r23 = s24;
          acc22.add(r23);
        }
        s18 = acc22.done();
      }
      const zf::S s30 = zf::mat(st, zf::uni(zf::base(s11), zf::base(s18)));
      const zf::Path p31 = zf::Path::cat(a0, K1);
      const zf::S r10 = zf::mat(st, zf::wrap(zf::base(s30), p31));
      acc9.add(r10);
    }
    s5 = acc9.done();
  }
  zf::S s32;
  {
    zf::Acc acc36(st);
    for (zf::Arcs it33(st, b0); it33.next();) {
      if (it33.label == 1) continue;
      rt.tick();
      const zf::Label h34 = it33.label;
      const zf::S t35 = it33.target;
      const zf::Path hp64 = zf::Path::one(h34);
      zf::S s38;
      {
        zf::Acc acc42(st);
        for (zf::Arcs it39(st, t35); it39.next();) {
          if (!(it39.label == 1)) continue;
          rt.tick();
          const zf::Label h40 = it39.label;
          const zf::S t41 = it39.target;
          const zf::S s45 = zf::mat(st, zf::res(st, zf::base(b1), zf::base(t41)));
          zf::S s44;
          {
            zf::Acc acc49(st);
            for (zf::Arcs it46(st, s45); it46.next();) {
              if (!(it46.label == 1)) continue;
              rt.tick();
              const zf::Label h47 = it46.label;
              const zf::S t48 = it46.target;
              const zf::S r50 = t48;
              acc49.add(r50);
            }
            s44 = acc49.done();
          }
          zf::S s51;
          {
            zf::Acc acc55(st);
            for (zf::Arcs it52(st, s45); it52.next();) {
              if (it52.label == 1) continue;
              rt.tick();
              const zf::Label h53 = it52.label;
              const zf::S t54 = it52.target;
              zf::S s57;
              {
                zf::Acc acc61(st);
                for (zf::Arcs it58(st, t54); it58.next();) {
                  if (!(it58.label == 1)) continue;
                  rt.tick();
                  const zf::Label h59 = it58.label;
                  const zf::S t60 = it58.target;
                  const zf::S r62 = t60;
                  acc61.add(r62);
                }
                s57 = acc61.done();
              }
              const zf::S r56 = s57;
              acc55.add(r56);
            }
            s51 = acc55.done();
          }
          const zf::S s63 = zf::mat(st, zf::uni(zf::base(s44), zf::base(s51)));
          const zf::Path p65 = zf::Path::cat(a0, hp64);
          const zf::Path p66 = zf::Path::cat(p65, K1);
          const zf::S r43 = zf::mat(st, zf::wrap(zf::base(s63), p66));
          acc42.add(r43);
        }
        s38 = acc42.done();
      }
      const zf::S r37 = s38;
      acc36.add(r37);
    }
    s32 = acc36.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s32)));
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
  {"25adb8283c186059a39a", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
