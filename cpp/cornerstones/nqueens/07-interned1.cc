// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key 1e14ee9b48e8d515062f
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "04"
//   K[1] = "01"
//   K[2] = ""
//   K[3] = "02"
//   K[4] = "03"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 16 paths
//   L[2] = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k93(-1);
  k93.add(a0);
  k93.add(a1);
  k93.add(a2);
  zf::S res94;
  if (rt.look(k93, res94)) return res94;
  const zf::S s96 = st.unwrap(L[0], a2);
  const zf::S s103 = zf::mat(st, zf::single(st, a0));
  const zf::S s104 = st.unwrap(L[1], a1);
  const zf::S s106 = st.unwrap(L[1], a0);
  const zf::S s108 = st.unwrap(L[2], a0);
  const zf::S s110 = st.unwrap(L[2], a1);
  zf::S s95;
  {
    zf::Acc acc100(st);
    for (zf::Arcs it97(st, s96); it97.next();) {
      rt.tick();
      const zf::Label h98 = it97.label;
      const zf::S t99 = it97.target;
      const zf::Path hp102 = zf::Path::one(h98);
      const zf::S s105 = st.unwrap(s104, hp102);
      const zf::S s107 = st.unwrap(s106, hp102);
      const zf::S s109 = st.unwrap(s108, hp102);
      const zf::S s111 = st.unwrap(s110, hp102);
      const zf::S r101 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::single(st, hp102), a1)), zf::mat(st, zf::wrap(zf::base(s103), hp102)), zf::mat(st, zf::cat(zf::base(s105), s107)), zf::mat(st, zf::cat(zf::base(s105), s109)), zf::mat(st, zf::cat(zf::base(s111), s107)), zf::mat(st, zf::cat(zf::base(s111), s109))}));
      acc100.add(r101);
    }
    s95 = acc100.done();
  }
  res94 = zf::mat(st, zf::inter(zf::base(s95), zf::cat(zf::base(s96), s96)));
  rt.keep(k93, res94);
  return res94;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s5 = st.unwrap(L[0], K[0]);
  const zf::S s6 = st.unwrap(zf::kEmpty, K[1]);
  const zf::S s7 = zf::mat(st, zf::sub(zf::base(s5), zf::base(s6)));
  zf::S s4;
  {
    zf::Acc acc11(st);
    for (zf::Arcs it8(st, s7); it8.next();) {
      rt.tick();
      const zf::Label h9 = it8.label;
      const zf::S t10 = it8.target;
      const zf::Path hp13 = zf::Path::one(h9);
      const zf::S s14 = r0(rt, hp13, K[1], K[0]);
      const zf::S r12 = zf::mat(st, zf::wrap(zf::uni(zf::base(s14), zf::base(zf::kEmpty)), K[2]));
      acc11.arc(h9, r12);
    }
    s4 = acc11.done();
  }
  zf::S s3;
  {
    zf::Acc acc18(st);
    for (zf::Arcs it15(st, s4); it15.next();) {
      rt.tick();
      const zf::Label h16 = it15.label;
      const zf::S t17 = it15.target;
      const zf::S s21 = st.unwrap(t17, K[3]);
      const zf::S s22 = zf::mat(st, zf::sub(zf::base(s5), zf::base(s21)));
      const zf::Path hp30 = zf::Path::one(h16);
      zf::S s20;
      zf::Key k31(519114987);
      k31.add(-1451380769);
      k31.add(s22);
      k31.add(t17);
      k31.add(hp30);
      if (!rt.look(k31, s20)) {
        zf::Acc acc26(st);
        for (zf::Arcs it23(st, s22); it23.next();) {
          rt.tick();
          const zf::Label h24 = it23.label;
          const zf::S t25 = it23.target;
          const zf::Path hp28 = zf::Path::one(h24);
          const zf::S s29 = r0(rt, hp28, K[3], K[0]);
          const zf::S r27 = zf::mat(st, zf::wrap(zf::uni(zf::base(s29), zf::base(t17)), hp30));
          acc26.arc(h24, r27);
        }
        s20 = acc26.done();
        rt.keep(k31, s20);
      }
      const zf::S r19 = s20;
      acc18.add(r19);
    }
    s3 = acc18.done();
  }
  zf::S s2;
  {
    zf::Acc acc35(st);
    for (zf::Arcs it32(st, s3); it32.next();) {
      rt.tick();
      const zf::Label h33 = it32.label;
      const zf::S t34 = it32.target;
      const zf::Path hp53 = zf::Path::one(h33);
      zf::S s37;
      zf::Key k57(-776843226);
      k57.add(-1510502053);
      k57.add(t34);
      k57.add(s5);
      k57.add(hp53);
      if (!rt.look(k57, s37)) {
        zf::Acc acc41(st);
        for (zf::Arcs it38(st, t34); it38.next();) {
          rt.tick();
          const zf::Label h39 = it38.label;
          const zf::S t40 = it38.target;
          const zf::S s44 = st.unwrap(t40, K[4]);
          const zf::S s45 = zf::mat(st, zf::sub(zf::base(s5), zf::base(s44)));
          const zf::Path hp54 = zf::Path::one(h39);
          const zf::Path p55 = zf::Path::cat(hp53, hp54);
          zf::S s43;
          zf::Key k56(974300415);
          k56.add(-1816297187);
          k56.add(s45);
          k56.add(t40);
          k56.add(p55);
          if (!rt.look(k56, s43)) {
            zf::Acc acc49(st);
            for (zf::Arcs it46(st, s45); it46.next();) {
              rt.tick();
              const zf::Label h47 = it46.label;
              const zf::S t48 = it46.target;
              const zf::Path hp51 = zf::Path::one(h47);
              const zf::S s52 = r0(rt, hp51, K[4], K[0]);
              const zf::S r50 = zf::mat(st, zf::wrap(zf::uni(zf::base(s52), zf::base(t40)), p55));
              acc49.arc(h47, r50);
            }
            s43 = acc49.done();
            rt.keep(k56, s43);
          }
          const zf::S r42 = s43;
          acc41.add(r42);
        }
        s37 = acc41.done();
        rt.keep(k57, s37);
      }
      const zf::S r36 = s37;
      acc35.add(r36);
    }
    s2 = acc35.done();
  }
  zf::S s1;
  {
    zf::Acc acc61(st);
    for (zf::Arcs it58(st, s2); it58.next();) {
      rt.tick();
      const zf::Label h59 = it58.label;
      const zf::S t60 = it58.target;
      const zf::Path hp85 = zf::Path::one(h59);
      zf::S s63;
      zf::Key k92(-1196964311);
      k92.add(-2145197219);
      k92.add(t60);
      k92.add(hp85);
      k92.add(s5);
      if (!rt.look(k92, s63)) {
        zf::Acc acc67(st);
        for (zf::Arcs it64(st, t60); it64.next();) {
          rt.tick();
          const zf::Label h65 = it64.label;
          const zf::S t66 = it64.target;
          const zf::Path hp86 = zf::Path::one(h65);
          const zf::Path p87 = zf::Path::cat(hp85, hp86);
          zf::S s69;
          zf::Key k91(768706704);
          k91.add(-1447011220);
          k91.add(t66);
          k91.add(s5);
          k91.add(p87);
          if (!rt.look(k91, s69)) {
            zf::Acc acc73(st);
            for (zf::Arcs it70(st, t66); it70.next();) {
              rt.tick();
              const zf::Label h71 = it70.label;
              const zf::S t72 = it70.target;
              const zf::S s76 = st.unwrap(t72, K[0]);
              const zf::S s77 = zf::mat(st, zf::sub(zf::base(s5), zf::base(s76)));
              const zf::Path hp88 = zf::Path::one(h71);
              const zf::Path p89 = zf::Path::cat(p87, hp88);
              zf::S s75;
              zf::Key k90(-1425547388);
              k90.add(-1431062325);
              k90.add(s77);
              k90.add(t72);
              k90.add(p89);
              if (!rt.look(k90, s75)) {
                zf::Acc acc81(st);
                for (zf::Arcs it78(st, s77); it78.next();) {
                  rt.tick();
                  const zf::Label h79 = it78.label;
                  const zf::S t80 = it78.target;
                  const zf::Path hp83 = zf::Path::one(h79);
                  const zf::S s84 = r0(rt, hp83, K[0], K[0]);
                  const zf::S r82 = zf::mat(st, zf::wrap(zf::uni(zf::base(s84), zf::base(t72)), p89));
                  acc81.arc(h79, r82);
                }
                s75 = acc81.done();
                rt.keep(k90, s75);
              }
              const zf::S r74 = s75;
              acc73.add(r74);
            }
            s69 = acc73.done();
            rt.keep(k91, s69);
          }
          const zf::S r68 = s69;
          acc67.add(r68);
        }
        s63 = acc67.done();
        rt.keep(k92, s63);
      }
      const zf::S r62 = s63;
      acc61.add(r62);
    }
    s1 = acc61.done();
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"1e14ee9b48e8d515062f", &p0::run, 5, 3, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
