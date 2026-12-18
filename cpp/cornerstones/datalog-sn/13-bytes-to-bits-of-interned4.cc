// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key ac63b834559f34fa283f
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S f167(zf::Rt& rt, zf::S q122, const zf::Path& q130, const zf::Path& q162, zf::S q163, zf::S q164, zf::S q165, zf::S q166);
static zf::S f167(zf::Rt& rt, zf::S q122, const zf::Path& q130, const zf::Path& q162, zf::S q163, zf::S q164, zf::S q165, zf::S q166) {
  zf::Store& st = rt.st;
  zf::S s168;
  {
    zf::Acc acc172(st);
    for (zf::Arcs it169(st, q122); it169.next();) {
      rt.tick();
      const zf::Label h170 = it169.label;
      const zf::S t171 = it169.target;
      const zf::Path hp241 = zf::Path::one(h170);
      const zf::Path p242 = zf::Path::cat(q130, hp241);
      zf::S s174;
      {
        zf::Acc acc178(st);
        for (zf::Arcs it175(st, t171); it175.next();) {
          rt.tick();
          const zf::Label h176 = it175.label;
          const zf::S t177 = it175.target;
          const zf::Path hp243 = zf::Path::one(h176);
          const zf::Path p244 = zf::Path::cat(p242, hp243);
          zf::S s180;
          {
            zf::Acc acc184(st);
            for (zf::Arcs it181(st, t177); it181.next();) {
              rt.tick();
              const zf::Label h182 = it181.label;
              const zf::S t183 = it181.target;
              const zf::Path hp245 = zf::Path::one(h182);
              const zf::Path p246 = zf::Path::cat(p244, hp245);
              zf::S s186;
              {
                zf::Acc acc190(st);
                for (zf::Arcs it187(st, t183); it187.next();) {
                  rt.tick();
                  const zf::Label h188 = it187.label;
                  const zf::S t189 = it187.target;
                  const zf::Path hp247 = zf::Path::one(h188);
                  const zf::Path p248 = zf::Path::cat(p246, hp247);
                  const zf::Path p249 = zf::Path::cat(q162, p248);
                  zf::S s192;
                  {
                    zf::Acc acc196(st);
                    for (zf::Arcs it193(st, t189); it193.next();) {
                      rt.tick();
                      const zf::Label h194 = it193.label;
                      const zf::S t195 = it193.target;
                      const zf::Path hp250 = zf::Path::one(h194);
                      zf::S s198;
                      {
                        zf::Acc acc202(st);
                        for (zf::Arcs it199(st, t195); it199.next();) {
                          rt.tick();
                          const zf::Label h200 = it199.label;
                          const zf::S t201 = it199.target;
                          const zf::Path hp251 = zf::Path::one(h200);
                          const zf::Path p252 = zf::Path::cat(hp250, hp251);
                          zf::S s204;
                          {
                            zf::Acc acc208(st);
                            for (zf::Arcs it205(st, t201); it205.next();) {
                              rt.tick();
                              const zf::Label h206 = it205.label;
                              const zf::S t207 = it205.target;
                              const zf::Path hp253 = zf::Path::one(h206);
                              const zf::Path p254 = zf::Path::cat(p252, hp253);
                              zf::S s210;
                              {
                                zf::Acc acc214(st);
                                for (zf::Arcs it211(st, t207); it211.next();) {
                                  rt.tick();
                                  const zf::Label h212 = it211.label;
                                  const zf::S t213 = it211.target;
                                  const zf::Path hp255 = zf::Path::one(h212);
                                  const zf::Path p256 = zf::Path::cat(p254, hp255);
                                  zf::S s216;
                                  {
                                    zf::Acc acc220(st);
                                    for (zf::Arcs it217(st, t213); it217.next();) {
                                      rt.tick();
                                      const zf::Label h218 = it217.label;
                                      const zf::S t219 = it217.target;
                                      const zf::Path hp257 = zf::Path::one(h218);
                                      const zf::Path p258 = zf::Path::cat(p256, hp257);
                                      zf::S s222;
                                      {
                                        zf::Acc acc226(st);
                                        for (zf::Arcs it223(st, t219); it223.next();) {
                                          rt.tick();
                                          const zf::Label h224 = it223.label;
                                          const zf::S t225 = it223.target;
                                          const zf::Path hp259 = zf::Path::one(h224);
                                          const zf::Path p260 = zf::Path::cat(p258, hp259);
                                          zf::S s228;
                                          {
                                            zf::Acc acc232(st);
                                            for (zf::Arcs it229(st, t225); it229.next();) {
                                              rt.tick();
                                              const zf::Label h230 = it229.label;
                                              const zf::S t231 = it229.target;
                                              const zf::Path hp261 = zf::Path::one(h230);
                                              const zf::Path p262 = zf::Path::cat(p260, hp261);
                                              zf::S s234;
                                              {
                                                zf::Acc acc238(st);
                                                for (zf::Arcs it235(st, t231); it235.next();) {
                                                rt.tick();
                                                const zf::Label h236 = it235.label;
                                                const zf::S t237 = it235.target;
                                                const zf::S s240 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q163), zf::base(t237)))))))))))))))))))))))))))))))))));
                                                const zf::Path hp263 = zf::Path::one(h236);
                                                const zf::Path p264 = zf::Path::cat(p262, hp263);
                                                const zf::Path p265 = zf::Path::cat(p249, p264);
                                                const zf::S r239 = zf::mat(st, zf::wrap(zf::base(s240), p265));
                                                acc238.add(r239);
                                                }
                                                s234 = acc238.done();
                                              }
                                              const zf::S r233 = s234;
                                              acc232.add(r233);
                                            }
                                            s228 = acc232.done();
                                          }
                                          const zf::S r227 = s228;
                                          acc226.add(r227);
                                        }
                                        s222 = acc226.done();
                                      }
                                      const zf::S r221 = s222;
                                      acc220.add(r221);
                                    }
                                    s216 = acc220.done();
                                  }
                                  const zf::S r215 = s216;
                                  acc214.add(r215);
                                }
                                s210 = acc214.done();
                              }
                              const zf::S r209 = s210;
                              acc208.add(r209);
                            }
                            s204 = acc208.done();
                          }
                          const zf::S r203 = s204;
                          acc202.add(r203);
                        }
                        s198 = acc202.done();
                      }
                      const zf::S r197 = s198;
                      acc196.add(r197);
                    }
                    s192 = acc196.done();
                  }
                  const zf::S r191 = s192;
                  acc190.add(r191);
                }
                s186 = acc190.done();
              }
              const zf::S r185 = s186;
              acc184.add(r185);
            }
            s180 = acc184.done();
          }
          const zf::S r179 = s180;
          acc178.add(r179);
        }
        s174 = acc178.done();
      }
      const zf::S r173 = s174;
      acc172.add(r173);
    }
    s168 = acc172.done();
  }
  return s168;
}
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, b2); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp131 = zf::Path::one(h4);
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp132 = zf::Path::one(h10);
          const zf::Path p133 = zf::Path::cat(hp131, hp132);
          zf::S s14;
          {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp134 = zf::Path::one(h16);
              const zf::Path p135 = zf::Path::cat(p133, hp134);
              zf::S s20;
              {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::Path hp136 = zf::Path::one(h22);
                  const zf::Path p137 = zf::Path::cat(p135, hp136);
                  zf::S s26;
                  {
                    zf::Acc acc30(st);
                    for (zf::Arcs it27(st, t23); it27.next();) {
                      rt.tick();
                      const zf::Label h28 = it27.label;
                      const zf::S t29 = it27.target;
                      const zf::Path hp138 = zf::Path::one(h28);
                      const zf::Path p139 = zf::Path::cat(p137, hp138);
                      zf::S s32;
                      {
                        zf::Acc acc36(st);
                        for (zf::Arcs it33(st, t29); it33.next();) {
                          rt.tick();
                          const zf::Label h34 = it33.label;
                          const zf::S t35 = it33.target;
                          const zf::Path hp140 = zf::Path::one(h34);
                          const zf::Path p141 = zf::Path::cat(p139, hp140);
                          zf::S s38;
                          {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t35); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              const zf::Path hp142 = zf::Path::one(h40);
                              const zf::Path p143 = zf::Path::cat(p141, hp142);
                              zf::S s44;
                              {
                                zf::Acc acc48(st);
                                for (zf::Arcs it45(st, t41); it45.next();) {
                                  rt.tick();
                                  const zf::Label h46 = it45.label;
                                  const zf::S t47 = it45.target;
                                  const zf::Path hp144 = zf::Path::one(h46);
                                  const zf::Path p145 = zf::Path::cat(p143, hp144);
                                  zf::S s50;
                                  {
                                    zf::Acc acc54(st);
                                    for (zf::Arcs it51(st, t47); it51.next();) {
                                      rt.tick();
                                      const zf::Label h52 = it51.label;
                                      const zf::S t53 = it51.target;
                                      const zf::Path hp146 = zf::Path::one(h52);
                                      zf::S s56;
                                      {
                                        zf::Acc acc60(st);
                                        for (zf::Arcs it57(st, t53); it57.next();) {
                                          rt.tick();
                                          const zf::Label h58 = it57.label;
                                          const zf::S t59 = it57.target;
                                          const zf::Path hp147 = zf::Path::one(h58);
                                          const zf::Path p148 = zf::Path::cat(hp146, hp147);
                                          zf::S s62;
                                          {
                                            zf::Acc acc66(st);
                                            for (zf::Arcs it63(st, t59); it63.next();) {
                                              rt.tick();
                                              const zf::Label h64 = it63.label;
                                              const zf::S t65 = it63.target;
                                              const zf::Path hp149 = zf::Path::one(h64);
                                              const zf::Path p150 = zf::Path::cat(p148, hp149);
                                              zf::S s68;
                                              {
                                                zf::Acc acc72(st);
                                                for (zf::Arcs it69(st, t65); it69.next();) {
                                                rt.tick();
                                                const zf::Label h70 = it69.label;
                                                const zf::S t71 = it69.target;
                                                const zf::Path hp151 = zf::Path::one(h70);
                                                const zf::Path p152 = zf::Path::cat(p150, hp151);
                                                zf::S s74;
                                                {
                                                zf::Acc acc78(st);
                                                for (zf::Arcs it75(st, t71); it75.next();) {
                                                rt.tick();
                                                const zf::Label h76 = it75.label;
                                                const zf::S t77 = it75.target;
                                                const zf::Path hp153 = zf::Path::one(h76);
                                                const zf::Path p154 = zf::Path::cat(p152, hp153);
                                                zf::S s80;
                                                {
                                                zf::Acc acc84(st);
                                                for (zf::Arcs it81(st, t77); it81.next();) {
                                                rt.tick();
                                                const zf::Label h82 = it81.label;
                                                const zf::S t83 = it81.target;
                                                const zf::Path hp155 = zf::Path::one(h82);
                                                const zf::Path p156 = zf::Path::cat(p154, hp155);
                                                zf::S s86;
                                                {
                                                zf::Acc acc90(st);
                                                for (zf::Arcs it87(st, t83); it87.next();) {
                                                rt.tick();
                                                const zf::Label h88 = it87.label;
                                                const zf::S t89 = it87.target;
                                                const zf::Path hp157 = zf::Path::one(h88);
                                                const zf::Path p158 = zf::Path::cat(p156, hp157);
                                                zf::S s92;
                                                {
                                                zf::Acc acc96(st);
                                                for (zf::Arcs it93(st, t89); it93.next();) {
                                                rt.tick();
                                                const zf::Label h94 = it93.label;
                                                const zf::S t95 = it93.target;
                                                const zf::Path hp159 = zf::Path::one(h94);
                                                const zf::Path p160 = zf::Path::cat(p158, hp159);
                                                const zf::Path p161 = zf::Path::cat(p145, p160);
                                                zf::S s98;
                                                {
                                                zf::Acc acc102(st);
                                                for (zf::Arcs it99(st, t95); it99.next();) {
                                                rt.tick();
                                                const zf::Label h100 = it99.label;
                                                const zf::S t101 = it99.target;
                                                const zf::Path hp123 = zf::Path::one(h100);
                                                zf::S s104;
                                                {
                                                zf::Acc acc108(st);
                                                for (zf::Arcs it105(st, t101); it105.next();) {
                                                rt.tick();
                                                const zf::Label h106 = it105.label;
                                                const zf::S t107 = it105.target;
                                                const zf::Path hp124 = zf::Path::one(h106);
                                                const zf::Path p125 = zf::Path::cat(hp123, hp124);
                                                zf::S s110;
                                                {
                                                zf::Acc acc114(st);
                                                for (zf::Arcs it111(st, t107); it111.next();) {
                                                rt.tick();
                                                const zf::Label h112 = it111.label;
                                                const zf::S t113 = it111.target;
                                                const zf::Path hp126 = zf::Path::one(h112);
                                                const zf::Path p127 = zf::Path::cat(p125, hp126);
                                                zf::S s116;
                                                {
                                                zf::Acc acc120(st);
                                                for (zf::Arcs it117(st, t113); it117.next();) {
                                                rt.tick();
                                                const zf::Label h118 = it117.label;
                                                const zf::S t119 = it117.target;
                                                const zf::Path hp128 = zf::Path::one(h118);
                                                const zf::Path p129 = zf::Path::cat(p127, hp128);
                                                const zf::S s266 = f167(rt, t119, p129, p161, b0, b0, b1, b2);
                                                const zf::S r121 = s266;
                                                acc120.add(r121);
                                                }
                                                s116 = acc120.done();
                                                }
                                                const zf::S r115 = s116;
                                                acc114.add(r115);
                                                }
                                                s110 = acc114.done();
                                                }
                                                const zf::S r109 = s110;
                                                acc108.add(r109);
                                                }
                                                s104 = acc108.done();
                                                }
                                                const zf::S r103 = s104;
                                                acc102.add(r103);
                                                }
                                                s98 = acc102.done();
                                                }
                                                const zf::S r97 = s98;
                                                acc96.add(r97);
                                                }
                                                s92 = acc96.done();
                                                }
                                                const zf::S r91 = s92;
                                                acc90.add(r91);
                                                }
                                                s86 = acc90.done();
                                                }
                                                const zf::S r85 = s86;
                                                acc84.add(r85);
                                                }
                                                s80 = acc84.done();
                                                }
                                                const zf::S r79 = s80;
                                                acc78.add(r79);
                                                }
                                                s74 = acc78.done();
                                                }
                                                const zf::S r73 = s74;
                                                acc72.add(r73);
                                                }
                                                s68 = acc72.done();
                                              }
                                              const zf::S r67 = s68;
                                              acc66.add(r67);
                                            }
                                            s62 = acc66.done();
                                          }
                                          const zf::S r61 = s62;
                                          acc60.add(r61);
                                        }
                                        s56 = acc60.done();
                                      }
                                      const zf::S r55 = s56;
                                      acc54.add(r55);
                                    }
                                    s50 = acc54.done();
                                  }
                                  const zf::S r49 = s50;
                                  acc48.add(r49);
                                }
                                s44 = acc48.done();
                              }
                              const zf::S r43 = s44;
                              acc42.add(r43);
                            }
                            s38 = acc42.done();
                          }
                          const zf::S r37 = s38;
                          acc36.add(r37);
                        }
                        s32 = acc36.done();
                      }
                      const zf::S r31 = s32;
                      acc30.add(r31);
                    }
                    s26 = acc30.done();
                  }
                  const zf::S r25 = s26;
                  acc24.add(r25);
                }
                s20 = acc24.done();
              }
              const zf::S r19 = s20;
              acc18.add(r19);
            }
            s14 = acc18.done();
          }
          const zf::S r13 = s14;
          acc12.add(r13);
        }
        s8 = acc12.done();
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s2 = acc6.done();
  }
  const zf::S s267 = zf::mat(st, zf::sub(zf::base(s2), zf::base(b1)));
  const zf::S s268 = (zf::mat(st, zf::uni(zf::base(b1), zf::base(s267))) == b1 && s267 == b2) ? zf::kEmpty : r0(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s267))), s267);
  return zf::mat(st, zf::uni(zf::base(b1), zf::base(s268)));
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, M[0], M[0], M[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"ac63b834559f34fa283f", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
