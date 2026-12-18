// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 0fe47e461dc874626956
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{102, 101, 104, 102, 1};
static const zf::Path K1{1};
static const zf::Path K2{};
static const zf::Label L0d[] = {0};
static const uint32_t L0e[] = {0};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1};
static const uint32_t L1e[] = {1};
static zf::S L1 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r5(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s158 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p159 = zf::Path::cat(K1, a0);
    s158 = zf::mat(st, zf::single(st, p159));
  }
  zf::S s160;
  {
    zf::Acc acc164(st);
    for (zf::Arcs it161(st, b0); it161.next();) {
      if (it161.label == 1) continue;
      rt.tick();
      const zf::Label h162 = it161.label;
      const zf::S t163 = it161.target;
      const zf::Path hp167 = zf::Path::one(h162);
      zf::S s166 = zf::kEmpty;
      if (zf::has_depth_in(st, t163, 1, {1}, true)) {
        const zf::Path p168 = zf::Path::cat(hp167, K1);
        const zf::Path p169 = zf::Path::cat(p168, a0);
        s166 = zf::mat(st, zf::single(st, p169));
      }
      zf::S s170;
      {
        zf::Acc acc174(st);
        for (zf::Arcs it171(st, t163); it171.next();) {
          if (it171.label == 1) continue;
          rt.tick();
          const zf::Label h172 = it171.label;
          const zf::S t173 = it171.target;
          const zf::Path hp177 = zf::Path::one(h172);
          zf::S s176 = zf::kEmpty;
          if (zf::has_depth_in(st, t173, 1, {1}, true)) {
            const zf::Path p178 = zf::Path::cat(hp167, hp177);
            const zf::Path p179 = zf::Path::cat(p178, K1);
            const zf::Path p180 = zf::Path::cat(p179, a0);
            s176 = zf::mat(st, zf::single(st, p180));
          }
          const zf::Path p188 = zf::Path::cat(hp167, hp177);
          zf::S s181;
          {
            zf::Acc acc185(st);
            for (zf::Arcs it182(st, t173); it182.next();) {
              if (it182.label == 1) continue;
              rt.tick();
              const zf::Label h183 = it182.label;
              const zf::S t184 = it182.target;
              const zf::Path hp189 = zf::Path::one(h183);
              zf::S s187 = zf::kEmpty;
              if (zf::has_depth_in(st, t184, 1, {1}, true)) {
                const zf::Path p190 = zf::Path::cat(p188, hp189);
                const zf::Path p191 = zf::Path::cat(p190, K1);
                const zf::Path p192 = zf::Path::cat(p191, a0);
                s187 = zf::mat(st, zf::single(st, p192));
              }
              const zf::Path p200 = zf::Path::cat(p188, hp189);
              zf::S s193;
              {
                zf::Acc acc197(st);
                for (zf::Arcs it194(st, t184); it194.next();) {
                  if (it194.label == 1) continue;
                  rt.tick();
                  const zf::Label h195 = it194.label;
                  const zf::S t196 = it194.target;
                  const zf::Path hp201 = zf::Path::one(h195);
                  zf::S s199 = zf::kEmpty;
                  if (zf::has_depth_in(st, t196, 1, {1}, true)) {
                    const zf::Path p202 = zf::Path::cat(p200, hp201);
                    const zf::Path p203 = zf::Path::cat(p202, K1);
                    const zf::Path p204 = zf::Path::cat(p203, a0);
                    s199 = zf::mat(st, zf::single(st, p204));
                  }
                  const zf::S r198 = s199;
                  acc197.add(r198);
                }
                s193 = acc197.done();
              }
              const zf::S r186 = zf::mat(st, zf::uni(zf::base(s187), zf::base(s193)));
              acc185.add(r186);
            }
            s181 = acc185.done();
          }
          const zf::S r175 = zf::mat(st, zf::uni(zf::base(s176), zf::base(s181)));
          acc174.add(r175);
        }
        s170 = acc174.done();
      }
      const zf::S r165 = zf::mat(st, zf::uni(zf::base(s166), zf::base(s170)));
      acc164.add(r165);
    }
    s160 = acc164.done();
  }
  return zf::mat(st, zf::uni(zf::base(s158), zf::base(s160)));
}
static zf::S r1(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s205 = st.take(b2, 0, 1u);
  const zf::S s206 = r2(rt, K2, s205, b1, b0, b2);
  return s206;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s207;
  {
    zf::Acc acc211(st);
    for (zf::Arcs it208(st, b0); it208.next();) {
      if (!(it208.label == 1)) continue;
      rt.tick();
      const zf::Label h209 = it208.label;
      const zf::S t210 = it208.target;
      const zf::Path p213 = zf::Path::cat(a0, K1);
      const zf::S s214 = r3(rt, p213, t210, b1, b2, b3);
      const zf::S r212 = s214;
      acc211.add(r212);
    }
    s207 = acc211.done();
  }
  zf::S s215;
  {
    zf::Acc acc219(st);
    for (zf::Arcs it216(st, b0); it216.next();) {
      if (it216.label == 1) continue;
      rt.tick();
      const zf::Label h217 = it216.label;
      const zf::S t218 = it216.target;
      const zf::Path hp221 = zf::Path::one(h217);
      const zf::Path p222 = zf::Path::cat(a0, hp221);
      const zf::S s223 = r4(rt, p222, t218, b1, b2, b3);
      const zf::S r220 = s223;
      acc219.add(r220);
    }
    s215 = acc219.done();
  }
  return zf::mat(st, zf::uni(zf::base(s207), zf::base(s215)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s224 = zf::mat(st, zf::single(st, a0));
  const zf::S s225 = r5(rt, b2, b3, s224);
  const zf::S s226 = r5(rt, b1, b3, s224);
  const zf::S s227 = zf::mat(st, zf::sub(zf::inter(zf::base(s225), zf::base(s226)), zf::base(s224)));
  const zf::S s228 = r1(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s225), zf::base(s226))));
  const zf::S s229 = r1(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s226), zf::base(s225))));
  const zf::S s230 = r1(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s225)), zf::base(s226))));
  return zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s227), a0)), s228, s229, s230}));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s231;
  {
    zf::Acc acc235(st);
    for (zf::Arcs it232(st, b0); it232.next();) {
      if (!(it232.label == 1)) continue;
      rt.tick();
      const zf::Label h233 = it232.label;
      const zf::S t234 = it232.target;
      const zf::Path p237 = zf::Path::cat(a0, K1);
      const zf::S s238 = r3(rt, p237, t234, b1, b2, b3);
      const zf::S r236 = s238;
      acc235.add(r236);
    }
    s231 = acc235.done();
  }
  zf::S s239;
  {
    zf::Acc acc243(st);
    for (zf::Arcs it240(st, b0); it240.next();) {
      if (it240.label == 1) continue;
      rt.tick();
      const zf::Label h241 = it240.label;
      const zf::S t242 = it240.target;
      const zf::Path hp245 = zf::Path::one(h241);
      const zf::Path p246 = zf::Path::cat(a0, hp245);
      const zf::S s247 = r6(rt, p246, t242, b1, b2, b3);
      const zf::S r244 = s247;
      acc243.add(r244);
    }
    s239 = acc243.done();
  }
  return zf::mat(st, zf::uni(zf::base(s231), zf::base(s239)));
}
static zf::S r5(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s248;
  {
    zf::S cur249 = b2;
    zf::S delta250 = b2;
    for (;;) {
      rt.tick();
      const zf::S s253 = zf::mat(st, zf::res(st, zf::base(b0), zf::inter(zf::base(delta250), zf::base(b1))));
      zf::S s252;
      {
        zf::Acc acc257(st);
        for (zf::Arcs it254(st, s253); it254.next();) {
          if (!(it254.label == 1)) continue;
          rt.tick();
          const zf::Label h255 = it254.label;
          const zf::S t256 = it254.target;
          const zf::S r258 = t256;
          acc257.add(r258);
        }
        s252 = acc257.done();
      }
      zf::S s259;
      {
        zf::Acc acc263(st);
        for (zf::Arcs it260(st, s253); it260.next();) {
          if (it260.label == 1) continue;
          rt.tick();
          const zf::Label h261 = it260.label;
          const zf::S t262 = it260.target;
          zf::S s265;
          {
            zf::Acc acc269(st);
            for (zf::Arcs it266(st, t262); it266.next();) {
              if (!(it266.label == 1)) continue;
              rt.tick();
              const zf::Label h267 = it266.label;
              const zf::S t268 = it266.target;
              const zf::S r270 = t268;
              acc269.add(r270);
            }
            s265 = acc269.done();
          }
          zf::S s271;
          {
            zf::Acc acc275(st);
            for (zf::Arcs it272(st, t262); it272.next();) {
              if (it272.label == 1) continue;
              rt.tick();
              const zf::Label h273 = it272.label;
              const zf::S t274 = it272.target;
              zf::S s277;
              {
                zf::Acc acc281(st);
                for (zf::Arcs it278(st, t274); it278.next();) {
                  if (!(it278.label == 1)) continue;
                  rt.tick();
                  const zf::Label h279 = it278.label;
                  const zf::S t280 = it278.target;
                  const zf::S r282 = t280;
                  acc281.add(r282);
                }
                s277 = acc281.done();
              }
              zf::S s283;
              {
                zf::Acc acc287(st);
                for (zf::Arcs it284(st, t274); it284.next();) {
                  if (it284.label == 1) continue;
                  rt.tick();
                  const zf::Label h285 = it284.label;
                  const zf::S t286 = it284.target;
                  zf::S s289;
                  {
                    zf::Acc acc293(st);
                    for (zf::Arcs it290(st, t286); it290.next();) {
                      if (!(it290.label == 1)) continue;
                      rt.tick();
                      const zf::Label h291 = it290.label;
                      const zf::S t292 = it290.target;
                      const zf::S r294 = t292;
                      acc293.add(r294);
                    }
                    s289 = acc293.done();
                  }
                  zf::S s295;
                  {
                    zf::Acc acc299(st);
                    for (zf::Arcs it296(st, t286); it296.next();) {
                      if (it296.label == 1) continue;
                      rt.tick();
                      const zf::Label h297 = it296.label;
                      const zf::S t298 = it296.target;
                      zf::S s301;
                      {
                        zf::Acc acc305(st);
                        for (zf::Arcs it302(st, t298); it302.next();) {
                          if (!(it302.label == 1)) continue;
                          rt.tick();
                          const zf::Label h303 = it302.label;
                          const zf::S t304 = it302.target;
                          const zf::S r306 = t304;
                          acc305.add(r306);
                        }
                        s301 = acc305.done();
                      }
                      const zf::S r300 = s301;
                      acc299.add(r300);
                    }
                    s295 = acc299.done();
                  }
                  const zf::S r288 = zf::mat(st, zf::uni(zf::base(s289), zf::base(s295)));
                  acc287.add(r288);
                }
                s283 = acc287.done();
              }
              const zf::S r276 = zf::mat(st, zf::uni(zf::base(s277), zf::base(s283)));
              acc275.add(r276);
            }
            s271 = acc275.done();
          }
          const zf::S r264 = zf::mat(st, zf::uni(zf::base(s265), zf::base(s271)));
          acc263.add(r264);
        }
        s259 = acc263.done();
      }
      const zf::S step251 = zf::mat(st, zf::inter(zf::union_of({delta250, s252, s259}), zf::base(b1)));
      delta250 = st.sub(step251, cur249);
      if (delta250 == zf::kEmpty) break;
      cur249 = st.uni(cur249, delta250);
    }
    s248 = cur249;
  }
  return s248;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s307;
  {
    zf::Acc acc311(st);
    for (zf::Arcs it308(st, b0); it308.next();) {
      if (!(it308.label == 1)) continue;
      rt.tick();
      const zf::Label h309 = it308.label;
      const zf::S t310 = it308.target;
      const zf::Path p313 = zf::Path::cat(a0, K1);
      const zf::S s314 = r3(rt, p313, t310, b1, b2, b3);
      const zf::S r312 = s314;
      acc311.add(r312);
    }
    s307 = acc311.done();
  }
  zf::S s315;
  {
    zf::Acc acc319(st);
    for (zf::Arcs it316(st, b0); it316.next();) {
      if (it316.label == 1) continue;
      rt.tick();
      const zf::Label h317 = it316.label;
      const zf::S t318 = it316.target;
      const zf::Path hp321 = zf::Path::one(h317);
      const zf::Path p322 = zf::Path::cat(a0, hp321);
      const zf::S s323 = r7(rt, p322, t318, b1, b2, b3);
      const zf::S r320 = s323;
      acc319.add(r320);
    }
    s315 = acc319.done();
  }
  return zf::mat(st, zf::uni(zf::base(s307), zf::base(s315)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s324;
  {
    zf::Acc acc328(st);
    for (zf::Arcs it325(st, b0); it325.next();) {
      if (!(it325.label == 1)) continue;
      rt.tick();
      const zf::Label h326 = it325.label;
      const zf::S t327 = it325.target;
      const zf::Path p330 = zf::Path::cat(a0, K1);
      const zf::S s331 = r3(rt, p330, t327, b1, b2, b3);
      const zf::S r329 = s331;
      acc328.add(r329);
    }
    s324 = acc328.done();
  }
  zf::S s332;
  {
    zf::Acc acc336(st);
    for (zf::Arcs it333(st, b0); it333.next();) {
      if (it333.label == 1) continue;
      rt.tick();
      const zf::Label h334 = it333.label;
      const zf::S t335 = it333.target;
      const zf::Path hp338 = zf::Path::one(h334);
      const zf::Path p339 = zf::Path::cat(a0, hp338);
      const zf::S s340 = r8(rt, p339, t335, b1, b2, b3);
      const zf::S r337 = s340;
      acc336.add(r337);
    }
    s332 = acc336.done();
  }
  return zf::mat(st, zf::uni(zf::base(s324), zf::base(s332)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s341;
  {
    zf::Acc acc345(st);
    for (zf::Arcs it342(st, b0); it342.next();) {
      if (!(it342.label == 1)) continue;
      rt.tick();
      const zf::Label h343 = it342.label;
      const zf::S t344 = it342.target;
      const zf::Path p347 = zf::Path::cat(a0, K1);
      const zf::S s348 = r3(rt, p347, t344, b1, b2, b3);
      const zf::S r346 = s348;
      acc345.add(r346);
    }
    s341 = acc345.done();
  }
  return s341;
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K0);
  zf::S s2;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s1); it3.next();) {
      if (!(it3.label == 1)) continue;
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::S s8 = r0(rt, K1, t5);
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s2 = acc6.done();
  }
  zf::S s9;
  {
    zf::Acc acc13(st);
    for (zf::Arcs it10(st, s1); it10.next();) {
      if (it10.label == 1) continue;
      rt.tick();
      const zf::Label h11 = it10.label;
      const zf::S t12 = it10.target;
      const zf::Path hp21 = zf::Path::one(h11);
      zf::S s15;
      {
        zf::Acc acc19(st);
        for (zf::Arcs it16(st, t12); it16.next();) {
          if (!(it16.label == 1)) continue;
          rt.tick();
          const zf::Label h17 = it16.label;
          const zf::S t18 = it16.target;
          const zf::Path p22 = zf::Path::cat(hp21, K1);
          const zf::S s23 = r0(rt, p22, t18);
          const zf::S r20 = s23;
          acc19.add(r20);
        }
        s15 = acc19.done();
      }
      zf::S s24;
      {
        zf::Acc acc28(st);
        for (zf::Arcs it25(st, t12); it25.next();) {
          if (it25.label == 1) continue;
          rt.tick();
          const zf::Label h26 = it25.label;
          const zf::S t27 = it25.target;
          const zf::Path hp36 = zf::Path::one(h26);
          const zf::Path p37 = zf::Path::cat(hp21, hp36);
          zf::S s30;
          {
            zf::Acc acc34(st);
            for (zf::Arcs it31(st, t27); it31.next();) {
              if (!(it31.label == 1)) continue;
              rt.tick();
              const zf::Label h32 = it31.label;
              const zf::S t33 = it31.target;
              const zf::Path p38 = zf::Path::cat(p37, K1);
              const zf::S s39 = r0(rt, p38, t33);
              const zf::S r35 = s39;
              acc34.add(r35);
            }
            s30 = acc34.done();
          }
          zf::S s40;
          {
            zf::Acc acc44(st);
            for (zf::Arcs it41(st, t27); it41.next();) {
              if (it41.label == 1) continue;
              rt.tick();
              const zf::Label h42 = it41.label;
              const zf::S t43 = it41.target;
              const zf::Path hp52 = zf::Path::one(h42);
              const zf::Path p53 = zf::Path::cat(p37, hp52);
              zf::S s46;
              {
                zf::Acc acc50(st);
                for (zf::Arcs it47(st, t43); it47.next();) {
                  if (!(it47.label == 1)) continue;
                  rt.tick();
                  const zf::Label h48 = it47.label;
                  const zf::S t49 = it47.target;
                  const zf::Path p54 = zf::Path::cat(p53, K1);
                  const zf::S s55 = r0(rt, p54, t49);
                  const zf::S r51 = s55;
                  acc50.add(r51);
                }
                s46 = acc50.done();
              }
              zf::S s56;
              {
                zf::Acc acc60(st);
                for (zf::Arcs it57(st, t43); it57.next();) {
                  if (it57.label == 1) continue;
                  rt.tick();
                  const zf::Label h58 = it57.label;
                  const zf::S t59 = it57.target;
                  const zf::Path hp68 = zf::Path::one(h58);
                  zf::S s62;
                  {
                    zf::Acc acc66(st);
                    for (zf::Arcs it63(st, t59); it63.next();) {
                      if (!(it63.label == 1)) continue;
                      rt.tick();
                      const zf::Label h64 = it63.label;
                      const zf::S t65 = it63.target;
                      const zf::Path p69 = zf::Path::cat(p53, hp68);
                      const zf::Path p70 = zf::Path::cat(p69, K1);
                      const zf::S s71 = r0(rt, p70, t65);
                      const zf::S r67 = s71;
                      acc66.add(r67);
                    }
                    s62 = acc66.done();
                  }
                  const zf::S r61 = s62;
                  acc60.add(r61);
                }
                s56 = acc60.done();
              }
              const zf::S r45 = zf::mat(st, zf::uni(zf::base(s46), zf::base(s56)));
              acc44.add(r45);
            }
            s40 = acc44.done();
          }
          const zf::S r29 = zf::mat(st, zf::uni(zf::base(s30), zf::base(s40)));
          acc28.add(r29);
        }
        s24 = acc28.done();
      }
      const zf::S r14 = zf::mat(st, zf::uni(zf::base(s15), zf::base(s24)));
      acc13.add(r14);
    }
    s9 = acc13.done();
  }
  const zf::S s72 = zf::mat(st, zf::uni(zf::base(s2), zf::base(s9)));
  const zf::S s73 = zf::has_depth_in(st, s1, 1, {1}, true) ? L0 : zf::kEmpty;
  const zf::S s74 = zf::has_depth_in(st, s72, 1, {1}, true) ? L0 : zf::kEmpty;
  zf::S s75;
  {
    zf::Acc acc79(st);
    for (zf::Arcs it76(st, s1); it76.next();) {
      if (it76.label == 1) continue;
      rt.tick();
      const zf::Label h77 = it76.label;
      const zf::S t78 = it76.target;
      const zf::Path hp82 = zf::Path::one(h77);
      zf::S s81 = zf::kEmpty;
      if (zf::has_depth_in(st, t78, 1, {1}, true)) {
        const zf::Path p83 = zf::Path::cat(hp82, K1);
        s81 = zf::mat(st, zf::single(st, p83));
      }
      zf::S s84;
      {
        zf::Acc acc88(st);
        for (zf::Arcs it85(st, t78); it85.next();) {
          if (it85.label == 1) continue;
          rt.tick();
          const zf::Label h86 = it85.label;
          const zf::S t87 = it85.target;
          const zf::Path hp91 = zf::Path::one(h86);
          zf::S s90 = zf::kEmpty;
          if (zf::has_depth_in(st, t87, 1, {1}, true)) {
            const zf::Path p92 = zf::Path::cat(hp82, hp91);
            const zf::Path p93 = zf::Path::cat(p92, K1);
            s90 = zf::mat(st, zf::single(st, p93));
          }
          const zf::Path p101 = zf::Path::cat(hp82, hp91);
          zf::S s94;
          {
            zf::Acc acc98(st);
            for (zf::Arcs it95(st, t87); it95.next();) {
              if (it95.label == 1) continue;
              rt.tick();
              const zf::Label h96 = it95.label;
              const zf::S t97 = it95.target;
              const zf::Path hp102 = zf::Path::one(h96);
              zf::S s100 = zf::kEmpty;
              if (zf::has_depth_in(st, t97, 1, {1}, true)) {
                const zf::Path p103 = zf::Path::cat(p101, hp102);
                const zf::Path p104 = zf::Path::cat(p103, K1);
                s100 = zf::mat(st, zf::single(st, p104));
              }
              const zf::Path p112 = zf::Path::cat(p101, hp102);
              zf::S s105;
              {
                zf::Acc acc109(st);
                for (zf::Arcs it106(st, t97); it106.next();) {
                  if (it106.label == 1) continue;
                  rt.tick();
                  const zf::Label h107 = it106.label;
                  const zf::S t108 = it106.target;
                  const zf::Path hp113 = zf::Path::one(h107);
                  zf::S s111 = zf::kEmpty;
                  if (zf::has_depth_in(st, t108, 1, {1}, true)) {
                    const zf::Path p114 = zf::Path::cat(p112, hp113);
                    const zf::Path p115 = zf::Path::cat(p114, K1);
                    s111 = zf::mat(st, zf::single(st, p115));
                  }
                  const zf::S r110 = s111;
                  acc109.add(r110);
                }
                s105 = acc109.done();
              }
              const zf::S r99 = zf::mat(st, zf::uni(zf::base(s100), zf::base(s105)));
              acc98.add(r99);
            }
            s94 = acc98.done();
          }
          const zf::S r89 = zf::mat(st, zf::uni(zf::base(s90), zf::base(s94)));
          acc88.add(r89);
        }
        s84 = acc88.done();
      }
      const zf::S r80 = zf::mat(st, zf::uni(zf::base(s81), zf::base(s84)));
      acc79.add(r80);
    }
    s75 = acc79.done();
  }
  zf::S s116;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, s72); it117.next();) {
      if (it117.label == 1) continue;
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      const zf::Path hp123 = zf::Path::one(h118);
      zf::S s122 = zf::kEmpty;
      if (zf::has_depth_in(st, t119, 1, {1}, true)) {
        const zf::Path p124 = zf::Path::cat(hp123, K1);
        s122 = zf::mat(st, zf::single(st, p124));
      }
      zf::S s125;
      {
        zf::Acc acc129(st);
        for (zf::Arcs it126(st, t119); it126.next();) {
          if (it126.label == 1) continue;
          rt.tick();
          const zf::Label h127 = it126.label;
          const zf::S t128 = it126.target;
          const zf::Path hp132 = zf::Path::one(h127);
          zf::S s131 = zf::kEmpty;
          if (zf::has_depth_in(st, t128, 1, {1}, true)) {
            const zf::Path p133 = zf::Path::cat(hp123, hp132);
            const zf::Path p134 = zf::Path::cat(p133, K1);
            s131 = zf::mat(st, zf::single(st, p134));
          }
          const zf::Path p142 = zf::Path::cat(hp123, hp132);
          zf::S s135;
          {
            zf::Acc acc139(st);
            for (zf::Arcs it136(st, t128); it136.next();) {
              if (it136.label == 1) continue;
              rt.tick();
              const zf::Label h137 = it136.label;
              const zf::S t138 = it136.target;
              const zf::Path hp143 = zf::Path::one(h137);
              zf::S s141 = zf::kEmpty;
              if (zf::has_depth_in(st, t138, 1, {1}, true)) {
                const zf::Path p144 = zf::Path::cat(p142, hp143);
                const zf::Path p145 = zf::Path::cat(p144, K1);
                s141 = zf::mat(st, zf::single(st, p145));
              }
              const zf::Path p153 = zf::Path::cat(p142, hp143);
              zf::S s146;
              {
                zf::Acc acc150(st);
                for (zf::Arcs it147(st, t138); it147.next();) {
                  if (it147.label == 1) continue;
                  rt.tick();
                  const zf::Label h148 = it147.label;
                  const zf::S t149 = it147.target;
                  const zf::Path hp154 = zf::Path::one(h148);
                  zf::S s152 = zf::kEmpty;
                  if (zf::has_depth_in(st, t149, 1, {1}, true)) {
                    const zf::Path p155 = zf::Path::cat(p153, hp154);
                    const zf::Path p156 = zf::Path::cat(p155, K1);
                    s152 = zf::mat(st, zf::single(st, p156));
                  }
                  const zf::S r151 = s152;
                  acc150.add(r151);
                }
                s146 = acc150.done();
              }
              const zf::S r140 = zf::mat(st, zf::uni(zf::base(s141), zf::base(s146)));
              acc139.add(r140);
            }
            s135 = acc139.done();
          }
          const zf::S r130 = zf::mat(st, zf::uni(zf::base(s131), zf::base(s135)));
          acc129.add(r130);
        }
        s125 = acc129.done();
      }
      const zf::S r121 = zf::mat(st, zf::uni(zf::base(s122), zf::base(s125)));
      acc120.add(r121);
    }
    s116 = acc120.done();
  }
  const zf::S s157 = r1(rt, s1, s72, zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::uni(zf::base(s73), zf::base(s74)), L1)), s75, s116})));
  return s157;
}
}

static const zf::Program programs[] = {
  {"0fe47e461dc874626956", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
