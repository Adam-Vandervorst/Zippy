// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 6153cacd3c47dcbfea64
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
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
  zf::S s4;
  {
    zf::Acc acc8(st);
    for (zf::Arcs it5(st, b2); it5.next();) {
      rt.tick();
      const zf::Label h6 = it5.label;
      const zf::S t7 = it5.target;
      zf::Key k10(-78603426);
      k10.add(-422524272);
      k10.add(h6);
      k10.add(t7);
      k10.add(b0);
      zf::S r9;
      if (!rt.look(k10, r9)) {
        const zf::Path hp18 = zf::Path::one(h6);
        zf::S s11;
        zf::Key k41(-409521232);
        k41.add(303854049);
        k41.add(t7);
        k41.add(hp18);
        k41.add(b0);
        if (!rt.look(k41, s11)) {
          zf::Acc acc15(st);
          for (zf::Arcs it12(st, t7); it12.next();) {
            rt.tick();
            const zf::Label h13 = it12.label;
            const zf::S t14 = it12.target;
            zf::Key k17(-409521232);
            k17.add(-303854050);
            k17.add(h13);
            k17.add(t14);
            k17.add(hp18);
            k17.add(b0);
            zf::S r16;
            if (!rt.look(k17, r16)) {
              const zf::Path hp26 = zf::Path::one(h13);
              const zf::Path p27 = zf::Path::cat(hp18, hp26);
              zf::S s19;
              zf::Key k40(-267758771);
              k40.add(1566283785);
              k40.add(t14);
              k40.add(p27);
              k40.add(b0);
              if (!rt.look(k40, s19)) {
                zf::Acc acc23(st);
                for (zf::Arcs it20(st, t14); it20.next();) {
                  rt.tick();
                  const zf::Label h21 = it20.label;
                  const zf::S t22 = it20.target;
                  zf::Key k25(-267758771);
                  k25.add(-1566283786);
                  k25.add(h21);
                  k25.add(t22);
                  k25.add(p27);
                  k25.add(b0);
                  zf::S r24;
                  if (!rt.look(k25, r24)) {
                    const zf::Path hp35 = zf::Path::one(h21);
                    const zf::Path p36 = zf::Path::cat(p27, hp35);
                    zf::S s28;
                    zf::Key k39(-1414485598);
                    k39.add(1540120833);
                    k39.add(t22);
                    k39.add(b0);
                    k39.add(p36);
                    if (!rt.look(k39, s28)) {
                      zf::Acc acc32(st);
                      for (zf::Arcs it29(st, t22); it29.next();) {
                        rt.tick();
                        const zf::Label h30 = it29.label;
                        const zf::S t31 = it29.target;
                        zf::Key k34(-1414485598);
                        k34.add(-1540120834);
                        k34.add(h30);
                        k34.add(t31);
                        k34.add(b0);
                        k34.add(p36);
                        zf::S r33;
                        if (!rt.look(k34, r33)) {
                          const zf::Path hp37 = zf::Path::one(h30);
                          const zf::Path p38 = zf::Path::cat(p36, hp37);
                          r33 = zf::mat(st, zf::wrap(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::base(t31)))))), p38));
                          rt.keep(k34, r33);
                        }
                        acc32.add(r33);
                      }
                      s28 = acc32.done();
                      rt.keep(k39, s28);
                    }
                    r24 = s28;
                    rt.keep(k25, r24);
                  }
                  acc23.add(r24);
                }
                s19 = acc23.done();
                rt.keep(k40, s19);
              }
              r16 = s19;
              rt.keep(k17, r16);
            }
            acc15.add(r16);
          }
          s11 = acc15.done();
          rt.keep(k41, s11);
        }
        r9 = s11;
        rt.keep(k10, r9);
      }
      acc8.add(r9);
    }
    s4 = acc8.done();
  }
  const zf::S s42 = zf::mat(st, zf::sub(zf::base(s4), zf::base(b1)));
  const zf::S s43 = r1s(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s42))), s42);
  res3 = zf::mat(st, zf::uni(zf::base(b1), zf::base(s43)));
  rt.keep(k2, res3);
  return res3;
}
static zf::S r1s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k44(-2);
  k44.add(b0);
  k44.add(b1);
  k44.add(b2);
  zf::S res45;
  if (rt.look(k44, res45)) return res45;
  bool same46 = true;
  if (same46) {
    zf::S s47;
    {
      zf::Acc acc51(st);
      for (zf::Arcs it48(st, b2); it48.next();) {
        rt.tick();
        const zf::Label h49 = it48.label;
        const zf::S t50 = it48.target;
        zf::Key k53(-78603426);
        k53.add(-422524272);
        k53.add(h49);
        k53.add(t50);
        k53.add(b0);
        zf::S r52;
        if (!rt.look(k53, r52)) {
          const zf::Path hp61 = zf::Path::one(h49);
          zf::S s54;
          zf::Key k84(-409521232);
          k84.add(303854049);
          k84.add(t50);
          k84.add(hp61);
          k84.add(b0);
          if (!rt.look(k84, s54)) {
            zf::Acc acc58(st);
            for (zf::Arcs it55(st, t50); it55.next();) {
              rt.tick();
              const zf::Label h56 = it55.label;
              const zf::S t57 = it55.target;
              zf::Key k60(-409521232);
              k60.add(-303854050);
              k60.add(h56);
              k60.add(t57);
              k60.add(hp61);
              k60.add(b0);
              zf::S r59;
              if (!rt.look(k60, r59)) {
                const zf::Path hp69 = zf::Path::one(h56);
                const zf::Path p70 = zf::Path::cat(hp61, hp69);
                zf::S s62;
                zf::Key k83(-267758771);
                k83.add(1566283785);
                k83.add(t57);
                k83.add(p70);
                k83.add(b0);
                if (!rt.look(k83, s62)) {
                  zf::Acc acc66(st);
                  for (zf::Arcs it63(st, t57); it63.next();) {
                    rt.tick();
                    const zf::Label h64 = it63.label;
                    const zf::S t65 = it63.target;
                    zf::Key k68(-267758771);
                    k68.add(-1566283786);
                    k68.add(h64);
                    k68.add(t65);
                    k68.add(p70);
                    k68.add(b0);
                    zf::S r67;
                    if (!rt.look(k68, r67)) {
                      const zf::Path hp78 = zf::Path::one(h64);
                      const zf::Path p79 = zf::Path::cat(p70, hp78);
                      zf::S s71;
                      zf::Key k82(-1414485598);
                      k82.add(1540120833);
                      k82.add(t65);
                      k82.add(b0);
                      k82.add(p79);
                      if (!rt.look(k82, s71)) {
                        zf::Acc acc75(st);
                        for (zf::Arcs it72(st, t65); it72.next();) {
                          rt.tick();
                          const zf::Label h73 = it72.label;
                          const zf::S t74 = it72.target;
                          zf::Key k77(-1414485598);
                          k77.add(-1540120834);
                          k77.add(h73);
                          k77.add(t74);
                          k77.add(b0);
                          k77.add(p79);
                          zf::S r76;
                          if (!rt.look(k77, r76)) {
                            const zf::Path hp80 = zf::Path::one(h73);
                            const zf::Path p81 = zf::Path::cat(p79, hp80);
                            r76 = zf::mat(st, zf::wrap(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::base(t74)))))), p81));
                            rt.keep(k77, r76);
                          }
                          acc75.add(r76);
                        }
                        s71 = acc75.done();
                        rt.keep(k82, s71);
                      }
                      r67 = s71;
                      rt.keep(k68, r67);
                    }
                    acc66.add(r67);
                  }
                  s62 = acc66.done();
                  rt.keep(k83, s62);
                }
                r59 = s62;
                rt.keep(k60, r59);
              }
              acc58.add(r59);
            }
            s54 = acc58.done();
            rt.keep(k84, s54);
          }
          r52 = s54;
          rt.keep(k53, r52);
        }
        acc51.add(r52);
      }
      s47 = acc51.done();
    }
    same46 = zf::mat(st, zf::uni(zf::base(b1), zf::sub(zf::base(s47), zf::base(b1)))) == b1;
  }
  if (same46) {
    zf::S s85;
    {
      zf::Acc acc89(st);
      for (zf::Arcs it86(st, b2); it86.next();) {
        rt.tick();
        const zf::Label h87 = it86.label;
        const zf::S t88 = it86.target;
        zf::Key k91(-78603426);
        k91.add(-422524272);
        k91.add(h87);
        k91.add(t88);
        k91.add(b0);
        zf::S r90;
        if (!rt.look(k91, r90)) {
          const zf::Path hp99 = zf::Path::one(h87);
          zf::S s92;
          zf::Key k122(-409521232);
          k122.add(303854049);
          k122.add(t88);
          k122.add(hp99);
          k122.add(b0);
          if (!rt.look(k122, s92)) {
            zf::Acc acc96(st);
            for (zf::Arcs it93(st, t88); it93.next();) {
              rt.tick();
              const zf::Label h94 = it93.label;
              const zf::S t95 = it93.target;
              zf::Key k98(-409521232);
              k98.add(-303854050);
              k98.add(h94);
              k98.add(t95);
              k98.add(hp99);
              k98.add(b0);
              zf::S r97;
              if (!rt.look(k98, r97)) {
                const zf::Path hp107 = zf::Path::one(h94);
                const zf::Path p108 = zf::Path::cat(hp99, hp107);
                zf::S s100;
                zf::Key k121(-267758771);
                k121.add(1566283785);
                k121.add(t95);
                k121.add(p108);
                k121.add(b0);
                if (!rt.look(k121, s100)) {
                  zf::Acc acc104(st);
                  for (zf::Arcs it101(st, t95); it101.next();) {
                    rt.tick();
                    const zf::Label h102 = it101.label;
                    const zf::S t103 = it101.target;
                    zf::Key k106(-267758771);
                    k106.add(-1566283786);
                    k106.add(h102);
                    k106.add(t103);
                    k106.add(p108);
                    k106.add(b0);
                    zf::S r105;
                    if (!rt.look(k106, r105)) {
                      const zf::Path hp116 = zf::Path::one(h102);
                      const zf::Path p117 = zf::Path::cat(p108, hp116);
                      zf::S s109;
                      zf::Key k120(-1414485598);
                      k120.add(1540120833);
                      k120.add(t103);
                      k120.add(b0);
                      k120.add(p117);
                      if (!rt.look(k120, s109)) {
                        zf::Acc acc113(st);
                        for (zf::Arcs it110(st, t103); it110.next();) {
                          rt.tick();
                          const zf::Label h111 = it110.label;
                          const zf::S t112 = it110.target;
                          zf::Key k115(-1414485598);
                          k115.add(-1540120834);
                          k115.add(h111);
                          k115.add(t112);
                          k115.add(b0);
                          k115.add(p117);
                          zf::S r114;
                          if (!rt.look(k115, r114)) {
                            const zf::Path hp118 = zf::Path::one(h111);
                            const zf::Path p119 = zf::Path::cat(p117, hp118);
                            r114 = zf::mat(st, zf::wrap(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::base(t112)))))), p119));
                            rt.keep(k115, r114);
                          }
                          acc113.add(r114);
                        }
                        s109 = acc113.done();
                        rt.keep(k120, s109);
                      }
                      r105 = s109;
                      rt.keep(k106, r105);
                    }
                    acc104.add(r105);
                  }
                  s100 = acc104.done();
                  rt.keep(k121, s100);
                }
                r97 = s100;
                rt.keep(k98, r97);
              }
              acc96.add(r97);
            }
            s92 = acc96.done();
            rt.keep(k122, s92);
          }
          r90 = s92;
          rt.keep(k91, r90);
        }
        acc89.add(r90);
      }
      s85 = acc89.done();
    }
    same46 = zf::mat(st, zf::sub(zf::base(s85), zf::base(b1))) == b2;
  }
  if (same46) {
    res45 = b1;
  } else {
    res45 = r0(rt, b0, b1, b2);
  }
  rt.keep(k44, res45);
  return res45;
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
  {"6153cacd3c47dcbfea64", &p0::run, 0, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
