// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 5938649b42a88e9a651b
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1, 1, 2, 2};
static const zf::Path K2{1, 2, 2};
static const zf::Path K3{2, 1, 2, 2};
static const zf::Path K4{2, 2};
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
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
      zf::S s11;
      {
        zf::Acc acc15(st);
        for (zf::Arcs it12(st, t8); it12.next();) {
          if (!(it12.label == 1)) continue;
          rt.tick();
          const zf::Label h13 = it12.label;
          const zf::S t14 = it12.target;
          zf::S s17;
          {
            zf::Acc acc21(st);
            for (zf::Arcs it18(st, t14); it18.next();) {
              if (!(it18.label == 2)) continue;
              rt.tick();
              const zf::Label h19 = it18.label;
              const zf::S t20 = it18.target;
              zf::S s23;
              {
                zf::Acc acc27(st);
                for (zf::Arcs it24(st, t20); it24.next();) {
                  if (!(it24.label == 2)) continue;
                  rt.tick();
                  const zf::Label h25 = it24.label;
                  const zf::S t26 = it24.target;
                  const zf::Path p29 = zf::Path::cat(a0, K1);
                  const zf::S s30 = r2(rt, p29, t26, b1);
                  const zf::S r28 = s30;
                  acc27.add(r28);
                }
                s23 = acc27.done();
              }
              const zf::S r22 = s23;
              acc21.add(r22);
            }
            s17 = acc21.done();
          }
          const zf::S r16 = s17;
          acc15.add(r16);
        }
        s11 = acc15.done();
      }
      zf::S s31;
      {
        zf::Acc acc35(st);
        for (zf::Arcs it32(st, t8); it32.next();) {
          if (!(it32.label == 2)) continue;
          rt.tick();
          const zf::Label h33 = it32.label;
          const zf::S t34 = it32.target;
          zf::S s37;
          {
            zf::Acc acc41(st);
            for (zf::Arcs it38(st, t34); it38.next();) {
              if (!(it38.label == 2)) continue;
              rt.tick();
              const zf::Label h39 = it38.label;
              const zf::S t40 = it38.target;
              const zf::Path p43 = zf::Path::cat(a0, K2);
              const zf::S s44 = r2(rt, p43, t40, b1);
              const zf::S r42 = s44;
              acc41.add(r42);
            }
            s37 = acc41.done();
          }
          const zf::S r36 = s37;
          acc35.add(r36);
        }
        s31 = acc35.done();
      }
      const zf::S r10 = zf::mat(st, zf::uni(zf::base(s11), zf::base(s31)));
      acc9.add(r10);
    }
    s5 = acc9.done();
  }
  zf::S s45;
  {
    zf::Acc acc49(st);
    for (zf::Arcs it46(st, b0); it46.next();) {
      if (!(it46.label == 2)) continue;
      rt.tick();
      const zf::Label h47 = it46.label;
      const zf::S t48 = it46.target;
      zf::S s51;
      {
        zf::Acc acc55(st);
        for (zf::Arcs it52(st, t48); it52.next();) {
          if (!(it52.label == 1)) continue;
          rt.tick();
          const zf::Label h53 = it52.label;
          const zf::S t54 = it52.target;
          zf::S s57;
          {
            zf::Acc acc61(st);
            for (zf::Arcs it58(st, t54); it58.next();) {
              if (!(it58.label == 2)) continue;
              rt.tick();
              const zf::Label h59 = it58.label;
              const zf::S t60 = it58.target;
              zf::S s63;
              {
                zf::Acc acc67(st);
                for (zf::Arcs it64(st, t60); it64.next();) {
                  if (!(it64.label == 2)) continue;
                  rt.tick();
                  const zf::Label h65 = it64.label;
                  const zf::S t66 = it64.target;
                  const zf::Path p69 = zf::Path::cat(a0, K3);
                  const zf::S s70 = r2(rt, p69, t66, b1);
                  const zf::S r68 = s70;
                  acc67.add(r68);
                }
                s63 = acc67.done();
              }
              const zf::S r62 = s63;
              acc61.add(r62);
            }
            s57 = acc61.done();
          }
          const zf::S r56 = s57;
          acc55.add(r56);
        }
        s51 = acc55.done();
      }
      zf::S s71;
      {
        zf::Acc acc75(st);
        for (zf::Arcs it72(st, t48); it72.next();) {
          if (!(it72.label == 2)) continue;
          rt.tick();
          const zf::Label h73 = it72.label;
          const zf::S t74 = it72.target;
          const zf::Path p77 = zf::Path::cat(a0, K4);
          const zf::S s78 = r2(rt, p77, t74, b1);
          const zf::S r76 = s78;
          acc75.add(r76);
        }
        s71 = acc75.done();
      }
      const zf::S r50 = zf::mat(st, zf::uni(zf::base(s51), zf::base(s71)));
      acc49.add(r50);
    }
    s45 = acc49.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s45)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s80 = zf::mat(st, zf::res(st, zf::base(b1), zf::base(b0)));
  zf::S s79;
  {
    zf::Acc acc84(st);
    for (zf::Arcs it81(st, s80); it81.next();) {
      if (!(it81.label == 1)) continue;
      rt.tick();
      const zf::Label h82 = it81.label;
      const zf::S t83 = it81.target;
      zf::S s86;
      {
        zf::Acc acc90(st);
        for (zf::Arcs it87(st, t83); it87.next();) {
          if (!(it87.label == 1)) continue;
          rt.tick();
          const zf::Label h88 = it87.label;
          const zf::S t89 = it87.target;
          zf::S s92;
          {
            zf::Acc acc96(st);
            for (zf::Arcs it93(st, t89); it93.next();) {
              if (!(it93.label == 2)) continue;
              rt.tick();
              const zf::Label h94 = it93.label;
              const zf::S t95 = it93.target;
              zf::S s98;
              {
                zf::Acc acc102(st);
                for (zf::Arcs it99(st, t95); it99.next();) {
                  if (!(it99.label == 2)) continue;
                  rt.tick();
                  const zf::Label h100 = it99.label;
                  const zf::S t101 = it99.target;
                  const zf::S r103 = t101;
                  acc102.add(r103);
                }
                s98 = acc102.done();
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
      zf::S s104;
      {
        zf::Acc acc108(st);
        for (zf::Arcs it105(st, t83); it105.next();) {
          if (!(it105.label == 2)) continue;
          rt.tick();
          const zf::Label h106 = it105.label;
          const zf::S t107 = it105.target;
          zf::S s110;
          {
            zf::Acc acc114(st);
            for (zf::Arcs it111(st, t107); it111.next();) {
              if (!(it111.label == 2)) continue;
              rt.tick();
              const zf::Label h112 = it111.label;
              const zf::S t113 = it111.target;
              const zf::S r115 = t113;
              acc114.add(r115);
            }
            s110 = acc114.done();
          }
          const zf::S r109 = s110;
          acc108.add(r109);
        }
        s104 = acc108.done();
      }
      const zf::S r85 = zf::mat(st, zf::uni(zf::base(s86), zf::base(s104)));
      acc84.add(r85);
    }
    s79 = acc84.done();
  }
  zf::S s116;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, s80); it117.next();) {
      if (!(it117.label == 2)) continue;
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      zf::S s122;
      {
        zf::Acc acc126(st);
        for (zf::Arcs it123(st, t119); it123.next();) {
          if (!(it123.label == 1)) continue;
          rt.tick();
          const zf::Label h124 = it123.label;
          const zf::S t125 = it123.target;
          zf::S s128;
          {
            zf::Acc acc132(st);
            for (zf::Arcs it129(st, t125); it129.next();) {
              if (!(it129.label == 2)) continue;
              rt.tick();
              const zf::Label h130 = it129.label;
              const zf::S t131 = it129.target;
              zf::S s134;
              {
                zf::Acc acc138(st);
                for (zf::Arcs it135(st, t131); it135.next();) {
                  if (!(it135.label == 2)) continue;
                  rt.tick();
                  const zf::Label h136 = it135.label;
                  const zf::S t137 = it135.target;
                  const zf::S r139 = t137;
                  acc138.add(r139);
                }
                s134 = acc138.done();
              }
              const zf::S r133 = s134;
              acc132.add(r133);
            }
            s128 = acc132.done();
          }
          const zf::S r127 = s128;
          acc126.add(r127);
        }
        s122 = acc126.done();
      }
      zf::S s140;
      {
        zf::Acc acc144(st);
        for (zf::Arcs it141(st, t119); it141.next();) {
          if (!(it141.label == 2)) continue;
          rt.tick();
          const zf::Label h142 = it141.label;
          const zf::S t143 = it141.target;
          const zf::S r145 = t143;
          acc144.add(r145);
        }
        s140 = acc144.done();
      }
      const zf::S r121 = zf::mat(st, zf::uni(zf::base(s122), zf::base(s140)));
      acc120.add(r121);
    }
    s116 = acc120.done();
  }
  const zf::S s146 = zf::mat(st, zf::uni(zf::base(s79), zf::base(s116)));
  return zf::mat(st, zf::wrap(zf::base(s146), a0));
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
  {"5938649b42a88e9a651b", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
