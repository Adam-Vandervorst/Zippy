// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key a1cf6529d1c8a3aca362
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.0.0"
//   K[1] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.1.1"
//   K[2] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.0.1"
//   K[3] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1"
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S f169(zf::Rt& rt, zf::S q121, const zf::Path& q129, const zf::Path& q161, zf::S q162, zf::S q164, zf::S q166, zf::S q168);
static zf::S f169(zf::Rt& rt, zf::S q121, const zf::Path& q129, const zf::Path& q161, zf::S q162, zf::S q164, zf::S q166, zf::S q168) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s170;
  zf::Key k280(698535977);
  k280.add(-2047727324);
  k280.add(q121);
  k280.add(q129);
  k280.add(q161);
  k280.add(q162);
  k280.add(q164);
  k280.add(q166);
  k280.add(q168);
  if (!rt.look(k280, s170)) {
    zf::Acc acc174(st);
    for (zf::Arcs it171(st, q121); it171.next();) {
      rt.tick();
      const zf::Label h172 = it171.label;
      const zf::S t173 = it171.target;
      const zf::Path hp242 = zf::Path::one(h172);
      const zf::Path p243 = zf::Path::cat(q129, hp242);
      zf::S s176;
      zf::Key k279(-560295999);
      k279.add(695272511);
      k279.add(t173);
      k279.add(p243);
      k279.add(q161);
      k279.add(q162);
      k279.add(q164);
      k279.add(q166);
      k279.add(q168);
      if (!rt.look(k279, s176)) {
        zf::Acc acc180(st);
        for (zf::Arcs it177(st, t173); it177.next();) {
          rt.tick();
          const zf::Label h178 = it177.label;
          const zf::S t179 = it177.target;
          const zf::Path hp244 = zf::Path::one(h178);
          const zf::Path p245 = zf::Path::cat(p243, hp244);
          zf::S s182;
          zf::Key k278(-1880431826);
          k278.add(1419413342);
          k278.add(t179);
          k278.add(p245);
          k278.add(q161);
          k278.add(q162);
          k278.add(q164);
          k278.add(q166);
          k278.add(q168);
          if (!rt.look(k278, s182)) {
            zf::Acc acc186(st);
            for (zf::Arcs it183(st, t179); it183.next();) {
              rt.tick();
              const zf::Label h184 = it183.label;
              const zf::S t185 = it183.target;
              const zf::Path hp246 = zf::Path::one(h184);
              const zf::Path p247 = zf::Path::cat(p245, hp246);
              zf::S s188;
              zf::Key k277(-1267072994);
              k277.add(-1296576923);
              k277.add(t185);
              k277.add(p247);
              k277.add(q161);
              k277.add(q162);
              k277.add(q164);
              k277.add(q166);
              k277.add(q168);
              if (!rt.look(k277, s188)) {
                zf::Acc acc192(st);
                for (zf::Arcs it189(st, t185); it189.next();) {
                  rt.tick();
                  const zf::Label h190 = it189.label;
                  const zf::S t191 = it189.target;
                  const zf::Path hp248 = zf::Path::one(h190);
                  const zf::Path p249 = zf::Path::cat(p247, hp248);
                  const zf::Path p250 = zf::Path::cat(q161, p249);
                  zf::S s194;
                  zf::Key k276(-60381258);
                  k276.add(-112127259);
                  k276.add(t191);
                  k276.add(p250);
                  k276.add(q162);
                  k276.add(q164);
                  k276.add(q166);
                  k276.add(q168);
                  if (!rt.look(k276, s194)) {
                    zf::Acc acc198(st);
                    for (zf::Arcs it195(st, t191); it195.next();) {
                      rt.tick();
                      const zf::Label h196 = it195.label;
                      const zf::S t197 = it195.target;
                      const zf::Path hp251 = zf::Path::one(h196);
                      zf::S s200;
                      zf::Key k275(530654589);
                      k275.add(-747341705);
                      k275.add(t197);
                      k275.add(hp251);
                      k275.add(p250);
                      k275.add(q162);
                      k275.add(q164);
                      k275.add(q166);
                      k275.add(q168);
                      if (!rt.look(k275, s200)) {
                        zf::Acc acc204(st);
                        for (zf::Arcs it201(st, t197); it201.next();) {
                          rt.tick();
                          const zf::Label h202 = it201.label;
                          const zf::S t203 = it201.target;
                          const zf::Path hp252 = zf::Path::one(h202);
                          const zf::Path p253 = zf::Path::cat(hp251, hp252);
                          zf::S s206;
                          zf::Key k274(717868100);
                          k274.add(2121808344);
                          k274.add(t203);
                          k274.add(p253);
                          k274.add(p250);
                          k274.add(q162);
                          k274.add(q164);
                          k274.add(q166);
                          k274.add(q168);
                          if (!rt.look(k274, s206)) {
                            zf::Acc acc210(st);
                            for (zf::Arcs it207(st, t203); it207.next();) {
                              rt.tick();
                              const zf::Label h208 = it207.label;
                              const zf::S t209 = it207.target;
                              const zf::Path hp254 = zf::Path::one(h208);
                              const zf::Path p255 = zf::Path::cat(p253, hp254);
                              zf::S s212;
                              zf::Key k273(69397285);
                              k273.add(1710253995);
                              k273.add(t209);
                              k273.add(p255);
                              k273.add(p250);
                              k273.add(q162);
                              k273.add(q164);
                              k273.add(q166);
                              k273.add(q168);
                              if (!rt.look(k273, s212)) {
                                zf::Acc acc216(st);
                                for (zf::Arcs it213(st, t209); it213.next();) {
                                  rt.tick();
                                  const zf::Label h214 = it213.label;
                                  const zf::S t215 = it213.target;
                                  const zf::Path hp256 = zf::Path::one(h214);
                                  const zf::Path p257 = zf::Path::cat(p255, hp256);
                                  zf::S s218;
                                  zf::Key k272(-1672724137);
                                  k272.add(-1110761726);
                                  k272.add(t215);
                                  k272.add(p257);
                                  k272.add(p250);
                                  k272.add(q162);
                                  k272.add(q164);
                                  k272.add(q166);
                                  k272.add(q168);
                                  if (!rt.look(k272, s218)) {
                                    zf::Acc acc222(st);
                                    for (zf::Arcs it219(st, t215); it219.next();) {
                                      rt.tick();
                                      const zf::Label h220 = it219.label;
                                      const zf::S t221 = it219.target;
                                      const zf::Path hp258 = zf::Path::one(h220);
                                      const zf::Path p259 = zf::Path::cat(p257, hp258);
                                      zf::S s224;
                                      zf::Key k271(-986509554);
                                      k271.add(-1241000735);
                                      k271.add(t221);
                                      k271.add(p259);
                                      k271.add(p250);
                                      k271.add(q162);
                                      k271.add(q164);
                                      k271.add(q166);
                                      k271.add(q168);
                                      if (!rt.look(k271, s224)) {
                                        zf::Acc acc228(st);
                                        for (zf::Arcs it225(st, t221); it225.next();) {
                                          rt.tick();
                                          const zf::Label h226 = it225.label;
                                          const zf::S t227 = it225.target;
                                          const zf::Path hp260 = zf::Path::one(h226);
                                          const zf::Path p261 = zf::Path::cat(p259, hp260);
                                          zf::S s230;
                                          zf::Key k270(-597781378);
                                          k270.add(1405706956);
                                          k270.add(t227);
                                          k270.add(p261);
                                          k270.add(p250);
                                          k270.add(q162);
                                          k270.add(q164);
                                          k270.add(q166);
                                          k270.add(q168);
                                          if (!rt.look(k270, s230)) {
                                            zf::Acc acc234(st);
                                            for (zf::Arcs it231(st, t227); it231.next();) {
                                              rt.tick();
                                              const zf::Label h232 = it231.label;
                                              const zf::S t233 = it231.target;
                                              const zf::Path hp262 = zf::Path::one(h232);
                                              const zf::Path p263 = zf::Path::cat(p261, hp262);
                                              zf::S s236;
                                              zf::Key k269(417236650);
                                              k269.add(730510665);
                                              k269.add(t233);
                                              k269.add(p263);
                                              k269.add(p250);
                                              k269.add(q162);
                                              k269.add(q164);
                                              k269.add(q166);
                                              k269.add(q168);
                                              if (!rt.look(k269, s236)) {
                                                zf::Acc acc240(st);
                                                for (zf::Arcs it237(st, t233); it237.next();) {
                                                rt.tick();
                                                const zf::Label h238 = it237.label;
                                                const zf::S t239 = it237.target;
                                                const zf::Path hp264 = zf::Path::one(h238);
                                                const zf::Path p265 = zf::Path::cat(p263, hp264);
                                                const zf::Path p266 = zf::Path::cat(p250, p265);
                                                const zf::Path p267 = zf::Path::cat(K[0], p266);
                                                const zf::S s268 = st.unwrap(q162, p267);
                                                const zf::S r241 = zf::mat(st, zf::wrap(zf::inter(zf::sub(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q166), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q164), zf::base(s268))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))), zf::base(s268)), zf::base(q168)), p266));
                                                acc240.add(r241);
                                                }
                                                s236 = acc240.done();
                                                rt.keep(k269, s236);
                                              }
                                              const zf::S r235 = s236;
                                              acc234.add(r235);
                                            }
                                            s230 = acc234.done();
                                            rt.keep(k270, s230);
                                          }
                                          const zf::S r229 = s230;
                                          acc228.add(r229);
                                        }
                                        s224 = acc228.done();
                                        rt.keep(k271, s224);
                                      }
                                      const zf::S r223 = s224;
                                      acc222.add(r223);
                                    }
                                    s218 = acc222.done();
                                    rt.keep(k272, s218);
                                  }
                                  const zf::S r217 = s218;
                                  acc216.add(r217);
                                }
                                s212 = acc216.done();
                                rt.keep(k273, s212);
                              }
                              const zf::S r211 = s212;
                              acc210.add(r211);
                            }
                            s206 = acc210.done();
                            rt.keep(k274, s206);
                          }
                          const zf::S r205 = s206;
                          acc204.add(r205);
                        }
                        s200 = acc204.done();
                        rt.keep(k275, s200);
                      }
                      const zf::S r199 = s200;
                      acc198.add(r199);
                    }
                    s194 = acc198.done();
                    rt.keep(k276, s194);
                  }
                  const zf::S r193 = s194;
                  acc192.add(r193);
                }
                s188 = acc192.done();
                rt.keep(k277, s188);
              }
              const zf::S r187 = s188;
              acc186.add(r187);
            }
            s182 = acc186.done();
            rt.keep(k278, s182);
          }
          const zf::S r181 = s182;
          acc180.add(r181);
        }
        s176 = acc180.done();
        rt.keep(k279, s176);
      }
      const zf::S r175 = s176;
      acc174.add(r175);
    }
    s170 = acc174.done();
    rt.keep(k280, s170);
  }
  return s170;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s163 = st.unwrap(M[1], K[0]);
  const zf::S s165 = st.unwrap(M[1], K[1]);
  const zf::S s167 = st.unwrap(M[1], K[2]);
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      const zf::Path hp130 = zf::Path::one(h3);
      zf::S s7;
      zf::Key k300(-305174378);
      k300.add(1142227668);
      k300.add(t4);
      k300.add(hp130);
      k300.add(M[1]);
      k300.add(s163);
      k300.add(s165);
      k300.add(s167);
      if (!rt.look(k300, s7)) {
        zf::Acc acc11(st);
        for (zf::Arcs it8(st, t4); it8.next();) {
          rt.tick();
          const zf::Label h9 = it8.label;
          const zf::S t10 = it8.target;
          const zf::Path hp131 = zf::Path::one(h9);
          const zf::Path p132 = zf::Path::cat(hp130, hp131);
          zf::S s13;
          zf::Key k299(-1650078154);
          k299.add(1243509532);
          k299.add(t10);
          k299.add(p132);
          k299.add(M[1]);
          k299.add(s163);
          k299.add(s165);
          k299.add(s167);
          if (!rt.look(k299, s13)) {
            zf::Acc acc17(st);
            for (zf::Arcs it14(st, t10); it14.next();) {
              rt.tick();
              const zf::Label h15 = it14.label;
              const zf::S t16 = it14.target;
              const zf::Path hp133 = zf::Path::one(h15);
              const zf::Path p134 = zf::Path::cat(p132, hp133);
              zf::S s19;
              zf::Key k298(1545045183);
              k298.add(-1863396114);
              k298.add(t16);
              k298.add(p134);
              k298.add(M[1]);
              k298.add(s163);
              k298.add(s165);
              k298.add(s167);
              if (!rt.look(k298, s19)) {
                zf::Acc acc23(st);
                for (zf::Arcs it20(st, t16); it20.next();) {
                  rt.tick();
                  const zf::Label h21 = it20.label;
                  const zf::S t22 = it20.target;
                  const zf::Path hp135 = zf::Path::one(h21);
                  const zf::Path p136 = zf::Path::cat(p134, hp135);
                  zf::S s25;
                  zf::Key k297(419423362);
                  k297.add(-111949602);
                  k297.add(t22);
                  k297.add(p136);
                  k297.add(M[1]);
                  k297.add(s163);
                  k297.add(s165);
                  k297.add(s167);
                  if (!rt.look(k297, s25)) {
                    zf::Acc acc29(st);
                    for (zf::Arcs it26(st, t22); it26.next();) {
                      rt.tick();
                      const zf::Label h27 = it26.label;
                      const zf::S t28 = it26.target;
                      const zf::Path hp137 = zf::Path::one(h27);
                      const zf::Path p138 = zf::Path::cat(p136, hp137);
                      zf::S s31;
                      zf::Key k296(-1716621014);
                      k296.add(734807516);
                      k296.add(t28);
                      k296.add(p138);
                      k296.add(M[1]);
                      k296.add(s163);
                      k296.add(s165);
                      k296.add(s167);
                      if (!rt.look(k296, s31)) {
                        zf::Acc acc35(st);
                        for (zf::Arcs it32(st, t28); it32.next();) {
                          rt.tick();
                          const zf::Label h33 = it32.label;
                          const zf::S t34 = it32.target;
                          const zf::Path hp139 = zf::Path::one(h33);
                          const zf::Path p140 = zf::Path::cat(p138, hp139);
                          zf::S s37;
                          zf::Key k295(860566651);
                          k295.add(909279136);
                          k295.add(t34);
                          k295.add(p140);
                          k295.add(M[1]);
                          k295.add(s163);
                          k295.add(s165);
                          k295.add(s167);
                          if (!rt.look(k295, s37)) {
                            zf::Acc acc41(st);
                            for (zf::Arcs it38(st, t34); it38.next();) {
                              rt.tick();
                              const zf::Label h39 = it38.label;
                              const zf::S t40 = it38.target;
                              const zf::Path hp141 = zf::Path::one(h39);
                              const zf::Path p142 = zf::Path::cat(p140, hp141);
                              zf::S s43;
                              zf::Key k294(-1868873984);
                              k294.add(-275720423);
                              k294.add(t40);
                              k294.add(p142);
                              k294.add(M[1]);
                              k294.add(s163);
                              k294.add(s165);
                              k294.add(s167);
                              if (!rt.look(k294, s43)) {
                                zf::Acc acc47(st);
                                for (zf::Arcs it44(st, t40); it44.next();) {
                                  rt.tick();
                                  const zf::Label h45 = it44.label;
                                  const zf::S t46 = it44.target;
                                  const zf::Path hp143 = zf::Path::one(h45);
                                  const zf::Path p144 = zf::Path::cat(p142, hp143);
                                  zf::S s49;
                                  zf::Key k293(-592729334);
                                  k293.add(1579751402);
                                  k293.add(t46);
                                  k293.add(p144);
                                  k293.add(M[1]);
                                  k293.add(s163);
                                  k293.add(s165);
                                  k293.add(s167);
                                  if (!rt.look(k293, s49)) {
                                    zf::Acc acc53(st);
                                    for (zf::Arcs it50(st, t46); it50.next();) {
                                      rt.tick();
                                      const zf::Label h51 = it50.label;
                                      const zf::S t52 = it50.target;
                                      const zf::Path hp145 = zf::Path::one(h51);
                                      zf::S s55;
                                      zf::Key k292(-1581451905);
                                      k292.add(-841784753);
                                      k292.add(t52);
                                      k292.add(hp145);
                                      k292.add(p144);
                                      k292.add(M[1]);
                                      k292.add(s163);
                                      k292.add(s165);
                                      k292.add(s167);
                                      if (!rt.look(k292, s55)) {
                                        zf::Acc acc59(st);
                                        for (zf::Arcs it56(st, t52); it56.next();) {
                                          rt.tick();
                                          const zf::Label h57 = it56.label;
                                          const zf::S t58 = it56.target;
                                          const zf::Path hp146 = zf::Path::one(h57);
                                          const zf::Path p147 = zf::Path::cat(hp145, hp146);
                                          zf::S s61;
                                          zf::Key k291(512654247);
                                          k291.add(-1321712693);
                                          k291.add(t58);
                                          k291.add(p147);
                                          k291.add(p144);
                                          k291.add(M[1]);
                                          k291.add(s163);
                                          k291.add(s165);
                                          k291.add(s167);
                                          if (!rt.look(k291, s61)) {
                                            zf::Acc acc65(st);
                                            for (zf::Arcs it62(st, t58); it62.next();) {
                                              rt.tick();
                                              const zf::Label h63 = it62.label;
                                              const zf::S t64 = it62.target;
                                              const zf::Path hp148 = zf::Path::one(h63);
                                              const zf::Path p149 = zf::Path::cat(p147, hp148);
                                              zf::S s67;
                                              zf::Key k290(953705549);
                                              k290.add(-2093375361);
                                              k290.add(t64);
                                              k290.add(p149);
                                              k290.add(p144);
                                              k290.add(M[1]);
                                              k290.add(s163);
                                              k290.add(s165);
                                              k290.add(s167);
                                              if (!rt.look(k290, s67)) {
                                                zf::Acc acc71(st);
                                                for (zf::Arcs it68(st, t64); it68.next();) {
                                                rt.tick();
                                                const zf::Label h69 = it68.label;
                                                const zf::S t70 = it68.target;
                                                const zf::Path hp150 = zf::Path::one(h69);
                                                const zf::Path p151 = zf::Path::cat(p149, hp150);
                                                zf::S s73;
                                                zf::Key k289(-673390554);
                                                k289.add(-1046712656);
                                                k289.add(t70);
                                                k289.add(p151);
                                                k289.add(p144);
                                                k289.add(M[1]);
                                                k289.add(s163);
                                                k289.add(s165);
                                                k289.add(s167);
                                                if (!rt.look(k289, s73)) {
                                                zf::Acc acc77(st);
                                                for (zf::Arcs it74(st, t70); it74.next();) {
                                                rt.tick();
                                                const zf::Label h75 = it74.label;
                                                const zf::S t76 = it74.target;
                                                const zf::Path hp152 = zf::Path::one(h75);
                                                const zf::Path p153 = zf::Path::cat(p151, hp152);
                                                zf::S s79;
                                                zf::Key k288(1035637279);
                                                k288.add(1476293757);
                                                k288.add(t76);
                                                k288.add(p153);
                                                k288.add(p144);
                                                k288.add(M[1]);
                                                k288.add(s163);
                                                k288.add(s165);
                                                k288.add(s167);
                                                if (!rt.look(k288, s79)) {
                                                zf::Acc acc83(st);
                                                for (zf::Arcs it80(st, t76); it80.next();) {
                                                rt.tick();
                                                const zf::Label h81 = it80.label;
                                                const zf::S t82 = it80.target;
                                                const zf::Path hp154 = zf::Path::one(h81);
                                                const zf::Path p155 = zf::Path::cat(p153, hp154);
                                                zf::S s85;
                                                zf::Key k287(89397357);
                                                k287.add(2115350098);
                                                k287.add(t82);
                                                k287.add(p155);
                                                k287.add(p144);
                                                k287.add(M[1]);
                                                k287.add(s163);
                                                k287.add(s165);
                                                k287.add(s167);
                                                if (!rt.look(k287, s85)) {
                                                zf::Acc acc89(st);
                                                for (zf::Arcs it86(st, t82); it86.next();) {
                                                rt.tick();
                                                const zf::Label h87 = it86.label;
                                                const zf::S t88 = it86.target;
                                                const zf::Path hp156 = zf::Path::one(h87);
                                                const zf::Path p157 = zf::Path::cat(p155, hp156);
                                                zf::S s91;
                                                zf::Key k286(1541420857);
                                                k286.add(1346352987);
                                                k286.add(t88);
                                                k286.add(p157);
                                                k286.add(p144);
                                                k286.add(M[1]);
                                                k286.add(s163);
                                                k286.add(s165);
                                                k286.add(s167);
                                                if (!rt.look(k286, s91)) {
                                                zf::Acc acc95(st);
                                                for (zf::Arcs it92(st, t88); it92.next();) {
                                                rt.tick();
                                                const zf::Label h93 = it92.label;
                                                const zf::S t94 = it92.target;
                                                const zf::Path hp158 = zf::Path::one(h93);
                                                const zf::Path p159 = zf::Path::cat(p157, hp158);
                                                const zf::Path p160 = zf::Path::cat(p144, p159);
                                                zf::S s97;
                                                zf::Key k285(-1739340295);
                                                k285.add(671416895);
                                                k285.add(t94);
                                                k285.add(p160);
                                                k285.add(M[1]);
                                                k285.add(s163);
                                                k285.add(s165);
                                                k285.add(s167);
                                                if (!rt.look(k285, s97)) {
                                                zf::Acc acc101(st);
                                                for (zf::Arcs it98(st, t94); it98.next();) {
                                                rt.tick();
                                                const zf::Label h99 = it98.label;
                                                const zf::S t100 = it98.target;
                                                const zf::Path hp122 = zf::Path::one(h99);
                                                zf::S s103;
                                                zf::Key k284(-5380559);
                                                k284.add(1161754741);
                                                k284.add(t100);
                                                k284.add(hp122);
                                                k284.add(p160);
                                                k284.add(M[1]);
                                                k284.add(s163);
                                                k284.add(s165);
                                                k284.add(s167);
                                                if (!rt.look(k284, s103)) {
                                                zf::Acc acc107(st);
                                                for (zf::Arcs it104(st, t100); it104.next();) {
                                                rt.tick();
                                                const zf::Label h105 = it104.label;
                                                const zf::S t106 = it104.target;
                                                const zf::Path hp123 = zf::Path::one(h105);
                                                const zf::Path p124 = zf::Path::cat(hp122, hp123);
                                                zf::S s109;
                                                zf::Key k283(902389502);
                                                k283.add(770886922);
                                                k283.add(t106);
                                                k283.add(p124);
                                                k283.add(p160);
                                                k283.add(M[1]);
                                                k283.add(s163);
                                                k283.add(s165);
                                                k283.add(s167);
                                                if (!rt.look(k283, s109)) {
                                                zf::Acc acc113(st);
                                                for (zf::Arcs it110(st, t106); it110.next();) {
                                                rt.tick();
                                                const zf::Label h111 = it110.label;
                                                const zf::S t112 = it110.target;
                                                const zf::Path hp125 = zf::Path::one(h111);
                                                const zf::Path p126 = zf::Path::cat(p124, hp125);
                                                zf::S s115;
                                                zf::Key k282(-1015075049);
                                                k282.add(66099257);
                                                k282.add(t112);
                                                k282.add(p126);
                                                k282.add(p160);
                                                k282.add(M[1]);
                                                k282.add(s163);
                                                k282.add(s165);
                                                k282.add(s167);
                                                if (!rt.look(k282, s115)) {
                                                zf::Acc acc119(st);
                                                for (zf::Arcs it116(st, t112); it116.next();) {
                                                rt.tick();
                                                const zf::Label h117 = it116.label;
                                                const zf::S t118 = it116.target;
                                                const zf::Path hp127 = zf::Path::one(h117);
                                                const zf::Path p128 = zf::Path::cat(p126, hp127);
                                                const zf::S s281 = f169(rt, t118, p128, p160, M[1], s163, s165, s167);
                                                const zf::S r120 = s281;
                                                acc119.add(r120);
                                                }
                                                s115 = acc119.done();
                                                  rt.keep(k282, s115);
                                                }
                                                const zf::S r114 = s115;
                                                acc113.add(r114);
                                                }
                                                s109 = acc113.done();
                                                  rt.keep(k283, s109);
                                                }
                                                const zf::S r108 = s109;
                                                acc107.add(r108);
                                                }
                                                s103 = acc107.done();
                                                  rt.keep(k284, s103);
                                                }
                                                const zf::S r102 = s103;
                                                acc101.add(r102);
                                                }
                                                s97 = acc101.done();
                                                  rt.keep(k285, s97);
                                                }
                                                const zf::S r96 = s97;
                                                acc95.add(r96);
                                                }
                                                s91 = acc95.done();
                                                  rt.keep(k286, s91);
                                                }
                                                const zf::S r90 = s91;
                                                acc89.add(r90);
                                                }
                                                s85 = acc89.done();
                                                  rt.keep(k287, s85);
                                                }
                                                const zf::S r84 = s85;
                                                acc83.add(r84);
                                                }
                                                s79 = acc83.done();
                                                  rt.keep(k288, s79);
                                                }
                                                const zf::S r78 = s79;
                                                acc77.add(r78);
                                                }
                                                s73 = acc77.done();
                                                  rt.keep(k289, s73);
                                                }
                                                const zf::S r72 = s73;
                                                acc71.add(r72);
                                                }
                                                s67 = acc71.done();
                                                rt.keep(k290, s67);
                                              }
                                              const zf::S r66 = s67;
                                              acc65.add(r66);
                                            }
                                            s61 = acc65.done();
                                            rt.keep(k291, s61);
                                          }
                                          const zf::S r60 = s61;
                                          acc59.add(r60);
                                        }
                                        s55 = acc59.done();
                                        rt.keep(k292, s55);
                                      }
                                      const zf::S r54 = s55;
                                      acc53.add(r54);
                                    }
                                    s49 = acc53.done();
                                    rt.keep(k293, s49);
                                  }
                                  const zf::S r48 = s49;
                                  acc47.add(r48);
                                }
                                s43 = acc47.done();
                                rt.keep(k294, s43);
                              }
                              const zf::S r42 = s43;
                              acc41.add(r42);
                            }
                            s37 = acc41.done();
                            rt.keep(k295, s37);
                          }
                          const zf::S r36 = s37;
                          acc35.add(r36);
                        }
                        s31 = acc35.done();
                        rt.keep(k296, s31);
                      }
                      const zf::S r30 = s31;
                      acc29.add(r30);
                    }
                    s25 = acc29.done();
                    rt.keep(k297, s25);
                  }
                  const zf::S r24 = s25;
                  acc23.add(r24);
                }
                s19 = acc23.done();
                rt.keep(k298, s19);
              }
              const zf::S r18 = s19;
              acc17.add(r18);
            }
            s13 = acc17.done();
            rt.keep(k299, s13);
          }
          const zf::S r12 = s13;
          acc11.add(r12);
        }
        s7 = acc11.done();
        rt.keep(k300, s7);
      }
      const zf::S r6 = s7;
      acc5.add(r6);
    }
    s1 = acc5.done();
  }
  return zf::mat(st, zf::wrap(zf::base(s1), K[3]));
}
}

static const zf::Program programs[] = {
  {"a1cf6529d1c8a3aca362", &p0::run, 4, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
