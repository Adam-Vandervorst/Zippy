// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 9e13d9cbbce608d557a4
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0"
//   K[2] = "1"
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r9(zf::Rt& rt, zf::S b0);
static zf::S r10(zf::Rt& rt, zf::S b0);
static zf::S r11(zf::Rt& rt, zf::S b0);
static zf::S r12(zf::Rt& rt, zf::S b0);
static zf::S r13(zf::Rt& rt, zf::S b0);
static zf::S r14(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2(-1);
  k2.add(b0);
  k2.add(b1);
  k2.add(b2);
  zf::S res3;
  if (rt.look(k2, res3)) return res3;
  const zf::S s4 = r1(rt, K[0], b2, b0);
  const zf::S s5 = zf::mat(st, zf::sub(zf::base(s4), zf::base(b1)));
  const zf::S s6 = r2s(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s5))), s5);
  res3 = zf::mat(st, zf::uni(zf::base(b1), zf::base(s6)));
  rt.keep(k2, res3);
  return res3;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k7(-2);
  k7.add(a0);
  k7.add(b0);
  k7.add(b1);
  zf::S res8;
  if (rt.look(k7, res8)) return res8;
  const zf::S s10 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p16 = zf::Path::cat(a0, K[1]);
  zf::S s9;
  {
    zf::Acc acc14(st);
    for (zf::Arcs it11(st, s10); it11.next();) {
      rt.tick();
      const zf::Label h12 = it11.label;
      const zf::S t13 = it11.target;
      const zf::S s17 = r3(rt, p16, t13, b1);
      const zf::S r15 = s17;
      acc14.add(r15);
    }
    s9 = acc14.done();
  }
  const zf::S s19 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p25 = zf::Path::cat(a0, K[2]);
  zf::S s18;
  {
    zf::Acc acc23(st);
    for (zf::Arcs it20(st, s19); it20.next();) {
      rt.tick();
      const zf::Label h21 = it20.label;
      const zf::S t22 = it20.target;
      const zf::S s26 = r4(rt, p25, t22, b1);
      const zf::S r24 = s26;
      acc23.add(r24);
    }
    s18 = acc23.done();
  }
  res8 = zf::mat(st, zf::uni(zf::base(s9), zf::base(s18)));
  rt.keep(k7, res8);
  return res8;
}
static zf::S r2s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k27(-3);
  k27.add(b0);
  k27.add(b1);
  k27.add(b2);
  zf::S res28;
  if (rt.look(k27, res28)) return res28;
  bool same29 = true;
  if (same29) {
    const zf::S s30 = r1(rt, K[0], b2, b0);
    same29 = zf::mat(st, zf::uni(zf::base(b1), zf::sub(zf::base(s30), zf::base(b1)))) == b1;
  }
  if (same29) {
    const zf::S s31 = r1(rt, K[0], b2, b0);
    same29 = zf::mat(st, zf::sub(zf::base(s31), zf::base(b1))) == b2;
  }
  if (same29) {
    res28 = b1;
  } else {
    res28 = r0(rt, b0, b1, b2);
  }
  rt.keep(k27, res28);
  return res28;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k32(-4);
  k32.add(a0);
  k32.add(b0);
  k32.add(b1);
  zf::S res33;
  if (rt.look(k32, res33)) return res33;
  const zf::S s35 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p41 = zf::Path::cat(a0, K[1]);
  zf::S s34;
  {
    zf::Acc acc39(st);
    for (zf::Arcs it36(st, s35); it36.next();) {
      rt.tick();
      const zf::Label h37 = it36.label;
      const zf::S t38 = it36.target;
      const zf::S s42 = r5(rt, p41, t38, b1);
      const zf::S r40 = s42;
      acc39.add(r40);
    }
    s34 = acc39.done();
  }
  const zf::S s44 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p50 = zf::Path::cat(a0, K[2]);
  zf::S s43;
  {
    zf::Acc acc48(st);
    for (zf::Arcs it45(st, s44); it45.next();) {
      rt.tick();
      const zf::Label h46 = it45.label;
      const zf::S t47 = it45.target;
      const zf::S s51 = r6(rt, p50, t47, b1);
      const zf::S r49 = s51;
      acc48.add(r49);
    }
    s43 = acc48.done();
  }
  res33 = zf::mat(st, zf::uni(zf::base(s34), zf::base(s43)));
  rt.keep(k32, res33);
  return res33;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k52(-5);
  k52.add(a0);
  k52.add(b0);
  k52.add(b1);
  zf::S res53;
  if (rt.look(k52, res53)) return res53;
  const zf::S s55 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p61 = zf::Path::cat(a0, K[1]);
  zf::S s54;
  {
    zf::Acc acc59(st);
    for (zf::Arcs it56(st, s55); it56.next();) {
      rt.tick();
      const zf::Label h57 = it56.label;
      const zf::S t58 = it56.target;
      const zf::S s62 = r5(rt, p61, t58, b1);
      const zf::S r60 = s62;
      acc59.add(r60);
    }
    s54 = acc59.done();
  }
  const zf::S s64 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p70 = zf::Path::cat(a0, K[2]);
  zf::S s63;
  {
    zf::Acc acc68(st);
    for (zf::Arcs it65(st, s64); it65.next();) {
      rt.tick();
      const zf::Label h66 = it65.label;
      const zf::S t67 = it65.target;
      const zf::S s71 = r7(rt, p70, t67, b1);
      const zf::S r69 = s71;
      acc68.add(r69);
    }
    s63 = acc68.done();
  }
  res53 = zf::mat(st, zf::uni(zf::base(s54), zf::base(s63)));
  rt.keep(k52, res53);
  return res53;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k72(-6);
  k72.add(a0);
  k72.add(b0);
  k72.add(b1);
  zf::S res73;
  if (rt.look(k72, res73)) return res73;
  const zf::S s75 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p81 = zf::Path::cat(a0, K[2]);
  zf::S s74;
  {
    zf::Acc acc79(st);
    for (zf::Arcs it76(st, s75); it76.next();) {
      rt.tick();
      const zf::Label h77 = it76.label;
      const zf::S t78 = it76.target;
      const zf::S s82 = r8(rt, p81, t78, b1);
      const zf::S r80 = s82;
      acc79.add(r80);
    }
    s74 = acc79.done();
  }
  res73 = s74;
  rt.keep(k72, res73);
  return res73;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k83(-7);
  k83.add(a0);
  k83.add(b0);
  k83.add(b1);
  zf::S res84;
  if (rt.look(k83, res84)) return res84;
  const zf::S s86 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p92 = zf::Path::cat(a0, K[2]);
  zf::S s85;
  {
    zf::Acc acc90(st);
    for (zf::Arcs it87(st, s86); it87.next();) {
      rt.tick();
      const zf::Label h88 = it87.label;
      const zf::S t89 = it87.target;
      const zf::S s93 = r7(rt, p92, t89, b1);
      const zf::S r91 = s93;
      acc90.add(r91);
    }
    s85 = acc90.done();
  }
  res84 = s85;
  rt.keep(k83, res84);
  return res84;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k94(-8);
  k94.add(a0);
  k94.add(b0);
  k94.add(b1);
  zf::S res95;
  if (rt.look(k94, res95)) return res95;
  const zf::S s96 = r9(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::base(b0))));
  res95 = zf::mat(st, zf::wrap(zf::base(s96), a0));
  rt.keep(k94, res95);
  return res95;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k97(-9);
  k97.add(a0);
  k97.add(b0);
  k97.add(b1);
  zf::S res98;
  if (rt.look(k97, res98)) return res98;
  const zf::S s100 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p106 = zf::Path::cat(a0, K[2]);
  zf::S s99;
  {
    zf::Acc acc104(st);
    for (zf::Arcs it101(st, s100); it101.next();) {
      rt.tick();
      const zf::Label h102 = it101.label;
      const zf::S t103 = it101.target;
      const zf::S s107 = r7(rt, p106, t103, b1);
      const zf::S r105 = s107;
      acc104.add(r105);
    }
    s99 = acc104.done();
  }
  res98 = s99;
  rt.keep(k97, res98);
  return res98;
}
static zf::S r9(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k108(-10);
  k108.add(b0);
  zf::S res109;
  if (rt.look(k108, res109)) return res109;
  const zf::S s111 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s110;
  {
    zf::Acc acc115(st);
    for (zf::Arcs it112(st, s111); it112.next();) {
      rt.tick();
      const zf::Label h113 = it112.label;
      const zf::S t114 = it112.target;
      const zf::S s117 = r10(rt, t114);
      const zf::S r116 = s117;
      acc115.add(r116);
    }
    s110 = acc115.done();
  }
  const zf::S s119 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s118;
  {
    zf::Acc acc123(st);
    for (zf::Arcs it120(st, s119); it120.next();) {
      rt.tick();
      const zf::Label h121 = it120.label;
      const zf::S t122 = it120.target;
      const zf::S s125 = r11(rt, t122);
      const zf::S r124 = s125;
      acc123.add(r124);
    }
    s118 = acc123.done();
  }
  res109 = zf::mat(st, zf::uni(zf::base(s110), zf::base(s118)));
  rt.keep(k108, res109);
  return res109;
}
static zf::S r10(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k126(-11);
  k126.add(b0);
  zf::S res127;
  if (rt.look(k126, res127)) return res127;
  const zf::S s129 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s128;
  {
    zf::Acc acc133(st);
    for (zf::Arcs it130(st, s129); it130.next();) {
      rt.tick();
      const zf::Label h131 = it130.label;
      const zf::S t132 = it130.target;
      const zf::S s135 = r12(rt, t132);
      const zf::S r134 = s135;
      acc133.add(r134);
    }
    s128 = acc133.done();
  }
  const zf::S s137 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s136;
  {
    zf::Acc acc141(st);
    for (zf::Arcs it138(st, s137); it138.next();) {
      rt.tick();
      const zf::Label h139 = it138.label;
      const zf::S t140 = it138.target;
      const zf::S s143 = r13(rt, t140);
      const zf::S r142 = s143;
      acc141.add(r142);
    }
    s136 = acc141.done();
  }
  res127 = zf::mat(st, zf::uni(zf::base(s128), zf::base(s136)));
  rt.keep(k126, res127);
  return res127;
}
static zf::S r11(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k144(-12);
  k144.add(b0);
  zf::S res145;
  if (rt.look(k144, res145)) return res145;
  const zf::S s147 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s146;
  {
    zf::Acc acc151(st);
    for (zf::Arcs it148(st, s147); it148.next();) {
      rt.tick();
      const zf::Label h149 = it148.label;
      const zf::S t150 = it148.target;
      const zf::S s153 = r12(rt, t150);
      const zf::S r152 = s153;
      acc151.add(r152);
    }
    s146 = acc151.done();
  }
  const zf::S s155 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s154;
  {
    zf::Acc acc159(st);
    for (zf::Arcs it156(st, s155); it156.next();) {
      rt.tick();
      const zf::Label h157 = it156.label;
      const zf::S t158 = it156.target;
      const zf::S r160 = t158;
      acc159.add(r160);
    }
    s154 = acc159.done();
  }
  res145 = zf::mat(st, zf::uni(zf::base(s146), zf::base(s154)));
  rt.keep(k144, res145);
  return res145;
}
static zf::S r12(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k161(-13);
  k161.add(b0);
  zf::S res162;
  if (rt.look(k161, res162)) return res162;
  const zf::S s164 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s163;
  {
    zf::Acc acc168(st);
    for (zf::Arcs it165(st, s164); it165.next();) {
      rt.tick();
      const zf::Label h166 = it165.label;
      const zf::S t167 = it165.target;
      const zf::S s170 = r14(rt, t167);
      const zf::S r169 = s170;
      acc168.add(r169);
    }
    s163 = acc168.done();
  }
  res162 = s163;
  rt.keep(k161, res162);
  return res162;
}
static zf::S r13(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k171(-14);
  k171.add(b0);
  zf::S res172;
  if (rt.look(k171, res172)) return res172;
  const zf::S s174 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s173;
  {
    zf::Acc acc178(st);
    for (zf::Arcs it175(st, s174); it175.next();) {
      rt.tick();
      const zf::Label h176 = it175.label;
      const zf::S t177 = it175.target;
      const zf::S r179 = t177;
      acc178.add(r179);
    }
    s173 = acc178.done();
  }
  res172 = s173;
  rt.keep(k171, res172);
  return res172;
}
static zf::S r14(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k180(-15);
  k180.add(b0);
  zf::S res181;
  if (rt.look(k180, res181)) return res181;
  const zf::S s183 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s182;
  {
    zf::Acc acc187(st);
    for (zf::Arcs it184(st, s183); it184.next();) {
      rt.tick();
      const zf::Label h185 = it184.label;
      const zf::S t186 = it184.target;
      const zf::S r188 = t186;
      acc187.add(r188);
    }
    s182 = acc187.done();
  }
  res181 = s182;
  rt.keep(k180, res181);
  return res181;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, M[0], M[0], M[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"9e13d9cbbce608d557a4", &p0::run, 3, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
