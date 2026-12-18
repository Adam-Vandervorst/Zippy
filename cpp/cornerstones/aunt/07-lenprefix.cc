// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key 26cc2dde4670e8c66b1d
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-lenprefix.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1};
static const zf::Path K1{2};
static const zf::Path K2{3};
static const zf::Path K3{4};
static const zf::Path K4{5};
static const zf::Path K5{6};
static const zf::Path K6{7};
static const zf::Path K7{5, 66, 118, 111, 117};
static const zf::Path K8{7, 113, 98, 115, 102, 111, 117};
static const zf::Path K9{6, 100, 105, 106, 109, 101};
static const zf::Path K10{7, 103, 102, 110, 98, 109, 102};
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s219 = st.unwrap(b1, K8);
  const zf::S s220 = st.unwrap(b1, K9);
  const zf::Path p221 = zf::Path::cat(K9, a0);
  const zf::S s222 = st.unwrap(b1, p221);
  const zf::S s223 = zf::mat(st, zf::res(st, zf::base(s220), zf::base(s222)));
  const zf::S s224 = st.unwrap(s223, K6);
  const zf::S s225 = st.unwrap(s223, K5);
  const zf::S s226 = st.unwrap(s223, K4);
  const zf::S s227 = st.unwrap(s223, K3);
  const zf::S s228 = st.unwrap(s223, K2);
  const zf::S s229 = st.unwrap(s223, K1);
  const zf::S s230 = st.unwrap(s223, K0);
  const zf::S s231 = zf::mat(st, zf::res(st, zf::base(s219), zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::base(s224)), zf::base(s225))), zf::base(s226))), zf::base(s227))), zf::base(s228))), zf::base(s229))), zf::base(s230))));
  const zf::S s232 = st.unwrap(s231, K6);
  const zf::S s233 = st.unwrap(s231, K5);
  const zf::S s234 = st.unwrap(s231, K4);
  const zf::S s235 = st.unwrap(s231, K3);
  const zf::S s236 = st.unwrap(s231, K2);
  const zf::S s237 = st.unwrap(s231, K1);
  const zf::S s238 = st.unwrap(s231, K0);
  const zf::S s239 = st.unwrap(b1, K10);
  const zf::S s240 = zf::mat(st, zf::inter(zf::sub(zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::base(s232)), zf::base(s233))), zf::base(s234))), zf::base(s235))), zf::base(s236))), zf::base(s237))), zf::base(s238)), zf::base(s222)), zf::base(s239)));
  return zf::mat(st, zf::wrap(zf::base(s240), a0));
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      if (!(it2.label == 1)) continue;
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      const zf::S s7 = r0(rt, K0, t4, M[1]);
      const zf::S r6 = s7;
      acc5.add(r6);
    }
    s1 = acc5.done();
  }
  zf::S s8;
  {
    zf::Acc acc12(st);
    for (zf::Arcs it9(st, M[0]); it9.next();) {
      if (!(it9.label == 2)) continue;
      rt.tick();
      const zf::Label h10 = it9.label;
      const zf::S t11 = it9.target;
      zf::S s14;
      {
        zf::Acc acc18(st);
        for (zf::Arcs it15(st, t11); it15.next();) {
          rt.tick();
          const zf::Label h16 = it15.label;
          const zf::S t17 = it15.target;
          const zf::Path hp20 = zf::Path::one(h16);
          const zf::Path p21 = zf::Path::cat(K1, hp20);
          const zf::S s22 = r0(rt, p21, t17, M[1]);
          const zf::S r19 = s22;
          acc18.add(r19);
        }
        s14 = acc18.done();
      }
      const zf::S r13 = s14;
      acc12.add(r13);
    }
    s8 = acc12.done();
  }
  zf::S s23;
  {
    zf::Acc acc27(st);
    for (zf::Arcs it24(st, M[0]); it24.next();) {
      if (!(it24.label == 3)) continue;
      rt.tick();
      const zf::Label h25 = it24.label;
      const zf::S t26 = it24.target;
      zf::S s29;
      {
        zf::Acc acc33(st);
        for (zf::Arcs it30(st, t26); it30.next();) {
          rt.tick();
          const zf::Label h31 = it30.label;
          const zf::S t32 = it30.target;
          const zf::Path hp41 = zf::Path::one(h31);
          const zf::Path p42 = zf::Path::cat(K2, hp41);
          zf::S s35;
          {
            zf::Acc acc39(st);
            for (zf::Arcs it36(st, t32); it36.next();) {
              rt.tick();
              const zf::Label h37 = it36.label;
              const zf::S t38 = it36.target;
              const zf::Path hp43 = zf::Path::one(h37);
              const zf::Path p44 = zf::Path::cat(p42, hp43);
              const zf::S s45 = r0(rt, p44, t38, M[1]);
              const zf::S r40 = s45;
              acc39.add(r40);
            }
            s35 = acc39.done();
          }
          const zf::S r34 = s35;
          acc33.add(r34);
        }
        s29 = acc33.done();
      }
      const zf::S r28 = s29;
      acc27.add(r28);
    }
    s23 = acc27.done();
  }
  zf::S s46;
  {
    zf::Acc acc50(st);
    for (zf::Arcs it47(st, M[0]); it47.next();) {
      if (!(it47.label == 4)) continue;
      rt.tick();
      const zf::Label h48 = it47.label;
      const zf::S t49 = it47.target;
      zf::S s52;
      {
        zf::Acc acc56(st);
        for (zf::Arcs it53(st, t49); it53.next();) {
          rt.tick();
          const zf::Label h54 = it53.label;
          const zf::S t55 = it53.target;
          const zf::Path hp70 = zf::Path::one(h54);
          const zf::Path p71 = zf::Path::cat(K3, hp70);
          zf::S s58;
          {
            zf::Acc acc62(st);
            for (zf::Arcs it59(st, t55); it59.next();) {
              rt.tick();
              const zf::Label h60 = it59.label;
              const zf::S t61 = it59.target;
              const zf::Path hp72 = zf::Path::one(h60);
              const zf::Path p73 = zf::Path::cat(p71, hp72);
              zf::S s64;
              {
                zf::Acc acc68(st);
                for (zf::Arcs it65(st, t61); it65.next();) {
                  rt.tick();
                  const zf::Label h66 = it65.label;
                  const zf::S t67 = it65.target;
                  const zf::Path hp74 = zf::Path::one(h66);
                  const zf::Path p75 = zf::Path::cat(p73, hp74);
                  const zf::S s76 = r0(rt, p75, t67, M[1]);
                  const zf::S r69 = s76;
                  acc68.add(r69);
                }
                s64 = acc68.done();
              }
              const zf::S r63 = s64;
              acc62.add(r63);
            }
            s58 = acc62.done();
          }
          const zf::S r57 = s58;
          acc56.add(r57);
        }
        s52 = acc56.done();
      }
      const zf::S r51 = s52;
      acc50.add(r51);
    }
    s46 = acc50.done();
  }
  zf::S s77;
  {
    zf::Acc acc81(st);
    for (zf::Arcs it78(st, M[0]); it78.next();) {
      if (!(it78.label == 5)) continue;
      rt.tick();
      const zf::Label h79 = it78.label;
      const zf::S t80 = it78.target;
      zf::S s83;
      {
        zf::Acc acc87(st);
        for (zf::Arcs it84(st, t80); it84.next();) {
          rt.tick();
          const zf::Label h85 = it84.label;
          const zf::S t86 = it84.target;
          const zf::Path hp107 = zf::Path::one(h85);
          const zf::Path p108 = zf::Path::cat(K4, hp107);
          zf::S s89;
          {
            zf::Acc acc93(st);
            for (zf::Arcs it90(st, t86); it90.next();) {
              rt.tick();
              const zf::Label h91 = it90.label;
              const zf::S t92 = it90.target;
              const zf::Path hp109 = zf::Path::one(h91);
              const zf::Path p110 = zf::Path::cat(p108, hp109);
              zf::S s95;
              {
                zf::Acc acc99(st);
                for (zf::Arcs it96(st, t92); it96.next();) {
                  rt.tick();
                  const zf::Label h97 = it96.label;
                  const zf::S t98 = it96.target;
                  const zf::Path hp111 = zf::Path::one(h97);
                  const zf::Path p112 = zf::Path::cat(p110, hp111);
                  zf::S s101;
                  {
                    zf::Acc acc105(st);
                    for (zf::Arcs it102(st, t98); it102.next();) {
                      rt.tick();
                      const zf::Label h103 = it102.label;
                      const zf::S t104 = it102.target;
                      const zf::Path hp113 = zf::Path::one(h103);
                      const zf::Path p114 = zf::Path::cat(p112, hp113);
                      const zf::S s115 = r0(rt, p114, t104, M[1]);
                      const zf::S r106 = s115;
                      acc105.add(r106);
                    }
                    s101 = acc105.done();
                  }
                  const zf::S r100 = s101;
                  acc99.add(r100);
                }
                s95 = acc99.done();
              }
              const zf::S r94 = s95;
              acc93.add(r94);
            }
            s89 = acc93.done();
          }
          const zf::S r88 = s89;
          acc87.add(r88);
        }
        s83 = acc87.done();
      }
      const zf::S r82 = s83;
      acc81.add(r82);
    }
    s77 = acc81.done();
  }
  zf::S s116;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, M[0]); it117.next();) {
      if (!(it117.label == 6)) continue;
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      zf::S s122;
      {
        zf::Acc acc126(st);
        for (zf::Arcs it123(st, t119); it123.next();) {
          rt.tick();
          const zf::Label h124 = it123.label;
          const zf::S t125 = it123.target;
          const zf::Path hp152 = zf::Path::one(h124);
          const zf::Path p153 = zf::Path::cat(K5, hp152);
          zf::S s128;
          {
            zf::Acc acc132(st);
            for (zf::Arcs it129(st, t125); it129.next();) {
              rt.tick();
              const zf::Label h130 = it129.label;
              const zf::S t131 = it129.target;
              const zf::Path hp154 = zf::Path::one(h130);
              const zf::Path p155 = zf::Path::cat(p153, hp154);
              zf::S s134;
              {
                zf::Acc acc138(st);
                for (zf::Arcs it135(st, t131); it135.next();) {
                  rt.tick();
                  const zf::Label h136 = it135.label;
                  const zf::S t137 = it135.target;
                  const zf::Path hp156 = zf::Path::one(h136);
                  const zf::Path p157 = zf::Path::cat(p155, hp156);
                  zf::S s140;
                  {
                    zf::Acc acc144(st);
                    for (zf::Arcs it141(st, t137); it141.next();) {
                      rt.tick();
                      const zf::Label h142 = it141.label;
                      const zf::S t143 = it141.target;
                      const zf::Path hp158 = zf::Path::one(h142);
                      const zf::Path p159 = zf::Path::cat(p157, hp158);
                      zf::S s146;
                      {
                        zf::Acc acc150(st);
                        for (zf::Arcs it147(st, t143); it147.next();) {
                          rt.tick();
                          const zf::Label h148 = it147.label;
                          const zf::S t149 = it147.target;
                          const zf::Path hp160 = zf::Path::one(h148);
                          const zf::Path p161 = zf::Path::cat(p159, hp160);
                          const zf::S s162 = r0(rt, p161, t149, M[1]);
                          const zf::S r151 = s162;
                          acc150.add(r151);
                        }
                        s146 = acc150.done();
                      }
                      const zf::S r145 = s146;
                      acc144.add(r145);
                    }
                    s140 = acc144.done();
                  }
                  const zf::S r139 = s140;
                  acc138.add(r139);
                }
                s134 = acc138.done();
              }
              const zf::S r133 = s134;
              acc132.add(r133);
            }
            s128 = acc132.done();
          }
          const zf::S r127 = s128;
          acc126.add(r127);
        }
        s122 = acc126.done();
      }
      const zf::S r121 = s122;
      acc120.add(r121);
    }
    s116 = acc120.done();
  }
  zf::S s163;
  {
    zf::Acc acc167(st);
    for (zf::Arcs it164(st, M[0]); it164.next();) {
      if (!(it164.label == 7)) continue;
      rt.tick();
      const zf::Label h165 = it164.label;
      const zf::S t166 = it164.target;
      zf::S s169;
      {
        zf::Acc acc173(st);
        for (zf::Arcs it170(st, t166); it170.next();) {
          rt.tick();
          const zf::Label h171 = it170.label;
          const zf::S t172 = it170.target;
          const zf::Path hp205 = zf::Path::one(h171);
          const zf::Path p206 = zf::Path::cat(K6, hp205);
          zf::S s175;
          {
            zf::Acc acc179(st);
            for (zf::Arcs it176(st, t172); it176.next();) {
              rt.tick();
              const zf::Label h177 = it176.label;
              const zf::S t178 = it176.target;
              const zf::Path hp207 = zf::Path::one(h177);
              const zf::Path p208 = zf::Path::cat(p206, hp207);
              zf::S s181;
              {
                zf::Acc acc185(st);
                for (zf::Arcs it182(st, t178); it182.next();) {
                  rt.tick();
                  const zf::Label h183 = it182.label;
                  const zf::S t184 = it182.target;
                  const zf::Path hp209 = zf::Path::one(h183);
                  const zf::Path p210 = zf::Path::cat(p208, hp209);
                  zf::S s187;
                  {
                    zf::Acc acc191(st);
                    for (zf::Arcs it188(st, t184); it188.next();) {
                      rt.tick();
                      const zf::Label h189 = it188.label;
                      const zf::S t190 = it188.target;
                      const zf::Path hp211 = zf::Path::one(h189);
                      const zf::Path p212 = zf::Path::cat(p210, hp211);
                      zf::S s193;
                      {
                        zf::Acc acc197(st);
                        for (zf::Arcs it194(st, t190); it194.next();) {
                          rt.tick();
                          const zf::Label h195 = it194.label;
                          const zf::S t196 = it194.target;
                          const zf::Path hp213 = zf::Path::one(h195);
                          const zf::Path p214 = zf::Path::cat(p212, hp213);
                          zf::S s199;
                          {
                            zf::Acc acc203(st);
                            for (zf::Arcs it200(st, t196); it200.next();) {
                              rt.tick();
                              const zf::Label h201 = it200.label;
                              const zf::S t202 = it200.target;
                              const zf::Path hp215 = zf::Path::one(h201);
                              const zf::Path p216 = zf::Path::cat(p214, hp215);
                              const zf::S s217 = r0(rt, p216, t202, M[1]);
                              const zf::S r204 = s217;
                              acc203.add(r204);
                            }
                            s199 = acc203.done();
                          }
                          const zf::S r198 = s199;
                          acc197.add(r198);
                        }
                        s193 = acc197.done();
                      }
                      const zf::S r192 = s193;
                      acc191.add(r192);
                    }
                    s187 = acc191.done();
                  }
                  const zf::S r186 = s187;
                  acc185.add(r186);
                }
                s181 = acc185.done();
              }
              const zf::S r180 = s181;
              acc179.add(r180);
            }
            s175 = acc179.done();
          }
          const zf::S r174 = s175;
          acc173.add(r174);
        }
        s169 = acc173.done();
      }
      const zf::S r168 = s169;
      acc167.add(r168);
    }
    s163 = acc167.done();
  }
  const zf::S s218 = zf::mat(st, zf::union_of({s1, s8, s23, s46, s77, s116, s163}));
  return zf::mat(st, zf::wrap(zf::base(s218), K7));
}
}

static const zf::Program programs[] = {
  {"26cc2dde4670e8c66b1d", &p0::init, &p0::run, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
