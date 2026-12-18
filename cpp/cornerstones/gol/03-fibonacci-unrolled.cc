// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 57978628cc16bf136a22
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{2, 2};
static const zf::Path K1{1, 1};
static const zf::Path K2{1, 2, 1, 1, 2, 2};
static const zf::Path K3{1, 2, 1, 2, 2};
static const zf::Path K4{1, 2, 2};
static const zf::Path K5{2, 1};
static const zf::Path K6{1, 1, 2, 2};
static const zf::Path K7{2, 1, 2, 2};
static const zf::Path K8{1, 2, 1};
static const zf::Path K9{1};
static const zf::Label L0d[] = {1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2};
static const uint32_t L0e[] = {11, 21, 30, 38, 46, 55};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2};
static const uint32_t L1e[] = {12, 22, 30, 40, 46, 56, 64};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2};
static const uint32_t L2e[] = {10, 21, 30, 38, 46, 55};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2};
static const uint32_t L3e[] = {5, 8, 13};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 2, 2};
static const uint32_t L4e[] = {3};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {0};
static const uint32_t L5e[] = {0};
static zf::S L5 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s256;
  {
    zf::Acc acc260(st);
    for (zf::Arcs it257(st, b0); it257.next();) {
      if (!(it257.label == 1)) continue;
      rt.tick();
      const zf::Label h258 = it257.label;
      const zf::S t259 = it257.target;
      zf::S s262;
      {
        zf::Acc acc266(st);
        for (zf::Arcs it263(st, t259); it263.next();) {
          if (!(it263.label == 1)) continue;
          rt.tick();
          const zf::Label h264 = it263.label;
          const zf::S t265 = it263.target;
          zf::S s268;
          {
            zf::Acc acc272(st);
            for (zf::Arcs it269(st, t265); it269.next();) {
              if (!(it269.label == 2)) continue;
              rt.tick();
              const zf::Label h270 = it269.label;
              const zf::S t271 = it269.target;
              zf::S s274;
              {
                zf::Acc acc278(st);
                for (zf::Arcs it275(st, t271); it275.next();) {
                  if (!(it275.label == 2)) continue;
                  rt.tick();
                  const zf::Label h276 = it275.label;
                  const zf::S t277 = it275.target;
                  const zf::Path p280 = zf::Path::cat(a0, K6);
                  const zf::S s281 = r1(rt, p280, t277, b1);
                  const zf::S r279 = s281;
                  acc278.add(r279);
                }
                s274 = acc278.done();
              }
              const zf::S r273 = s274;
              acc272.add(r273);
            }
            s268 = acc272.done();
          }
          const zf::S r267 = s268;
          acc266.add(r267);
        }
        s262 = acc266.done();
      }
      zf::S s282;
      {
        zf::Acc acc286(st);
        for (zf::Arcs it283(st, t259); it283.next();) {
          if (!(it283.label == 2)) continue;
          rt.tick();
          const zf::Label h284 = it283.label;
          const zf::S t285 = it283.target;
          zf::S s288;
          {
            zf::Acc acc292(st);
            for (zf::Arcs it289(st, t285); it289.next();) {
              if (!(it289.label == 2)) continue;
              rt.tick();
              const zf::Label h290 = it289.label;
              const zf::S t291 = it289.target;
              const zf::Path p294 = zf::Path::cat(a0, K4);
              const zf::S s295 = r1(rt, p294, t291, b1);
              const zf::S r293 = s295;
              acc292.add(r293);
            }
            s288 = acc292.done();
          }
          const zf::S r287 = s288;
          acc286.add(r287);
        }
        s282 = acc286.done();
      }
      const zf::S r261 = zf::mat(st, zf::uni(zf::base(s262), zf::base(s282)));
      acc260.add(r261);
    }
    s256 = acc260.done();
  }
  zf::S s296;
  {
    zf::Acc acc300(st);
    for (zf::Arcs it297(st, b0); it297.next();) {
      if (!(it297.label == 2)) continue;
      rt.tick();
      const zf::Label h298 = it297.label;
      const zf::S t299 = it297.target;
      zf::S s302;
      {
        zf::Acc acc306(st);
        for (zf::Arcs it303(st, t299); it303.next();) {
          if (!(it303.label == 1)) continue;
          rt.tick();
          const zf::Label h304 = it303.label;
          const zf::S t305 = it303.target;
          zf::S s308;
          {
            zf::Acc acc312(st);
            for (zf::Arcs it309(st, t305); it309.next();) {
              if (!(it309.label == 2)) continue;
              rt.tick();
              const zf::Label h310 = it309.label;
              const zf::S t311 = it309.target;
              zf::S s314;
              {
                zf::Acc acc318(st);
                for (zf::Arcs it315(st, t311); it315.next();) {
                  if (!(it315.label == 2)) continue;
                  rt.tick();
                  const zf::Label h316 = it315.label;
                  const zf::S t317 = it315.target;
                  const zf::Path p320 = zf::Path::cat(a0, K7);
                  const zf::S s321 = r1(rt, p320, t317, b1);
                  const zf::S r319 = s321;
                  acc318.add(r319);
                }
                s314 = acc318.done();
              }
              const zf::S r313 = s314;
              acc312.add(r313);
            }
            s308 = acc312.done();
          }
          const zf::S r307 = s308;
          acc306.add(r307);
        }
        s302 = acc306.done();
      }
      zf::S s322;
      {
        zf::Acc acc326(st);
        for (zf::Arcs it323(st, t299); it323.next();) {
          if (!(it323.label == 2)) continue;
          rt.tick();
          const zf::Label h324 = it323.label;
          const zf::S t325 = it323.target;
          const zf::Path p328 = zf::Path::cat(a0, K0);
          const zf::S s329 = r1(rt, p328, t325, b1);
          const zf::S r327 = s329;
          acc326.add(r327);
        }
        s322 = acc326.done();
      }
      const zf::S r301 = zf::mat(st, zf::uni(zf::base(s302), zf::base(s322)));
      acc300.add(r301);
    }
    s296 = acc300.done();
  }
  return zf::mat(st, zf::uni(zf::base(s256), zf::base(s296)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s330;
  {
    zf::Acc acc334(st);
    for (zf::Arcs it331(st, b0); it331.next();) {
      if (!(it331.label == 1)) continue;
      rt.tick();
      const zf::Label h332 = it331.label;
      const zf::S t333 = it331.target;
      zf::S s336;
      {
        zf::Acc acc340(st);
        for (zf::Arcs it337(st, t333); it337.next();) {
          if (!(it337.label == 1)) continue;
          rt.tick();
          const zf::Label h338 = it337.label;
          const zf::S t339 = it337.target;
          const zf::S s342 = r6(rt, K1, a0, t339, b1);
          const zf::S r341 = s342;
          acc340.add(r341);
        }
        s336 = acc340.done();
      }
      zf::S s343;
      {
        zf::Acc acc347(st);
        for (zf::Arcs it344(st, t333); it344.next();) {
          if (!(it344.label == 2)) continue;
          rt.tick();
          const zf::Label h345 = it344.label;
          const zf::S t346 = it344.target;
          zf::S s349;
          {
            zf::Acc acc353(st);
            for (zf::Arcs it350(st, t346); it350.next();) {
              if (!(it350.label == 1)) continue;
              rt.tick();
              const zf::Label h351 = it350.label;
              const zf::S t352 = it350.target;
              const zf::S s355 = r7(rt, K8, a0, t352, b1);
              const zf::S r354 = s355;
              acc353.add(r354);
            }
            s349 = acc353.done();
          }
          zf::S s356 = zf::kEmpty;
          if (zf::has_depth_in(st, t346, 1, {2}, true)) {
            const zf::S s357 = st.unwrap(L0, a0);
            const zf::S s358 = st.unwrap(L1, a0);
            const zf::S s359 = st.unwrap(L2, a0);
            const zf::S s360 = st.unwrap(b1, K0);
            const zf::S s361 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::union_of({s357, s358, s359}), L3), zf::wrap(zf::base(L4), a0)), zf::base(s360)));
            const zf::S s362 = st.take(s361, 1, 2u);
            const zf::Path p363 = zf::Path::cat(a0, K4);
            const zf::S s364 = zf::mat(st, zf::single(st, p363));
            const zf::S s365 = zf::has_groups(st, s362) ? s364 : zf::kEmpty;
            const zf::S s366 = st.take(s361, 2, 3u);
            const zf::S s367 = zf::has_groups(st, s366) ? s364 : zf::kEmpty;
            s356 = zf::mat(st, zf::sub(zf::base(s365), zf::base(s367)));
          }
          const zf::S r348 = zf::mat(st, zf::uni(zf::base(s349), zf::base(s356)));
          acc347.add(r348);
        }
        s343 = acc347.done();
      }
      const zf::S r335 = zf::mat(st, zf::uni(zf::base(s336), zf::base(s343)));
      acc334.add(r335);
    }
    s330 = acc334.done();
  }
  zf::S s368;
  {
    zf::Acc acc372(st);
    for (zf::Arcs it369(st, b0); it369.next();) {
      if (!(it369.label == 2)) continue;
      rt.tick();
      const zf::Label h370 = it369.label;
      const zf::S t371 = it369.target;
      zf::S s374;
      {
        zf::Acc acc378(st);
        for (zf::Arcs it375(st, t371); it375.next();) {
          if (!(it375.label == 1)) continue;
          rt.tick();
          const zf::Label h376 = it375.label;
          const zf::S t377 = it375.target;
          const zf::S s380 = r6(rt, K5, a0, t377, b1);
          const zf::S r379 = s380;
          acc378.add(r379);
        }
        s374 = acc378.done();
      }
      zf::S s381;
      {
        zf::Acc acc385(st);
        for (zf::Arcs it382(st, t371); it382.next();) {
          if (!(it382.label == 2)) continue;
          rt.tick();
          const zf::Label h383 = it382.label;
          const zf::S t384 = it382.target;
          const zf::S r386 = zf::kEmpty;
          acc385.add(r386);
        }
        s381 = acc385.done();
      }
      const zf::S r373 = zf::mat(st, zf::uni(zf::base(s374), zf::base(s381)));
      acc372.add(r373);
    }
    s368 = acc372.done();
  }
  return zf::mat(st, zf::uni(zf::base(s330), zf::base(s368)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s387;
  {
    zf::Acc acc391(st);
    for (zf::Arcs it388(st, b0); it388.next();) {
      if (!(it388.label == 1)) continue;
      rt.tick();
      const zf::Label h389 = it388.label;
      const zf::S t390 = it388.target;
      zf::S s393;
      {
        zf::Acc acc397(st);
        for (zf::Arcs it394(st, t390); it394.next();) {
          if (!(it394.label == 1)) continue;
          rt.tick();
          const zf::Label h395 = it394.label;
          const zf::S t396 = it394.target;
          zf::S s399;
          {
            zf::Acc acc403(st);
            for (zf::Arcs it400(st, t396); it400.next();) {
              if (!(it400.label == 2)) continue;
              rt.tick();
              const zf::Label h401 = it400.label;
              const zf::S t402 = it400.target;
              zf::S s405;
              {
                zf::Acc acc409(st);
                for (zf::Arcs it406(st, t402); it406.next();) {
                  if (!(it406.label == 2)) continue;
                  rt.tick();
                  const zf::Label h407 = it406.label;
                  const zf::S t408 = it406.target;
                  const zf::Path p411 = zf::Path::cat(a0, K6);
                  const zf::S s412 = r3(rt, p411, t408);
                  const zf::S r410 = s412;
                  acc409.add(r410);
                }
                s405 = acc409.done();
              }
              const zf::S r404 = s405;
              acc403.add(r404);
            }
            s399 = acc403.done();
          }
          const zf::S r398 = s399;
          acc397.add(r398);
        }
        s393 = acc397.done();
      }
      zf::S s413;
      {
        zf::Acc acc417(st);
        for (zf::Arcs it414(st, t390); it414.next();) {
          if (!(it414.label == 2)) continue;
          rt.tick();
          const zf::Label h415 = it414.label;
          const zf::S t416 = it414.target;
          zf::S s419;
          {
            zf::Acc acc423(st);
            for (zf::Arcs it420(st, t416); it420.next();) {
              if (!(it420.label == 2)) continue;
              rt.tick();
              const zf::Label h421 = it420.label;
              const zf::S t422 = it420.target;
              const zf::Path p425 = zf::Path::cat(a0, K4);
              const zf::S s426 = r3(rt, p425, t422);
              const zf::S r424 = s426;
              acc423.add(r424);
            }
            s419 = acc423.done();
          }
          const zf::S r418 = s419;
          acc417.add(r418);
        }
        s413 = acc417.done();
      }
      const zf::S r392 = zf::mat(st, zf::uni(zf::base(s393), zf::base(s413)));
      acc391.add(r392);
    }
    s387 = acc391.done();
  }
  zf::S s427;
  {
    zf::Acc acc431(st);
    for (zf::Arcs it428(st, b0); it428.next();) {
      if (!(it428.label == 2)) continue;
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
          zf::S s439;
          {
            zf::Acc acc443(st);
            for (zf::Arcs it440(st, t436); it440.next();) {
              if (!(it440.label == 2)) continue;
              rt.tick();
              const zf::Label h441 = it440.label;
              const zf::S t442 = it440.target;
              zf::S s445;
              {
                zf::Acc acc449(st);
                for (zf::Arcs it446(st, t442); it446.next();) {
                  if (!(it446.label == 2)) continue;
                  rt.tick();
                  const zf::Label h447 = it446.label;
                  const zf::S t448 = it446.target;
                  const zf::Path p451 = zf::Path::cat(a0, K7);
                  const zf::S s452 = r3(rt, p451, t448);
                  const zf::S r450 = s452;
                  acc449.add(r450);
                }
                s445 = acc449.done();
              }
              const zf::S r444 = s445;
              acc443.add(r444);
            }
            s439 = acc443.done();
          }
          const zf::S r438 = s439;
          acc437.add(r438);
        }
        s433 = acc437.done();
      }
      zf::S s453;
      {
        zf::Acc acc457(st);
        for (zf::Arcs it454(st, t430); it454.next();) {
          if (!(it454.label == 2)) continue;
          rt.tick();
          const zf::Label h455 = it454.label;
          const zf::S t456 = it454.target;
          const zf::Path p459 = zf::Path::cat(a0, K0);
          const zf::S s460 = r3(rt, p459, t456);
          const zf::S r458 = s460;
          acc457.add(r458);
        }
        s453 = acc457.done();
      }
      const zf::S r432 = zf::mat(st, zf::uni(zf::base(s433), zf::base(s453)));
      acc431.add(r432);
    }
    s427 = acc431.done();
  }
  return zf::mat(st, zf::uni(zf::base(s387), zf::base(s427)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s461;
  {
    zf::Acc acc465(st);
    for (zf::Arcs it462(st, b0); it462.next();) {
      if (!(it462.label == 1)) continue;
      rt.tick();
      const zf::Label h463 = it462.label;
      const zf::S t464 = it462.target;
      zf::S s467;
      {
        zf::Acc acc471(st);
        for (zf::Arcs it468(st, t464); it468.next();) {
          if (!(it468.label == 1)) continue;
          rt.tick();
          const zf::Label h469 = it468.label;
          const zf::S t470 = it468.target;
          const zf::S s473 = r8(rt, K1, a0, t470);
          const zf::S r472 = s473;
          acc471.add(r472);
        }
        s467 = acc471.done();
      }
      zf::S s474;
      {
        zf::Acc acc478(st);
        for (zf::Arcs it475(st, t464); it475.next();) {
          if (!(it475.label == 2)) continue;
          rt.tick();
          const zf::Label h476 = it475.label;
          const zf::S t477 = it475.target;
          zf::S s480;
          {
            zf::Acc acc484(st);
            for (zf::Arcs it481(st, t477); it481.next();) {
              if (!(it481.label == 1)) continue;
              rt.tick();
              const zf::Label h482 = it481.label;
              const zf::S t483 = it481.target;
              const zf::S s486 = r9(rt, K8, a0, t483);
              const zf::S r485 = s486;
              acc484.add(r485);
            }
            s480 = acc484.done();
          }
          zf::S s487 = zf::kEmpty;
          if (zf::has_depth_in(st, t477, 1, {2}, true)) {
            const zf::S s488 = st.unwrap(L0, a0);
            const zf::S s489 = st.unwrap(L1, a0);
            const zf::S s490 = st.unwrap(L2, a0);
            s487 = zf::mat(st, zf::sub(zf::cat(zf::union_of({s488, s489, s490}), L3), zf::wrap(zf::base(L4), a0)));
          }
          const zf::S r479 = zf::mat(st, zf::uni(zf::base(s480), zf::base(s487)));
          acc478.add(r479);
        }
        s474 = acc478.done();
      }
      const zf::S r466 = zf::mat(st, zf::uni(zf::base(s467), zf::base(s474)));
      acc465.add(r466);
    }
    s461 = acc465.done();
  }
  zf::S s491;
  {
    zf::Acc acc495(st);
    for (zf::Arcs it492(st, b0); it492.next();) {
      if (!(it492.label == 2)) continue;
      rt.tick();
      const zf::Label h493 = it492.label;
      const zf::S t494 = it492.target;
      zf::S s497;
      {
        zf::Acc acc501(st);
        for (zf::Arcs it498(st, t494); it498.next();) {
          if (!(it498.label == 1)) continue;
          rt.tick();
          const zf::Label h499 = it498.label;
          const zf::S t500 = it498.target;
          const zf::S s503 = r8(rt, K5, a0, t500);
          const zf::S r502 = s503;
          acc501.add(r502);
        }
        s497 = acc501.done();
      }
      zf::S s504;
      {
        zf::Acc acc508(st);
        for (zf::Arcs it505(st, t494); it505.next();) {
          if (!(it505.label == 2)) continue;
          rt.tick();
          const zf::Label h506 = it505.label;
          const zf::S t507 = it505.target;
          const zf::S r509 = zf::kEmpty;
          acc508.add(r509);
        }
        s504 = acc508.done();
      }
      const zf::S r496 = zf::mat(st, zf::uni(zf::base(s497), zf::base(s504)));
      acc495.add(r496);
    }
    s491 = acc495.done();
  }
  return zf::mat(st, zf::uni(zf::base(s461), zf::base(s491)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s510;
  {
    zf::Acc acc514(st);
    for (zf::Arcs it511(st, b0); it511.next();) {
      if (!(it511.label == 1)) continue;
      rt.tick();
      const zf::Label h512 = it511.label;
      const zf::S t513 = it511.target;
      zf::S s516;
      {
        zf::Acc acc520(st);
        for (zf::Arcs it517(st, t513); it517.next();) {
          if (!(it517.label == 1)) continue;
          rt.tick();
          const zf::Label h518 = it517.label;
          const zf::S t519 = it517.target;
          zf::S s522;
          {
            zf::Acc acc526(st);
            for (zf::Arcs it523(st, t519); it523.next();) {
              if (!(it523.label == 2)) continue;
              rt.tick();
              const zf::Label h524 = it523.label;
              const zf::S t525 = it523.target;
              zf::S s528;
              {
                zf::Acc acc532(st);
                for (zf::Arcs it529(st, t525); it529.next();) {
                  if (!(it529.label == 2)) continue;
                  rt.tick();
                  const zf::Label h530 = it529.label;
                  const zf::S t531 = it529.target;
                  const zf::Path p534 = zf::Path::cat(a0, K6);
                  const zf::S s535 = r5(rt, p534, t531, b1);
                  const zf::S r533 = s535;
                  acc532.add(r533);
                }
                s528 = acc532.done();
              }
              const zf::S r527 = s528;
              acc526.add(r527);
            }
            s522 = acc526.done();
          }
          const zf::S r521 = s522;
          acc520.add(r521);
        }
        s516 = acc520.done();
      }
      zf::S s536;
      {
        zf::Acc acc540(st);
        for (zf::Arcs it537(st, t513); it537.next();) {
          if (!(it537.label == 2)) continue;
          rt.tick();
          const zf::Label h538 = it537.label;
          const zf::S t539 = it537.target;
          zf::S s542;
          {
            zf::Acc acc546(st);
            for (zf::Arcs it543(st, t539); it543.next();) {
              if (!(it543.label == 2)) continue;
              rt.tick();
              const zf::Label h544 = it543.label;
              const zf::S t545 = it543.target;
              const zf::Path p548 = zf::Path::cat(a0, K4);
              const zf::S s549 = r5(rt, p548, t545, b1);
              const zf::S r547 = s549;
              acc546.add(r547);
            }
            s542 = acc546.done();
          }
          const zf::S r541 = s542;
          acc540.add(r541);
        }
        s536 = acc540.done();
      }
      const zf::S r515 = zf::mat(st, zf::uni(zf::base(s516), zf::base(s536)));
      acc514.add(r515);
    }
    s510 = acc514.done();
  }
  zf::S s550;
  {
    zf::Acc acc554(st);
    for (zf::Arcs it551(st, b0); it551.next();) {
      if (!(it551.label == 2)) continue;
      rt.tick();
      const zf::Label h552 = it551.label;
      const zf::S t553 = it551.target;
      zf::S s556;
      {
        zf::Acc acc560(st);
        for (zf::Arcs it557(st, t553); it557.next();) {
          if (!(it557.label == 1)) continue;
          rt.tick();
          const zf::Label h558 = it557.label;
          const zf::S t559 = it557.target;
          zf::S s562;
          {
            zf::Acc acc566(st);
            for (zf::Arcs it563(st, t559); it563.next();) {
              if (!(it563.label == 2)) continue;
              rt.tick();
              const zf::Label h564 = it563.label;
              const zf::S t565 = it563.target;
              zf::S s568;
              {
                zf::Acc acc572(st);
                for (zf::Arcs it569(st, t565); it569.next();) {
                  if (!(it569.label == 2)) continue;
                  rt.tick();
                  const zf::Label h570 = it569.label;
                  const zf::S t571 = it569.target;
                  const zf::Path p574 = zf::Path::cat(a0, K7);
                  const zf::S s575 = r5(rt, p574, t571, b1);
                  const zf::S r573 = s575;
                  acc572.add(r573);
                }
                s568 = acc572.done();
              }
              const zf::S r567 = s568;
              acc566.add(r567);
            }
            s562 = acc566.done();
          }
          const zf::S r561 = s562;
          acc560.add(r561);
        }
        s556 = acc560.done();
      }
      zf::S s576;
      {
        zf::Acc acc580(st);
        for (zf::Arcs it577(st, t553); it577.next();) {
          if (!(it577.label == 2)) continue;
          rt.tick();
          const zf::Label h578 = it577.label;
          const zf::S t579 = it577.target;
          const zf::Path p582 = zf::Path::cat(a0, K0);
          const zf::S s583 = r5(rt, p582, t579, b1);
          const zf::S r581 = s583;
          acc580.add(r581);
        }
        s576 = acc580.done();
      }
      const zf::S r555 = zf::mat(st, zf::uni(zf::base(s556), zf::base(s576)));
      acc554.add(r555);
    }
    s550 = acc554.done();
  }
  return zf::mat(st, zf::uni(zf::base(s510), zf::base(s550)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s584;
  {
    zf::Acc acc588(st);
    for (zf::Arcs it585(st, b0); it585.next();) {
      if (!(it585.label == 1)) continue;
      rt.tick();
      const zf::Label h586 = it585.label;
      const zf::S t587 = it585.target;
      zf::S s590;
      {
        zf::Acc acc594(st);
        for (zf::Arcs it591(st, t587); it591.next();) {
          if (!(it591.label == 1)) continue;
          rt.tick();
          const zf::Label h592 = it591.label;
          const zf::S t593 = it591.target;
          const zf::S s596 = r10(rt, K1, a0, t593, b1);
          const zf::S r595 = s596;
          acc594.add(r595);
        }
        s590 = acc594.done();
      }
      zf::S s597;
      {
        zf::Acc acc601(st);
        for (zf::Arcs it598(st, t587); it598.next();) {
          if (!(it598.label == 2)) continue;
          rt.tick();
          const zf::Label h599 = it598.label;
          const zf::S t600 = it598.target;
          zf::S s603;
          {
            zf::Acc acc607(st);
            for (zf::Arcs it604(st, t600); it604.next();) {
              if (!(it604.label == 1)) continue;
              rt.tick();
              const zf::Label h605 = it604.label;
              const zf::S t606 = it604.target;
              const zf::S s609 = r11(rt, K8, a0, t606, b1);
              const zf::S r608 = s609;
              acc607.add(r608);
            }
            s603 = acc607.done();
          }
          zf::S s610 = zf::kEmpty;
          if (zf::has_depth_in(st, t600, 1, {2}, true)) {
            const zf::S s611 = st.unwrap(L0, a0);
            const zf::S s612 = st.unwrap(L1, a0);
            const zf::S s613 = st.unwrap(L2, a0);
            const zf::S s614 = st.unwrap(b1, K0);
            const zf::S s615 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::union_of({s611, s612, s613}), L3), zf::wrap(zf::base(L4), a0)), zf::base(s614)));
            const zf::S s616 = st.take(s615, 2, 3u);
            const zf::Path p617 = zf::Path::cat(a0, K4);
            const zf::S s618 = zf::mat(st, zf::single(st, p617));
            const zf::S s619 = zf::has_groups(st, s616) ? s618 : zf::kEmpty;
            const zf::S s620 = st.take(s615, 3, 4u);
            const zf::S s621 = zf::has_groups(st, s620) ? s618 : zf::kEmpty;
            s610 = zf::mat(st, zf::sub(zf::base(s619), zf::base(s621)));
          }
          const zf::S r602 = zf::mat(st, zf::uni(zf::base(s603), zf::base(s610)));
          acc601.add(r602);
        }
        s597 = acc601.done();
      }
      const zf::S r589 = zf::mat(st, zf::uni(zf::base(s590), zf::base(s597)));
      acc588.add(r589);
    }
    s584 = acc588.done();
  }
  zf::S s622;
  {
    zf::Acc acc626(st);
    for (zf::Arcs it623(st, b0); it623.next();) {
      if (!(it623.label == 2)) continue;
      rt.tick();
      const zf::Label h624 = it623.label;
      const zf::S t625 = it623.target;
      zf::S s628;
      {
        zf::Acc acc632(st);
        for (zf::Arcs it629(st, t625); it629.next();) {
          if (!(it629.label == 1)) continue;
          rt.tick();
          const zf::Label h630 = it629.label;
          const zf::S t631 = it629.target;
          const zf::S s634 = r10(rt, K5, a0, t631, b1);
          const zf::S r633 = s634;
          acc632.add(r633);
        }
        s628 = acc632.done();
      }
      zf::S s635;
      {
        zf::Acc acc639(st);
        for (zf::Arcs it636(st, t625); it636.next();) {
          if (!(it636.label == 2)) continue;
          rt.tick();
          const zf::Label h637 = it636.label;
          const zf::S t638 = it636.target;
          const zf::S r640 = zf::kEmpty;
          acc639.add(r640);
        }
        s635 = acc639.done();
      }
      const zf::S r627 = zf::mat(st, zf::uni(zf::base(s628), zf::base(s635)));
      acc626.add(r627);
    }
    s622 = acc626.done();
  }
  return zf::mat(st, zf::uni(zf::base(s584), zf::base(s622)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s641;
  {
    zf::Acc acc645(st);
    for (zf::Arcs it642(st, b0); it642.next();) {
      if (!(it642.label == 1)) continue;
      rt.tick();
      const zf::Label h643 = it642.label;
      const zf::S t644 = it642.target;
      const zf::Path p647 = zf::Path::cat(a0, K9);
      const zf::S s648 = r7(rt, p647, a1, t644, b1);
      const zf::S r646 = s648;
      acc645.add(r646);
    }
    s641 = acc645.done();
  }
  zf::S s649;
  {
    zf::Acc acc653(st);
    for (zf::Arcs it650(st, b0); it650.next();) {
      if (!(it650.label == 2)) continue;
      rt.tick();
      const zf::Label h651 = it650.label;
      const zf::S t652 = it650.target;
      zf::S s655;
      {
        zf::Acc acc659(st);
        for (zf::Arcs it656(st, t652); it656.next();) {
          if (!(it656.label == 1)) continue;
          rt.tick();
          const zf::Label h657 = it656.label;
          const zf::S t658 = it656.target;
          const zf::Path p661 = zf::Path::cat(a0, K5);
          const zf::S s662 = r12(rt, p661, a1, t658, b1);
          const zf::S r660 = s662;
          acc659.add(r660);
        }
        s655 = acc659.done();
      }
      zf::S s663 = zf::kEmpty;
      if (zf::has_depth_in(st, t652, 1, {2}, true)) {
        const zf::S s664 = st.unwrap(L0, a1);
        const zf::S s665 = st.unwrap(L1, a1);
        const zf::S s666 = st.unwrap(L2, a1);
        const zf::Path p667 = zf::Path::cat(a0, K0);
        const zf::S s668 = st.unwrap(L0, p667);
        const zf::S s669 = st.unwrap(L1, p667);
        const zf::S s670 = st.unwrap(L2, p667);
        const zf::S s671 = zf::mat(st, zf::single(st, p667));
        const zf::S s672 = st.unwrap(b1, K0);
        const zf::S s673 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::union_of({s664, s665, s666}), zf::mat(st, zf::union_of({s668, s669, s670}))), zf::wrap(zf::base(s671), a1)), zf::base(s672)));
        const zf::S s674 = st.take(s673, 1, 2u);
        const zf::Path p675 = zf::Path::cat(a1, p667);
        const zf::S s676 = zf::mat(st, zf::single(st, p675));
        const zf::S s677 = zf::has_groups(st, s674) ? s676 : zf::kEmpty;
        const zf::S s678 = st.take(s673, 2, 3u);
        const zf::S s679 = zf::has_groups(st, s678) ? s676 : zf::kEmpty;
        s663 = zf::mat(st, zf::sub(zf::base(s677), zf::base(s679)));
      }
      const zf::S r654 = zf::mat(st, zf::uni(zf::base(s655), zf::base(s663)));
      acc653.add(r654);
    }
    s649 = acc653.done();
  }
  return zf::mat(st, zf::uni(zf::base(s641), zf::base(s649)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s680;
  {
    zf::Acc acc684(st);
    for (zf::Arcs it681(st, b0); it681.next();) {
      if (!(it681.label == 1)) continue;
      rt.tick();
      const zf::Label h682 = it681.label;
      const zf::S t683 = it681.target;
      const zf::Path p686 = zf::Path::cat(a0, K9);
      const zf::S s687 = r12(rt, p686, a1, t683, b1);
      const zf::S r685 = s687;
      acc684.add(r685);
    }
    s680 = acc684.done();
  }
  zf::S s688;
  {
    zf::Acc acc692(st);
    for (zf::Arcs it689(st, b0); it689.next();) {
      if (!(it689.label == 2)) continue;
      rt.tick();
      const zf::Label h690 = it689.label;
      const zf::S t691 = it689.target;
      const zf::S s694 = zf::has_depth_in(st, t691, 1, {2}, true) ? L5 : zf::kEmpty;
      const zf::S r693 = s694;
      acc692.add(r693);
    }
    s688 = acc692.done();
  }
  const zf::S s695 = st.unwrap(L0, a1);
  const zf::S s696 = st.unwrap(L1, a1);
  const zf::S s697 = st.unwrap(L2, a1);
  const zf::Path p698 = zf::Path::cat(a0, K0);
  const zf::S s699 = st.unwrap(L0, p698);
  const zf::S s700 = st.unwrap(L1, p698);
  const zf::S s701 = st.unwrap(L2, p698);
  const zf::S s702 = zf::mat(st, zf::single(st, p698));
  const zf::S s703 = st.unwrap(b1, K0);
  const zf::S s704 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::union_of({s695, s696, s697}), zf::mat(st, zf::union_of({s699, s700, s701}))), zf::wrap(zf::base(s702), a1)), zf::base(s703)));
  const zf::S s705 = st.take(s704, 1, 2u);
  const zf::Path p706 = zf::Path::cat(a1, p698);
  const zf::S s707 = zf::mat(st, zf::single(st, p706));
  const zf::S s708 = zf::has_groups(st, s705) ? s707 : zf::kEmpty;
  const zf::S s709 = st.take(s704, 2, 3u);
  const zf::S s710 = zf::has_groups(st, s709) ? s707 : zf::kEmpty;
  return zf::mat(st, zf::uni(zf::base(s680), zf::cat(zf::base(s688), zf::mat(st, zf::sub(zf::base(s708), zf::base(s710))))));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s711;
  {
    zf::Acc acc715(st);
    for (zf::Arcs it712(st, b0); it712.next();) {
      if (!(it712.label == 1)) continue;
      rt.tick();
      const zf::Label h713 = it712.label;
      const zf::S t714 = it712.target;
      const zf::Path p717 = zf::Path::cat(a0, K9);
      const zf::S s718 = r9(rt, p717, a1, t714);
      const zf::S r716 = s718;
      acc715.add(r716);
    }
    s711 = acc715.done();
  }
  zf::S s719;
  {
    zf::Acc acc723(st);
    for (zf::Arcs it720(st, b0); it720.next();) {
      if (!(it720.label == 2)) continue;
      rt.tick();
      const zf::Label h721 = it720.label;
      const zf::S t722 = it720.target;
      zf::S s725;
      {
        zf::Acc acc729(st);
        for (zf::Arcs it726(st, t722); it726.next();) {
          if (!(it726.label == 1)) continue;
          rt.tick();
          const zf::Label h727 = it726.label;
          const zf::S t728 = it726.target;
          zf::S s731;
          {
            zf::Acc acc735(st);
            for (zf::Arcs it732(st, t728); it732.next();) {
              if (!(it732.label == 2)) continue;
              rt.tick();
              const zf::Label h733 = it732.label;
              const zf::S t734 = it732.target;
              const zf::S s737 = zf::has_depth_in(st, t734, 1, {2}, true) ? L5 : zf::kEmpty;
              const zf::S r736 = s737;
              acc735.add(r736);
            }
            s731 = acc735.done();
          }
          const zf::S r730 = s731;
          acc729.add(r730);
        }
        s725 = acc729.done();
      }
      const zf::S s738 = st.unwrap(L0, a1);
      const zf::S s739 = st.unwrap(L1, a1);
      const zf::S s740 = st.unwrap(L2, a1);
      const zf::S s741 = zf::mat(st, zf::union_of({s738, s739, s740}));
      const zf::Path p742 = zf::Path::cat(a0, K7);
      const zf::S s743 = st.unwrap(L0, p742);
      const zf::S s744 = st.unwrap(L1, p742);
      const zf::S s745 = st.unwrap(L2, p742);
      const zf::S s746 = zf::mat(st, zf::single(st, p742));
      zf::S s747 = zf::kEmpty;
      if (zf::has_depth_in(st, t722, 1, {2}, true)) {
        const zf::Path p748 = zf::Path::cat(a0, K0);
        const zf::S s749 = st.unwrap(L0, p748);
        const zf::S s750 = st.unwrap(L1, p748);
        const zf::S s751 = st.unwrap(L2, p748);
        const zf::S s752 = zf::mat(st, zf::single(st, p748));
        s747 = zf::mat(st, zf::sub(zf::cat(zf::base(s741), zf::mat(st, zf::union_of({s749, s750, s751}))), zf::wrap(zf::base(s752), a1)));
      }
      const zf::S r724 = zf::mat(st, zf::uni(zf::cat(zf::base(s725), zf::mat(st, zf::sub(zf::cat(zf::base(s741), zf::mat(st, zf::union_of({s743, s744, s745}))), zf::wrap(zf::base(s746), a1)))), zf::base(s747)));
      acc723.add(r724);
    }
    s719 = acc723.done();
  }
  return zf::mat(st, zf::uni(zf::base(s711), zf::base(s719)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s753;
  {
    zf::Acc acc757(st);
    for (zf::Arcs it754(st, b0); it754.next();) {
      if (!(it754.label == 1)) continue;
      rt.tick();
      const zf::Label h755 = it754.label;
      const zf::S t756 = it754.target;
      zf::S s759;
      {
        zf::Acc acc763(st);
        for (zf::Arcs it760(st, t756); it760.next();) {
          if (!(it760.label == 2)) continue;
          rt.tick();
          const zf::Label h761 = it760.label;
          const zf::S t762 = it760.target;
          const zf::S s765 = zf::has_depth_in(st, t762, 1, {2}, true) ? L5 : zf::kEmpty;
          const zf::S r764 = s765;
          acc763.add(r764);
        }
        s759 = acc763.done();
      }
      const zf::S r758 = s759;
      acc757.add(r758);
    }
    s753 = acc757.done();
  }
  const zf::S s766 = st.unwrap(L0, a1);
  const zf::S s767 = st.unwrap(L1, a1);
  const zf::S s768 = st.unwrap(L2, a1);
  const zf::S s769 = zf::mat(st, zf::union_of({s766, s767, s768}));
  const zf::Path p770 = zf::Path::cat(a0, K4);
  const zf::S s771 = st.unwrap(L0, p770);
  const zf::S s772 = st.unwrap(L1, p770);
  const zf::S s773 = st.unwrap(L2, p770);
  const zf::S s774 = zf::mat(st, zf::single(st, p770));
  zf::S s775;
  {
    zf::Acc acc779(st);
    for (zf::Arcs it776(st, b0); it776.next();) {
      if (!(it776.label == 2)) continue;
      rt.tick();
      const zf::Label h777 = it776.label;
      const zf::S t778 = it776.target;
      const zf::S s781 = zf::has_depth_in(st, t778, 1, {2}, true) ? L5 : zf::kEmpty;
      const zf::S r780 = s781;
      acc779.add(r780);
    }
    s775 = acc779.done();
  }
  const zf::Path p782 = zf::Path::cat(a0, K0);
  const zf::S s783 = st.unwrap(L0, p782);
  const zf::S s784 = st.unwrap(L1, p782);
  const zf::S s785 = st.unwrap(L2, p782);
  const zf::S s786 = zf::mat(st, zf::single(st, p782));
  return zf::mat(st, zf::uni(zf::cat(zf::base(s753), zf::mat(st, zf::sub(zf::cat(zf::base(s769), zf::mat(st, zf::union_of({s771, s772, s773}))), zf::wrap(zf::base(s774), a1)))), zf::cat(zf::base(s775), zf::mat(st, zf::sub(zf::cat(zf::base(s769), zf::mat(st, zf::union_of({s783, s784, s785}))), zf::wrap(zf::base(s786), a1))))));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s787;
  {
    zf::Acc acc791(st);
    for (zf::Arcs it788(st, b0); it788.next();) {
      if (!(it788.label == 1)) continue;
      rt.tick();
      const zf::Label h789 = it788.label;
      const zf::S t790 = it788.target;
      const zf::Path p793 = zf::Path::cat(a0, K9);
      const zf::S s794 = r11(rt, p793, a1, t790, b1);
      const zf::S r792 = s794;
      acc791.add(r792);
    }
    s787 = acc791.done();
  }
  zf::S s795;
  {
    zf::Acc acc799(st);
    for (zf::Arcs it796(st, b0); it796.next();) {
      if (!(it796.label == 2)) continue;
      rt.tick();
      const zf::Label h797 = it796.label;
      const zf::S t798 = it796.target;
      zf::S s801;
      {
        zf::Acc acc805(st);
        for (zf::Arcs it802(st, t798); it802.next();) {
          if (!(it802.label == 1)) continue;
          rt.tick();
          const zf::Label h803 = it802.label;
          const zf::S t804 = it802.target;
          const zf::Path p807 = zf::Path::cat(a0, K5);
          const zf::S s808 = r13(rt, p807, a1, t804, b1);
          const zf::S r806 = s808;
          acc805.add(r806);
        }
        s801 = acc805.done();
      }
      zf::S s809 = zf::kEmpty;
      if (zf::has_depth_in(st, t798, 1, {2}, true)) {
        const zf::S s810 = st.unwrap(L0, a1);
        const zf::S s811 = st.unwrap(L1, a1);
        const zf::S s812 = st.unwrap(L2, a1);
        const zf::Path p813 = zf::Path::cat(a0, K0);
        const zf::S s814 = st.unwrap(L0, p813);
        const zf::S s815 = st.unwrap(L1, p813);
        const zf::S s816 = st.unwrap(L2, p813);
        const zf::S s817 = zf::mat(st, zf::single(st, p813));
        const zf::S s818 = st.unwrap(b1, K0);
        const zf::S s819 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::union_of({s810, s811, s812}), zf::mat(st, zf::union_of({s814, s815, s816}))), zf::wrap(zf::base(s817), a1)), zf::base(s818)));
        const zf::S s820 = st.take(s819, 2, 3u);
        const zf::Path p821 = zf::Path::cat(a1, p813);
        const zf::S s822 = zf::mat(st, zf::single(st, p821));
        const zf::S s823 = zf::has_groups(st, s820) ? s822 : zf::kEmpty;
        const zf::S s824 = st.take(s819, 3, 4u);
        const zf::S s825 = zf::has_groups(st, s824) ? s822 : zf::kEmpty;
        s809 = zf::mat(st, zf::sub(zf::base(s823), zf::base(s825)));
      }
      const zf::S r800 = zf::mat(st, zf::uni(zf::base(s801), zf::base(s809)));
      acc799.add(r800);
    }
    s795 = acc799.done();
  }
  return zf::mat(st, zf::uni(zf::base(s787), zf::base(s795)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s826;
  {
    zf::Acc acc830(st);
    for (zf::Arcs it827(st, b0); it827.next();) {
      if (!(it827.label == 1)) continue;
      rt.tick();
      const zf::Label h828 = it827.label;
      const zf::S t829 = it827.target;
      const zf::Path p832 = zf::Path::cat(a0, K9);
      const zf::S s833 = r13(rt, p832, a1, t829, b1);
      const zf::S r831 = s833;
      acc830.add(r831);
    }
    s826 = acc830.done();
  }
  zf::S s834;
  {
    zf::Acc acc838(st);
    for (zf::Arcs it835(st, b0); it835.next();) {
      if (!(it835.label == 2)) continue;
      rt.tick();
      const zf::Label h836 = it835.label;
      const zf::S t837 = it835.target;
      const zf::S s840 = zf::has_depth_in(st, t837, 1, {2}, true) ? L5 : zf::kEmpty;
      const zf::S r839 = s840;
      acc838.add(r839);
    }
    s834 = acc838.done();
  }
  const zf::S s841 = st.unwrap(L0, a1);
  const zf::S s842 = st.unwrap(L1, a1);
  const zf::S s843 = st.unwrap(L2, a1);
  const zf::Path p844 = zf::Path::cat(a0, K0);
  const zf::S s845 = st.unwrap(L0, p844);
  const zf::S s846 = st.unwrap(L1, p844);
  const zf::S s847 = st.unwrap(L2, p844);
  const zf::S s848 = zf::mat(st, zf::single(st, p844));
  const zf::S s849 = st.unwrap(b1, K0);
  const zf::S s850 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::union_of({s841, s842, s843}), zf::mat(st, zf::union_of({s845, s846, s847}))), zf::wrap(zf::base(s848), a1)), zf::base(s849)));
  const zf::S s851 = st.take(s850, 2, 3u);
  const zf::Path p852 = zf::Path::cat(a1, p844);
  const zf::S s853 = zf::mat(st, zf::single(st, p852));
  const zf::S s854 = zf::has_groups(st, s851) ? s853 : zf::kEmpty;
  const zf::S s855 = st.take(s850, 3, 4u);
  const zf::S s856 = zf::has_groups(st, s855) ? s853 : zf::kEmpty;
  return zf::mat(st, zf::uni(zf::base(s826), zf::cat(zf::base(s834), zf::mat(st, zf::sub(zf::base(s854), zf::base(s856))))));
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s857;
  {
    zf::Acc acc861(st);
    for (zf::Arcs it858(st, b0); it858.next();) {
      if (!(it858.label == 2)) continue;
      rt.tick();
      const zf::Label h859 = it858.label;
      const zf::S t860 = it858.target;
      const zf::S s863 = zf::has_depth_in(st, t860, 1, {2}, true) ? L5 : zf::kEmpty;
      const zf::S r862 = s863;
      acc861.add(r862);
    }
    s857 = acc861.done();
  }
  const zf::S s864 = st.unwrap(L0, a1);
  const zf::S s865 = st.unwrap(L1, a1);
  const zf::S s866 = st.unwrap(L2, a1);
  const zf::Path p867 = zf::Path::cat(a0, K0);
  const zf::S s868 = st.unwrap(L0, p867);
  const zf::S s869 = st.unwrap(L1, p867);
  const zf::S s870 = st.unwrap(L2, p867);
  const zf::S s871 = zf::mat(st, zf::single(st, p867));
  const zf::S s872 = st.unwrap(b1, K0);
  const zf::S s873 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::union_of({s864, s865, s866}), zf::mat(st, zf::union_of({s868, s869, s870}))), zf::wrap(zf::base(s871), a1)), zf::base(s872)));
  const zf::S s874 = st.take(s873, 1, 2u);
  const zf::Path p875 = zf::Path::cat(a1, p867);
  const zf::S s876 = zf::mat(st, zf::single(st, p875));
  const zf::S s877 = zf::has_groups(st, s874) ? s876 : zf::kEmpty;
  const zf::S s878 = st.take(s873, 2, 3u);
  const zf::S s879 = zf::has_groups(st, s878) ? s876 : zf::kEmpty;
  return zf::mat(st, zf::cat(zf::base(s857), zf::mat(st, zf::sub(zf::base(s877), zf::base(s879)))));
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s880;
  {
    zf::Acc acc884(st);
    for (zf::Arcs it881(st, b0); it881.next();) {
      if (!(it881.label == 2)) continue;
      rt.tick();
      const zf::Label h882 = it881.label;
      const zf::S t883 = it881.target;
      const zf::S s886 = zf::has_depth_in(st, t883, 1, {2}, true) ? L5 : zf::kEmpty;
      const zf::S r885 = s886;
      acc884.add(r885);
    }
    s880 = acc884.done();
  }
  const zf::S s887 = st.unwrap(L0, a1);
  const zf::S s888 = st.unwrap(L1, a1);
  const zf::S s889 = st.unwrap(L2, a1);
  const zf::Path p890 = zf::Path::cat(a0, K0);
  const zf::S s891 = st.unwrap(L0, p890);
  const zf::S s892 = st.unwrap(L1, p890);
  const zf::S s893 = st.unwrap(L2, p890);
  const zf::S s894 = zf::mat(st, zf::single(st, p890));
  const zf::S s895 = st.unwrap(b1, K0);
  const zf::S s896 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::union_of({s887, s888, s889}), zf::mat(st, zf::union_of({s891, s892, s893}))), zf::wrap(zf::base(s894), a1)), zf::base(s895)));
  const zf::S s897 = st.take(s896, 2, 3u);
  const zf::Path p898 = zf::Path::cat(a1, p890);
  const zf::S s899 = zf::mat(st, zf::single(st, p898));
  const zf::S s900 = zf::has_groups(st, s897) ? s899 : zf::kEmpty;
  const zf::S s901 = st.take(s896, 3, 4u);
  const zf::S s902 = zf::has_groups(st, s901) ? s899 : zf::kEmpty;
  return zf::mat(st, zf::cat(zf::base(s880), zf::mat(st, zf::sub(zf::base(s900), zf::base(s902)))));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 6);
  L1 = rt.st.lit(L1d, L1e, 7);
  L2 = rt.st.lit(L2d, L2e, 6);
  L3 = rt.st.lit(L3d, L3e, 3);
  L4 = rt.st.lit(L4d, L4e, 1);
  L5 = rt.st.lit(L5d, L5e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = st.unwrap(M[0], K0);
  zf::S s1;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s2); it3.next();) {
      if (!(it3.label == 1)) continue;
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          if (!(it9.label == 1)) continue;
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::S s14 = r0(rt, K1, t11, M[0]);
          const zf::S r13 = s14;
          acc12.add(r13);
        }
        s8 = acc12.done();
      }
      zf::S s15;
      {
        zf::Acc acc19(st);
        for (zf::Arcs it16(st, t5); it16.next();) {
          if (!(it16.label == 2)) continue;
          rt.tick();
          const zf::Label h17 = it16.label;
          const zf::S t18 = it16.target;
          zf::S s21;
          {
            zf::Acc acc25(st);
            for (zf::Arcs it22(st, t18); it22.next();) {
              if (!(it22.label == 1)) continue;
              rt.tick();
              const zf::Label h23 = it22.label;
              const zf::S t24 = it22.target;
              zf::S s27;
              {
                zf::Acc acc31(st);
                for (zf::Arcs it28(st, t24); it28.next();) {
                  if (!(it28.label == 1)) continue;
                  rt.tick();
                  const zf::Label h29 = it28.label;
                  const zf::S t30 = it28.target;
                  zf::S s33;
                  {
                    zf::Acc acc37(st);
                    for (zf::Arcs it34(st, t30); it34.next();) {
                      if (!(it34.label == 2)) continue;
                      rt.tick();
                      const zf::Label h35 = it34.label;
                      const zf::S t36 = it34.target;
                      zf::S s39;
                      {
                        zf::Acc acc43(st);
                        for (zf::Arcs it40(st, t36); it40.next();) {
                          if (!(it40.label == 2)) continue;
                          rt.tick();
                          const zf::Label h41 = it40.label;
                          const zf::S t42 = it40.target;
                          const zf::S s45 = r1(rt, K2, t42, M[0]);
                          const zf::S r44 = s45;
                          acc43.add(r44);
                        }
                        s39 = acc43.done();
                      }
                      const zf::S r38 = s39;
                      acc37.add(r38);
                    }
                    s33 = acc37.done();
                  }
                  const zf::S r32 = s33;
                  acc31.add(r32);
                }
                s27 = acc31.done();
              }
              zf::S s46;
              {
                zf::Acc acc50(st);
                for (zf::Arcs it47(st, t24); it47.next();) {
                  if (!(it47.label == 2)) continue;
                  rt.tick();
                  const zf::Label h48 = it47.label;
                  const zf::S t49 = it47.target;
                  zf::S s52;
                  {
                    zf::Acc acc56(st);
                    for (zf::Arcs it53(st, t49); it53.next();) {
                      if (!(it53.label == 2)) continue;
                      rt.tick();
                      const zf::Label h54 = it53.label;
                      const zf::S t55 = it53.target;
                      const zf::S s58 = r1(rt, K3, t55, M[0]);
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
              const zf::S r26 = zf::mat(st, zf::uni(zf::base(s27), zf::base(s46)));
              acc25.add(r26);
            }
            s21 = acc25.done();
          }
          zf::S s59;
          {
            zf::Acc acc63(st);
            for (zf::Arcs it60(st, t18); it60.next();) {
              if (!(it60.label == 2)) continue;
              rt.tick();
              const zf::Label h61 = it60.label;
              const zf::S t62 = it60.target;
              const zf::S s65 = r1(rt, K4, t62, M[0]);
              const zf::S r64 = s65;
              acc63.add(r64);
            }
            s59 = acc63.done();
          }
          const zf::S r20 = zf::mat(st, zf::uni(zf::base(s21), zf::base(s59)));
          acc19.add(r20);
        }
        s15 = acc19.done();
      }
      const zf::S r7 = zf::mat(st, zf::uni(zf::base(s8), zf::base(s15)));
      acc6.add(r7);
    }
    s1 = acc6.done();
  }
  zf::S s66;
  {
    zf::Acc acc70(st);
    for (zf::Arcs it67(st, s2); it67.next();) {
      if (!(it67.label == 2)) continue;
      rt.tick();
      const zf::Label h68 = it67.label;
      const zf::S t69 = it67.target;
      zf::S s72;
      {
        zf::Acc acc76(st);
        for (zf::Arcs it73(st, t69); it73.next();) {
          if (!(it73.label == 1)) continue;
          rt.tick();
          const zf::Label h74 = it73.label;
          const zf::S t75 = it73.target;
          const zf::S s78 = r0(rt, K5, t75, M[0]);
          const zf::S r77 = s78;
          acc76.add(r77);
        }
        s72 = acc76.done();
      }
      zf::S s79;
      {
        zf::Acc acc83(st);
        for (zf::Arcs it80(st, t69); it80.next();) {
          if (!(it80.label == 2)) continue;
          rt.tick();
          const zf::Label h81 = it80.label;
          const zf::S t82 = it80.target;
          const zf::S s85 = r1(rt, K0, t82, M[0]);
          const zf::S r84 = s85;
          acc83.add(r84);
        }
        s79 = acc83.done();
      }
      const zf::S r71 = zf::mat(st, zf::uni(zf::base(s72), zf::base(s79)));
      acc70.add(r71);
    }
    s66 = acc70.done();
  }
  zf::S s87;
  {
    zf::Acc acc91(st);
    for (zf::Arcs it88(st, s2); it88.next();) {
      if (!(it88.label == 1)) continue;
      rt.tick();
      const zf::Label h89 = it88.label;
      const zf::S t90 = it88.target;
      zf::S s93;
      {
        zf::Acc acc97(st);
        for (zf::Arcs it94(st, t90); it94.next();) {
          if (!(it94.label == 1)) continue;
          rt.tick();
          const zf::Label h95 = it94.label;
          const zf::S t96 = it94.target;
          const zf::S s99 = r2(rt, K1, t96);
          const zf::S r98 = s99;
          acc97.add(r98);
        }
        s93 = acc97.done();
      }
      zf::S s100;
      {
        zf::Acc acc104(st);
        for (zf::Arcs it101(st, t90); it101.next();) {
          if (!(it101.label == 2)) continue;
          rt.tick();
          const zf::Label h102 = it101.label;
          const zf::S t103 = it101.target;
          zf::S s106;
          {
            zf::Acc acc110(st);
            for (zf::Arcs it107(st, t103); it107.next();) {
              if (!(it107.label == 1)) continue;
              rt.tick();
              const zf::Label h108 = it107.label;
              const zf::S t109 = it107.target;
              zf::S s112;
              {
                zf::Acc acc116(st);
                for (zf::Arcs it113(st, t109); it113.next();) {
                  if (!(it113.label == 1)) continue;
                  rt.tick();
                  const zf::Label h114 = it113.label;
                  const zf::S t115 = it113.target;
                  zf::S s118;
                  {
                    zf::Acc acc122(st);
                    for (zf::Arcs it119(st, t115); it119.next();) {
                      if (!(it119.label == 2)) continue;
                      rt.tick();
                      const zf::Label h120 = it119.label;
                      const zf::S t121 = it119.target;
                      zf::S s124;
                      {
                        zf::Acc acc128(st);
                        for (zf::Arcs it125(st, t121); it125.next();) {
                          if (!(it125.label == 2)) continue;
                          rt.tick();
                          const zf::Label h126 = it125.label;
                          const zf::S t127 = it125.target;
                          const zf::S s130 = r3(rt, K2, t127);
                          const zf::S r129 = s130;
                          acc128.add(r129);
                        }
                        s124 = acc128.done();
                      }
                      const zf::S r123 = s124;
                      acc122.add(r123);
                    }
                    s118 = acc122.done();
                  }
                  const zf::S r117 = s118;
                  acc116.add(r117);
                }
                s112 = acc116.done();
              }
              zf::S s131;
              {
                zf::Acc acc135(st);
                for (zf::Arcs it132(st, t109); it132.next();) {
                  if (!(it132.label == 2)) continue;
                  rt.tick();
                  const zf::Label h133 = it132.label;
                  const zf::S t134 = it132.target;
                  zf::S s137;
                  {
                    zf::Acc acc141(st);
                    for (zf::Arcs it138(st, t134); it138.next();) {
                      if (!(it138.label == 2)) continue;
                      rt.tick();
                      const zf::Label h139 = it138.label;
                      const zf::S t140 = it138.target;
                      const zf::S s143 = r3(rt, K3, t140);
                      const zf::S r142 = s143;
                      acc141.add(r142);
                    }
                    s137 = acc141.done();
                  }
                  const zf::S r136 = s137;
                  acc135.add(r136);
                }
                s131 = acc135.done();
              }
              const zf::S r111 = zf::mat(st, zf::uni(zf::base(s112), zf::base(s131)));
              acc110.add(r111);
            }
            s106 = acc110.done();
          }
          zf::S s144;
          {
            zf::Acc acc148(st);
            for (zf::Arcs it145(st, t103); it145.next();) {
              if (!(it145.label == 2)) continue;
              rt.tick();
              const zf::Label h146 = it145.label;
              const zf::S t147 = it145.target;
              const zf::S s150 = r3(rt, K4, t147);
              const zf::S r149 = s150;
              acc148.add(r149);
            }
            s144 = acc148.done();
          }
          const zf::S r105 = zf::mat(st, zf::uni(zf::base(s106), zf::base(s144)));
          acc104.add(r105);
        }
        s100 = acc104.done();
      }
      const zf::S r92 = zf::mat(st, zf::uni(zf::base(s93), zf::base(s100)));
      acc91.add(r92);
    }
    s87 = acc91.done();
  }
  zf::S s151;
  {
    zf::Acc acc155(st);
    for (zf::Arcs it152(st, s2); it152.next();) {
      if (!(it152.label == 2)) continue;
      rt.tick();
      const zf::Label h153 = it152.label;
      const zf::S t154 = it152.target;
      zf::S s157;
      {
        zf::Acc acc161(st);
        for (zf::Arcs it158(st, t154); it158.next();) {
          if (!(it158.label == 1)) continue;
          rt.tick();
          const zf::Label h159 = it158.label;
          const zf::S t160 = it158.target;
          const zf::S s163 = r2(rt, K5, t160);
          const zf::S r162 = s163;
          acc161.add(r162);
        }
        s157 = acc161.done();
      }
      zf::S s164;
      {
        zf::Acc acc168(st);
        for (zf::Arcs it165(st, t154); it165.next();) {
          if (!(it165.label == 2)) continue;
          rt.tick();
          const zf::Label h166 = it165.label;
          const zf::S t167 = it165.target;
          const zf::S s170 = r3(rt, K0, t167);
          const zf::S r169 = s170;
          acc168.add(r169);
        }
        s164 = acc168.done();
      }
      const zf::S r156 = zf::mat(st, zf::uni(zf::base(s157), zf::base(s164)));
      acc155.add(r156);
    }
    s151 = acc155.done();
  }
  const zf::S s171 = zf::mat(st, zf::uni(zf::base(s87), zf::base(s151)));
  zf::S s86;
  {
    zf::Acc acc175(st);
    for (zf::Arcs it172(st, s171); it172.next();) {
      if (!(it172.label == 1)) continue;
      rt.tick();
      const zf::Label h173 = it172.label;
      const zf::S t174 = it172.target;
      zf::S s177;
      {
        zf::Acc acc181(st);
        for (zf::Arcs it178(st, t174); it178.next();) {
          if (!(it178.label == 1)) continue;
          rt.tick();
          const zf::Label h179 = it178.label;
          const zf::S t180 = it178.target;
          const zf::S s183 = r4(rt, K1, t180, M[0]);
          const zf::S r182 = s183;
          acc181.add(r182);
        }
        s177 = acc181.done();
      }
      zf::S s184;
      {
        zf::Acc acc188(st);
        for (zf::Arcs it185(st, t174); it185.next();) {
          if (!(it185.label == 2)) continue;
          rt.tick();
          const zf::Label h186 = it185.label;
          const zf::S t187 = it185.target;
          zf::S s190;
          {
            zf::Acc acc194(st);
            for (zf::Arcs it191(st, t187); it191.next();) {
              if (!(it191.label == 1)) continue;
              rt.tick();
              const zf::Label h192 = it191.label;
              const zf::S t193 = it191.target;
              zf::S s196;
              {
                zf::Acc acc200(st);
                for (zf::Arcs it197(st, t193); it197.next();) {
                  if (!(it197.label == 1)) continue;
                  rt.tick();
                  const zf::Label h198 = it197.label;
                  const zf::S t199 = it197.target;
                  zf::S s202;
                  {
                    zf::Acc acc206(st);
                    for (zf::Arcs it203(st, t199); it203.next();) {
                      if (!(it203.label == 2)) continue;
                      rt.tick();
                      const zf::Label h204 = it203.label;
                      const zf::S t205 = it203.target;
                      zf::S s208;
                      {
                        zf::Acc acc212(st);
                        for (zf::Arcs it209(st, t205); it209.next();) {
                          if (!(it209.label == 2)) continue;
                          rt.tick();
                          const zf::Label h210 = it209.label;
                          const zf::S t211 = it209.target;
                          const zf::S s214 = r5(rt, K2, t211, M[0]);
                          const zf::S r213 = s214;
                          acc212.add(r213);
                        }
                        s208 = acc212.done();
                      }
                      const zf::S r207 = s208;
                      acc206.add(r207);
                    }
                    s202 = acc206.done();
                  }
                  const zf::S r201 = s202;
                  acc200.add(r201);
                }
                s196 = acc200.done();
              }
              zf::S s215;
              {
                zf::Acc acc219(st);
                for (zf::Arcs it216(st, t193); it216.next();) {
                  if (!(it216.label == 2)) continue;
                  rt.tick();
                  const zf::Label h217 = it216.label;
                  const zf::S t218 = it216.target;
                  zf::S s221;
                  {
                    zf::Acc acc225(st);
                    for (zf::Arcs it222(st, t218); it222.next();) {
                      if (!(it222.label == 2)) continue;
                      rt.tick();
                      const zf::Label h223 = it222.label;
                      const zf::S t224 = it222.target;
                      const zf::S s227 = r5(rt, K3, t224, M[0]);
                      const zf::S r226 = s227;
                      acc225.add(r226);
                    }
                    s221 = acc225.done();
                  }
                  const zf::S r220 = s221;
                  acc219.add(r220);
                }
                s215 = acc219.done();
              }
              const zf::S r195 = zf::mat(st, zf::uni(zf::base(s196), zf::base(s215)));
              acc194.add(r195);
            }
            s190 = acc194.done();
          }
          zf::S s228;
          {
            zf::Acc acc232(st);
            for (zf::Arcs it229(st, t187); it229.next();) {
              if (!(it229.label == 2)) continue;
              rt.tick();
              const zf::Label h230 = it229.label;
              const zf::S t231 = it229.target;
              const zf::S s234 = r5(rt, K4, t231, M[0]);
              const zf::S r233 = s234;
              acc232.add(r233);
            }
            s228 = acc232.done();
          }
          const zf::S r189 = zf::mat(st, zf::uni(zf::base(s190), zf::base(s228)));
          acc188.add(r189);
        }
        s184 = acc188.done();
      }
      const zf::S r176 = zf::mat(st, zf::uni(zf::base(s177), zf::base(s184)));
      acc175.add(r176);
    }
    s86 = acc175.done();
  }
  zf::S s235;
  {
    zf::Acc acc239(st);
    for (zf::Arcs it236(st, s171); it236.next();) {
      if (!(it236.label == 2)) continue;
      rt.tick();
      const zf::Label h237 = it236.label;
      const zf::S t238 = it236.target;
      zf::S s241;
      {
        zf::Acc acc245(st);
        for (zf::Arcs it242(st, t238); it242.next();) {
          if (!(it242.label == 1)) continue;
          rt.tick();
          const zf::Label h243 = it242.label;
          const zf::S t244 = it242.target;
          const zf::S s247 = r4(rt, K5, t244, M[0]);
          const zf::S r246 = s247;
          acc245.add(r246);
        }
        s241 = acc245.done();
      }
      zf::S s248;
      {
        zf::Acc acc252(st);
        for (zf::Arcs it249(st, t238); it249.next();) {
          if (!(it249.label == 2)) continue;
          rt.tick();
          const zf::Label h250 = it249.label;
          const zf::S t251 = it249.target;
          const zf::S s254 = r5(rt, K0, t251, M[0]);
          const zf::S r253 = s254;
          acc252.add(r253);
        }
        s248 = acc252.done();
      }
      const zf::S r240 = zf::mat(st, zf::uni(zf::base(s241), zf::base(s248)));
      acc239.add(r240);
    }
    s235 = acc239.done();
  }
  const zf::S s255 = zf::mat(st, zf::union_of({s1, s66, s86, s235}));
  return zf::mat(st, zf::wrap(zf::base(s255), K0));
}
}

static const zf::Program programs[] = {
  {"57978628cc16bf136a22", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
