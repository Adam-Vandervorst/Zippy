// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key e4df2bd4484223670894
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{6, 5, 7, 6, 1};
static const zf::Path K1{};
static const zf::Path K2{1};
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r7(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s6;
  {
    zf::Acc acc10(st);
    for (zf::Arcs it7(st, b0); it7.next();) {
      if (!(it7.label == 1)) continue;
      rt.tick();
      const zf::Label h8 = it7.label;
      const zf::S t9 = it7.target;
      const zf::Path p12 = zf::Path::cat(a0, K2);
      const zf::S s13 = r4(rt, K1, p12, t9);
      const zf::S r11 = s13;
      acc10.add(r11);
    }
    s6 = acc10.done();
  }
  zf::S s14;
  {
    zf::Acc acc18(st);
    for (zf::Arcs it15(st, b0); it15.next();) {
      if (it15.label == 1) continue;
      rt.tick();
      const zf::Label h16 = it15.label;
      const zf::S t17 = it15.target;
      const zf::Path hp20 = zf::Path::one(h16);
      const zf::Path p21 = zf::Path::cat(a0, hp20);
      const zf::S s22 = r0(rt, p21, t17);
      const zf::S r19 = s22;
      acc18.add(r19);
    }
    s14 = acc18.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s14)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s23 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p24 = zf::Path::cat(a0, K2);
    s23 = zf::mat(st, zf::single(st, p24));
  }
  zf::S s25;
  {
    zf::Acc acc29(st);
    for (zf::Arcs it26(st, b0); it26.next();) {
      if (it26.label == 1) continue;
      rt.tick();
      const zf::Label h27 = it26.label;
      const zf::S t28 = it26.target;
      const zf::Path hp31 = zf::Path::one(h27);
      const zf::Path p32 = zf::Path::cat(a0, hp31);
      const zf::S s33 = r1(rt, p32, t28);
      const zf::S r30 = s33;
      acc29.add(r30);
    }
    s25 = acc29.done();
  }
  return zf::mat(st, zf::uni(zf::base(s23), zf::base(s25)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s34 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p35 = zf::Path::cat(a0, K2);
    s34 = zf::mat(st, zf::single(st, p35));
  }
  zf::S s36;
  {
    zf::Acc acc40(st);
    for (zf::Arcs it37(st, b0); it37.next();) {
      if (it37.label == 1) continue;
      rt.tick();
      const zf::Label h38 = it37.label;
      const zf::S t39 = it37.target;
      const zf::Path hp42 = zf::Path::one(h38);
      const zf::Path p43 = zf::Path::cat(a0, hp42);
      const zf::S s44 = r2(rt, p43, t39);
      const zf::S r41 = s44;
      acc40.add(r41);
    }
    s36 = acc40.done();
  }
  return zf::mat(st, zf::uni(zf::base(s34), zf::base(s36)));
}
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s45 = st.take(b2, 0, 1u);
  const zf::S s46 = r5(rt, K1, s45, b1, b0, b2);
  return s46;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s47 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p48 = zf::Path::cat(a0, K2);
    const zf::Path p49 = zf::Path::cat(p48, a1);
    s47 = zf::mat(st, zf::single(st, p49));
  }
  zf::S s50;
  {
    zf::Acc acc54(st);
    for (zf::Arcs it51(st, b0); it51.next();) {
      if (it51.label == 1) continue;
      rt.tick();
      const zf::Label h52 = it51.label;
      const zf::S t53 = it51.target;
      const zf::Path hp56 = zf::Path::one(h52);
      const zf::Path p57 = zf::Path::cat(a0, hp56);
      const zf::S s58 = r4(rt, p57, a1, t53);
      const zf::S r55 = s58;
      acc54.add(r55);
    }
    s50 = acc54.done();
  }
  return zf::mat(st, zf::uni(zf::base(s47), zf::base(s50)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s59;
  {
    zf::Acc acc63(st);
    for (zf::Arcs it60(st, b0); it60.next();) {
      if (!(it60.label == 1)) continue;
      rt.tick();
      const zf::Label h61 = it60.label;
      const zf::S t62 = it60.target;
      const zf::Path p65 = zf::Path::cat(a0, K2);
      const zf::S s66 = r6(rt, p65, t62, b1, b2, b3);
      const zf::S r64 = s66;
      acc63.add(r64);
    }
    s59 = acc63.done();
  }
  zf::S s67;
  {
    zf::Acc acc71(st);
    for (zf::Arcs it68(st, b0); it68.next();) {
      if (it68.label == 1) continue;
      rt.tick();
      const zf::Label h69 = it68.label;
      const zf::S t70 = it68.target;
      const zf::Path hp73 = zf::Path::one(h69);
      const zf::Path p74 = zf::Path::cat(a0, hp73);
      const zf::S s75 = r5(rt, p74, t70, b1, b2, b3);
      const zf::S r72 = s75;
      acc71.add(r72);
    }
    s67 = acc71.done();
  }
  return zf::mat(st, zf::uni(zf::base(s59), zf::base(s67)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s77 = zf::mat(st, zf::single(st, a0));
  zf::S s76;
  {
    zf::S cur78 = s77;
    zf::S delta79 = s77;
    for (;;) {
      rt.tick();
      const zf::S s81 = r7(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::inter(zf::base(delta79), zf::base(b3)))));
      const zf::S step80 = zf::mat(st, zf::inter(zf::uni(zf::base(delta79), zf::base(s81)), zf::base(b3)));
      delta79 = st.sub(step80, cur78);
      if (delta79 == zf::kEmpty) break;
      cur78 = st.uni(cur78, delta79);
    }
    s76 = cur78;
  }
  zf::S s82;
  {
    zf::S cur83 = s77;
    zf::S delta84 = s77;
    for (;;) {
      rt.tick();
      const zf::S s86 = r7(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::inter(zf::base(delta84), zf::base(b3)))));
      const zf::S step85 = zf::mat(st, zf::inter(zf::uni(zf::base(delta84), zf::base(s86)), zf::base(b3)));
      delta84 = st.sub(step85, cur83);
      if (delta84 == zf::kEmpty) break;
      cur83 = st.uni(cur83, delta84);
    }
    s82 = cur83;
  }
  const zf::S s87 = zf::mat(st, zf::sub(zf::inter(zf::base(s76), zf::base(s82)), zf::base(s77)));
  const zf::S s88 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s76), zf::base(s82))));
  const zf::S s89 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s82), zf::base(s76))));
  const zf::S s90 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s76)), zf::base(s82))));
  return zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s87), a0)), s88, s89, s90}));
}
static zf::S r7(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s91;
  {
    zf::Acc acc95(st);
    for (zf::Arcs it92(st, b0); it92.next();) {
      if (!(it92.label == 1)) continue;
      rt.tick();
      const zf::Label h93 = it92.label;
      const zf::S t94 = it92.target;
      const zf::S r96 = t94;
      acc95.add(r96);
    }
    s91 = acc95.done();
  }
  zf::S s97;
  {
    zf::Acc acc101(st);
    for (zf::Arcs it98(st, b0); it98.next();) {
      if (it98.label == 1) continue;
      rt.tick();
      const zf::Label h99 = it98.label;
      const zf::S t100 = it98.target;
      const zf::S s103 = r7(rt, t100);
      const zf::S r102 = s103;
      acc101.add(r102);
    }
    s97 = acc101.done();
  }
  return zf::mat(st, zf::uni(zf::base(s91), zf::base(s97)));
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K0);
  const zf::S s2 = r0(rt, K1, s1);
  const zf::S s3 = r1(rt, K1, s1);
  const zf::S s4 = r2(rt, K1, s2);
  const zf::S s5 = r3(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s3), zf::base(s4))));
  return s5;
}
}

static const zf::Program programs[] = {
  {"e4df2bd4484223670894", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
