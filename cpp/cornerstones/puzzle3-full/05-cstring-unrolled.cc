// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key d48a47d49344123ec820
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1};
static const zf::Path K1{100, 52, 1};
static const zf::Path K2{100, 50, 1};
static const zf::Path K3{100, 51, 1};
static const zf::Path K4{100, 49, 1};
static const zf::Label L0d[] = {100, 49, 1, 50, 1, 51, 1, 52, 1};
static const uint32_t L0e[] = {9};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {100, 49, 1, 100, 50, 1, 100, 49, 1, 100, 50, 1, 100, 49, 1, 100, 50, 1, 100, 50, 1, 100, 49, 1, 100, 49, 1, 100, 51, 1, 100, 49, 1, 100, 51, 1, 100, 49, 1, 100, 51, 1, 100, 51, 1, 100, 49, 1, 100, 50, 1, 100, 49, 1, 100, 49, 1, 100, 50, 1, 100, 50, 1, 100, 49, 1, 100, 50, 1, 100, 49, 1, 100, 50, 1, 100, 52, 1, 100, 50, 1, 100, 52, 1, 100, 50, 1, 100, 52, 1, 100, 52, 1, 100, 50, 1, 100, 51, 1, 100, 49, 1, 100, 49, 1, 100, 51, 1, 100, 51, 1, 100, 49, 1, 100, 51, 1, 100, 49, 1, 100, 51, 1, 100, 52, 1, 100, 51, 1, 100, 52, 1, 100, 51, 1, 100, 52, 1, 100, 52, 1, 100, 51, 1, 100, 52, 1, 100, 50, 1, 100, 50, 1, 100, 52, 1, 100, 52, 1, 100, 50, 1, 100, 52, 1, 100, 50, 1, 100, 52, 1, 100, 51, 1, 100, 51, 1, 100, 52, 1, 100, 52, 1, 100, 51, 1, 100, 52, 1, 100, 51, 1};
static const uint32_t L1e[] = {12, 24, 36, 48, 60, 72, 84, 96, 108, 120, 132, 144, 156, 168, 180, 192};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {100, 49, 1, 100, 49, 1, 100, 50, 1, 100, 50, 1, 100, 51, 1, 100, 51, 1, 100, 52, 1, 100, 52, 1};
static const uint32_t L2e[] = {6, 12, 18, 24};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1};
static const uint32_t L3e[] = {1};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {100, 49, 1};
static const uint32_t L4e[] = {3};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {100, 50, 1};
static const uint32_t L5e[] = {3};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {100, 51, 1};
static const uint32_t L6e[] = {3};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {100, 52, 1};
static const uint32_t L7e[] = {3};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {100, 52, 1, 1};
static const uint32_t L8e[] = {4};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {100, 49, 1, 96, 1};
static const uint32_t L9e[] = {5};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {100, 51, 1, 1};
static const uint32_t L10e[] = {4};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {100, 50, 1, 96, 1};
static const uint32_t L11e[] = {5};
static zf::S L11 = zf::kEmpty;
static const zf::Label L12d[] = {100, 51, 1, 96, 1};
static const uint32_t L12e[] = {5};
static zf::S L12 = zf::kEmpty;
static const zf::Label L13d[] = {100, 50, 1, 1};
static const uint32_t L13e[] = {4};
static zf::S L13 = zf::kEmpty;
static const zf::Label L14d[] = {100, 52, 1, 96, 1};
static const uint32_t L14e[] = {5};
static zf::S L14 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s187;
  {
    zf::Acc acc191(st);
    for (zf::Arcs it188(st, b0); it188.next();) {
      if (!(it188.label == 1)) continue;
      rt.tick();
      const zf::Label h189 = it188.label;
      const zf::S t190 = it188.target;
      const zf::S s193 = zf::has_depth_in(st, t190, 1, {1}, true) ? L3 : zf::kEmpty;
      zf::S s194;
      {
        zf::Acc acc198(st);
        for (zf::Arcs it195(st, t190); it195.next();) {
          if (it195.label == 1) continue;
          rt.tick();
          const zf::Label h196 = it195.label;
          const zf::S t197 = it195.target;
          const zf::Path hp201 = zf::Path::one(h196);
          zf::S s200 = zf::kEmpty;
          if (zf::has_depth_in(st, t197, 1, {1}, true)) {
            const zf::Path p202 = zf::Path::cat(hp201, K0);
            s200 = zf::mat(st, zf::single(st, p202));
          }
          zf::S s203;
          {
            zf::Acc acc207(st);
            for (zf::Arcs it204(st, t197); it204.next();) {
              if (it204.label == 1) continue;
              rt.tick();
              const zf::Label h205 = it204.label;
              const zf::S t206 = it204.target;
              const zf::Path hp210 = zf::Path::one(h205);
              zf::S s209 = zf::kEmpty;
              if (zf::has_depth_in(st, t206, 1, {1}, true)) {
                const zf::Path p211 = zf::Path::cat(hp201, hp210);
                const zf::Path p212 = zf::Path::cat(p211, K0);
                s209 = zf::mat(st, zf::single(st, p212));
              }
              const zf::S r208 = s209;
              acc207.add(r208);
            }
            s203 = acc207.done();
          }
          const zf::S r199 = zf::mat(st, zf::uni(zf::base(s200), zf::base(s203)));
          acc198.add(r199);
        }
        s194 = acc198.done();
      }
      const zf::S s213 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L2), zf::uni(zf::base(s193), zf::base(s194))), zf::base(t190)));
      const zf::Path p214 = zf::Path::cat(a0, K0);
      const zf::S r192 = zf::mat(st, zf::wrap(zf::base(s213), p214));
      acc191.add(r192);
    }
    s187 = acc191.done();
  }
  zf::S s215;
  {
    zf::Acc acc219(st);
    for (zf::Arcs it216(st, b0); it216.next();) {
      if (it216.label == 1) continue;
      rt.tick();
      const zf::Label h217 = it216.label;
      const zf::S t218 = it216.target;
      const zf::Path hp248 = zf::Path::one(h217);
      zf::S s221;
      {
        zf::Acc acc225(st);
        for (zf::Arcs it222(st, t218); it222.next();) {
          if (!(it222.label == 1)) continue;
          rt.tick();
          const zf::Label h223 = it222.label;
          const zf::S t224 = it222.target;
          const zf::S s227 = zf::has_depth_in(st, t224, 1, {1}, true) ? L3 : zf::kEmpty;
          zf::S s228;
          {
            zf::Acc acc232(st);
            for (zf::Arcs it229(st, t224); it229.next();) {
              if (it229.label == 1) continue;
              rt.tick();
              const zf::Label h230 = it229.label;
              const zf::S t231 = it229.target;
              const zf::Path hp235 = zf::Path::one(h230);
              zf::S s234 = zf::kEmpty;
              if (zf::has_depth_in(st, t231, 1, {1}, true)) {
                const zf::Path p236 = zf::Path::cat(hp235, K0);
                s234 = zf::mat(st, zf::single(st, p236));
              }
              zf::S s237;
              {
                zf::Acc acc241(st);
                for (zf::Arcs it238(st, t231); it238.next();) {
                  if (it238.label == 1) continue;
                  rt.tick();
                  const zf::Label h239 = it238.label;
                  const zf::S t240 = it238.target;
                  const zf::Path hp244 = zf::Path::one(h239);
                  zf::S s243 = zf::kEmpty;
                  if (zf::has_depth_in(st, t240, 1, {1}, true)) {
                    const zf::Path p245 = zf::Path::cat(hp235, hp244);
                    const zf::Path p246 = zf::Path::cat(p245, K0);
                    s243 = zf::mat(st, zf::single(st, p246));
                  }
                  const zf::S r242 = s243;
                  acc241.add(r242);
                }
                s237 = acc241.done();
              }
              const zf::S r233 = zf::mat(st, zf::uni(zf::base(s234), zf::base(s237)));
              acc232.add(r233);
            }
            s228 = acc232.done();
          }
          const zf::S s247 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L2), zf::uni(zf::base(s227), zf::base(s228))), zf::base(t224)));
          const zf::Path p249 = zf::Path::cat(hp248, K0);
          const zf::Path p250 = zf::Path::cat(a0, p249);
          const zf::S r226 = zf::mat(st, zf::wrap(zf::base(s247), p250));
          acc225.add(r226);
        }
        s221 = acc225.done();
      }
      zf::S s251;
      {
        zf::Acc acc255(st);
        for (zf::Arcs it252(st, t218); it252.next();) {
          if (it252.label == 1) continue;
          rt.tick();
          const zf::Label h253 = it252.label;
          const zf::S t254 = it252.target;
          const zf::Path hp284 = zf::Path::one(h253);
          zf::S s257;
          {
            zf::Acc acc261(st);
            for (zf::Arcs it258(st, t254); it258.next();) {
              if (!(it258.label == 1)) continue;
              rt.tick();
              const zf::Label h259 = it258.label;
              const zf::S t260 = it258.target;
              const zf::S s263 = zf::has_depth_in(st, t260, 1, {1}, true) ? L3 : zf::kEmpty;
              zf::S s264;
              {
                zf::Acc acc268(st);
                for (zf::Arcs it265(st, t260); it265.next();) {
                  if (it265.label == 1) continue;
                  rt.tick();
                  const zf::Label h266 = it265.label;
                  const zf::S t267 = it265.target;
                  const zf::Path hp271 = zf::Path::one(h266);
                  zf::S s270 = zf::kEmpty;
                  if (zf::has_depth_in(st, t267, 1, {1}, true)) {
                    const zf::Path p272 = zf::Path::cat(hp271, K0);
                    s270 = zf::mat(st, zf::single(st, p272));
                  }
                  zf::S s273;
                  {
                    zf::Acc acc277(st);
                    for (zf::Arcs it274(st, t267); it274.next();) {
                      if (it274.label == 1) continue;
                      rt.tick();
                      const zf::Label h275 = it274.label;
                      const zf::S t276 = it274.target;
                      const zf::Path hp280 = zf::Path::one(h275);
                      zf::S s279 = zf::kEmpty;
                      if (zf::has_depth_in(st, t276, 1, {1}, true)) {
                        const zf::Path p281 = zf::Path::cat(hp271, hp280);
                        const zf::Path p282 = zf::Path::cat(p281, K0);
                        s279 = zf::mat(st, zf::single(st, p282));
                      }
                      const zf::S r278 = s279;
                      acc277.add(r278);
                    }
                    s273 = acc277.done();
                  }
                  const zf::S r269 = zf::mat(st, zf::uni(zf::base(s270), zf::base(s273)));
                  acc268.add(r269);
                }
                s264 = acc268.done();
              }
              const zf::S s283 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L2), zf::uni(zf::base(s263), zf::base(s264))), zf::base(t260)));
              const zf::Path p285 = zf::Path::cat(hp248, hp284);
              const zf::Path p286 = zf::Path::cat(p285, K0);
              const zf::Path p287 = zf::Path::cat(a0, p286);
              const zf::S r262 = zf::mat(st, zf::wrap(zf::base(s283), p287));
              acc261.add(r262);
            }
            s257 = acc261.done();
          }
          const zf::S r256 = s257;
          acc255.add(r256);
        }
        s251 = acc255.done();
      }
      const zf::S r220 = zf::mat(st, zf::uni(zf::base(s221), zf::base(s251)));
      acc219.add(r220);
    }
    s215 = acc219.done();
  }
  return zf::mat(st, zf::uni(zf::base(s187), zf::base(s215)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m300 = zf::kUnset;
  auto mk301 = [&]() -> zf::S {
    const zf::S s303 = zf::mat(st, zf::single(st, a1));
    const zf::S s304 = zf::mat(st, zf::inter(zf::base(s303), zf::base(L4)));
    zf::S s302;
    {
      zf::Acc acc308(st);
      for (zf::Arcs it305(st, s304); it305.next();) {
        if (!(it305.label == 1)) continue;
        rt.tick();
        const zf::Label h306 = it305.label;
        const zf::S t307 = it305.target;
        const zf::S r309 = t307;
        acc308.add(r309);
      }
      s302 = acc308.done();
    }
    zf::S s310;
    {
      zf::Acc acc314(st);
      for (zf::Arcs it311(st, s304); it311.next();) {
        if (it311.label == 1) continue;
        rt.tick();
        const zf::Label h312 = it311.label;
        const zf::S t313 = it311.target;
        zf::S s316;
        {
          zf::Acc acc320(st);
          for (zf::Arcs it317(st, t313); it317.next();) {
            if (!(it317.label == 1)) continue;
            rt.tick();
            const zf::Label h318 = it317.label;
            const zf::S t319 = it317.target;
            const zf::S r321 = t319;
            acc320.add(r321);
          }
          s316 = acc320.done();
        }
        zf::S s322;
        {
          zf::Acc acc326(st);
          for (zf::Arcs it323(st, t313); it323.next();) {
            if (it323.label == 1) continue;
            rt.tick();
            const zf::Label h324 = it323.label;
            const zf::S t325 = it323.target;
            zf::S s328;
            {
              zf::Acc acc332(st);
              for (zf::Arcs it329(st, t325); it329.next();) {
                if (!(it329.label == 1)) continue;
                rt.tick();
                const zf::Label h330 = it329.label;
                const zf::S t331 = it329.target;
                const zf::S r333 = t331;
                acc332.add(r333);
              }
              s328 = acc332.done();
            }
            const zf::S r327 = s328;
            acc326.add(r327);
          }
          s322 = acc326.done();
        }
        const zf::S r315 = zf::mat(st, zf::uni(zf::base(s316), zf::base(s322)));
        acc314.add(r315);
      }
      s310 = acc314.done();
    }
    const zf::S s334 = zf::mat(st, zf::uni(zf::base(s302), zf::base(s310)));
    return s334;
  };
  zf::S m335 = zf::kUnset;
  auto mk336 = [&]() -> zf::S {
    const zf::S s338 = zf::mat(st, zf::single(st, a1));
    const zf::S s339 = zf::mat(st, zf::inter(zf::base(s338), zf::base(L5)));
    zf::S s337;
    {
      zf::Acc acc343(st);
      for (zf::Arcs it340(st, s339); it340.next();) {
        if (!(it340.label == 1)) continue;
        rt.tick();
        const zf::Label h341 = it340.label;
        const zf::S t342 = it340.target;
        const zf::S r344 = t342;
        acc343.add(r344);
      }
      s337 = acc343.done();
    }
    zf::S s345;
    {
      zf::Acc acc349(st);
      for (zf::Arcs it346(st, s339); it346.next();) {
        if (it346.label == 1) continue;
        rt.tick();
        const zf::Label h347 = it346.label;
        const zf::S t348 = it346.target;
        zf::S s351;
        {
          zf::Acc acc355(st);
          for (zf::Arcs it352(st, t348); it352.next();) {
            if (!(it352.label == 1)) continue;
            rt.tick();
            const zf::Label h353 = it352.label;
            const zf::S t354 = it352.target;
            const zf::S r356 = t354;
            acc355.add(r356);
          }
          s351 = acc355.done();
        }
        zf::S s357;
        {
          zf::Acc acc361(st);
          for (zf::Arcs it358(st, t348); it358.next();) {
            if (it358.label == 1) continue;
            rt.tick();
            const zf::Label h359 = it358.label;
            const zf::S t360 = it358.target;
            zf::S s363;
            {
              zf::Acc acc367(st);
              for (zf::Arcs it364(st, t360); it364.next();) {
                if (!(it364.label == 1)) continue;
                rt.tick();
                const zf::Label h365 = it364.label;
                const zf::S t366 = it364.target;
                const zf::S r368 = t366;
                acc367.add(r368);
              }
              s363 = acc367.done();
            }
            const zf::S r362 = s363;
            acc361.add(r362);
          }
          s357 = acc361.done();
        }
        const zf::S r350 = zf::mat(st, zf::uni(zf::base(s351), zf::base(s357)));
        acc349.add(r350);
      }
      s345 = acc349.done();
    }
    const zf::S s369 = zf::mat(st, zf::uni(zf::base(s337), zf::base(s345)));
    return s369;
  };
  zf::S m370 = zf::kUnset;
  auto mk371 = [&]() -> zf::S {
    const zf::S s373 = zf::mat(st, zf::single(st, a1));
    const zf::S s374 = zf::mat(st, zf::inter(zf::base(s373), zf::base(L6)));
    zf::S s372;
    {
      zf::Acc acc378(st);
      for (zf::Arcs it375(st, s374); it375.next();) {
        if (!(it375.label == 1)) continue;
        rt.tick();
        const zf::Label h376 = it375.label;
        const zf::S t377 = it375.target;
        const zf::S r379 = t377;
        acc378.add(r379);
      }
      s372 = acc378.done();
    }
    zf::S s380;
    {
      zf::Acc acc384(st);
      for (zf::Arcs it381(st, s374); it381.next();) {
        if (it381.label == 1) continue;
        rt.tick();
        const zf::Label h382 = it381.label;
        const zf::S t383 = it381.target;
        zf::S s386;
        {
          zf::Acc acc390(st);
          for (zf::Arcs it387(st, t383); it387.next();) {
            if (!(it387.label == 1)) continue;
            rt.tick();
            const zf::Label h388 = it387.label;
            const zf::S t389 = it387.target;
            const zf::S r391 = t389;
            acc390.add(r391);
          }
          s386 = acc390.done();
        }
        zf::S s392;
        {
          zf::Acc acc396(st);
          for (zf::Arcs it393(st, t383); it393.next();) {
            if (it393.label == 1) continue;
            rt.tick();
            const zf::Label h394 = it393.label;
            const zf::S t395 = it393.target;
            zf::S s398;
            {
              zf::Acc acc402(st);
              for (zf::Arcs it399(st, t395); it399.next();) {
                if (!(it399.label == 1)) continue;
                rt.tick();
                const zf::Label h400 = it399.label;
                const zf::S t401 = it399.target;
                const zf::S r403 = t401;
                acc402.add(r403);
              }
              s398 = acc402.done();
            }
            const zf::S r397 = s398;
            acc396.add(r397);
          }
          s392 = acc396.done();
        }
        const zf::S r385 = zf::mat(st, zf::uni(zf::base(s386), zf::base(s392)));
        acc384.add(r385);
      }
      s380 = acc384.done();
    }
    const zf::S s404 = zf::mat(st, zf::uni(zf::base(s372), zf::base(s380)));
    return s404;
  };
  zf::S m405 = zf::kUnset;
  auto mk406 = [&]() -> zf::S {
    const zf::S s408 = zf::mat(st, zf::single(st, a1));
    const zf::S s409 = zf::mat(st, zf::inter(zf::base(s408), zf::base(L7)));
    zf::S s407;
    {
      zf::Acc acc413(st);
      for (zf::Arcs it410(st, s409); it410.next();) {
        if (!(it410.label == 1)) continue;
        rt.tick();
        const zf::Label h411 = it410.label;
        const zf::S t412 = it410.target;
        const zf::S r414 = t412;
        acc413.add(r414);
      }
      s407 = acc413.done();
    }
    zf::S s415;
    {
      zf::Acc acc419(st);
      for (zf::Arcs it416(st, s409); it416.next();) {
        if (it416.label == 1) continue;
        rt.tick();
        const zf::Label h417 = it416.label;
        const zf::S t418 = it416.target;
        zf::S s421;
        {
          zf::Acc acc425(st);
          for (zf::Arcs it422(st, t418); it422.next();) {
            if (!(it422.label == 1)) continue;
            rt.tick();
            const zf::Label h423 = it422.label;
            const zf::S t424 = it422.target;
            const zf::S r426 = t424;
            acc425.add(r426);
          }
          s421 = acc425.done();
        }
        zf::S s427;
        {
          zf::Acc acc431(st);
          for (zf::Arcs it428(st, t418); it428.next();) {
            if (it428.label == 1) continue;
            rt.tick();
            const zf::Label h429 = it428.label;
            const zf::S t430 = it428.target;
            zf::S s433;
            {
              zf::Acc acc437(st);
              for (zf::Arcs it434(st, t430); it434.next();) {
                if (!(it434.label == 1)) continue;
                rt.tick();
                const zf::Label h435 = it434.label;
                const zf::S t436 = it434.target;
                const zf::S r438 = t436;
                acc437.add(r438);
              }
              s433 = acc437.done();
            }
            const zf::S r432 = s433;
            acc431.add(r432);
          }
          s427 = acc431.done();
        }
        const zf::S r420 = zf::mat(st, zf::uni(zf::base(s421), zf::base(s427)));
        acc419.add(r420);
      }
      s415 = acc419.done();
    }
    const zf::S s439 = zf::mat(st, zf::uni(zf::base(s407), zf::base(s415)));
    return s439;
  };
  zf::S m440 = zf::kUnset;
  auto mk441 = [&]() -> zf::S {
    const zf::S s442 = st.unwrap(b1, a1);
    const zf::S s443 = zf::mat(st, zf::res(st, zf::base(s442), zf::base(L3)));
    return s443;
  };
  zf::S m444 = zf::kUnset;
  auto mk445 = [&]() -> zf::S {
    const zf::S s446 = st.unwrap(b1, a1);
    const zf::S s447 = zf::mat(st, zf::raf(st, zf::base(s446), zf::base(L3)));
    return s447;
  };
  zf::S s288;
  {
    zf::Acc acc292(st);
    for (zf::Arcs it289(st, b0); it289.next();) {
      if (!(it289.label == 1)) continue;
      rt.tick();
      const zf::Label h290 = it289.label;
      const zf::S t291 = it289.target;
      zf::S s294;
      {
        zf::Acc acc298(st);
        for (zf::Arcs it295(st, t291); it295.next();) {
          if (!(it295.label == 1)) continue;
          rt.tick();
          const zf::Label h296 = it295.label;
          const zf::S t297 = it295.target;
          if (m300 == zf::kUnset) m300 = mk301();
          if (m335 == zf::kUnset) m335 = mk336();
          if (m370 == zf::kUnset) m370 = mk371();
          if (m405 == zf::kUnset) m405 = mk406();
          if (m440 == zf::kUnset) m440 = mk441();
          if (m444 == zf::kUnset) m444 = mk445();
          const zf::S s448 = r2(rt, K0, a0, K0, a1, t297, m300, m335, m370, m405, m440, m444, b1);
          const zf::S r299 = s448;
          acc298.add(r299);
        }
        s294 = acc298.done();
      }
      zf::S s449;
      {
        zf::Acc acc453(st);
        for (zf::Arcs it450(st, t291); it450.next();) {
          if (it450.label == 1) continue;
          rt.tick();
          const zf::Label h451 = it450.label;
          const zf::S t452 = it450.target;
          const zf::Path hp461 = zf::Path::one(h451);
          zf::S s455;
          {
            zf::Acc acc459(st);
            for (zf::Arcs it456(st, t452); it456.next();) {
              if (!(it456.label == 1)) continue;
              rt.tick();
              const zf::Label h457 = it456.label;
              const zf::S t458 = it456.target;
              const zf::Path p462 = zf::Path::cat(hp461, K0);
              if (m300 == zf::kUnset) m300 = mk301();
              if (m335 == zf::kUnset) m335 = mk336();
              if (m370 == zf::kUnset) m370 = mk371();
              if (m405 == zf::kUnset) m405 = mk406();
              if (m440 == zf::kUnset) m440 = mk441();
              if (m444 == zf::kUnset) m444 = mk445();
              const zf::S s463 = r2(rt, p462, a0, K0, a1, t458, m300, m335, m370, m405, m440, m444, b1);
              const zf::S r460 = s463;
              acc459.add(r460);
            }
            s455 = acc459.done();
          }
          zf::S s464;
          {
            zf::Acc acc468(st);
            for (zf::Arcs it465(st, t452); it465.next();) {
              if (it465.label == 1) continue;
              rt.tick();
              const zf::Label h466 = it465.label;
              const zf::S t467 = it465.target;
              const zf::Path hp476 = zf::Path::one(h466);
              zf::S s470;
              {
                zf::Acc acc474(st);
                for (zf::Arcs it471(st, t467); it471.next();) {
                  if (!(it471.label == 1)) continue;
                  rt.tick();
                  const zf::Label h472 = it471.label;
                  const zf::S t473 = it471.target;
                  const zf::Path p477 = zf::Path::cat(hp461, hp476);
                  const zf::Path p478 = zf::Path::cat(p477, K0);
                  if (m300 == zf::kUnset) m300 = mk301();
                  if (m335 == zf::kUnset) m335 = mk336();
                  if (m370 == zf::kUnset) m370 = mk371();
                  if (m405 == zf::kUnset) m405 = mk406();
                  if (m440 == zf::kUnset) m440 = mk441();
                  if (m444 == zf::kUnset) m444 = mk445();
                  const zf::S s479 = r2(rt, p478, a0, K0, a1, t473, m300, m335, m370, m405, m440, m444, b1);
                  const zf::S r475 = s479;
                  acc474.add(r475);
                }
                s470 = acc474.done();
              }
              const zf::S r469 = s470;
              acc468.add(r469);
            }
            s464 = acc468.done();
          }
          const zf::S r454 = zf::mat(st, zf::uni(zf::base(s455), zf::base(s464)));
          acc453.add(r454);
        }
        s449 = acc453.done();
      }
      const zf::S r293 = zf::mat(st, zf::uni(zf::base(s294), zf::base(s449)));
      acc292.add(r293);
    }
    s288 = acc292.done();
  }
  zf::S s480;
  {
    zf::Acc acc484(st);
    for (zf::Arcs it481(st, b0); it481.next();) {
      if (it481.label == 1) continue;
      rt.tick();
      const zf::Label h482 = it481.label;
      const zf::S t483 = it481.target;
      const zf::Path hp498 = zf::Path::one(h482);
      zf::S s486;
      {
        zf::Acc acc490(st);
        for (zf::Arcs it487(st, t483); it487.next();) {
          if (!(it487.label == 1)) continue;
          rt.tick();
          const zf::Label h488 = it487.label;
          const zf::S t489 = it487.target;
          const zf::Path p499 = zf::Path::cat(hp498, K0);
          zf::S s492;
          {
            zf::Acc acc496(st);
            for (zf::Arcs it493(st, t489); it493.next();) {
              if (!(it493.label == 1)) continue;
              rt.tick();
              const zf::Label h494 = it493.label;
              const zf::S t495 = it493.target;
              if (m300 == zf::kUnset) m300 = mk301();
              if (m335 == zf::kUnset) m335 = mk336();
              if (m370 == zf::kUnset) m370 = mk371();
              if (m405 == zf::kUnset) m405 = mk406();
              if (m440 == zf::kUnset) m440 = mk441();
              if (m444 == zf::kUnset) m444 = mk445();
              const zf::S s500 = r2(rt, K0, a0, p499, a1, t495, m300, m335, m370, m405, m440, m444, b1);
              const zf::S r497 = s500;
              acc496.add(r497);
            }
            s492 = acc496.done();
          }
          zf::S s501;
          {
            zf::Acc acc505(st);
            for (zf::Arcs it502(st, t489); it502.next();) {
              if (it502.label == 1) continue;
              rt.tick();
              const zf::Label h503 = it502.label;
              const zf::S t504 = it502.target;
              const zf::Path hp513 = zf::Path::one(h503);
              zf::S s507;
              {
                zf::Acc acc511(st);
                for (zf::Arcs it508(st, t504); it508.next();) {
                  if (!(it508.label == 1)) continue;
                  rt.tick();
                  const zf::Label h509 = it508.label;
                  const zf::S t510 = it508.target;
                  const zf::Path p514 = zf::Path::cat(hp513, K0);
                  if (m300 == zf::kUnset) m300 = mk301();
                  if (m335 == zf::kUnset) m335 = mk336();
                  if (m370 == zf::kUnset) m370 = mk371();
                  if (m405 == zf::kUnset) m405 = mk406();
                  if (m440 == zf::kUnset) m440 = mk441();
                  if (m444 == zf::kUnset) m444 = mk445();
                  const zf::S s515 = r2(rt, p514, a0, p499, a1, t510, m300, m335, m370, m405, m440, m444, b1);
                  const zf::S r512 = s515;
                  acc511.add(r512);
                }
                s507 = acc511.done();
              }
              zf::S s516;
              {
                zf::Acc acc520(st);
                for (zf::Arcs it517(st, t504); it517.next();) {
                  if (it517.label == 1) continue;
                  rt.tick();
                  const zf::Label h518 = it517.label;
                  const zf::S t519 = it517.target;
                  const zf::Path hp528 = zf::Path::one(h518);
                  zf::S s522;
                  {
                    zf::Acc acc526(st);
                    for (zf::Arcs it523(st, t519); it523.next();) {
                      if (!(it523.label == 1)) continue;
                      rt.tick();
                      const zf::Label h524 = it523.label;
                      const zf::S t525 = it523.target;
                      const zf::Path p529 = zf::Path::cat(hp513, hp528);
                      const zf::Path p530 = zf::Path::cat(p529, K0);
                      if (m300 == zf::kUnset) m300 = mk301();
                      if (m335 == zf::kUnset) m335 = mk336();
                      if (m370 == zf::kUnset) m370 = mk371();
                      if (m405 == zf::kUnset) m405 = mk406();
                      if (m440 == zf::kUnset) m440 = mk441();
                      if (m444 == zf::kUnset) m444 = mk445();
                      const zf::S s531 = r2(rt, p530, a0, p499, a1, t525, m300, m335, m370, m405, m440, m444, b1);
                      const zf::S r527 = s531;
                      acc526.add(r527);
                    }
                    s522 = acc526.done();
                  }
                  const zf::S r521 = s522;
                  acc520.add(r521);
                }
                s516 = acc520.done();
              }
              const zf::S r506 = zf::mat(st, zf::uni(zf::base(s507), zf::base(s516)));
              acc505.add(r506);
            }
            s501 = acc505.done();
          }
          const zf::S r491 = zf::mat(st, zf::uni(zf::base(s492), zf::base(s501)));
          acc490.add(r491);
        }
        s486 = acc490.done();
      }
      zf::S s532;
      {
        zf::Acc acc536(st);
        for (zf::Arcs it533(st, t483); it533.next();) {
          if (it533.label == 1) continue;
          rt.tick();
          const zf::Label h534 = it533.label;
          const zf::S t535 = it533.target;
          const zf::Path hp550 = zf::Path::one(h534);
          zf::S s538;
          {
            zf::Acc acc542(st);
            for (zf::Arcs it539(st, t535); it539.next();) {
              if (!(it539.label == 1)) continue;
              rt.tick();
              const zf::Label h540 = it539.label;
              const zf::S t541 = it539.target;
              const zf::Path p551 = zf::Path::cat(hp498, hp550);
              const zf::Path p552 = zf::Path::cat(p551, K0);
              zf::S s544;
              {
                zf::Acc acc548(st);
                for (zf::Arcs it545(st, t541); it545.next();) {
                  if (!(it545.label == 1)) continue;
                  rt.tick();
                  const zf::Label h546 = it545.label;
                  const zf::S t547 = it545.target;
                  if (m300 == zf::kUnset) m300 = mk301();
                  if (m335 == zf::kUnset) m335 = mk336();
                  if (m370 == zf::kUnset) m370 = mk371();
                  if (m405 == zf::kUnset) m405 = mk406();
                  if (m440 == zf::kUnset) m440 = mk441();
                  if (m444 == zf::kUnset) m444 = mk445();
                  const zf::S s553 = r2(rt, K0, a0, p552, a1, t547, m300, m335, m370, m405, m440, m444, b1);
                  const zf::S r549 = s553;
                  acc548.add(r549);
                }
                s544 = acc548.done();
              }
              zf::S s554;
              {
                zf::Acc acc558(st);
                for (zf::Arcs it555(st, t541); it555.next();) {
                  if (it555.label == 1) continue;
                  rt.tick();
                  const zf::Label h556 = it555.label;
                  const zf::S t557 = it555.target;
                  const zf::Path hp566 = zf::Path::one(h556);
                  zf::S s560;
                  {
                    zf::Acc acc564(st);
                    for (zf::Arcs it561(st, t557); it561.next();) {
                      if (!(it561.label == 1)) continue;
                      rt.tick();
                      const zf::Label h562 = it561.label;
                      const zf::S t563 = it561.target;
                      const zf::Path p567 = zf::Path::cat(hp566, K0);
                      if (m300 == zf::kUnset) m300 = mk301();
                      if (m335 == zf::kUnset) m335 = mk336();
                      if (m370 == zf::kUnset) m370 = mk371();
                      if (m405 == zf::kUnset) m405 = mk406();
                      if (m440 == zf::kUnset) m440 = mk441();
                      if (m444 == zf::kUnset) m444 = mk445();
                      const zf::S s568 = r2(rt, p567, a0, p552, a1, t563, m300, m335, m370, m405, m440, m444, b1);
                      const zf::S r565 = s568;
                      acc564.add(r565);
                    }
                    s560 = acc564.done();
                  }
                  zf::S s569;
                  {
                    zf::Acc acc573(st);
                    for (zf::Arcs it570(st, t557); it570.next();) {
                      if (it570.label == 1) continue;
                      rt.tick();
                      const zf::Label h571 = it570.label;
                      const zf::S t572 = it570.target;
                      const zf::Path hp581 = zf::Path::one(h571);
                      zf::S s575;
                      {
                        zf::Acc acc579(st);
                        for (zf::Arcs it576(st, t572); it576.next();) {
                          if (!(it576.label == 1)) continue;
                          rt.tick();
                          const zf::Label h577 = it576.label;
                          const zf::S t578 = it576.target;
                          const zf::Path p582 = zf::Path::cat(hp566, hp581);
                          const zf::Path p583 = zf::Path::cat(p582, K0);
                          if (m300 == zf::kUnset) m300 = mk301();
                          if (m335 == zf::kUnset) m335 = mk336();
                          if (m370 == zf::kUnset) m370 = mk371();
                          if (m405 == zf::kUnset) m405 = mk406();
                          if (m440 == zf::kUnset) m440 = mk441();
                          if (m444 == zf::kUnset) m444 = mk445();
                          const zf::S s584 = r2(rt, p583, a0, p552, a1, t578, m300, m335, m370, m405, m440, m444, b1);
                          const zf::S r580 = s584;
                          acc579.add(r580);
                        }
                        s575 = acc579.done();
                      }
                      const zf::S r574 = s575;
                      acc573.add(r574);
                    }
                    s569 = acc573.done();
                  }
                  const zf::S r559 = zf::mat(st, zf::uni(zf::base(s560), zf::base(s569)));
                  acc558.add(r559);
                }
                s554 = acc558.done();
              }
              const zf::S r543 = zf::mat(st, zf::uni(zf::base(s544), zf::base(s554)));
              acc542.add(r543);
            }
            s538 = acc542.done();
          }
          const zf::S r537 = s538;
          acc536.add(r537);
        }
        s532 = acc536.done();
      }
      const zf::S r485 = zf::mat(st, zf::uni(zf::base(s486), zf::base(s532)));
      acc484.add(r485);
    }
    s480 = acc484.done();
  }
  return zf::mat(st, zf::uni(zf::base(s288), zf::base(s480)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4, zf::S b5, zf::S b6, zf::S b7) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p588 = zf::Path::cat(a1, a2);
  const zf::Path p589 = zf::Path::cat(p588, a0);
  const zf::S s590 = zf::mat(st, zf::single(st, p589));
  zf::S s587;
  {
    zf::Acc acc594(st);
    for (zf::Arcs it591(st, s590); it591.next();) {
      if (!(it591.label == 1)) continue;
      rt.tick();
      const zf::Label h592 = it591.label;
      const zf::S t593 = it591.target;
      const zf::S s596 = r3(rt, K0, t593);
      const zf::S r595 = s596;
      acc594.add(r595);
    }
    s587 = acc594.done();
  }
  zf::S s597;
  {
    zf::Acc acc601(st);
    for (zf::Arcs it598(st, s590); it598.next();) {
      if (it598.label == 1) continue;
      rt.tick();
      const zf::Label h599 = it598.label;
      const zf::S t600 = it598.target;
      const zf::Path hp609 = zf::Path::one(h599);
      zf::S s603;
      {
        zf::Acc acc607(st);
        for (zf::Arcs it604(st, t600); it604.next();) {
          if (!(it604.label == 1)) continue;
          rt.tick();
          const zf::Label h605 = it604.label;
          const zf::S t606 = it604.target;
          const zf::Path p610 = zf::Path::cat(hp609, K0);
          const zf::S s611 = r3(rt, p610, t606);
          const zf::S r608 = s611;
          acc607.add(r608);
        }
        s603 = acc607.done();
      }
      zf::S s612;
      {
        zf::Acc acc616(st);
        for (zf::Arcs it613(st, t600); it613.next();) {
          if (it613.label == 1) continue;
          rt.tick();
          const zf::Label h614 = it613.label;
          const zf::S t615 = it613.target;
          const zf::Path hp624 = zf::Path::one(h614);
          zf::S s618;
          {
            zf::Acc acc622(st);
            for (zf::Arcs it619(st, t615); it619.next();) {
              if (!(it619.label == 1)) continue;
              rt.tick();
              const zf::Label h620 = it619.label;
              const zf::S t621 = it619.target;
              const zf::Path p625 = zf::Path::cat(hp609, hp624);
              const zf::Path p626 = zf::Path::cat(p625, K0);
              const zf::S s627 = r3(rt, p626, t621);
              const zf::S r623 = s627;
              acc622.add(r623);
            }
            s618 = acc622.done();
          }
          const zf::S r617 = s618;
          acc616.add(r617);
        }
        s612 = acc616.done();
      }
      const zf::S r602 = zf::mat(st, zf::uni(zf::base(s603), zf::base(s612)));
      acc601.add(r602);
    }
    s597 = acc601.done();
  }
  zf::S s628;
  {
    zf::Acc acc632(st);
    for (zf::Arcs it629(st, s590); it629.next();) {
      if (!(it629.label == 1)) continue;
      rt.tick();
      const zf::Label h630 = it629.label;
      const zf::S t631 = it629.target;
      const zf::S s634 = r4(rt, K0, t631);
      const zf::S r633 = s634;
      acc632.add(r633);
    }
    s628 = acc632.done();
  }
  zf::S s635;
  {
    zf::Acc acc639(st);
    for (zf::Arcs it636(st, s590); it636.next();) {
      if (it636.label == 1) continue;
      rt.tick();
      const zf::Label h637 = it636.label;
      const zf::S t638 = it636.target;
      const zf::Path hp647 = zf::Path::one(h637);
      zf::S s641;
      {
        zf::Acc acc645(st);
        for (zf::Arcs it642(st, t638); it642.next();) {
          if (!(it642.label == 1)) continue;
          rt.tick();
          const zf::Label h643 = it642.label;
          const zf::S t644 = it642.target;
          const zf::Path p648 = zf::Path::cat(hp647, K0);
          const zf::S s649 = r4(rt, p648, t644);
          const zf::S r646 = s649;
          acc645.add(r646);
        }
        s641 = acc645.done();
      }
      zf::S s650;
      {
        zf::Acc acc654(st);
        for (zf::Arcs it651(st, t638); it651.next();) {
          if (it651.label == 1) continue;
          rt.tick();
          const zf::Label h652 = it651.label;
          const zf::S t653 = it651.target;
          const zf::Path hp662 = zf::Path::one(h652);
          zf::S s656;
          {
            zf::Acc acc660(st);
            for (zf::Arcs it657(st, t653); it657.next();) {
              if (!(it657.label == 1)) continue;
              rt.tick();
              const zf::Label h658 = it657.label;
              const zf::S t659 = it657.target;
              const zf::Path p663 = zf::Path::cat(hp647, hp662);
              const zf::Path p664 = zf::Path::cat(p663, K0);
              const zf::S s665 = r4(rt, p664, t659);
              const zf::S r661 = s665;
              acc660.add(r661);
            }
            s656 = acc660.done();
          }
          const zf::S r655 = s656;
          acc654.add(r655);
        }
        s650 = acc654.done();
      }
      const zf::S r640 = zf::mat(st, zf::uni(zf::base(s641), zf::base(s650)));
      acc639.add(r640);
    }
    s635 = acc639.done();
  }
  zf::S s666;
  {
    zf::Acc acc670(st);
    for (zf::Arcs it667(st, s590); it667.next();) {
      if (!(it667.label == 1)) continue;
      rt.tick();
      const zf::Label h668 = it667.label;
      const zf::S t669 = it667.target;
      const zf::S s672 = r5(rt, K0, t669);
      const zf::S r671 = s672;
      acc670.add(r671);
    }
    s666 = acc670.done();
  }
  zf::S s673;
  {
    zf::Acc acc677(st);
    for (zf::Arcs it674(st, s590); it674.next();) {
      if (it674.label == 1) continue;
      rt.tick();
      const zf::Label h675 = it674.label;
      const zf::S t676 = it674.target;
      const zf::Path hp685 = zf::Path::one(h675);
      zf::S s679;
      {
        zf::Acc acc683(st);
        for (zf::Arcs it680(st, t676); it680.next();) {
          if (!(it680.label == 1)) continue;
          rt.tick();
          const zf::Label h681 = it680.label;
          const zf::S t682 = it680.target;
          const zf::Path p686 = zf::Path::cat(hp685, K0);
          const zf::S s687 = r5(rt, p686, t682);
          const zf::S r684 = s687;
          acc683.add(r684);
        }
        s679 = acc683.done();
      }
      zf::S s688;
      {
        zf::Acc acc692(st);
        for (zf::Arcs it689(st, t676); it689.next();) {
          if (it689.label == 1) continue;
          rt.tick();
          const zf::Label h690 = it689.label;
          const zf::S t691 = it689.target;
          const zf::Path hp700 = zf::Path::one(h690);
          zf::S s694;
          {
            zf::Acc acc698(st);
            for (zf::Arcs it695(st, t691); it695.next();) {
              if (!(it695.label == 1)) continue;
              rt.tick();
              const zf::Label h696 = it695.label;
              const zf::S t697 = it695.target;
              const zf::Path p701 = zf::Path::cat(hp685, hp700);
              const zf::Path p702 = zf::Path::cat(p701, K0);
              const zf::S s703 = r5(rt, p702, t697);
              const zf::S r699 = s703;
              acc698.add(r699);
            }
            s694 = acc698.done();
          }
          const zf::S r693 = s694;
          acc692.add(r693);
        }
        s688 = acc692.done();
      }
      const zf::S r678 = zf::mat(st, zf::uni(zf::base(s679), zf::base(s688)));
      acc677.add(r678);
    }
    s673 = acc677.done();
  }
  zf::S s704;
  {
    zf::Acc acc708(st);
    for (zf::Arcs it705(st, s590); it705.next();) {
      if (!(it705.label == 1)) continue;
      rt.tick();
      const zf::Label h706 = it705.label;
      const zf::S t707 = it705.target;
      const zf::S s710 = r6(rt, K0, t707);
      const zf::S r709 = s710;
      acc708.add(r709);
    }
    s704 = acc708.done();
  }
  zf::S s711;
  {
    zf::Acc acc715(st);
    for (zf::Arcs it712(st, s590); it712.next();) {
      if (it712.label == 1) continue;
      rt.tick();
      const zf::Label h713 = it712.label;
      const zf::S t714 = it712.target;
      const zf::Path hp723 = zf::Path::one(h713);
      zf::S s717;
      {
        zf::Acc acc721(st);
        for (zf::Arcs it718(st, t714); it718.next();) {
          if (!(it718.label == 1)) continue;
          rt.tick();
          const zf::Label h719 = it718.label;
          const zf::S t720 = it718.target;
          const zf::Path p724 = zf::Path::cat(hp723, K0);
          const zf::S s725 = r6(rt, p724, t720);
          const zf::S r722 = s725;
          acc721.add(r722);
        }
        s717 = acc721.done();
      }
      zf::S s726;
      {
        zf::Acc acc730(st);
        for (zf::Arcs it727(st, t714); it727.next();) {
          if (it727.label == 1) continue;
          rt.tick();
          const zf::Label h728 = it727.label;
          const zf::S t729 = it727.target;
          const zf::Path hp738 = zf::Path::one(h728);
          zf::S s732;
          {
            zf::Acc acc736(st);
            for (zf::Arcs it733(st, t729); it733.next();) {
              if (!(it733.label == 1)) continue;
              rt.tick();
              const zf::Label h734 = it733.label;
              const zf::S t735 = it733.target;
              const zf::Path p739 = zf::Path::cat(hp723, hp738);
              const zf::Path p740 = zf::Path::cat(p739, K0);
              const zf::S s741 = r6(rt, p740, t735);
              const zf::S r737 = s741;
              acc736.add(r737);
            }
            s732 = acc736.done();
          }
          const zf::S r731 = s732;
          acc730.add(r731);
        }
        s726 = acc730.done();
      }
      const zf::S r716 = zf::mat(st, zf::uni(zf::base(s717), zf::base(s726)));
      acc715.add(r716);
    }
    s711 = acc715.done();
  }
  const zf::S s742 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(b1), zf::mat(st, zf::uni(zf::base(s587), zf::base(s597))))), zf::mat(st, zf::cat(zf::base(b2), zf::mat(st, zf::uni(zf::base(s628), zf::base(s635))))), zf::mat(st, zf::cat(zf::base(b3), zf::mat(st, zf::uni(zf::base(s666), zf::base(s673))))), zf::mat(st, zf::cat(zf::base(b4), zf::mat(st, zf::uni(zf::base(s704), zf::base(s711)))))}));
  zf::S s586;
  {
    zf::Acc acc746(st);
    for (zf::Arcs it743(st, s742); it743.next();) {
      if (!(it743.label == 1)) continue;
      rt.tick();
      const zf::Label h744 = it743.label;
      const zf::S t745 = it743.target;
      const zf::S s748 = r7(rt, K0, a3, t745, b5, b6);
      const zf::S r747 = s748;
      acc746.add(r747);
    }
    s586 = acc746.done();
  }
  zf::S s749;
  {
    zf::Acc acc753(st);
    for (zf::Arcs it750(st, s742); it750.next();) {
      if (it750.label == 1) continue;
      rt.tick();
      const zf::Label h751 = it750.label;
      const zf::S t752 = it750.target;
      const zf::Path hp761 = zf::Path::one(h751);
      zf::S s755;
      {
        zf::Acc acc759(st);
        for (zf::Arcs it756(st, t752); it756.next();) {
          if (!(it756.label == 1)) continue;
          rt.tick();
          const zf::Label h757 = it756.label;
          const zf::S t758 = it756.target;
          const zf::Path p762 = zf::Path::cat(hp761, K0);
          const zf::S s763 = r7(rt, p762, a3, t758, b5, b6);
          const zf::S r760 = s763;
          acc759.add(r760);
        }
        s755 = acc759.done();
      }
      zf::S s764;
      {
        zf::Acc acc768(st);
        for (zf::Arcs it765(st, t752); it765.next();) {
          if (it765.label == 1) continue;
          rt.tick();
          const zf::Label h766 = it765.label;
          const zf::S t767 = it765.target;
          const zf::Path hp776 = zf::Path::one(h766);
          zf::S s770;
          {
            zf::Acc acc774(st);
            for (zf::Arcs it771(st, t767); it771.next();) {
              if (!(it771.label == 1)) continue;
              rt.tick();
              const zf::Label h772 = it771.label;
              const zf::S t773 = it771.target;
              const zf::Path p777 = zf::Path::cat(hp761, hp776);
              const zf::Path p778 = zf::Path::cat(p777, K0);
              const zf::S s779 = r7(rt, p778, a3, t773, b5, b6);
              const zf::S r775 = s779;
              acc774.add(r775);
            }
            s770 = acc774.done();
          }
          const zf::S r769 = s770;
          acc768.add(r769);
        }
        s764 = acc768.done();
      }
      const zf::S r754 = zf::mat(st, zf::uni(zf::base(s755), zf::base(s764)));
      acc753.add(r754);
    }
    s749 = acc753.done();
  }
  const zf::S s780 = zf::mat(st, zf::uni(zf::base(s586), zf::base(s749)));
  zf::S s585;
  {
    zf::Acc acc784(st);
    for (zf::Arcs it781(st, s780); it781.next();) {
      if (!(it781.label == 1)) continue;
      rt.tick();
      const zf::Label h782 = it781.label;
      const zf::S t783 = it781.target;
      const zf::S s786 = r8(rt, K0, a3, t783, b7);
      const zf::S r785 = s786;
      acc784.add(r785);
    }
    s585 = acc784.done();
  }
  zf::S s787;
  {
    zf::Acc acc791(st);
    for (zf::Arcs it788(st, s780); it788.next();) {
      if (it788.label == 1) continue;
      rt.tick();
      const zf::Label h789 = it788.label;
      const zf::S t790 = it788.target;
      const zf::Path hp799 = zf::Path::one(h789);
      zf::S s793;
      {
        zf::Acc acc797(st);
        for (zf::Arcs it794(st, t790); it794.next();) {
          if (!(it794.label == 1)) continue;
          rt.tick();
          const zf::Label h795 = it794.label;
          const zf::S t796 = it794.target;
          const zf::Path p800 = zf::Path::cat(hp799, K0);
          const zf::S s801 = r8(rt, p800, a3, t796, b7);
          const zf::S r798 = s801;
          acc797.add(r798);
        }
        s793 = acc797.done();
      }
      zf::S s802;
      {
        zf::Acc acc806(st);
        for (zf::Arcs it803(st, t790); it803.next();) {
          if (it803.label == 1) continue;
          rt.tick();
          const zf::Label h804 = it803.label;
          const zf::S t805 = it803.target;
          const zf::Path hp814 = zf::Path::one(h804);
          zf::S s808;
          {
            zf::Acc acc812(st);
            for (zf::Arcs it809(st, t805); it809.next();) {
              if (!(it809.label == 1)) continue;
              rt.tick();
              const zf::Label h810 = it809.label;
              const zf::S t811 = it809.target;
              const zf::Path p815 = zf::Path::cat(hp799, hp814);
              const zf::Path p816 = zf::Path::cat(p815, K0);
              const zf::S s817 = r8(rt, p816, a3, t811, b7);
              const zf::S r813 = s817;
              acc812.add(r813);
            }
            s808 = acc812.done();
          }
          const zf::S r807 = s808;
          acc806.add(r807);
        }
        s802 = acc806.done();
      }
      const zf::S r792 = zf::mat(st, zf::uni(zf::base(s793), zf::base(s802)));
      acc791.add(r792);
    }
    s787 = acc791.done();
  }
  return zf::mat(st, zf::uni(zf::base(s585), zf::base(s787)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m847 = zf::kUnset;
  auto mk848 = [&]() -> zf::S {
    const zf::Path p849 = zf::Path::cat(K2, a0);
    const zf::S s850 = zf::mat(st, zf::uni(zf::base(L9), zf::single(st, p849)));
    return s850;
  };
  zf::S s818;
  {
    zf::Acc acc822(st);
    for (zf::Arcs it819(st, b0); it819.next();) {
      if (!(it819.label == 1)) continue;
      rt.tick();
      const zf::Label h820 = it819.label;
      const zf::S t821 = it819.target;
      const zf::S s824 = zf::has_depth_in(st, t821, 1, {1}, true) ? L8 : zf::kEmpty;
      zf::S s825;
      {
        zf::Acc acc829(st);
        for (zf::Arcs it826(st, t821); it826.next();) {
          if (it826.label == 1) continue;
          rt.tick();
          const zf::Label h827 = it826.label;
          const zf::S t828 = it826.target;
          const zf::Path hp832 = zf::Path::one(h827);
          zf::S s831 = zf::kEmpty;
          if (zf::has_depth_in(st, t828, 1, {1}, true)) {
            const zf::Path p833 = zf::Path::cat(hp832, K0);
            const zf::Path p834 = zf::Path::cat(K1, p833);
            s831 = zf::mat(st, zf::single(st, p834));
          }
          zf::S s835;
          {
            zf::Acc acc839(st);
            for (zf::Arcs it836(st, t828); it836.next();) {
              if (it836.label == 1) continue;
              rt.tick();
              const zf::Label h837 = it836.label;
              const zf::S t838 = it836.target;
              const zf::Path hp842 = zf::Path::one(h837);
              zf::S s841 = zf::kEmpty;
              if (zf::has_depth_in(st, t838, 1, {1}, true)) {
                const zf::Path p843 = zf::Path::cat(hp832, hp842);
                const zf::Path p844 = zf::Path::cat(p843, K0);
                const zf::Path p845 = zf::Path::cat(K1, p844);
                s841 = zf::mat(st, zf::single(st, p845));
              }
              const zf::S r840 = s841;
              acc839.add(r840);
            }
            s835 = acc839.done();
          }
          const zf::S r830 = zf::mat(st, zf::uni(zf::base(s831), zf::base(s835)));
          acc829.add(r830);
        }
        s825 = acc829.done();
      }
      zf::S s846 = zf::kEmpty;
      if (zf::has_groups(st, t821)) {
        if (m847 == zf::kUnset) m847 = mk848();
        s846 = zf::mat(st, zf::uni(zf::base(m847), zf::base(L10)));
      }
      const zf::S r823 = zf::mat(st, zf::union_of({s824, s825, s846}));
      acc822.add(r823);
    }
    s818 = acc822.done();
  }
  zf::S s851;
  {
    zf::Acc acc855(st);
    for (zf::Arcs it852(st, b0); it852.next();) {
      if (it852.label == 1) continue;
      rt.tick();
      const zf::Label h853 = it852.label;
      const zf::S t854 = it852.target;
      const zf::Path hp886 = zf::Path::one(h853);
      zf::S s857;
      {
        zf::Acc acc861(st);
        for (zf::Arcs it858(st, t854); it858.next();) {
          if (!(it858.label == 1)) continue;
          rt.tick();
          const zf::Label h859 = it858.label;
          const zf::S t860 = it858.target;
          const zf::S s863 = zf::has_depth_in(st, t860, 1, {1}, true) ? L8 : zf::kEmpty;
          zf::S s864;
          {
            zf::Acc acc868(st);
            for (zf::Arcs it865(st, t860); it865.next();) {
              if (it865.label == 1) continue;
              rt.tick();
              const zf::Label h866 = it865.label;
              const zf::S t867 = it865.target;
              const zf::Path hp871 = zf::Path::one(h866);
              zf::S s870 = zf::kEmpty;
              if (zf::has_depth_in(st, t867, 1, {1}, true)) {
                const zf::Path p872 = zf::Path::cat(hp871, K0);
                const zf::Path p873 = zf::Path::cat(K1, p872);
                s870 = zf::mat(st, zf::single(st, p873));
              }
              zf::S s874;
              {
                zf::Acc acc878(st);
                for (zf::Arcs it875(st, t867); it875.next();) {
                  if (it875.label == 1) continue;
                  rt.tick();
                  const zf::Label h876 = it875.label;
                  const zf::S t877 = it875.target;
                  const zf::Path hp881 = zf::Path::one(h876);
                  zf::S s880 = zf::kEmpty;
                  if (zf::has_depth_in(st, t877, 1, {1}, true)) {
                    const zf::Path p882 = zf::Path::cat(hp871, hp881);
                    const zf::Path p883 = zf::Path::cat(p882, K0);
                    const zf::Path p884 = zf::Path::cat(K1, p883);
                    s880 = zf::mat(st, zf::single(st, p884));
                  }
                  const zf::S r879 = s880;
                  acc878.add(r879);
                }
                s874 = acc878.done();
              }
              const zf::S r869 = zf::mat(st, zf::uni(zf::base(s870), zf::base(s874)));
              acc868.add(r869);
            }
            s864 = acc868.done();
          }
          zf::S s885 = zf::kEmpty;
          if (zf::has_groups(st, t860)) {
            if (m847 == zf::kUnset) m847 = mk848();
            const zf::Path p887 = zf::Path::cat(hp886, K0);
            const zf::Path p888 = zf::Path::cat(K3, p887);
            s885 = zf::mat(st, zf::uni(zf::base(m847), zf::single(st, p888)));
          }
          const zf::S r862 = zf::mat(st, zf::union_of({s863, s864, s885}));
          acc861.add(r862);
        }
        s857 = acc861.done();
      }
      zf::S s889;
      {
        zf::Acc acc893(st);
        for (zf::Arcs it890(st, t854); it890.next();) {
          if (it890.label == 1) continue;
          rt.tick();
          const zf::Label h891 = it890.label;
          const zf::S t892 = it890.target;
          const zf::Path hp924 = zf::Path::one(h891);
          zf::S s895;
          {
            zf::Acc acc899(st);
            for (zf::Arcs it896(st, t892); it896.next();) {
              if (!(it896.label == 1)) continue;
              rt.tick();
              const zf::Label h897 = it896.label;
              const zf::S t898 = it896.target;
              const zf::S s901 = zf::has_depth_in(st, t898, 1, {1}, true) ? L8 : zf::kEmpty;
              zf::S s902;
              {
                zf::Acc acc906(st);
                for (zf::Arcs it903(st, t898); it903.next();) {
                  if (it903.label == 1) continue;
                  rt.tick();
                  const zf::Label h904 = it903.label;
                  const zf::S t905 = it903.target;
                  const zf::Path hp909 = zf::Path::one(h904);
                  zf::S s908 = zf::kEmpty;
                  if (zf::has_depth_in(st, t905, 1, {1}, true)) {
                    const zf::Path p910 = zf::Path::cat(hp909, K0);
                    const zf::Path p911 = zf::Path::cat(K1, p910);
                    s908 = zf::mat(st, zf::single(st, p911));
                  }
                  zf::S s912;
                  {
                    zf::Acc acc916(st);
                    for (zf::Arcs it913(st, t905); it913.next();) {
                      if (it913.label == 1) continue;
                      rt.tick();
                      const zf::Label h914 = it913.label;
                      const zf::S t915 = it913.target;
                      const zf::Path hp919 = zf::Path::one(h914);
                      zf::S s918 = zf::kEmpty;
                      if (zf::has_depth_in(st, t915, 1, {1}, true)) {
                        const zf::Path p920 = zf::Path::cat(hp909, hp919);
                        const zf::Path p921 = zf::Path::cat(p920, K0);
                        const zf::Path p922 = zf::Path::cat(K1, p921);
                        s918 = zf::mat(st, zf::single(st, p922));
                      }
                      const zf::S r917 = s918;
                      acc916.add(r917);
                    }
                    s912 = acc916.done();
                  }
                  const zf::S r907 = zf::mat(st, zf::uni(zf::base(s908), zf::base(s912)));
                  acc906.add(r907);
                }
                s902 = acc906.done();
              }
              zf::S s923 = zf::kEmpty;
              if (zf::has_groups(st, t898)) {
                if (m847 == zf::kUnset) m847 = mk848();
                const zf::Path p925 = zf::Path::cat(hp886, hp924);
                const zf::Path p926 = zf::Path::cat(p925, K0);
                const zf::Path p927 = zf::Path::cat(K3, p926);
                s923 = zf::mat(st, zf::uni(zf::base(m847), zf::single(st, p927)));
              }
              const zf::S r900 = zf::mat(st, zf::union_of({s901, s902, s923}));
              acc899.add(r900);
            }
            s895 = acc899.done();
          }
          const zf::S r894 = s895;
          acc893.add(r894);
        }
        s889 = acc893.done();
      }
      const zf::S r856 = zf::mat(st, zf::uni(zf::base(s857), zf::base(s889)));
      acc855.add(r856);
    }
    s851 = acc855.done();
  }
  return zf::mat(st, zf::uni(zf::base(s818), zf::base(s851)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m957 = zf::kUnset;
  auto mk958 = [&]() -> zf::S {
    const zf::Path p959 = zf::Path::cat(K4, a0);
    const zf::S s960 = zf::mat(st, zf::uni(zf::base(L11), zf::single(st, p959)));
    return s960;
  };
  zf::S s928;
  {
    zf::Acc acc932(st);
    for (zf::Arcs it929(st, b0); it929.next();) {
      if (!(it929.label == 1)) continue;
      rt.tick();
      const zf::Label h930 = it929.label;
      const zf::S t931 = it929.target;
      const zf::S s934 = zf::has_depth_in(st, t931, 1, {1}, true) ? L8 : zf::kEmpty;
      zf::S s935;
      {
        zf::Acc acc939(st);
        for (zf::Arcs it936(st, t931); it936.next();) {
          if (it936.label == 1) continue;
          rt.tick();
          const zf::Label h937 = it936.label;
          const zf::S t938 = it936.target;
          const zf::Path hp942 = zf::Path::one(h937);
          zf::S s941 = zf::kEmpty;
          if (zf::has_depth_in(st, t938, 1, {1}, true)) {
            const zf::Path p943 = zf::Path::cat(hp942, K0);
            const zf::Path p944 = zf::Path::cat(K1, p943);
            s941 = zf::mat(st, zf::single(st, p944));
          }
          zf::S s945;
          {
            zf::Acc acc949(st);
            for (zf::Arcs it946(st, t938); it946.next();) {
              if (it946.label == 1) continue;
              rt.tick();
              const zf::Label h947 = it946.label;
              const zf::S t948 = it946.target;
              const zf::Path hp952 = zf::Path::one(h947);
              zf::S s951 = zf::kEmpty;
              if (zf::has_depth_in(st, t948, 1, {1}, true)) {
                const zf::Path p953 = zf::Path::cat(hp942, hp952);
                const zf::Path p954 = zf::Path::cat(p953, K0);
                const zf::Path p955 = zf::Path::cat(K1, p954);
                s951 = zf::mat(st, zf::single(st, p955));
              }
              const zf::S r950 = s951;
              acc949.add(r950);
            }
            s945 = acc949.done();
          }
          const zf::S r940 = zf::mat(st, zf::uni(zf::base(s941), zf::base(s945)));
          acc939.add(r940);
        }
        s935 = acc939.done();
      }
      zf::S s956 = zf::kEmpty;
      if (zf::has_groups(st, t931)) {
        if (m957 == zf::kUnset) m957 = mk958();
        s956 = zf::mat(st, zf::uni(zf::base(m957), zf::base(L10)));
      }
      const zf::S r933 = zf::mat(st, zf::union_of({s934, s935, s956}));
      acc932.add(r933);
    }
    s928 = acc932.done();
  }
  zf::S s961;
  {
    zf::Acc acc965(st);
    for (zf::Arcs it962(st, b0); it962.next();) {
      if (it962.label == 1) continue;
      rt.tick();
      const zf::Label h963 = it962.label;
      const zf::S t964 = it962.target;
      const zf::Path hp996 = zf::Path::one(h963);
      zf::S s967;
      {
        zf::Acc acc971(st);
        for (zf::Arcs it968(st, t964); it968.next();) {
          if (!(it968.label == 1)) continue;
          rt.tick();
          const zf::Label h969 = it968.label;
          const zf::S t970 = it968.target;
          const zf::S s973 = zf::has_depth_in(st, t970, 1, {1}, true) ? L8 : zf::kEmpty;
          zf::S s974;
          {
            zf::Acc acc978(st);
            for (zf::Arcs it975(st, t970); it975.next();) {
              if (it975.label == 1) continue;
              rt.tick();
              const zf::Label h976 = it975.label;
              const zf::S t977 = it975.target;
              const zf::Path hp981 = zf::Path::one(h976);
              zf::S s980 = zf::kEmpty;
              if (zf::has_depth_in(st, t977, 1, {1}, true)) {
                const zf::Path p982 = zf::Path::cat(hp981, K0);
                const zf::Path p983 = zf::Path::cat(K1, p982);
                s980 = zf::mat(st, zf::single(st, p983));
              }
              zf::S s984;
              {
                zf::Acc acc988(st);
                for (zf::Arcs it985(st, t977); it985.next();) {
                  if (it985.label == 1) continue;
                  rt.tick();
                  const zf::Label h986 = it985.label;
                  const zf::S t987 = it985.target;
                  const zf::Path hp991 = zf::Path::one(h986);
                  zf::S s990 = zf::kEmpty;
                  if (zf::has_depth_in(st, t987, 1, {1}, true)) {
                    const zf::Path p992 = zf::Path::cat(hp981, hp991);
                    const zf::Path p993 = zf::Path::cat(p992, K0);
                    const zf::Path p994 = zf::Path::cat(K1, p993);
                    s990 = zf::mat(st, zf::single(st, p994));
                  }
                  const zf::S r989 = s990;
                  acc988.add(r989);
                }
                s984 = acc988.done();
              }
              const zf::S r979 = zf::mat(st, zf::uni(zf::base(s980), zf::base(s984)));
              acc978.add(r979);
            }
            s974 = acc978.done();
          }
          zf::S s995 = zf::kEmpty;
          if (zf::has_groups(st, t970)) {
            if (m957 == zf::kUnset) m957 = mk958();
            const zf::Path p997 = zf::Path::cat(hp996, K0);
            const zf::Path p998 = zf::Path::cat(K3, p997);
            s995 = zf::mat(st, zf::uni(zf::base(m957), zf::single(st, p998)));
          }
          const zf::S r972 = zf::mat(st, zf::union_of({s973, s974, s995}));
          acc971.add(r972);
        }
        s967 = acc971.done();
      }
      zf::S s999;
      {
        zf::Acc acc1003(st);
        for (zf::Arcs it1000(st, t964); it1000.next();) {
          if (it1000.label == 1) continue;
          rt.tick();
          const zf::Label h1001 = it1000.label;
          const zf::S t1002 = it1000.target;
          const zf::Path hp1034 = zf::Path::one(h1001);
          zf::S s1005;
          {
            zf::Acc acc1009(st);
            for (zf::Arcs it1006(st, t1002); it1006.next();) {
              if (!(it1006.label == 1)) continue;
              rt.tick();
              const zf::Label h1007 = it1006.label;
              const zf::S t1008 = it1006.target;
              const zf::S s1011 = zf::has_depth_in(st, t1008, 1, {1}, true) ? L8 : zf::kEmpty;
              zf::S s1012;
              {
                zf::Acc acc1016(st);
                for (zf::Arcs it1013(st, t1008); it1013.next();) {
                  if (it1013.label == 1) continue;
                  rt.tick();
                  const zf::Label h1014 = it1013.label;
                  const zf::S t1015 = it1013.target;
                  const zf::Path hp1019 = zf::Path::one(h1014);
                  zf::S s1018 = zf::kEmpty;
                  if (zf::has_depth_in(st, t1015, 1, {1}, true)) {
                    const zf::Path p1020 = zf::Path::cat(hp1019, K0);
                    const zf::Path p1021 = zf::Path::cat(K1, p1020);
                    s1018 = zf::mat(st, zf::single(st, p1021));
                  }
                  zf::S s1022;
                  {
                    zf::Acc acc1026(st);
                    for (zf::Arcs it1023(st, t1015); it1023.next();) {
                      if (it1023.label == 1) continue;
                      rt.tick();
                      const zf::Label h1024 = it1023.label;
                      const zf::S t1025 = it1023.target;
                      const zf::Path hp1029 = zf::Path::one(h1024);
                      zf::S s1028 = zf::kEmpty;
                      if (zf::has_depth_in(st, t1025, 1, {1}, true)) {
                        const zf::Path p1030 = zf::Path::cat(hp1019, hp1029);
                        const zf::Path p1031 = zf::Path::cat(p1030, K0);
                        const zf::Path p1032 = zf::Path::cat(K1, p1031);
                        s1028 = zf::mat(st, zf::single(st, p1032));
                      }
                      const zf::S r1027 = s1028;
                      acc1026.add(r1027);
                    }
                    s1022 = acc1026.done();
                  }
                  const zf::S r1017 = zf::mat(st, zf::uni(zf::base(s1018), zf::base(s1022)));
                  acc1016.add(r1017);
                }
                s1012 = acc1016.done();
              }
              zf::S s1033 = zf::kEmpty;
              if (zf::has_groups(st, t1008)) {
                if (m957 == zf::kUnset) m957 = mk958();
                const zf::Path p1035 = zf::Path::cat(hp996, hp1034);
                const zf::Path p1036 = zf::Path::cat(p1035, K0);
                const zf::Path p1037 = zf::Path::cat(K3, p1036);
                s1033 = zf::mat(st, zf::uni(zf::base(m957), zf::single(st, p1037)));
              }
              const zf::S r1010 = zf::mat(st, zf::union_of({s1011, s1012, s1033}));
              acc1009.add(r1010);
            }
            s1005 = acc1009.done();
          }
          const zf::S r1004 = s1005;
          acc1003.add(r1004);
        }
        s999 = acc1003.done();
      }
      const zf::S r966 = zf::mat(st, zf::uni(zf::base(s967), zf::base(s999)));
      acc965.add(r966);
    }
    s961 = acc965.done();
  }
  return zf::mat(st, zf::uni(zf::base(s928), zf::base(s961)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m1067 = zf::kUnset;
  auto mk1068 = [&]() -> zf::S {
    const zf::Path p1069 = zf::Path::cat(K4, a0);
    const zf::S s1070 = zf::mat(st, zf::uni(zf::base(L12), zf::single(st, p1069)));
    return s1070;
  };
  zf::S s1038;
  {
    zf::Acc acc1042(st);
    for (zf::Arcs it1039(st, b0); it1039.next();) {
      if (!(it1039.label == 1)) continue;
      rt.tick();
      const zf::Label h1040 = it1039.label;
      const zf::S t1041 = it1039.target;
      const zf::S s1044 = zf::has_depth_in(st, t1041, 1, {1}, true) ? L8 : zf::kEmpty;
      zf::S s1045;
      {
        zf::Acc acc1049(st);
        for (zf::Arcs it1046(st, t1041); it1046.next();) {
          if (it1046.label == 1) continue;
          rt.tick();
          const zf::Label h1047 = it1046.label;
          const zf::S t1048 = it1046.target;
          const zf::Path hp1052 = zf::Path::one(h1047);
          zf::S s1051 = zf::kEmpty;
          if (zf::has_depth_in(st, t1048, 1, {1}, true)) {
            const zf::Path p1053 = zf::Path::cat(hp1052, K0);
            const zf::Path p1054 = zf::Path::cat(K1, p1053);
            s1051 = zf::mat(st, zf::single(st, p1054));
          }
          zf::S s1055;
          {
            zf::Acc acc1059(st);
            for (zf::Arcs it1056(st, t1048); it1056.next();) {
              if (it1056.label == 1) continue;
              rt.tick();
              const zf::Label h1057 = it1056.label;
              const zf::S t1058 = it1056.target;
              const zf::Path hp1062 = zf::Path::one(h1057);
              zf::S s1061 = zf::kEmpty;
              if (zf::has_depth_in(st, t1058, 1, {1}, true)) {
                const zf::Path p1063 = zf::Path::cat(hp1052, hp1062);
                const zf::Path p1064 = zf::Path::cat(p1063, K0);
                const zf::Path p1065 = zf::Path::cat(K1, p1064);
                s1061 = zf::mat(st, zf::single(st, p1065));
              }
              const zf::S r1060 = s1061;
              acc1059.add(r1060);
            }
            s1055 = acc1059.done();
          }
          const zf::S r1050 = zf::mat(st, zf::uni(zf::base(s1051), zf::base(s1055)));
          acc1049.add(r1050);
        }
        s1045 = acc1049.done();
      }
      zf::S s1066 = zf::kEmpty;
      if (zf::has_groups(st, t1041)) {
        if (m1067 == zf::kUnset) m1067 = mk1068();
        s1066 = zf::mat(st, zf::uni(zf::base(m1067), zf::base(L13)));
      }
      const zf::S r1043 = zf::mat(st, zf::union_of({s1044, s1045, s1066}));
      acc1042.add(r1043);
    }
    s1038 = acc1042.done();
  }
  zf::S s1071;
  {
    zf::Acc acc1075(st);
    for (zf::Arcs it1072(st, b0); it1072.next();) {
      if (it1072.label == 1) continue;
      rt.tick();
      const zf::Label h1073 = it1072.label;
      const zf::S t1074 = it1072.target;
      const zf::Path hp1106 = zf::Path::one(h1073);
      zf::S s1077;
      {
        zf::Acc acc1081(st);
        for (zf::Arcs it1078(st, t1074); it1078.next();) {
          if (!(it1078.label == 1)) continue;
          rt.tick();
          const zf::Label h1079 = it1078.label;
          const zf::S t1080 = it1078.target;
          const zf::S s1083 = zf::has_depth_in(st, t1080, 1, {1}, true) ? L8 : zf::kEmpty;
          zf::S s1084;
          {
            zf::Acc acc1088(st);
            for (zf::Arcs it1085(st, t1080); it1085.next();) {
              if (it1085.label == 1) continue;
              rt.tick();
              const zf::Label h1086 = it1085.label;
              const zf::S t1087 = it1085.target;
              const zf::Path hp1091 = zf::Path::one(h1086);
              zf::S s1090 = zf::kEmpty;
              if (zf::has_depth_in(st, t1087, 1, {1}, true)) {
                const zf::Path p1092 = zf::Path::cat(hp1091, K0);
                const zf::Path p1093 = zf::Path::cat(K1, p1092);
                s1090 = zf::mat(st, zf::single(st, p1093));
              }
              zf::S s1094;
              {
                zf::Acc acc1098(st);
                for (zf::Arcs it1095(st, t1087); it1095.next();) {
                  if (it1095.label == 1) continue;
                  rt.tick();
                  const zf::Label h1096 = it1095.label;
                  const zf::S t1097 = it1095.target;
                  const zf::Path hp1101 = zf::Path::one(h1096);
                  zf::S s1100 = zf::kEmpty;
                  if (zf::has_depth_in(st, t1097, 1, {1}, true)) {
                    const zf::Path p1102 = zf::Path::cat(hp1091, hp1101);
                    const zf::Path p1103 = zf::Path::cat(p1102, K0);
                    const zf::Path p1104 = zf::Path::cat(K1, p1103);
                    s1100 = zf::mat(st, zf::single(st, p1104));
                  }
                  const zf::S r1099 = s1100;
                  acc1098.add(r1099);
                }
                s1094 = acc1098.done();
              }
              const zf::S r1089 = zf::mat(st, zf::uni(zf::base(s1090), zf::base(s1094)));
              acc1088.add(r1089);
            }
            s1084 = acc1088.done();
          }
          zf::S s1105 = zf::kEmpty;
          if (zf::has_groups(st, t1080)) {
            if (m1067 == zf::kUnset) m1067 = mk1068();
            const zf::Path p1107 = zf::Path::cat(hp1106, K0);
            const zf::Path p1108 = zf::Path::cat(K2, p1107);
            s1105 = zf::mat(st, zf::uni(zf::base(m1067), zf::single(st, p1108)));
          }
          const zf::S r1082 = zf::mat(st, zf::union_of({s1083, s1084, s1105}));
          acc1081.add(r1082);
        }
        s1077 = acc1081.done();
      }
      zf::S s1109;
      {
        zf::Acc acc1113(st);
        for (zf::Arcs it1110(st, t1074); it1110.next();) {
          if (it1110.label == 1) continue;
          rt.tick();
          const zf::Label h1111 = it1110.label;
          const zf::S t1112 = it1110.target;
          const zf::Path hp1144 = zf::Path::one(h1111);
          zf::S s1115;
          {
            zf::Acc acc1119(st);
            for (zf::Arcs it1116(st, t1112); it1116.next();) {
              if (!(it1116.label == 1)) continue;
              rt.tick();
              const zf::Label h1117 = it1116.label;
              const zf::S t1118 = it1116.target;
              const zf::S s1121 = zf::has_depth_in(st, t1118, 1, {1}, true) ? L8 : zf::kEmpty;
              zf::S s1122;
              {
                zf::Acc acc1126(st);
                for (zf::Arcs it1123(st, t1118); it1123.next();) {
                  if (it1123.label == 1) continue;
                  rt.tick();
                  const zf::Label h1124 = it1123.label;
                  const zf::S t1125 = it1123.target;
                  const zf::Path hp1129 = zf::Path::one(h1124);
                  zf::S s1128 = zf::kEmpty;
                  if (zf::has_depth_in(st, t1125, 1, {1}, true)) {
                    const zf::Path p1130 = zf::Path::cat(hp1129, K0);
                    const zf::Path p1131 = zf::Path::cat(K1, p1130);
                    s1128 = zf::mat(st, zf::single(st, p1131));
                  }
                  zf::S s1132;
                  {
                    zf::Acc acc1136(st);
                    for (zf::Arcs it1133(st, t1125); it1133.next();) {
                      if (it1133.label == 1) continue;
                      rt.tick();
                      const zf::Label h1134 = it1133.label;
                      const zf::S t1135 = it1133.target;
                      const zf::Path hp1139 = zf::Path::one(h1134);
                      zf::S s1138 = zf::kEmpty;
                      if (zf::has_depth_in(st, t1135, 1, {1}, true)) {
                        const zf::Path p1140 = zf::Path::cat(hp1129, hp1139);
                        const zf::Path p1141 = zf::Path::cat(p1140, K0);
                        const zf::Path p1142 = zf::Path::cat(K1, p1141);
                        s1138 = zf::mat(st, zf::single(st, p1142));
                      }
                      const zf::S r1137 = s1138;
                      acc1136.add(r1137);
                    }
                    s1132 = acc1136.done();
                  }
                  const zf::S r1127 = zf::mat(st, zf::uni(zf::base(s1128), zf::base(s1132)));
                  acc1126.add(r1127);
                }
                s1122 = acc1126.done();
              }
              zf::S s1143 = zf::kEmpty;
              if (zf::has_groups(st, t1118)) {
                if (m1067 == zf::kUnset) m1067 = mk1068();
                const zf::Path p1145 = zf::Path::cat(hp1106, hp1144);
                const zf::Path p1146 = zf::Path::cat(p1145, K0);
                const zf::Path p1147 = zf::Path::cat(K2, p1146);
                s1143 = zf::mat(st, zf::uni(zf::base(m1067), zf::single(st, p1147)));
              }
              const zf::S r1120 = zf::mat(st, zf::union_of({s1121, s1122, s1143}));
              acc1119.add(r1120);
            }
            s1115 = acc1119.done();
          }
          const zf::S r1114 = s1115;
          acc1113.add(r1114);
        }
        s1109 = acc1113.done();
      }
      const zf::S r1076 = zf::mat(st, zf::uni(zf::base(s1077), zf::base(s1109)));
      acc1075.add(r1076);
    }
    s1071 = acc1075.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1038), zf::base(s1071)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S m1177 = zf::kUnset;
  auto mk1178 = [&]() -> zf::S {
    const zf::Path p1179 = zf::Path::cat(K4, a0);
    const zf::S s1180 = zf::mat(st, zf::uni(zf::base(L14), zf::single(st, p1179)));
    return s1180;
  };
  zf::S s1148;
  {
    zf::Acc acc1152(st);
    for (zf::Arcs it1149(st, b0); it1149.next();) {
      if (!(it1149.label == 1)) continue;
      rt.tick();
      const zf::Label h1150 = it1149.label;
      const zf::S t1151 = it1149.target;
      const zf::S s1154 = zf::has_depth_in(st, t1151, 1, {1}, true) ? L10 : zf::kEmpty;
      zf::S s1155;
      {
        zf::Acc acc1159(st);
        for (zf::Arcs it1156(st, t1151); it1156.next();) {
          if (it1156.label == 1) continue;
          rt.tick();
          const zf::Label h1157 = it1156.label;
          const zf::S t1158 = it1156.target;
          const zf::Path hp1162 = zf::Path::one(h1157);
          zf::S s1161 = zf::kEmpty;
          if (zf::has_depth_in(st, t1158, 1, {1}, true)) {
            const zf::Path p1163 = zf::Path::cat(hp1162, K0);
            const zf::Path p1164 = zf::Path::cat(K3, p1163);
            s1161 = zf::mat(st, zf::single(st, p1164));
          }
          zf::S s1165;
          {
            zf::Acc acc1169(st);
            for (zf::Arcs it1166(st, t1158); it1166.next();) {
              if (it1166.label == 1) continue;
              rt.tick();
              const zf::Label h1167 = it1166.label;
              const zf::S t1168 = it1166.target;
              const zf::Path hp1172 = zf::Path::one(h1167);
              zf::S s1171 = zf::kEmpty;
              if (zf::has_depth_in(st, t1168, 1, {1}, true)) {
                const zf::Path p1173 = zf::Path::cat(hp1162, hp1172);
                const zf::Path p1174 = zf::Path::cat(p1173, K0);
                const zf::Path p1175 = zf::Path::cat(K3, p1174);
                s1171 = zf::mat(st, zf::single(st, p1175));
              }
              const zf::S r1170 = s1171;
              acc1169.add(r1170);
            }
            s1165 = acc1169.done();
          }
          const zf::S r1160 = zf::mat(st, zf::uni(zf::base(s1161), zf::base(s1165)));
          acc1159.add(r1160);
        }
        s1155 = acc1159.done();
      }
      zf::S s1176 = zf::kEmpty;
      if (zf::has_groups(st, t1151)) {
        if (m1177 == zf::kUnset) m1177 = mk1178();
        s1176 = zf::mat(st, zf::uni(zf::base(m1177), zf::base(L13)));
      }
      const zf::S r1153 = zf::mat(st, zf::union_of({s1154, s1155, s1176}));
      acc1152.add(r1153);
    }
    s1148 = acc1152.done();
  }
  zf::S s1181;
  {
    zf::Acc acc1185(st);
    for (zf::Arcs it1182(st, b0); it1182.next();) {
      if (it1182.label == 1) continue;
      rt.tick();
      const zf::Label h1183 = it1182.label;
      const zf::S t1184 = it1182.target;
      const zf::Path hp1216 = zf::Path::one(h1183);
      zf::S s1187;
      {
        zf::Acc acc1191(st);
        for (zf::Arcs it1188(st, t1184); it1188.next();) {
          if (!(it1188.label == 1)) continue;
          rt.tick();
          const zf::Label h1189 = it1188.label;
          const zf::S t1190 = it1188.target;
          const zf::S s1193 = zf::has_depth_in(st, t1190, 1, {1}, true) ? L10 : zf::kEmpty;
          zf::S s1194;
          {
            zf::Acc acc1198(st);
            for (zf::Arcs it1195(st, t1190); it1195.next();) {
              if (it1195.label == 1) continue;
              rt.tick();
              const zf::Label h1196 = it1195.label;
              const zf::S t1197 = it1195.target;
              const zf::Path hp1201 = zf::Path::one(h1196);
              zf::S s1200 = zf::kEmpty;
              if (zf::has_depth_in(st, t1197, 1, {1}, true)) {
                const zf::Path p1202 = zf::Path::cat(hp1201, K0);
                const zf::Path p1203 = zf::Path::cat(K3, p1202);
                s1200 = zf::mat(st, zf::single(st, p1203));
              }
              zf::S s1204;
              {
                zf::Acc acc1208(st);
                for (zf::Arcs it1205(st, t1197); it1205.next();) {
                  if (it1205.label == 1) continue;
                  rt.tick();
                  const zf::Label h1206 = it1205.label;
                  const zf::S t1207 = it1205.target;
                  const zf::Path hp1211 = zf::Path::one(h1206);
                  zf::S s1210 = zf::kEmpty;
                  if (zf::has_depth_in(st, t1207, 1, {1}, true)) {
                    const zf::Path p1212 = zf::Path::cat(hp1201, hp1211);
                    const zf::Path p1213 = zf::Path::cat(p1212, K0);
                    const zf::Path p1214 = zf::Path::cat(K3, p1213);
                    s1210 = zf::mat(st, zf::single(st, p1214));
                  }
                  const zf::S r1209 = s1210;
                  acc1208.add(r1209);
                }
                s1204 = acc1208.done();
              }
              const zf::S r1199 = zf::mat(st, zf::uni(zf::base(s1200), zf::base(s1204)));
              acc1198.add(r1199);
            }
            s1194 = acc1198.done();
          }
          zf::S s1215 = zf::kEmpty;
          if (zf::has_groups(st, t1190)) {
            if (m1177 == zf::kUnset) m1177 = mk1178();
            const zf::Path p1217 = zf::Path::cat(hp1216, K0);
            const zf::Path p1218 = zf::Path::cat(K2, p1217);
            s1215 = zf::mat(st, zf::uni(zf::base(m1177), zf::single(st, p1218)));
          }
          const zf::S r1192 = zf::mat(st, zf::union_of({s1193, s1194, s1215}));
          acc1191.add(r1192);
        }
        s1187 = acc1191.done();
      }
      zf::S s1219;
      {
        zf::Acc acc1223(st);
        for (zf::Arcs it1220(st, t1184); it1220.next();) {
          if (it1220.label == 1) continue;
          rt.tick();
          const zf::Label h1221 = it1220.label;
          const zf::S t1222 = it1220.target;
          const zf::Path hp1254 = zf::Path::one(h1221);
          zf::S s1225;
          {
            zf::Acc acc1229(st);
            for (zf::Arcs it1226(st, t1222); it1226.next();) {
              if (!(it1226.label == 1)) continue;
              rt.tick();
              const zf::Label h1227 = it1226.label;
              const zf::S t1228 = it1226.target;
              const zf::S s1231 = zf::has_depth_in(st, t1228, 1, {1}, true) ? L10 : zf::kEmpty;
              zf::S s1232;
              {
                zf::Acc acc1236(st);
                for (zf::Arcs it1233(st, t1228); it1233.next();) {
                  if (it1233.label == 1) continue;
                  rt.tick();
                  const zf::Label h1234 = it1233.label;
                  const zf::S t1235 = it1233.target;
                  const zf::Path hp1239 = zf::Path::one(h1234);
                  zf::S s1238 = zf::kEmpty;
                  if (zf::has_depth_in(st, t1235, 1, {1}, true)) {
                    const zf::Path p1240 = zf::Path::cat(hp1239, K0);
                    const zf::Path p1241 = zf::Path::cat(K3, p1240);
                    s1238 = zf::mat(st, zf::single(st, p1241));
                  }
                  zf::S s1242;
                  {
                    zf::Acc acc1246(st);
                    for (zf::Arcs it1243(st, t1235); it1243.next();) {
                      if (it1243.label == 1) continue;
                      rt.tick();
                      const zf::Label h1244 = it1243.label;
                      const zf::S t1245 = it1243.target;
                      const zf::Path hp1249 = zf::Path::one(h1244);
                      zf::S s1248 = zf::kEmpty;
                      if (zf::has_depth_in(st, t1245, 1, {1}, true)) {
                        const zf::Path p1250 = zf::Path::cat(hp1239, hp1249);
                        const zf::Path p1251 = zf::Path::cat(p1250, K0);
                        const zf::Path p1252 = zf::Path::cat(K3, p1251);
                        s1248 = zf::mat(st, zf::single(st, p1252));
                      }
                      const zf::S r1247 = s1248;
                      acc1246.add(r1247);
                    }
                    s1242 = acc1246.done();
                  }
                  const zf::S r1237 = zf::mat(st, zf::uni(zf::base(s1238), zf::base(s1242)));
                  acc1236.add(r1237);
                }
                s1232 = acc1236.done();
              }
              zf::S s1253 = zf::kEmpty;
              if (zf::has_groups(st, t1228)) {
                if (m1177 == zf::kUnset) m1177 = mk1178();
                const zf::Path p1255 = zf::Path::cat(hp1216, hp1254);
                const zf::Path p1256 = zf::Path::cat(p1255, K0);
                const zf::Path p1257 = zf::Path::cat(K2, p1256);
                s1253 = zf::mat(st, zf::uni(zf::base(m1177), zf::single(st, p1257)));
              }
              const zf::S r1230 = zf::mat(st, zf::union_of({s1231, s1232, s1253}));
              acc1229.add(r1230);
            }
            s1225 = acc1229.done();
          }
          const zf::S r1224 = s1225;
          acc1223.add(r1224);
        }
        s1219 = acc1223.done();
      }
      const zf::S r1186 = zf::mat(st, zf::uni(zf::base(s1187), zf::base(s1219)));
      acc1185.add(r1186);
    }
    s1181 = acc1185.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1148), zf::base(s1181)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1258;
  {
    zf::Acc acc1262(st);
    for (zf::Arcs it1259(st, b1); it1259.next();) {
      rt.tick();
      const zf::Label h1260 = it1259.label;
      const zf::S t1261 = it1259.target;
      const zf::S s1264 = st.unwrap(t1261, a0);
      const zf::S r1263 = zf::mat(st, zf::wrap(zf::base(s1264), K0));
      acc1262.add(r1263);
    }
    s1258 = acc1262.done();
  }
  zf::S s1265;
  {
    zf::Acc acc1269(st);
    for (zf::Arcs it1266(st, b2); it1266.next();) {
      rt.tick();
      const zf::Label h1267 = it1266.label;
      const zf::S t1268 = it1266.target;
      const zf::Path hp1278 = zf::Path::one(h1267);
      zf::S s1271;
      {
        zf::Acc acc1275(st);
        for (zf::Arcs it1272(st, t1268); it1272.next();) {
          if (!(it1272.label == 1)) continue;
          rt.tick();
          const zf::Label h1273 = it1272.label;
          const zf::S t1274 = it1272.target;
          const zf::S s1277 = st.unwrap(t1274, a0);
          const zf::Path p1279 = zf::Path::cat(hp1278, K0);
          const zf::S r1276 = zf::mat(st, zf::wrap(zf::base(s1277), p1279));
          acc1275.add(r1276);
        }
        s1271 = acc1275.done();
      }
      zf::S s1280;
      {
        zf::Acc acc1284(st);
        for (zf::Arcs it1281(st, t1268); it1281.next();) {
          if (it1281.label == 1) continue;
          rt.tick();
          const zf::Label h1282 = it1281.label;
          const zf::S t1283 = it1281.target;
          const zf::Path hp1293 = zf::Path::one(h1282);
          zf::S s1286;
          {
            zf::Acc acc1290(st);
            for (zf::Arcs it1287(st, t1283); it1287.next();) {
              if (!(it1287.label == 1)) continue;
              rt.tick();
              const zf::Label h1288 = it1287.label;
              const zf::S t1289 = it1287.target;
              const zf::S s1292 = st.unwrap(t1289, a0);
              const zf::Path p1294 = zf::Path::cat(hp1278, hp1293);
              const zf::Path p1295 = zf::Path::cat(p1294, K0);
              const zf::S r1291 = zf::mat(st, zf::wrap(zf::base(s1292), p1295));
              acc1290.add(r1291);
            }
            s1286 = acc1290.done();
          }
          const zf::S r1285 = s1286;
          acc1284.add(r1285);
        }
        s1280 = acc1284.done();
      }
      const zf::S r1270 = zf::mat(st, zf::uni(zf::base(s1271), zf::base(s1280)));
      acc1269.add(r1270);
    }
    s1265 = acc1269.done();
  }
  return zf::mat(st, zf::cat(zf::uni(zf::base(s1258), zf::base(s1265)), b0));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p1297 = zf::Path::cat(a1, a0);
  const zf::Path p1298 = zf::Path::cat(p1297, a1);
  const zf::S s1299 = st.unwrap(b1, p1298);
  zf::S s1296;
  {
    zf::Acc acc1303(st);
    for (zf::Arcs it1300(st, s1299); it1300.next();) {
      if (!(it1300.label == 1)) continue;
      rt.tick();
      const zf::Label h1301 = it1300.label;
      const zf::S t1302 = it1300.target;
      const zf::S r1304 = zf::kEmpty;
      acc1303.add(r1304);
    }
    s1296 = acc1303.done();
  }
  zf::S m1315 = zf::kUnset;
  auto mk1316 = [&]() -> zf::S {
    const zf::S s1317 = st.unwrap(b0, K2);
    const zf::S s1318 = st.unwrap(b0, K3);
    const zf::S s1319 = st.unwrap(b0, K1);
    const zf::S s1320 = zf::mat(st, zf::cat(zf::cat(zf::base(s1317), s1318), s1319));
    return s1320;
  };
  zf::S m1321 = zf::kUnset;
  auto mk1322 = [&]() -> zf::S {
    const zf::S s1323 = st.unwrap(b0, K4);
    const zf::S s1324 = st.unwrap(b0, K3);
    const zf::S s1325 = st.unwrap(b0, K1);
    const zf::S s1326 = zf::mat(st, zf::cat(zf::cat(zf::base(s1323), s1324), s1325));
    return s1326;
  };
  zf::S m1327 = zf::kUnset;
  auto mk1328 = [&]() -> zf::S {
    const zf::S s1329 = st.unwrap(b0, K4);
    const zf::S s1330 = st.unwrap(b0, K2);
    const zf::S s1331 = zf::mat(st, zf::cat(zf::base(s1329), s1330));
    const zf::S s1332 = st.unwrap(b0, K1);
    const zf::S s1333 = zf::mat(st, zf::cat(zf::base(s1331), s1332));
    return s1333;
  };
  zf::S m1334 = zf::kUnset;
  auto mk1335 = [&]() -> zf::S {
    const zf::S s1336 = st.unwrap(b0, K4);
    const zf::S s1337 = st.unwrap(b0, K2);
    const zf::S s1338 = zf::mat(st, zf::cat(zf::base(s1336), s1337));
    const zf::S s1339 = st.unwrap(b0, K3);
    const zf::S s1340 = zf::mat(st, zf::cat(zf::base(s1338), s1339));
    return s1340;
  };
  zf::S s1305;
  {
    zf::Acc acc1309(st);
    for (zf::Arcs it1306(st, s1299); it1306.next();) {
      if (it1306.label == 1) continue;
      rt.tick();
      const zf::Label h1307 = it1306.label;
      const zf::S t1308 = it1306.target;
      const zf::Path hp1312 = zf::Path::one(h1307);
      zf::S s1311 = zf::kEmpty;
      if (zf::has_depth_in(st, t1308, 1, {1}, true)) {
        const zf::Path p1313 = zf::Path::cat(hp1312, K0);
        const zf::S s1314 = zf::mat(st, zf::single(st, p1313));
        if (m1315 == zf::kUnset) m1315 = mk1316();
        if (m1321 == zf::kUnset) m1321 = mk1322();
        if (m1327 == zf::kUnset) m1327 = mk1328();
        if (m1334 == zf::kUnset) m1334 = mk1335();
        s1311 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s1314), zf::base(L4)), m1315)), zf::mat(st, zf::cat(zf::inter(zf::base(s1314), zf::base(L5)), m1321)), zf::mat(st, zf::cat(zf::inter(zf::base(s1314), zf::base(L6)), m1327)), zf::mat(st, zf::cat(zf::inter(zf::base(s1314), zf::base(L7)), m1334))}));
      }
      zf::S s1341;
      {
        zf::Acc acc1345(st);
        for (zf::Arcs it1342(st, t1308); it1342.next();) {
          if (it1342.label == 1) continue;
          rt.tick();
          const zf::Label h1343 = it1342.label;
          const zf::S t1344 = it1342.target;
          const zf::Path hp1348 = zf::Path::one(h1343);
          zf::S s1347 = zf::kEmpty;
          if (zf::has_depth_in(st, t1344, 1, {1}, true)) {
            const zf::Path p1349 = zf::Path::cat(hp1312, hp1348);
            const zf::Path p1350 = zf::Path::cat(p1349, K0);
            const zf::S s1351 = zf::mat(st, zf::single(st, p1350));
            if (m1315 == zf::kUnset) m1315 = mk1316();
            if (m1321 == zf::kUnset) m1321 = mk1322();
            if (m1327 == zf::kUnset) m1327 = mk1328();
            if (m1334 == zf::kUnset) m1334 = mk1335();
            s1347 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s1351), zf::base(L4)), m1315)), zf::mat(st, zf::cat(zf::inter(zf::base(s1351), zf::base(L5)), m1321)), zf::mat(st, zf::cat(zf::inter(zf::base(s1351), zf::base(L6)), m1327)), zf::mat(st, zf::cat(zf::inter(zf::base(s1351), zf::base(L7)), m1334))}));
          }
          const zf::S r1346 = s1347;
          acc1345.add(r1346);
        }
        s1341 = acc1345.done();
      }
      const zf::S r1310 = zf::mat(st, zf::uni(zf::base(s1311), zf::base(s1341)));
      acc1309.add(r1310);
    }
    s1305 = acc1309.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1296), zf::base(s1305)));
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
        const zf::Path hp31 = zf::Path::one(h21);
        zf::S s25;
        {
          zf::Acc acc29(st);
          for (zf::Arcs it26(st, t22); it26.next();) {
            if (!(it26.label == 1)) continue;
            rt.tick();
            const zf::Label h27 = it26.label;
            const zf::S t28 = it26.target;
            const zf::Path p32 = zf::Path::cat(hp31, K0);
            const zf::S s33 = r0(rt, p32, t28);
            const zf::S r30 = s33;
            acc29.add(r30);
          }
          s25 = acc29.done();
        }
        zf::S s34;
        {
          zf::Acc acc38(st);
          for (zf::Arcs it35(st, t22); it35.next();) {
            if (it35.label == 1) continue;
            rt.tick();
            const zf::Label h36 = it35.label;
            const zf::S t37 = it35.target;
            const zf::Path hp46 = zf::Path::one(h36);
            zf::S s40;
            {
              zf::Acc acc44(st);
              for (zf::Arcs it41(st, t37); it41.next();) {
                if (!(it41.label == 1)) continue;
                rt.tick();
                const zf::Label h42 = it41.label;
                const zf::S t43 = it41.target;
                const zf::Path p47 = zf::Path::cat(hp31, hp46);
                const zf::Path p48 = zf::Path::cat(p47, K0);
                const zf::S s49 = r0(rt, p48, t43);
                const zf::S r45 = s49;
                acc44.add(r45);
              }
              s40 = acc44.done();
            }
            const zf::S r39 = s40;
            acc38.add(r39);
          }
          s34 = acc38.done();
        }
        const zf::S r24 = zf::mat(st, zf::uni(zf::base(s25), zf::base(s34)));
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
              const zf::S s50 = r1(rt, K0, K0, t14, m17);
              const zf::S r16 = s50;
              acc15.add(r16);
            }
            s11 = acc15.done();
          }
          zf::S s51;
          {
            zf::Acc acc55(st);
            for (zf::Arcs it52(st, t8); it52.next();) {
              if (it52.label == 1) continue;
              rt.tick();
              const zf::Label h53 = it52.label;
              const zf::S t54 = it52.target;
              const zf::Path hp63 = zf::Path::one(h53);
              zf::S s57;
              {
                zf::Acc acc61(st);
                for (zf::Arcs it58(st, t54); it58.next();) {
                  if (!(it58.label == 1)) continue;
                  rt.tick();
                  const zf::Label h59 = it58.label;
                  const zf::S t60 = it58.target;
                  const zf::Path p64 = zf::Path::cat(hp63, K0);
                  if (m17 == zf::kUnset) m17 = mk18();
                  const zf::S s65 = r1(rt, p64, K0, t60, m17);
                  const zf::S r62 = s65;
                  acc61.add(r62);
                }
                s57 = acc61.done();
              }
              zf::S s66;
              {
                zf::Acc acc70(st);
                for (zf::Arcs it67(st, t54); it67.next();) {
                  if (it67.label == 1) continue;
                  rt.tick();
                  const zf::Label h68 = it67.label;
                  const zf::S t69 = it67.target;
                  const zf::Path hp78 = zf::Path::one(h68);
                  zf::S s72;
                  {
                    zf::Acc acc76(st);
                    for (zf::Arcs it73(st, t69); it73.next();) {
                      if (!(it73.label == 1)) continue;
                      rt.tick();
                      const zf::Label h74 = it73.label;
                      const zf::S t75 = it73.target;
                      const zf::Path p79 = zf::Path::cat(hp63, hp78);
                      const zf::Path p80 = zf::Path::cat(p79, K0);
                      if (m17 == zf::kUnset) m17 = mk18();
                      const zf::S s81 = r1(rt, p80, K0, t75, m17);
                      const zf::S r77 = s81;
                      acc76.add(r77);
                    }
                    s72 = acc76.done();
                  }
                  const zf::S r71 = s72;
                  acc70.add(r71);
                }
                s66 = acc70.done();
              }
              const zf::S r56 = zf::mat(st, zf::uni(zf::base(s57), zf::base(s66)));
              acc55.add(r56);
            }
            s51 = acc55.done();
          }
          const zf::S r10 = zf::mat(st, zf::uni(zf::base(s11), zf::base(s51)));
          acc9.add(r10);
        }
        s5 = acc9.done();
      }
      zf::S s82;
      {
        zf::Acc acc86(st);
        for (zf::Arcs it83(st, delta3); it83.next();) {
          if (it83.label == 1) continue;
          rt.tick();
          const zf::Label h84 = it83.label;
          const zf::S t85 = it83.target;
          const zf::Path hp100 = zf::Path::one(h84);
          zf::S s88;
          {
            zf::Acc acc92(st);
            for (zf::Arcs it89(st, t85); it89.next();) {
              if (!(it89.label == 1)) continue;
              rt.tick();
              const zf::Label h90 = it89.label;
              const zf::S t91 = it89.target;
              const zf::Path p101 = zf::Path::cat(hp100, K0);
              zf::S s94;
              {
                zf::Acc acc98(st);
                for (zf::Arcs it95(st, t91); it95.next();) {
                  if (!(it95.label == 1)) continue;
                  rt.tick();
                  const zf::Label h96 = it95.label;
                  const zf::S t97 = it95.target;
                  if (m17 == zf::kUnset) m17 = mk18();
                  const zf::S s102 = r1(rt, K0, p101, t97, m17);
                  const zf::S r99 = s102;
                  acc98.add(r99);
                }
                s94 = acc98.done();
              }
              zf::S s103;
              {
                zf::Acc acc107(st);
                for (zf::Arcs it104(st, t91); it104.next();) {
                  if (it104.label == 1) continue;
                  rt.tick();
                  const zf::Label h105 = it104.label;
                  const zf::S t106 = it104.target;
                  const zf::Path hp115 = zf::Path::one(h105);
                  zf::S s109;
                  {
                    zf::Acc acc113(st);
                    for (zf::Arcs it110(st, t106); it110.next();) {
                      if (!(it110.label == 1)) continue;
                      rt.tick();
                      const zf::Label h111 = it110.label;
                      const zf::S t112 = it110.target;
                      const zf::Path p116 = zf::Path::cat(hp115, K0);
                      if (m17 == zf::kUnset) m17 = mk18();
                      const zf::S s117 = r1(rt, p116, p101, t112, m17);
                      const zf::S r114 = s117;
                      acc113.add(r114);
                    }
                    s109 = acc113.done();
                  }
                  zf::S s118;
                  {
                    zf::Acc acc122(st);
                    for (zf::Arcs it119(st, t106); it119.next();) {
                      if (it119.label == 1) continue;
                      rt.tick();
                      const zf::Label h120 = it119.label;
                      const zf::S t121 = it119.target;
                      const zf::Path hp130 = zf::Path::one(h120);
                      zf::S s124;
                      {
                        zf::Acc acc128(st);
                        for (zf::Arcs it125(st, t121); it125.next();) {
                          if (!(it125.label == 1)) continue;
                          rt.tick();
                          const zf::Label h126 = it125.label;
                          const zf::S t127 = it125.target;
                          const zf::Path p131 = zf::Path::cat(hp115, hp130);
                          const zf::Path p132 = zf::Path::cat(p131, K0);
                          if (m17 == zf::kUnset) m17 = mk18();
                          const zf::S s133 = r1(rt, p132, p101, t127, m17);
                          const zf::S r129 = s133;
                          acc128.add(r129);
                        }
                        s124 = acc128.done();
                      }
                      const zf::S r123 = s124;
                      acc122.add(r123);
                    }
                    s118 = acc122.done();
                  }
                  const zf::S r108 = zf::mat(st, zf::uni(zf::base(s109), zf::base(s118)));
                  acc107.add(r108);
                }
                s103 = acc107.done();
              }
              const zf::S r93 = zf::mat(st, zf::uni(zf::base(s94), zf::base(s103)));
              acc92.add(r93);
            }
            s88 = acc92.done();
          }
          zf::S s134;
          {
            zf::Acc acc138(st);
            for (zf::Arcs it135(st, t85); it135.next();) {
              if (it135.label == 1) continue;
              rt.tick();
              const zf::Label h136 = it135.label;
              const zf::S t137 = it135.target;
              const zf::Path hp152 = zf::Path::one(h136);
              zf::S s140;
              {
                zf::Acc acc144(st);
                for (zf::Arcs it141(st, t137); it141.next();) {
                  if (!(it141.label == 1)) continue;
                  rt.tick();
                  const zf::Label h142 = it141.label;
                  const zf::S t143 = it141.target;
                  const zf::Path p153 = zf::Path::cat(hp100, hp152);
                  const zf::Path p154 = zf::Path::cat(p153, K0);
                  zf::S s146;
                  {
                    zf::Acc acc150(st);
                    for (zf::Arcs it147(st, t143); it147.next();) {
                      if (!(it147.label == 1)) continue;
                      rt.tick();
                      const zf::Label h148 = it147.label;
                      const zf::S t149 = it147.target;
                      if (m17 == zf::kUnset) m17 = mk18();
                      const zf::S s155 = r1(rt, K0, p154, t149, m17);
                      const zf::S r151 = s155;
                      acc150.add(r151);
                    }
                    s146 = acc150.done();
                  }
                  zf::S s156;
                  {
                    zf::Acc acc160(st);
                    for (zf::Arcs it157(st, t143); it157.next();) {
                      if (it157.label == 1) continue;
                      rt.tick();
                      const zf::Label h158 = it157.label;
                      const zf::S t159 = it157.target;
                      const zf::Path hp168 = zf::Path::one(h158);
                      zf::S s162;
                      {
                        zf::Acc acc166(st);
                        for (zf::Arcs it163(st, t159); it163.next();) {
                          if (!(it163.label == 1)) continue;
                          rt.tick();
                          const zf::Label h164 = it163.label;
                          const zf::S t165 = it163.target;
                          const zf::Path p169 = zf::Path::cat(hp168, K0);
                          if (m17 == zf::kUnset) m17 = mk18();
                          const zf::S s170 = r1(rt, p169, p154, t165, m17);
                          const zf::S r167 = s170;
                          acc166.add(r167);
                        }
                        s162 = acc166.done();
                      }
                      zf::S s171;
                      {
                        zf::Acc acc175(st);
                        for (zf::Arcs it172(st, t159); it172.next();) {
                          if (it172.label == 1) continue;
                          rt.tick();
                          const zf::Label h173 = it172.label;
                          const zf::S t174 = it172.target;
                          const zf::Path hp183 = zf::Path::one(h173);
                          zf::S s177;
                          {
                            zf::Acc acc181(st);
                            for (zf::Arcs it178(st, t174); it178.next();) {
                              if (!(it178.label == 1)) continue;
                              rt.tick();
                              const zf::Label h179 = it178.label;
                              const zf::S t180 = it178.target;
                              const zf::Path p184 = zf::Path::cat(hp168, hp183);
                              const zf::Path p185 = zf::Path::cat(p184, K0);
                              if (m17 == zf::kUnset) m17 = mk18();
                              const zf::S s186 = r1(rt, p185, p154, t180, m17);
                              const zf::S r182 = s186;
                              acc181.add(r182);
                            }
                            s177 = acc181.done();
                          }
                          const zf::S r176 = s177;
                          acc175.add(r176);
                        }
                        s171 = acc175.done();
                      }
                      const zf::S r161 = zf::mat(st, zf::uni(zf::base(s162), zf::base(s171)));
                      acc160.add(r161);
                    }
                    s156 = acc160.done();
                  }
                  const zf::S r145 = zf::mat(st, zf::uni(zf::base(s146), zf::base(s156)));
                  acc144.add(r145);
                }
                s140 = acc144.done();
              }
              const zf::S r139 = s140;
              acc138.add(r139);
            }
            s134 = acc138.done();
          }
          const zf::S r87 = zf::mat(st, zf::uni(zf::base(s88), zf::base(s134)));
          acc86.add(r87);
        }
        s82 = acc86.done();
      }
      const zf::S step4 = zf::mat(st, zf::union_of({delta3, s5, s82}));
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
  {"d48a47d49344123ec820", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
