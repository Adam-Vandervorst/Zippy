// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key ac809d356f03fe24a120
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-lenprefix.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{2};
static const zf::Path K1{2, 50};
static const zf::Path K2{2, 53};
static const zf::Path K3{2, 51};
static const zf::Path K4{1};
static const zf::Path K5{1, 1};
static const zf::Path K6{2, 52};
static const zf::Label L0d[] = {2, 50, 2, 51, 2, 52, 2, 53};
static const uint32_t L0e[] = {2, 4, 6, 8};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {2, 50, 2, 50, 2, 51, 2, 50, 2, 51, 2, 51, 2, 52, 2, 50, 2, 52, 2, 51, 2, 52, 2, 52, 2, 53, 2, 50, 2, 53, 2, 51, 2, 53, 2, 52, 2, 53, 2, 53};
static const uint32_t L1e[] = {4, 8, 12, 16, 20, 24, 28, 32, 36, 40};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1};
static const uint32_t L2e[] = {1};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {2, 50, 2, 50, 2, 51, 2, 50, 2, 51, 2, 52, 2, 50, 2, 52, 2, 53, 2, 50, 2, 53, 2, 54, 2, 51, 2, 50, 2, 52, 2, 51, 2, 51, 2, 53, 2, 51, 2, 52, 2, 54, 2, 51, 2, 53, 2, 55, 2, 52, 2, 50, 2, 53, 2, 52, 2, 51, 2, 54, 2, 52, 2, 52, 2, 55, 2, 52, 2, 53, 2, 56, 2, 53, 2, 50, 2, 54, 2, 53, 2, 51, 2, 55, 2, 53, 2, 52, 2, 56, 2, 53, 2, 53, 2, 57};
static const uint32_t L3e[] = {6, 12, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72, 78, 84, 90, 96};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {2, 50, 2, 50, 2, 49, 2, 51, 2, 50, 2, 50, 2, 51, 2, 51, 2, 49, 2, 52, 2, 50, 2, 51, 2, 52, 2, 51, 2, 50, 2, 52, 2, 52, 2, 49, 2, 53, 2, 50, 2, 52, 2, 53, 2, 51, 2, 51, 2, 53, 2, 52, 2, 50, 2, 53, 2, 53, 2, 49};
static const uint32_t L4e[] = {6, 12, 18, 24, 30, 36, 42, 48, 54, 60};
static zf::S L4 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s238 = st.unwrap(L1, a2);
  zf::S s239 = zf::kEmpty;
  if (zf::has_depth_in(st, s238, 1, {1}, true)) {
    const zf::Path p240 = zf::Path::cat(K4, a0);
    const zf::Path p241 = zf::Path::cat(a1, K4);
    const zf::S s242 = st.unwrap(L3, p241);
    const zf::S s243 = st.unwrap(L4, p241);
    const zf::Path p244 = zf::Path::cat(a0, K4);
    const zf::S s245 = st.unwrap(L3, p244);
    const zf::S s246 = st.unwrap(L4, p244);
    s239 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L2), a1)), zf::mat(st, zf::single(st, p240)), zf::mat(st, zf::cat(zf::uni(zf::base(s242), zf::base(s243)), zf::mat(st, zf::uni(zf::base(s245), zf::base(s246)))))}));
  }
  zf::S s247;
  {
    zf::Acc acc251(st);
    for (zf::Arcs it248(st, s238); it248.next();) {
      if (!(it248.label == 2)) continue;
      rt.tick();
      const zf::Label h249 = it248.label;
      const zf::S t250 = it248.target;
      const zf::S s262 = zf::mat(st, zf::single(st, a0));
      const zf::S s263 = st.unwrap(L3, a1);
      const zf::S s265 = st.unwrap(L4, a1);
      const zf::S s267 = st.unwrap(L3, a0);
      const zf::S s269 = st.unwrap(L4, a0);
      zf::S s253;
      {
        zf::Acc acc257(st);
        for (zf::Arcs it254(st, t250); it254.next();) {
          rt.tick();
          const zf::Label h255 = it254.label;
          const zf::S t256 = it254.target;
          const zf::Path hp259 = zf::Path::one(h255);
          const zf::Path p260 = zf::Path::cat(K0, hp259);
          const zf::S s261 = zf::mat(st, zf::single(st, p260));
          const zf::S s264 = st.unwrap(s263, p260);
          const zf::S s266 = st.unwrap(s265, p260);
          const zf::S s268 = st.unwrap(s267, p260);
          const zf::S s270 = st.unwrap(s269, p260);
          const zf::S r258 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s261), a1)), zf::mat(st, zf::wrap(zf::base(s262), p260)), zf::mat(st, zf::cat(zf::uni(zf::base(s264), zf::base(s266)), zf::mat(st, zf::uni(zf::base(s268), zf::base(s270)))))}));
          acc257.add(r258);
        }
        s253 = acc257.done();
      }
      const zf::S r252 = s253;
      acc251.add(r252);
    }
    s247 = acc251.done();
  }
  return zf::mat(st, zf::inter(zf::uni(zf::base(s239), zf::base(s247)), zf::cat(zf::base(s238), s238)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s271;
  {
    zf::Acc acc275(st);
    for (zf::Arcs it272(st, b0); it272.next();) {
      if (!(it272.label == 1)) continue;
      rt.tick();
      const zf::Label h273 = it272.label;
      const zf::S t274 = it272.target;
      const zf::S s277 = st.unwrap(t274, K6);
      const zf::S s278 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s277)));
      zf::S s279 = zf::kEmpty;
      if (zf::has_depth_in(st, s278, 1, {1}, true)) {
        const zf::S s280 = zf::mat(st, zf::uni(zf::base(b1), zf::base(t274)));
        const zf::Path p281 = zf::Path::cat(a0, K4);
        const zf::Path p282 = zf::Path::cat(K4, p281);
        s279 = zf::mat(st, zf::wrap(zf::base(s280), p282));
      }
      const zf::Path p301 = zf::Path::cat(a0, K4);
      zf::S s283;
      {
        zf::Acc acc287(st);
        for (zf::Arcs it284(st, s278); it284.next();) {
          if (!(it284.label == 2)) continue;
          rt.tick();
          const zf::Label h285 = it284.label;
          const zf::S t286 = it284.target;
          const zf::Path hp295 = zf::Path::one(h285);
          zf::S s289;
          {
            zf::Acc acc293(st);
            for (zf::Arcs it290(st, t286); it290.next();) {
              rt.tick();
              const zf::Label h291 = it290.label;
              const zf::S t292 = it290.target;
              const zf::Path hp296 = zf::Path::one(h291);
              const zf::Path p297 = zf::Path::cat(hp295, hp296);
              const zf::S s298 = st.unwrap(b2, p297);
              const zf::S s299 = zf::mat(st, zf::uni(zf::base(s298), zf::base(t274)));
              const zf::Path p300 = zf::Path::cat(K0, hp296);
              const zf::Path p302 = zf::Path::cat(p300, p301);
              const zf::S r294 = zf::mat(st, zf::wrap(zf::base(s299), p302));
              acc293.add(r294);
            }
            s289 = acc293.done();
          }
          const zf::S r288 = s289;
          acc287.add(r288);
        }
        s283 = acc287.done();
      }
      const zf::S r276 = zf::mat(st, zf::uni(zf::base(s279), zf::base(s283)));
      acc275.add(r276);
    }
    s271 = acc275.done();
  }
  zf::S s303;
  {
    zf::Acc acc307(st);
    for (zf::Arcs it304(st, b0); it304.next();) {
      if (!(it304.label == 2)) continue;
      rt.tick();
      const zf::Label h305 = it304.label;
      const zf::S t306 = it304.target;
      zf::S s309;
      {
        zf::Acc acc313(st);
        for (zf::Arcs it310(st, t306); it310.next();) {
          rt.tick();
          const zf::Label h311 = it310.label;
          const zf::S t312 = it310.target;
          const zf::S s315 = st.unwrap(t312, K6);
          const zf::S s316 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s315)));
          const zf::Path hp319 = zf::Path::one(h311);
          zf::S s317 = zf::kEmpty;
          if (zf::has_depth_in(st, s316, 1, {1}, true)) {
            const zf::S s318 = zf::mat(st, zf::uni(zf::base(b1), zf::base(t312)));
            const zf::Path p320 = zf::Path::cat(K0, hp319);
            const zf::Path p321 = zf::Path::cat(a0, p320);
            const zf::Path p322 = zf::Path::cat(K4, p321);
            s317 = zf::mat(st, zf::wrap(zf::base(s318), p322));
          }
          const zf::Path p341 = zf::Path::cat(K0, hp319);
          const zf::Path p342 = zf::Path::cat(a0, p341);
          zf::S s323;
          {
            zf::Acc acc327(st);
            for (zf::Arcs it324(st, s316); it324.next();) {
              if (!(it324.label == 2)) continue;
              rt.tick();
              const zf::Label h325 = it324.label;
              const zf::S t326 = it324.target;
              const zf::Path hp335 = zf::Path::one(h325);
              zf::S s329;
              {
                zf::Acc acc333(st);
                for (zf::Arcs it330(st, t326); it330.next();) {
                  rt.tick();
                  const zf::Label h331 = it330.label;
                  const zf::S t332 = it330.target;
                  const zf::Path hp336 = zf::Path::one(h331);
                  const zf::Path p337 = zf::Path::cat(hp335, hp336);
                  const zf::S s338 = st.unwrap(b3, p337);
                  const zf::S s339 = zf::mat(st, zf::uni(zf::base(s338), zf::base(t312)));
                  const zf::Path p340 = zf::Path::cat(K0, hp336);
                  const zf::Path p343 = zf::Path::cat(p340, p342);
                  const zf::S r334 = zf::mat(st, zf::wrap(zf::base(s339), p343));
                  acc333.add(r334);
                }
                s329 = acc333.done();
              }
              const zf::S r328 = s329;
              acc327.add(r328);
            }
            s323 = acc327.done();
          }
          const zf::S r314 = zf::mat(st, zf::uni(zf::base(s317), zf::base(s323)));
          acc313.add(r314);
        }
        s309 = acc313.done();
      }
      const zf::S r308 = s309;
      acc307.add(r308);
    }
    s303 = acc307.done();
  }
  return zf::mat(st, zf::uni(zf::base(s271), zf::base(s303)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p354 = zf::Path::cat(a1, a0);
  zf::S s344;
  {
    zf::Acc acc348(st);
    for (zf::Arcs it345(st, b0); it345.next();) {
      if (!(it345.label == 1)) continue;
      rt.tick();
      const zf::Label h346 = it345.label;
      const zf::S t347 = it345.target;
      const zf::S s350 = st.unwrap(t347, K2);
      const zf::S s351 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s350)));
      zf::S s352 = zf::kEmpty;
      if (zf::has_depth_in(st, s351, 1, {1}, true)) {
        const zf::S s353 = zf::mat(st, zf::uni(zf::base(b1), zf::base(t347)));
        const zf::Path p355 = zf::Path::cat(p354, K4);
        const zf::Path p356 = zf::Path::cat(K4, p355);
        s352 = zf::mat(st, zf::wrap(zf::base(s353), p356));
      }
      const zf::Path p375 = zf::Path::cat(p354, K4);
      zf::S s357;
      {
        zf::Acc acc361(st);
        for (zf::Arcs it358(st, s351); it358.next();) {
          if (!(it358.label == 2)) continue;
          rt.tick();
          const zf::Label h359 = it358.label;
          const zf::S t360 = it358.target;
          const zf::Path hp369 = zf::Path::one(h359);
          zf::S s363;
          {
            zf::Acc acc367(st);
            for (zf::Arcs it364(st, t360); it364.next();) {
              rt.tick();
              const zf::Label h365 = it364.label;
              const zf::S t366 = it364.target;
              const zf::Path hp370 = zf::Path::one(h365);
              const zf::Path p371 = zf::Path::cat(hp369, hp370);
              const zf::S s372 = st.unwrap(b2, p371);
              const zf::S s373 = zf::mat(st, zf::uni(zf::base(s372), zf::base(t347)));
              const zf::Path p374 = zf::Path::cat(K0, hp370);
              const zf::Path p376 = zf::Path::cat(p374, p375);
              const zf::S r368 = zf::mat(st, zf::wrap(zf::base(s373), p376));
              acc367.add(r368);
            }
            s363 = acc367.done();
          }
          const zf::S r362 = s363;
          acc361.add(r362);
        }
        s357 = acc361.done();
      }
      const zf::S r349 = zf::mat(st, zf::uni(zf::base(s352), zf::base(s357)));
      acc348.add(r349);
    }
    s344 = acc348.done();
  }
  zf::S s377;
  {
    zf::Acc acc381(st);
    for (zf::Arcs it378(st, b0); it378.next();) {
      if (!(it378.label == 2)) continue;
      rt.tick();
      const zf::Label h379 = it378.label;
      const zf::S t380 = it378.target;
      zf::S s383;
      {
        zf::Acc acc387(st);
        for (zf::Arcs it384(st, t380); it384.next();) {
          rt.tick();
          const zf::Label h385 = it384.label;
          const zf::S t386 = it384.target;
          const zf::S s389 = st.unwrap(t386, K2);
          const zf::S s390 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s389)));
          const zf::Path hp393 = zf::Path::one(h385);
          zf::S s391 = zf::kEmpty;
          if (zf::has_depth_in(st, s390, 1, {1}, true)) {
            const zf::S s392 = zf::mat(st, zf::uni(zf::base(b1), zf::base(t386)));
            const zf::Path p394 = zf::Path::cat(K0, hp393);
            const zf::Path p395 = zf::Path::cat(p354, p394);
            const zf::Path p396 = zf::Path::cat(K4, p395);
            s391 = zf::mat(st, zf::wrap(zf::base(s392), p396));
          }
          const zf::Path p415 = zf::Path::cat(K0, hp393);
          const zf::Path p416 = zf::Path::cat(p354, p415);
          zf::S s397;
          {
            zf::Acc acc401(st);
            for (zf::Arcs it398(st, s390); it398.next();) {
              if (!(it398.label == 2)) continue;
              rt.tick();
              const zf::Label h399 = it398.label;
              const zf::S t400 = it398.target;
              const zf::Path hp409 = zf::Path::one(h399);
              zf::S s403;
              {
                zf::Acc acc407(st);
                for (zf::Arcs it404(st, t400); it404.next();) {
                  rt.tick();
                  const zf::Label h405 = it404.label;
                  const zf::S t406 = it404.target;
                  const zf::Path hp410 = zf::Path::one(h405);
                  const zf::Path p411 = zf::Path::cat(hp409, hp410);
                  const zf::S s412 = st.unwrap(b3, p411);
                  const zf::S s413 = zf::mat(st, zf::uni(zf::base(s412), zf::base(t386)));
                  const zf::Path p414 = zf::Path::cat(K0, hp410);
                  const zf::Path p417 = zf::Path::cat(p414, p416);
                  const zf::S r408 = zf::mat(st, zf::wrap(zf::base(s413), p417));
                  acc407.add(r408);
                }
                s403 = acc407.done();
              }
              const zf::S r402 = s403;
              acc401.add(r402);
            }
            s397 = acc401.done();
          }
          const zf::S r388 = zf::mat(st, zf::uni(zf::base(s391), zf::base(s397)));
          acc387.add(r388);
        }
        s383 = acc387.done();
      }
      const zf::S r382 = s383;
      acc381.add(r382);
    }
    s377 = acc381.done();
  }
  return zf::mat(st, zf::uni(zf::base(s344), zf::base(s377)));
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
      zf::S s10;
      {
        zf::Acc acc14(st);
        for (zf::Arcs it11(st, t7); it11.next();) {
          rt.tick();
          const zf::Label h12 = it11.label;
          const zf::S t13 = it11.target;
          const zf::Path hp16 = zf::Path::one(h12);
          const zf::Path p17 = zf::Path::cat(K0, hp16);
          const zf::S s18 = r0(rt, p17, K1, K2);
          const zf::S r15 = zf::mat(st, zf::wrap(zf::base(s18), p17));
          acc14.add(r15);
        }
        s10 = acc14.done();
      }
      const zf::S r9 = s10;
      acc8.add(r9);
    }
    s4 = acc8.done();
  }
  zf::S m27 = zf::kUnset;
  auto mk28 = [&]() -> zf::S {
    const zf::S s29 = r0(rt, K4, K3, K2);
    return s29;
  };
  zf::S m43 = zf::kUnset;
  auto mk44 = [&]() -> zf::S {
    zf::S s45;
    {
      zf::Acc acc49(st);
      for (zf::Arcs it46(st, L0); it46.next();) {
        rt.tick();
        const zf::Label h47 = it46.label;
        const zf::S t48 = it46.target;
        const zf::Path hp60 = zf::Path::one(h47);
        zf::S s51;
        {
          zf::Acc acc55(st);
          for (zf::Arcs it52(st, t48); it52.next();) {
            rt.tick();
            const zf::Label h53 = it52.label;
            const zf::S t54 = it52.target;
            const zf::Path hp57 = zf::Path::one(h53);
            const zf::Path p58 = zf::Path::cat(K0, hp57);
            const zf::S s59 = r0(rt, p58, K3, K2);
            const zf::Path p61 = zf::Path::cat(hp60, hp57);
            const zf::S r56 = zf::mat(st, zf::wrap(zf::base(s59), p61));
            acc55.add(r56);
          }
          s51 = acc55.done();
        }
        const zf::S r50 = s51;
        acc49.add(r50);
      }
      s45 = acc49.done();
    }
    return s45;
  };
  zf::S s3;
  {
    zf::Acc acc22(st);
    for (zf::Arcs it19(st, s4); it19.next();) {
      if (!(it19.label == 1)) continue;
      rt.tick();
      const zf::Label h20 = it19.label;
      const zf::S t21 = it19.target;
      const zf::S s24 = st.unwrap(t21, K3);
      const zf::S s25 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s24)));
      zf::S s26 = zf::kEmpty;
      if (zf::has_depth_in(st, s25, 1, {1}, true)) {
        if (m27 == zf::kUnset) m27 = mk28();
        const zf::S s30 = zf::mat(st, zf::uni(zf::base(m27), zf::base(t21)));
        s26 = zf::mat(st, zf::wrap(zf::base(s30), K5));
      }
      zf::S s31;
      {
        zf::Acc acc35(st);
        for (zf::Arcs it32(st, s25); it32.next();) {
          if (!(it32.label == 2)) continue;
          rt.tick();
          const zf::Label h33 = it32.label;
          const zf::S t34 = it32.target;
          const zf::Path hp62 = zf::Path::one(h33);
          zf::S s37;
          {
            zf::Acc acc41(st);
            for (zf::Arcs it38(st, t34); it38.next();) {
              rt.tick();
              const zf::Label h39 = it38.label;
              const zf::S t40 = it38.target;
              if (m43 == zf::kUnset) m43 = mk44();
              const zf::Path hp63 = zf::Path::one(h39);
              const zf::Path p64 = zf::Path::cat(hp62, hp63);
              const zf::S s65 = st.unwrap(m43, p64);
              const zf::S s66 = zf::mat(st, zf::uni(zf::base(s65), zf::base(t21)));
              const zf::Path p67 = zf::Path::cat(K0, hp63);
              const zf::Path p68 = zf::Path::cat(p67, K4);
              const zf::S r42 = zf::mat(st, zf::wrap(zf::base(s66), p68));
              acc41.add(r42);
            }
            s37 = acc41.done();
          }
          const zf::S r36 = s37;
          acc35.add(r36);
        }
        s31 = acc35.done();
      }
      const zf::S r23 = zf::mat(st, zf::uni(zf::base(s26), zf::base(s31)));
      acc22.add(r23);
    }
    s3 = acc22.done();
  }
  zf::S s69;
  {
    zf::Acc acc73(st);
    for (zf::Arcs it70(st, s4); it70.next();) {
      if (!(it70.label == 2)) continue;
      rt.tick();
      const zf::Label h71 = it70.label;
      const zf::S t72 = it70.target;
      zf::S s75;
      {
        zf::Acc acc79(st);
        for (zf::Arcs it76(st, t72); it76.next();) {
          rt.tick();
          const zf::Label h77 = it76.label;
          const zf::S t78 = it76.target;
          const zf::S s81 = st.unwrap(t78, K3);
          const zf::S s82 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s81)));
          const zf::Path hp85 = zf::Path::one(h77);
          zf::S s83 = zf::kEmpty;
          if (zf::has_depth_in(st, s82, 1, {1}, true)) {
            if (m27 == zf::kUnset) m27 = mk28();
            const zf::S s84 = zf::mat(st, zf::uni(zf::base(m27), zf::base(t78)));
            const zf::Path p86 = zf::Path::cat(K0, hp85);
            const zf::Path p87 = zf::Path::cat(K4, p86);
            s83 = zf::mat(st, zf::wrap(zf::base(s84), p87));
          }
          const zf::Path p106 = zf::Path::cat(K0, hp85);
          zf::S s88;
          {
            zf::Acc acc92(st);
            for (zf::Arcs it89(st, s82); it89.next();) {
              if (!(it89.label == 2)) continue;
              rt.tick();
              const zf::Label h90 = it89.label;
              const zf::S t91 = it89.target;
              const zf::Path hp100 = zf::Path::one(h90);
              zf::S s94;
              {
                zf::Acc acc98(st);
                for (zf::Arcs it95(st, t91); it95.next();) {
                  rt.tick();
                  const zf::Label h96 = it95.label;
                  const zf::S t97 = it95.target;
                  if (m43 == zf::kUnset) m43 = mk44();
                  const zf::Path hp101 = zf::Path::one(h96);
                  const zf::Path p102 = zf::Path::cat(hp100, hp101);
                  const zf::S s103 = st.unwrap(m43, p102);
                  const zf::S s104 = zf::mat(st, zf::uni(zf::base(s103), zf::base(t78)));
                  const zf::Path p105 = zf::Path::cat(K0, hp101);
                  const zf::Path p107 = zf::Path::cat(p105, p106);
                  const zf::S r99 = zf::mat(st, zf::wrap(zf::base(s104), p107));
                  acc98.add(r99);
                }
                s94 = acc98.done();
              }
              const zf::S r93 = s94;
              acc92.add(r93);
            }
            s88 = acc92.done();
          }
          const zf::S r80 = zf::mat(st, zf::uni(zf::base(s83), zf::base(s88)));
          acc79.add(r80);
        }
        s75 = acc79.done();
      }
      const zf::S r74 = s75;
      acc73.add(r74);
    }
    s69 = acc73.done();
  }
  const zf::S s108 = zf::mat(st, zf::uni(zf::base(s3), zf::base(s69)));
  zf::S m114 = zf::kUnset;
  auto mk115 = [&]() -> zf::S {
    const zf::S s116 = r0(rt, K4, K6, K2);
    return s116;
  };
  zf::S m117 = zf::kUnset;
  auto mk118 = [&]() -> zf::S {
    zf::S s119;
    {
      zf::Acc acc123(st);
      for (zf::Arcs it120(st, L0); it120.next();) {
        rt.tick();
        const zf::Label h121 = it120.label;
        const zf::S t122 = it120.target;
        const zf::Path hp134 = zf::Path::one(h121);
        zf::S s125;
        {
          zf::Acc acc129(st);
          for (zf::Arcs it126(st, t122); it126.next();) {
            rt.tick();
            const zf::Label h127 = it126.label;
            const zf::S t128 = it126.target;
            const zf::Path hp131 = zf::Path::one(h127);
            const zf::Path p132 = zf::Path::cat(K0, hp131);
            const zf::S s133 = r0(rt, p132, K6, K2);
            const zf::Path p135 = zf::Path::cat(hp134, hp131);
            const zf::S r130 = zf::mat(st, zf::wrap(zf::base(s133), p135));
            acc129.add(r130);
          }
          s125 = acc129.done();
        }
        const zf::S r124 = s125;
        acc123.add(r124);
      }
      s119 = acc123.done();
    }
    return s119;
  };
  zf::S s2;
  {
    zf::Acc acc112(st);
    for (zf::Arcs it109(st, s108); it109.next();) {
      if (!(it109.label == 1)) continue;
      rt.tick();
      const zf::Label h110 = it109.label;
      const zf::S t111 = it109.target;
      if (m114 == zf::kUnset) m114 = mk115();
      if (m117 == zf::kUnset) m117 = mk118();
      const zf::S s136 = r1(rt, K4, t111, m114, m117, m117);
      const zf::S r113 = s136;
      acc112.add(r113);
    }
    s2 = acc112.done();
  }
  zf::S s137;
  {
    zf::Acc acc141(st);
    for (zf::Arcs it138(st, s108); it138.next();) {
      if (!(it138.label == 2)) continue;
      rt.tick();
      const zf::Label h139 = it138.label;
      const zf::S t140 = it138.target;
      zf::S s143;
      {
        zf::Acc acc147(st);
        for (zf::Arcs it144(st, t140); it144.next();) {
          rt.tick();
          const zf::Label h145 = it144.label;
          const zf::S t146 = it144.target;
          const zf::Path hp149 = zf::Path::one(h145);
          const zf::Path p150 = zf::Path::cat(K0, hp149);
          if (m114 == zf::kUnset) m114 = mk115();
          if (m117 == zf::kUnset) m117 = mk118();
          const zf::S s151 = r1(rt, p150, t146, m114, m117, m117);
          const zf::S r148 = s151;
          acc147.add(r148);
        }
        s143 = acc147.done();
      }
      const zf::S r142 = s143;
      acc141.add(r142);
    }
    s137 = acc141.done();
  }
  const zf::S s152 = zf::mat(st, zf::uni(zf::base(s2), zf::base(s137)));
  zf::S m164 = zf::kUnset;
  auto mk165 = [&]() -> zf::S {
    const zf::S s166 = r0(rt, K4, K2, K2);
    return s166;
  };
  zf::S m167 = zf::kUnset;
  auto mk168 = [&]() -> zf::S {
    zf::S s169;
    {
      zf::Acc acc173(st);
      for (zf::Arcs it170(st, L0); it170.next();) {
        rt.tick();
        const zf::Label h171 = it170.label;
        const zf::S t172 = it170.target;
        const zf::Path hp184 = zf::Path::one(h171);
        zf::S s175;
        {
          zf::Acc acc179(st);
          for (zf::Arcs it176(st, t172); it176.next();) {
            rt.tick();
            const zf::Label h177 = it176.label;
            const zf::S t178 = it176.target;
            const zf::Path hp181 = zf::Path::one(h177);
            const zf::Path p182 = zf::Path::cat(K0, hp181);
            const zf::S s183 = r0(rt, p182, K2, K2);
            const zf::Path p185 = zf::Path::cat(hp184, hp181);
            const zf::S r180 = zf::mat(st, zf::wrap(zf::base(s183), p185));
            acc179.add(r180);
          }
          s175 = acc179.done();
        }
        const zf::S r174 = s175;
        acc173.add(r174);
      }
      s169 = acc173.done();
    }
    return s169;
  };
  zf::S s1;
  {
    zf::Acc acc156(st);
    for (zf::Arcs it153(st, s152); it153.next();) {
      if (!(it153.label == 1)) continue;
      rt.tick();
      const zf::Label h154 = it153.label;
      const zf::S t155 = it153.target;
      zf::S s158;
      {
        zf::Acc acc162(st);
        for (zf::Arcs it159(st, t155); it159.next();) {
          if (!(it159.label == 1)) continue;
          rt.tick();
          const zf::Label h160 = it159.label;
          const zf::S t161 = it159.target;
          if (m164 == zf::kUnset) m164 = mk165();
          if (m167 == zf::kUnset) m167 = mk168();
          const zf::S s186 = r2(rt, K4, K4, t161, m164, m167, m167);
          const zf::S r163 = s186;
          acc162.add(r163);
        }
        s158 = acc162.done();
      }
      zf::S s187;
      {
        zf::Acc acc191(st);
        for (zf::Arcs it188(st, t155); it188.next();) {
          if (!(it188.label == 2)) continue;
          rt.tick();
          const zf::Label h189 = it188.label;
          const zf::S t190 = it188.target;
          zf::S s193;
          {
            zf::Acc acc197(st);
            for (zf::Arcs it194(st, t190); it194.next();) {
              rt.tick();
              const zf::Label h195 = it194.label;
              const zf::S t196 = it194.target;
              const zf::Path hp199 = zf::Path::one(h195);
              const zf::Path p200 = zf::Path::cat(K0, hp199);
              if (m164 == zf::kUnset) m164 = mk165();
              if (m167 == zf::kUnset) m167 = mk168();
              const zf::S s201 = r2(rt, p200, K4, t196, m164, m167, m167);
              const zf::S r198 = s201;
              acc197.add(r198);
            }
            s193 = acc197.done();
          }
          const zf::S r192 = s193;
          acc191.add(r192);
        }
        s187 = acc191.done();
      }
      const zf::S r157 = zf::mat(st, zf::uni(zf::base(s158), zf::base(s187)));
      acc156.add(r157);
    }
    s1 = acc156.done();
  }
  zf::S s202;
  {
    zf::Acc acc206(st);
    for (zf::Arcs it203(st, s152); it203.next();) {
      if (!(it203.label == 2)) continue;
      rt.tick();
      const zf::Label h204 = it203.label;
      const zf::S t205 = it203.target;
      zf::S s208;
      {
        zf::Acc acc212(st);
        for (zf::Arcs it209(st, t205); it209.next();) {
          rt.tick();
          const zf::Label h210 = it209.label;
          const zf::S t211 = it209.target;
          const zf::Path hp220 = zf::Path::one(h210);
          const zf::Path p221 = zf::Path::cat(K0, hp220);
          zf::S s214;
          {
            zf::Acc acc218(st);
            for (zf::Arcs it215(st, t211); it215.next();) {
              if (!(it215.label == 1)) continue;
              rt.tick();
              const zf::Label h216 = it215.label;
              const zf::S t217 = it215.target;
              if (m164 == zf::kUnset) m164 = mk165();
              if (m167 == zf::kUnset) m167 = mk168();
              const zf::S s222 = r2(rt, K4, p221, t217, m164, m167, m167);
              const zf::S r219 = s222;
              acc218.add(r219);
            }
            s214 = acc218.done();
          }
          zf::S s223;
          {
            zf::Acc acc227(st);
            for (zf::Arcs it224(st, t211); it224.next();) {
              if (!(it224.label == 2)) continue;
              rt.tick();
              const zf::Label h225 = it224.label;
              const zf::S t226 = it224.target;
              zf::S s229;
              {
                zf::Acc acc233(st);
                for (zf::Arcs it230(st, t226); it230.next();) {
                  rt.tick();
                  const zf::Label h231 = it230.label;
                  const zf::S t232 = it230.target;
                  const zf::Path hp235 = zf::Path::one(h231);
                  const zf::Path p236 = zf::Path::cat(K0, hp235);
                  if (m164 == zf::kUnset) m164 = mk165();
                  if (m167 == zf::kUnset) m167 = mk168();
                  const zf::S s237 = r2(rt, p236, p221, t232, m164, m167, m167);
                  const zf::S r234 = s237;
                  acc233.add(r234);
                }
                s229 = acc233.done();
              }
              const zf::S r228 = s229;
              acc227.add(r228);
            }
            s223 = acc227.done();
          }
          const zf::S r213 = zf::mat(st, zf::uni(zf::base(s214), zf::base(s223)));
          acc212.add(r213);
        }
        s208 = acc212.done();
      }
      const zf::S r207 = s208;
      acc206.add(r207);
    }
    s202 = acc206.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1), zf::base(s202)));
}
}

static const zf::Program programs[] = {
  {"ac809d356f03fe24a120", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
