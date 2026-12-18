// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key d006151e015ca77bb0e4
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1};
static const zf::Path K1{50, 1};
static const zf::Path K2{53, 1};
static const zf::Path K3{51, 1};
static const zf::Path K4{1, 1};
static const zf::Path K5{52, 1};
static const zf::Label L0d[] = {50, 1, 51, 1, 52, 1, 53, 1};
static const uint32_t L0e[] = {2, 4, 6, 8};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {50, 1, 50, 1, 51, 1, 50, 1, 51, 1, 51, 1, 52, 1, 50, 1, 52, 1, 51, 1, 52, 1, 52, 1, 53, 1, 50, 1, 53, 1, 51, 1, 53, 1, 52, 1, 53, 1, 53, 1};
static const uint32_t L1e[] = {4, 8, 12, 16, 20, 24, 28, 32, 36, 40};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1};
static const uint32_t L2e[] = {1};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {50, 1, 50, 1, 51, 1, 50, 1, 51, 1, 52, 1, 50, 1, 52, 1, 53, 1, 50, 1, 53, 1, 54, 1, 51, 1, 50, 1, 52, 1, 51, 1, 51, 1, 53, 1, 51, 1, 52, 1, 54, 1, 51, 1, 53, 1, 55, 1, 52, 1, 50, 1, 53, 1, 52, 1, 51, 1, 54, 1, 52, 1, 52, 1, 55, 1, 52, 1, 53, 1, 56, 1, 53, 1, 50, 1, 54, 1, 53, 1, 51, 1, 55, 1, 53, 1, 52, 1, 56, 1, 53, 1, 53, 1, 57, 1};
static const uint32_t L3e[] = {6, 12, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72, 78, 84, 90, 96};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {50, 1, 50, 1, 49, 1, 51, 1, 50, 1, 50, 1, 51, 1, 51, 1, 49, 1, 52, 1, 50, 1, 51, 1, 52, 1, 51, 1, 50, 1, 52, 1, 52, 1, 49, 1, 53, 1, 50, 1, 52, 1, 53, 1, 51, 1, 51, 1, 53, 1, 52, 1, 50, 1, 53, 1, 53, 1, 49, 1};
static const uint32_t L4e[] = {6, 12, 18, 24, 30, 36, 42, 48, 54, 60};
static zf::S L4 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s194 = st.unwrap(L1, a2);
  zf::S s195 = zf::kEmpty;
  if (zf::has_depth_in(st, s194, 1, {1}, true)) {
    const zf::Path p196 = zf::Path::cat(K0, a0);
    const zf::Path p197 = zf::Path::cat(a1, K0);
    const zf::S s198 = st.unwrap(L3, p197);
    const zf::S s199 = st.unwrap(L4, p197);
    const zf::Path p200 = zf::Path::cat(a0, K0);
    const zf::S s201 = st.unwrap(L3, p200);
    const zf::S s202 = st.unwrap(L4, p200);
    s195 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L2), a1)), zf::mat(st, zf::single(st, p196)), zf::mat(st, zf::cat(zf::uni(zf::base(s198), zf::base(s199)), zf::mat(st, zf::uni(zf::base(s201), zf::base(s202)))))}));
  }
  zf::S m213 = zf::kUnset;
  auto mk214 = [&]() -> zf::S {
    const zf::S s215 = zf::mat(st, zf::single(st, a0));
    return s215;
  };
  zf::S m216 = zf::kUnset;
  auto mk217 = [&]() -> zf::S {
    const zf::S s218 = st.unwrap(L3, a1);
    return s218;
  };
  zf::S m220 = zf::kUnset;
  auto mk221 = [&]() -> zf::S {
    const zf::S s222 = st.unwrap(L4, a1);
    return s222;
  };
  zf::S m224 = zf::kUnset;
  auto mk225 = [&]() -> zf::S {
    const zf::S s226 = st.unwrap(L3, a0);
    return s226;
  };
  zf::S m228 = zf::kUnset;
  auto mk229 = [&]() -> zf::S {
    const zf::S s230 = st.unwrap(L4, a0);
    return s230;
  };
  zf::S s203;
  {
    zf::Acc acc207(st);
    for (zf::Arcs it204(st, s194); it204.next();) {
      if (it204.label == 1) continue;
      rt.tick();
      const zf::Label h205 = it204.label;
      const zf::S t206 = it204.target;
      const zf::Path hp210 = zf::Path::one(h205);
      zf::S s209 = zf::kEmpty;
      if (zf::has_depth_in(st, t206, 1, {1}, true)) {
        const zf::Path p211 = zf::Path::cat(hp210, K0);
        const zf::S s212 = zf::mat(st, zf::single(st, p211));
        if (m213 == zf::kUnset) m213 = mk214();
        if (m216 == zf::kUnset) m216 = mk217();
        const zf::S s219 = st.unwrap(m216, p211);
        if (m220 == zf::kUnset) m220 = mk221();
        const zf::S s223 = st.unwrap(m220, p211);
        if (m224 == zf::kUnset) m224 = mk225();
        const zf::S s227 = st.unwrap(m224, p211);
        if (m228 == zf::kUnset) m228 = mk229();
        const zf::S s231 = st.unwrap(m228, p211);
        s209 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s212), a1)), zf::mat(st, zf::wrap(zf::base(m213), p211)), zf::mat(st, zf::cat(zf::uni(zf::base(s219), zf::base(s223)), zf::mat(st, zf::uni(zf::base(s227), zf::base(s231)))))}));
      }
      const zf::S r208 = s209;
      acc207.add(r208);
    }
    s203 = acc207.done();
  }
  return zf::mat(st, zf::inter(zf::uni(zf::base(s195), zf::base(s203)), zf::cat(zf::base(s194), s194)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s232;
  {
    zf::Acc acc236(st);
    for (zf::Arcs it233(st, b0); it233.next();) {
      if (!(it233.label == 1)) continue;
      rt.tick();
      const zf::Label h234 = it233.label;
      const zf::S t235 = it233.target;
      const zf::S s238 = st.unwrap(t235, K5);
      const zf::S s239 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s238)));
      zf::S s240 = zf::kEmpty;
      if (zf::has_depth_in(st, s239, 1, {1}, true)) {
        const zf::S s241 = zf::mat(st, zf::uni(zf::base(b1), zf::base(t235)));
        const zf::Path p242 = zf::Path::cat(a0, K0);
        const zf::Path p243 = zf::Path::cat(K0, p242);
        s240 = zf::mat(st, zf::wrap(zf::base(s241), p243));
      }
      const zf::Path p255 = zf::Path::cat(a0, K0);
      zf::S s244;
      {
        zf::Acc acc248(st);
        for (zf::Arcs it245(st, s239); it245.next();) {
          if (it245.label == 1) continue;
          rt.tick();
          const zf::Label h246 = it245.label;
          const zf::S t247 = it245.target;
          const zf::Path hp251 = zf::Path::one(h246);
          zf::S s250 = zf::kEmpty;
          if (zf::has_depth_in(st, t247, 1, {1}, true)) {
            const zf::S s252 = st.unwrap(b2, hp251);
            const zf::S s253 = zf::mat(st, zf::uni(zf::base(s252), zf::base(t235)));
            const zf::Path p254 = zf::Path::cat(hp251, K0);
            const zf::Path p256 = zf::Path::cat(p254, p255);
            s250 = zf::mat(st, zf::wrap(zf::base(s253), p256));
          }
          const zf::S r249 = s250;
          acc248.add(r249);
        }
        s244 = acc248.done();
      }
      const zf::S r237 = zf::mat(st, zf::uni(zf::base(s240), zf::base(s244)));
      acc236.add(r237);
    }
    s232 = acc236.done();
  }
  zf::S s257;
  {
    zf::Acc acc261(st);
    for (zf::Arcs it258(st, b0); it258.next();) {
      if (it258.label == 1) continue;
      rt.tick();
      const zf::Label h259 = it258.label;
      const zf::S t260 = it258.target;
      const zf::Path hp273 = zf::Path::one(h259);
      zf::S s263;
      {
        zf::Acc acc267(st);
        for (zf::Arcs it264(st, t260); it264.next();) {
          if (!(it264.label == 1)) continue;
          rt.tick();
          const zf::Label h265 = it264.label;
          const zf::S t266 = it264.target;
          const zf::S s269 = st.unwrap(t266, K5);
          const zf::S s270 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s269)));
          zf::S s271 = zf::kEmpty;
          if (zf::has_depth_in(st, s270, 1, {1}, true)) {
            const zf::S s272 = zf::mat(st, zf::uni(zf::base(b1), zf::base(t266)));
            const zf::Path p274 = zf::Path::cat(hp273, K0);
            const zf::Path p275 = zf::Path::cat(a0, p274);
            const zf::Path p276 = zf::Path::cat(K0, p275);
            s271 = zf::mat(st, zf::wrap(zf::base(s272), p276));
          }
          const zf::Path p288 = zf::Path::cat(hp273, K0);
          const zf::Path p289 = zf::Path::cat(a0, p288);
          zf::S s277;
          {
            zf::Acc acc281(st);
            for (zf::Arcs it278(st, s270); it278.next();) {
              if (it278.label == 1) continue;
              rt.tick();
              const zf::Label h279 = it278.label;
              const zf::S t280 = it278.target;
              const zf::Path hp284 = zf::Path::one(h279);
              zf::S s283 = zf::kEmpty;
              if (zf::has_depth_in(st, t280, 1, {1}, true)) {
                const zf::S s285 = st.unwrap(b3, hp284);
                const zf::S s286 = zf::mat(st, zf::uni(zf::base(s285), zf::base(t266)));
                const zf::Path p287 = zf::Path::cat(hp284, K0);
                const zf::Path p290 = zf::Path::cat(p287, p289);
                s283 = zf::mat(st, zf::wrap(zf::base(s286), p290));
              }
              const zf::S r282 = s283;
              acc281.add(r282);
            }
            s277 = acc281.done();
          }
          const zf::S r268 = zf::mat(st, zf::uni(zf::base(s271), zf::base(s277)));
          acc267.add(r268);
        }
        s263 = acc267.done();
      }
      const zf::S r262 = s263;
      acc261.add(r262);
    }
    s257 = acc261.done();
  }
  return zf::mat(st, zf::uni(zf::base(s232), zf::base(s257)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p301 = zf::Path::cat(a1, a0);
  zf::S s291;
  {
    zf::Acc acc295(st);
    for (zf::Arcs it292(st, b0); it292.next();) {
      if (!(it292.label == 1)) continue;
      rt.tick();
      const zf::Label h293 = it292.label;
      const zf::S t294 = it292.target;
      const zf::S s297 = st.unwrap(t294, K2);
      const zf::S s298 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s297)));
      zf::S s299 = zf::kEmpty;
      if (zf::has_depth_in(st, s298, 1, {1}, true)) {
        const zf::S s300 = zf::mat(st, zf::uni(zf::base(b1), zf::base(t294)));
        const zf::Path p302 = zf::Path::cat(p301, K0);
        const zf::Path p303 = zf::Path::cat(K0, p302);
        s299 = zf::mat(st, zf::wrap(zf::base(s300), p303));
      }
      const zf::Path p315 = zf::Path::cat(p301, K0);
      zf::S s304;
      {
        zf::Acc acc308(st);
        for (zf::Arcs it305(st, s298); it305.next();) {
          if (it305.label == 1) continue;
          rt.tick();
          const zf::Label h306 = it305.label;
          const zf::S t307 = it305.target;
          const zf::Path hp311 = zf::Path::one(h306);
          zf::S s310 = zf::kEmpty;
          if (zf::has_depth_in(st, t307, 1, {1}, true)) {
            const zf::S s312 = st.unwrap(b2, hp311);
            const zf::S s313 = zf::mat(st, zf::uni(zf::base(s312), zf::base(t294)));
            const zf::Path p314 = zf::Path::cat(hp311, K0);
            const zf::Path p316 = zf::Path::cat(p314, p315);
            s310 = zf::mat(st, zf::wrap(zf::base(s313), p316));
          }
          const zf::S r309 = s310;
          acc308.add(r309);
        }
        s304 = acc308.done();
      }
      const zf::S r296 = zf::mat(st, zf::uni(zf::base(s299), zf::base(s304)));
      acc295.add(r296);
    }
    s291 = acc295.done();
  }
  zf::S s317;
  {
    zf::Acc acc321(st);
    for (zf::Arcs it318(st, b0); it318.next();) {
      if (it318.label == 1) continue;
      rt.tick();
      const zf::Label h319 = it318.label;
      const zf::S t320 = it318.target;
      const zf::Path hp333 = zf::Path::one(h319);
      zf::S s323;
      {
        zf::Acc acc327(st);
        for (zf::Arcs it324(st, t320); it324.next();) {
          if (!(it324.label == 1)) continue;
          rt.tick();
          const zf::Label h325 = it324.label;
          const zf::S t326 = it324.target;
          const zf::S s329 = st.unwrap(t326, K2);
          const zf::S s330 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s329)));
          zf::S s331 = zf::kEmpty;
          if (zf::has_depth_in(st, s330, 1, {1}, true)) {
            const zf::S s332 = zf::mat(st, zf::uni(zf::base(b1), zf::base(t326)));
            const zf::Path p334 = zf::Path::cat(hp333, K0);
            const zf::Path p335 = zf::Path::cat(p301, p334);
            const zf::Path p336 = zf::Path::cat(K0, p335);
            s331 = zf::mat(st, zf::wrap(zf::base(s332), p336));
          }
          const zf::Path p348 = zf::Path::cat(hp333, K0);
          const zf::Path p349 = zf::Path::cat(p301, p348);
          zf::S s337;
          {
            zf::Acc acc341(st);
            for (zf::Arcs it338(st, s330); it338.next();) {
              if (it338.label == 1) continue;
              rt.tick();
              const zf::Label h339 = it338.label;
              const zf::S t340 = it338.target;
              const zf::Path hp344 = zf::Path::one(h339);
              zf::S s343 = zf::kEmpty;
              if (zf::has_depth_in(st, t340, 1, {1}, true)) {
                const zf::S s345 = st.unwrap(b3, hp344);
                const zf::S s346 = zf::mat(st, zf::uni(zf::base(s345), zf::base(t326)));
                const zf::Path p347 = zf::Path::cat(hp344, K0);
                const zf::Path p350 = zf::Path::cat(p347, p349);
                s343 = zf::mat(st, zf::wrap(zf::base(s346), p350));
              }
              const zf::S r342 = s343;
              acc341.add(r342);
            }
            s337 = acc341.done();
          }
          const zf::S r328 = zf::mat(st, zf::uni(zf::base(s331), zf::base(s337)));
          acc327.add(r328);
        }
        s323 = acc327.done();
      }
      const zf::S r322 = s323;
      acc321.add(r322);
    }
    s317 = acc321.done();
  }
  return zf::mat(st, zf::uni(zf::base(s291), zf::base(s317)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 4);
  L1 = rt.st.lit(L1d, L1e, 10);
  L2 = rt.st.lit(L2d, L2e, 1);
  L3 = rt.st.lit(L3d, L3e, 16);
  L4 = rt.st.lit(L4d, L4e, 10);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s4;
  {
    zf::Acc acc8(st);
    for (zf::Arcs it5(st, L0); it5.next();) {
      rt.tick();
      const zf::Label h6 = it5.label;
      const zf::S t7 = it5.target;
      const zf::Path hp11 = zf::Path::one(h6);
      zf::S s10 = zf::kEmpty;
      if (zf::has_depth_in(st, t7, 1, {1}, true)) {
        const zf::Path p12 = zf::Path::cat(hp11, K0);
        const zf::S s13 = r0(rt, p12, K1, K2);
        s10 = zf::mat(st, zf::wrap(zf::base(s13), p12));
      }
      const zf::S r9 = s10;
      acc8.add(r9);
    }
    s4 = acc8.done();
  }
  zf::S m22 = zf::kUnset;
  auto mk23 = [&]() -> zf::S {
    const zf::S s24 = r0(rt, K0, K3, K2);
    return s24;
  };
  zf::S m33 = zf::kUnset;
  auto mk34 = [&]() -> zf::S {
    zf::S s35;
    {
      zf::Acc acc39(st);
      for (zf::Arcs it36(st, L0); it36.next();) {
        rt.tick();
        const zf::Label h37 = it36.label;
        const zf::S t38 = it36.target;
        const zf::Path hp41 = zf::Path::one(h37);
        const zf::Path p42 = zf::Path::cat(hp41, K0);
        const zf::S s43 = r0(rt, p42, K3, K2);
        const zf::S r40 = s43;
        acc39.arc(h37, r40);
      }
      s35 = acc39.done();
    }
    return s35;
  };
  zf::S s3;
  {
    zf::Acc acc17(st);
    for (zf::Arcs it14(st, s4); it14.next();) {
      if (!(it14.label == 1)) continue;
      rt.tick();
      const zf::Label h15 = it14.label;
      const zf::S t16 = it14.target;
      const zf::S s19 = st.unwrap(t16, K3);
      const zf::S s20 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s19)));
      zf::S s21 = zf::kEmpty;
      if (zf::has_depth_in(st, s20, 1, {1}, true)) {
        if (m22 == zf::kUnset) m22 = mk23();
        const zf::S s25 = zf::mat(st, zf::uni(zf::base(m22), zf::base(t16)));
        s21 = zf::mat(st, zf::wrap(zf::base(s25), K4));
      }
      zf::S s26;
      {
        zf::Acc acc30(st);
        for (zf::Arcs it27(st, s20); it27.next();) {
          if (it27.label == 1) continue;
          rt.tick();
          const zf::Label h28 = it27.label;
          const zf::S t29 = it27.target;
          const zf::Path hp44 = zf::Path::one(h28);
          zf::S s32 = zf::kEmpty;
          if (zf::has_depth_in(st, t29, 1, {1}, true)) {
            if (m33 == zf::kUnset) m33 = mk34();
            const zf::S s45 = st.unwrap(m33, hp44);
            const zf::S s46 = zf::mat(st, zf::uni(zf::base(s45), zf::base(t16)));
            const zf::Path p47 = zf::Path::cat(hp44, K4);
            s32 = zf::mat(st, zf::wrap(zf::base(s46), p47));
          }
          const zf::S r31 = s32;
          acc30.add(r31);
        }
        s26 = acc30.done();
      }
      const zf::S r18 = zf::mat(st, zf::uni(zf::base(s21), zf::base(s26)));
      acc17.add(r18);
    }
    s3 = acc17.done();
  }
  zf::S s48;
  {
    zf::Acc acc52(st);
    for (zf::Arcs it49(st, s4); it49.next();) {
      if (it49.label == 1) continue;
      rt.tick();
      const zf::Label h50 = it49.label;
      const zf::S t51 = it49.target;
      const zf::Path hp64 = zf::Path::one(h50);
      zf::S s54;
      {
        zf::Acc acc58(st);
        for (zf::Arcs it55(st, t51); it55.next();) {
          if (!(it55.label == 1)) continue;
          rt.tick();
          const zf::Label h56 = it55.label;
          const zf::S t57 = it55.target;
          const zf::S s60 = st.unwrap(t57, K3);
          const zf::S s61 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s60)));
          zf::S s62 = zf::kEmpty;
          if (zf::has_depth_in(st, s61, 1, {1}, true)) {
            if (m22 == zf::kUnset) m22 = mk23();
            const zf::S s63 = zf::mat(st, zf::uni(zf::base(m22), zf::base(t57)));
            const zf::Path p65 = zf::Path::cat(hp64, K0);
            const zf::Path p66 = zf::Path::cat(K0, p65);
            s62 = zf::mat(st, zf::wrap(zf::base(s63), p66));
          }
          const zf::Path p78 = zf::Path::cat(hp64, K0);
          zf::S s67;
          {
            zf::Acc acc71(st);
            for (zf::Arcs it68(st, s61); it68.next();) {
              if (it68.label == 1) continue;
              rt.tick();
              const zf::Label h69 = it68.label;
              const zf::S t70 = it68.target;
              const zf::Path hp74 = zf::Path::one(h69);
              zf::S s73 = zf::kEmpty;
              if (zf::has_depth_in(st, t70, 1, {1}, true)) {
                if (m33 == zf::kUnset) m33 = mk34();
                const zf::S s75 = st.unwrap(m33, hp74);
                const zf::S s76 = zf::mat(st, zf::uni(zf::base(s75), zf::base(t57)));
                const zf::Path p77 = zf::Path::cat(hp74, K0);
                const zf::Path p79 = zf::Path::cat(p77, p78);
                s73 = zf::mat(st, zf::wrap(zf::base(s76), p79));
              }
              const zf::S r72 = s73;
              acc71.add(r72);
            }
            s67 = acc71.done();
          }
          const zf::S r59 = zf::mat(st, zf::uni(zf::base(s62), zf::base(s67)));
          acc58.add(r59);
        }
        s54 = acc58.done();
      }
      const zf::S r53 = s54;
      acc52.add(r53);
    }
    s48 = acc52.done();
  }
  const zf::S s80 = zf::mat(st, zf::uni(zf::base(s3), zf::base(s48)));
  zf::S m86 = zf::kUnset;
  auto mk87 = [&]() -> zf::S {
    const zf::S s88 = r0(rt, K0, K5, K2);
    return s88;
  };
  zf::S m89 = zf::kUnset;
  auto mk90 = [&]() -> zf::S {
    zf::S s91;
    {
      zf::Acc acc95(st);
      for (zf::Arcs it92(st, L0); it92.next();) {
        rt.tick();
        const zf::Label h93 = it92.label;
        const zf::S t94 = it92.target;
        const zf::Path hp97 = zf::Path::one(h93);
        const zf::Path p98 = zf::Path::cat(hp97, K0);
        const zf::S s99 = r0(rt, p98, K5, K2);
        const zf::S r96 = s99;
        acc95.arc(h93, r96);
      }
      s91 = acc95.done();
    }
    return s91;
  };
  zf::S s2;
  {
    zf::Acc acc84(st);
    for (zf::Arcs it81(st, s80); it81.next();) {
      if (!(it81.label == 1)) continue;
      rt.tick();
      const zf::Label h82 = it81.label;
      const zf::S t83 = it81.target;
      if (m86 == zf::kUnset) m86 = mk87();
      if (m89 == zf::kUnset) m89 = mk90();
      const zf::S s100 = r1(rt, K0, t83, m86, m89, m89);
      const zf::S r85 = s100;
      acc84.add(r85);
    }
    s2 = acc84.done();
  }
  zf::S s101;
  {
    zf::Acc acc105(st);
    for (zf::Arcs it102(st, s80); it102.next();) {
      if (it102.label == 1) continue;
      rt.tick();
      const zf::Label h103 = it102.label;
      const zf::S t104 = it102.target;
      const zf::Path hp113 = zf::Path::one(h103);
      zf::S s107;
      {
        zf::Acc acc111(st);
        for (zf::Arcs it108(st, t104); it108.next();) {
          if (!(it108.label == 1)) continue;
          rt.tick();
          const zf::Label h109 = it108.label;
          const zf::S t110 = it108.target;
          const zf::Path p114 = zf::Path::cat(hp113, K0);
          if (m86 == zf::kUnset) m86 = mk87();
          if (m89 == zf::kUnset) m89 = mk90();
          const zf::S s115 = r1(rt, p114, t110, m86, m89, m89);
          const zf::S r112 = s115;
          acc111.add(r112);
        }
        s107 = acc111.done();
      }
      const zf::S r106 = s107;
      acc105.add(r106);
    }
    s101 = acc105.done();
  }
  const zf::S s116 = zf::mat(st, zf::uni(zf::base(s2), zf::base(s101)));
  zf::S m128 = zf::kUnset;
  auto mk129 = [&]() -> zf::S {
    const zf::S s130 = r0(rt, K0, K2, K2);
    return s130;
  };
  zf::S m131 = zf::kUnset;
  auto mk132 = [&]() -> zf::S {
    zf::S s133;
    {
      zf::Acc acc137(st);
      for (zf::Arcs it134(st, L0); it134.next();) {
        rt.tick();
        const zf::Label h135 = it134.label;
        const zf::S t136 = it134.target;
        const zf::Path hp139 = zf::Path::one(h135);
        const zf::Path p140 = zf::Path::cat(hp139, K0);
        const zf::S s141 = r0(rt, p140, K2, K2);
        const zf::S r138 = s141;
        acc137.arc(h135, r138);
      }
      s133 = acc137.done();
    }
    return s133;
  };
  zf::S s1;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, s116); it117.next();) {
      if (!(it117.label == 1)) continue;
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      zf::S s122;
      {
        zf::Acc acc126(st);
        for (zf::Arcs it123(st, t119); it123.next();) {
          if (!(it123.label == 1)) continue;
          rt.tick();
          const zf::Label h124 = it123.label;
          const zf::S t125 = it123.target;
          if (m128 == zf::kUnset) m128 = mk129();
          if (m131 == zf::kUnset) m131 = mk132();
          const zf::S s142 = r2(rt, K0, K0, t125, m128, m131, m131);
          const zf::S r127 = s142;
          acc126.add(r127);
        }
        s122 = acc126.done();
      }
      zf::S s143;
      {
        zf::Acc acc147(st);
        for (zf::Arcs it144(st, t119); it144.next();) {
          if (it144.label == 1) continue;
          rt.tick();
          const zf::Label h145 = it144.label;
          const zf::S t146 = it144.target;
          const zf::Path hp155 = zf::Path::one(h145);
          zf::S s149;
          {
            zf::Acc acc153(st);
            for (zf::Arcs it150(st, t146); it150.next();) {
              if (!(it150.label == 1)) continue;
              rt.tick();
              const zf::Label h151 = it150.label;
              const zf::S t152 = it150.target;
              const zf::Path p156 = zf::Path::cat(hp155, K0);
              if (m128 == zf::kUnset) m128 = mk129();
              if (m131 == zf::kUnset) m131 = mk132();
              const zf::S s157 = r2(rt, p156, K0, t152, m128, m131, m131);
              const zf::S r154 = s157;
              acc153.add(r154);
            }
            s149 = acc153.done();
          }
          const zf::S r148 = s149;
          acc147.add(r148);
        }
        s143 = acc147.done();
      }
      const zf::S r121 = zf::mat(st, zf::uni(zf::base(s122), zf::base(s143)));
      acc120.add(r121);
    }
    s1 = acc120.done();
  }
  zf::S s158;
  {
    zf::Acc acc162(st);
    for (zf::Arcs it159(st, s116); it159.next();) {
      if (it159.label == 1) continue;
      rt.tick();
      const zf::Label h160 = it159.label;
      const zf::S t161 = it159.target;
      const zf::Path hp176 = zf::Path::one(h160);
      zf::S s164;
      {
        zf::Acc acc168(st);
        for (zf::Arcs it165(st, t161); it165.next();) {
          if (!(it165.label == 1)) continue;
          rt.tick();
          const zf::Label h166 = it165.label;
          const zf::S t167 = it165.target;
          const zf::Path p177 = zf::Path::cat(hp176, K0);
          zf::S s170;
          {
            zf::Acc acc174(st);
            for (zf::Arcs it171(st, t167); it171.next();) {
              if (!(it171.label == 1)) continue;
              rt.tick();
              const zf::Label h172 = it171.label;
              const zf::S t173 = it171.target;
              if (m128 == zf::kUnset) m128 = mk129();
              if (m131 == zf::kUnset) m131 = mk132();
              const zf::S s178 = r2(rt, K0, p177, t173, m128, m131, m131);
              const zf::S r175 = s178;
              acc174.add(r175);
            }
            s170 = acc174.done();
          }
          zf::S s179;
          {
            zf::Acc acc183(st);
            for (zf::Arcs it180(st, t167); it180.next();) {
              if (it180.label == 1) continue;
              rt.tick();
              const zf::Label h181 = it180.label;
              const zf::S t182 = it180.target;
              const zf::Path hp191 = zf::Path::one(h181);
              zf::S s185;
              {
                zf::Acc acc189(st);
                for (zf::Arcs it186(st, t182); it186.next();) {
                  if (!(it186.label == 1)) continue;
                  rt.tick();
                  const zf::Label h187 = it186.label;
                  const zf::S t188 = it186.target;
                  const zf::Path p192 = zf::Path::cat(hp191, K0);
                  if (m128 == zf::kUnset) m128 = mk129();
                  if (m131 == zf::kUnset) m131 = mk132();
                  const zf::S s193 = r2(rt, p192, p177, t188, m128, m131, m131);
                  const zf::S r190 = s193;
                  acc189.add(r190);
                }
                s185 = acc189.done();
              }
              const zf::S r184 = s185;
              acc183.add(r184);
            }
            s179 = acc183.done();
          }
          const zf::S r169 = zf::mat(st, zf::uni(zf::base(s170), zf::base(s179)));
          acc168.add(r169);
        }
        s164 = acc168.done();
      }
      const zf::S r163 = s164;
      acc162.add(r163);
    }
    s158 = acc162.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1), zf::base(s158)));
}
}

static const zf::Program programs[] = {
  {"d006151e015ca77bb0e4", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
