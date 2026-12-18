// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key 7e154d817e649acb48a9
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-lenprefix.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1};
static const zf::Path K1{3};
static const zf::Path K2{2};
static const zf::Path K3{3, 100, 52};
static const zf::Path K4{3, 100, 50};
static const zf::Path K5{3, 100, 51};
static const zf::Path K6{3, 100, 49};
static const zf::Label L0d[] = {3, 100, 49, 2, 50, 2, 51, 2, 52};
static const uint32_t L0e[] = {9};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {3, 100, 49, 3, 100, 50, 3, 100, 49, 3, 100, 50, 3, 100, 49, 3, 100, 50, 3, 100, 50, 3, 100, 49, 3, 100, 49, 3, 100, 51, 3, 100, 49, 3, 100, 51, 3, 100, 49, 3, 100, 51, 3, 100, 51, 3, 100, 49, 3, 100, 50, 3, 100, 49, 3, 100, 49, 3, 100, 50, 3, 100, 50, 3, 100, 49, 3, 100, 50, 3, 100, 49, 3, 100, 50, 3, 100, 52, 3, 100, 50, 3, 100, 52, 3, 100, 50, 3, 100, 52, 3, 100, 52, 3, 100, 50, 3, 100, 51, 3, 100, 49, 3, 100, 49, 3, 100, 51, 3, 100, 51, 3, 100, 49, 3, 100, 51, 3, 100, 49, 3, 100, 51, 3, 100, 52, 3, 100, 51, 3, 100, 52, 3, 100, 51, 3, 100, 52, 3, 100, 52, 3, 100, 51, 3, 100, 52, 3, 100, 50, 3, 100, 50, 3, 100, 52, 3, 100, 52, 3, 100, 50, 3, 100, 52, 3, 100, 50, 3, 100, 52, 3, 100, 51, 3, 100, 51, 3, 100, 52, 3, 100, 52, 3, 100, 51, 3, 100, 52, 3, 100, 51};
static const uint32_t L1e[] = {12, 24, 36, 48, 60, 72, 84, 96, 108, 120, 132, 144, 156, 168, 180, 192};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {3, 100, 49, 3, 100, 49, 3, 100, 50, 3, 100, 50, 3, 100, 51, 3, 100, 51, 3, 100, 52, 3, 100, 52};
static const uint32_t L2e[] = {6, 12, 18, 24};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1};
static const uint32_t L3e[] = {1};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {2};
static const uint32_t L4e[] = {1};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {3};
static const uint32_t L5e[] = {1};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {3, 100, 49};
static const uint32_t L6e[] = {3};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {3, 100, 50};
static const uint32_t L7e[] = {3};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {3, 100, 51};
static const uint32_t L8e[] = {3};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {3, 100, 52};
static const uint32_t L9e[] = {3};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {3, 100, 52, 1};
static const uint32_t L10e[] = {4};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {3, 100, 49, 2, 96};
static const uint32_t L11e[] = {5};
static zf::S L11 = zf::kEmpty;
static const zf::Label L12d[] = {3, 100, 51, 1};
static const uint32_t L12e[] = {4};
static zf::S L12 = zf::kEmpty;
static const zf::Label L13d[] = {3, 100, 50, 2, 96};
static const uint32_t L13e[] = {5};
static zf::S L13 = zf::kEmpty;
static const zf::Label L14d[] = {3, 100, 51, 2, 96};
static const uint32_t L14e[] = {5};
static zf::S L14 = zf::kEmpty;
static const zf::Label L15d[] = {3, 100, 50, 1};
static const uint32_t L15e[] = {4};
static zf::S L15 = zf::kEmpty;
static const zf::Label L16d[] = {3, 100, 52, 2, 96};
static const uint32_t L16e[] = {5};
static zf::S L16 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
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
      const zf::S s213 = zf::has_depth_in(st, t210, 1, {1}, true) ? L3 : zf::kEmpty;
      zf::S s214;
      {
        zf::Acc acc218(st);
        for (zf::Arcs it215(st, t210); it215.next();) {
          if (!(it215.label == 2)) continue;
          rt.tick();
          const zf::Label h216 = it215.label;
          const zf::S t217 = it215.target;
          zf::S s220;
          {
            zf::Acc acc224(st);
            for (zf::Arcs it221(st, t217); it221.next();) {
              rt.tick();
              const zf::Label h222 = it221.label;
              const zf::S t223 = it221.target;
              const zf::Path hp226 = zf::Path::one(h222);
              const zf::Path p227 = zf::Path::cat(K2, hp226);
              const zf::S r225 = zf::mat(st, zf::single(st, p227));
              acc224.add(r225);
            }
            s220 = acc224.done();
          }
          const zf::S r219 = s220;
          acc218.add(r219);
        }
        s214 = acc218.done();
      }
      zf::S s228;
      {
        zf::Acc acc232(st);
        for (zf::Arcs it229(st, t210); it229.next();) {
          if (!(it229.label == 3)) continue;
          rt.tick();
          const zf::Label h230 = it229.label;
          const zf::S t231 = it229.target;
          zf::S s234;
          {
            zf::Acc acc238(st);
            for (zf::Arcs it235(st, t231); it235.next();) {
              rt.tick();
              const zf::Label h236 = it235.label;
              const zf::S t237 = it235.target;
              const zf::Path hp246 = zf::Path::one(h236);
              const zf::Path p247 = zf::Path::cat(K1, hp246);
              zf::S s240;
              {
                zf::Acc acc244(st);
                for (zf::Arcs it241(st, t237); it241.next();) {
                  rt.tick();
                  const zf::Label h242 = it241.label;
                  const zf::S t243 = it241.target;
                  const zf::Path hp248 = zf::Path::one(h242);
                  const zf::Path p249 = zf::Path::cat(p247, hp248);
                  const zf::S r245 = zf::mat(st, zf::single(st, p249));
                  acc244.add(r245);
                }
                s240 = acc244.done();
              }
              const zf::S r239 = s240;
              acc238.add(r239);
            }
            s234 = acc238.done();
          }
          const zf::S r233 = s234;
          acc232.add(r233);
        }
        s228 = acc232.done();
      }
      const zf::S s250 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L2), zf::union_of({s213, s214, s228})), zf::base(t210)));
      const zf::Path p251 = zf::Path::cat(a0, K0);
      const zf::S r212 = zf::mat(st, zf::wrap(zf::base(s250), p251));
      acc211.add(r212);
    }
    s207 = acc211.done();
  }
  zf::S s252;
  {
    zf::Acc acc256(st);
    for (zf::Arcs it253(st, b0); it253.next();) {
      if (!(it253.label == 2)) continue;
      rt.tick();
      const zf::Label h254 = it253.label;
      const zf::S t255 = it253.target;
      zf::S s258;
      {
        zf::Acc acc262(st);
        for (zf::Arcs it259(st, t255); it259.next();) {
          rt.tick();
          const zf::Label h260 = it259.label;
          const zf::S t261 = it259.target;
          const zf::S s264 = zf::has_depth_in(st, t261, 1, {1}, true) ? L3 : zf::kEmpty;
          zf::S s265;
          {
            zf::Acc acc269(st);
            for (zf::Arcs it266(st, t261); it266.next();) {
              if (!(it266.label == 2)) continue;
              rt.tick();
              const zf::Label h267 = it266.label;
              const zf::S t268 = it266.target;
              zf::S s271;
              {
                zf::Acc acc275(st);
                for (zf::Arcs it272(st, t268); it272.next();) {
                  rt.tick();
                  const zf::Label h273 = it272.label;
                  const zf::S t274 = it272.target;
                  const zf::Path hp277 = zf::Path::one(h273);
                  const zf::Path p278 = zf::Path::cat(K2, hp277);
                  const zf::S r276 = zf::mat(st, zf::single(st, p278));
                  acc275.add(r276);
                }
                s271 = acc275.done();
              }
              const zf::S r270 = s271;
              acc269.add(r270);
            }
            s265 = acc269.done();
          }
          zf::S s279;
          {
            zf::Acc acc283(st);
            for (zf::Arcs it280(st, t261); it280.next();) {
              if (!(it280.label == 3)) continue;
              rt.tick();
              const zf::Label h281 = it280.label;
              const zf::S t282 = it280.target;
              zf::S s285;
              {
                zf::Acc acc289(st);
                for (zf::Arcs it286(st, t282); it286.next();) {
                  rt.tick();
                  const zf::Label h287 = it286.label;
                  const zf::S t288 = it286.target;
                  const zf::Path hp297 = zf::Path::one(h287);
                  const zf::Path p298 = zf::Path::cat(K1, hp297);
                  zf::S s291;
                  {
                    zf::Acc acc295(st);
                    for (zf::Arcs it292(st, t288); it292.next();) {
                      rt.tick();
                      const zf::Label h293 = it292.label;
                      const zf::S t294 = it292.target;
                      const zf::Path hp299 = zf::Path::one(h293);
                      const zf::Path p300 = zf::Path::cat(p298, hp299);
                      const zf::S r296 = zf::mat(st, zf::single(st, p300));
                      acc295.add(r296);
                    }
                    s291 = acc295.done();
                  }
                  const zf::S r290 = s291;
                  acc289.add(r290);
                }
                s285 = acc289.done();
              }
              const zf::S r284 = s285;
              acc283.add(r284);
            }
            s279 = acc283.done();
          }
          const zf::S s301 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L2), zf::union_of({s264, s265, s279})), zf::base(t261)));
          const zf::Path hp302 = zf::Path::one(h260);
          const zf::Path p303 = zf::Path::cat(K2, hp302);
          const zf::Path p304 = zf::Path::cat(a0, p303);
          const zf::S r263 = zf::mat(st, zf::wrap(zf::base(s301), p304));
          acc262.add(r263);
        }
        s258 = acc262.done();
      }
      const zf::S r257 = s258;
      acc256.add(r257);
    }
    s252 = acc256.done();
  }
  zf::S s305;
  {
    zf::Acc acc309(st);
    for (zf::Arcs it306(st, b0); it306.next();) {
      if (!(it306.label == 3)) continue;
      rt.tick();
      const zf::Label h307 = it306.label;
      const zf::S t308 = it306.target;
      zf::S s311;
      {
        zf::Acc acc315(st);
        for (zf::Arcs it312(st, t308); it312.next();) {
          rt.tick();
          const zf::Label h313 = it312.label;
          const zf::S t314 = it312.target;
          const zf::Path hp361 = zf::Path::one(h313);
          const zf::Path p362 = zf::Path::cat(K1, hp361);
          zf::S s317;
          {
            zf::Acc acc321(st);
            for (zf::Arcs it318(st, t314); it318.next();) {
              rt.tick();
              const zf::Label h319 = it318.label;
              const zf::S t320 = it318.target;
              const zf::S s323 = zf::has_depth_in(st, t320, 1, {1}, true) ? L3 : zf::kEmpty;
              zf::S s324;
              {
                zf::Acc acc328(st);
                for (zf::Arcs it325(st, t320); it325.next();) {
                  if (!(it325.label == 2)) continue;
                  rt.tick();
                  const zf::Label h326 = it325.label;
                  const zf::S t327 = it325.target;
                  zf::S s330;
                  {
                    zf::Acc acc334(st);
                    for (zf::Arcs it331(st, t327); it331.next();) {
                      rt.tick();
                      const zf::Label h332 = it331.label;
                      const zf::S t333 = it331.target;
                      const zf::Path hp336 = zf::Path::one(h332);
                      const zf::Path p337 = zf::Path::cat(K2, hp336);
                      const zf::S r335 = zf::mat(st, zf::single(st, p337));
                      acc334.add(r335);
                    }
                    s330 = acc334.done();
                  }
                  const zf::S r329 = s330;
                  acc328.add(r329);
                }
                s324 = acc328.done();
              }
              zf::S s338;
              {
                zf::Acc acc342(st);
                for (zf::Arcs it339(st, t320); it339.next();) {
                  if (!(it339.label == 3)) continue;
                  rt.tick();
                  const zf::Label h340 = it339.label;
                  const zf::S t341 = it339.target;
                  zf::S s344;
                  {
                    zf::Acc acc348(st);
                    for (zf::Arcs it345(st, t341); it345.next();) {
                      rt.tick();
                      const zf::Label h346 = it345.label;
                      const zf::S t347 = it345.target;
                      const zf::Path hp356 = zf::Path::one(h346);
                      const zf::Path p357 = zf::Path::cat(K1, hp356);
                      zf::S s350;
                      {
                        zf::Acc acc354(st);
                        for (zf::Arcs it351(st, t347); it351.next();) {
                          rt.tick();
                          const zf::Label h352 = it351.label;
                          const zf::S t353 = it351.target;
                          const zf::Path hp358 = zf::Path::one(h352);
                          const zf::Path p359 = zf::Path::cat(p357, hp358);
                          const zf::S r355 = zf::mat(st, zf::single(st, p359));
                          acc354.add(r355);
                        }
                        s350 = acc354.done();
                      }
                      const zf::S r349 = s350;
                      acc348.add(r349);
                    }
                    s344 = acc348.done();
                  }
                  const zf::S r343 = s344;
                  acc342.add(r343);
                }
                s338 = acc342.done();
              }
              const zf::S s360 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L2), zf::union_of({s323, s324, s338})), zf::base(t320)));
              const zf::Path hp363 = zf::Path::one(h319);
              const zf::Path p364 = zf::Path::cat(p362, hp363);
              const zf::Path p365 = zf::Path::cat(a0, p364);
              const zf::S r322 = zf::mat(st, zf::wrap(zf::base(s360), p365));
              acc321.add(r322);
            }
            s317 = acc321.done();
          }
          const zf::S r316 = s317;
          acc315.add(r316);
        }
        s311 = acc315.done();
      }
      const zf::S r310 = s311;
      acc309.add(r310);
    }
    s305 = acc309.done();
  }
  return zf::mat(st, zf::union_of({s207, s252, s305}));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m378 = zf::kUnset;
  auto mk379 = [&]() -> zf::S {
    const zf::S s380 = st.unwrap(b1, a1);
    const zf::S s381 = zf::mat(st, zf::res(st, zf::base(s380), zf::base(L3)));
    return s381;
  };
  zf::S m382 = zf::kUnset;
  auto mk383 = [&]() -> zf::S {
    const zf::S s384 = st.unwrap(b1, a1);
    const zf::S s385 = zf::mat(st, zf::res(st, zf::base(s384), zf::base(L4)));
    return s385;
  };
  zf::S m386 = zf::kUnset;
  auto mk387 = [&]() -> zf::S {
    const zf::S s388 = st.unwrap(b1, a1);
    const zf::S s389 = zf::mat(st, zf::res(st, zf::base(s388), zf::base(L5)));
    return s389;
  };
  zf::S s366;
  {
    zf::Acc acc370(st);
    for (zf::Arcs it367(st, b0); it367.next();) {
      if (!(it367.label == 1)) continue;
      rt.tick();
      const zf::Label h368 = it367.label;
      const zf::S t369 = it367.target;
      zf::S s372;
      {
        zf::Acc acc376(st);
        for (zf::Arcs it373(st, t369); it373.next();) {
          if (!(it373.label == 1)) continue;
          rt.tick();
          const zf::Label h374 = it373.label;
          const zf::S t375 = it373.target;
          if (m378 == zf::kUnset) m378 = mk379();
          if (m382 == zf::kUnset) m382 = mk383();
          if (m386 == zf::kUnset) m386 = mk387();
          const zf::S s390 = r2(rt, K0, a0, K0, a1, t375, m378, m382, m386, b1);
          const zf::S r377 = s390;
          acc376.add(r377);
        }
        s372 = acc376.done();
      }
      zf::S s391;
      {
        zf::Acc acc395(st);
        for (zf::Arcs it392(st, t369); it392.next();) {
          if (!(it392.label == 2)) continue;
          rt.tick();
          const zf::Label h393 = it392.label;
          const zf::S t394 = it392.target;
          zf::S s397;
          {
            zf::Acc acc401(st);
            for (zf::Arcs it398(st, t394); it398.next();) {
              rt.tick();
              const zf::Label h399 = it398.label;
              const zf::S t400 = it398.target;
              const zf::Path hp403 = zf::Path::one(h399);
              const zf::Path p404 = zf::Path::cat(K2, hp403);
              if (m378 == zf::kUnset) m378 = mk379();
              if (m382 == zf::kUnset) m382 = mk383();
              if (m386 == zf::kUnset) m386 = mk387();
              const zf::S s405 = r2(rt, p404, a0, K0, a1, t400, m378, m382, m386, b1);
              const zf::S r402 = s405;
              acc401.add(r402);
            }
            s397 = acc401.done();
          }
          const zf::S r396 = s397;
          acc395.add(r396);
        }
        s391 = acc395.done();
      }
      zf::S s406;
      {
        zf::Acc acc410(st);
        for (zf::Arcs it407(st, t369); it407.next();) {
          if (!(it407.label == 3)) continue;
          rt.tick();
          const zf::Label h408 = it407.label;
          const zf::S t409 = it407.target;
          zf::S s412;
          {
            zf::Acc acc416(st);
            for (zf::Arcs it413(st, t409); it413.next();) {
              rt.tick();
              const zf::Label h414 = it413.label;
              const zf::S t415 = it413.target;
              const zf::Path hp424 = zf::Path::one(h414);
              const zf::Path p425 = zf::Path::cat(K1, hp424);
              zf::S s418;
              {
                zf::Acc acc422(st);
                for (zf::Arcs it419(st, t415); it419.next();) {
                  rt.tick();
                  const zf::Label h420 = it419.label;
                  const zf::S t421 = it419.target;
                  const zf::Path hp426 = zf::Path::one(h420);
                  const zf::Path p427 = zf::Path::cat(p425, hp426);
                  if (m378 == zf::kUnset) m378 = mk379();
                  if (m382 == zf::kUnset) m382 = mk383();
                  if (m386 == zf::kUnset) m386 = mk387();
                  const zf::S s428 = r2(rt, p427, a0, K0, a1, t421, m378, m382, m386, b1);
                  const zf::S r423 = s428;
                  acc422.add(r423);
                }
                s418 = acc422.done();
              }
              const zf::S r417 = s418;
              acc416.add(r417);
            }
            s412 = acc416.done();
          }
          const zf::S r411 = s412;
          acc410.add(r411);
        }
        s406 = acc410.done();
      }
      const zf::S r371 = zf::mat(st, zf::union_of({s372, s391, s406}));
      acc370.add(r371);
    }
    s366 = acc370.done();
  }
  zf::S s429;
  {
    zf::Acc acc433(st);
    for (zf::Arcs it430(st, b0); it430.next();) {
      if (!(it430.label == 2)) continue;
      rt.tick();
      const zf::Label h431 = it430.label;
      const zf::S t432 = it430.target;
      zf::S s435;
      {
        zf::Acc acc439(st);
        for (zf::Arcs it436(st, t432); it436.next();) {
          rt.tick();
          const zf::Label h437 = it436.label;
          const zf::S t438 = it436.target;
          const zf::Path hp447 = zf::Path::one(h437);
          const zf::Path p448 = zf::Path::cat(K2, hp447);
          zf::S s441;
          {
            zf::Acc acc445(st);
            for (zf::Arcs it442(st, t438); it442.next();) {
              if (!(it442.label == 1)) continue;
              rt.tick();
              const zf::Label h443 = it442.label;
              const zf::S t444 = it442.target;
              if (m378 == zf::kUnset) m378 = mk379();
              if (m382 == zf::kUnset) m382 = mk383();
              if (m386 == zf::kUnset) m386 = mk387();
              const zf::S s449 = r2(rt, K0, a0, p448, a1, t444, m378, m382, m386, b1);
              const zf::S r446 = s449;
              acc445.add(r446);
            }
            s441 = acc445.done();
          }
          zf::S s450;
          {
            zf::Acc acc454(st);
            for (zf::Arcs it451(st, t438); it451.next();) {
              if (!(it451.label == 2)) continue;
              rt.tick();
              const zf::Label h452 = it451.label;
              const zf::S t453 = it451.target;
              zf::S s456;
              {
                zf::Acc acc460(st);
                for (zf::Arcs it457(st, t453); it457.next();) {
                  rt.tick();
                  const zf::Label h458 = it457.label;
                  const zf::S t459 = it457.target;
                  const zf::Path hp462 = zf::Path::one(h458);
                  const zf::Path p463 = zf::Path::cat(K2, hp462);
                  if (m378 == zf::kUnset) m378 = mk379();
                  if (m382 == zf::kUnset) m382 = mk383();
                  if (m386 == zf::kUnset) m386 = mk387();
                  const zf::S s464 = r2(rt, p463, a0, p448, a1, t459, m378, m382, m386, b1);
                  const zf::S r461 = s464;
                  acc460.add(r461);
                }
                s456 = acc460.done();
              }
              const zf::S r455 = s456;
              acc454.add(r455);
            }
            s450 = acc454.done();
          }
          zf::S s465;
          {
            zf::Acc acc469(st);
            for (zf::Arcs it466(st, t438); it466.next();) {
              if (!(it466.label == 3)) continue;
              rt.tick();
              const zf::Label h467 = it466.label;
              const zf::S t468 = it466.target;
              zf::S s471;
              {
                zf::Acc acc475(st);
                for (zf::Arcs it472(st, t468); it472.next();) {
                  rt.tick();
                  const zf::Label h473 = it472.label;
                  const zf::S t474 = it472.target;
                  const zf::Path hp483 = zf::Path::one(h473);
                  const zf::Path p484 = zf::Path::cat(K1, hp483);
                  zf::S s477;
                  {
                    zf::Acc acc481(st);
                    for (zf::Arcs it478(st, t474); it478.next();) {
                      rt.tick();
                      const zf::Label h479 = it478.label;
                      const zf::S t480 = it478.target;
                      const zf::Path hp485 = zf::Path::one(h479);
                      const zf::Path p486 = zf::Path::cat(p484, hp485);
                      if (m378 == zf::kUnset) m378 = mk379();
                      if (m382 == zf::kUnset) m382 = mk383();
                      if (m386 == zf::kUnset) m386 = mk387();
                      const zf::S s487 = r2(rt, p486, a0, p448, a1, t480, m378, m382, m386, b1);
                      const zf::S r482 = s487;
                      acc481.add(r482);
                    }
                    s477 = acc481.done();
                  }
                  const zf::S r476 = s477;
                  acc475.add(r476);
                }
                s471 = acc475.done();
              }
              const zf::S r470 = s471;
              acc469.add(r470);
            }
            s465 = acc469.done();
          }
          const zf::S r440 = zf::mat(st, zf::union_of({s441, s450, s465}));
          acc439.add(r440);
        }
        s435 = acc439.done();
      }
      const zf::S r434 = s435;
      acc433.add(r434);
    }
    s429 = acc433.done();
  }
  zf::S s488;
  {
    zf::Acc acc492(st);
    for (zf::Arcs it489(st, b0); it489.next();) {
      if (!(it489.label == 3)) continue;
      rt.tick();
      const zf::Label h490 = it489.label;
      const zf::S t491 = it489.target;
      zf::S s494;
      {
        zf::Acc acc498(st);
        for (zf::Arcs it495(st, t491); it495.next();) {
          rt.tick();
          const zf::Label h496 = it495.label;
          const zf::S t497 = it495.target;
          const zf::Path hp512 = zf::Path::one(h496);
          const zf::Path p513 = zf::Path::cat(K1, hp512);
          zf::S s500;
          {
            zf::Acc acc504(st);
            for (zf::Arcs it501(st, t497); it501.next();) {
              rt.tick();
              const zf::Label h502 = it501.label;
              const zf::S t503 = it501.target;
              const zf::Path hp514 = zf::Path::one(h502);
              const zf::Path p515 = zf::Path::cat(p513, hp514);
              zf::S s506;
              {
                zf::Acc acc510(st);
                for (zf::Arcs it507(st, t503); it507.next();) {
                  if (!(it507.label == 1)) continue;
                  rt.tick();
                  const zf::Label h508 = it507.label;
                  const zf::S t509 = it507.target;
                  if (m378 == zf::kUnset) m378 = mk379();
                  if (m382 == zf::kUnset) m382 = mk383();
                  if (m386 == zf::kUnset) m386 = mk387();
                  const zf::S s516 = r2(rt, K0, a0, p515, a1, t509, m378, m382, m386, b1);
                  const zf::S r511 = s516;
                  acc510.add(r511);
                }
                s506 = acc510.done();
              }
              zf::S s517;
              {
                zf::Acc acc521(st);
                for (zf::Arcs it518(st, t503); it518.next();) {
                  if (!(it518.label == 2)) continue;
                  rt.tick();
                  const zf::Label h519 = it518.label;
                  const zf::S t520 = it518.target;
                  zf::S s523;
                  {
                    zf::Acc acc527(st);
                    for (zf::Arcs it524(st, t520); it524.next();) {
                      rt.tick();
                      const zf::Label h525 = it524.label;
                      const zf::S t526 = it524.target;
                      const zf::Path hp529 = zf::Path::one(h525);
                      const zf::Path p530 = zf::Path::cat(K2, hp529);
                      if (m378 == zf::kUnset) m378 = mk379();
                      if (m382 == zf::kUnset) m382 = mk383();
                      if (m386 == zf::kUnset) m386 = mk387();
                      const zf::S s531 = r2(rt, p530, a0, p515, a1, t526, m378, m382, m386, b1);
                      const zf::S r528 = s531;
                      acc527.add(r528);
                    }
                    s523 = acc527.done();
                  }
                  const zf::S r522 = s523;
                  acc521.add(r522);
                }
                s517 = acc521.done();
              }
              zf::S s532;
              {
                zf::Acc acc536(st);
                for (zf::Arcs it533(st, t503); it533.next();) {
                  if (!(it533.label == 3)) continue;
                  rt.tick();
                  const zf::Label h534 = it533.label;
                  const zf::S t535 = it533.target;
                  zf::S s538;
                  {
                    zf::Acc acc542(st);
                    for (zf::Arcs it539(st, t535); it539.next();) {
                      rt.tick();
                      const zf::Label h540 = it539.label;
                      const zf::S t541 = it539.target;
                      const zf::Path hp550 = zf::Path::one(h540);
                      const zf::Path p551 = zf::Path::cat(K1, hp550);
                      zf::S s544;
                      {
                        zf::Acc acc548(st);
                        for (zf::Arcs it545(st, t541); it545.next();) {
                          rt.tick();
                          const zf::Label h546 = it545.label;
                          const zf::S t547 = it545.target;
                          const zf::Path hp552 = zf::Path::one(h546);
                          const zf::Path p553 = zf::Path::cat(p551, hp552);
                          if (m378 == zf::kUnset) m378 = mk379();
                          if (m382 == zf::kUnset) m382 = mk383();
                          if (m386 == zf::kUnset) m386 = mk387();
                          const zf::S s554 = r2(rt, p553, a0, p515, a1, t547, m378, m382, m386, b1);
                          const zf::S r549 = s554;
                          acc548.add(r549);
                        }
                        s544 = acc548.done();
                      }
                      const zf::S r543 = s544;
                      acc542.add(r543);
                    }
                    s538 = acc542.done();
                  }
                  const zf::S r537 = s538;
                  acc536.add(r537);
                }
                s532 = acc536.done();
              }
              const zf::S r505 = zf::mat(st, zf::union_of({s506, s517, s532}));
              acc504.add(r505);
            }
            s500 = acc504.done();
          }
          const zf::S r499 = s500;
          acc498.add(r499);
        }
        s494 = acc498.done();
      }
      const zf::S r493 = s494;
      acc492.add(r493);
    }
    s488 = acc492.done();
  }
  return zf::mat(st, zf::union_of({s366, s429, s488}));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s557 = zf::mat(st, zf::single(st, a3));
  const zf::S s558 = zf::mat(st, zf::inter(zf::base(s557), zf::base(L6)));
  const zf::S s559 = st.unwrap(s558, K1);
  const zf::S s560 = st.unwrap(s558, K2);
  const zf::S s561 = st.unwrap(s558, K0);
  const zf::Path p563 = zf::Path::cat(a1, a2);
  const zf::Path p564 = zf::Path::cat(p563, a0);
  const zf::S s565 = zf::mat(st, zf::single(st, p564));
  zf::S s562;
  {
    zf::Acc acc569(st);
    for (zf::Arcs it566(st, s565); it566.next();) {
      if (!(it566.label == 1)) continue;
      rt.tick();
      const zf::Label h567 = it566.label;
      const zf::S t568 = it566.target;
      const zf::S s571 = r3(rt, K0, t568);
      const zf::S r570 = s571;
      acc569.add(r570);
    }
    s562 = acc569.done();
  }
  zf::S s572;
  {
    zf::Acc acc576(st);
    for (zf::Arcs it573(st, s565); it573.next();) {
      if (!(it573.label == 2)) continue;
      rt.tick();
      const zf::Label h574 = it573.label;
      const zf::S t575 = it573.target;
      zf::S s578;
      {
        zf::Acc acc582(st);
        for (zf::Arcs it579(st, t575); it579.next();) {
          rt.tick();
          const zf::Label h580 = it579.label;
          const zf::S t581 = it579.target;
          const zf::Path hp584 = zf::Path::one(h580);
          const zf::Path p585 = zf::Path::cat(K2, hp584);
          const zf::S s586 = r3(rt, p585, t581);
          const zf::S r583 = s586;
          acc582.add(r583);
        }
        s578 = acc582.done();
      }
      const zf::S r577 = s578;
      acc576.add(r577);
    }
    s572 = acc576.done();
  }
  zf::S s587;
  {
    zf::Acc acc591(st);
    for (zf::Arcs it588(st, s565); it588.next();) {
      if (!(it588.label == 3)) continue;
      rt.tick();
      const zf::Label h589 = it588.label;
      const zf::S t590 = it588.target;
      zf::S s593;
      {
        zf::Acc acc597(st);
        for (zf::Arcs it594(st, t590); it594.next();) {
          rt.tick();
          const zf::Label h595 = it594.label;
          const zf::S t596 = it594.target;
          const zf::Path hp605 = zf::Path::one(h595);
          const zf::Path p606 = zf::Path::cat(K1, hp605);
          zf::S s599;
          {
            zf::Acc acc603(st);
            for (zf::Arcs it600(st, t596); it600.next();) {
              rt.tick();
              const zf::Label h601 = it600.label;
              const zf::S t602 = it600.target;
              const zf::Path hp607 = zf::Path::one(h601);
              const zf::Path p608 = zf::Path::cat(p606, hp607);
              const zf::S s609 = r3(rt, p608, t602);
              const zf::S r604 = s609;
              acc603.add(r604);
            }
            s599 = acc603.done();
          }
          const zf::S r598 = s599;
          acc597.add(r598);
        }
        s593 = acc597.done();
      }
      const zf::S r592 = s593;
      acc591.add(r592);
    }
    s587 = acc591.done();
  }
  const zf::S s610 = zf::mat(st, zf::inter(zf::base(s557), zf::base(L7)));
  const zf::S s611 = st.unwrap(s610, K1);
  const zf::S s612 = st.unwrap(s610, K2);
  const zf::S s613 = st.unwrap(s610, K0);
  zf::S s614;
  {
    zf::Acc acc618(st);
    for (zf::Arcs it615(st, s565); it615.next();) {
      if (!(it615.label == 1)) continue;
      rt.tick();
      const zf::Label h616 = it615.label;
      const zf::S t617 = it615.target;
      const zf::S s620 = r4(rt, K0, t617);
      const zf::S r619 = s620;
      acc618.add(r619);
    }
    s614 = acc618.done();
  }
  zf::S s621;
  {
    zf::Acc acc625(st);
    for (zf::Arcs it622(st, s565); it622.next();) {
      if (!(it622.label == 2)) continue;
      rt.tick();
      const zf::Label h623 = it622.label;
      const zf::S t624 = it622.target;
      zf::S s627;
      {
        zf::Acc acc631(st);
        for (zf::Arcs it628(st, t624); it628.next();) {
          rt.tick();
          const zf::Label h629 = it628.label;
          const zf::S t630 = it628.target;
          const zf::Path hp633 = zf::Path::one(h629);
          const zf::Path p634 = zf::Path::cat(K2, hp633);
          const zf::S s635 = r4(rt, p634, t630);
          const zf::S r632 = s635;
          acc631.add(r632);
        }
        s627 = acc631.done();
      }
      const zf::S r626 = s627;
      acc625.add(r626);
    }
    s621 = acc625.done();
  }
  zf::S s636;
  {
    zf::Acc acc640(st);
    for (zf::Arcs it637(st, s565); it637.next();) {
      if (!(it637.label == 3)) continue;
      rt.tick();
      const zf::Label h638 = it637.label;
      const zf::S t639 = it637.target;
      zf::S s642;
      {
        zf::Acc acc646(st);
        for (zf::Arcs it643(st, t639); it643.next();) {
          rt.tick();
          const zf::Label h644 = it643.label;
          const zf::S t645 = it643.target;
          const zf::Path hp654 = zf::Path::one(h644);
          const zf::Path p655 = zf::Path::cat(K1, hp654);
          zf::S s648;
          {
            zf::Acc acc652(st);
            for (zf::Arcs it649(st, t645); it649.next();) {
              rt.tick();
              const zf::Label h650 = it649.label;
              const zf::S t651 = it649.target;
              const zf::Path hp656 = zf::Path::one(h650);
              const zf::Path p657 = zf::Path::cat(p655, hp656);
              const zf::S s658 = r4(rt, p657, t651);
              const zf::S r653 = s658;
              acc652.add(r653);
            }
            s648 = acc652.done();
          }
          const zf::S r647 = s648;
          acc646.add(r647);
        }
        s642 = acc646.done();
      }
      const zf::S r641 = s642;
      acc640.add(r641);
    }
    s636 = acc640.done();
  }
  const zf::S s659 = zf::mat(st, zf::inter(zf::base(s557), zf::base(L8)));
  const zf::S s660 = st.unwrap(s659, K1);
  const zf::S s661 = st.unwrap(s659, K2);
  const zf::S s662 = st.unwrap(s659, K0);
  zf::S s663;
  {
    zf::Acc acc667(st);
    for (zf::Arcs it664(st, s565); it664.next();) {
      if (!(it664.label == 1)) continue;
      rt.tick();
      const zf::Label h665 = it664.label;
      const zf::S t666 = it664.target;
      const zf::S s669 = r5(rt, K0, t666);
      const zf::S r668 = s669;
      acc667.add(r668);
    }
    s663 = acc667.done();
  }
  zf::S s670;
  {
    zf::Acc acc674(st);
    for (zf::Arcs it671(st, s565); it671.next();) {
      if (!(it671.label == 2)) continue;
      rt.tick();
      const zf::Label h672 = it671.label;
      const zf::S t673 = it671.target;
      zf::S s676;
      {
        zf::Acc acc680(st);
        for (zf::Arcs it677(st, t673); it677.next();) {
          rt.tick();
          const zf::Label h678 = it677.label;
          const zf::S t679 = it677.target;
          const zf::Path hp682 = zf::Path::one(h678);
          const zf::Path p683 = zf::Path::cat(K2, hp682);
          const zf::S s684 = r5(rt, p683, t679);
          const zf::S r681 = s684;
          acc680.add(r681);
        }
        s676 = acc680.done();
      }
      const zf::S r675 = s676;
      acc674.add(r675);
    }
    s670 = acc674.done();
  }
  zf::S s685;
  {
    zf::Acc acc689(st);
    for (zf::Arcs it686(st, s565); it686.next();) {
      if (!(it686.label == 3)) continue;
      rt.tick();
      const zf::Label h687 = it686.label;
      const zf::S t688 = it686.target;
      zf::S s691;
      {
        zf::Acc acc695(st);
        for (zf::Arcs it692(st, t688); it692.next();) {
          rt.tick();
          const zf::Label h693 = it692.label;
          const zf::S t694 = it692.target;
          const zf::Path hp703 = zf::Path::one(h693);
          const zf::Path p704 = zf::Path::cat(K1, hp703);
          zf::S s697;
          {
            zf::Acc acc701(st);
            for (zf::Arcs it698(st, t694); it698.next();) {
              rt.tick();
              const zf::Label h699 = it698.label;
              const zf::S t700 = it698.target;
              const zf::Path hp705 = zf::Path::one(h699);
              const zf::Path p706 = zf::Path::cat(p704, hp705);
              const zf::S s707 = r5(rt, p706, t700);
              const zf::S r702 = s707;
              acc701.add(r702);
            }
            s697 = acc701.done();
          }
          const zf::S r696 = s697;
          acc695.add(r696);
        }
        s691 = acc695.done();
      }
      const zf::S r690 = s691;
      acc689.add(r690);
    }
    s685 = acc689.done();
  }
  const zf::S s708 = zf::mat(st, zf::inter(zf::base(s557), zf::base(L9)));
  const zf::S s709 = st.unwrap(s708, K1);
  const zf::S s710 = st.unwrap(s708, K2);
  const zf::S s711 = st.unwrap(s708, K0);
  zf::S s712;
  {
    zf::Acc acc716(st);
    for (zf::Arcs it713(st, s565); it713.next();) {
      if (!(it713.label == 1)) continue;
      rt.tick();
      const zf::Label h714 = it713.label;
      const zf::S t715 = it713.target;
      const zf::S s718 = r6(rt, K0, t715);
      const zf::S r717 = s718;
      acc716.add(r717);
    }
    s712 = acc716.done();
  }
  zf::S s719;
  {
    zf::Acc acc723(st);
    for (zf::Arcs it720(st, s565); it720.next();) {
      if (!(it720.label == 2)) continue;
      rt.tick();
      const zf::Label h721 = it720.label;
      const zf::S t722 = it720.target;
      zf::S s725;
      {
        zf::Acc acc729(st);
        for (zf::Arcs it726(st, t722); it726.next();) {
          rt.tick();
          const zf::Label h727 = it726.label;
          const zf::S t728 = it726.target;
          const zf::Path hp731 = zf::Path::one(h727);
          const zf::Path p732 = zf::Path::cat(K2, hp731);
          const zf::S s733 = r6(rt, p732, t728);
          const zf::S r730 = s733;
          acc729.add(r730);
        }
        s725 = acc729.done();
      }
      const zf::S r724 = s725;
      acc723.add(r724);
    }
    s719 = acc723.done();
  }
  zf::S s734;
  {
    zf::Acc acc738(st);
    for (zf::Arcs it735(st, s565); it735.next();) {
      if (!(it735.label == 3)) continue;
      rt.tick();
      const zf::Label h736 = it735.label;
      const zf::S t737 = it735.target;
      zf::S s740;
      {
        zf::Acc acc744(st);
        for (zf::Arcs it741(st, t737); it741.next();) {
          rt.tick();
          const zf::Label h742 = it741.label;
          const zf::S t743 = it741.target;
          const zf::Path hp752 = zf::Path::one(h742);
          const zf::Path p753 = zf::Path::cat(K1, hp752);
          zf::S s746;
          {
            zf::Acc acc750(st);
            for (zf::Arcs it747(st, t743); it747.next();) {
              rt.tick();
              const zf::Label h748 = it747.label;
              const zf::S t749 = it747.target;
              const zf::Path hp754 = zf::Path::one(h748);
              const zf::Path p755 = zf::Path::cat(p753, hp754);
              const zf::S s756 = r6(rt, p755, t749);
              const zf::S r751 = s756;
              acc750.add(r751);
            }
            s746 = acc750.done();
          }
          const zf::S r745 = s746;
          acc744.add(r745);
        }
        s740 = acc744.done();
      }
      const zf::S r739 = s740;
      acc738.add(r739);
    }
    s734 = acc738.done();
  }
  const zf::S s757 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::base(s559)), zf::base(s560))), zf::base(s561)), zf::mat(st, zf::union_of({s562, s572, s587})))), zf::mat(st, zf::cat(zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::base(s611)), zf::base(s612))), zf::base(s613)), zf::mat(st, zf::union_of({s614, s621, s636})))), zf::mat(st, zf::cat(zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::base(s660)), zf::base(s661))), zf::base(s662)), zf::mat(st, zf::union_of({s663, s670, s685})))), zf::mat(st, zf::cat(zf::uni(zf::tails_union(st, zf::uni(zf::tails_union(st, zf::base(s709)), zf::base(s710))), zf::base(s711)), zf::mat(st, zf::union_of({s712, s719, s734}))))}));
  zf::S s556;
  {
    zf::Acc acc761(st);
    for (zf::Arcs it758(st, s757); it758.next();) {
      if (!(it758.label == 1)) continue;
      rt.tick();
      const zf::Label h759 = it758.label;
      const zf::S t760 = it758.target;
      const zf::S s763 = r7(rt, K0, a3, t760, b1, b2, b3);
      const zf::S r762 = s763;
      acc761.add(r762);
    }
    s556 = acc761.done();
  }
  zf::S s764;
  {
    zf::Acc acc768(st);
    for (zf::Arcs it765(st, s757); it765.next();) {
      if (!(it765.label == 2)) continue;
      rt.tick();
      const zf::Label h766 = it765.label;
      const zf::S t767 = it765.target;
      zf::S s770;
      {
        zf::Acc acc774(st);
        for (zf::Arcs it771(st, t767); it771.next();) {
          rt.tick();
          const zf::Label h772 = it771.label;
          const zf::S t773 = it771.target;
          const zf::Path hp776 = zf::Path::one(h772);
          const zf::Path p777 = zf::Path::cat(K2, hp776);
          const zf::S s778 = r7(rt, p777, a3, t773, b1, b2, b3);
          const zf::S r775 = s778;
          acc774.add(r775);
        }
        s770 = acc774.done();
      }
      const zf::S r769 = s770;
      acc768.add(r769);
    }
    s764 = acc768.done();
  }
  zf::S s779;
  {
    zf::Acc acc783(st);
    for (zf::Arcs it780(st, s757); it780.next();) {
      if (!(it780.label == 3)) continue;
      rt.tick();
      const zf::Label h781 = it780.label;
      const zf::S t782 = it780.target;
      zf::S s785;
      {
        zf::Acc acc789(st);
        for (zf::Arcs it786(st, t782); it786.next();) {
          rt.tick();
          const zf::Label h787 = it786.label;
          const zf::S t788 = it786.target;
          const zf::Path hp797 = zf::Path::one(h787);
          const zf::Path p798 = zf::Path::cat(K1, hp797);
          zf::S s791;
          {
            zf::Acc acc795(st);
            for (zf::Arcs it792(st, t788); it792.next();) {
              rt.tick();
              const zf::Label h793 = it792.label;
              const zf::S t794 = it792.target;
              const zf::Path hp799 = zf::Path::one(h793);
              const zf::Path p800 = zf::Path::cat(p798, hp799);
              const zf::S s801 = r7(rt, p800, a3, t794, b1, b2, b3);
              const zf::S r796 = s801;
              acc795.add(r796);
            }
            s791 = acc795.done();
          }
          const zf::S r790 = s791;
          acc789.add(r790);
        }
        s785 = acc789.done();
      }
      const zf::S r784 = s785;
      acc783.add(r784);
    }
    s779 = acc783.done();
  }
  const zf::S s802 = zf::mat(st, zf::union_of({s556, s764, s779}));
  zf::S s555;
  {
    zf::Acc acc806(st);
    for (zf::Arcs it803(st, s802); it803.next();) {
      if (!(it803.label == 1)) continue;
      rt.tick();
      const zf::Label h804 = it803.label;
      const zf::S t805 = it803.target;
      const zf::S s808 = r8(rt, K0, a3, t805, b4);
      const zf::S r807 = s808;
      acc806.add(r807);
    }
    s555 = acc806.done();
  }
  zf::S s809;
  {
    zf::Acc acc813(st);
    for (zf::Arcs it810(st, s802); it810.next();) {
      if (!(it810.label == 2)) continue;
      rt.tick();
      const zf::Label h811 = it810.label;
      const zf::S t812 = it810.target;
      zf::S s815;
      {
        zf::Acc acc819(st);
        for (zf::Arcs it816(st, t812); it816.next();) {
          rt.tick();
          const zf::Label h817 = it816.label;
          const zf::S t818 = it816.target;
          const zf::Path hp821 = zf::Path::one(h817);
          const zf::Path p822 = zf::Path::cat(K2, hp821);
          const zf::S s823 = r8(rt, p822, a3, t818, b4);
          const zf::S r820 = s823;
          acc819.add(r820);
        }
        s815 = acc819.done();
      }
      const zf::S r814 = s815;
      acc813.add(r814);
    }
    s809 = acc813.done();
  }
  zf::S s824;
  {
    zf::Acc acc828(st);
    for (zf::Arcs it825(st, s802); it825.next();) {
      if (!(it825.label == 3)) continue;
      rt.tick();
      const zf::Label h826 = it825.label;
      const zf::S t827 = it825.target;
      zf::S s830;
      {
        zf::Acc acc834(st);
        for (zf::Arcs it831(st, t827); it831.next();) {
          rt.tick();
          const zf::Label h832 = it831.label;
          const zf::S t833 = it831.target;
          const zf::Path hp842 = zf::Path::one(h832);
          const zf::Path p843 = zf::Path::cat(K1, hp842);
          zf::S s836;
          {
            zf::Acc acc840(st);
            for (zf::Arcs it837(st, t833); it837.next();) {
              rt.tick();
              const zf::Label h838 = it837.label;
              const zf::S t839 = it837.target;
              const zf::Path hp844 = zf::Path::one(h838);
              const zf::Path p845 = zf::Path::cat(p843, hp844);
              const zf::S s846 = r8(rt, p845, a3, t839, b4);
              const zf::S r841 = s846;
              acc840.add(r841);
            }
            s836 = acc840.done();
          }
          const zf::S r835 = s836;
          acc834.add(r835);
        }
        s830 = acc834.done();
      }
      const zf::S r829 = s830;
      acc828.add(r829);
    }
    s824 = acc828.done();
  }
  return zf::mat(st, zf::union_of({s555, s809, s824}));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m893 = zf::kUnset;
  auto mk894 = [&]() -> zf::S {
    const zf::Path p895 = zf::Path::cat(K4, a0);
    const zf::S s896 = zf::mat(st, zf::uni(zf::base(L11), zf::single(st, p895)));
    return s896;
  };
  zf::S s847;
  {
    zf::Acc acc851(st);
    for (zf::Arcs it848(st, b0); it848.next();) {
      if (!(it848.label == 1)) continue;
      rt.tick();
      const zf::Label h849 = it848.label;
      const zf::S t850 = it848.target;
      const zf::S s853 = zf::has_depth_in(st, t850, 1, {1}, true) ? L10 : zf::kEmpty;
      zf::S s854;
      {
        zf::Acc acc858(st);
        for (zf::Arcs it855(st, t850); it855.next();) {
          if (!(it855.label == 2)) continue;
          rt.tick();
          const zf::Label h856 = it855.label;
          const zf::S t857 = it855.target;
          zf::S s860;
          {
            zf::Acc acc864(st);
            for (zf::Arcs it861(st, t857); it861.next();) {
              rt.tick();
              const zf::Label h862 = it861.label;
              const zf::S t863 = it861.target;
              const zf::Path hp866 = zf::Path::one(h862);
              const zf::Path p867 = zf::Path::cat(K2, hp866);
              const zf::Path p868 = zf::Path::cat(K3, p867);
              const zf::S r865 = zf::mat(st, zf::single(st, p868));
              acc864.add(r865);
            }
            s860 = acc864.done();
          }
          const zf::S r859 = s860;
          acc858.add(r859);
        }
        s854 = acc858.done();
      }
      zf::S s869;
      {
        zf::Acc acc873(st);
        for (zf::Arcs it870(st, t850); it870.next();) {
          if (!(it870.label == 3)) continue;
          rt.tick();
          const zf::Label h871 = it870.label;
          const zf::S t872 = it870.target;
          zf::S s875;
          {
            zf::Acc acc879(st);
            for (zf::Arcs it876(st, t872); it876.next();) {
              rt.tick();
              const zf::Label h877 = it876.label;
              const zf::S t878 = it876.target;
              const zf::Path hp887 = zf::Path::one(h877);
              const zf::Path p888 = zf::Path::cat(K1, hp887);
              zf::S s881;
              {
                zf::Acc acc885(st);
                for (zf::Arcs it882(st, t878); it882.next();) {
                  rt.tick();
                  const zf::Label h883 = it882.label;
                  const zf::S t884 = it882.target;
                  const zf::Path hp889 = zf::Path::one(h883);
                  const zf::Path p890 = zf::Path::cat(p888, hp889);
                  const zf::Path p891 = zf::Path::cat(K3, p890);
                  const zf::S r886 = zf::mat(st, zf::single(st, p891));
                  acc885.add(r886);
                }
                s881 = acc885.done();
              }
              const zf::S r880 = s881;
              acc879.add(r880);
            }
            s875 = acc879.done();
          }
          const zf::S r874 = s875;
          acc873.add(r874);
        }
        s869 = acc873.done();
      }
      zf::S s892 = zf::kEmpty;
      if (zf::has_groups(st, t850)) {
        if (m893 == zf::kUnset) m893 = mk894();
        s892 = zf::mat(st, zf::uni(zf::base(m893), zf::base(L12)));
      }
      const zf::S r852 = zf::mat(st, zf::union_of({s853, s854, s869, s892}));
      acc851.add(r852);
    }
    s847 = acc851.done();
  }
  zf::S s897;
  {
    zf::Acc acc901(st);
    for (zf::Arcs it898(st, b0); it898.next();) {
      if (!(it898.label == 2)) continue;
      rt.tick();
      const zf::Label h899 = it898.label;
      const zf::S t900 = it898.target;
      zf::S s903;
      {
        zf::Acc acc907(st);
        for (zf::Arcs it904(st, t900); it904.next();) {
          rt.tick();
          const zf::Label h905 = it904.label;
          const zf::S t906 = it904.target;
          const zf::S s909 = zf::has_depth_in(st, t906, 1, {1}, true) ? L10 : zf::kEmpty;
          zf::S s910;
          {
            zf::Acc acc914(st);
            for (zf::Arcs it911(st, t906); it911.next();) {
              if (!(it911.label == 2)) continue;
              rt.tick();
              const zf::Label h912 = it911.label;
              const zf::S t913 = it911.target;
              zf::S s916;
              {
                zf::Acc acc920(st);
                for (zf::Arcs it917(st, t913); it917.next();) {
                  rt.tick();
                  const zf::Label h918 = it917.label;
                  const zf::S t919 = it917.target;
                  const zf::Path hp922 = zf::Path::one(h918);
                  const zf::Path p923 = zf::Path::cat(K2, hp922);
                  const zf::Path p924 = zf::Path::cat(K3, p923);
                  const zf::S r921 = zf::mat(st, zf::single(st, p924));
                  acc920.add(r921);
                }
                s916 = acc920.done();
              }
              const zf::S r915 = s916;
              acc914.add(r915);
            }
            s910 = acc914.done();
          }
          zf::S s925;
          {
            zf::Acc acc929(st);
            for (zf::Arcs it926(st, t906); it926.next();) {
              if (!(it926.label == 3)) continue;
              rt.tick();
              const zf::Label h927 = it926.label;
              const zf::S t928 = it926.target;
              zf::S s931;
              {
                zf::Acc acc935(st);
                for (zf::Arcs it932(st, t928); it932.next();) {
                  rt.tick();
                  const zf::Label h933 = it932.label;
                  const zf::S t934 = it932.target;
                  const zf::Path hp943 = zf::Path::one(h933);
                  const zf::Path p944 = zf::Path::cat(K1, hp943);
                  zf::S s937;
                  {
                    zf::Acc acc941(st);
                    for (zf::Arcs it938(st, t934); it938.next();) {
                      rt.tick();
                      const zf::Label h939 = it938.label;
                      const zf::S t940 = it938.target;
                      const zf::Path hp945 = zf::Path::one(h939);
                      const zf::Path p946 = zf::Path::cat(p944, hp945);
                      const zf::Path p947 = zf::Path::cat(K3, p946);
                      const zf::S r942 = zf::mat(st, zf::single(st, p947));
                      acc941.add(r942);
                    }
                    s937 = acc941.done();
                  }
                  const zf::S r936 = s937;
                  acc935.add(r936);
                }
                s931 = acc935.done();
              }
              const zf::S r930 = s931;
              acc929.add(r930);
            }
            s925 = acc929.done();
          }
          const zf::Path hp949 = zf::Path::one(h905);
          zf::S s948 = zf::kEmpty;
          if (zf::has_groups(st, t906)) {
            if (m893 == zf::kUnset) m893 = mk894();
            const zf::Path p950 = zf::Path::cat(K2, hp949);
            const zf::Path p951 = zf::Path::cat(K5, p950);
            s948 = zf::mat(st, zf::uni(zf::base(m893), zf::single(st, p951)));
          }
          const zf::S r908 = zf::mat(st, zf::union_of({s909, s910, s925, s948}));
          acc907.add(r908);
        }
        s903 = acc907.done();
      }
      const zf::S r902 = s903;
      acc901.add(r902);
    }
    s897 = acc901.done();
  }
  zf::S s952;
  {
    zf::Acc acc956(st);
    for (zf::Arcs it953(st, b0); it953.next();) {
      if (!(it953.label == 3)) continue;
      rt.tick();
      const zf::Label h954 = it953.label;
      const zf::S t955 = it953.target;
      zf::S s958;
      {
        zf::Acc acc962(st);
        for (zf::Arcs it959(st, t955); it959.next();) {
          rt.tick();
          const zf::Label h960 = it959.label;
          const zf::S t961 = it959.target;
          const zf::Path hp1010 = zf::Path::one(h960);
          const zf::Path p1011 = zf::Path::cat(K1, hp1010);
          zf::S s964;
          {
            zf::Acc acc968(st);
            for (zf::Arcs it965(st, t961); it965.next();) {
              rt.tick();
              const zf::Label h966 = it965.label;
              const zf::S t967 = it965.target;
              const zf::S s970 = zf::has_depth_in(st, t967, 1, {1}, true) ? L10 : zf::kEmpty;
              zf::S s971;
              {
                zf::Acc acc975(st);
                for (zf::Arcs it972(st, t967); it972.next();) {
                  if (!(it972.label == 2)) continue;
                  rt.tick();
                  const zf::Label h973 = it972.label;
                  const zf::S t974 = it972.target;
                  zf::S s977;
                  {
                    zf::Acc acc981(st);
                    for (zf::Arcs it978(st, t974); it978.next();) {
                      rt.tick();
                      const zf::Label h979 = it978.label;
                      const zf::S t980 = it978.target;
                      const zf::Path hp983 = zf::Path::one(h979);
                      const zf::Path p984 = zf::Path::cat(K2, hp983);
                      const zf::Path p985 = zf::Path::cat(K3, p984);
                      const zf::S r982 = zf::mat(st, zf::single(st, p985));
                      acc981.add(r982);
                    }
                    s977 = acc981.done();
                  }
                  const zf::S r976 = s977;
                  acc975.add(r976);
                }
                s971 = acc975.done();
              }
              zf::S s986;
              {
                zf::Acc acc990(st);
                for (zf::Arcs it987(st, t967); it987.next();) {
                  if (!(it987.label == 3)) continue;
                  rt.tick();
                  const zf::Label h988 = it987.label;
                  const zf::S t989 = it987.target;
                  zf::S s992;
                  {
                    zf::Acc acc996(st);
                    for (zf::Arcs it993(st, t989); it993.next();) {
                      rt.tick();
                      const zf::Label h994 = it993.label;
                      const zf::S t995 = it993.target;
                      const zf::Path hp1004 = zf::Path::one(h994);
                      const zf::Path p1005 = zf::Path::cat(K1, hp1004);
                      zf::S s998;
                      {
                        zf::Acc acc1002(st);
                        for (zf::Arcs it999(st, t995); it999.next();) {
                          rt.tick();
                          const zf::Label h1000 = it999.label;
                          const zf::S t1001 = it999.target;
                          const zf::Path hp1006 = zf::Path::one(h1000);
                          const zf::Path p1007 = zf::Path::cat(p1005, hp1006);
                          const zf::Path p1008 = zf::Path::cat(K3, p1007);
                          const zf::S r1003 = zf::mat(st, zf::single(st, p1008));
                          acc1002.add(r1003);
                        }
                        s998 = acc1002.done();
                      }
                      const zf::S r997 = s998;
                      acc996.add(r997);
                    }
                    s992 = acc996.done();
                  }
                  const zf::S r991 = s992;
                  acc990.add(r991);
                }
                s986 = acc990.done();
              }
              const zf::Path hp1012 = zf::Path::one(h966);
              zf::S s1009 = zf::kEmpty;
              if (zf::has_groups(st, t967)) {
                if (m893 == zf::kUnset) m893 = mk894();
                const zf::Path p1013 = zf::Path::cat(p1011, hp1012);
                const zf::Path p1014 = zf::Path::cat(K5, p1013);
                s1009 = zf::mat(st, zf::uni(zf::base(m893), zf::single(st, p1014)));
              }
              const zf::S r969 = zf::mat(st, zf::union_of({s970, s971, s986, s1009}));
              acc968.add(r969);
            }
            s964 = acc968.done();
          }
          const zf::S r963 = s964;
          acc962.add(r963);
        }
        s958 = acc962.done();
      }
      const zf::S r957 = s958;
      acc956.add(r957);
    }
    s952 = acc956.done();
  }
  return zf::mat(st, zf::union_of({s847, s897, s952}));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m1061 = zf::kUnset;
  auto mk1062 = [&]() -> zf::S {
    const zf::Path p1063 = zf::Path::cat(K6, a0);
    const zf::S s1064 = zf::mat(st, zf::uni(zf::base(L13), zf::single(st, p1063)));
    return s1064;
  };
  zf::S s1015;
  {
    zf::Acc acc1019(st);
    for (zf::Arcs it1016(st, b0); it1016.next();) {
      if (!(it1016.label == 1)) continue;
      rt.tick();
      const zf::Label h1017 = it1016.label;
      const zf::S t1018 = it1016.target;
      const zf::S s1021 = zf::has_depth_in(st, t1018, 1, {1}, true) ? L10 : zf::kEmpty;
      zf::S s1022;
      {
        zf::Acc acc1026(st);
        for (zf::Arcs it1023(st, t1018); it1023.next();) {
          if (!(it1023.label == 2)) continue;
          rt.tick();
          const zf::Label h1024 = it1023.label;
          const zf::S t1025 = it1023.target;
          zf::S s1028;
          {
            zf::Acc acc1032(st);
            for (zf::Arcs it1029(st, t1025); it1029.next();) {
              rt.tick();
              const zf::Label h1030 = it1029.label;
              const zf::S t1031 = it1029.target;
              const zf::Path hp1034 = zf::Path::one(h1030);
              const zf::Path p1035 = zf::Path::cat(K2, hp1034);
              const zf::Path p1036 = zf::Path::cat(K3, p1035);
              const zf::S r1033 = zf::mat(st, zf::single(st, p1036));
              acc1032.add(r1033);
            }
            s1028 = acc1032.done();
          }
          const zf::S r1027 = s1028;
          acc1026.add(r1027);
        }
        s1022 = acc1026.done();
      }
      zf::S s1037;
      {
        zf::Acc acc1041(st);
        for (zf::Arcs it1038(st, t1018); it1038.next();) {
          if (!(it1038.label == 3)) continue;
          rt.tick();
          const zf::Label h1039 = it1038.label;
          const zf::S t1040 = it1038.target;
          zf::S s1043;
          {
            zf::Acc acc1047(st);
            for (zf::Arcs it1044(st, t1040); it1044.next();) {
              rt.tick();
              const zf::Label h1045 = it1044.label;
              const zf::S t1046 = it1044.target;
              const zf::Path hp1055 = zf::Path::one(h1045);
              const zf::Path p1056 = zf::Path::cat(K1, hp1055);
              zf::S s1049;
              {
                zf::Acc acc1053(st);
                for (zf::Arcs it1050(st, t1046); it1050.next();) {
                  rt.tick();
                  const zf::Label h1051 = it1050.label;
                  const zf::S t1052 = it1050.target;
                  const zf::Path hp1057 = zf::Path::one(h1051);
                  const zf::Path p1058 = zf::Path::cat(p1056, hp1057);
                  const zf::Path p1059 = zf::Path::cat(K3, p1058);
                  const zf::S r1054 = zf::mat(st, zf::single(st, p1059));
                  acc1053.add(r1054);
                }
                s1049 = acc1053.done();
              }
              const zf::S r1048 = s1049;
              acc1047.add(r1048);
            }
            s1043 = acc1047.done();
          }
          const zf::S r1042 = s1043;
          acc1041.add(r1042);
        }
        s1037 = acc1041.done();
      }
      zf::S s1060 = zf::kEmpty;
      if (zf::has_groups(st, t1018)) {
        if (m1061 == zf::kUnset) m1061 = mk1062();
        s1060 = zf::mat(st, zf::uni(zf::base(m1061), zf::base(L12)));
      }
      const zf::S r1020 = zf::mat(st, zf::union_of({s1021, s1022, s1037, s1060}));
      acc1019.add(r1020);
    }
    s1015 = acc1019.done();
  }
  zf::S s1065;
  {
    zf::Acc acc1069(st);
    for (zf::Arcs it1066(st, b0); it1066.next();) {
      if (!(it1066.label == 2)) continue;
      rt.tick();
      const zf::Label h1067 = it1066.label;
      const zf::S t1068 = it1066.target;
      zf::S s1071;
      {
        zf::Acc acc1075(st);
        for (zf::Arcs it1072(st, t1068); it1072.next();) {
          rt.tick();
          const zf::Label h1073 = it1072.label;
          const zf::S t1074 = it1072.target;
          const zf::S s1077 = zf::has_depth_in(st, t1074, 1, {1}, true) ? L10 : zf::kEmpty;
          zf::S s1078;
          {
            zf::Acc acc1082(st);
            for (zf::Arcs it1079(st, t1074); it1079.next();) {
              if (!(it1079.label == 2)) continue;
              rt.tick();
              const zf::Label h1080 = it1079.label;
              const zf::S t1081 = it1079.target;
              zf::S s1084;
              {
                zf::Acc acc1088(st);
                for (zf::Arcs it1085(st, t1081); it1085.next();) {
                  rt.tick();
                  const zf::Label h1086 = it1085.label;
                  const zf::S t1087 = it1085.target;
                  const zf::Path hp1090 = zf::Path::one(h1086);
                  const zf::Path p1091 = zf::Path::cat(K2, hp1090);
                  const zf::Path p1092 = zf::Path::cat(K3, p1091);
                  const zf::S r1089 = zf::mat(st, zf::single(st, p1092));
                  acc1088.add(r1089);
                }
                s1084 = acc1088.done();
              }
              const zf::S r1083 = s1084;
              acc1082.add(r1083);
            }
            s1078 = acc1082.done();
          }
          zf::S s1093;
          {
            zf::Acc acc1097(st);
            for (zf::Arcs it1094(st, t1074); it1094.next();) {
              if (!(it1094.label == 3)) continue;
              rt.tick();
              const zf::Label h1095 = it1094.label;
              const zf::S t1096 = it1094.target;
              zf::S s1099;
              {
                zf::Acc acc1103(st);
                for (zf::Arcs it1100(st, t1096); it1100.next();) {
                  rt.tick();
                  const zf::Label h1101 = it1100.label;
                  const zf::S t1102 = it1100.target;
                  const zf::Path hp1111 = zf::Path::one(h1101);
                  const zf::Path p1112 = zf::Path::cat(K1, hp1111);
                  zf::S s1105;
                  {
                    zf::Acc acc1109(st);
                    for (zf::Arcs it1106(st, t1102); it1106.next();) {
                      rt.tick();
                      const zf::Label h1107 = it1106.label;
                      const zf::S t1108 = it1106.target;
                      const zf::Path hp1113 = zf::Path::one(h1107);
                      const zf::Path p1114 = zf::Path::cat(p1112, hp1113);
                      const zf::Path p1115 = zf::Path::cat(K3, p1114);
                      const zf::S r1110 = zf::mat(st, zf::single(st, p1115));
                      acc1109.add(r1110);
                    }
                    s1105 = acc1109.done();
                  }
                  const zf::S r1104 = s1105;
                  acc1103.add(r1104);
                }
                s1099 = acc1103.done();
              }
              const zf::S r1098 = s1099;
              acc1097.add(r1098);
            }
            s1093 = acc1097.done();
          }
          const zf::Path hp1117 = zf::Path::one(h1073);
          zf::S s1116 = zf::kEmpty;
          if (zf::has_groups(st, t1074)) {
            if (m1061 == zf::kUnset) m1061 = mk1062();
            const zf::Path p1118 = zf::Path::cat(K2, hp1117);
            const zf::Path p1119 = zf::Path::cat(K5, p1118);
            s1116 = zf::mat(st, zf::uni(zf::base(m1061), zf::single(st, p1119)));
          }
          const zf::S r1076 = zf::mat(st, zf::union_of({s1077, s1078, s1093, s1116}));
          acc1075.add(r1076);
        }
        s1071 = acc1075.done();
      }
      const zf::S r1070 = s1071;
      acc1069.add(r1070);
    }
    s1065 = acc1069.done();
  }
  zf::S s1120;
  {
    zf::Acc acc1124(st);
    for (zf::Arcs it1121(st, b0); it1121.next();) {
      if (!(it1121.label == 3)) continue;
      rt.tick();
      const zf::Label h1122 = it1121.label;
      const zf::S t1123 = it1121.target;
      zf::S s1126;
      {
        zf::Acc acc1130(st);
        for (zf::Arcs it1127(st, t1123); it1127.next();) {
          rt.tick();
          const zf::Label h1128 = it1127.label;
          const zf::S t1129 = it1127.target;
          const zf::Path hp1178 = zf::Path::one(h1128);
          const zf::Path p1179 = zf::Path::cat(K1, hp1178);
          zf::S s1132;
          {
            zf::Acc acc1136(st);
            for (zf::Arcs it1133(st, t1129); it1133.next();) {
              rt.tick();
              const zf::Label h1134 = it1133.label;
              const zf::S t1135 = it1133.target;
              const zf::S s1138 = zf::has_depth_in(st, t1135, 1, {1}, true) ? L10 : zf::kEmpty;
              zf::S s1139;
              {
                zf::Acc acc1143(st);
                for (zf::Arcs it1140(st, t1135); it1140.next();) {
                  if (!(it1140.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1141 = it1140.label;
                  const zf::S t1142 = it1140.target;
                  zf::S s1145;
                  {
                    zf::Acc acc1149(st);
                    for (zf::Arcs it1146(st, t1142); it1146.next();) {
                      rt.tick();
                      const zf::Label h1147 = it1146.label;
                      const zf::S t1148 = it1146.target;
                      const zf::Path hp1151 = zf::Path::one(h1147);
                      const zf::Path p1152 = zf::Path::cat(K2, hp1151);
                      const zf::Path p1153 = zf::Path::cat(K3, p1152);
                      const zf::S r1150 = zf::mat(st, zf::single(st, p1153));
                      acc1149.add(r1150);
                    }
                    s1145 = acc1149.done();
                  }
                  const zf::S r1144 = s1145;
                  acc1143.add(r1144);
                }
                s1139 = acc1143.done();
              }
              zf::S s1154;
              {
                zf::Acc acc1158(st);
                for (zf::Arcs it1155(st, t1135); it1155.next();) {
                  if (!(it1155.label == 3)) continue;
                  rt.tick();
                  const zf::Label h1156 = it1155.label;
                  const zf::S t1157 = it1155.target;
                  zf::S s1160;
                  {
                    zf::Acc acc1164(st);
                    for (zf::Arcs it1161(st, t1157); it1161.next();) {
                      rt.tick();
                      const zf::Label h1162 = it1161.label;
                      const zf::S t1163 = it1161.target;
                      const zf::Path hp1172 = zf::Path::one(h1162);
                      const zf::Path p1173 = zf::Path::cat(K1, hp1172);
                      zf::S s1166;
                      {
                        zf::Acc acc1170(st);
                        for (zf::Arcs it1167(st, t1163); it1167.next();) {
                          rt.tick();
                          const zf::Label h1168 = it1167.label;
                          const zf::S t1169 = it1167.target;
                          const zf::Path hp1174 = zf::Path::one(h1168);
                          const zf::Path p1175 = zf::Path::cat(p1173, hp1174);
                          const zf::Path p1176 = zf::Path::cat(K3, p1175);
                          const zf::S r1171 = zf::mat(st, zf::single(st, p1176));
                          acc1170.add(r1171);
                        }
                        s1166 = acc1170.done();
                      }
                      const zf::S r1165 = s1166;
                      acc1164.add(r1165);
                    }
                    s1160 = acc1164.done();
                  }
                  const zf::S r1159 = s1160;
                  acc1158.add(r1159);
                }
                s1154 = acc1158.done();
              }
              const zf::Path hp1180 = zf::Path::one(h1134);
              zf::S s1177 = zf::kEmpty;
              if (zf::has_groups(st, t1135)) {
                if (m1061 == zf::kUnset) m1061 = mk1062();
                const zf::Path p1181 = zf::Path::cat(p1179, hp1180);
                const zf::Path p1182 = zf::Path::cat(K5, p1181);
                s1177 = zf::mat(st, zf::uni(zf::base(m1061), zf::single(st, p1182)));
              }
              const zf::S r1137 = zf::mat(st, zf::union_of({s1138, s1139, s1154, s1177}));
              acc1136.add(r1137);
            }
            s1132 = acc1136.done();
          }
          const zf::S r1131 = s1132;
          acc1130.add(r1131);
        }
        s1126 = acc1130.done();
      }
      const zf::S r1125 = s1126;
      acc1124.add(r1125);
    }
    s1120 = acc1124.done();
  }
  return zf::mat(st, zf::union_of({s1015, s1065, s1120}));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m1229 = zf::kUnset;
  auto mk1230 = [&]() -> zf::S {
    const zf::Path p1231 = zf::Path::cat(K6, a0);
    const zf::S s1232 = zf::mat(st, zf::uni(zf::base(L14), zf::single(st, p1231)));
    return s1232;
  };
  zf::S s1183;
  {
    zf::Acc acc1187(st);
    for (zf::Arcs it1184(st, b0); it1184.next();) {
      if (!(it1184.label == 1)) continue;
      rt.tick();
      const zf::Label h1185 = it1184.label;
      const zf::S t1186 = it1184.target;
      const zf::S s1189 = zf::has_depth_in(st, t1186, 1, {1}, true) ? L10 : zf::kEmpty;
      zf::S s1190;
      {
        zf::Acc acc1194(st);
        for (zf::Arcs it1191(st, t1186); it1191.next();) {
          if (!(it1191.label == 2)) continue;
          rt.tick();
          const zf::Label h1192 = it1191.label;
          const zf::S t1193 = it1191.target;
          zf::S s1196;
          {
            zf::Acc acc1200(st);
            for (zf::Arcs it1197(st, t1193); it1197.next();) {
              rt.tick();
              const zf::Label h1198 = it1197.label;
              const zf::S t1199 = it1197.target;
              const zf::Path hp1202 = zf::Path::one(h1198);
              const zf::Path p1203 = zf::Path::cat(K2, hp1202);
              const zf::Path p1204 = zf::Path::cat(K3, p1203);
              const zf::S r1201 = zf::mat(st, zf::single(st, p1204));
              acc1200.add(r1201);
            }
            s1196 = acc1200.done();
          }
          const zf::S r1195 = s1196;
          acc1194.add(r1195);
        }
        s1190 = acc1194.done();
      }
      zf::S s1205;
      {
        zf::Acc acc1209(st);
        for (zf::Arcs it1206(st, t1186); it1206.next();) {
          if (!(it1206.label == 3)) continue;
          rt.tick();
          const zf::Label h1207 = it1206.label;
          const zf::S t1208 = it1206.target;
          zf::S s1211;
          {
            zf::Acc acc1215(st);
            for (zf::Arcs it1212(st, t1208); it1212.next();) {
              rt.tick();
              const zf::Label h1213 = it1212.label;
              const zf::S t1214 = it1212.target;
              const zf::Path hp1223 = zf::Path::one(h1213);
              const zf::Path p1224 = zf::Path::cat(K1, hp1223);
              zf::S s1217;
              {
                zf::Acc acc1221(st);
                for (zf::Arcs it1218(st, t1214); it1218.next();) {
                  rt.tick();
                  const zf::Label h1219 = it1218.label;
                  const zf::S t1220 = it1218.target;
                  const zf::Path hp1225 = zf::Path::one(h1219);
                  const zf::Path p1226 = zf::Path::cat(p1224, hp1225);
                  const zf::Path p1227 = zf::Path::cat(K3, p1226);
                  const zf::S r1222 = zf::mat(st, zf::single(st, p1227));
                  acc1221.add(r1222);
                }
                s1217 = acc1221.done();
              }
              const zf::S r1216 = s1217;
              acc1215.add(r1216);
            }
            s1211 = acc1215.done();
          }
          const zf::S r1210 = s1211;
          acc1209.add(r1210);
        }
        s1205 = acc1209.done();
      }
      zf::S s1228 = zf::kEmpty;
      if (zf::has_groups(st, t1186)) {
        if (m1229 == zf::kUnset) m1229 = mk1230();
        s1228 = zf::mat(st, zf::uni(zf::base(m1229), zf::base(L15)));
      }
      const zf::S r1188 = zf::mat(st, zf::union_of({s1189, s1190, s1205, s1228}));
      acc1187.add(r1188);
    }
    s1183 = acc1187.done();
  }
  zf::S s1233;
  {
    zf::Acc acc1237(st);
    for (zf::Arcs it1234(st, b0); it1234.next();) {
      if (!(it1234.label == 2)) continue;
      rt.tick();
      const zf::Label h1235 = it1234.label;
      const zf::S t1236 = it1234.target;
      zf::S s1239;
      {
        zf::Acc acc1243(st);
        for (zf::Arcs it1240(st, t1236); it1240.next();) {
          rt.tick();
          const zf::Label h1241 = it1240.label;
          const zf::S t1242 = it1240.target;
          const zf::S s1245 = zf::has_depth_in(st, t1242, 1, {1}, true) ? L10 : zf::kEmpty;
          zf::S s1246;
          {
            zf::Acc acc1250(st);
            for (zf::Arcs it1247(st, t1242); it1247.next();) {
              if (!(it1247.label == 2)) continue;
              rt.tick();
              const zf::Label h1248 = it1247.label;
              const zf::S t1249 = it1247.target;
              zf::S s1252;
              {
                zf::Acc acc1256(st);
                for (zf::Arcs it1253(st, t1249); it1253.next();) {
                  rt.tick();
                  const zf::Label h1254 = it1253.label;
                  const zf::S t1255 = it1253.target;
                  const zf::Path hp1258 = zf::Path::one(h1254);
                  const zf::Path p1259 = zf::Path::cat(K2, hp1258);
                  const zf::Path p1260 = zf::Path::cat(K3, p1259);
                  const zf::S r1257 = zf::mat(st, zf::single(st, p1260));
                  acc1256.add(r1257);
                }
                s1252 = acc1256.done();
              }
              const zf::S r1251 = s1252;
              acc1250.add(r1251);
            }
            s1246 = acc1250.done();
          }
          zf::S s1261;
          {
            zf::Acc acc1265(st);
            for (zf::Arcs it1262(st, t1242); it1262.next();) {
              if (!(it1262.label == 3)) continue;
              rt.tick();
              const zf::Label h1263 = it1262.label;
              const zf::S t1264 = it1262.target;
              zf::S s1267;
              {
                zf::Acc acc1271(st);
                for (zf::Arcs it1268(st, t1264); it1268.next();) {
                  rt.tick();
                  const zf::Label h1269 = it1268.label;
                  const zf::S t1270 = it1268.target;
                  const zf::Path hp1279 = zf::Path::one(h1269);
                  const zf::Path p1280 = zf::Path::cat(K1, hp1279);
                  zf::S s1273;
                  {
                    zf::Acc acc1277(st);
                    for (zf::Arcs it1274(st, t1270); it1274.next();) {
                      rt.tick();
                      const zf::Label h1275 = it1274.label;
                      const zf::S t1276 = it1274.target;
                      const zf::Path hp1281 = zf::Path::one(h1275);
                      const zf::Path p1282 = zf::Path::cat(p1280, hp1281);
                      const zf::Path p1283 = zf::Path::cat(K3, p1282);
                      const zf::S r1278 = zf::mat(st, zf::single(st, p1283));
                      acc1277.add(r1278);
                    }
                    s1273 = acc1277.done();
                  }
                  const zf::S r1272 = s1273;
                  acc1271.add(r1272);
                }
                s1267 = acc1271.done();
              }
              const zf::S r1266 = s1267;
              acc1265.add(r1266);
            }
            s1261 = acc1265.done();
          }
          const zf::Path hp1285 = zf::Path::one(h1241);
          zf::S s1284 = zf::kEmpty;
          if (zf::has_groups(st, t1242)) {
            if (m1229 == zf::kUnset) m1229 = mk1230();
            const zf::Path p1286 = zf::Path::cat(K2, hp1285);
            const zf::Path p1287 = zf::Path::cat(K4, p1286);
            s1284 = zf::mat(st, zf::uni(zf::base(m1229), zf::single(st, p1287)));
          }
          const zf::S r1244 = zf::mat(st, zf::union_of({s1245, s1246, s1261, s1284}));
          acc1243.add(r1244);
        }
        s1239 = acc1243.done();
      }
      const zf::S r1238 = s1239;
      acc1237.add(r1238);
    }
    s1233 = acc1237.done();
  }
  zf::S s1288;
  {
    zf::Acc acc1292(st);
    for (zf::Arcs it1289(st, b0); it1289.next();) {
      if (!(it1289.label == 3)) continue;
      rt.tick();
      const zf::Label h1290 = it1289.label;
      const zf::S t1291 = it1289.target;
      zf::S s1294;
      {
        zf::Acc acc1298(st);
        for (zf::Arcs it1295(st, t1291); it1295.next();) {
          rt.tick();
          const zf::Label h1296 = it1295.label;
          const zf::S t1297 = it1295.target;
          const zf::Path hp1346 = zf::Path::one(h1296);
          const zf::Path p1347 = zf::Path::cat(K1, hp1346);
          zf::S s1300;
          {
            zf::Acc acc1304(st);
            for (zf::Arcs it1301(st, t1297); it1301.next();) {
              rt.tick();
              const zf::Label h1302 = it1301.label;
              const zf::S t1303 = it1301.target;
              const zf::S s1306 = zf::has_depth_in(st, t1303, 1, {1}, true) ? L10 : zf::kEmpty;
              zf::S s1307;
              {
                zf::Acc acc1311(st);
                for (zf::Arcs it1308(st, t1303); it1308.next();) {
                  if (!(it1308.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1309 = it1308.label;
                  const zf::S t1310 = it1308.target;
                  zf::S s1313;
                  {
                    zf::Acc acc1317(st);
                    for (zf::Arcs it1314(st, t1310); it1314.next();) {
                      rt.tick();
                      const zf::Label h1315 = it1314.label;
                      const zf::S t1316 = it1314.target;
                      const zf::Path hp1319 = zf::Path::one(h1315);
                      const zf::Path p1320 = zf::Path::cat(K2, hp1319);
                      const zf::Path p1321 = zf::Path::cat(K3, p1320);
                      const zf::S r1318 = zf::mat(st, zf::single(st, p1321));
                      acc1317.add(r1318);
                    }
                    s1313 = acc1317.done();
                  }
                  const zf::S r1312 = s1313;
                  acc1311.add(r1312);
                }
                s1307 = acc1311.done();
              }
              zf::S s1322;
              {
                zf::Acc acc1326(st);
                for (zf::Arcs it1323(st, t1303); it1323.next();) {
                  if (!(it1323.label == 3)) continue;
                  rt.tick();
                  const zf::Label h1324 = it1323.label;
                  const zf::S t1325 = it1323.target;
                  zf::S s1328;
                  {
                    zf::Acc acc1332(st);
                    for (zf::Arcs it1329(st, t1325); it1329.next();) {
                      rt.tick();
                      const zf::Label h1330 = it1329.label;
                      const zf::S t1331 = it1329.target;
                      const zf::Path hp1340 = zf::Path::one(h1330);
                      const zf::Path p1341 = zf::Path::cat(K1, hp1340);
                      zf::S s1334;
                      {
                        zf::Acc acc1338(st);
                        for (zf::Arcs it1335(st, t1331); it1335.next();) {
                          rt.tick();
                          const zf::Label h1336 = it1335.label;
                          const zf::S t1337 = it1335.target;
                          const zf::Path hp1342 = zf::Path::one(h1336);
                          const zf::Path p1343 = zf::Path::cat(p1341, hp1342);
                          const zf::Path p1344 = zf::Path::cat(K3, p1343);
                          const zf::S r1339 = zf::mat(st, zf::single(st, p1344));
                          acc1338.add(r1339);
                        }
                        s1334 = acc1338.done();
                      }
                      const zf::S r1333 = s1334;
                      acc1332.add(r1333);
                    }
                    s1328 = acc1332.done();
                  }
                  const zf::S r1327 = s1328;
                  acc1326.add(r1327);
                }
                s1322 = acc1326.done();
              }
              const zf::Path hp1348 = zf::Path::one(h1302);
              zf::S s1345 = zf::kEmpty;
              if (zf::has_groups(st, t1303)) {
                if (m1229 == zf::kUnset) m1229 = mk1230();
                const zf::Path p1349 = zf::Path::cat(p1347, hp1348);
                const zf::Path p1350 = zf::Path::cat(K4, p1349);
                s1345 = zf::mat(st, zf::uni(zf::base(m1229), zf::single(st, p1350)));
              }
              const zf::S r1305 = zf::mat(st, zf::union_of({s1306, s1307, s1322, s1345}));
              acc1304.add(r1305);
            }
            s1300 = acc1304.done();
          }
          const zf::S r1299 = s1300;
          acc1298.add(r1299);
        }
        s1294 = acc1298.done();
      }
      const zf::S r1293 = s1294;
      acc1292.add(r1293);
    }
    s1288 = acc1292.done();
  }
  return zf::mat(st, zf::union_of({s1183, s1233, s1288}));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m1397 = zf::kUnset;
  auto mk1398 = [&]() -> zf::S {
    const zf::Path p1399 = zf::Path::cat(K6, a0);
    const zf::S s1400 = zf::mat(st, zf::uni(zf::base(L16), zf::single(st, p1399)));
    return s1400;
  };
  zf::S s1351;
  {
    zf::Acc acc1355(st);
    for (zf::Arcs it1352(st, b0); it1352.next();) {
      if (!(it1352.label == 1)) continue;
      rt.tick();
      const zf::Label h1353 = it1352.label;
      const zf::S t1354 = it1352.target;
      const zf::S s1357 = zf::has_depth_in(st, t1354, 1, {1}, true) ? L12 : zf::kEmpty;
      zf::S s1358;
      {
        zf::Acc acc1362(st);
        for (zf::Arcs it1359(st, t1354); it1359.next();) {
          if (!(it1359.label == 2)) continue;
          rt.tick();
          const zf::Label h1360 = it1359.label;
          const zf::S t1361 = it1359.target;
          zf::S s1364;
          {
            zf::Acc acc1368(st);
            for (zf::Arcs it1365(st, t1361); it1365.next();) {
              rt.tick();
              const zf::Label h1366 = it1365.label;
              const zf::S t1367 = it1365.target;
              const zf::Path hp1370 = zf::Path::one(h1366);
              const zf::Path p1371 = zf::Path::cat(K2, hp1370);
              const zf::Path p1372 = zf::Path::cat(K5, p1371);
              const zf::S r1369 = zf::mat(st, zf::single(st, p1372));
              acc1368.add(r1369);
            }
            s1364 = acc1368.done();
          }
          const zf::S r1363 = s1364;
          acc1362.add(r1363);
        }
        s1358 = acc1362.done();
      }
      zf::S s1373;
      {
        zf::Acc acc1377(st);
        for (zf::Arcs it1374(st, t1354); it1374.next();) {
          if (!(it1374.label == 3)) continue;
          rt.tick();
          const zf::Label h1375 = it1374.label;
          const zf::S t1376 = it1374.target;
          zf::S s1379;
          {
            zf::Acc acc1383(st);
            for (zf::Arcs it1380(st, t1376); it1380.next();) {
              rt.tick();
              const zf::Label h1381 = it1380.label;
              const zf::S t1382 = it1380.target;
              const zf::Path hp1391 = zf::Path::one(h1381);
              const zf::Path p1392 = zf::Path::cat(K1, hp1391);
              zf::S s1385;
              {
                zf::Acc acc1389(st);
                for (zf::Arcs it1386(st, t1382); it1386.next();) {
                  rt.tick();
                  const zf::Label h1387 = it1386.label;
                  const zf::S t1388 = it1386.target;
                  const zf::Path hp1393 = zf::Path::one(h1387);
                  const zf::Path p1394 = zf::Path::cat(p1392, hp1393);
                  const zf::Path p1395 = zf::Path::cat(K5, p1394);
                  const zf::S r1390 = zf::mat(st, zf::single(st, p1395));
                  acc1389.add(r1390);
                }
                s1385 = acc1389.done();
              }
              const zf::S r1384 = s1385;
              acc1383.add(r1384);
            }
            s1379 = acc1383.done();
          }
          const zf::S r1378 = s1379;
          acc1377.add(r1378);
        }
        s1373 = acc1377.done();
      }
      zf::S s1396 = zf::kEmpty;
      if (zf::has_groups(st, t1354)) {
        if (m1397 == zf::kUnset) m1397 = mk1398();
        s1396 = zf::mat(st, zf::uni(zf::base(m1397), zf::base(L15)));
      }
      const zf::S r1356 = zf::mat(st, zf::union_of({s1357, s1358, s1373, s1396}));
      acc1355.add(r1356);
    }
    s1351 = acc1355.done();
  }
  zf::S s1401;
  {
    zf::Acc acc1405(st);
    for (zf::Arcs it1402(st, b0); it1402.next();) {
      if (!(it1402.label == 2)) continue;
      rt.tick();
      const zf::Label h1403 = it1402.label;
      const zf::S t1404 = it1402.target;
      zf::S s1407;
      {
        zf::Acc acc1411(st);
        for (zf::Arcs it1408(st, t1404); it1408.next();) {
          rt.tick();
          const zf::Label h1409 = it1408.label;
          const zf::S t1410 = it1408.target;
          const zf::S s1413 = zf::has_depth_in(st, t1410, 1, {1}, true) ? L12 : zf::kEmpty;
          zf::S s1414;
          {
            zf::Acc acc1418(st);
            for (zf::Arcs it1415(st, t1410); it1415.next();) {
              if (!(it1415.label == 2)) continue;
              rt.tick();
              const zf::Label h1416 = it1415.label;
              const zf::S t1417 = it1415.target;
              zf::S s1420;
              {
                zf::Acc acc1424(st);
                for (zf::Arcs it1421(st, t1417); it1421.next();) {
                  rt.tick();
                  const zf::Label h1422 = it1421.label;
                  const zf::S t1423 = it1421.target;
                  const zf::Path hp1426 = zf::Path::one(h1422);
                  const zf::Path p1427 = zf::Path::cat(K2, hp1426);
                  const zf::Path p1428 = zf::Path::cat(K5, p1427);
                  const zf::S r1425 = zf::mat(st, zf::single(st, p1428));
                  acc1424.add(r1425);
                }
                s1420 = acc1424.done();
              }
              const zf::S r1419 = s1420;
              acc1418.add(r1419);
            }
            s1414 = acc1418.done();
          }
          zf::S s1429;
          {
            zf::Acc acc1433(st);
            for (zf::Arcs it1430(st, t1410); it1430.next();) {
              if (!(it1430.label == 3)) continue;
              rt.tick();
              const zf::Label h1431 = it1430.label;
              const zf::S t1432 = it1430.target;
              zf::S s1435;
              {
                zf::Acc acc1439(st);
                for (zf::Arcs it1436(st, t1432); it1436.next();) {
                  rt.tick();
                  const zf::Label h1437 = it1436.label;
                  const zf::S t1438 = it1436.target;
                  const zf::Path hp1447 = zf::Path::one(h1437);
                  const zf::Path p1448 = zf::Path::cat(K1, hp1447);
                  zf::S s1441;
                  {
                    zf::Acc acc1445(st);
                    for (zf::Arcs it1442(st, t1438); it1442.next();) {
                      rt.tick();
                      const zf::Label h1443 = it1442.label;
                      const zf::S t1444 = it1442.target;
                      const zf::Path hp1449 = zf::Path::one(h1443);
                      const zf::Path p1450 = zf::Path::cat(p1448, hp1449);
                      const zf::Path p1451 = zf::Path::cat(K5, p1450);
                      const zf::S r1446 = zf::mat(st, zf::single(st, p1451));
                      acc1445.add(r1446);
                    }
                    s1441 = acc1445.done();
                  }
                  const zf::S r1440 = s1441;
                  acc1439.add(r1440);
                }
                s1435 = acc1439.done();
              }
              const zf::S r1434 = s1435;
              acc1433.add(r1434);
            }
            s1429 = acc1433.done();
          }
          const zf::Path hp1453 = zf::Path::one(h1409);
          zf::S s1452 = zf::kEmpty;
          if (zf::has_groups(st, t1410)) {
            if (m1397 == zf::kUnset) m1397 = mk1398();
            const zf::Path p1454 = zf::Path::cat(K2, hp1453);
            const zf::Path p1455 = zf::Path::cat(K4, p1454);
            s1452 = zf::mat(st, zf::uni(zf::base(m1397), zf::single(st, p1455)));
          }
          const zf::S r1412 = zf::mat(st, zf::union_of({s1413, s1414, s1429, s1452}));
          acc1411.add(r1412);
        }
        s1407 = acc1411.done();
      }
      const zf::S r1406 = s1407;
      acc1405.add(r1406);
    }
    s1401 = acc1405.done();
  }
  zf::S s1456;
  {
    zf::Acc acc1460(st);
    for (zf::Arcs it1457(st, b0); it1457.next();) {
      if (!(it1457.label == 3)) continue;
      rt.tick();
      const zf::Label h1458 = it1457.label;
      const zf::S t1459 = it1457.target;
      zf::S s1462;
      {
        zf::Acc acc1466(st);
        for (zf::Arcs it1463(st, t1459); it1463.next();) {
          rt.tick();
          const zf::Label h1464 = it1463.label;
          const zf::S t1465 = it1463.target;
          const zf::Path hp1514 = zf::Path::one(h1464);
          const zf::Path p1515 = zf::Path::cat(K1, hp1514);
          zf::S s1468;
          {
            zf::Acc acc1472(st);
            for (zf::Arcs it1469(st, t1465); it1469.next();) {
              rt.tick();
              const zf::Label h1470 = it1469.label;
              const zf::S t1471 = it1469.target;
              const zf::S s1474 = zf::has_depth_in(st, t1471, 1, {1}, true) ? L12 : zf::kEmpty;
              zf::S s1475;
              {
                zf::Acc acc1479(st);
                for (zf::Arcs it1476(st, t1471); it1476.next();) {
                  if (!(it1476.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1477 = it1476.label;
                  const zf::S t1478 = it1476.target;
                  zf::S s1481;
                  {
                    zf::Acc acc1485(st);
                    for (zf::Arcs it1482(st, t1478); it1482.next();) {
                      rt.tick();
                      const zf::Label h1483 = it1482.label;
                      const zf::S t1484 = it1482.target;
                      const zf::Path hp1487 = zf::Path::one(h1483);
                      const zf::Path p1488 = zf::Path::cat(K2, hp1487);
                      const zf::Path p1489 = zf::Path::cat(K5, p1488);
                      const zf::S r1486 = zf::mat(st, zf::single(st, p1489));
                      acc1485.add(r1486);
                    }
                    s1481 = acc1485.done();
                  }
                  const zf::S r1480 = s1481;
                  acc1479.add(r1480);
                }
                s1475 = acc1479.done();
              }
              zf::S s1490;
              {
                zf::Acc acc1494(st);
                for (zf::Arcs it1491(st, t1471); it1491.next();) {
                  if (!(it1491.label == 3)) continue;
                  rt.tick();
                  const zf::Label h1492 = it1491.label;
                  const zf::S t1493 = it1491.target;
                  zf::S s1496;
                  {
                    zf::Acc acc1500(st);
                    for (zf::Arcs it1497(st, t1493); it1497.next();) {
                      rt.tick();
                      const zf::Label h1498 = it1497.label;
                      const zf::S t1499 = it1497.target;
                      const zf::Path hp1508 = zf::Path::one(h1498);
                      const zf::Path p1509 = zf::Path::cat(K1, hp1508);
                      zf::S s1502;
                      {
                        zf::Acc acc1506(st);
                        for (zf::Arcs it1503(st, t1499); it1503.next();) {
                          rt.tick();
                          const zf::Label h1504 = it1503.label;
                          const zf::S t1505 = it1503.target;
                          const zf::Path hp1510 = zf::Path::one(h1504);
                          const zf::Path p1511 = zf::Path::cat(p1509, hp1510);
                          const zf::Path p1512 = zf::Path::cat(K5, p1511);
                          const zf::S r1507 = zf::mat(st, zf::single(st, p1512));
                          acc1506.add(r1507);
                        }
                        s1502 = acc1506.done();
                      }
                      const zf::S r1501 = s1502;
                      acc1500.add(r1501);
                    }
                    s1496 = acc1500.done();
                  }
                  const zf::S r1495 = s1496;
                  acc1494.add(r1495);
                }
                s1490 = acc1494.done();
              }
              const zf::Path hp1516 = zf::Path::one(h1470);
              zf::S s1513 = zf::kEmpty;
              if (zf::has_groups(st, t1471)) {
                if (m1397 == zf::kUnset) m1397 = mk1398();
                const zf::Path p1517 = zf::Path::cat(p1515, hp1516);
                const zf::Path p1518 = zf::Path::cat(K4, p1517);
                s1513 = zf::mat(st, zf::uni(zf::base(m1397), zf::single(st, p1518)));
              }
              const zf::S r1473 = zf::mat(st, zf::union_of({s1474, s1475, s1490, s1513}));
              acc1472.add(r1473);
            }
            s1468 = acc1472.done();
          }
          const zf::S r1467 = s1468;
          acc1466.add(r1467);
        }
        s1462 = acc1466.done();
      }
      const zf::S r1461 = s1462;
      acc1460.add(r1461);
    }
    s1456 = acc1460.done();
  }
  return zf::mat(st, zf::union_of({s1351, s1401, s1456}));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1519;
  {
    zf::Acc acc1523(st);
    for (zf::Arcs it1520(st, b1); it1520.next();) {
      rt.tick();
      const zf::Label h1521 = it1520.label;
      const zf::S t1522 = it1520.target;
      const zf::S s1525 = st.unwrap(t1522, a0);
      const zf::S r1524 = zf::mat(st, zf::wrap(zf::base(s1525), K0));
      acc1523.add(r1524);
    }
    s1519 = acc1523.done();
  }
  zf::S s1526;
  {
    zf::Acc acc1530(st);
    for (zf::Arcs it1527(st, b2); it1527.next();) {
      rt.tick();
      const zf::Label h1528 = it1527.label;
      const zf::S t1529 = it1527.target;
      zf::S s1532;
      {
        zf::Acc acc1536(st);
        for (zf::Arcs it1533(st, t1529); it1533.next();) {
          rt.tick();
          const zf::Label h1534 = it1533.label;
          const zf::S t1535 = it1533.target;
          const zf::S s1538 = st.unwrap(t1535, a0);
          const zf::Path hp1539 = zf::Path::one(h1534);
          const zf::Path p1540 = zf::Path::cat(K2, hp1539);
          const zf::S r1537 = zf::mat(st, zf::wrap(zf::base(s1538), p1540));
          acc1536.add(r1537);
        }
        s1532 = acc1536.done();
      }
      const zf::S r1531 = s1532;
      acc1530.add(r1531);
    }
    s1526 = acc1530.done();
  }
  zf::S s1541;
  {
    zf::Acc acc1545(st);
    for (zf::Arcs it1542(st, b3); it1542.next();) {
      rt.tick();
      const zf::Label h1543 = it1542.label;
      const zf::S t1544 = it1542.target;
      zf::S s1547;
      {
        zf::Acc acc1551(st);
        for (zf::Arcs it1548(st, t1544); it1548.next();) {
          rt.tick();
          const zf::Label h1549 = it1548.label;
          const zf::S t1550 = it1548.target;
          const zf::Path hp1560 = zf::Path::one(h1549);
          const zf::Path p1561 = zf::Path::cat(K1, hp1560);
          zf::S s1553;
          {
            zf::Acc acc1557(st);
            for (zf::Arcs it1554(st, t1550); it1554.next();) {
              rt.tick();
              const zf::Label h1555 = it1554.label;
              const zf::S t1556 = it1554.target;
              const zf::S s1559 = st.unwrap(t1556, a0);
              const zf::Path hp1562 = zf::Path::one(h1555);
              const zf::Path p1563 = zf::Path::cat(p1561, hp1562);
              const zf::S r1558 = zf::mat(st, zf::wrap(zf::base(s1559), p1563));
              acc1557.add(r1558);
            }
            s1553 = acc1557.done();
          }
          const zf::S r1552 = s1553;
          acc1551.add(r1552);
        }
        s1547 = acc1551.done();
      }
      const zf::S r1546 = s1547;
      acc1545.add(r1546);
    }
    s1541 = acc1545.done();
  }
  return zf::mat(st, zf::cat(zf::union_of({s1519, s1526, s1541}), b0));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p1565 = zf::Path::cat(a1, a0);
  const zf::Path p1566 = zf::Path::cat(p1565, a1);
  const zf::S s1567 = st.unwrap(b1, p1566);
  zf::S s1564;
  {
    zf::Acc acc1571(st);
    for (zf::Arcs it1568(st, s1567); it1568.next();) {
      if (!(it1568.label == 1)) continue;
      rt.tick();
      const zf::Label h1569 = it1568.label;
      const zf::S t1570 = it1568.target;
      const zf::S r1572 = zf::kEmpty;
      acc1571.add(r1572);
    }
    s1564 = acc1571.done();
  }
  zf::S m1588 = zf::kUnset;
  auto mk1589 = [&]() -> zf::S {
    const zf::S s1590 = st.unwrap(b0, K4);
    const zf::S s1591 = st.unwrap(b0, K5);
    const zf::S s1592 = st.unwrap(b0, K3);
    const zf::S s1593 = zf::mat(st, zf::cat(zf::cat(zf::base(s1590), s1591), s1592));
    return s1593;
  };
  zf::S m1594 = zf::kUnset;
  auto mk1595 = [&]() -> zf::S {
    const zf::S s1596 = st.unwrap(b0, K6);
    const zf::S s1597 = st.unwrap(b0, K5);
    const zf::S s1598 = st.unwrap(b0, K3);
    const zf::S s1599 = zf::mat(st, zf::cat(zf::cat(zf::base(s1596), s1597), s1598));
    return s1599;
  };
  zf::S m1600 = zf::kUnset;
  auto mk1601 = [&]() -> zf::S {
    const zf::S s1602 = st.unwrap(b0, K6);
    const zf::S s1603 = st.unwrap(b0, K4);
    const zf::S s1604 = zf::mat(st, zf::cat(zf::base(s1602), s1603));
    const zf::S s1605 = st.unwrap(b0, K3);
    const zf::S s1606 = zf::mat(st, zf::cat(zf::base(s1604), s1605));
    return s1606;
  };
  zf::S m1607 = zf::kUnset;
  auto mk1608 = [&]() -> zf::S {
    const zf::S s1609 = st.unwrap(b0, K6);
    const zf::S s1610 = st.unwrap(b0, K4);
    const zf::S s1611 = zf::mat(st, zf::cat(zf::base(s1609), s1610));
    const zf::S s1612 = st.unwrap(b0, K5);
    const zf::S s1613 = zf::mat(st, zf::cat(zf::base(s1611), s1612));
    return s1613;
  };
  zf::S s1573;
  {
    zf::Acc acc1577(st);
    for (zf::Arcs it1574(st, s1567); it1574.next();) {
      if (!(it1574.label == 2)) continue;
      rt.tick();
      const zf::Label h1575 = it1574.label;
      const zf::S t1576 = it1574.target;
      zf::S s1579;
      {
        zf::Acc acc1583(st);
        for (zf::Arcs it1580(st, t1576); it1580.next();) {
          rt.tick();
          const zf::Label h1581 = it1580.label;
          const zf::S t1582 = it1580.target;
          const zf::Path hp1585 = zf::Path::one(h1581);
          const zf::Path p1586 = zf::Path::cat(K2, hp1585);
          const zf::S s1587 = zf::mat(st, zf::single(st, p1586));
          if (m1588 == zf::kUnset) m1588 = mk1589();
          if (m1594 == zf::kUnset) m1594 = mk1595();
          if (m1600 == zf::kUnset) m1600 = mk1601();
          if (m1607 == zf::kUnset) m1607 = mk1608();
          const zf::S r1584 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s1587), zf::base(L6)), m1588)), zf::mat(st, zf::cat(zf::inter(zf::base(s1587), zf::base(L7)), m1594)), zf::mat(st, zf::cat(zf::inter(zf::base(s1587), zf::base(L8)), m1600)), zf::mat(st, zf::cat(zf::inter(zf::base(s1587), zf::base(L9)), m1607))}));
          acc1583.add(r1584);
        }
        s1579 = acc1583.done();
      }
      const zf::S r1578 = s1579;
      acc1577.add(r1578);
    }
    s1573 = acc1577.done();
  }
  zf::S s1614;
  {
    zf::Acc acc1618(st);
    for (zf::Arcs it1615(st, s1567); it1615.next();) {
      if (!(it1615.label == 3)) continue;
      rt.tick();
      const zf::Label h1616 = it1615.label;
      const zf::S t1617 = it1615.target;
      zf::S s1620;
      {
        zf::Acc acc1624(st);
        for (zf::Arcs it1621(st, t1617); it1621.next();) {
          rt.tick();
          const zf::Label h1622 = it1621.label;
          const zf::S t1623 = it1621.target;
          const zf::Path hp1632 = zf::Path::one(h1622);
          const zf::Path p1633 = zf::Path::cat(K1, hp1632);
          zf::S s1626;
          {
            zf::Acc acc1630(st);
            for (zf::Arcs it1627(st, t1623); it1627.next();) {
              rt.tick();
              const zf::Label h1628 = it1627.label;
              const zf::S t1629 = it1627.target;
              const zf::Path hp1634 = zf::Path::one(h1628);
              const zf::Path p1635 = zf::Path::cat(p1633, hp1634);
              const zf::S s1636 = zf::mat(st, zf::single(st, p1635));
              if (m1588 == zf::kUnset) m1588 = mk1589();
              if (m1594 == zf::kUnset) m1594 = mk1595();
              if (m1600 == zf::kUnset) m1600 = mk1601();
              if (m1607 == zf::kUnset) m1607 = mk1608();
              const zf::S r1631 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s1636), zf::base(L6)), m1588)), zf::mat(st, zf::cat(zf::inter(zf::base(s1636), zf::base(L7)), m1594)), zf::mat(st, zf::cat(zf::inter(zf::base(s1636), zf::base(L8)), m1600)), zf::mat(st, zf::cat(zf::inter(zf::base(s1636), zf::base(L9)), m1607))}));
              acc1630.add(r1631);
            }
            s1626 = acc1630.done();
          }
          const zf::S r1625 = s1626;
          acc1624.add(r1625);
        }
        s1620 = acc1624.done();
      }
      const zf::S r1619 = s1620;
      acc1618.add(r1619);
    }
    s1614 = acc1618.done();
  }
  return zf::mat(st, zf::union_of({s1564, s1573, s1614}));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 16);
  L2 = rt.st.lit(L2d, L2e, 4);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 1);
  L5 = rt.st.lit(L5d, L5e, 1);
  L6 = rt.st.lit(L6d, L6e, 1);
  L7 = rt.st.lit(L7d, L7e, 1);
  L8 = rt.st.lit(L8d, L8e, 1);
  L9 = rt.st.lit(L9d, L9e, 1);
  L10 = rt.st.lit(L10d, L10e, 1);
  L11 = rt.st.lit(L11d, L11e, 1);
  L12 = rt.st.lit(L12d, L12e, 1);
  L13 = rt.st.lit(L13d, L13e, 1);
  L14 = rt.st.lit(L14d, L14e, 1);
  L15 = rt.st.lit(L15d, L15e, 1);
  L16 = rt.st.lit(L16d, L16e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S m17 = zf::kUnset;
  auto mk18 = [&]() -> zf::S {
    zf::S s19;
    {
      zf::Acc acc23(st);
      for (zf::Arcs it20(st, L1); it20.next();) {
        rt.tick();
        const zf::Label h21 = it20.label;
        const zf::S t22 = it20.target;
        zf::S s25;
        {
          zf::Acc acc29(st);
          for (zf::Arcs it26(st, t22); it26.next();) {
            rt.tick();
            const zf::Label h27 = it26.label;
            const zf::S t28 = it26.target;
            const zf::Path hp37 = zf::Path::one(h27);
            const zf::Path p38 = zf::Path::cat(K1, hp37);
            zf::S s31;
            {
              zf::Acc acc35(st);
              for (zf::Arcs it32(st, t28); it32.next();) {
                rt.tick();
                const zf::Label h33 = it32.label;
                const zf::S t34 = it32.target;
                const zf::Path hp39 = zf::Path::one(h33);
                const zf::Path p40 = zf::Path::cat(p38, hp39);
                const zf::S s41 = r0(rt, p40, t34);
                const zf::S r36 = s41;
                acc35.add(r36);
              }
              s31 = acc35.done();
            }
            const zf::S r30 = s31;
            acc29.add(r30);
          }
          s25 = acc29.done();
        }
        const zf::S r24 = s25;
        acc23.add(r24);
      }
      s19 = acc23.done();
    }
    return s19;
  };
  zf::S s1;
  {
    zf::S cur2 = L0;
    zf::S delta3 = L0;
    for (;;) {
      rt.tick();
      zf::S s5;
      {
        zf::Acc acc9(st);
        for (zf::Arcs it6(st, delta3); it6.next();) {
          if (!(it6.label == 1)) continue;
          rt.tick();
          const zf::Label h7 = it6.label;
          const zf::S t8 = it6.target;
          zf::S s11;
          {
            zf::Acc acc15(st);
            for (zf::Arcs it12(st, t8); it12.next();) {
              if (!(it12.label == 1)) continue;
              rt.tick();
              const zf::Label h13 = it12.label;
              const zf::S t14 = it12.target;
              if (m17 == zf::kUnset) m17 = mk18();
              const zf::S s42 = r1(rt, K0, K0, t14, m17);
              const zf::S r16 = s42;
              acc15.add(r16);
            }
            s11 = acc15.done();
          }
          zf::S s43;
          {
            zf::Acc acc47(st);
            for (zf::Arcs it44(st, t8); it44.next();) {
              if (!(it44.label == 2)) continue;
              rt.tick();
              const zf::Label h45 = it44.label;
              const zf::S t46 = it44.target;
              zf::S s49;
              {
                zf::Acc acc53(st);
                for (zf::Arcs it50(st, t46); it50.next();) {
                  rt.tick();
                  const zf::Label h51 = it50.label;
                  const zf::S t52 = it50.target;
                  const zf::Path hp55 = zf::Path::one(h51);
                  const zf::Path p56 = zf::Path::cat(K2, hp55);
                  if (m17 == zf::kUnset) m17 = mk18();
                  const zf::S s57 = r1(rt, p56, K0, t52, m17);
                  const zf::S r54 = s57;
                  acc53.add(r54);
                }
                s49 = acc53.done();
              }
              const zf::S r48 = s49;
              acc47.add(r48);
            }
            s43 = acc47.done();
          }
          zf::S s58;
          {
            zf::Acc acc62(st);
            for (zf::Arcs it59(st, t8); it59.next();) {
              if (!(it59.label == 3)) continue;
              rt.tick();
              const zf::Label h60 = it59.label;
              const zf::S t61 = it59.target;
              zf::S s64;
              {
                zf::Acc acc68(st);
                for (zf::Arcs it65(st, t61); it65.next();) {
                  rt.tick();
                  const zf::Label h66 = it65.label;
                  const zf::S t67 = it65.target;
                  const zf::Path hp76 = zf::Path::one(h66);
                  const zf::Path p77 = zf::Path::cat(K1, hp76);
                  zf::S s70;
                  {
                    zf::Acc acc74(st);
                    for (zf::Arcs it71(st, t67); it71.next();) {
                      rt.tick();
                      const zf::Label h72 = it71.label;
                      const zf::S t73 = it71.target;
                      const zf::Path hp78 = zf::Path::one(h72);
                      const zf::Path p79 = zf::Path::cat(p77, hp78);
                      if (m17 == zf::kUnset) m17 = mk18();
                      const zf::S s80 = r1(rt, p79, K0, t73, m17);
                      const zf::S r75 = s80;
                      acc74.add(r75);
                    }
                    s70 = acc74.done();
                  }
                  const zf::S r69 = s70;
                  acc68.add(r69);
                }
                s64 = acc68.done();
              }
              const zf::S r63 = s64;
              acc62.add(r63);
            }
            s58 = acc62.done();
          }
          const zf::S r10 = zf::mat(st, zf::union_of({s11, s43, s58}));
          acc9.add(r10);
        }
        s5 = acc9.done();
      }
      zf::S s81;
      {
        zf::Acc acc85(st);
        for (zf::Arcs it82(st, delta3); it82.next();) {
          if (!(it82.label == 2)) continue;
          rt.tick();
          const zf::Label h83 = it82.label;
          const zf::S t84 = it82.target;
          zf::S s87;
          {
            zf::Acc acc91(st);
            for (zf::Arcs it88(st, t84); it88.next();) {
              rt.tick();
              const zf::Label h89 = it88.label;
              const zf::S t90 = it88.target;
              const zf::Path hp99 = zf::Path::one(h89);
              const zf::Path p100 = zf::Path::cat(K2, hp99);
              zf::S s93;
              {
                zf::Acc acc97(st);
                for (zf::Arcs it94(st, t90); it94.next();) {
                  if (!(it94.label == 1)) continue;
                  rt.tick();
                  const zf::Label h95 = it94.label;
                  const zf::S t96 = it94.target;
                  if (m17 == zf::kUnset) m17 = mk18();
                  const zf::S s101 = r1(rt, K0, p100, t96, m17);
                  const zf::S r98 = s101;
                  acc97.add(r98);
                }
                s93 = acc97.done();
              }
              zf::S s102;
              {
                zf::Acc acc106(st);
                for (zf::Arcs it103(st, t90); it103.next();) {
                  if (!(it103.label == 2)) continue;
                  rt.tick();
                  const zf::Label h104 = it103.label;
                  const zf::S t105 = it103.target;
                  zf::S s108;
                  {
                    zf::Acc acc112(st);
                    for (zf::Arcs it109(st, t105); it109.next();) {
                      rt.tick();
                      const zf::Label h110 = it109.label;
                      const zf::S t111 = it109.target;
                      const zf::Path hp114 = zf::Path::one(h110);
                      const zf::Path p115 = zf::Path::cat(K2, hp114);
                      if (m17 == zf::kUnset) m17 = mk18();
                      const zf::S s116 = r1(rt, p115, p100, t111, m17);
                      const zf::S r113 = s116;
                      acc112.add(r113);
                    }
                    s108 = acc112.done();
                  }
                  const zf::S r107 = s108;
                  acc106.add(r107);
                }
                s102 = acc106.done();
              }
              zf::S s117;
              {
                zf::Acc acc121(st);
                for (zf::Arcs it118(st, t90); it118.next();) {
                  if (!(it118.label == 3)) continue;
                  rt.tick();
                  const zf::Label h119 = it118.label;
                  const zf::S t120 = it118.target;
                  zf::S s123;
                  {
                    zf::Acc acc127(st);
                    for (zf::Arcs it124(st, t120); it124.next();) {
                      rt.tick();
                      const zf::Label h125 = it124.label;
                      const zf::S t126 = it124.target;
                      const zf::Path hp135 = zf::Path::one(h125);
                      const zf::Path p136 = zf::Path::cat(K1, hp135);
                      zf::S s129;
                      {
                        zf::Acc acc133(st);
                        for (zf::Arcs it130(st, t126); it130.next();) {
                          rt.tick();
                          const zf::Label h131 = it130.label;
                          const zf::S t132 = it130.target;
                          const zf::Path hp137 = zf::Path::one(h131);
                          const zf::Path p138 = zf::Path::cat(p136, hp137);
                          if (m17 == zf::kUnset) m17 = mk18();
                          const zf::S s139 = r1(rt, p138, p100, t132, m17);
                          const zf::S r134 = s139;
                          acc133.add(r134);
                        }
                        s129 = acc133.done();
                      }
                      const zf::S r128 = s129;
                      acc127.add(r128);
                    }
                    s123 = acc127.done();
                  }
                  const zf::S r122 = s123;
                  acc121.add(r122);
                }
                s117 = acc121.done();
              }
              const zf::S r92 = zf::mat(st, zf::union_of({s93, s102, s117}));
              acc91.add(r92);
            }
            s87 = acc91.done();
          }
          const zf::S r86 = s87;
          acc85.add(r86);
        }
        s81 = acc85.done();
      }
      zf::S s140;
      {
        zf::Acc acc144(st);
        for (zf::Arcs it141(st, delta3); it141.next();) {
          if (!(it141.label == 3)) continue;
          rt.tick();
          const zf::Label h142 = it141.label;
          const zf::S t143 = it141.target;
          zf::S s146;
          {
            zf::Acc acc150(st);
            for (zf::Arcs it147(st, t143); it147.next();) {
              rt.tick();
              const zf::Label h148 = it147.label;
              const zf::S t149 = it147.target;
              const zf::Path hp164 = zf::Path::one(h148);
              const zf::Path p165 = zf::Path::cat(K1, hp164);
              zf::S s152;
              {
                zf::Acc acc156(st);
                for (zf::Arcs it153(st, t149); it153.next();) {
                  rt.tick();
                  const zf::Label h154 = it153.label;
                  const zf::S t155 = it153.target;
                  const zf::Path hp166 = zf::Path::one(h154);
                  const zf::Path p167 = zf::Path::cat(p165, hp166);
                  zf::S s158;
                  {
                    zf::Acc acc162(st);
                    for (zf::Arcs it159(st, t155); it159.next();) {
                      if (!(it159.label == 1)) continue;
                      rt.tick();
                      const zf::Label h160 = it159.label;
                      const zf::S t161 = it159.target;
                      if (m17 == zf::kUnset) m17 = mk18();
                      const zf::S s168 = r1(rt, K0, p167, t161, m17);
                      const zf::S r163 = s168;
                      acc162.add(r163);
                    }
                    s158 = acc162.done();
                  }
                  zf::S s169;
                  {
                    zf::Acc acc173(st);
                    for (zf::Arcs it170(st, t155); it170.next();) {
                      if (!(it170.label == 2)) continue;
                      rt.tick();
                      const zf::Label h171 = it170.label;
                      const zf::S t172 = it170.target;
                      zf::S s175;
                      {
                        zf::Acc acc179(st);
                        for (zf::Arcs it176(st, t172); it176.next();) {
                          rt.tick();
                          const zf::Label h177 = it176.label;
                          const zf::S t178 = it176.target;
                          const zf::Path hp181 = zf::Path::one(h177);
                          const zf::Path p182 = zf::Path::cat(K2, hp181);
                          if (m17 == zf::kUnset) m17 = mk18();
                          const zf::S s183 = r1(rt, p182, p167, t178, m17);
                          const zf::S r180 = s183;
                          acc179.add(r180);
                        }
                        s175 = acc179.done();
                      }
                      const zf::S r174 = s175;
                      acc173.add(r174);
                    }
                    s169 = acc173.done();
                  }
                  zf::S s184;
                  {
                    zf::Acc acc188(st);
                    for (zf::Arcs it185(st, t155); it185.next();) {
                      if (!(it185.label == 3)) continue;
                      rt.tick();
                      const zf::Label h186 = it185.label;
                      const zf::S t187 = it185.target;
                      zf::S s190;
                      {
                        zf::Acc acc194(st);
                        for (zf::Arcs it191(st, t187); it191.next();) {
                          rt.tick();
                          const zf::Label h192 = it191.label;
                          const zf::S t193 = it191.target;
                          const zf::Path hp202 = zf::Path::one(h192);
                          const zf::Path p203 = zf::Path::cat(K1, hp202);
                          zf::S s196;
                          {
                            zf::Acc acc200(st);
                            for (zf::Arcs it197(st, t193); it197.next();) {
                              rt.tick();
                              const zf::Label h198 = it197.label;
                              const zf::S t199 = it197.target;
                              const zf::Path hp204 = zf::Path::one(h198);
                              const zf::Path p205 = zf::Path::cat(p203, hp204);
                              if (m17 == zf::kUnset) m17 = mk18();
                              const zf::S s206 = r1(rt, p205, p167, t199, m17);
                              const zf::S r201 = s206;
                              acc200.add(r201);
                            }
                            s196 = acc200.done();
                          }
                          const zf::S r195 = s196;
                          acc194.add(r195);
                        }
                        s190 = acc194.done();
                      }
                      const zf::S r189 = s190;
                      acc188.add(r189);
                    }
                    s184 = acc188.done();
                  }
                  const zf::S r157 = zf::mat(st, zf::union_of({s158, s169, s184}));
                  acc156.add(r157);
                }
                s152 = acc156.done();
              }
              const zf::S r151 = s152;
              acc150.add(r151);
            }
            s146 = acc150.done();
          }
          const zf::S r145 = s146;
          acc144.add(r145);
        }
        s140 = acc144.done();
      }
      const zf::S step4 = zf::mat(st, zf::union_of({delta3, s5, s81, s140}));
      delta3 = st.sub(step4, cur2);
      if (delta3 == zf::kEmpty) break;
      cur2 = st.uni(cur2, delta3);
    }
    s1 = cur2;
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"7e154d817e649acb48a9", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
