// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 735f5181f4b137a609cd
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "65.64.67.65.00"
//   K[1] = ""
//   K[2] = "00"
//   L[0] = a literal, 1 paths
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r11(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k6(-1);
  k6.add(a0);
  k6.add(b0);
  zf::S res7;
  if (rt.look(k6, res7)) return res7;
  const zf::S s9 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p15 = zf::Path::cat(a0, K[2]);
  zf::S s8;
  {
    zf::Acc acc13(st);
    for (zf::Arcs it10(st, s9); it10.next();) {
      rt.tick();
      const zf::Label h11 = it10.label;
      const zf::S t12 = it10.target;
      const zf::S s16 = r4(rt, p15, t12);
      const zf::S r14 = s16;
      acc13.add(r14);
    }
    s8 = acc13.done();
  }
  const zf::S s18 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s17;
  {
    zf::Acc acc22(st);
    for (zf::Arcs it19(st, s18); it19.next();) {
      rt.tick();
      const zf::Label h20 = it19.label;
      const zf::S t21 = it19.target;
      const zf::Path hp24 = zf::Path::one(h20);
      const zf::Path p25 = zf::Path::cat(a0, hp24);
      const zf::S s26 = r0(rt, p25, t21);
      const zf::S r23 = s26;
      acc22.add(r23);
    }
    s17 = acc22.done();
  }
  res7 = zf::mat(st, zf::uni(zf::base(s8), zf::base(s17)));
  rt.keep(k6, res7);
  return res7;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k27(-2);
  k27.add(a0);
  k27.add(b0);
  zf::S res28;
  if (rt.look(k27, res28)) return res28;
  const zf::S s30 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p36 = zf::Path::cat(a0, K[2]);
  zf::S s29;
  {
    zf::Acc acc34(st);
    for (zf::Arcs it31(st, s30); it31.next();) {
      rt.tick();
      const zf::Label h32 = it31.label;
      const zf::S t33 = it31.target;
      const zf::S s37 = r5(rt, p36, t33);
      const zf::S r35 = s37;
      acc34.add(r35);
    }
    s29 = acc34.done();
  }
  const zf::S s39 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s38;
  {
    zf::Acc acc43(st);
    for (zf::Arcs it40(st, s39); it40.next();) {
      rt.tick();
      const zf::Label h41 = it40.label;
      const zf::S t42 = it40.target;
      const zf::Path hp45 = zf::Path::one(h41);
      const zf::Path p46 = zf::Path::cat(a0, hp45);
      const zf::S s47 = r1(rt, p46, t42);
      const zf::S r44 = s47;
      acc43.add(r44);
    }
    s38 = acc43.done();
  }
  res28 = zf::mat(st, zf::uni(zf::base(s29), zf::base(s38)));
  rt.keep(k27, res28);
  return res28;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k48(-3);
  k48.add(a0);
  k48.add(b0);
  zf::S res49;
  if (rt.look(k48, res49)) return res49;
  const zf::S s51 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p57 = zf::Path::cat(a0, K[2]);
  zf::S s50;
  {
    zf::Acc acc55(st);
    for (zf::Arcs it52(st, s51); it52.next();) {
      rt.tick();
      const zf::Label h53 = it52.label;
      const zf::S t54 = it52.target;
      const zf::S s58 = r6(rt, p57, t54);
      const zf::S r56 = s58;
      acc55.add(r56);
    }
    s50 = acc55.done();
  }
  const zf::S s60 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s59;
  {
    zf::Acc acc64(st);
    for (zf::Arcs it61(st, s60); it61.next();) {
      rt.tick();
      const zf::Label h62 = it61.label;
      const zf::S t63 = it61.target;
      const zf::Path hp66 = zf::Path::one(h62);
      const zf::Path p67 = zf::Path::cat(a0, hp66);
      const zf::S s68 = r2(rt, p67, t63);
      const zf::S r65 = s68;
      acc64.add(r65);
    }
    s59 = acc64.done();
  }
  res49 = zf::mat(st, zf::uni(zf::base(s50), zf::base(s59)));
  rt.keep(k48, res49);
  return res49;
}
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k69(-4);
  k69.add(b0);
  k69.add(b1);
  k69.add(b2);
  zf::S res70;
  if (rt.look(k69, res70)) return res70;
  const zf::S s71 = st.range(b2, 1, 2);
  const zf::S s72 = r7(rt, K[1], s71, b1, b0, b2);
  res70 = s72;
  rt.keep(k69, res70);
  return res70;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k73(-5);
  k73.add(a0);
  k73.add(b0);
  zf::S res74;
  if (rt.look(k73, res74)) return res74;
  const zf::S s75 = r8(rt, K[1], a0, b0);
  res74 = s75;
  rt.keep(k73, res74);
  return res74;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k76(-6);
  k76.add(a0);
  k76.add(b0);
  zf::S res77;
  if (rt.look(k76, res77)) return res77;
  res77 = zf::mat(st, zf::single(st, a0));
  rt.keep(k76, res77);
  return res77;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k78(-7);
  k78.add(a0);
  k78.add(b0);
  zf::S res79;
  if (rt.look(k78, res79)) return res79;
  res79 = zf::mat(st, zf::single(st, a0));
  rt.keep(k78, res79);
  return res79;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k80(-8);
  k80.add(a0);
  k80.add(b0);
  k80.add(b1);
  k80.add(b2);
  k80.add(b3);
  zf::S res81;
  if (rt.look(k80, res81)) return res81;
  const zf::S s83 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p90 = zf::Path::cat(a0, K[2]);
  zf::S s82;
  {
    zf::Acc acc87(st);
    for (zf::Arcs it84(st, s83); it84.next();) {
      rt.tick();
      const zf::Label h85 = it84.label;
      const zf::S t86 = it84.target;
      zf::Key k89(-58884234);
      k89.add(990436319);
      k89.add(h85);
      k89.add(t86);
      k89.add(p90);
      k89.add(b1);
      k89.add(b2);
      k89.add(b3);
      zf::S r88;
      if (!rt.look(k89, r88)) {
        const zf::S s91 = r9(rt, p90, t86, b1, b2, b3);
        r88 = s91;
        rt.keep(k89, r88);
      }
      acc87.add(r88);
    }
    s82 = acc87.done();
  }
  const zf::S s93 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s92;
  {
    zf::Acc acc97(st);
    for (zf::Arcs it94(st, s93); it94.next();) {
      rt.tick();
      const zf::Label h95 = it94.label;
      const zf::S t96 = it94.target;
      zf::Key k99(1862680162);
      k99.add(2111960977);
      k99.add(h95);
      k99.add(t96);
      k99.add(a0);
      k99.add(b1);
      k99.add(b2);
      k99.add(b3);
      zf::S r98;
      if (!rt.look(k99, r98)) {
        const zf::Path hp100 = zf::Path::one(h95);
        const zf::Path p101 = zf::Path::cat(a0, hp100);
        const zf::S s102 = r7(rt, p101, t96, b1, b2, b3);
        r98 = s102;
        rt.keep(k99, r98);
      }
      acc97.add(r98);
    }
    s92 = acc97.done();
  }
  res81 = zf::mat(st, zf::uni(zf::base(s82), zf::base(s92)));
  rt.keep(k80, res81);
  return res81;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k103(-9);
  k103.add(a0);
  k103.add(a1);
  k103.add(b0);
  zf::S res104;
  if (rt.look(k103, res104)) return res104;
  const zf::S s106 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p112 = zf::Path::cat(a0, K[2]);
  zf::S s105;
  {
    zf::Acc acc110(st);
    for (zf::Arcs it107(st, s106); it107.next();) {
      rt.tick();
      const zf::Label h108 = it107.label;
      const zf::S t109 = it107.target;
      const zf::S s113 = r10(rt, p112, a1, t109);
      const zf::S r111 = s113;
      acc110.add(r111);
    }
    s105 = acc110.done();
  }
  const zf::S s115 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s114;
  {
    zf::Acc acc119(st);
    for (zf::Arcs it116(st, s115); it116.next();) {
      rt.tick();
      const zf::Label h117 = it116.label;
      const zf::S t118 = it116.target;
      const zf::Path hp121 = zf::Path::one(h117);
      const zf::Path p122 = zf::Path::cat(a0, hp121);
      const zf::S s123 = r8(rt, p122, a1, t118);
      const zf::S r120 = s123;
      acc119.add(r120);
    }
    s114 = acc119.done();
  }
  res104 = zf::mat(st, zf::uni(zf::base(s105), zf::base(s114)));
  rt.keep(k103, res104);
  return res104;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k124(-10);
  k124.add(a0);
  k124.add(b0);
  k124.add(b1);
  k124.add(b2);
  k124.add(b3);
  zf::S res125;
  if (rt.look(k124, res125)) return res125;
  const zf::S s127 = zf::mat(st, zf::single(st, a0));
  zf::S s126;
  {
    zf::S cur128 = s127;
    for (;;) {
      rt.tick();
      const zf::S s130 = r11(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::inter(zf::base(cur128), zf::base(b3)))));
      const zf::S nx129 = st.uni(cur128, zf::mat(st, zf::inter(zf::uni(zf::base(cur128), zf::base(s130)), zf::base(b3))));
      if (nx129 == cur128) break;
      cur128 = nx129;
    }
    s126 = cur128;
  }
  zf::S s131;
  {
    zf::S cur132 = s127;
    for (;;) {
      rt.tick();
      const zf::S s134 = r11(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::inter(zf::base(cur132), zf::base(b3)))));
      const zf::S nx133 = st.uni(cur132, zf::mat(st, zf::inter(zf::uni(zf::base(cur132), zf::base(s134)), zf::base(b3))));
      if (nx133 == cur132) break;
      cur132 = nx133;
    }
    s131 = cur132;
  }
  const zf::S s135 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s126), zf::base(s131))));
  const zf::S s136 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s131), zf::base(s126))));
  const zf::S s137 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s126)), zf::base(s131))));
  res125 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::sub(zf::inter(zf::base(s126), zf::base(s131)), zf::base(s127)), a0)), s135, s136, s137}));
  rt.keep(k124, res125);
  return res125;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k138(-11);
  k138.add(a0);
  k138.add(a1);
  k138.add(b0);
  zf::S res139;
  if (rt.look(k138, res139)) return res139;
  const zf::Path p140 = zf::Path::cat(a0, a1);
  res139 = zf::mat(st, zf::single(st, p140));
  rt.keep(k138, res139);
  return res139;
}
static zf::S r11(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k141(-12);
  k141.add(b0);
  zf::S res142;
  if (rt.look(k141, res142)) return res142;
  const zf::S s144 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s143;
  {
    zf::Acc acc148(st);
    for (zf::Arcs it145(st, s144); it145.next();) {
      rt.tick();
      const zf::Label h146 = it145.label;
      const zf::S t147 = it145.target;
      const zf::S r149 = t147;
      acc148.add(r149);
    }
    s143 = acc148.done();
  }
  const zf::S s151 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s150;
  {
    zf::Acc acc155(st);
    for (zf::Arcs it152(st, s151); it152.next();) {
      rt.tick();
      const zf::Label h153 = it152.label;
      const zf::S t154 = it152.target;
      const zf::S s157 = r11(rt, t154);
      const zf::S r156 = s157;
      acc155.add(r156);
    }
    s150 = acc155.done();
  }
  res142 = zf::mat(st, zf::uni(zf::base(s143), zf::base(s150)));
  rt.keep(k141, res142);
  return res142;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K[0]);
  const zf::S s2 = r0(rt, K[1], s1);
  const zf::S s3 = r1(rt, K[1], s1);
  const zf::S s4 = r2(rt, K[1], s2);
  const zf::S s5 = r3(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s3), zf::base(s4))));
  return s5;
}
}

static const zf::Program programs[] = {
  {"735f5181f4b137a609cd", &p0::run, 3, 1, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
