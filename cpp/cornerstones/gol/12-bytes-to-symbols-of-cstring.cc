// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 794559385495a75c4772
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{8, 9, 10, 10, 1};
static const zf::Path K2{1};
static const zf::Label L0d[] = {2, 4, 1, 2, 5, 1, 3, 1, 2, 4, 1, 4, 1, 3, 1, 5, 1, 4, 1, 6, 1, 5, 1, 7, 1, 6, 1};
static const uint32_t L0e[] = {6, 11, 15, 19, 23, 27};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {2, 4, 1, 2, 4, 1, 2, 5, 1, 2, 5, 1, 3, 1, 3, 1, 4, 1, 4, 1, 5, 1, 5, 1, 6, 1, 6, 1, 7, 1, 7, 1};
static const uint32_t L1e[] = {6, 12, 16, 20, 24, 28, 32};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {2, 4, 1, 3, 1, 2, 5, 1, 2, 4, 1, 3, 1, 4, 1, 4, 1, 5, 1, 5, 1, 6, 1, 6, 1, 7, 1};
static const uint32_t L2e[] = {5, 11, 15, 19, 23, 27};
static zf::S L2 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2) {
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
      const zf::S s13 = st.unwrap(L0, p12);
      const zf::S s14 = st.unwrap(L1, p12);
      const zf::S s15 = st.unwrap(L2, p12);
      const zf::S s16 = r3(rt, K0, p12, t9, b1, zf::mat(st, zf::union_of({s13, s14, s15})), b2);
      const zf::S r11 = s16;
      acc10.add(r11);
    }
    s6 = acc10.done();
  }
  zf::S s17;
  {
    zf::Acc acc21(st);
    for (zf::Arcs it18(st, b0); it18.next();) {
      if (it18.label == 1) continue;
      rt.tick();
      const zf::Label h19 = it18.label;
      const zf::S t20 = it18.target;
      const zf::Path hp23 = zf::Path::one(h19);
      const zf::Path p24 = zf::Path::cat(a0, hp23);
      const zf::S s25 = r0(rt, p24, t20, b1, b2);
      const zf::S r22 = s25;
      acc21.add(r22);
    }
    s17 = acc21.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s17)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s26;
  {
    zf::Acc acc30(st);
    for (zf::Arcs it27(st, b0); it27.next();) {
      if (!(it27.label == 1)) continue;
      rt.tick();
      const zf::Label h28 = it27.label;
      const zf::S t29 = it27.target;
      const zf::Path p32 = zf::Path::cat(a0, K2);
      const zf::S s33 = st.unwrap(L0, p32);
      const zf::S s34 = st.unwrap(L1, p32);
      const zf::S s35 = st.unwrap(L2, p32);
      const zf::S s36 = r4(rt, K0, p32, t29, zf::mat(st, zf::union_of({s33, s34, s35})));
      const zf::S r31 = s36;
      acc30.add(r31);
    }
    s26 = acc30.done();
  }
  zf::S s37;
  {
    zf::Acc acc41(st);
    for (zf::Arcs it38(st, b0); it38.next();) {
      if (it38.label == 1) continue;
      rt.tick();
      const zf::Label h39 = it38.label;
      const zf::S t40 = it38.target;
      const zf::Path hp43 = zf::Path::one(h39);
      const zf::Path p44 = zf::Path::cat(a0, hp43);
      const zf::S s45 = r1(rt, p44, t40);
      const zf::S r42 = s45;
      acc41.add(r42);
    }
    s37 = acc41.done();
  }
  return zf::mat(st, zf::uni(zf::base(s26), zf::base(s37)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s46;
  {
    zf::Acc acc50(st);
    for (zf::Arcs it47(st, b0); it47.next();) {
      if (!(it47.label == 1)) continue;
      rt.tick();
      const zf::Label h48 = it47.label;
      const zf::S t49 = it47.target;
      const zf::Path p52 = zf::Path::cat(a0, K2);
      const zf::S s53 = st.unwrap(L0, p52);
      const zf::S s54 = st.unwrap(L1, p52);
      const zf::S s55 = st.unwrap(L2, p52);
      const zf::S s56 = r5(rt, K0, p52, t49, b1, zf::mat(st, zf::union_of({s53, s54, s55})), b2);
      const zf::S r51 = s56;
      acc50.add(r51);
    }
    s46 = acc50.done();
  }
  zf::S s57;
  {
    zf::Acc acc61(st);
    for (zf::Arcs it58(st, b0); it58.next();) {
      if (it58.label == 1) continue;
      rt.tick();
      const zf::Label h59 = it58.label;
      const zf::S t60 = it58.target;
      const zf::Path hp63 = zf::Path::one(h59);
      const zf::Path p64 = zf::Path::cat(a0, hp63);
      const zf::S s65 = r2(rt, p64, t60, b1, b2);
      const zf::S r62 = s65;
      acc61.add(r62);
    }
    s57 = acc61.done();
  }
  return zf::mat(st, zf::uni(zf::base(s46), zf::base(s57)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s66 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p67 = zf::Path::cat(a0, K2);
    const zf::S s68 = st.unwrap(L0, p67);
    const zf::S s69 = st.unwrap(L1, p67);
    const zf::S s70 = st.unwrap(L2, p67);
    const zf::S s71 = zf::mat(st, zf::single(st, p67));
    const zf::S s72 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(b2), zf::mat(st, zf::union_of({s68, s69, s70}))), zf::wrap(zf::base(s71), a1)), zf::base(b3)));
    const zf::S s73 = st.take(s72, 1, 2u);
    const zf::Path p74 = zf::Path::cat(a1, p67);
    const zf::S s75 = zf::mat(st, zf::single(st, p74));
    const zf::S s76 = zf::has_groups(st, s73) ? s75 : zf::kEmpty;
    const zf::S s77 = st.take(s72, 2, 3u);
    const zf::S s78 = zf::has_groups(st, s77) ? s75 : zf::kEmpty;
    s66 = zf::mat(st, zf::sub(zf::base(s76), zf::base(s78)));
  }
  zf::S s79;
  {
    zf::Acc acc83(st);
    for (zf::Arcs it80(st, b0); it80.next();) {
      if (it80.label == 1) continue;
      rt.tick();
      const zf::Label h81 = it80.label;
      const zf::S t82 = it80.target;
      const zf::Path hp85 = zf::Path::one(h81);
      const zf::Path p86 = zf::Path::cat(a0, hp85);
      const zf::S s87 = r3(rt, p86, a1, t82, b1, b2, b3);
      const zf::S r84 = s87;
      acc83.add(r84);
    }
    s79 = acc83.done();
  }
  return zf::mat(st, zf::uni(zf::base(s66), zf::base(s79)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s88 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p89 = zf::Path::cat(a0, K2);
    const zf::S s90 = st.unwrap(L0, p89);
    const zf::S s91 = st.unwrap(L1, p89);
    const zf::S s92 = st.unwrap(L2, p89);
    const zf::S s93 = zf::mat(st, zf::single(st, p89));
    s88 = zf::mat(st, zf::sub(zf::cat(zf::base(b1), zf::mat(st, zf::union_of({s90, s91, s92}))), zf::wrap(zf::base(s93), a1)));
  }
  zf::S s94;
  {
    zf::Acc acc98(st);
    for (zf::Arcs it95(st, b0); it95.next();) {
      if (it95.label == 1) continue;
      rt.tick();
      const zf::Label h96 = it95.label;
      const zf::S t97 = it95.target;
      const zf::Path hp100 = zf::Path::one(h96);
      const zf::Path p101 = zf::Path::cat(a0, hp100);
      const zf::S s102 = r4(rt, p101, a1, t97, b1);
      const zf::S r99 = s102;
      acc98.add(r99);
    }
    s94 = acc98.done();
  }
  return zf::mat(st, zf::uni(zf::base(s88), zf::base(s94)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s103 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p104 = zf::Path::cat(a0, K2);
    const zf::S s105 = st.unwrap(L0, p104);
    const zf::S s106 = st.unwrap(L1, p104);
    const zf::S s107 = st.unwrap(L2, p104);
    const zf::S s108 = zf::mat(st, zf::single(st, p104));
    const zf::S s109 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(b2), zf::mat(st, zf::union_of({s105, s106, s107}))), zf::wrap(zf::base(s108), a1)), zf::base(b3)));
    const zf::S s110 = st.take(s109, 2, 3u);
    const zf::Path p111 = zf::Path::cat(a1, p104);
    const zf::S s112 = zf::mat(st, zf::single(st, p111));
    const zf::S s113 = zf::has_groups(st, s110) ? s112 : zf::kEmpty;
    const zf::S s114 = st.take(s109, 3, 4u);
    const zf::S s115 = zf::has_groups(st, s114) ? s112 : zf::kEmpty;
    s103 = zf::mat(st, zf::sub(zf::base(s113), zf::base(s115)));
  }
  zf::S s116;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, b0); it117.next();) {
      if (it117.label == 1) continue;
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      const zf::Path hp122 = zf::Path::one(h118);
      const zf::Path p123 = zf::Path::cat(a0, hp122);
      const zf::S s124 = r5(rt, p123, a1, t119, b1, b2, b3);
      const zf::S r121 = s124;
      acc120.add(r121);
    }
    s116 = acc120.done();
  }
  return zf::mat(st, zf::uni(zf::base(s103), zf::base(s116)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 6);
  L1 = rt.st.lit(L1d, L1e, 7);
  L2 = rt.st.lit(L2d, L2e, 6);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K1);
  const zf::S s2 = r0(rt, K0, s1, M[0], s1);
  const zf::S s3 = r1(rt, K0, s1);
  const zf::S s4 = r2(rt, K0, s3, M[0], s1);
  const zf::S s5 = zf::mat(st, zf::uni(zf::base(s2), zf::base(s4)));
  return zf::mat(st, zf::wrap(zf::base(s5), K1));
}
}

static const zf::Program programs[] = {
  {"794559385495a75c4772", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
