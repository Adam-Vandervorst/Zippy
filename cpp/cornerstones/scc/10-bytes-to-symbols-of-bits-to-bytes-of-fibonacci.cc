// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 719181c8e1293259b8d3
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 2, 2};
static const zf::Path K1{};
static const zf::Path K2{1};
static const zf::Path K3{2};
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
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r12(zf::Rt& rt, zf::S b0);
static zf::S r13(zf::Rt& rt, zf::S b0);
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
      const zf::S s13 = r0(rt, p12, t9);
      const zf::S r11 = s13;
      acc10.add(r11);
    }
    s6 = acc10.done();
  }
  zf::S s14;
  {
    zf::Acc acc18(st);
    for (zf::Arcs it15(st, b0); it15.next();) {
      if (!(it15.label == 2)) continue;
      rt.tick();
      const zf::Label h16 = it15.label;
      const zf::S t17 = it15.target;
      const zf::Path p20 = zf::Path::cat(a0, K3);
      const zf::S s21 = r4(rt, p20, t17);
      const zf::S r19 = s21;
      acc18.add(r19);
    }
    s14 = acc18.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s14)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s22;
  {
    zf::Acc acc26(st);
    for (zf::Arcs it23(st, b0); it23.next();) {
      if (!(it23.label == 1)) continue;
      rt.tick();
      const zf::Label h24 = it23.label;
      const zf::S t25 = it23.target;
      const zf::Path p28 = zf::Path::cat(a0, K2);
      const zf::S s29 = r1(rt, p28, t25);
      const zf::S r27 = s29;
      acc26.add(r27);
    }
    s22 = acc26.done();
  }
  zf::S s30;
  {
    zf::Acc acc34(st);
    for (zf::Arcs it31(st, b0); it31.next();) {
      if (!(it31.label == 2)) continue;
      rt.tick();
      const zf::Label h32 = it31.label;
      const zf::S t33 = it31.target;
      const zf::Path p36 = zf::Path::cat(a0, K3);
      const zf::S s37 = r5(rt, p36, t33);
      const zf::S r35 = s37;
      acc34.add(r35);
    }
    s30 = acc34.done();
  }
  return zf::mat(st, zf::uni(zf::base(s22), zf::base(s30)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s38;
  {
    zf::Acc acc42(st);
    for (zf::Arcs it39(st, b0); it39.next();) {
      if (!(it39.label == 1)) continue;
      rt.tick();
      const zf::Label h40 = it39.label;
      const zf::S t41 = it39.target;
      const zf::Path p44 = zf::Path::cat(a0, K2);
      const zf::S s45 = r2(rt, p44, t41);
      const zf::S r43 = s45;
      acc42.add(r43);
    }
    s38 = acc42.done();
  }
  zf::S s46;
  {
    zf::Acc acc50(st);
    for (zf::Arcs it47(st, b0); it47.next();) {
      if (!(it47.label == 2)) continue;
      rt.tick();
      const zf::Label h48 = it47.label;
      const zf::S t49 = it47.target;
      const zf::Path p52 = zf::Path::cat(a0, K3);
      const zf::S s53 = r6(rt, p52, t49);
      const zf::S r51 = s53;
      acc50.add(r51);
    }
    s46 = acc50.done();
  }
  return zf::mat(st, zf::uni(zf::base(s38), zf::base(s46)));
}
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s54 = st.take(b2, 0, 1u);
  const zf::S s55 = r7(rt, K1, s54, b1, b0, b2);
  return s55;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s56;
  {
    zf::Acc acc60(st);
    for (zf::Arcs it57(st, b0); it57.next();) {
      if (!(it57.label == 1)) continue;
      rt.tick();
      const zf::Label h58 = it57.label;
      const zf::S t59 = it57.target;
      const zf::Path p62 = zf::Path::cat(a0, K2);
      const zf::S s63 = r0(rt, p62, t59);
      const zf::S r61 = s63;
      acc60.add(r61);
    }
    s56 = acc60.done();
  }
  zf::S s64;
  {
    zf::Acc acc68(st);
    for (zf::Arcs it65(st, b0); it65.next();) {
      if (!(it65.label == 2)) continue;
      rt.tick();
      const zf::Label h66 = it65.label;
      const zf::S t67 = it65.target;
      const zf::Path p70 = zf::Path::cat(a0, K3);
      const zf::S s71 = r8(rt, K1, p70, t67);
      const zf::S r69 = s71;
      acc68.add(r69);
    }
    s64 = acc68.done();
  }
  return zf::mat(st, zf::uni(zf::base(s56), zf::base(s64)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s72;
  {
    zf::Acc acc76(st);
    for (zf::Arcs it73(st, b0); it73.next();) {
      if (!(it73.label == 1)) continue;
      rt.tick();
      const zf::Label h74 = it73.label;
      const zf::S t75 = it73.target;
      const zf::Path p78 = zf::Path::cat(a0, K2);
      const zf::S s79 = r1(rt, p78, t75);
      const zf::S r77 = s79;
      acc76.add(r77);
    }
    s72 = acc76.done();
  }
  zf::S s80 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p81 = zf::Path::cat(a0, K3);
    s80 = zf::mat(st, zf::single(st, p81));
  }
  return zf::mat(st, zf::uni(zf::base(s72), zf::base(s80)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s82;
  {
    zf::Acc acc86(st);
    for (zf::Arcs it83(st, b0); it83.next();) {
      if (!(it83.label == 1)) continue;
      rt.tick();
      const zf::Label h84 = it83.label;
      const zf::S t85 = it83.target;
      const zf::Path p88 = zf::Path::cat(a0, K2);
      const zf::S s89 = r2(rt, p88, t85);
      const zf::S r87 = s89;
      acc86.add(r87);
    }
    s82 = acc86.done();
  }
  zf::S s90 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p91 = zf::Path::cat(a0, K3);
    s90 = zf::mat(st, zf::single(st, p91));
  }
  return zf::mat(st, zf::uni(zf::base(s82), zf::base(s90)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s92;
  {
    zf::Acc acc96(st);
    for (zf::Arcs it93(st, b0); it93.next();) {
      if (!(it93.label == 1)) continue;
      rt.tick();
      const zf::Label h94 = it93.label;
      const zf::S t95 = it93.target;
      const zf::Path p98 = zf::Path::cat(a0, K2);
      const zf::S s99 = r7(rt, p98, t95, b1, b2, b3);
      const zf::S r97 = s99;
      acc96.add(r97);
    }
    s92 = acc96.done();
  }
  zf::S s100;
  {
    zf::Acc acc104(st);
    for (zf::Arcs it101(st, b0); it101.next();) {
      if (!(it101.label == 2)) continue;
      rt.tick();
      const zf::Label h102 = it101.label;
      const zf::S t103 = it101.target;
      const zf::Path p106 = zf::Path::cat(a0, K3);
      const zf::S s107 = r9(rt, p106, t103, b1, b2, b3);
      const zf::S r105 = s107;
      acc104.add(r105);
    }
    s100 = acc104.done();
  }
  return zf::mat(st, zf::uni(zf::base(s92), zf::base(s100)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s108;
  {
    zf::Acc acc112(st);
    for (zf::Arcs it109(st, b0); it109.next();) {
      if (!(it109.label == 1)) continue;
      rt.tick();
      const zf::Label h110 = it109.label;
      const zf::S t111 = it109.target;
      const zf::Path p114 = zf::Path::cat(a0, K2);
      const zf::S s115 = r8(rt, p114, a1, t111);
      const zf::S r113 = s115;
      acc112.add(r113);
    }
    s108 = acc112.done();
  }
  zf::S s116;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, b0); it117.next();) {
      if (!(it117.label == 2)) continue;
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      const zf::Path p122 = zf::Path::cat(a0, K3);
      const zf::S s123 = r10(rt, p122, a1, t119);
      const zf::S r121 = s123;
      acc120.add(r121);
    }
    s116 = acc120.done();
  }
  return zf::mat(st, zf::uni(zf::base(s108), zf::base(s116)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s124;
  {
    zf::Acc acc128(st);
    for (zf::Arcs it125(st, b0); it125.next();) {
      if (!(it125.label == 1)) continue;
      rt.tick();
      const zf::Label h126 = it125.label;
      const zf::S t127 = it125.target;
      const zf::Path p130 = zf::Path::cat(a0, K2);
      const zf::S s131 = r7(rt, p130, t127, b1, b2, b3);
      const zf::S r129 = s131;
      acc128.add(r129);
    }
    s124 = acc128.done();
  }
  zf::S s132;
  {
    zf::Acc acc136(st);
    for (zf::Arcs it133(st, b0); it133.next();) {
      if (!(it133.label == 2)) continue;
      rt.tick();
      const zf::Label h134 = it133.label;
      const zf::S t135 = it133.target;
      const zf::Path p138 = zf::Path::cat(a0, K3);
      const zf::S s139 = r11(rt, p138, t135, b1, b2, b3);
      const zf::S r137 = s139;
      acc136.add(r137);
    }
    s132 = acc136.done();
  }
  return zf::mat(st, zf::uni(zf::base(s124), zf::base(s132)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s140;
  {
    zf::Acc acc144(st);
    for (zf::Arcs it141(st, b0); it141.next();) {
      if (!(it141.label == 1)) continue;
      rt.tick();
      const zf::Label h142 = it141.label;
      const zf::S t143 = it141.target;
      const zf::Path p146 = zf::Path::cat(a0, K2);
      const zf::S s147 = r8(rt, p146, a1, t143);
      const zf::S r145 = s147;
      acc144.add(r145);
    }
    s140 = acc144.done();
  }
  zf::S s148 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p149 = zf::Path::cat(a0, K3);
    const zf::Path p150 = zf::Path::cat(p149, a1);
    s148 = zf::mat(st, zf::single(st, p150));
  }
  return zf::mat(st, zf::uni(zf::base(s140), zf::base(s148)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s152 = zf::mat(st, zf::single(st, a0));
  zf::S s151;
  {
    zf::S cur153 = s152;
    zf::S delta154 = s152;
    for (;;) {
      rt.tick();
      const zf::S s156 = r12(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::inter(zf::base(delta154), zf::base(b3)))));
      const zf::S step155 = zf::mat(st, zf::inter(zf::uni(zf::base(delta154), zf::base(s156)), zf::base(b3)));
      delta154 = st.sub(step155, cur153);
      if (delta154 == zf::kEmpty) break;
      cur153 = st.uni(cur153, delta154);
    }
    s151 = cur153;
  }
  zf::S s157;
  {
    zf::S cur158 = s152;
    zf::S delta159 = s152;
    for (;;) {
      rt.tick();
      const zf::S s161 = r12(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::inter(zf::base(delta159), zf::base(b3)))));
      const zf::S step160 = zf::mat(st, zf::inter(zf::uni(zf::base(delta159), zf::base(s161)), zf::base(b3)));
      delta159 = st.sub(step160, cur158);
      if (delta159 == zf::kEmpty) break;
      cur158 = st.uni(cur158, delta159);
    }
    s157 = cur158;
  }
  const zf::S s162 = zf::mat(st, zf::sub(zf::inter(zf::base(s151), zf::base(s157)), zf::base(s152)));
  const zf::S s163 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s151), zf::base(s157))));
  const zf::S s164 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s157), zf::base(s151))));
  const zf::S s165 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s151)), zf::base(s157))));
  return zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s162), a0)), s163, s164, s165}));
}
static zf::S r12(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s166;
  {
    zf::Acc acc170(st);
    for (zf::Arcs it167(st, b0); it167.next();) {
      if (!(it167.label == 1)) continue;
      rt.tick();
      const zf::Label h168 = it167.label;
      const zf::S t169 = it167.target;
      const zf::S s172 = r12(rt, t169);
      const zf::S r171 = s172;
      acc170.add(r171);
    }
    s166 = acc170.done();
  }
  zf::S s173;
  {
    zf::Acc acc177(st);
    for (zf::Arcs it174(st, b0); it174.next();) {
      if (!(it174.label == 2)) continue;
      rt.tick();
      const zf::Label h175 = it174.label;
      const zf::S t176 = it174.target;
      const zf::S s179 = r13(rt, t176);
      const zf::S r178 = s179;
      acc177.add(r178);
    }
    s173 = acc177.done();
  }
  return zf::mat(st, zf::uni(zf::base(s166), zf::base(s173)));
}
static zf::S r13(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s180;
  {
    zf::Acc acc184(st);
    for (zf::Arcs it181(st, b0); it181.next();) {
      if (!(it181.label == 1)) continue;
      rt.tick();
      const zf::Label h182 = it181.label;
      const zf::S t183 = it181.target;
      const zf::S s186 = r12(rt, t183);
      const zf::S r185 = s186;
      acc184.add(r185);
    }
    s180 = acc184.done();
  }
  zf::S s187;
  {
    zf::Acc acc191(st);
    for (zf::Arcs it188(st, b0); it188.next();) {
      if (!(it188.label == 2)) continue;
      rt.tick();
      const zf::Label h189 = it188.label;
      const zf::S t190 = it188.target;
      const zf::S r192 = t190;
      acc191.add(r192);
    }
    s187 = acc191.done();
  }
  return zf::mat(st, zf::uni(zf::base(s180), zf::base(s187)));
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
  {"719181c8e1293259b8d3", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
