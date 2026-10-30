// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 5ecdf5c72c5313695ecd
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "43.65.6c.6c.00"
//   K[2] = "00"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 6 paths
//   L[2] = a literal, 7 paths
//   L[3] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k5(-1);
  k5.add(a0);
  k5.add(b0);
  k5.add(b1);
  zf::S res6;
  if (rt.look(k5, res6)) return res6;
  const zf::S s8 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p15 = zf::Path::cat(a0, K[2]);
  zf::S s7;
  {
    zf::Acc acc12(st);
    for (zf::Arcs it9(st, s8); it9.next();) {
      rt.tick();
      const zf::Label h10 = it9.label;
      const zf::S t11 = it9.target;
      zf::Key k14(-1354180552);
      k14.add(-1289668860);
      k14.add(h10);
      k14.add(t11);
      k14.add(p15);
      k14.add(b1);
      zf::S r13;
      if (!rt.look(k14, r13)) {
        const zf::S s16 = r3(rt, p15, t11, b1);
        r13 = s16;
        rt.keep(k14, r13);
      }
      acc12.add(r13);
    }
    s7 = acc12.done();
  }
  const zf::S s18 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s17;
  {
    zf::Acc acc22(st);
    for (zf::Arcs it19(st, s18); it19.next();) {
      rt.tick();
      const zf::Label h20 = it19.label;
      const zf::S t21 = it19.target;
      zf::Key k24(1437306728);
      k24.add(548163458);
      k24.add(h20);
      k24.add(t21);
      k24.add(a0);
      k24.add(b1);
      zf::S r23;
      if (!rt.look(k24, r23)) {
        const zf::Path hp25 = zf::Path::one(h20);
        const zf::Path p26 = zf::Path::cat(a0, hp25);
        const zf::S s27 = r0(rt, p26, t21, b1);
        r23 = s27;
        rt.keep(k24, r23);
      }
      acc22.add(r23);
    }
    s17 = acc22.done();
  }
  res6 = zf::mat(st, zf::uni(zf::base(s7), zf::base(s17)));
  rt.keep(k5, res6);
  return res6;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k28(-2);
  k28.add(a0);
  k28.add(b0);
  zf::S res29;
  if (rt.look(k28, res29)) return res29;
  const zf::S s31 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p37 = zf::Path::cat(a0, K[2]);
  zf::S s30;
  {
    zf::Acc acc35(st);
    for (zf::Arcs it32(st, s31); it32.next();) {
      rt.tick();
      const zf::Label h33 = it32.label;
      const zf::S t34 = it32.target;
      const zf::S s38 = r4(rt, p37, t34);
      const zf::S r36 = s38;
      acc35.add(r36);
    }
    s30 = acc35.done();
  }
  const zf::S s40 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s39;
  {
    zf::Acc acc44(st);
    for (zf::Arcs it41(st, s40); it41.next();) {
      rt.tick();
      const zf::Label h42 = it41.label;
      const zf::S t43 = it41.target;
      const zf::Path hp46 = zf::Path::one(h42);
      const zf::Path p47 = zf::Path::cat(a0, hp46);
      const zf::S s48 = r1(rt, p47, t43);
      const zf::S r45 = s48;
      acc44.add(r45);
    }
    s39 = acc44.done();
  }
  res29 = zf::mat(st, zf::uni(zf::base(s30), zf::base(s39)));
  rt.keep(k28, res29);
  return res29;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k49(-3);
  k49.add(a0);
  k49.add(b0);
  k49.add(b1);
  zf::S res50;
  if (rt.look(k49, res50)) return res50;
  const zf::S s52 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p59 = zf::Path::cat(a0, K[2]);
  zf::S s51;
  {
    zf::Acc acc56(st);
    for (zf::Arcs it53(st, s52); it53.next();) {
      rt.tick();
      const zf::Label h54 = it53.label;
      const zf::S t55 = it53.target;
      zf::Key k58(-404623234);
      k58.add(799200354);
      k58.add(h54);
      k58.add(t55);
      k58.add(p59);
      k58.add(b1);
      zf::S r57;
      if (!rt.look(k58, r57)) {
        const zf::S s60 = r5(rt, p59, t55, b1);
        r57 = s60;
        rt.keep(k58, r57);
      }
      acc56.add(r57);
    }
    s51 = acc56.done();
  }
  const zf::S s62 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s61;
  {
    zf::Acc acc66(st);
    for (zf::Arcs it63(st, s62); it63.next();) {
      rt.tick();
      const zf::Label h64 = it63.label;
      const zf::S t65 = it63.target;
      zf::Key k68(-263305172);
      k68.add(197178572);
      k68.add(h64);
      k68.add(t65);
      k68.add(a0);
      k68.add(b1);
      zf::S r67;
      if (!rt.look(k68, r67)) {
        const zf::Path hp69 = zf::Path::one(h64);
        const zf::Path p70 = zf::Path::cat(a0, hp69);
        const zf::S s71 = r2(rt, p70, t65, b1);
        r67 = s71;
        rt.keep(k68, r67);
      }
      acc66.add(r67);
    }
    s61 = acc66.done();
  }
  res50 = zf::mat(st, zf::uni(zf::base(s51), zf::base(s61)));
  rt.keep(k49, res50);
  return res50;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k72(-4);
  k72.add(a0);
  k72.add(b0);
  k72.add(b1);
  zf::S res73;
  if (rt.look(k72, res73)) return res73;
  const zf::S s74 = r6(rt, K[0], a0, b0, b1);
  res73 = s74;
  rt.keep(k72, res73);
  return res73;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k75(-5);
  k75.add(a0);
  k75.add(b0);
  zf::S res76;
  if (rt.look(k75, res76)) return res76;
  const zf::S s77 = r7(rt, K[0], a0, b0);
  res76 = s77;
  rt.keep(k75, res76);
  return res76;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k78(-6);
  k78.add(a0);
  k78.add(b0);
  k78.add(b1);
  zf::S res79;
  if (rt.look(k78, res79)) return res79;
  const zf::S s80 = r8(rt, K[0], a0, b0, b1);
  res79 = s80;
  rt.keep(k78, res79);
  return res79;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k81(-7);
  k81.add(a0);
  k81.add(a1);
  k81.add(b0);
  k81.add(b1);
  zf::S res82;
  if (rt.look(k81, res82)) return res82;
  const zf::S s84 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p91 = zf::Path::cat(a0, K[2]);
  zf::S s83;
  {
    zf::Acc acc88(st);
    for (zf::Arcs it85(st, s84); it85.next();) {
      rt.tick();
      const zf::Label h86 = it85.label;
      const zf::S t87 = it85.target;
      zf::Key k90(-69246457);
      k90.add(-479338924);
      k90.add(h86);
      k90.add(t87);
      k90.add(p91);
      k90.add(a1);
      k90.add(b1);
      zf::S r89;
      if (!rt.look(k90, r89)) {
        const zf::S s92 = r9(rt, p91, a1, t87, b1);
        r89 = s92;
        rt.keep(k90, r89);
      }
      acc88.add(r89);
    }
    s83 = acc88.done();
  }
  const zf::S s94 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s93;
  {
    zf::Acc acc98(st);
    for (zf::Arcs it95(st, s94); it95.next();) {
      rt.tick();
      const zf::Label h96 = it95.label;
      const zf::S t97 = it95.target;
      zf::Key k100(-212541872);
      k100.add(-1866582631);
      k100.add(h96);
      k100.add(t97);
      k100.add(a0);
      k100.add(a1);
      k100.add(b1);
      zf::S r99;
      if (!rt.look(k100, r99)) {
        const zf::Path hp101 = zf::Path::one(h96);
        const zf::Path p102 = zf::Path::cat(a0, hp101);
        const zf::S s103 = r6(rt, p102, a1, t97, b1);
        r99 = s103;
        rt.keep(k100, r99);
      }
      acc98.add(r99);
    }
    s93 = acc98.done();
  }
  res82 = zf::mat(st, zf::uni(zf::base(s83), zf::base(s93)));
  rt.keep(k81, res82);
  return res82;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k104(-8);
  k104.add(a0);
  k104.add(a1);
  k104.add(b0);
  zf::S res105;
  if (rt.look(k104, res105)) return res105;
  const zf::S s107 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p113 = zf::Path::cat(a0, K[2]);
  zf::S s106;
  {
    zf::Acc acc111(st);
    for (zf::Arcs it108(st, s107); it108.next();) {
      rt.tick();
      const zf::Label h109 = it108.label;
      const zf::S t110 = it108.target;
      const zf::S s114 = r10(rt, p113, a1, t110);
      const zf::S r112 = s114;
      acc111.add(r112);
    }
    s106 = acc111.done();
  }
  const zf::S s116 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s115;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, s116); it117.next();) {
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      const zf::Path hp122 = zf::Path::one(h118);
      const zf::Path p123 = zf::Path::cat(a0, hp122);
      const zf::S s124 = r7(rt, p123, a1, t119);
      const zf::S r121 = s124;
      acc120.add(r121);
    }
    s115 = acc120.done();
  }
  res105 = zf::mat(st, zf::uni(zf::base(s106), zf::base(s115)));
  rt.keep(k104, res105);
  return res105;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k125(-9);
  k125.add(a0);
  k125.add(a1);
  k125.add(b0);
  k125.add(b1);
  zf::S res126;
  if (rt.look(k125, res126)) return res126;
  const zf::S s128 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p135 = zf::Path::cat(a0, K[2]);
  zf::S s127;
  {
    zf::Acc acc132(st);
    for (zf::Arcs it129(st, s128); it129.next();) {
      rt.tick();
      const zf::Label h130 = it129.label;
      const zf::S t131 = it129.target;
      zf::Key k134(1979645599);
      k134.add(596270105);
      k134.add(h130);
      k134.add(t131);
      k134.add(p135);
      k134.add(a1);
      k134.add(b1);
      zf::S r133;
      if (!rt.look(k134, r133)) {
        const zf::S s136 = r11(rt, p135, a1, t131, b1);
        r133 = s136;
        rt.keep(k134, r133);
      }
      acc132.add(r133);
    }
    s127 = acc132.done();
  }
  const zf::S s138 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s137;
  {
    zf::Acc acc142(st);
    for (zf::Arcs it139(st, s138); it139.next();) {
      rt.tick();
      const zf::Label h140 = it139.label;
      const zf::S t141 = it139.target;
      zf::Key k144(-711025665);
      k144.add(-284316808);
      k144.add(h140);
      k144.add(t141);
      k144.add(a0);
      k144.add(a1);
      k144.add(b1);
      zf::S r143;
      if (!rt.look(k144, r143)) {
        const zf::Path hp145 = zf::Path::one(h140);
        const zf::Path p146 = zf::Path::cat(a0, hp145);
        const zf::S s147 = r8(rt, p146, a1, t141, b1);
        r143 = s147;
        rt.keep(k144, r143);
      }
      acc142.add(r143);
    }
    s137 = acc142.done();
  }
  res126 = zf::mat(st, zf::uni(zf::base(s127), zf::base(s137)));
  rt.keep(k125, res126);
  return res126;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k148(-10);
  k148.add(a0);
  k148.add(a1);
  k148.add(b0);
  k148.add(b1);
  zf::S res149;
  if (rt.look(k148, res149)) return res149;
  const zf::S s150 = r12(rt, a1, a0);
  const zf::S s151 = st.unwrap(b1, K[1]);
  const zf::S s152 = zf::mat(st, zf::inter(zf::base(s150), zf::base(s151)));
  const zf::S s153 = st.range(s152, 2, 3);
  const zf::S s154 = r13(rt, a1, a0, s153);
  const zf::S s155 = st.range(s152, 3, 4);
  const zf::S s156 = r13(rt, a1, a0, s155);
  res149 = zf::mat(st, zf::sub(zf::base(s154), zf::base(s156)));
  rt.keep(k148, res149);
  return res149;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k157(-11);
  k157.add(a0);
  k157.add(a1);
  k157.add(b0);
  zf::S res158;
  if (rt.look(k157, res158)) return res158;
  const zf::S s159 = r12(rt, a1, a0);
  res158 = s159;
  rt.keep(k157, res158);
  return res158;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k160(-12);
  k160.add(a0);
  k160.add(a1);
  k160.add(b0);
  k160.add(b1);
  zf::S res161;
  if (rt.look(k160, res161)) return res161;
  const zf::S s162 = r12(rt, a1, a0);
  const zf::S s163 = st.unwrap(b1, K[1]);
  const zf::S s164 = zf::mat(st, zf::inter(zf::base(s162), zf::base(s163)));
  const zf::S s165 = st.range(s164, 3, 4);
  const zf::S s166 = r13(rt, a1, a0, s165);
  const zf::S s167 = st.range(s164, 4, 5);
  const zf::S s168 = r13(rt, a1, a0, s167);
  res161 = zf::mat(st, zf::sub(zf::base(s166), zf::base(s168)));
  rt.keep(k160, res161);
  return res161;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k169(-13);
  k169.add(a0);
  k169.add(a1);
  zf::S res170;
  if (rt.look(k169, res170)) return res170;
  const zf::S s171 = st.unwrap(L[1], a0);
  const zf::S s172 = st.unwrap(L[1], a1);
  const zf::S s173 = st.unwrap(L[2], a1);
  const zf::S s174 = st.unwrap(L[3], a1);
  const zf::S s175 = st.unwrap(L[2], a0);
  const zf::S s176 = st.unwrap(L[3], a0);
  res170 = zf::mat(st, zf::sub(zf::union_of({zf::mat(st, zf::cat(zf::base(s171), s172)), zf::mat(st, zf::cat(zf::base(s171), s173)), zf::mat(st, zf::cat(zf::base(s171), s174)), zf::mat(st, zf::cat(zf::base(s175), s172)), zf::mat(st, zf::cat(zf::base(s175), s173)), zf::mat(st, zf::cat(zf::base(s175), s174)), zf::mat(st, zf::cat(zf::base(s176), s172)), zf::mat(st, zf::cat(zf::base(s176), s173)), zf::mat(st, zf::cat(zf::base(s176), s174))}), zf::wrap(zf::single(st, a1), a0)));
  rt.keep(k169, res170);
  return res170;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k177(-14);
  k177.add(a0);
  k177.add(a1);
  k177.add(b0);
  zf::S res178;
  if (rt.look(k177, res178)) return res178;
  const zf::S s180 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p187 = zf::Path::cat(a0, a1);
  zf::S s179;
  {
    zf::Acc acc184(st);
    for (zf::Arcs it181(st, s180); it181.next();) {
      rt.tick();
      const zf::Label h182 = it181.label;
      const zf::S t183 = it181.target;
      zf::Key k186(370888871);
      k186.add(-2045215755);
      k186.add(h182);
      k186.add(t183);
      k186.add(p187);
      zf::S r185;
      if (!rt.look(k186, r185)) {
        r185 = zf::mat(st, zf::single(st, p187));
        rt.keep(k186, r185);
      }
      acc184.add(r185);
    }
    s179 = acc184.done();
  }
  const zf::S s189 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s188;
  {
    zf::Acc acc193(st);
    for (zf::Arcs it190(st, s189); it190.next();) {
      rt.tick();
      const zf::Label h191 = it190.label;
      const zf::S t192 = it190.target;
      zf::Key k195(-1532988192);
      k195.add(1210391868);
      k195.add(h191);
      k195.add(t192);
      k195.add(a0);
      k195.add(a1);
      zf::S r194;
      if (!rt.look(k195, r194)) {
        const zf::S s196 = r13(rt, a0, a1, t192);
        r194 = s196;
        rt.keep(k195, r194);
      }
      acc193.add(r194);
    }
    s188 = acc193.done();
  }
  res178 = zf::mat(st, zf::uni(zf::base(s179), zf::base(s188)));
  rt.keep(k177, res178);
  return res178;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K[1]);
  const zf::S s2 = r0(rt, K[0], s1, M[0]);
  const zf::S s3 = r1(rt, K[0], s1);
  const zf::S s4 = r2(rt, K[0], s3, M[0]);
  return zf::mat(st, zf::wrap(zf::uni(zf::base(s2), zf::base(s4)), K[1]));
}
}

static const zf::Program programs[] = {
  {"5ecdf5c72c5313695ecd", &p0::run, 3, 4, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
