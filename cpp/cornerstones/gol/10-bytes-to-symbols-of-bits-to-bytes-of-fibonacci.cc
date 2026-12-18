// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 2061b7e9a42922a2308f
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{2, 2};
static const zf::Path K2{1};
static const zf::Path K3{2};
static const zf::Label L0d[] = {1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2};
static const uint32_t L0e[] = {11, 21, 30, 38, 46, 55};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2};
static const uint32_t L1e[] = {12, 22, 30, 40, 46, 56, 64};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2};
static const uint32_t L2e[] = {10, 21, 30, 38, 46, 55};
static zf::S L2 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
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
      const zf::S s13 = r0(rt, p12, t9, b1, b2);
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
      const zf::S s21 = r3(rt, p20, t17, b1, b2);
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
      const zf::S s37 = r4(rt, p36, t33);
      const zf::S r35 = s37;
      acc34.add(r35);
    }
    s30 = acc34.done();
  }
  return zf::mat(st, zf::uni(zf::base(s22), zf::base(s30)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2) {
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
      const zf::S s45 = r2(rt, p44, t41, b1, b2);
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
      const zf::S s53 = r5(rt, p52, t49, b1, b2);
      const zf::S r51 = s53;
      acc50.add(r51);
    }
    s46 = acc50.done();
  }
  return zf::mat(st, zf::uni(zf::base(s38), zf::base(s46)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s54;
  {
    zf::Acc acc58(st);
    for (zf::Arcs it55(st, b0); it55.next();) {
      if (!(it55.label == 1)) continue;
      rt.tick();
      const zf::Label h56 = it55.label;
      const zf::S t57 = it55.target;
      const zf::Path p60 = zf::Path::cat(a0, K2);
      const zf::S s61 = r0(rt, p60, t57, b1, b2);
      const zf::S r59 = s61;
      acc58.add(r59);
    }
    s54 = acc58.done();
  }
  zf::S s62;
  {
    zf::Acc acc66(st);
    for (zf::Arcs it63(st, b0); it63.next();) {
      if (!(it63.label == 2)) continue;
      rt.tick();
      const zf::Label h64 = it63.label;
      const zf::S t65 = it63.target;
      const zf::Path p68 = zf::Path::cat(a0, K3);
      const zf::S s69 = st.unwrap(L0, p68);
      const zf::S s70 = st.unwrap(L1, p68);
      const zf::S s71 = st.unwrap(L2, p68);
      const zf::S s72 = r6(rt, K0, p68, t65, b1, zf::mat(st, zf::union_of({s69, s70, s71})), b2);
      const zf::S r67 = s72;
      acc66.add(r67);
    }
    s62 = acc66.done();
  }
  return zf::mat(st, zf::uni(zf::base(s54), zf::base(s62)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s73;
  {
    zf::Acc acc77(st);
    for (zf::Arcs it74(st, b0); it74.next();) {
      if (!(it74.label == 1)) continue;
      rt.tick();
      const zf::Label h75 = it74.label;
      const zf::S t76 = it74.target;
      const zf::Path p79 = zf::Path::cat(a0, K2);
      const zf::S s80 = r1(rt, p79, t76);
      const zf::S r78 = s80;
      acc77.add(r78);
    }
    s73 = acc77.done();
  }
  zf::S s81;
  {
    zf::Acc acc85(st);
    for (zf::Arcs it82(st, b0); it82.next();) {
      if (!(it82.label == 2)) continue;
      rt.tick();
      const zf::Label h83 = it82.label;
      const zf::S t84 = it82.target;
      const zf::Path p87 = zf::Path::cat(a0, K3);
      const zf::S s88 = st.unwrap(L0, p87);
      const zf::S s89 = st.unwrap(L1, p87);
      const zf::S s90 = st.unwrap(L2, p87);
      const zf::S s91 = r7(rt, K0, p87, t84, zf::mat(st, zf::union_of({s88, s89, s90})));
      const zf::S r86 = s91;
      acc85.add(r86);
    }
    s81 = acc85.done();
  }
  return zf::mat(st, zf::uni(zf::base(s73), zf::base(s81)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2) {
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
      const zf::S s99 = r2(rt, p98, t95, b1, b2);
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
      const zf::S s107 = st.unwrap(L0, p106);
      const zf::S s108 = st.unwrap(L1, p106);
      const zf::S s109 = st.unwrap(L2, p106);
      const zf::S s110 = r8(rt, K0, p106, t103, b1, zf::mat(st, zf::union_of({s107, s108, s109})), b2);
      const zf::S r105 = s110;
      acc104.add(r105);
    }
    s100 = acc104.done();
  }
  return zf::mat(st, zf::uni(zf::base(s92), zf::base(s100)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s111;
  {
    zf::Acc acc115(st);
    for (zf::Arcs it112(st, b0); it112.next();) {
      if (!(it112.label == 1)) continue;
      rt.tick();
      const zf::Label h113 = it112.label;
      const zf::S t114 = it112.target;
      const zf::Path p117 = zf::Path::cat(a0, K2);
      const zf::S s118 = r6(rt, p117, a1, t114, b1, b2, b3);
      const zf::S r116 = s118;
      acc115.add(r116);
    }
    s111 = acc115.done();
  }
  zf::S s119;
  {
    zf::Acc acc123(st);
    for (zf::Arcs it120(st, b0); it120.next();) {
      if (!(it120.label == 2)) continue;
      rt.tick();
      const zf::Label h121 = it120.label;
      const zf::S t122 = it120.target;
      const zf::Path p125 = zf::Path::cat(a0, K3);
      const zf::S s126 = r9(rt, p125, a1, t122, b1, b2, b3);
      const zf::S r124 = s126;
      acc123.add(r124);
    }
    s119 = acc123.done();
  }
  return zf::mat(st, zf::uni(zf::base(s111), zf::base(s119)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s127;
  {
    zf::Acc acc131(st);
    for (zf::Arcs it128(st, b0); it128.next();) {
      if (!(it128.label == 1)) continue;
      rt.tick();
      const zf::Label h129 = it128.label;
      const zf::S t130 = it128.target;
      const zf::Path p133 = zf::Path::cat(a0, K2);
      const zf::S s134 = r7(rt, p133, a1, t130, b1);
      const zf::S r132 = s134;
      acc131.add(r132);
    }
    s127 = acc131.done();
  }
  zf::S s135;
  {
    zf::Acc acc139(st);
    for (zf::Arcs it136(st, b0); it136.next();) {
      if (!(it136.label == 2)) continue;
      rt.tick();
      const zf::Label h137 = it136.label;
      const zf::S t138 = it136.target;
      const zf::Path p141 = zf::Path::cat(a0, K3);
      const zf::S s142 = r10(rt, p141, a1, t138, b1);
      const zf::S r140 = s142;
      acc139.add(r140);
    }
    s135 = acc139.done();
  }
  return zf::mat(st, zf::uni(zf::base(s127), zf::base(s135)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s143;
  {
    zf::Acc acc147(st);
    for (zf::Arcs it144(st, b0); it144.next();) {
      if (!(it144.label == 1)) continue;
      rt.tick();
      const zf::Label h145 = it144.label;
      const zf::S t146 = it144.target;
      const zf::Path p149 = zf::Path::cat(a0, K2);
      const zf::S s150 = r8(rt, p149, a1, t146, b1, b2, b3);
      const zf::S r148 = s150;
      acc147.add(r148);
    }
    s143 = acc147.done();
  }
  zf::S s151;
  {
    zf::Acc acc155(st);
    for (zf::Arcs it152(st, b0); it152.next();) {
      if (!(it152.label == 2)) continue;
      rt.tick();
      const zf::Label h153 = it152.label;
      const zf::S t154 = it152.target;
      const zf::Path p157 = zf::Path::cat(a0, K3);
      const zf::S s158 = r11(rt, p157, a1, t154, b1, b2, b3);
      const zf::S r156 = s158;
      acc155.add(r156);
    }
    s151 = acc155.done();
  }
  return zf::mat(st, zf::uni(zf::base(s143), zf::base(s151)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s159;
  {
    zf::Acc acc163(st);
    for (zf::Arcs it160(st, b0); it160.next();) {
      if (!(it160.label == 1)) continue;
      rt.tick();
      const zf::Label h161 = it160.label;
      const zf::S t162 = it160.target;
      const zf::Path p165 = zf::Path::cat(a0, K2);
      const zf::S s166 = r6(rt, p165, a1, t162, b1, b2, b3);
      const zf::S r164 = s166;
      acc163.add(r164);
    }
    s159 = acc163.done();
  }
  zf::S s167 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p168 = zf::Path::cat(a0, K3);
    const zf::S s169 = st.unwrap(L0, p168);
    const zf::S s170 = st.unwrap(L1, p168);
    const zf::S s171 = st.unwrap(L2, p168);
    const zf::S s172 = zf::mat(st, zf::single(st, p168));
    const zf::S s173 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(b2), zf::mat(st, zf::union_of({s169, s170, s171}))), zf::wrap(zf::base(s172), a1)), zf::base(b3)));
    const zf::S s174 = st.take(s173, 1, 2u);
    const zf::Path p175 = zf::Path::cat(a1, p168);
    const zf::S s176 = zf::mat(st, zf::single(st, p175));
    const zf::S s177 = zf::has_groups(st, s174) ? s176 : zf::kEmpty;
    const zf::S s178 = st.take(s173, 2, 3u);
    const zf::S s179 = zf::has_groups(st, s178) ? s176 : zf::kEmpty;
    s167 = zf::mat(st, zf::sub(zf::base(s177), zf::base(s179)));
  }
  return zf::mat(st, zf::uni(zf::base(s159), zf::base(s167)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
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
      const zf::Path p186 = zf::Path::cat(a0, K2);
      const zf::S s187 = r7(rt, p186, a1, t183, b1);
      const zf::S r185 = s187;
      acc184.add(r185);
    }
    s180 = acc184.done();
  }
  zf::S s188 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p189 = zf::Path::cat(a0, K3);
    const zf::S s190 = st.unwrap(L0, p189);
    const zf::S s191 = st.unwrap(L1, p189);
    const zf::S s192 = st.unwrap(L2, p189);
    const zf::S s193 = zf::mat(st, zf::single(st, p189));
    s188 = zf::mat(st, zf::sub(zf::cat(zf::base(b1), zf::mat(st, zf::union_of({s190, s191, s192}))), zf::wrap(zf::base(s193), a1)));
  }
  return zf::mat(st, zf::uni(zf::base(s180), zf::base(s188)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s194;
  {
    zf::Acc acc198(st);
    for (zf::Arcs it195(st, b0); it195.next();) {
      if (!(it195.label == 1)) continue;
      rt.tick();
      const zf::Label h196 = it195.label;
      const zf::S t197 = it195.target;
      const zf::Path p200 = zf::Path::cat(a0, K2);
      const zf::S s201 = r8(rt, p200, a1, t197, b1, b2, b3);
      const zf::S r199 = s201;
      acc198.add(r199);
    }
    s194 = acc198.done();
  }
  zf::S s202 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p203 = zf::Path::cat(a0, K3);
    const zf::S s204 = st.unwrap(L0, p203);
    const zf::S s205 = st.unwrap(L1, p203);
    const zf::S s206 = st.unwrap(L2, p203);
    const zf::S s207 = zf::mat(st, zf::single(st, p203));
    const zf::S s208 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(b2), zf::mat(st, zf::union_of({s204, s205, s206}))), zf::wrap(zf::base(s207), a1)), zf::base(b3)));
    const zf::S s209 = st.take(s208, 2, 3u);
    const zf::Path p210 = zf::Path::cat(a1, p203);
    const zf::S s211 = zf::mat(st, zf::single(st, p210));
    const zf::S s212 = zf::has_groups(st, s209) ? s211 : zf::kEmpty;
    const zf::S s213 = st.take(s208, 3, 4u);
    const zf::S s214 = zf::has_groups(st, s213) ? s211 : zf::kEmpty;
    s202 = zf::mat(st, zf::sub(zf::base(s212), zf::base(s214)));
  }
  return zf::mat(st, zf::uni(zf::base(s194), zf::base(s202)));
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
  {"2061b7e9a42922a2308f", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
