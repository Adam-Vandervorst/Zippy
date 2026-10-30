// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 6f22657f293197efc840
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "43.65.6c.6c.00"
//   K[1] = "00"
//   K[2] = ""
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 6 paths
//   L[2] = a literal, 7 paths
//   L[3] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k41(-1);
  k41.add(a0);
  k41.add(b0);
  k41.add(b1);
  zf::S res42;
  if (rt.look(k41, res42)) return res42;
  const zf::S s44 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p50 = zf::Path::cat(K[2], K[1]);
  zf::S s43;
  {
    zf::Acc acc48(st);
    for (zf::Arcs it45(st, s44); it45.next();) {
      rt.tick();
      const zf::Label h46 = it45.label;
      const zf::S t47 = it45.target;
      const zf::S s51 = r5(rt, p50, a0, t47, b1);
      const zf::S r49 = s51;
      acc48.add(r49);
    }
    s43 = acc48.done();
  }
  const zf::S s53 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s52;
  {
    zf::Acc acc57(st);
    for (zf::Arcs it54(st, s53); it54.next();) {
      rt.tick();
      const zf::Label h55 = it54.label;
      const zf::S t56 = it54.target;
      const zf::Path hp59 = zf::Path::one(h55);
      const zf::Path p60 = zf::Path::cat(K[2], hp59);
      const zf::S s61 = r6(rt, p60, a0, t56, b1);
      const zf::S r58 = s61;
      acc57.add(r58);
    }
    s52 = acc57.done();
  }
  res42 = zf::mat(st, zf::uni(zf::base(s43), zf::base(s52)));
  rt.keep(k41, res42);
  return res42;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k62(-2);
  k62.add(a0);
  k62.add(b0);
  k62.add(b1);
  zf::S res63;
  if (rt.look(k62, res63)) return res63;
  const zf::S s65 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p71 = zf::Path::cat(a0, K[1]);
  zf::S s64;
  {
    zf::Acc acc69(st);
    for (zf::Arcs it66(st, s65); it66.next();) {
      rt.tick();
      const zf::Label h67 = it66.label;
      const zf::S t68 = it66.target;
      const zf::S s72 = r0(rt, p71, t68, b1);
      const zf::S r70 = s72;
      acc69.add(r70);
    }
    s64 = acc69.done();
  }
  const zf::S s74 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s73;
  {
    zf::Acc acc78(st);
    for (zf::Arcs it75(st, s74); it75.next();) {
      rt.tick();
      const zf::Label h76 = it75.label;
      const zf::S t77 = it75.target;
      const zf::Path hp80 = zf::Path::one(h76);
      const zf::Path p81 = zf::Path::cat(a0, hp80);
      const zf::S s82 = r7(rt, p81, t77, b1);
      const zf::S r79 = s82;
      acc78.add(r79);
    }
    s73 = acc78.done();
  }
  res63 = zf::mat(st, zf::uni(zf::base(s64), zf::base(s73)));
  rt.keep(k62, res63);
  return res63;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k83(-3);
  k83.add(a0);
  k83.add(b0);
  zf::S res84;
  if (rt.look(k83, res84)) return res84;
  const zf::S s86 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p92 = zf::Path::cat(a0, K[1]);
  zf::S s85;
  {
    zf::Acc acc90(st);
    for (zf::Arcs it87(st, s86); it87.next();) {
      rt.tick();
      const zf::Label h88 = it87.label;
      const zf::S t89 = it87.target;
      const zf::S s93 = r8(rt, p92, t89);
      const zf::S r91 = s93;
      acc90.add(r91);
    }
    s85 = acc90.done();
  }
  const zf::S s95 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s94;
  {
    zf::Acc acc99(st);
    for (zf::Arcs it96(st, s95); it96.next();) {
      rt.tick();
      const zf::Label h97 = it96.label;
      const zf::S t98 = it96.target;
      const zf::Path hp101 = zf::Path::one(h97);
      const zf::Path p102 = zf::Path::cat(a0, hp101);
      const zf::S s103 = r9(rt, p102, t98);
      const zf::S r100 = s103;
      acc99.add(r100);
    }
    s94 = acc99.done();
  }
  res84 = zf::mat(st, zf::uni(zf::base(s85), zf::base(s94)));
  rt.keep(k83, res84);
  return res84;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k104(-4);
  k104.add(a0);
  k104.add(b0);
  k104.add(b1);
  zf::S res105;
  if (rt.look(k104, res105)) return res105;
  const zf::S s107 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p113 = zf::Path::cat(K[2], K[1]);
  zf::S s106;
  {
    zf::Acc acc111(st);
    for (zf::Arcs it108(st, s107); it108.next();) {
      rt.tick();
      const zf::Label h109 = it108.label;
      const zf::S t110 = it108.target;
      const zf::S s114 = r10(rt, p113, a0, t110, b1);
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
      const zf::Path p123 = zf::Path::cat(K[2], hp122);
      const zf::S s124 = r11(rt, p123, a0, t119, b1);
      const zf::S r121 = s124;
      acc120.add(r121);
    }
    s115 = acc120.done();
  }
  res105 = zf::mat(st, zf::uni(zf::base(s106), zf::base(s115)));
  rt.keep(k104, res105);
  return res105;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k125(-5);
  k125.add(a0);
  k125.add(b0);
  k125.add(b1);
  zf::S res126;
  if (rt.look(k125, res126)) return res126;
  const zf::S s128 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p134 = zf::Path::cat(a0, K[1]);
  zf::S s127;
  {
    zf::Acc acc132(st);
    for (zf::Arcs it129(st, s128); it129.next();) {
      rt.tick();
      const zf::Label h130 = it129.label;
      const zf::S t131 = it129.target;
      const zf::S s135 = r3(rt, p134, t131, b1);
      const zf::S r133 = s135;
      acc132.add(r133);
    }
    s127 = acc132.done();
  }
  const zf::S s137 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s136;
  {
    zf::Acc acc141(st);
    for (zf::Arcs it138(st, s137); it138.next();) {
      rt.tick();
      const zf::Label h139 = it138.label;
      const zf::S t140 = it138.target;
      const zf::Path hp143 = zf::Path::one(h139);
      const zf::Path p144 = zf::Path::cat(a0, hp143);
      const zf::S s145 = r12(rt, p144, t140, b1);
      const zf::S r142 = s145;
      acc141.add(r142);
    }
    s136 = acc141.done();
  }
  res126 = zf::mat(st, zf::uni(zf::base(s127), zf::base(s136)));
  rt.keep(k125, res126);
  return res126;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k146(-6);
  k146.add(a0);
  k146.add(a1);
  k146.add(b0);
  k146.add(b1);
  zf::S res147;
  if (rt.look(k146, res147)) return res147;
  const zf::S s149 = r13(rt, a1, a0);
  const zf::S s150 = st.unwrap(b1, K[0]);
  const zf::S s151 = zf::mat(st, zf::inter(zf::base(s149), zf::base(s150)));
  const zf::S s152 = st.range(s151, 2, 3);
  const zf::S s153 = zf::mat(st, zf::single(st, K[1]));
  const zf::S s154 = zf::mat(st, zf::res(st, zf::base(s152), zf::base(s153)));
  zf::S s148;
  {
    zf::Acc acc158(st);
    for (zf::Arcs it155(st, s154); it155.next();) {
      rt.tick();
      const zf::Label h156 = it155.label;
      const zf::S t157 = it155.target;
      const zf::S s160 = r14(rt, a1, a0, t157);
      const zf::S r159 = s160;
      acc158.add(r159);
    }
    s148 = acc158.done();
  }
  const zf::S s162 = zf::mat(st, zf::raf(st, zf::base(s152), zf::base(L[0])));
  zf::S s161;
  {
    zf::Acc acc166(st);
    for (zf::Arcs it163(st, s162); it163.next();) {
      rt.tick();
      const zf::Label h164 = it163.label;
      const zf::S t165 = it163.target;
      const zf::S s168 = r15(rt, a1, a0, t165);
      const zf::S r167 = s168;
      acc166.add(r167);
    }
    s161 = acc166.done();
  }
  const zf::S s170 = st.range(s151, 3, 4);
  const zf::S s171 = zf::mat(st, zf::res(st, zf::base(s170), zf::base(s153)));
  zf::S s169;
  {
    zf::Acc acc175(st);
    for (zf::Arcs it172(st, s171); it172.next();) {
      rt.tick();
      const zf::Label h173 = it172.label;
      const zf::S t174 = it172.target;
      const zf::S s177 = r14(rt, a1, a0, t174);
      const zf::S r176 = s177;
      acc175.add(r176);
    }
    s169 = acc175.done();
  }
  const zf::S s179 = zf::mat(st, zf::raf(st, zf::base(s170), zf::base(L[0])));
  zf::S s178;
  {
    zf::Acc acc183(st);
    for (zf::Arcs it180(st, s179); it180.next();) {
      rt.tick();
      const zf::Label h181 = it180.label;
      const zf::S t182 = it180.target;
      const zf::S s185 = r15(rt, a1, a0, t182);
      const zf::S r184 = s185;
      acc183.add(r184);
    }
    s178 = acc183.done();
  }
  res147 = zf::mat(st, zf::sub(zf::uni(zf::base(s148), zf::base(s161)), zf::uni(zf::base(s169), zf::base(s178))));
  rt.keep(k146, res147);
  return res147;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k186(-7);
  k186.add(a0);
  k186.add(a1);
  k186.add(b0);
  k186.add(b1);
  zf::S res187;
  if (rt.look(k186, res187)) return res187;
  const zf::S s189 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p195 = zf::Path::cat(a0, K[1]);
  zf::S s188;
  {
    zf::Acc acc193(st);
    for (zf::Arcs it190(st, s189); it190.next();) {
      rt.tick();
      const zf::Label h191 = it190.label;
      const zf::S t192 = it190.target;
      const zf::S s196 = r5(rt, p195, a1, t192, b1);
      const zf::S r194 = s196;
      acc193.add(r194);
    }
    s188 = acc193.done();
  }
  const zf::S s198 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s197;
  {
    zf::Acc acc202(st);
    for (zf::Arcs it199(st, s198); it199.next();) {
      rt.tick();
      const zf::Label h200 = it199.label;
      const zf::S t201 = it199.target;
      const zf::Path hp204 = zf::Path::one(h200);
      const zf::Path p205 = zf::Path::cat(a0, hp204);
      const zf::S s206 = r16(rt, p205, a1, t201, b1);
      const zf::S r203 = s206;
      acc202.add(r203);
    }
    s197 = acc202.done();
  }
  res187 = zf::mat(st, zf::uni(zf::base(s188), zf::base(s197)));
  rt.keep(k186, res187);
  return res187;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k207(-8);
  k207.add(a0);
  k207.add(b0);
  k207.add(b1);
  zf::S res208;
  if (rt.look(k207, res208)) return res208;
  const zf::S s210 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p216 = zf::Path::cat(a0, K[1]);
  zf::S s209;
  {
    zf::Acc acc214(st);
    for (zf::Arcs it211(st, s210); it211.next();) {
      rt.tick();
      const zf::Label h212 = it211.label;
      const zf::S t213 = it211.target;
      const zf::S s217 = r0(rt, p216, t213, b1);
      const zf::S r215 = s217;
      acc214.add(r215);
    }
    s209 = acc214.done();
  }
  const zf::S s219 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s218;
  {
    zf::Acc acc223(st);
    for (zf::Arcs it220(st, s219); it220.next();) {
      rt.tick();
      const zf::Label h221 = it220.label;
      const zf::S t222 = it220.target;
      const zf::Path hp225 = zf::Path::one(h221);
      const zf::Path p226 = zf::Path::cat(a0, hp225);
      const zf::S s227 = r17(rt, p226, t222, b1);
      const zf::S r224 = s227;
      acc223.add(r224);
    }
    s218 = acc223.done();
  }
  res208 = zf::mat(st, zf::uni(zf::base(s209), zf::base(s218)));
  rt.keep(k207, res208);
  return res208;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k228(-9);
  k228.add(a0);
  k228.add(b0);
  zf::S res229;
  if (rt.look(k228, res229)) return res229;
  const zf::S s230 = r18(rt, K[2], a0, b0);
  res229 = s230;
  rt.keep(k228, res229);
  return res229;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k231(-10);
  k231.add(a0);
  k231.add(b0);
  zf::S res232;
  if (rt.look(k231, res232)) return res232;
  const zf::S s234 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p240 = zf::Path::cat(a0, K[1]);
  zf::S s233;
  {
    zf::Acc acc238(st);
    for (zf::Arcs it235(st, s234); it235.next();) {
      rt.tick();
      const zf::Label h236 = it235.label;
      const zf::S t237 = it235.target;
      const zf::S s241 = r8(rt, p240, t237);
      const zf::S r239 = s241;
      acc238.add(r239);
    }
    s233 = acc238.done();
  }
  const zf::S s243 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s242;
  {
    zf::Acc acc247(st);
    for (zf::Arcs it244(st, s243); it244.next();) {
      rt.tick();
      const zf::Label h245 = it244.label;
      const zf::S t246 = it244.target;
      const zf::Path hp249 = zf::Path::one(h245);
      const zf::Path p250 = zf::Path::cat(a0, hp249);
      const zf::S s251 = r19(rt, p250, t246);
      const zf::S r248 = s251;
      acc247.add(r248);
    }
    s242 = acc247.done();
  }
  res232 = zf::mat(st, zf::uni(zf::base(s233), zf::base(s242)));
  rt.keep(k231, res232);
  return res232;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k252(-11);
  k252.add(a0);
  k252.add(a1);
  k252.add(b0);
  k252.add(b1);
  zf::S res253;
  if (rt.look(k252, res253)) return res253;
  const zf::S s255 = r13(rt, a1, a0);
  const zf::S s256 = st.unwrap(b1, K[0]);
  const zf::S s257 = zf::mat(st, zf::inter(zf::base(s255), zf::base(s256)));
  const zf::S s258 = st.range(s257, 3, 4);
  const zf::S s259 = zf::mat(st, zf::single(st, K[1]));
  const zf::S s260 = zf::mat(st, zf::res(st, zf::base(s258), zf::base(s259)));
  zf::S s254;
  {
    zf::Acc acc264(st);
    for (zf::Arcs it261(st, s260); it261.next();) {
      rt.tick();
      const zf::Label h262 = it261.label;
      const zf::S t263 = it261.target;
      const zf::S s266 = r14(rt, a1, a0, t263);
      const zf::S r265 = s266;
      acc264.add(r265);
    }
    s254 = acc264.done();
  }
  const zf::S s268 = zf::mat(st, zf::raf(st, zf::base(s258), zf::base(L[0])));
  zf::S s267;
  {
    zf::Acc acc272(st);
    for (zf::Arcs it269(st, s268); it269.next();) {
      rt.tick();
      const zf::Label h270 = it269.label;
      const zf::S t271 = it269.target;
      const zf::S s274 = r15(rt, a1, a0, t271);
      const zf::S r273 = s274;
      acc272.add(r273);
    }
    s267 = acc272.done();
  }
  const zf::S s276 = st.range(s257, 4, 5);
  const zf::S s277 = zf::mat(st, zf::res(st, zf::base(s276), zf::base(s259)));
  zf::S s275;
  {
    zf::Acc acc281(st);
    for (zf::Arcs it278(st, s277); it278.next();) {
      rt.tick();
      const zf::Label h279 = it278.label;
      const zf::S t280 = it278.target;
      const zf::S s283 = r14(rt, a1, a0, t280);
      const zf::S r282 = s283;
      acc281.add(r282);
    }
    s275 = acc281.done();
  }
  const zf::S s285 = zf::mat(st, zf::raf(st, zf::base(s276), zf::base(L[0])));
  zf::S s284;
  {
    zf::Acc acc289(st);
    for (zf::Arcs it286(st, s285); it286.next();) {
      rt.tick();
      const zf::Label h287 = it286.label;
      const zf::S t288 = it286.target;
      const zf::S s291 = r15(rt, a1, a0, t288);
      const zf::S r290 = s291;
      acc289.add(r290);
    }
    s284 = acc289.done();
  }
  res253 = zf::mat(st, zf::sub(zf::uni(zf::base(s254), zf::base(s267)), zf::uni(zf::base(s275), zf::base(s284))));
  rt.keep(k252, res253);
  return res253;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k292(-12);
  k292.add(a0);
  k292.add(a1);
  k292.add(b0);
  k292.add(b1);
  zf::S res293;
  if (rt.look(k292, res293)) return res293;
  const zf::S s295 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p301 = zf::Path::cat(a0, K[1]);
  zf::S s294;
  {
    zf::Acc acc299(st);
    for (zf::Arcs it296(st, s295); it296.next();) {
      rt.tick();
      const zf::Label h297 = it296.label;
      const zf::S t298 = it296.target;
      const zf::S s302 = r10(rt, p301, a1, t298, b1);
      const zf::S r300 = s302;
      acc299.add(r300);
    }
    s294 = acc299.done();
  }
  const zf::S s304 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s303;
  {
    zf::Acc acc308(st);
    for (zf::Arcs it305(st, s304); it305.next();) {
      rt.tick();
      const zf::Label h306 = it305.label;
      const zf::S t307 = it305.target;
      const zf::Path hp310 = zf::Path::one(h306);
      const zf::Path p311 = zf::Path::cat(a0, hp310);
      const zf::S s312 = r20(rt, p311, a1, t307, b1);
      const zf::S r309 = s312;
      acc308.add(r309);
    }
    s303 = acc308.done();
  }
  res293 = zf::mat(st, zf::uni(zf::base(s294), zf::base(s303)));
  rt.keep(k292, res293);
  return res293;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k313(-13);
  k313.add(a0);
  k313.add(b0);
  k313.add(b1);
  zf::S res314;
  if (rt.look(k313, res314)) return res314;
  const zf::S s316 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p322 = zf::Path::cat(a0, K[1]);
  zf::S s315;
  {
    zf::Acc acc320(st);
    for (zf::Arcs it317(st, s316); it317.next();) {
      rt.tick();
      const zf::Label h318 = it317.label;
      const zf::S t319 = it317.target;
      const zf::S s323 = r3(rt, p322, t319, b1);
      const zf::S r321 = s323;
      acc320.add(r321);
    }
    s315 = acc320.done();
  }
  const zf::S s325 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s324;
  {
    zf::Acc acc329(st);
    for (zf::Arcs it326(st, s325); it326.next();) {
      rt.tick();
      const zf::Label h327 = it326.label;
      const zf::S t328 = it326.target;
      const zf::Path hp331 = zf::Path::one(h327);
      const zf::Path p332 = zf::Path::cat(a0, hp331);
      const zf::S s333 = r21(rt, p332, t328, b1);
      const zf::S r330 = s333;
      acc329.add(r330);
    }
    s324 = acc329.done();
  }
  res314 = zf::mat(st, zf::uni(zf::base(s315), zf::base(s324)));
  rt.keep(k313, res314);
  return res314;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k334(-14);
  k334.add(a0);
  k334.add(a1);
  zf::S res335;
  if (rt.look(k334, res335)) return res335;
  const zf::S s336 = st.unwrap(L[1], a0);
  const zf::S s337 = st.unwrap(L[1], a1);
  const zf::S s338 = st.unwrap(L[2], a1);
  const zf::S s339 = st.unwrap(L[3], a1);
  const zf::S s340 = st.unwrap(L[2], a0);
  const zf::S s341 = st.unwrap(L[3], a0);
  res335 = zf::mat(st, zf::sub(zf::union_of({zf::mat(st, zf::cat(zf::base(s336), s337)), zf::mat(st, zf::cat(zf::base(s336), s338)), zf::mat(st, zf::cat(zf::base(s336), s339)), zf::mat(st, zf::cat(zf::base(s340), s337)), zf::mat(st, zf::cat(zf::base(s340), s338)), zf::mat(st, zf::cat(zf::base(s340), s339)), zf::mat(st, zf::cat(zf::base(s341), s337)), zf::mat(st, zf::cat(zf::base(s341), s338)), zf::mat(st, zf::cat(zf::base(s341), s339))}), zf::wrap(zf::single(st, a1), a0)));
  rt.keep(k334, res335);
  return res335;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k342(-15);
  k342.add(a0);
  k342.add(a1);
  k342.add(b0);
  zf::S res343;
  if (rt.look(k342, res343)) return res343;
  const zf::Path p344 = zf::Path::cat(a0, a1);
  res343 = zf::mat(st, zf::single(st, p344));
  rt.keep(k342, res343);
  return res343;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k345(-16);
  k345.add(a0);
  k345.add(a1);
  k345.add(b0);
  zf::S res346;
  if (rt.look(k345, res346)) return res346;
  const zf::S s348 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s347;
  {
    zf::Acc acc352(st);
    for (zf::Arcs it349(st, s348); it349.next();) {
      rt.tick();
      const zf::Label h350 = it349.label;
      const zf::S t351 = it349.target;
      const zf::S s354 = r14(rt, a0, a1, t351);
      const zf::S r353 = s354;
      acc352.add(r353);
    }
    s347 = acc352.done();
  }
  const zf::S s356 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s355;
  {
    zf::Acc acc360(st);
    for (zf::Arcs it357(st, s356); it357.next();) {
      rt.tick();
      const zf::Label h358 = it357.label;
      const zf::S t359 = it357.target;
      const zf::S s362 = r22(rt, a0, a1, t359);
      const zf::S r361 = s362;
      acc360.add(r361);
    }
    s355 = acc360.done();
  }
  res346 = zf::mat(st, zf::uni(zf::base(s347), zf::base(s355)));
  rt.keep(k345, res346);
  return res346;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k363(-17);
  k363.add(a0);
  k363.add(a1);
  k363.add(b0);
  k363.add(b1);
  zf::S res364;
  if (rt.look(k363, res364)) return res364;
  const zf::S s366 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p372 = zf::Path::cat(a0, K[1]);
  zf::S s365;
  {
    zf::Acc acc370(st);
    for (zf::Arcs it367(st, s366); it367.next();) {
      rt.tick();
      const zf::Label h368 = it367.label;
      const zf::S t369 = it367.target;
      const zf::S s373 = r5(rt, p372, a1, t369, b1);
      const zf::S r371 = s373;
      acc370.add(r371);
    }
    s365 = acc370.done();
  }
  const zf::S s375 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s374;
  {
    zf::Acc acc379(st);
    for (zf::Arcs it376(st, s375); it376.next();) {
      rt.tick();
      const zf::Label h377 = it376.label;
      const zf::S t378 = it376.target;
      const zf::Path hp381 = zf::Path::one(h377);
      const zf::Path p382 = zf::Path::cat(a0, hp381);
      const zf::S s383 = r23(rt, p382, a1, t378, b1);
      const zf::S r380 = s383;
      acc379.add(r380);
    }
    s374 = acc379.done();
  }
  res364 = zf::mat(st, zf::uni(zf::base(s365), zf::base(s374)));
  rt.keep(k363, res364);
  return res364;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k384(-18);
  k384.add(a0);
  k384.add(b0);
  k384.add(b1);
  zf::S res385;
  if (rt.look(k384, res385)) return res385;
  const zf::S s387 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p393 = zf::Path::cat(a0, K[1]);
  zf::S s386;
  {
    zf::Acc acc391(st);
    for (zf::Arcs it388(st, s387); it388.next();) {
      rt.tick();
      const zf::Label h389 = it388.label;
      const zf::S t390 = it388.target;
      const zf::S s394 = r0(rt, p393, t390, b1);
      const zf::S r392 = s394;
      acc391.add(r392);
    }
    s386 = acc391.done();
  }
  const zf::S s396 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s395;
  {
    zf::Acc acc400(st);
    for (zf::Arcs it397(st, s396); it397.next();) {
      rt.tick();
      const zf::Label h398 = it397.label;
      const zf::S t399 = it397.target;
      const zf::Path hp402 = zf::Path::one(h398);
      const zf::Path p403 = zf::Path::cat(a0, hp402);
      const zf::S s404 = r24(rt, p403, t399, b1);
      const zf::S r401 = s404;
      acc400.add(r401);
    }
    s395 = acc400.done();
  }
  res385 = zf::mat(st, zf::uni(zf::base(s386), zf::base(s395)));
  rt.keep(k384, res385);
  return res385;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k405(-19);
  k405.add(a0);
  k405.add(a1);
  k405.add(b0);
  zf::S res406;
  if (rt.look(k405, res406)) return res406;
  const zf::S s408 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p414 = zf::Path::cat(a0, K[1]);
  zf::S s407;
  {
    zf::Acc acc412(st);
    for (zf::Arcs it409(st, s408); it409.next();) {
      rt.tick();
      const zf::Label h410 = it409.label;
      const zf::S t411 = it409.target;
      const zf::S s415 = r25(rt, p414, a1, t411);
      const zf::S r413 = s415;
      acc412.add(r413);
    }
    s407 = acc412.done();
  }
  const zf::S s417 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s416;
  {
    zf::Acc acc421(st);
    for (zf::Arcs it418(st, s417); it418.next();) {
      rt.tick();
      const zf::Label h419 = it418.label;
      const zf::S t420 = it418.target;
      const zf::Path hp423 = zf::Path::one(h419);
      const zf::Path p424 = zf::Path::cat(a0, hp423);
      const zf::S s425 = r26(rt, p424, a1, t420);
      const zf::S r422 = s425;
      acc421.add(r422);
    }
    s416 = acc421.done();
  }
  res406 = zf::mat(st, zf::uni(zf::base(s407), zf::base(s416)));
  rt.keep(k405, res406);
  return res406;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k426(-20);
  k426.add(a0);
  k426.add(b0);
  zf::S res427;
  if (rt.look(k426, res427)) return res427;
  const zf::S s429 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p435 = zf::Path::cat(a0, K[1]);
  zf::S s428;
  {
    zf::Acc acc433(st);
    for (zf::Arcs it430(st, s429); it430.next();) {
      rt.tick();
      const zf::Label h431 = it430.label;
      const zf::S t432 = it430.target;
      const zf::S s436 = r8(rt, p435, t432);
      const zf::S r434 = s436;
      acc433.add(r434);
    }
    s428 = acc433.done();
  }
  const zf::S s438 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s437;
  {
    zf::Acc acc442(st);
    for (zf::Arcs it439(st, s438); it439.next();) {
      rt.tick();
      const zf::Label h440 = it439.label;
      const zf::S t441 = it439.target;
      const zf::Path hp444 = zf::Path::one(h440);
      const zf::Path p445 = zf::Path::cat(a0, hp444);
      const zf::S s446 = r27(rt, p445, t441);
      const zf::S r443 = s446;
      acc442.add(r443);
    }
    s437 = acc442.done();
  }
  res427 = zf::mat(st, zf::uni(zf::base(s428), zf::base(s437)));
  rt.keep(k426, res427);
  return res427;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k447(-21);
  k447.add(a0);
  k447.add(a1);
  k447.add(b0);
  k447.add(b1);
  zf::S res448;
  if (rt.look(k447, res448)) return res448;
  const zf::S s450 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p456 = zf::Path::cat(a0, K[1]);
  zf::S s449;
  {
    zf::Acc acc454(st);
    for (zf::Arcs it451(st, s450); it451.next();) {
      rt.tick();
      const zf::Label h452 = it451.label;
      const zf::S t453 = it451.target;
      const zf::S s457 = r10(rt, p456, a1, t453, b1);
      const zf::S r455 = s457;
      acc454.add(r455);
    }
    s449 = acc454.done();
  }
  const zf::S s459 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s458;
  {
    zf::Acc acc463(st);
    for (zf::Arcs it460(st, s459); it460.next();) {
      rt.tick();
      const zf::Label h461 = it460.label;
      const zf::S t462 = it460.target;
      const zf::Path hp465 = zf::Path::one(h461);
      const zf::Path p466 = zf::Path::cat(a0, hp465);
      const zf::S s467 = r28(rt, p466, a1, t462, b1);
      const zf::S r464 = s467;
      acc463.add(r464);
    }
    s458 = acc463.done();
  }
  res448 = zf::mat(st, zf::uni(zf::base(s449), zf::base(s458)));
  rt.keep(k447, res448);
  return res448;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k468(-22);
  k468.add(a0);
  k468.add(b0);
  k468.add(b1);
  zf::S res469;
  if (rt.look(k468, res469)) return res469;
  const zf::S s471 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p477 = zf::Path::cat(a0, K[1]);
  zf::S s470;
  {
    zf::Acc acc475(st);
    for (zf::Arcs it472(st, s471); it472.next();) {
      rt.tick();
      const zf::Label h473 = it472.label;
      const zf::S t474 = it472.target;
      const zf::S s478 = r3(rt, p477, t474, b1);
      const zf::S r476 = s478;
      acc475.add(r476);
    }
    s470 = acc475.done();
  }
  const zf::S s480 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s479;
  {
    zf::Acc acc484(st);
    for (zf::Arcs it481(st, s480); it481.next();) {
      rt.tick();
      const zf::Label h482 = it481.label;
      const zf::S t483 = it481.target;
      const zf::Path hp486 = zf::Path::one(h482);
      const zf::Path p487 = zf::Path::cat(a0, hp486);
      const zf::S s488 = r29(rt, p487, t483, b1);
      const zf::S r485 = s488;
      acc484.add(r485);
    }
    s479 = acc484.done();
  }
  res469 = zf::mat(st, zf::uni(zf::base(s470), zf::base(s479)));
  rt.keep(k468, res469);
  return res469;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k489(-23);
  k489.add(a0);
  k489.add(a1);
  k489.add(b0);
  zf::S res490;
  if (rt.look(k489, res490)) return res490;
  const zf::S s492 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s491;
  {
    zf::Acc acc496(st);
    for (zf::Arcs it493(st, s492); it493.next();) {
      rt.tick();
      const zf::Label h494 = it493.label;
      const zf::S t495 = it493.target;
      const zf::S s498 = r14(rt, a0, a1, t495);
      const zf::S r497 = s498;
      acc496.add(r497);
    }
    s491 = acc496.done();
  }
  const zf::S s500 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s499;
  {
    zf::Acc acc504(st);
    for (zf::Arcs it501(st, s500); it501.next();) {
      rt.tick();
      const zf::Label h502 = it501.label;
      const zf::S t503 = it501.target;
      const zf::S s506 = r30(rt, a0, a1, t503);
      const zf::S r505 = s506;
      acc504.add(r505);
    }
    s499 = acc504.done();
  }
  res490 = zf::mat(st, zf::uni(zf::base(s491), zf::base(s499)));
  rt.keep(k489, res490);
  return res490;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k507(-24);
  k507.add(a0);
  k507.add(a1);
  k507.add(b0);
  k507.add(b1);
  zf::S res508;
  if (rt.look(k507, res508)) return res508;
  const zf::S s510 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p516 = zf::Path::cat(a0, K[1]);
  zf::S s509;
  {
    zf::Acc acc514(st);
    for (zf::Arcs it511(st, s510); it511.next();) {
      rt.tick();
      const zf::Label h512 = it511.label;
      const zf::S t513 = it511.target;
      const zf::S s517 = r5(rt, p516, a1, t513, b1);
      const zf::S r515 = s517;
      acc514.add(r515);
    }
    s509 = acc514.done();
  }
  const zf::S s519 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s518;
  {
    zf::Acc acc523(st);
    for (zf::Arcs it520(st, s519); it520.next();) {
      rt.tick();
      const zf::Label h521 = it520.label;
      const zf::S t522 = it520.target;
      const zf::Path hp525 = zf::Path::one(h521);
      const zf::Path p526 = zf::Path::cat(a0, hp525);
      const zf::S s527 = r31(rt, p526, a1, t522, b1);
      const zf::S r524 = s527;
      acc523.add(r524);
    }
    s518 = acc523.done();
  }
  res508 = zf::mat(st, zf::uni(zf::base(s509), zf::base(s518)));
  rt.keep(k507, res508);
  return res508;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k528(-25);
  k528.add(a0);
  k528.add(b0);
  k528.add(b1);
  zf::S res529;
  if (rt.look(k528, res529)) return res529;
  const zf::S s531 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p537 = zf::Path::cat(a0, K[1]);
  zf::S s530;
  {
    zf::Acc acc535(st);
    for (zf::Arcs it532(st, s531); it532.next();) {
      rt.tick();
      const zf::Label h533 = it532.label;
      const zf::S t534 = it532.target;
      const zf::S s538 = r0(rt, p537, t534, b1);
      const zf::S r536 = s538;
      acc535.add(r536);
    }
    s530 = acc535.done();
  }
  res529 = s530;
  rt.keep(k528, res529);
  return res529;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k539(-26);
  k539.add(a0);
  k539.add(a1);
  k539.add(b0);
  zf::S res540;
  if (rt.look(k539, res540)) return res540;
  const zf::S s541 = r13(rt, a1, a0);
  res540 = s541;
  rt.keep(k539, res540);
  return res540;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k542(-27);
  k542.add(a0);
  k542.add(a1);
  k542.add(b0);
  zf::S res543;
  if (rt.look(k542, res543)) return res543;
  const zf::S s545 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p551 = zf::Path::cat(a0, K[1]);
  zf::S s544;
  {
    zf::Acc acc549(st);
    for (zf::Arcs it546(st, s545); it546.next();) {
      rt.tick();
      const zf::Label h547 = it546.label;
      const zf::S t548 = it546.target;
      const zf::S s552 = r25(rt, p551, a1, t548);
      const zf::S r550 = s552;
      acc549.add(r550);
    }
    s544 = acc549.done();
  }
  const zf::S s554 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s553;
  {
    zf::Acc acc558(st);
    for (zf::Arcs it555(st, s554); it555.next();) {
      rt.tick();
      const zf::Label h556 = it555.label;
      const zf::S t557 = it555.target;
      const zf::Path hp560 = zf::Path::one(h556);
      const zf::Path p561 = zf::Path::cat(a0, hp560);
      const zf::S s562 = r32(rt, p561, a1, t557);
      const zf::S r559 = s562;
      acc558.add(r559);
    }
    s553 = acc558.done();
  }
  res543 = zf::mat(st, zf::uni(zf::base(s544), zf::base(s553)));
  rt.keep(k542, res543);
  return res543;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k563(-28);
  k563.add(a0);
  k563.add(b0);
  zf::S res564;
  if (rt.look(k563, res564)) return res564;
  const zf::S s566 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p572 = zf::Path::cat(a0, K[1]);
  zf::S s565;
  {
    zf::Acc acc570(st);
    for (zf::Arcs it567(st, s566); it567.next();) {
      rt.tick();
      const zf::Label h568 = it567.label;
      const zf::S t569 = it567.target;
      const zf::S s573 = r8(rt, p572, t569);
      const zf::S r571 = s573;
      acc570.add(r571);
    }
    s565 = acc570.done();
  }
  const zf::S s575 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s574;
  {
    zf::Acc acc579(st);
    for (zf::Arcs it576(st, s575); it576.next();) {
      rt.tick();
      const zf::Label h577 = it576.label;
      const zf::S t578 = it576.target;
      const zf::Path hp581 = zf::Path::one(h577);
      const zf::Path p582 = zf::Path::cat(a0, hp581);
      const zf::S s583 = r33(rt, p582, t578);
      const zf::S r580 = s583;
      acc579.add(r580);
    }
    s574 = acc579.done();
  }
  res564 = zf::mat(st, zf::uni(zf::base(s565), zf::base(s574)));
  rt.keep(k563, res564);
  return res564;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k584(-29);
  k584.add(a0);
  k584.add(a1);
  k584.add(b0);
  k584.add(b1);
  zf::S res585;
  if (rt.look(k584, res585)) return res585;
  const zf::S s587 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p593 = zf::Path::cat(a0, K[1]);
  zf::S s586;
  {
    zf::Acc acc591(st);
    for (zf::Arcs it588(st, s587); it588.next();) {
      rt.tick();
      const zf::Label h589 = it588.label;
      const zf::S t590 = it588.target;
      const zf::S s594 = r10(rt, p593, a1, t590, b1);
      const zf::S r592 = s594;
      acc591.add(r592);
    }
    s586 = acc591.done();
  }
  const zf::S s596 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s595;
  {
    zf::Acc acc600(st);
    for (zf::Arcs it597(st, s596); it597.next();) {
      rt.tick();
      const zf::Label h598 = it597.label;
      const zf::S t599 = it597.target;
      const zf::Path hp602 = zf::Path::one(h598);
      const zf::Path p603 = zf::Path::cat(a0, hp602);
      const zf::S s604 = r34(rt, p603, a1, t599, b1);
      const zf::S r601 = s604;
      acc600.add(r601);
    }
    s595 = acc600.done();
  }
  res585 = zf::mat(st, zf::uni(zf::base(s586), zf::base(s595)));
  rt.keep(k584, res585);
  return res585;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k605(-30);
  k605.add(a0);
  k605.add(b0);
  k605.add(b1);
  zf::S res606;
  if (rt.look(k605, res606)) return res606;
  const zf::S s608 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p614 = zf::Path::cat(a0, K[1]);
  zf::S s607;
  {
    zf::Acc acc612(st);
    for (zf::Arcs it609(st, s608); it609.next();) {
      rt.tick();
      const zf::Label h610 = it609.label;
      const zf::S t611 = it609.target;
      const zf::S s615 = r3(rt, p614, t611, b1);
      const zf::S r613 = s615;
      acc612.add(r613);
    }
    s607 = acc612.done();
  }
  res606 = s607;
  rt.keep(k605, res606);
  return res606;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k616(-31);
  k616.add(a0);
  k616.add(a1);
  k616.add(b0);
  zf::S res617;
  if (rt.look(k616, res617)) return res617;
  const zf::S s619 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s618;
  {
    zf::Acc acc623(st);
    for (zf::Arcs it620(st, s619); it620.next();) {
      rt.tick();
      const zf::Label h621 = it620.label;
      const zf::S t622 = it620.target;
      const zf::S s625 = r14(rt, a0, a1, t622);
      const zf::S r624 = s625;
      acc623.add(r624);
    }
    s618 = acc623.done();
  }
  const zf::S s627 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s626;
  {
    zf::Acc acc631(st);
    for (zf::Arcs it628(st, s627); it628.next();) {
      rt.tick();
      const zf::Label h629 = it628.label;
      const zf::S t630 = it628.target;
      const zf::S s633 = r35(rt, a0, a1, t630);
      const zf::S r632 = s633;
      acc631.add(r632);
    }
    s626 = acc631.done();
  }
  res617 = zf::mat(st, zf::uni(zf::base(s618), zf::base(s626)));
  rt.keep(k616, res617);
  return res617;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k634(-32);
  k634.add(a0);
  k634.add(a1);
  k634.add(b0);
  k634.add(b1);
  zf::S res635;
  if (rt.look(k634, res635)) return res635;
  const zf::S s637 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p643 = zf::Path::cat(a0, K[1]);
  zf::S s636;
  {
    zf::Acc acc641(st);
    for (zf::Arcs it638(st, s637); it638.next();) {
      rt.tick();
      const zf::Label h639 = it638.label;
      const zf::S t640 = it638.target;
      const zf::S s644 = r5(rt, p643, a1, t640, b1);
      const zf::S r642 = s644;
      acc641.add(r642);
    }
    s636 = acc641.done();
  }
  res635 = s636;
  rt.keep(k634, res635);
  return res635;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k645(-33);
  k645.add(a0);
  k645.add(a1);
  k645.add(b0);
  zf::S res646;
  if (rt.look(k645, res646)) return res646;
  const zf::S s648 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p654 = zf::Path::cat(a0, K[1]);
  zf::S s647;
  {
    zf::Acc acc652(st);
    for (zf::Arcs it649(st, s648); it649.next();) {
      rt.tick();
      const zf::Label h650 = it649.label;
      const zf::S t651 = it649.target;
      const zf::S s655 = r25(rt, p654, a1, t651);
      const zf::S r653 = s655;
      acc652.add(r653);
    }
    s647 = acc652.done();
  }
  const zf::S s657 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s656;
  {
    zf::Acc acc661(st);
    for (zf::Arcs it658(st, s657); it658.next();) {
      rt.tick();
      const zf::Label h659 = it658.label;
      const zf::S t660 = it658.target;
      const zf::Path hp663 = zf::Path::one(h659);
      const zf::Path p664 = zf::Path::cat(a0, hp663);
      const zf::S s665 = r36(rt, p664, a1, t660);
      const zf::S r662 = s665;
      acc661.add(r662);
    }
    s656 = acc661.done();
  }
  res646 = zf::mat(st, zf::uni(zf::base(s647), zf::base(s656)));
  rt.keep(k645, res646);
  return res646;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k666(-34);
  k666.add(a0);
  k666.add(b0);
  zf::S res667;
  if (rt.look(k666, res667)) return res667;
  const zf::S s669 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p675 = zf::Path::cat(a0, K[1]);
  zf::S s668;
  {
    zf::Acc acc673(st);
    for (zf::Arcs it670(st, s669); it670.next();) {
      rt.tick();
      const zf::Label h671 = it670.label;
      const zf::S t672 = it670.target;
      const zf::S s676 = r8(rt, p675, t672);
      const zf::S r674 = s676;
      acc673.add(r674);
    }
    s668 = acc673.done();
  }
  res667 = s668;
  rt.keep(k666, res667);
  return res667;
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k677(-35);
  k677.add(a0);
  k677.add(a1);
  k677.add(b0);
  k677.add(b1);
  zf::S res678;
  if (rt.look(k677, res678)) return res678;
  const zf::S s680 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p686 = zf::Path::cat(a0, K[1]);
  zf::S s679;
  {
    zf::Acc acc684(st);
    for (zf::Arcs it681(st, s680); it681.next();) {
      rt.tick();
      const zf::Label h682 = it681.label;
      const zf::S t683 = it681.target;
      const zf::S s687 = r10(rt, p686, a1, t683, b1);
      const zf::S r685 = s687;
      acc684.add(r685);
    }
    s679 = acc684.done();
  }
  res678 = s679;
  rt.keep(k677, res678);
  return res678;
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k688(-36);
  k688.add(a0);
  k688.add(a1);
  k688.add(b0);
  zf::S res689;
  if (rt.look(k688, res689)) return res689;
  const zf::S s691 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s690;
  {
    zf::Acc acc695(st);
    for (zf::Arcs it692(st, s691); it692.next();) {
      rt.tick();
      const zf::Label h693 = it692.label;
      const zf::S t694 = it692.target;
      const zf::S s697 = r14(rt, a0, a1, t694);
      const zf::S r696 = s697;
      acc695.add(r696);
    }
    s690 = acc695.done();
  }
  res689 = s690;
  rt.keep(k688, res689);
  return res689;
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k698(-37);
  k698.add(a0);
  k698.add(a1);
  k698.add(b0);
  zf::S res699;
  if (rt.look(k698, res699)) return res699;
  const zf::S s701 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p707 = zf::Path::cat(a0, K[1]);
  zf::S s700;
  {
    zf::Acc acc705(st);
    for (zf::Arcs it702(st, s701); it702.next();) {
      rt.tick();
      const zf::Label h703 = it702.label;
      const zf::S t704 = it702.target;
      const zf::S s708 = r25(rt, p707, a1, t704);
      const zf::S r706 = s708;
      acc705.add(r706);
    }
    s700 = acc705.done();
  }
  const zf::S s710 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s709;
  {
    zf::Acc acc714(st);
    for (zf::Arcs it711(st, s710); it711.next();) {
      rt.tick();
      const zf::Label h712 = it711.label;
      const zf::S t713 = it711.target;
      const zf::Path hp716 = zf::Path::one(h712);
      const zf::Path p717 = zf::Path::cat(a0, hp716);
      const zf::S s718 = r37(rt, p717, a1, t713);
      const zf::S r715 = s718;
      acc714.add(r715);
    }
    s709 = acc714.done();
  }
  res699 = zf::mat(st, zf::uni(zf::base(s700), zf::base(s709)));
  rt.keep(k698, res699);
  return res699;
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k719(-38);
  k719.add(a0);
  k719.add(a1);
  k719.add(b0);
  zf::S res720;
  if (rt.look(k719, res720)) return res720;
  const zf::S s722 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p728 = zf::Path::cat(a0, K[1]);
  zf::S s721;
  {
    zf::Acc acc726(st);
    for (zf::Arcs it723(st, s722); it723.next();) {
      rt.tick();
      const zf::Label h724 = it723.label;
      const zf::S t725 = it723.target;
      const zf::S s729 = r25(rt, p728, a1, t725);
      const zf::S r727 = s729;
      acc726.add(r727);
    }
    s721 = acc726.done();
  }
  res720 = s721;
  rt.keep(k719, res720);
  return res720;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = st.unwrap(M[0], K[0]);
  const zf::S s3 = zf::mat(st, zf::single(st, K[1]));
  const zf::S s4 = zf::mat(st, zf::res(st, zf::base(s2), zf::base(s3)));
  const zf::Path p10 = zf::Path::cat(K[2], K[1]);
  zf::S s1;
  {
    zf::Acc acc8(st);
    for (zf::Arcs it5(st, s4); it5.next();) {
      rt.tick();
      const zf::Label h6 = it5.label;
      const zf::S t7 = it5.target;
      const zf::S s11 = r0(rt, p10, t7, M[0]);
      const zf::S r9 = s11;
      acc8.add(r9);
    }
    s1 = acc8.done();
  }
  const zf::S s13 = zf::mat(st, zf::raf(st, zf::base(s2), zf::base(L[0])));
  zf::S s12;
  {
    zf::Acc acc17(st);
    for (zf::Arcs it14(st, s13); it14.next();) {
      rt.tick();
      const zf::Label h15 = it14.label;
      const zf::S t16 = it14.target;
      const zf::Path hp19 = zf::Path::one(h15);
      const zf::Path p20 = zf::Path::cat(K[2], hp19);
      const zf::S s21 = r1(rt, p20, t16, M[0]);
      const zf::S r18 = s21;
      acc17.add(r18);
    }
    s12 = acc17.done();
  }
  const zf::S s23 = r2(rt, K[2], s2);
  const zf::S s24 = zf::mat(st, zf::res(st, zf::base(s23), zf::base(s3)));
  zf::S s22;
  {
    zf::Acc acc28(st);
    for (zf::Arcs it25(st, s24); it25.next();) {
      rt.tick();
      const zf::Label h26 = it25.label;
      const zf::S t27 = it25.target;
      const zf::S s30 = r3(rt, p10, t27, M[0]);
      const zf::S r29 = s30;
      acc28.add(r29);
    }
    s22 = acc28.done();
  }
  const zf::S s32 = zf::mat(st, zf::raf(st, zf::base(s23), zf::base(L[0])));
  zf::S s31;
  {
    zf::Acc acc36(st);
    for (zf::Arcs it33(st, s32); it33.next();) {
      rt.tick();
      const zf::Label h34 = it33.label;
      const zf::S t35 = it33.target;
      const zf::Path hp38 = zf::Path::one(h34);
      const zf::Path p39 = zf::Path::cat(K[2], hp38);
      const zf::S s40 = r4(rt, p39, t35, M[0]);
      const zf::S r37 = s40;
      acc36.add(r37);
    }
    s31 = acc36.done();
  }
  return zf::mat(st, zf::wrap(zf::union_of({s1, s12, s22, s31}), K[0]));
}
}

static const zf::Program programs[] = {
  {"6f22657f293197efc840", &p0::run, 3, 4, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
