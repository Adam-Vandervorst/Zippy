// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 3ff153ec5a15b51671b8
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{113, 98, 115, 102, 111, 117, 1};
static const zf::Path K1{100, 105, 106, 109, 101, 1};
static const zf::Path K2{100, 105, 106, 109, 101, 1, 1};
static const zf::Path K3{103, 102, 110, 98, 109, 102, 1};
static const zf::Path K4{1};
static const zf::Path K5{66, 118, 111, 117, 1};
static zf::S r0(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s106;
  {
    zf::Acc acc110(st);
    for (zf::Arcs it107(st, b0); it107.next();) {
      if (!(it107.label == 1)) continue;
      rt.tick();
      const zf::Label h108 = it107.label;
      const zf::S t109 = it107.target;
      const zf::S r111 = t109;
      acc110.add(r111);
    }
    s106 = acc110.done();
  }
  zf::S s112;
  {
    zf::Acc acc116(st);
    for (zf::Arcs it113(st, b0); it113.next();) {
      if (it113.label == 1) continue;
      rt.tick();
      const zf::Label h114 = it113.label;
      const zf::S t115 = it113.target;
      zf::S s118;
      {
        zf::Acc acc122(st);
        for (zf::Arcs it119(st, t115); it119.next();) {
          if (!(it119.label == 1)) continue;
          rt.tick();
          const zf::Label h120 = it119.label;
          const zf::S t121 = it119.target;
          const zf::S r123 = t121;
          acc122.add(r123);
        }
        s118 = acc122.done();
      }
      zf::S s124;
      {
        zf::Acc acc128(st);
        for (zf::Arcs it125(st, t115); it125.next();) {
          if (it125.label == 1) continue;
          rt.tick();
          const zf::Label h126 = it125.label;
          const zf::S t127 = it125.target;
          zf::S s130;
          {
            zf::Acc acc134(st);
            for (zf::Arcs it131(st, t127); it131.next();) {
              if (!(it131.label == 1)) continue;
              rt.tick();
              const zf::Label h132 = it131.label;
              const zf::S t133 = it131.target;
              const zf::S r135 = t133;
              acc134.add(r135);
            }
            s130 = acc134.done();
          }
          zf::S s136;
          {
            zf::Acc acc140(st);
            for (zf::Arcs it137(st, t127); it137.next();) {
              if (it137.label == 1) continue;
              rt.tick();
              const zf::Label h138 = it137.label;
              const zf::S t139 = it137.target;
              zf::S s142;
              {
                zf::Acc acc146(st);
                for (zf::Arcs it143(st, t139); it143.next();) {
                  if (!(it143.label == 1)) continue;
                  rt.tick();
                  const zf::Label h144 = it143.label;
                  const zf::S t145 = it143.target;
                  const zf::S r147 = t145;
                  acc146.add(r147);
                }
                s142 = acc146.done();
              }
              zf::S s148;
              {
                zf::Acc acc152(st);
                for (zf::Arcs it149(st, t139); it149.next();) {
                  if (it149.label == 1) continue;
                  rt.tick();
                  const zf::Label h150 = it149.label;
                  const zf::S t151 = it149.target;
                  zf::S s154;
                  {
                    zf::Acc acc158(st);
                    for (zf::Arcs it155(st, t151); it155.next();) {
                      if (!(it155.label == 1)) continue;
                      rt.tick();
                      const zf::Label h156 = it155.label;
                      const zf::S t157 = it155.target;
                      const zf::S r159 = t157;
                      acc158.add(r159);
                    }
                    s154 = acc158.done();
                  }
                  zf::S s160;
                  {
                    zf::Acc acc164(st);
                    for (zf::Arcs it161(st, t151); it161.next();) {
                      if (it161.label == 1) continue;
                      rt.tick();
                      const zf::Label h162 = it161.label;
                      const zf::S t163 = it161.target;
                      zf::S s166;
                      {
                        zf::Acc acc170(st);
                        for (zf::Arcs it167(st, t163); it167.next();) {
                          if (!(it167.label == 1)) continue;
                          rt.tick();
                          const zf::Label h168 = it167.label;
                          const zf::S t169 = it167.target;
                          const zf::S r171 = t169;
                          acc170.add(r171);
                        }
                        s166 = acc170.done();
                      }
                      zf::S s172;
                      {
                        zf::Acc acc176(st);
                        for (zf::Arcs it173(st, t163); it173.next();) {
                          if (it173.label == 1) continue;
                          rt.tick();
                          const zf::Label h174 = it173.label;
                          const zf::S t175 = it173.target;
                          zf::S s178;
                          {
                            zf::Acc acc182(st);
                            for (zf::Arcs it179(st, t175); it179.next();) {
                              if (!(it179.label == 1)) continue;
                              rt.tick();
                              const zf::Label h180 = it179.label;
                              const zf::S t181 = it179.target;
                              const zf::S r183 = t181;
                              acc182.add(r183);
                            }
                            s178 = acc182.done();
                          }
                          const zf::S r177 = s178;
                          acc176.add(r177);
                        }
                        s172 = acc176.done();
                      }
                      const zf::S r165 = zf::mat(st, zf::uni(zf::base(s166), zf::base(s172)));
                      acc164.add(r165);
                    }
                    s160 = acc164.done();
                  }
                  const zf::S r153 = zf::mat(st, zf::uni(zf::base(s154), zf::base(s160)));
                  acc152.add(r153);
                }
                s148 = acc152.done();
              }
              const zf::S r141 = zf::mat(st, zf::uni(zf::base(s142), zf::base(s148)));
              acc140.add(r141);
            }
            s136 = acc140.done();
          }
          const zf::S r129 = zf::mat(st, zf::uni(zf::base(s130), zf::base(s136)));
          acc128.add(r129);
        }
        s124 = acc128.done();
      }
      const zf::S r117 = zf::mat(st, zf::uni(zf::base(s118), zf::base(s124)));
      acc116.add(r117);
    }
    s112 = acc116.done();
  }
  return zf::mat(st, zf::uni(zf::base(s106), zf::base(s112)));
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s1 = zf::kEmpty;
  if (zf::has_depth_in(st, M[0], 1, {1}, true)) {
    const zf::S s2 = st.unwrap(M[1], K0);
    const zf::S s3 = st.unwrap(M[1], K1);
    const zf::S s4 = st.unwrap(M[1], K2);
    const zf::S s5 = r0(rt, zf::mat(st, zf::res(st, zf::base(s3), zf::base(s4))));
    const zf::S s6 = r0(rt, zf::mat(st, zf::res(st, zf::base(s2), zf::base(s5))));
    const zf::S s7 = st.unwrap(M[1], K3);
    const zf::S s8 = zf::mat(st, zf::inter(zf::sub(zf::base(s6), zf::base(s4)), zf::base(s7)));
    s1 = zf::mat(st, zf::wrap(zf::base(s8), K4));
  }
  const zf::S s16 = st.unwrap(M[1], K0);
  const zf::S s17 = st.unwrap(M[1], K1);
  const zf::S s24 = st.unwrap(M[1], K3);
  zf::S s9;
  {
    zf::Acc acc13(st);
    for (zf::Arcs it10(st, M[0]); it10.next();) {
      if (it10.label == 1) continue;
      rt.tick();
      const zf::Label h11 = it10.label;
      const zf::S t12 = it10.target;
      const zf::Path hp18 = zf::Path::one(h11);
      zf::S s15 = zf::kEmpty;
      if (zf::has_depth_in(st, t12, 1, {1}, true)) {
        const zf::Path p19 = zf::Path::cat(hp18, K4);
        const zf::Path p20 = zf::Path::cat(K1, p19);
        const zf::S s21 = st.unwrap(M[1], p20);
        const zf::S s22 = r0(rt, zf::mat(st, zf::res(st, zf::base(s17), zf::base(s21))));
        const zf::S s23 = r0(rt, zf::mat(st, zf::res(st, zf::base(s16), zf::base(s22))));
        const zf::S s25 = zf::mat(st, zf::inter(zf::sub(zf::base(s23), zf::base(s21)), zf::base(s24)));
        s15 = zf::mat(st, zf::wrap(zf::base(s25), p19));
      }
      zf::S s26;
      {
        zf::Acc acc30(st);
        for (zf::Arcs it27(st, t12); it27.next();) {
          if (it27.label == 1) continue;
          rt.tick();
          const zf::Label h28 = it27.label;
          const zf::S t29 = it27.target;
          const zf::Path hp33 = zf::Path::one(h28);
          zf::S s32 = zf::kEmpty;
          if (zf::has_depth_in(st, t29, 1, {1}, true)) {
            const zf::Path p34 = zf::Path::cat(hp18, hp33);
            const zf::Path p35 = zf::Path::cat(p34, K4);
            const zf::Path p36 = zf::Path::cat(K1, p35);
            const zf::S s37 = st.unwrap(M[1], p36);
            const zf::S s38 = r0(rt, zf::mat(st, zf::res(st, zf::base(s17), zf::base(s37))));
            const zf::S s39 = r0(rt, zf::mat(st, zf::res(st, zf::base(s16), zf::base(s38))));
            const zf::S s40 = zf::mat(st, zf::inter(zf::sub(zf::base(s39), zf::base(s37)), zf::base(s24)));
            s32 = zf::mat(st, zf::wrap(zf::base(s40), p35));
          }
          const zf::Path p48 = zf::Path::cat(hp18, hp33);
          zf::S s41;
          {
            zf::Acc acc45(st);
            for (zf::Arcs it42(st, t29); it42.next();) {
              if (it42.label == 1) continue;
              rt.tick();
              const zf::Label h43 = it42.label;
              const zf::S t44 = it42.target;
              const zf::Path hp49 = zf::Path::one(h43);
              zf::S s47 = zf::kEmpty;
              if (zf::has_depth_in(st, t44, 1, {1}, true)) {
                const zf::Path p50 = zf::Path::cat(p48, hp49);
                const zf::Path p51 = zf::Path::cat(p50, K4);
                const zf::Path p52 = zf::Path::cat(K1, p51);
                const zf::S s53 = st.unwrap(M[1], p52);
                const zf::S s54 = r0(rt, zf::mat(st, zf::res(st, zf::base(s17), zf::base(s53))));
                const zf::S s55 = r0(rt, zf::mat(st, zf::res(st, zf::base(s16), zf::base(s54))));
                const zf::S s56 = zf::mat(st, zf::inter(zf::sub(zf::base(s55), zf::base(s53)), zf::base(s24)));
                s47 = zf::mat(st, zf::wrap(zf::base(s56), p51));
              }
              const zf::Path p64 = zf::Path::cat(p48, hp49);
              zf::S s57;
              {
                zf::Acc acc61(st);
                for (zf::Arcs it58(st, t44); it58.next();) {
                  if (it58.label == 1) continue;
                  rt.tick();
                  const zf::Label h59 = it58.label;
                  const zf::S t60 = it58.target;
                  const zf::Path hp65 = zf::Path::one(h59);
                  zf::S s63 = zf::kEmpty;
                  if (zf::has_depth_in(st, t60, 1, {1}, true)) {
                    const zf::Path p66 = zf::Path::cat(p64, hp65);
                    const zf::Path p67 = zf::Path::cat(p66, K4);
                    const zf::Path p68 = zf::Path::cat(K1, p67);
                    const zf::S s69 = st.unwrap(M[1], p68);
                    const zf::S s70 = r0(rt, zf::mat(st, zf::res(st, zf::base(s17), zf::base(s69))));
                    const zf::S s71 = r0(rt, zf::mat(st, zf::res(st, zf::base(s16), zf::base(s70))));
                    const zf::S s72 = zf::mat(st, zf::inter(zf::sub(zf::base(s71), zf::base(s69)), zf::base(s24)));
                    s63 = zf::mat(st, zf::wrap(zf::base(s72), p67));
                  }
                  const zf::Path p80 = zf::Path::cat(p64, hp65);
                  zf::S s73;
                  {
                    zf::Acc acc77(st);
                    for (zf::Arcs it74(st, t60); it74.next();) {
                      if (it74.label == 1) continue;
                      rt.tick();
                      const zf::Label h75 = it74.label;
                      const zf::S t76 = it74.target;
                      const zf::Path hp81 = zf::Path::one(h75);
                      zf::S s79 = zf::kEmpty;
                      if (zf::has_depth_in(st, t76, 1, {1}, true)) {
                        const zf::Path p82 = zf::Path::cat(p80, hp81);
                        const zf::Path p83 = zf::Path::cat(p82, K4);
                        const zf::Path p84 = zf::Path::cat(K1, p83);
                        const zf::S s85 = st.unwrap(M[1], p84);
                        const zf::S s86 = r0(rt, zf::mat(st, zf::res(st, zf::base(s17), zf::base(s85))));
                        const zf::S s87 = r0(rt, zf::mat(st, zf::res(st, zf::base(s16), zf::base(s86))));
                        const zf::S s88 = zf::mat(st, zf::inter(zf::sub(zf::base(s87), zf::base(s85)), zf::base(s24)));
                        s79 = zf::mat(st, zf::wrap(zf::base(s88), p83));
                      }
                      const zf::Path p96 = zf::Path::cat(p80, hp81);
                      zf::S s89;
                      {
                        zf::Acc acc93(st);
                        for (zf::Arcs it90(st, t76); it90.next();) {
                          if (it90.label == 1) continue;
                          rt.tick();
                          const zf::Label h91 = it90.label;
                          const zf::S t92 = it90.target;
                          const zf::Path hp97 = zf::Path::one(h91);
                          zf::S s95 = zf::kEmpty;
                          if (zf::has_depth_in(st, t92, 1, {1}, true)) {
                            const zf::Path p98 = zf::Path::cat(p96, hp97);
                            const zf::Path p99 = zf::Path::cat(p98, K4);
                            const zf::Path p100 = zf::Path::cat(K1, p99);
                            const zf::S s101 = st.unwrap(M[1], p100);
                            const zf::S s102 = r0(rt, zf::mat(st, zf::res(st, zf::base(s17), zf::base(s101))));
                            const zf::S s103 = r0(rt, zf::mat(st, zf::res(st, zf::base(s16), zf::base(s102))));
                            const zf::S s104 = zf::mat(st, zf::inter(zf::sub(zf::base(s103), zf::base(s101)), zf::base(s24)));
                            s95 = zf::mat(st, zf::wrap(zf::base(s104), p99));
                          }
                          const zf::S r94 = s95;
                          acc93.add(r94);
                        }
                        s89 = acc93.done();
                      }
                      const zf::S r78 = zf::mat(st, zf::uni(zf::base(s79), zf::base(s89)));
                      acc77.add(r78);
                    }
                    s73 = acc77.done();
                  }
                  const zf::S r62 = zf::mat(st, zf::uni(zf::base(s63), zf::base(s73)));
                  acc61.add(r62);
                }
                s57 = acc61.done();
              }
              const zf::S r46 = zf::mat(st, zf::uni(zf::base(s47), zf::base(s57)));
              acc45.add(r46);
            }
            s41 = acc45.done();
          }
          const zf::S r31 = zf::mat(st, zf::uni(zf::base(s32), zf::base(s41)));
          acc30.add(r31);
        }
        s26 = acc30.done();
      }
      const zf::S r14 = zf::mat(st, zf::uni(zf::base(s15), zf::base(s26)));
      acc13.add(r14);
    }
    s9 = acc13.done();
  }
  const zf::S s105 = zf::mat(st, zf::uni(zf::base(s1), zf::base(s9)));
  return zf::mat(st, zf::wrap(zf::base(s105), K5));
}
}

static const zf::Program programs[] = {
  {"3ff153ec5a15b51671b8", &p0::init, &p0::run, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
