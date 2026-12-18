// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 8c926d02b8ca1792a062
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1};
static const zf::Path K1{1, 2, 1, 1, 2, 2};
static const zf::Path K2{1, 1, 1, 2, 2};
static const zf::Path K3{1, 2, 2};
static const zf::Path K4{1, 2, 1, 2, 2};
static const zf::Path K5{1, 1, 2, 2};
static const zf::Path K6{2, 2};
static const zf::Path K7{2, 1};
static const zf::Path K8{2, 1, 2, 2};
static const zf::Path K9{1, 2, 1};
static const zf::Path K10{1};
static const zf::Label L0d[] = {1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2};
static const uint32_t L0e[] = {5, 9, 14, 17};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {0};
static const uint32_t L1e[] = {0};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2};
static const uint32_t L2e[] = {10, 19, 27, 37, 46, 56, 64, 71, 79, 85};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 2, 2};
static const uint32_t L3e[] = {3};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2};
static const uint32_t L4e[] = {14, 28, 41, 55, 69, 80, 95, 107, 120, 135, 150, 162, 176, 188, 200, 208};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 2, 2};
static const uint32_t L5e[] = {16, 30, 44, 58, 72, 88, 101, 112, 125, 137};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {2, 2};
static const uint32_t L6e[] = {2};
static zf::S L6 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s340;
  {
    zf::Acc acc344(st);
    for (zf::Arcs it341(st, b0); it341.next();) {
      if (!(it341.label == 1)) continue;
      rt.tick();
      const zf::Label h342 = it341.label;
      const zf::S t343 = it341.target;
      zf::S s346;
      {
        zf::Acc acc350(st);
        for (zf::Arcs it347(st, t343); it347.next();) {
          if (!(it347.label == 1)) continue;
          rt.tick();
          const zf::Label h348 = it347.label;
          const zf::S t349 = it347.target;
          zf::S s352;
          {
            zf::Acc acc356(st);
            for (zf::Arcs it353(st, t349); it353.next();) {
              if (!(it353.label == 2)) continue;
              rt.tick();
              const zf::Label h354 = it353.label;
              const zf::S t355 = it353.target;
              const zf::S s358 = zf::has_depth_in(st, t355, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r357 = s358;
              acc356.add(r357);
            }
            s352 = acc356.done();
          }
          const zf::S r351 = s352;
          acc350.add(r351);
        }
        s346 = acc350.done();
      }
      const zf::Path p359 = zf::Path::cat(a0, K5);
      const zf::S s360 = r1(rt, p359, K2, K3);
      zf::S s361;
      {
        zf::Acc acc365(st);
        for (zf::Arcs it362(st, t343); it362.next();) {
          if (!(it362.label == 2)) continue;
          rt.tick();
          const zf::Label h363 = it362.label;
          const zf::S t364 = it362.target;
          const zf::S s367 = zf::has_depth_in(st, t364, 1, {2}, true) ? L1 : zf::kEmpty;
          const zf::S r366 = s367;
          acc365.add(r366);
        }
        s361 = acc365.done();
      }
      const zf::Path p368 = zf::Path::cat(a0, K3);
      const zf::S s369 = r1(rt, p368, K2, K3);
      const zf::S r345 = zf::mat(st, zf::uni(zf::cat(zf::base(s346), zf::mat(st, zf::wrap(zf::base(s360), p359))), zf::cat(zf::base(s361), zf::mat(st, zf::wrap(zf::base(s369), p368)))));
      acc344.add(r345);
    }
    s340 = acc344.done();
  }
  zf::S s370;
  {
    zf::Acc acc374(st);
    for (zf::Arcs it371(st, b0); it371.next();) {
      if (!(it371.label == 2)) continue;
      rt.tick();
      const zf::Label h372 = it371.label;
      const zf::S t373 = it371.target;
      zf::S s376;
      {
        zf::Acc acc380(st);
        for (zf::Arcs it377(st, t373); it377.next();) {
          if (!(it377.label == 1)) continue;
          rt.tick();
          const zf::Label h378 = it377.label;
          const zf::S t379 = it377.target;
          zf::S s382;
          {
            zf::Acc acc386(st);
            for (zf::Arcs it383(st, t379); it383.next();) {
              if (!(it383.label == 2)) continue;
              rt.tick();
              const zf::Label h384 = it383.label;
              const zf::S t385 = it383.target;
              const zf::S s388 = zf::has_depth_in(st, t385, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r387 = s388;
              acc386.add(r387);
            }
            s382 = acc386.done();
          }
          const zf::S r381 = s382;
          acc380.add(r381);
        }
        s376 = acc380.done();
      }
      const zf::Path p389 = zf::Path::cat(a0, K8);
      const zf::S s390 = r1(rt, p389, K2, K3);
      zf::S s391 = zf::kEmpty;
      if (zf::has_depth_in(st, t373, 1, {2}, true)) {
        const zf::Path p392 = zf::Path::cat(a0, K6);
        const zf::S s393 = r1(rt, p392, K2, K3);
        s391 = zf::mat(st, zf::wrap(zf::base(s393), p392));
      }
      const zf::S r375 = zf::mat(st, zf::uni(zf::cat(zf::base(s376), zf::mat(st, zf::wrap(zf::base(s390), p389))), zf::base(s391)));
      acc374.add(r375);
    }
    s370 = acc374.done();
  }
  return zf::mat(st, zf::uni(zf::base(s340), zf::base(s370)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s395 = st.unwrap(L2, a2);
  zf::S s394;
  {
    zf::Acc acc399(st);
    for (zf::Arcs it396(st, s395); it396.next();) {
      if (!(it396.label == 1)) continue;
      rt.tick();
      const zf::Label h397 = it396.label;
      const zf::S t398 = it396.target;
      zf::S s401;
      {
        zf::Acc acc405(st);
        for (zf::Arcs it402(st, t398); it402.next();) {
          if (!(it402.label == 1)) continue;
          rt.tick();
          const zf::Label h403 = it402.label;
          const zf::S t404 = it402.target;
          const zf::S s407 = r8(rt, K0, a1, a0, t404);
          const zf::S r406 = s407;
          acc405.add(r406);
        }
        s401 = acc405.done();
      }
      zf::S s408;
      {
        zf::Acc acc412(st);
        for (zf::Arcs it409(st, t398); it409.next();) {
          if (!(it409.label == 2)) continue;
          rt.tick();
          const zf::Label h410 = it409.label;
          const zf::S t411 = it409.target;
          zf::S s414;
          {
            zf::Acc acc418(st);
            for (zf::Arcs it415(st, t411); it415.next();) {
              if (!(it415.label == 1)) continue;
              rt.tick();
              const zf::Label h416 = it415.label;
              const zf::S t417 = it415.target;
              const zf::S s420 = r9(rt, K9, a1, a0, t417);
              const zf::S r419 = s420;
              acc418.add(r419);
            }
            s414 = acc418.done();
          }
          zf::S s421 = zf::kEmpty;
          if (zf::has_depth_in(st, t411, 1, {2}, true)) {
            const zf::Path p422 = zf::Path::cat(K3, a0);
            const zf::Path p423 = zf::Path::cat(a1, K3);
            const zf::S s424 = st.unwrap(L4, p423);
            const zf::S s425 = st.unwrap(L5, p423);
            const zf::Path p426 = zf::Path::cat(a0, K3);
            const zf::S s427 = st.unwrap(L4, p426);
            const zf::S s428 = st.unwrap(L5, p426);
            s421 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L3), a1)), zf::mat(st, zf::single(st, p422)), zf::mat(st, zf::cat(zf::uni(zf::base(s424), zf::base(s425)), zf::mat(st, zf::uni(zf::base(s427), zf::base(s428)))))}));
          }
          const zf::S r413 = zf::mat(st, zf::uni(zf::base(s414), zf::base(s421)));
          acc412.add(r413);
        }
        s408 = acc412.done();
      }
      const zf::S r400 = zf::mat(st, zf::uni(zf::base(s401), zf::base(s408)));
      acc399.add(r400);
    }
    s394 = acc399.done();
  }
  zf::S s429;
  {
    zf::Acc acc433(st);
    for (zf::Arcs it430(st, s395); it430.next();) {
      if (!(it430.label == 2)) continue;
      rt.tick();
      const zf::Label h431 = it430.label;
      const zf::S t432 = it430.target;
      zf::S s435;
      {
        zf::Acc acc439(st);
        for (zf::Arcs it436(st, t432); it436.next();) {
          if (!(it436.label == 1)) continue;
          rt.tick();
          const zf::Label h437 = it436.label;
          const zf::S t438 = it436.target;
          const zf::S s441 = r8(rt, K7, a1, a0, t438);
          const zf::S r440 = s441;
          acc439.add(r440);
        }
        s435 = acc439.done();
      }
      zf::S s442 = zf::kEmpty;
      if (zf::has_depth_in(st, t432, 1, {2}, true)) {
        const zf::Path p443 = zf::Path::cat(K6, a0);
        const zf::Path p444 = zf::Path::cat(a1, K6);
        const zf::S s445 = st.unwrap(L4, p444);
        const zf::S s446 = st.unwrap(L5, p444);
        const zf::Path p447 = zf::Path::cat(a0, K6);
        const zf::S s448 = st.unwrap(L4, p447);
        const zf::S s449 = st.unwrap(L5, p447);
        s442 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L6), a1)), zf::mat(st, zf::single(st, p443)), zf::mat(st, zf::cat(zf::uni(zf::base(s445), zf::base(s446)), zf::mat(st, zf::uni(zf::base(s448), zf::base(s449)))))}));
      }
      const zf::S r434 = zf::mat(st, zf::uni(zf::base(s435), zf::base(s442)));
      acc433.add(r434);
    }
    s429 = acc433.done();
  }
  return zf::mat(st, zf::inter(zf::uni(zf::base(s394), zf::base(s429)), zf::cat(zf::base(s395), s395)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s450;
  {
    zf::Acc acc454(st);
    for (zf::Arcs it451(st, b0); it451.next();) {
      if (!(it451.label == 1)) continue;
      rt.tick();
      const zf::Label h452 = it451.label;
      const zf::S t453 = it451.target;
      zf::S s456;
      {
        zf::Acc acc460(st);
        for (zf::Arcs it457(st, t453); it457.next();) {
          if (!(it457.label == 1)) continue;
          rt.tick();
          const zf::Label h458 = it457.label;
          const zf::S t459 = it457.target;
          zf::S s462;
          {
            zf::Acc acc466(st);
            for (zf::Arcs it463(st, t459); it463.next();) {
              if (!(it463.label == 2)) continue;
              rt.tick();
              const zf::Label h464 = it463.label;
              const zf::S t465 = it463.target;
              zf::S s468;
              {
                zf::Acc acc472(st);
                for (zf::Arcs it469(st, t465); it469.next();) {
                  if (!(it469.label == 2)) continue;
                  rt.tick();
                  const zf::Label h470 = it469.label;
                  const zf::S t471 = it469.target;
                  const zf::Path p474 = zf::Path::cat(a0, K5);
                  const zf::S s475 = r3(rt, p474, t471, b1, b2, b3, b4);
                  const zf::S r473 = s475;
                  acc472.add(r473);
                }
                s468 = acc472.done();
              }
              const zf::S r467 = s468;
              acc466.add(r467);
            }
            s462 = acc466.done();
          }
          const zf::S r461 = s462;
          acc460.add(r461);
        }
        s456 = acc460.done();
      }
      zf::S s476;
      {
        zf::Acc acc480(st);
        for (zf::Arcs it477(st, t453); it477.next();) {
          if (!(it477.label == 2)) continue;
          rt.tick();
          const zf::Label h478 = it477.label;
          const zf::S t479 = it477.target;
          zf::S s482;
          {
            zf::Acc acc486(st);
            for (zf::Arcs it483(st, t479); it483.next();) {
              if (!(it483.label == 2)) continue;
              rt.tick();
              const zf::Label h484 = it483.label;
              const zf::S t485 = it483.target;
              const zf::Path p488 = zf::Path::cat(a0, K3);
              const zf::S s489 = r3(rt, p488, t485, b1, b2, b3, b4);
              const zf::S r487 = s489;
              acc486.add(r487);
            }
            s482 = acc486.done();
          }
          const zf::S r481 = s482;
          acc480.add(r481);
        }
        s476 = acc480.done();
      }
      const zf::S r455 = zf::mat(st, zf::uni(zf::base(s456), zf::base(s476)));
      acc454.add(r455);
    }
    s450 = acc454.done();
  }
  zf::S s490;
  {
    zf::Acc acc494(st);
    for (zf::Arcs it491(st, b0); it491.next();) {
      if (!(it491.label == 2)) continue;
      rt.tick();
      const zf::Label h492 = it491.label;
      const zf::S t493 = it491.target;
      zf::S s496;
      {
        zf::Acc acc500(st);
        for (zf::Arcs it497(st, t493); it497.next();) {
          if (!(it497.label == 1)) continue;
          rt.tick();
          const zf::Label h498 = it497.label;
          const zf::S t499 = it497.target;
          zf::S s502;
          {
            zf::Acc acc506(st);
            for (zf::Arcs it503(st, t499); it503.next();) {
              if (!(it503.label == 2)) continue;
              rt.tick();
              const zf::Label h504 = it503.label;
              const zf::S t505 = it503.target;
              zf::S s508;
              {
                zf::Acc acc512(st);
                for (zf::Arcs it509(st, t505); it509.next();) {
                  if (!(it509.label == 2)) continue;
                  rt.tick();
                  const zf::Label h510 = it509.label;
                  const zf::S t511 = it509.target;
                  const zf::Path p514 = zf::Path::cat(a0, K8);
                  const zf::S s515 = r3(rt, p514, t511, b1, b2, b3, b4);
                  const zf::S r513 = s515;
                  acc512.add(r513);
                }
                s508 = acc512.done();
              }
              const zf::S r507 = s508;
              acc506.add(r507);
            }
            s502 = acc506.done();
          }
          const zf::S r501 = s502;
          acc500.add(r501);
        }
        s496 = acc500.done();
      }
      zf::S s516;
      {
        zf::Acc acc520(st);
        for (zf::Arcs it517(st, t493); it517.next();) {
          if (!(it517.label == 2)) continue;
          rt.tick();
          const zf::Label h518 = it517.label;
          const zf::S t519 = it517.target;
          const zf::Path p522 = zf::Path::cat(a0, K6);
          const zf::S s523 = r3(rt, p522, t519, b1, b2, b3, b4);
          const zf::S r521 = s523;
          acc520.add(r521);
        }
        s516 = acc520.done();
      }
      const zf::S r495 = zf::mat(st, zf::uni(zf::base(s496), zf::base(s516)));
      acc494.add(r495);
    }
    s490 = acc494.done();
  }
  return zf::mat(st, zf::uni(zf::base(s450), zf::base(s490)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s525 = st.unwrap(b0, K5);
  const zf::S s526 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s525)));
  zf::S s524;
  {
    zf::Acc acc530(st);
    for (zf::Arcs it527(st, s526); it527.next();) {
      if (!(it527.label == 1)) continue;
      rt.tick();
      const zf::Label h528 = it527.label;
      const zf::S t529 = it527.target;
      zf::S s532;
      {
        zf::Acc acc536(st);
        for (zf::Arcs it533(st, t529); it533.next();) {
          if (!(it533.label == 1)) continue;
          rt.tick();
          const zf::Label h534 = it533.label;
          const zf::S t535 = it533.target;
          const zf::S s538 = r10(rt, K0, a0, t535, b0);
          const zf::S r537 = s538;
          acc536.add(r537);
        }
        s532 = acc536.done();
      }
      zf::S s539;
      {
        zf::Acc acc543(st);
        for (zf::Arcs it540(st, t529); it540.next();) {
          if (!(it540.label == 2)) continue;
          rt.tick();
          const zf::Label h541 = it540.label;
          const zf::S t542 = it540.target;
          zf::S s545;
          {
            zf::Acc acc549(st);
            for (zf::Arcs it546(st, t542); it546.next();) {
              if (!(it546.label == 1)) continue;
              rt.tick();
              const zf::Label h547 = it546.label;
              const zf::S t548 = it546.target;
              zf::S s551;
              {
                zf::Acc acc555(st);
                for (zf::Arcs it552(st, t548); it552.next();) {
                  if (!(it552.label == 1)) continue;
                  rt.tick();
                  const zf::Label h553 = it552.label;
                  const zf::S t554 = it552.target;
                  zf::S s557;
                  {
                    zf::Acc acc561(st);
                    for (zf::Arcs it558(st, t554); it558.next();) {
                      if (!(it558.label == 2)) continue;
                      rt.tick();
                      const zf::Label h559 = it558.label;
                      const zf::S t560 = it558.target;
                      const zf::S s563 = zf::has_depth_in(st, t560, 1, {2}, true) ? L1 : zf::kEmpty;
                      const zf::S r562 = s563;
                      acc561.add(r562);
                    }
                    s557 = acc561.done();
                  }
                  const zf::S r556 = s557;
                  acc555.add(r556);
                }
                s551 = acc555.done();
              }
              const zf::S s564 = zf::mat(st, zf::uni(zf::base(b1), zf::base(b0)));
              const zf::Path p565 = zf::Path::cat(K1, a0);
              zf::S s566;
              {
                zf::Acc acc570(st);
                for (zf::Arcs it567(st, t548); it567.next();) {
                  if (!(it567.label == 2)) continue;
                  rt.tick();
                  const zf::Label h568 = it567.label;
                  const zf::S t569 = it567.target;
                  const zf::S s572 = zf::has_depth_in(st, t569, 1, {2}, true) ? L1 : zf::kEmpty;
                  const zf::S r571 = s572;
                  acc570.add(r571);
                }
                s566 = acc570.done();
              }
              const zf::S s573 = zf::mat(st, zf::uni(zf::base(b2), zf::base(b0)));
              const zf::Path p574 = zf::Path::cat(K4, a0);
              const zf::S r550 = zf::mat(st, zf::uni(zf::cat(zf::base(s551), zf::mat(st, zf::wrap(zf::base(s564), p565))), zf::cat(zf::base(s566), zf::mat(st, zf::wrap(zf::base(s573), p574)))));
              acc549.add(r550);
            }
            s545 = acc549.done();
          }
          zf::S s575 = zf::kEmpty;
          if (zf::has_depth_in(st, t542, 1, {2}, true)) {
            const zf::S s576 = zf::mat(st, zf::uni(zf::base(b3), zf::base(b0)));
            const zf::Path p577 = zf::Path::cat(K3, a0);
            s575 = zf::mat(st, zf::wrap(zf::base(s576), p577));
          }
          const zf::S r544 = zf::mat(st, zf::uni(zf::base(s545), zf::base(s575)));
          acc543.add(r544);
        }
        s539 = acc543.done();
      }
      const zf::S r531 = zf::mat(st, zf::uni(zf::base(s532), zf::base(s539)));
      acc530.add(r531);
    }
    s524 = acc530.done();
  }
  zf::S s578;
  {
    zf::Acc acc582(st);
    for (zf::Arcs it579(st, s526); it579.next();) {
      if (!(it579.label == 2)) continue;
      rt.tick();
      const zf::Label h580 = it579.label;
      const zf::S t581 = it579.target;
      zf::S s584;
      {
        zf::Acc acc588(st);
        for (zf::Arcs it585(st, t581); it585.next();) {
          if (!(it585.label == 1)) continue;
          rt.tick();
          const zf::Label h586 = it585.label;
          const zf::S t587 = it585.target;
          const zf::S s590 = r10(rt, K7, a0, t587, b0);
          const zf::S r589 = s590;
          acc588.add(r589);
        }
        s584 = acc588.done();
      }
      zf::S s591 = zf::kEmpty;
      if (zf::has_depth_in(st, t581, 1, {2}, true)) {
        const zf::S s592 = zf::mat(st, zf::uni(zf::base(b4), zf::base(b0)));
        const zf::Path p593 = zf::Path::cat(K6, a0);
        s591 = zf::mat(st, zf::wrap(zf::base(s592), p593));
      }
      const zf::S r583 = zf::mat(st, zf::uni(zf::base(s584), zf::base(s591)));
      acc582.add(r583);
    }
    s578 = acc582.done();
  }
  return zf::mat(st, zf::uni(zf::base(s524), zf::base(s578)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s594;
  {
    zf::Acc acc598(st);
    for (zf::Arcs it595(st, b0); it595.next();) {
      if (!(it595.label == 1)) continue;
      rt.tick();
      const zf::Label h596 = it595.label;
      const zf::S t597 = it595.target;
      zf::S s600;
      {
        zf::Acc acc604(st);
        for (zf::Arcs it601(st, t597); it601.next();) {
          if (!(it601.label == 1)) continue;
          rt.tick();
          const zf::Label h602 = it601.label;
          const zf::S t603 = it601.target;
          zf::S s606;
          {
            zf::Acc acc610(st);
            for (zf::Arcs it607(st, t603); it607.next();) {
              if (!(it607.label == 2)) continue;
              rt.tick();
              const zf::Label h608 = it607.label;
              const zf::S t609 = it607.target;
              zf::S s612;
              {
                zf::Acc acc616(st);
                for (zf::Arcs it613(st, t609); it613.next();) {
                  if (!(it613.label == 2)) continue;
                  rt.tick();
                  const zf::Label h614 = it613.label;
                  const zf::S t615 = it613.target;
                  const zf::Path p618 = zf::Path::cat(a0, K5);
                  const zf::S s619 = r5(rt, p618, t615, b1, b2, b3, b4);
                  const zf::S r617 = s619;
                  acc616.add(r617);
                }
                s612 = acc616.done();
              }
              const zf::S r611 = s612;
              acc610.add(r611);
            }
            s606 = acc610.done();
          }
          const zf::S r605 = s606;
          acc604.add(r605);
        }
        s600 = acc604.done();
      }
      zf::S s620;
      {
        zf::Acc acc624(st);
        for (zf::Arcs it621(st, t597); it621.next();) {
          if (!(it621.label == 2)) continue;
          rt.tick();
          const zf::Label h622 = it621.label;
          const zf::S t623 = it621.target;
          zf::S s626;
          {
            zf::Acc acc630(st);
            for (zf::Arcs it627(st, t623); it627.next();) {
              if (!(it627.label == 2)) continue;
              rt.tick();
              const zf::Label h628 = it627.label;
              const zf::S t629 = it627.target;
              const zf::Path p632 = zf::Path::cat(a0, K3);
              const zf::S s633 = r5(rt, p632, t629, b1, b2, b3, b4);
              const zf::S r631 = s633;
              acc630.add(r631);
            }
            s626 = acc630.done();
          }
          const zf::S r625 = s626;
          acc624.add(r625);
        }
        s620 = acc624.done();
      }
      const zf::S r599 = zf::mat(st, zf::uni(zf::base(s600), zf::base(s620)));
      acc598.add(r599);
    }
    s594 = acc598.done();
  }
  zf::S s634;
  {
    zf::Acc acc638(st);
    for (zf::Arcs it635(st, b0); it635.next();) {
      if (!(it635.label == 2)) continue;
      rt.tick();
      const zf::Label h636 = it635.label;
      const zf::S t637 = it635.target;
      zf::S s640;
      {
        zf::Acc acc644(st);
        for (zf::Arcs it641(st, t637); it641.next();) {
          if (!(it641.label == 1)) continue;
          rt.tick();
          const zf::Label h642 = it641.label;
          const zf::S t643 = it641.target;
          zf::S s646;
          {
            zf::Acc acc650(st);
            for (zf::Arcs it647(st, t643); it647.next();) {
              if (!(it647.label == 2)) continue;
              rt.tick();
              const zf::Label h648 = it647.label;
              const zf::S t649 = it647.target;
              zf::S s652;
              {
                zf::Acc acc656(st);
                for (zf::Arcs it653(st, t649); it653.next();) {
                  if (!(it653.label == 2)) continue;
                  rt.tick();
                  const zf::Label h654 = it653.label;
                  const zf::S t655 = it653.target;
                  const zf::Path p658 = zf::Path::cat(a0, K8);
                  const zf::S s659 = r5(rt, p658, t655, b1, b2, b3, b4);
                  const zf::S r657 = s659;
                  acc656.add(r657);
                }
                s652 = acc656.done();
              }
              const zf::S r651 = s652;
              acc650.add(r651);
            }
            s646 = acc650.done();
          }
          const zf::S r645 = s646;
          acc644.add(r645);
        }
        s640 = acc644.done();
      }
      zf::S s660;
      {
        zf::Acc acc664(st);
        for (zf::Arcs it661(st, t637); it661.next();) {
          if (!(it661.label == 2)) continue;
          rt.tick();
          const zf::Label h662 = it661.label;
          const zf::S t663 = it661.target;
          const zf::Path p666 = zf::Path::cat(a0, K6);
          const zf::S s667 = r5(rt, p666, t663, b1, b2, b3, b4);
          const zf::S r665 = s667;
          acc664.add(r665);
        }
        s660 = acc664.done();
      }
      const zf::S r639 = zf::mat(st, zf::uni(zf::base(s640), zf::base(s660)));
      acc638.add(r639);
    }
    s634 = acc638.done();
  }
  return zf::mat(st, zf::uni(zf::base(s594), zf::base(s634)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s668;
  {
    zf::Acc acc672(st);
    for (zf::Arcs it669(st, b0); it669.next();) {
      if (!(it669.label == 1)) continue;
      rt.tick();
      const zf::Label h670 = it669.label;
      const zf::S t671 = it669.target;
      zf::S s674;
      {
        zf::Acc acc678(st);
        for (zf::Arcs it675(st, t671); it675.next();) {
          if (!(it675.label == 1)) continue;
          rt.tick();
          const zf::Label h676 = it675.label;
          const zf::S t677 = it675.target;
          const zf::S s680 = r11(rt, K0, a0, t677, b1, b2, b3, b4);
          const zf::S r679 = s680;
          acc678.add(r679);
        }
        s674 = acc678.done();
      }
      zf::S s681;
      {
        zf::Acc acc685(st);
        for (zf::Arcs it682(st, t671); it682.next();) {
          if (!(it682.label == 2)) continue;
          rt.tick();
          const zf::Label h683 = it682.label;
          const zf::S t684 = it682.target;
          zf::S s687;
          {
            zf::Acc acc691(st);
            for (zf::Arcs it688(st, t684); it688.next();) {
              if (!(it688.label == 1)) continue;
              rt.tick();
              const zf::Label h689 = it688.label;
              const zf::S t690 = it688.target;
              zf::S s693;
              {
                zf::Acc acc697(st);
                for (zf::Arcs it694(st, t690); it694.next();) {
                  if (!(it694.label == 1)) continue;
                  rt.tick();
                  const zf::Label h695 = it694.label;
                  const zf::S t696 = it694.target;
                  zf::S s699;
                  {
                    zf::Acc acc703(st);
                    for (zf::Arcs it700(st, t696); it700.next();) {
                      if (!(it700.label == 2)) continue;
                      rt.tick();
                      const zf::Label h701 = it700.label;
                      const zf::S t702 = it700.target;
                      zf::S s705;
                      {
                        zf::Acc acc709(st);
                        for (zf::Arcs it706(st, t702); it706.next();) {
                          if (!(it706.label == 2)) continue;
                          rt.tick();
                          const zf::Label h707 = it706.label;
                          const zf::S t708 = it706.target;
                          const zf::S s711 = r12(rt, K1, a0, t708, b1, b2, b3, b4);
                          const zf::S r710 = s711;
                          acc709.add(r710);
                        }
                        s705 = acc709.done();
                      }
                      const zf::S r704 = s705;
                      acc703.add(r704);
                    }
                    s699 = acc703.done();
                  }
                  const zf::S r698 = s699;
                  acc697.add(r698);
                }
                s693 = acc697.done();
              }
              zf::S s712;
              {
                zf::Acc acc716(st);
                for (zf::Arcs it713(st, t690); it713.next();) {
                  if (!(it713.label == 2)) continue;
                  rt.tick();
                  const zf::Label h714 = it713.label;
                  const zf::S t715 = it713.target;
                  zf::S s718;
                  {
                    zf::Acc acc722(st);
                    for (zf::Arcs it719(st, t715); it719.next();) {
                      if (!(it719.label == 2)) continue;
                      rt.tick();
                      const zf::Label h720 = it719.label;
                      const zf::S t721 = it719.target;
                      const zf::S s724 = r12(rt, K4, a0, t721, b1, b2, b3, b4);
                      const zf::S r723 = s724;
                      acc722.add(r723);
                    }
                    s718 = acc722.done();
                  }
                  const zf::S r717 = s718;
                  acc716.add(r717);
                }
                s712 = acc716.done();
              }
              const zf::S r692 = zf::mat(st, zf::uni(zf::base(s693), zf::base(s712)));
              acc691.add(r692);
            }
            s687 = acc691.done();
          }
          zf::S s725;
          {
            zf::Acc acc729(st);
            for (zf::Arcs it726(st, t684); it726.next();) {
              if (!(it726.label == 2)) continue;
              rt.tick();
              const zf::Label h727 = it726.label;
              const zf::S t728 = it726.target;
              const zf::S s731 = r12(rt, K3, a0, t728, b1, b2, b3, b4);
              const zf::S r730 = s731;
              acc729.add(r730);
            }
            s725 = acc729.done();
          }
          const zf::S r686 = zf::mat(st, zf::uni(zf::base(s687), zf::base(s725)));
          acc685.add(r686);
        }
        s681 = acc685.done();
      }
      const zf::S r673 = zf::mat(st, zf::uni(zf::base(s674), zf::base(s681)));
      acc672.add(r673);
    }
    s668 = acc672.done();
  }
  zf::S s732;
  {
    zf::Acc acc736(st);
    for (zf::Arcs it733(st, b0); it733.next();) {
      if (!(it733.label == 2)) continue;
      rt.tick();
      const zf::Label h734 = it733.label;
      const zf::S t735 = it733.target;
      zf::S s738;
      {
        zf::Acc acc742(st);
        for (zf::Arcs it739(st, t735); it739.next();) {
          if (!(it739.label == 1)) continue;
          rt.tick();
          const zf::Label h740 = it739.label;
          const zf::S t741 = it739.target;
          const zf::S s744 = r11(rt, K7, a0, t741, b1, b2, b3, b4);
          const zf::S r743 = s744;
          acc742.add(r743);
        }
        s738 = acc742.done();
      }
      zf::S s745;
      {
        zf::Acc acc749(st);
        for (zf::Arcs it746(st, t735); it746.next();) {
          if (!(it746.label == 2)) continue;
          rt.tick();
          const zf::Label h747 = it746.label;
          const zf::S t748 = it746.target;
          const zf::S s751 = r12(rt, K6, a0, t748, b1, b2, b3, b4);
          const zf::S r750 = s751;
          acc749.add(r750);
        }
        s745 = acc749.done();
      }
      const zf::S r737 = zf::mat(st, zf::uni(zf::base(s738), zf::base(s745)));
      acc736.add(r737);
    }
    s732 = acc736.done();
  }
  return zf::mat(st, zf::uni(zf::base(s668), zf::base(s732)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s752;
  {
    zf::Acc acc756(st);
    for (zf::Arcs it753(st, b0); it753.next();) {
      if (!(it753.label == 1)) continue;
      rt.tick();
      const zf::Label h754 = it753.label;
      const zf::S t755 = it753.target;
      zf::S s758;
      {
        zf::Acc acc762(st);
        for (zf::Arcs it759(st, t755); it759.next();) {
          if (!(it759.label == 1)) continue;
          rt.tick();
          const zf::Label h760 = it759.label;
          const zf::S t761 = it759.target;
          zf::S s764;
          {
            zf::Acc acc768(st);
            for (zf::Arcs it765(st, t761); it765.next();) {
              if (!(it765.label == 2)) continue;
              rt.tick();
              const zf::Label h766 = it765.label;
              const zf::S t767 = it765.target;
              zf::S s770;
              {
                zf::Acc acc774(st);
                for (zf::Arcs it771(st, t767); it771.next();) {
                  if (!(it771.label == 2)) continue;
                  rt.tick();
                  const zf::Label h772 = it771.label;
                  const zf::S t773 = it771.target;
                  const zf::Path p776 = zf::Path::cat(a0, K5);
                  const zf::S s777 = r7(rt, p776, t773, b1, b2, b3, b4);
                  const zf::S r775 = s777;
                  acc774.add(r775);
                }
                s770 = acc774.done();
              }
              const zf::S r769 = s770;
              acc768.add(r769);
            }
            s764 = acc768.done();
          }
          const zf::S r763 = s764;
          acc762.add(r763);
        }
        s758 = acc762.done();
      }
      zf::S s778;
      {
        zf::Acc acc782(st);
        for (zf::Arcs it779(st, t755); it779.next();) {
          if (!(it779.label == 2)) continue;
          rt.tick();
          const zf::Label h780 = it779.label;
          const zf::S t781 = it779.target;
          zf::S s784;
          {
            zf::Acc acc788(st);
            for (zf::Arcs it785(st, t781); it785.next();) {
              if (!(it785.label == 2)) continue;
              rt.tick();
              const zf::Label h786 = it785.label;
              const zf::S t787 = it785.target;
              const zf::Path p790 = zf::Path::cat(a0, K3);
              const zf::S s791 = r7(rt, p790, t787, b1, b2, b3, b4);
              const zf::S r789 = s791;
              acc788.add(r789);
            }
            s784 = acc788.done();
          }
          const zf::S r783 = s784;
          acc782.add(r783);
        }
        s778 = acc782.done();
      }
      const zf::S r757 = zf::mat(st, zf::uni(zf::base(s758), zf::base(s778)));
      acc756.add(r757);
    }
    s752 = acc756.done();
  }
  zf::S s792;
  {
    zf::Acc acc796(st);
    for (zf::Arcs it793(st, b0); it793.next();) {
      if (!(it793.label == 2)) continue;
      rt.tick();
      const zf::Label h794 = it793.label;
      const zf::S t795 = it793.target;
      zf::S s798;
      {
        zf::Acc acc802(st);
        for (zf::Arcs it799(st, t795); it799.next();) {
          if (!(it799.label == 1)) continue;
          rt.tick();
          const zf::Label h800 = it799.label;
          const zf::S t801 = it799.target;
          zf::S s804;
          {
            zf::Acc acc808(st);
            for (zf::Arcs it805(st, t801); it805.next();) {
              if (!(it805.label == 2)) continue;
              rt.tick();
              const zf::Label h806 = it805.label;
              const zf::S t807 = it805.target;
              zf::S s810;
              {
                zf::Acc acc814(st);
                for (zf::Arcs it811(st, t807); it811.next();) {
                  if (!(it811.label == 2)) continue;
                  rt.tick();
                  const zf::Label h812 = it811.label;
                  const zf::S t813 = it811.target;
                  const zf::Path p816 = zf::Path::cat(a0, K8);
                  const zf::S s817 = r7(rt, p816, t813, b1, b2, b3, b4);
                  const zf::S r815 = s817;
                  acc814.add(r815);
                }
                s810 = acc814.done();
              }
              const zf::S r809 = s810;
              acc808.add(r809);
            }
            s804 = acc808.done();
          }
          const zf::S r803 = s804;
          acc802.add(r803);
        }
        s798 = acc802.done();
      }
      zf::S s818;
      {
        zf::Acc acc822(st);
        for (zf::Arcs it819(st, t795); it819.next();) {
          if (!(it819.label == 2)) continue;
          rt.tick();
          const zf::Label h820 = it819.label;
          const zf::S t821 = it819.target;
          const zf::Path p824 = zf::Path::cat(a0, K6);
          const zf::S s825 = r7(rt, p824, t821, b1, b2, b3, b4);
          const zf::S r823 = s825;
          acc822.add(r823);
        }
        s818 = acc822.done();
      }
      const zf::S r797 = zf::mat(st, zf::uni(zf::base(s798), zf::base(s818)));
      acc796.add(r797);
    }
    s792 = acc796.done();
  }
  return zf::mat(st, zf::uni(zf::base(s752), zf::base(s792)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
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
      zf::S s832;
      {
        zf::Acc acc836(st);
        for (zf::Arcs it833(st, t829); it833.next();) {
          if (!(it833.label == 1)) continue;
          rt.tick();
          const zf::Label h834 = it833.label;
          const zf::S t835 = it833.target;
          const zf::S s838 = r13(rt, K0, a0, t835, b1, b2, b3, b4);
          const zf::S r837 = s838;
          acc836.add(r837);
        }
        s832 = acc836.done();
      }
      zf::S s839;
      {
        zf::Acc acc843(st);
        for (zf::Arcs it840(st, t829); it840.next();) {
          if (!(it840.label == 2)) continue;
          rt.tick();
          const zf::Label h841 = it840.label;
          const zf::S t842 = it840.target;
          zf::S s845;
          {
            zf::Acc acc849(st);
            for (zf::Arcs it846(st, t842); it846.next();) {
              if (!(it846.label == 1)) continue;
              rt.tick();
              const zf::Label h847 = it846.label;
              const zf::S t848 = it846.target;
              zf::S s851;
              {
                zf::Acc acc855(st);
                for (zf::Arcs it852(st, t848); it852.next();) {
                  if (!(it852.label == 1)) continue;
                  rt.tick();
                  const zf::Label h853 = it852.label;
                  const zf::S t854 = it852.target;
                  zf::S s857;
                  {
                    zf::Acc acc861(st);
                    for (zf::Arcs it858(st, t854); it858.next();) {
                      if (!(it858.label == 2)) continue;
                      rt.tick();
                      const zf::Label h859 = it858.label;
                      const zf::S t860 = it858.target;
                      zf::S s863;
                      {
                        zf::Acc acc867(st);
                        for (zf::Arcs it864(st, t860); it864.next();) {
                          if (!(it864.label == 2)) continue;
                          rt.tick();
                          const zf::Label h865 = it864.label;
                          const zf::S t866 = it864.target;
                          const zf::S s869 = r14(rt, K1, a0, t866, b1, b2, b3, b4);
                          const zf::S r868 = s869;
                          acc867.add(r868);
                        }
                        s863 = acc867.done();
                      }
                      const zf::S r862 = s863;
                      acc861.add(r862);
                    }
                    s857 = acc861.done();
                  }
                  const zf::S r856 = s857;
                  acc855.add(r856);
                }
                s851 = acc855.done();
              }
              zf::S s870;
              {
                zf::Acc acc874(st);
                for (zf::Arcs it871(st, t848); it871.next();) {
                  if (!(it871.label == 2)) continue;
                  rt.tick();
                  const zf::Label h872 = it871.label;
                  const zf::S t873 = it871.target;
                  zf::S s876;
                  {
                    zf::Acc acc880(st);
                    for (zf::Arcs it877(st, t873); it877.next();) {
                      if (!(it877.label == 2)) continue;
                      rt.tick();
                      const zf::Label h878 = it877.label;
                      const zf::S t879 = it877.target;
                      const zf::S s882 = r14(rt, K4, a0, t879, b1, b2, b3, b4);
                      const zf::S r881 = s882;
                      acc880.add(r881);
                    }
                    s876 = acc880.done();
                  }
                  const zf::S r875 = s876;
                  acc874.add(r875);
                }
                s870 = acc874.done();
              }
              const zf::S r850 = zf::mat(st, zf::uni(zf::base(s851), zf::base(s870)));
              acc849.add(r850);
            }
            s845 = acc849.done();
          }
          zf::S s883;
          {
            zf::Acc acc887(st);
            for (zf::Arcs it884(st, t842); it884.next();) {
              if (!(it884.label == 2)) continue;
              rt.tick();
              const zf::Label h885 = it884.label;
              const zf::S t886 = it884.target;
              const zf::S s889 = r14(rt, K3, a0, t886, b1, b2, b3, b4);
              const zf::S r888 = s889;
              acc887.add(r888);
            }
            s883 = acc887.done();
          }
          const zf::S r844 = zf::mat(st, zf::uni(zf::base(s845), zf::base(s883)));
          acc843.add(r844);
        }
        s839 = acc843.done();
      }
      const zf::S r831 = zf::mat(st, zf::uni(zf::base(s832), zf::base(s839)));
      acc830.add(r831);
    }
    s826 = acc830.done();
  }
  zf::S s890;
  {
    zf::Acc acc894(st);
    for (zf::Arcs it891(st, b0); it891.next();) {
      if (!(it891.label == 2)) continue;
      rt.tick();
      const zf::Label h892 = it891.label;
      const zf::S t893 = it891.target;
      zf::S s896;
      {
        zf::Acc acc900(st);
        for (zf::Arcs it897(st, t893); it897.next();) {
          if (!(it897.label == 1)) continue;
          rt.tick();
          const zf::Label h898 = it897.label;
          const zf::S t899 = it897.target;
          const zf::S s902 = r13(rt, K7, a0, t899, b1, b2, b3, b4);
          const zf::S r901 = s902;
          acc900.add(r901);
        }
        s896 = acc900.done();
      }
      zf::S s903;
      {
        zf::Acc acc907(st);
        for (zf::Arcs it904(st, t893); it904.next();) {
          if (!(it904.label == 2)) continue;
          rt.tick();
          const zf::Label h905 = it904.label;
          const zf::S t906 = it904.target;
          const zf::S s909 = r14(rt, K6, a0, t906, b1, b2, b3, b4);
          const zf::S r908 = s909;
          acc907.add(r908);
        }
        s903 = acc907.done();
      }
      const zf::S r895 = zf::mat(st, zf::uni(zf::base(s896), zf::base(s903)));
      acc894.add(r895);
    }
    s890 = acc894.done();
  }
  return zf::mat(st, zf::uni(zf::base(s826), zf::base(s890)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s910;
  {
    zf::Acc acc914(st);
    for (zf::Arcs it911(st, b0); it911.next();) {
      if (!(it911.label == 1)) continue;
      rt.tick();
      const zf::Label h912 = it911.label;
      const zf::S t913 = it911.target;
      const zf::Path p916 = zf::Path::cat(a0, K10);
      const zf::S s917 = r9(rt, p916, a1, a2, t913);
      const zf::S r915 = s917;
      acc914.add(r915);
    }
    s910 = acc914.done();
  }
  zf::S s918;
  {
    zf::Acc acc922(st);
    for (zf::Arcs it919(st, b0); it919.next();) {
      if (!(it919.label == 2)) continue;
      rt.tick();
      const zf::Label h920 = it919.label;
      const zf::S t921 = it919.target;
      zf::S s924;
      {
        zf::Acc acc928(st);
        for (zf::Arcs it925(st, t921); it925.next();) {
          if (!(it925.label == 1)) continue;
          rt.tick();
          const zf::Label h926 = it925.label;
          const zf::S t927 = it925.target;
          zf::S s930;
          {
            zf::Acc acc934(st);
            for (zf::Arcs it931(st, t927); it931.next();) {
              if (!(it931.label == 2)) continue;
              rt.tick();
              const zf::Label h932 = it931.label;
              const zf::S t933 = it931.target;
              const zf::S s936 = zf::has_depth_in(st, t933, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r935 = s936;
              acc934.add(r935);
            }
            s930 = acc934.done();
          }
          const zf::S r929 = s930;
          acc928.add(r929);
        }
        s924 = acc928.done();
      }
      const zf::Path p937 = zf::Path::cat(a0, K8);
      const zf::S s938 = zf::mat(st, zf::single(st, p937));
      const zf::S s939 = zf::mat(st, zf::single(st, a2));
      const zf::S s940 = st.unwrap(L4, a1);
      const zf::S s941 = st.unwrap(s940, p937);
      const zf::S s942 = st.unwrap(L5, a1);
      const zf::S s943 = st.unwrap(s942, p937);
      const zf::S s944 = st.unwrap(L4, a2);
      const zf::S s945 = st.unwrap(s944, p937);
      const zf::S s946 = st.unwrap(L5, a2);
      const zf::S s947 = st.unwrap(s946, p937);
      zf::S s948 = zf::kEmpty;
      if (zf::has_depth_in(st, t921, 1, {2}, true)) {
        const zf::Path p949 = zf::Path::cat(a0, K6);
        const zf::S s950 = zf::mat(st, zf::single(st, p949));
        const zf::S s951 = st.unwrap(s940, p949);
        const zf::S s952 = st.unwrap(s942, p949);
        const zf::S s953 = st.unwrap(s944, p949);
        const zf::S s954 = st.unwrap(s946, p949);
        s948 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s950), a1)), zf::mat(st, zf::wrap(zf::base(s939), p949)), zf::mat(st, zf::cat(zf::uni(zf::base(s951), zf::base(s952)), zf::mat(st, zf::uni(zf::base(s953), zf::base(s954)))))}));
      }
      const zf::S r923 = zf::mat(st, zf::uni(zf::cat(zf::base(s924), zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s938), a1)), zf::mat(st, zf::wrap(zf::base(s939), p937)), zf::mat(st, zf::cat(zf::uni(zf::base(s941), zf::base(s943)), zf::mat(st, zf::uni(zf::base(s945), zf::base(s947)))))}))), zf::base(s948)));
      acc922.add(r923);
    }
    s918 = acc922.done();
  }
  return zf::mat(st, zf::uni(zf::base(s910), zf::base(s918)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s955;
  {
    zf::Acc acc959(st);
    for (zf::Arcs it956(st, b0); it956.next();) {
      if (!(it956.label == 1)) continue;
      rt.tick();
      const zf::Label h957 = it956.label;
      const zf::S t958 = it956.target;
      zf::S s961;
      {
        zf::Acc acc965(st);
        for (zf::Arcs it962(st, t958); it962.next();) {
          if (!(it962.label == 2)) continue;
          rt.tick();
          const zf::Label h963 = it962.label;
          const zf::S t964 = it962.target;
          const zf::S s967 = zf::has_depth_in(st, t964, 1, {2}, true) ? L1 : zf::kEmpty;
          const zf::S r966 = s967;
          acc965.add(r966);
        }
        s961 = acc965.done();
      }
      const zf::S r960 = s961;
      acc959.add(r960);
    }
    s955 = acc959.done();
  }
  const zf::Path p968 = zf::Path::cat(a0, K3);
  const zf::S s969 = zf::mat(st, zf::single(st, p968));
  const zf::S s970 = zf::mat(st, zf::single(st, a2));
  const zf::S s971 = st.unwrap(L4, a1);
  const zf::S s972 = st.unwrap(s971, p968);
  const zf::S s973 = st.unwrap(L5, a1);
  const zf::S s974 = st.unwrap(s973, p968);
  const zf::S s975 = st.unwrap(L4, a2);
  const zf::S s976 = st.unwrap(s975, p968);
  const zf::S s977 = st.unwrap(L5, a2);
  const zf::S s978 = st.unwrap(s977, p968);
  zf::S s979;
  {
    zf::Acc acc983(st);
    for (zf::Arcs it980(st, b0); it980.next();) {
      if (!(it980.label == 2)) continue;
      rt.tick();
      const zf::Label h981 = it980.label;
      const zf::S t982 = it980.target;
      const zf::S s985 = zf::has_depth_in(st, t982, 1, {2}, true) ? L1 : zf::kEmpty;
      const zf::S r984 = s985;
      acc983.add(r984);
    }
    s979 = acc983.done();
  }
  const zf::Path p986 = zf::Path::cat(a0, K6);
  const zf::S s987 = zf::mat(st, zf::single(st, p986));
  const zf::S s988 = st.unwrap(s971, p986);
  const zf::S s989 = st.unwrap(s973, p986);
  const zf::S s990 = st.unwrap(s975, p986);
  const zf::S s991 = st.unwrap(s977, p986);
  return zf::mat(st, zf::uni(zf::cat(zf::base(s955), zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s969), a1)), zf::mat(st, zf::wrap(zf::base(s970), p968)), zf::mat(st, zf::cat(zf::uni(zf::base(s972), zf::base(s974)), zf::mat(st, zf::uni(zf::base(s976), zf::base(s978)))))}))), zf::cat(zf::base(s979), zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s987), a1)), zf::mat(st, zf::wrap(zf::base(s970), p986)), zf::mat(st, zf::cat(zf::uni(zf::base(s988), zf::base(s989)), zf::mat(st, zf::uni(zf::base(s990), zf::base(s991)))))})))));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s992;
  {
    zf::Acc acc996(st);
    for (zf::Arcs it993(st, b0); it993.next();) {
      if (!(it993.label == 1)) continue;
      rt.tick();
      const zf::Label h994 = it993.label;
      const zf::S t995 = it993.target;
      zf::S s998;
      {
        zf::Acc acc1002(st);
        for (zf::Arcs it999(st, t995); it999.next();) {
          if (!(it999.label == 1)) continue;
          rt.tick();
          const zf::Label h1000 = it999.label;
          const zf::S t1001 = it999.target;
          zf::S s1004;
          {
            zf::Acc acc1008(st);
            for (zf::Arcs it1005(st, t1001); it1005.next();) {
              if (!(it1005.label == 2)) continue;
              rt.tick();
              const zf::Label h1006 = it1005.label;
              const zf::S t1007 = it1005.target;
              const zf::S s1010 = zf::has_depth_in(st, t1007, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r1009 = s1010;
              acc1008.add(r1009);
            }
            s1004 = acc1008.done();
          }
          const zf::S r1003 = s1004;
          acc1002.add(r1003);
        }
        s998 = acc1002.done();
      }
      const zf::Path p1011 = zf::Path::cat(a0, K5);
      const zf::S s1012 = r1(rt, p1011, K5, K3);
      const zf::S s1013 = zf::mat(st, zf::uni(zf::base(s1012), zf::base(b1)));
      const zf::Path p1014 = zf::Path::cat(p1011, a1);
      zf::S s1015;
      {
        zf::Acc acc1019(st);
        for (zf::Arcs it1016(st, t995); it1016.next();) {
          if (!(it1016.label == 2)) continue;
          rt.tick();
          const zf::Label h1017 = it1016.label;
          const zf::S t1018 = it1016.target;
          const zf::S s1021 = zf::has_depth_in(st, t1018, 1, {2}, true) ? L1 : zf::kEmpty;
          const zf::S r1020 = s1021;
          acc1019.add(r1020);
        }
        s1015 = acc1019.done();
      }
      const zf::Path p1022 = zf::Path::cat(a0, K3);
      const zf::S s1023 = r1(rt, p1022, K5, K3);
      const zf::S s1024 = zf::mat(st, zf::uni(zf::base(s1023), zf::base(b1)));
      const zf::Path p1025 = zf::Path::cat(p1022, a1);
      const zf::S r997 = zf::mat(st, zf::uni(zf::cat(zf::base(s998), zf::mat(st, zf::wrap(zf::base(s1013), p1014))), zf::cat(zf::base(s1015), zf::mat(st, zf::wrap(zf::base(s1024), p1025)))));
      acc996.add(r997);
    }
    s992 = acc996.done();
  }
  zf::S s1026;
  {
    zf::Acc acc1030(st);
    for (zf::Arcs it1027(st, b0); it1027.next();) {
      if (!(it1027.label == 2)) continue;
      rt.tick();
      const zf::Label h1028 = it1027.label;
      const zf::S t1029 = it1027.target;
      zf::S s1032;
      {
        zf::Acc acc1036(st);
        for (zf::Arcs it1033(st, t1029); it1033.next();) {
          if (!(it1033.label == 1)) continue;
          rt.tick();
          const zf::Label h1034 = it1033.label;
          const zf::S t1035 = it1033.target;
          zf::S s1038;
          {
            zf::Acc acc1042(st);
            for (zf::Arcs it1039(st, t1035); it1039.next();) {
              if (!(it1039.label == 2)) continue;
              rt.tick();
              const zf::Label h1040 = it1039.label;
              const zf::S t1041 = it1039.target;
              const zf::S s1044 = zf::has_depth_in(st, t1041, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r1043 = s1044;
              acc1042.add(r1043);
            }
            s1038 = acc1042.done();
          }
          const zf::S r1037 = s1038;
          acc1036.add(r1037);
        }
        s1032 = acc1036.done();
      }
      const zf::Path p1045 = zf::Path::cat(a0, K8);
      const zf::S s1046 = r1(rt, p1045, K5, K3);
      const zf::S s1047 = zf::mat(st, zf::uni(zf::base(s1046), zf::base(b1)));
      const zf::Path p1048 = zf::Path::cat(p1045, a1);
      zf::S s1049 = zf::kEmpty;
      if (zf::has_depth_in(st, t1029, 1, {2}, true)) {
        const zf::Path p1050 = zf::Path::cat(a0, K6);
        const zf::S s1051 = r1(rt, p1050, K5, K3);
        const zf::S s1052 = zf::mat(st, zf::uni(zf::base(s1051), zf::base(b1)));
        const zf::Path p1053 = zf::Path::cat(p1050, a1);
        s1049 = zf::mat(st, zf::wrap(zf::base(s1052), p1053));
      }
      const zf::S r1031 = zf::mat(st, zf::uni(zf::cat(zf::base(s1032), zf::mat(st, zf::wrap(zf::base(s1047), p1048))), zf::base(s1049)));
      acc1030.add(r1031);
    }
    s1026 = acc1030.done();
  }
  return zf::mat(st, zf::uni(zf::base(s992), zf::base(s1026)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1054;
  {
    zf::Acc acc1058(st);
    for (zf::Arcs it1055(st, b0); it1055.next();) {
      if (!(it1055.label == 1)) continue;
      rt.tick();
      const zf::Label h1056 = it1055.label;
      const zf::S t1057 = it1055.target;
      zf::S s1060;
      {
        zf::Acc acc1064(st);
        for (zf::Arcs it1061(st, t1057); it1061.next();) {
          if (!(it1061.label == 1)) continue;
          rt.tick();
          const zf::Label h1062 = it1061.label;
          const zf::S t1063 = it1061.target;
          zf::S s1066;
          {
            zf::Acc acc1070(st);
            for (zf::Arcs it1067(st, t1063); it1067.next();) {
              if (!(it1067.label == 2)) continue;
              rt.tick();
              const zf::Label h1068 = it1067.label;
              const zf::S t1069 = it1067.target;
              zf::S s1072;
              {
                zf::Acc acc1076(st);
                for (zf::Arcs it1073(st, t1069); it1073.next();) {
                  if (!(it1073.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1074 = it1073.label;
                  const zf::S t1075 = it1073.target;
                  const zf::Path p1078 = zf::Path::cat(a0, K5);
                  const zf::S s1079 = r12(rt, p1078, a1, t1075, b1, b2, b3, b4);
                  const zf::S r1077 = s1079;
                  acc1076.add(r1077);
                }
                s1072 = acc1076.done();
              }
              const zf::S r1071 = s1072;
              acc1070.add(r1071);
            }
            s1066 = acc1070.done();
          }
          const zf::S r1065 = s1066;
          acc1064.add(r1065);
        }
        s1060 = acc1064.done();
      }
      zf::S s1080;
      {
        zf::Acc acc1084(st);
        for (zf::Arcs it1081(st, t1057); it1081.next();) {
          if (!(it1081.label == 2)) continue;
          rt.tick();
          const zf::Label h1082 = it1081.label;
          const zf::S t1083 = it1081.target;
          zf::S s1086;
          {
            zf::Acc acc1090(st);
            for (zf::Arcs it1087(st, t1083); it1087.next();) {
              if (!(it1087.label == 2)) continue;
              rt.tick();
              const zf::Label h1088 = it1087.label;
              const zf::S t1089 = it1087.target;
              const zf::Path p1092 = zf::Path::cat(a0, K3);
              const zf::S s1093 = r12(rt, p1092, a1, t1089, b1, b2, b3, b4);
              const zf::S r1091 = s1093;
              acc1090.add(r1091);
            }
            s1086 = acc1090.done();
          }
          const zf::S r1085 = s1086;
          acc1084.add(r1085);
        }
        s1080 = acc1084.done();
      }
      const zf::S r1059 = zf::mat(st, zf::uni(zf::base(s1060), zf::base(s1080)));
      acc1058.add(r1059);
    }
    s1054 = acc1058.done();
  }
  zf::S s1094;
  {
    zf::Acc acc1098(st);
    for (zf::Arcs it1095(st, b0); it1095.next();) {
      if (!(it1095.label == 2)) continue;
      rt.tick();
      const zf::Label h1096 = it1095.label;
      const zf::S t1097 = it1095.target;
      zf::S s1100;
      {
        zf::Acc acc1104(st);
        for (zf::Arcs it1101(st, t1097); it1101.next();) {
          if (!(it1101.label == 1)) continue;
          rt.tick();
          const zf::Label h1102 = it1101.label;
          const zf::S t1103 = it1101.target;
          zf::S s1106;
          {
            zf::Acc acc1110(st);
            for (zf::Arcs it1107(st, t1103); it1107.next();) {
              if (!(it1107.label == 2)) continue;
              rt.tick();
              const zf::Label h1108 = it1107.label;
              const zf::S t1109 = it1107.target;
              zf::S s1112;
              {
                zf::Acc acc1116(st);
                for (zf::Arcs it1113(st, t1109); it1113.next();) {
                  if (!(it1113.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1114 = it1113.label;
                  const zf::S t1115 = it1113.target;
                  const zf::Path p1118 = zf::Path::cat(a0, K8);
                  const zf::S s1119 = r12(rt, p1118, a1, t1115, b1, b2, b3, b4);
                  const zf::S r1117 = s1119;
                  acc1116.add(r1117);
                }
                s1112 = acc1116.done();
              }
              const zf::S r1111 = s1112;
              acc1110.add(r1111);
            }
            s1106 = acc1110.done();
          }
          const zf::S r1105 = s1106;
          acc1104.add(r1105);
        }
        s1100 = acc1104.done();
      }
      zf::S s1120;
      {
        zf::Acc acc1124(st);
        for (zf::Arcs it1121(st, t1097); it1121.next();) {
          if (!(it1121.label == 2)) continue;
          rt.tick();
          const zf::Label h1122 = it1121.label;
          const zf::S t1123 = it1121.target;
          const zf::Path p1126 = zf::Path::cat(a0, K6);
          const zf::S s1127 = r12(rt, p1126, a1, t1123, b1, b2, b3, b4);
          const zf::S r1125 = s1127;
          acc1124.add(r1125);
        }
        s1120 = acc1124.done();
      }
      const zf::S r1099 = zf::mat(st, zf::uni(zf::base(s1100), zf::base(s1120)));
      acc1098.add(r1099);
    }
    s1094 = acc1098.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1054), zf::base(s1094)));
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1129 = st.unwrap(b0, K4);
  const zf::S s1130 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s1129)));
  const zf::Path p1169 = zf::Path::cat(a1, a0);
  zf::S s1128;
  {
    zf::Acc acc1134(st);
    for (zf::Arcs it1131(st, s1130); it1131.next();) {
      if (!(it1131.label == 1)) continue;
      rt.tick();
      const zf::Label h1132 = it1131.label;
      const zf::S t1133 = it1131.target;
      zf::S s1136;
      {
        zf::Acc acc1140(st);
        for (zf::Arcs it1137(st, t1133); it1137.next();) {
          if (!(it1137.label == 1)) continue;
          rt.tick();
          const zf::Label h1138 = it1137.label;
          const zf::S t1139 = it1137.target;
          const zf::S s1142 = r15(rt, K0, a1, a0, t1139, b0);
          const zf::S r1141 = s1142;
          acc1140.add(r1141);
        }
        s1136 = acc1140.done();
      }
      zf::S s1143;
      {
        zf::Acc acc1147(st);
        for (zf::Arcs it1144(st, t1133); it1144.next();) {
          if (!(it1144.label == 2)) continue;
          rt.tick();
          const zf::Label h1145 = it1144.label;
          const zf::S t1146 = it1144.target;
          zf::S s1149;
          {
            zf::Acc acc1153(st);
            for (zf::Arcs it1150(st, t1146); it1150.next();) {
              if (!(it1150.label == 1)) continue;
              rt.tick();
              const zf::Label h1151 = it1150.label;
              const zf::S t1152 = it1150.target;
              zf::S s1155;
              {
                zf::Acc acc1159(st);
                for (zf::Arcs it1156(st, t1152); it1156.next();) {
                  if (!(it1156.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1157 = it1156.label;
                  const zf::S t1158 = it1156.target;
                  zf::S s1161;
                  {
                    zf::Acc acc1165(st);
                    for (zf::Arcs it1162(st, t1158); it1162.next();) {
                      if (!(it1162.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1163 = it1162.label;
                      const zf::S t1164 = it1162.target;
                      const zf::S s1167 = zf::has_depth_in(st, t1164, 1, {2}, true) ? L1 : zf::kEmpty;
                      const zf::S r1166 = s1167;
                      acc1165.add(r1166);
                    }
                    s1161 = acc1165.done();
                  }
                  const zf::S r1160 = s1161;
                  acc1159.add(r1160);
                }
                s1155 = acc1159.done();
              }
              const zf::S s1168 = zf::mat(st, zf::uni(zf::base(b1), zf::base(b0)));
              const zf::Path p1170 = zf::Path::cat(K1, p1169);
              zf::S s1171;
              {
                zf::Acc acc1175(st);
                for (zf::Arcs it1172(st, t1152); it1172.next();) {
                  if (!(it1172.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1173 = it1172.label;
                  const zf::S t1174 = it1172.target;
                  const zf::S s1177 = zf::has_depth_in(st, t1174, 1, {2}, true) ? L1 : zf::kEmpty;
                  const zf::S r1176 = s1177;
                  acc1175.add(r1176);
                }
                s1171 = acc1175.done();
              }
              const zf::S s1178 = zf::mat(st, zf::uni(zf::base(b2), zf::base(b0)));
              const zf::Path p1179 = zf::Path::cat(K4, p1169);
              const zf::S r1154 = zf::mat(st, zf::uni(zf::cat(zf::base(s1155), zf::mat(st, zf::wrap(zf::base(s1168), p1170))), zf::cat(zf::base(s1171), zf::mat(st, zf::wrap(zf::base(s1178), p1179)))));
              acc1153.add(r1154);
            }
            s1149 = acc1153.done();
          }
          zf::S s1180 = zf::kEmpty;
          if (zf::has_depth_in(st, t1146, 1, {2}, true)) {
            const zf::S s1181 = zf::mat(st, zf::uni(zf::base(b3), zf::base(b0)));
            const zf::Path p1182 = zf::Path::cat(K3, p1169);
            s1180 = zf::mat(st, zf::wrap(zf::base(s1181), p1182));
          }
          const zf::S r1148 = zf::mat(st, zf::uni(zf::base(s1149), zf::base(s1180)));
          acc1147.add(r1148);
        }
        s1143 = acc1147.done();
      }
      const zf::S r1135 = zf::mat(st, zf::uni(zf::base(s1136), zf::base(s1143)));
      acc1134.add(r1135);
    }
    s1128 = acc1134.done();
  }
  zf::S s1183;
  {
    zf::Acc acc1187(st);
    for (zf::Arcs it1184(st, s1130); it1184.next();) {
      if (!(it1184.label == 2)) continue;
      rt.tick();
      const zf::Label h1185 = it1184.label;
      const zf::S t1186 = it1184.target;
      zf::S s1189;
      {
        zf::Acc acc1193(st);
        for (zf::Arcs it1190(st, t1186); it1190.next();) {
          if (!(it1190.label == 1)) continue;
          rt.tick();
          const zf::Label h1191 = it1190.label;
          const zf::S t1192 = it1190.target;
          const zf::S s1195 = r15(rt, K7, a1, a0, t1192, b0);
          const zf::S r1194 = s1195;
          acc1193.add(r1194);
        }
        s1189 = acc1193.done();
      }
      zf::S s1196 = zf::kEmpty;
      if (zf::has_depth_in(st, t1186, 1, {2}, true)) {
        const zf::S s1197 = zf::mat(st, zf::uni(zf::base(b4), zf::base(b0)));
        const zf::Path p1198 = zf::Path::cat(K6, p1169);
        s1196 = zf::mat(st, zf::wrap(zf::base(s1197), p1198));
      }
      const zf::S r1188 = zf::mat(st, zf::uni(zf::base(s1189), zf::base(s1196)));
      acc1187.add(r1188);
    }
    s1183 = acc1187.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1128), zf::base(s1183)));
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1199;
  {
    zf::Acc acc1203(st);
    for (zf::Arcs it1200(st, b0); it1200.next();) {
      if (!(it1200.label == 1)) continue;
      rt.tick();
      const zf::Label h1201 = it1200.label;
      const zf::S t1202 = it1200.target;
      zf::S s1205;
      {
        zf::Acc acc1209(st);
        for (zf::Arcs it1206(st, t1202); it1206.next();) {
          if (!(it1206.label == 1)) continue;
          rt.tick();
          const zf::Label h1207 = it1206.label;
          const zf::S t1208 = it1206.target;
          zf::S s1211;
          {
            zf::Acc acc1215(st);
            for (zf::Arcs it1212(st, t1208); it1212.next();) {
              if (!(it1212.label == 2)) continue;
              rt.tick();
              const zf::Label h1213 = it1212.label;
              const zf::S t1214 = it1212.target;
              zf::S s1217;
              {
                zf::Acc acc1221(st);
                for (zf::Arcs it1218(st, t1214); it1218.next();) {
                  if (!(it1218.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1219 = it1218.label;
                  const zf::S t1220 = it1218.target;
                  const zf::Path p1223 = zf::Path::cat(a0, K5);
                  const zf::S s1224 = r14(rt, p1223, a1, t1220, b1, b2, b3, b4);
                  const zf::S r1222 = s1224;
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
      zf::S s1225;
      {
        zf::Acc acc1229(st);
        for (zf::Arcs it1226(st, t1202); it1226.next();) {
          if (!(it1226.label == 2)) continue;
          rt.tick();
          const zf::Label h1227 = it1226.label;
          const zf::S t1228 = it1226.target;
          zf::S s1231;
          {
            zf::Acc acc1235(st);
            for (zf::Arcs it1232(st, t1228); it1232.next();) {
              if (!(it1232.label == 2)) continue;
              rt.tick();
              const zf::Label h1233 = it1232.label;
              const zf::S t1234 = it1232.target;
              const zf::Path p1237 = zf::Path::cat(a0, K3);
              const zf::S s1238 = r14(rt, p1237, a1, t1234, b1, b2, b3, b4);
              const zf::S r1236 = s1238;
              acc1235.add(r1236);
            }
            s1231 = acc1235.done();
          }
          const zf::S r1230 = s1231;
          acc1229.add(r1230);
        }
        s1225 = acc1229.done();
      }
      const zf::S r1204 = zf::mat(st, zf::uni(zf::base(s1205), zf::base(s1225)));
      acc1203.add(r1204);
    }
    s1199 = acc1203.done();
  }
  zf::S s1239;
  {
    zf::Acc acc1243(st);
    for (zf::Arcs it1240(st, b0); it1240.next();) {
      if (!(it1240.label == 2)) continue;
      rt.tick();
      const zf::Label h1241 = it1240.label;
      const zf::S t1242 = it1240.target;
      zf::S s1245;
      {
        zf::Acc acc1249(st);
        for (zf::Arcs it1246(st, t1242); it1246.next();) {
          if (!(it1246.label == 1)) continue;
          rt.tick();
          const zf::Label h1247 = it1246.label;
          const zf::S t1248 = it1246.target;
          zf::S s1251;
          {
            zf::Acc acc1255(st);
            for (zf::Arcs it1252(st, t1248); it1252.next();) {
              if (!(it1252.label == 2)) continue;
              rt.tick();
              const zf::Label h1253 = it1252.label;
              const zf::S t1254 = it1252.target;
              zf::S s1257;
              {
                zf::Acc acc1261(st);
                for (zf::Arcs it1258(st, t1254); it1258.next();) {
                  if (!(it1258.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1259 = it1258.label;
                  const zf::S t1260 = it1258.target;
                  const zf::Path p1263 = zf::Path::cat(a0, K8);
                  const zf::S s1264 = r14(rt, p1263, a1, t1260, b1, b2, b3, b4);
                  const zf::S r1262 = s1264;
                  acc1261.add(r1262);
                }
                s1257 = acc1261.done();
              }
              const zf::S r1256 = s1257;
              acc1255.add(r1256);
            }
            s1251 = acc1255.done();
          }
          const zf::S r1250 = s1251;
          acc1249.add(r1250);
        }
        s1245 = acc1249.done();
      }
      zf::S s1265;
      {
        zf::Acc acc1269(st);
        for (zf::Arcs it1266(st, t1242); it1266.next();) {
          if (!(it1266.label == 2)) continue;
          rt.tick();
          const zf::Label h1267 = it1266.label;
          const zf::S t1268 = it1266.target;
          const zf::Path p1271 = zf::Path::cat(a0, K6);
          const zf::S s1272 = r14(rt, p1271, a1, t1268, b1, b2, b3, b4);
          const zf::S r1270 = s1272;
          acc1269.add(r1270);
        }
        s1265 = acc1269.done();
      }
      const zf::S r1244 = zf::mat(st, zf::uni(zf::base(s1245), zf::base(s1265)));
      acc1243.add(r1244);
    }
    s1239 = acc1243.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1199), zf::base(s1239)));
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1273;
  {
    zf::Acc acc1277(st);
    for (zf::Arcs it1274(st, b0); it1274.next();) {
      if (!(it1274.label == 1)) continue;
      rt.tick();
      const zf::Label h1275 = it1274.label;
      const zf::S t1276 = it1274.target;
      zf::S s1279;
      {
        zf::Acc acc1283(st);
        for (zf::Arcs it1280(st, t1276); it1280.next();) {
          if (!(it1280.label == 1)) continue;
          rt.tick();
          const zf::Label h1281 = it1280.label;
          const zf::S t1282 = it1280.target;
          const zf::S s1285 = r16(rt, K0, a1, a0, t1282, b1, b2, b3, b4);
          const zf::S r1284 = s1285;
          acc1283.add(r1284);
        }
        s1279 = acc1283.done();
      }
      zf::S s1286;
      {
        zf::Acc acc1290(st);
        for (zf::Arcs it1287(st, t1276); it1287.next();) {
          if (!(it1287.label == 2)) continue;
          rt.tick();
          const zf::Label h1288 = it1287.label;
          const zf::S t1289 = it1287.target;
          zf::S s1292;
          {
            zf::Acc acc1296(st);
            for (zf::Arcs it1293(st, t1289); it1293.next();) {
              if (!(it1293.label == 1)) continue;
              rt.tick();
              const zf::Label h1294 = it1293.label;
              const zf::S t1295 = it1293.target;
              zf::S s1298;
              {
                zf::Acc acc1302(st);
                for (zf::Arcs it1299(st, t1295); it1299.next();) {
                  if (!(it1299.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1300 = it1299.label;
                  const zf::S t1301 = it1299.target;
                  zf::S s1304;
                  {
                    zf::Acc acc1308(st);
                    for (zf::Arcs it1305(st, t1301); it1305.next();) {
                      if (!(it1305.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1306 = it1305.label;
                      const zf::S t1307 = it1305.target;
                      zf::S s1310;
                      {
                        zf::Acc acc1314(st);
                        for (zf::Arcs it1311(st, t1307); it1311.next();) {
                          if (!(it1311.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1312 = it1311.label;
                          const zf::S t1313 = it1311.target;
                          const zf::S s1316 = r17(rt, K1, a1, a0, t1313, b1, b2, b3, b4);
                          const zf::S r1315 = s1316;
                          acc1314.add(r1315);
                        }
                        s1310 = acc1314.done();
                      }
                      const zf::S r1309 = s1310;
                      acc1308.add(r1309);
                    }
                    s1304 = acc1308.done();
                  }
                  const zf::S r1303 = s1304;
                  acc1302.add(r1303);
                }
                s1298 = acc1302.done();
              }
              zf::S s1317;
              {
                zf::Acc acc1321(st);
                for (zf::Arcs it1318(st, t1295); it1318.next();) {
                  if (!(it1318.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1319 = it1318.label;
                  const zf::S t1320 = it1318.target;
                  zf::S s1323;
                  {
                    zf::Acc acc1327(st);
                    for (zf::Arcs it1324(st, t1320); it1324.next();) {
                      if (!(it1324.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1325 = it1324.label;
                      const zf::S t1326 = it1324.target;
                      const zf::S s1329 = r17(rt, K4, a1, a0, t1326, b1, b2, b3, b4);
                      const zf::S r1328 = s1329;
                      acc1327.add(r1328);
                    }
                    s1323 = acc1327.done();
                  }
                  const zf::S r1322 = s1323;
                  acc1321.add(r1322);
                }
                s1317 = acc1321.done();
              }
              const zf::S r1297 = zf::mat(st, zf::uni(zf::base(s1298), zf::base(s1317)));
              acc1296.add(r1297);
            }
            s1292 = acc1296.done();
          }
          zf::S s1330;
          {
            zf::Acc acc1334(st);
            for (zf::Arcs it1331(st, t1289); it1331.next();) {
              if (!(it1331.label == 2)) continue;
              rt.tick();
              const zf::Label h1332 = it1331.label;
              const zf::S t1333 = it1331.target;
              const zf::S s1336 = r17(rt, K3, a1, a0, t1333, b1, b2, b3, b4);
              const zf::S r1335 = s1336;
              acc1334.add(r1335);
            }
            s1330 = acc1334.done();
          }
          const zf::S r1291 = zf::mat(st, zf::uni(zf::base(s1292), zf::base(s1330)));
          acc1290.add(r1291);
        }
        s1286 = acc1290.done();
      }
      const zf::S r1278 = zf::mat(st, zf::uni(zf::base(s1279), zf::base(s1286)));
      acc1277.add(r1278);
    }
    s1273 = acc1277.done();
  }
  zf::S s1337;
  {
    zf::Acc acc1341(st);
    for (zf::Arcs it1338(st, b0); it1338.next();) {
      if (!(it1338.label == 2)) continue;
      rt.tick();
      const zf::Label h1339 = it1338.label;
      const zf::S t1340 = it1338.target;
      zf::S s1343;
      {
        zf::Acc acc1347(st);
        for (zf::Arcs it1344(st, t1340); it1344.next();) {
          if (!(it1344.label == 1)) continue;
          rt.tick();
          const zf::Label h1345 = it1344.label;
          const zf::S t1346 = it1344.target;
          const zf::S s1349 = r16(rt, K7, a1, a0, t1346, b1, b2, b3, b4);
          const zf::S r1348 = s1349;
          acc1347.add(r1348);
        }
        s1343 = acc1347.done();
      }
      zf::S s1350;
      {
        zf::Acc acc1354(st);
        for (zf::Arcs it1351(st, t1340); it1351.next();) {
          if (!(it1351.label == 2)) continue;
          rt.tick();
          const zf::Label h1352 = it1351.label;
          const zf::S t1353 = it1351.target;
          const zf::S s1356 = r17(rt, K6, a1, a0, t1353, b1, b2, b3, b4);
          const zf::S r1355 = s1356;
          acc1354.add(r1355);
        }
        s1350 = acc1354.done();
      }
      const zf::S r1342 = zf::mat(st, zf::uni(zf::base(s1343), zf::base(s1350)));
      acc1341.add(r1342);
    }
    s1337 = acc1341.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1273), zf::base(s1337)));
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p1379 = zf::Path::cat(a1, a2);
  zf::S s1357;
  {
    zf::Acc acc1361(st);
    for (zf::Arcs it1358(st, b0); it1358.next();) {
      if (!(it1358.label == 1)) continue;
      rt.tick();
      const zf::Label h1359 = it1358.label;
      const zf::S t1360 = it1358.target;
      zf::S s1363;
      {
        zf::Acc acc1367(st);
        for (zf::Arcs it1364(st, t1360); it1364.next();) {
          if (!(it1364.label == 1)) continue;
          rt.tick();
          const zf::Label h1365 = it1364.label;
          const zf::S t1366 = it1364.target;
          zf::S s1369;
          {
            zf::Acc acc1373(st);
            for (zf::Arcs it1370(st, t1366); it1370.next();) {
              if (!(it1370.label == 2)) continue;
              rt.tick();
              const zf::Label h1371 = it1370.label;
              const zf::S t1372 = it1370.target;
              const zf::S s1375 = zf::has_depth_in(st, t1372, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r1374 = s1375;
              acc1373.add(r1374);
            }
            s1369 = acc1373.done();
          }
          const zf::S r1368 = s1369;
          acc1367.add(r1368);
        }
        s1363 = acc1367.done();
      }
      const zf::Path p1376 = zf::Path::cat(a0, K5);
      const zf::S s1377 = r1(rt, p1376, K4, K3);
      const zf::S s1378 = zf::mat(st, zf::uni(zf::base(s1377), zf::base(b1)));
      const zf::Path p1380 = zf::Path::cat(p1376, p1379);
      zf::S s1381;
      {
        zf::Acc acc1385(st);
        for (zf::Arcs it1382(st, t1360); it1382.next();) {
          if (!(it1382.label == 2)) continue;
          rt.tick();
          const zf::Label h1383 = it1382.label;
          const zf::S t1384 = it1382.target;
          const zf::S s1387 = zf::has_depth_in(st, t1384, 1, {2}, true) ? L1 : zf::kEmpty;
          const zf::S r1386 = s1387;
          acc1385.add(r1386);
        }
        s1381 = acc1385.done();
      }
      const zf::Path p1388 = zf::Path::cat(a0, K3);
      const zf::S s1389 = r1(rt, p1388, K4, K3);
      const zf::S s1390 = zf::mat(st, zf::uni(zf::base(s1389), zf::base(b1)));
      const zf::Path p1391 = zf::Path::cat(p1388, p1379);
      const zf::S r1362 = zf::mat(st, zf::uni(zf::cat(zf::base(s1363), zf::mat(st, zf::wrap(zf::base(s1378), p1380))), zf::cat(zf::base(s1381), zf::mat(st, zf::wrap(zf::base(s1390), p1391)))));
      acc1361.add(r1362);
    }
    s1357 = acc1361.done();
  }
  zf::S s1392;
  {
    zf::Acc acc1396(st);
    for (zf::Arcs it1393(st, b0); it1393.next();) {
      if (!(it1393.label == 2)) continue;
      rt.tick();
      const zf::Label h1394 = it1393.label;
      const zf::S t1395 = it1393.target;
      zf::S s1398;
      {
        zf::Acc acc1402(st);
        for (zf::Arcs it1399(st, t1395); it1399.next();) {
          if (!(it1399.label == 1)) continue;
          rt.tick();
          const zf::Label h1400 = it1399.label;
          const zf::S t1401 = it1399.target;
          zf::S s1404;
          {
            zf::Acc acc1408(st);
            for (zf::Arcs it1405(st, t1401); it1405.next();) {
              if (!(it1405.label == 2)) continue;
              rt.tick();
              const zf::Label h1406 = it1405.label;
              const zf::S t1407 = it1405.target;
              const zf::S s1410 = zf::has_depth_in(st, t1407, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r1409 = s1410;
              acc1408.add(r1409);
            }
            s1404 = acc1408.done();
          }
          const zf::S r1403 = s1404;
          acc1402.add(r1403);
        }
        s1398 = acc1402.done();
      }
      const zf::Path p1411 = zf::Path::cat(a0, K8);
      const zf::S s1412 = r1(rt, p1411, K4, K3);
      const zf::S s1413 = zf::mat(st, zf::uni(zf::base(s1412), zf::base(b1)));
      const zf::Path p1414 = zf::Path::cat(p1411, p1379);
      zf::S s1415 = zf::kEmpty;
      if (zf::has_depth_in(st, t1395, 1, {2}, true)) {
        const zf::Path p1416 = zf::Path::cat(a0, K6);
        const zf::S s1417 = r1(rt, p1416, K4, K3);
        const zf::S s1418 = zf::mat(st, zf::uni(zf::base(s1417), zf::base(b1)));
        const zf::Path p1419 = zf::Path::cat(p1416, p1379);
        s1415 = zf::mat(st, zf::wrap(zf::base(s1418), p1419));
      }
      const zf::S r1397 = zf::mat(st, zf::uni(zf::cat(zf::base(s1398), zf::mat(st, zf::wrap(zf::base(s1413), p1414))), zf::base(s1415)));
      acc1396.add(r1397);
    }
    s1392 = acc1396.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1357), zf::base(s1392)));
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1420;
  {
    zf::Acc acc1424(st);
    for (zf::Arcs it1421(st, b0); it1421.next();) {
      if (!(it1421.label == 1)) continue;
      rt.tick();
      const zf::Label h1422 = it1421.label;
      const zf::S t1423 = it1421.target;
      zf::S s1426;
      {
        zf::Acc acc1430(st);
        for (zf::Arcs it1427(st, t1423); it1427.next();) {
          if (!(it1427.label == 1)) continue;
          rt.tick();
          const zf::Label h1428 = it1427.label;
          const zf::S t1429 = it1427.target;
          zf::S s1432;
          {
            zf::Acc acc1436(st);
            for (zf::Arcs it1433(st, t1429); it1433.next();) {
              if (!(it1433.label == 2)) continue;
              rt.tick();
              const zf::Label h1434 = it1433.label;
              const zf::S t1435 = it1433.target;
              zf::S s1438;
              {
                zf::Acc acc1442(st);
                for (zf::Arcs it1439(st, t1435); it1439.next();) {
                  if (!(it1439.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1440 = it1439.label;
                  const zf::S t1441 = it1439.target;
                  const zf::Path p1444 = zf::Path::cat(a0, K5);
                  const zf::S s1445 = r17(rt, p1444, a1, a2, t1441, b1, b2, b3, b4);
                  const zf::S r1443 = s1445;
                  acc1442.add(r1443);
                }
                s1438 = acc1442.done();
              }
              const zf::S r1437 = s1438;
              acc1436.add(r1437);
            }
            s1432 = acc1436.done();
          }
          const zf::S r1431 = s1432;
          acc1430.add(r1431);
        }
        s1426 = acc1430.done();
      }
      zf::S s1446;
      {
        zf::Acc acc1450(st);
        for (zf::Arcs it1447(st, t1423); it1447.next();) {
          if (!(it1447.label == 2)) continue;
          rt.tick();
          const zf::Label h1448 = it1447.label;
          const zf::S t1449 = it1447.target;
          zf::S s1452;
          {
            zf::Acc acc1456(st);
            for (zf::Arcs it1453(st, t1449); it1453.next();) {
              if (!(it1453.label == 2)) continue;
              rt.tick();
              const zf::Label h1454 = it1453.label;
              const zf::S t1455 = it1453.target;
              const zf::Path p1458 = zf::Path::cat(a0, K3);
              const zf::S s1459 = r17(rt, p1458, a1, a2, t1455, b1, b2, b3, b4);
              const zf::S r1457 = s1459;
              acc1456.add(r1457);
            }
            s1452 = acc1456.done();
          }
          const zf::S r1451 = s1452;
          acc1450.add(r1451);
        }
        s1446 = acc1450.done();
      }
      const zf::S r1425 = zf::mat(st, zf::uni(zf::base(s1426), zf::base(s1446)));
      acc1424.add(r1425);
    }
    s1420 = acc1424.done();
  }
  zf::S s1460;
  {
    zf::Acc acc1464(st);
    for (zf::Arcs it1461(st, b0); it1461.next();) {
      if (!(it1461.label == 2)) continue;
      rt.tick();
      const zf::Label h1462 = it1461.label;
      const zf::S t1463 = it1461.target;
      zf::S s1466;
      {
        zf::Acc acc1470(st);
        for (zf::Arcs it1467(st, t1463); it1467.next();) {
          if (!(it1467.label == 1)) continue;
          rt.tick();
          const zf::Label h1468 = it1467.label;
          const zf::S t1469 = it1467.target;
          zf::S s1472;
          {
            zf::Acc acc1476(st);
            for (zf::Arcs it1473(st, t1469); it1473.next();) {
              if (!(it1473.label == 2)) continue;
              rt.tick();
              const zf::Label h1474 = it1473.label;
              const zf::S t1475 = it1473.target;
              zf::S s1478;
              {
                zf::Acc acc1482(st);
                for (zf::Arcs it1479(st, t1475); it1479.next();) {
                  if (!(it1479.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1480 = it1479.label;
                  const zf::S t1481 = it1479.target;
                  const zf::Path p1484 = zf::Path::cat(a0, K8);
                  const zf::S s1485 = r17(rt, p1484, a1, a2, t1481, b1, b2, b3, b4);
                  const zf::S r1483 = s1485;
                  acc1482.add(r1483);
                }
                s1478 = acc1482.done();
              }
              const zf::S r1477 = s1478;
              acc1476.add(r1477);
            }
            s1472 = acc1476.done();
          }
          const zf::S r1471 = s1472;
          acc1470.add(r1471);
        }
        s1466 = acc1470.done();
      }
      zf::S s1486;
      {
        zf::Acc acc1490(st);
        for (zf::Arcs it1487(st, t1463); it1487.next();) {
          if (!(it1487.label == 2)) continue;
          rt.tick();
          const zf::Label h1488 = it1487.label;
          const zf::S t1489 = it1487.target;
          const zf::Path p1492 = zf::Path::cat(a0, K6);
          const zf::S s1493 = r17(rt, p1492, a1, a2, t1489, b1, b2, b3, b4);
          const zf::S r1491 = s1493;
          acc1490.add(r1491);
        }
        s1486 = acc1490.done();
      }
      const zf::S r1465 = zf::mat(st, zf::uni(zf::base(s1466), zf::base(s1486)));
      acc1464.add(r1465);
    }
    s1460 = acc1464.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1420), zf::base(s1460)));
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1495 = st.unwrap(b0, K3);
  const zf::S s1496 = zf::mat(st, zf::sub(zf::base(L0), zf::base(s1495)));
  const zf::Path p1535 = zf::Path::cat(a1, a2);
  const zf::Path p1536 = zf::Path::cat(p1535, a0);
  zf::S s1494;
  {
    zf::Acc acc1500(st);
    for (zf::Arcs it1497(st, s1496); it1497.next();) {
      if (!(it1497.label == 1)) continue;
      rt.tick();
      const zf::Label h1498 = it1497.label;
      const zf::S t1499 = it1497.target;
      zf::S s1502;
      {
        zf::Acc acc1506(st);
        for (zf::Arcs it1503(st, t1499); it1503.next();) {
          if (!(it1503.label == 1)) continue;
          rt.tick();
          const zf::Label h1504 = it1503.label;
          const zf::S t1505 = it1503.target;
          const zf::S s1508 = r18(rt, K0, a1, a2, a0, t1505, b0);
          const zf::S r1507 = s1508;
          acc1506.add(r1507);
        }
        s1502 = acc1506.done();
      }
      zf::S s1509;
      {
        zf::Acc acc1513(st);
        for (zf::Arcs it1510(st, t1499); it1510.next();) {
          if (!(it1510.label == 2)) continue;
          rt.tick();
          const zf::Label h1511 = it1510.label;
          const zf::S t1512 = it1510.target;
          zf::S s1515;
          {
            zf::Acc acc1519(st);
            for (zf::Arcs it1516(st, t1512); it1516.next();) {
              if (!(it1516.label == 1)) continue;
              rt.tick();
              const zf::Label h1517 = it1516.label;
              const zf::S t1518 = it1516.target;
              zf::S s1521;
              {
                zf::Acc acc1525(st);
                for (zf::Arcs it1522(st, t1518); it1522.next();) {
                  if (!(it1522.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1523 = it1522.label;
                  const zf::S t1524 = it1522.target;
                  zf::S s1527;
                  {
                    zf::Acc acc1531(st);
                    for (zf::Arcs it1528(st, t1524); it1528.next();) {
                      if (!(it1528.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1529 = it1528.label;
                      const zf::S t1530 = it1528.target;
                      const zf::S s1533 = zf::has_depth_in(st, t1530, 1, {2}, true) ? L1 : zf::kEmpty;
                      const zf::S r1532 = s1533;
                      acc1531.add(r1532);
                    }
                    s1527 = acc1531.done();
                  }
                  const zf::S r1526 = s1527;
                  acc1525.add(r1526);
                }
                s1521 = acc1525.done();
              }
              const zf::S s1534 = zf::mat(st, zf::uni(zf::base(b1), zf::base(b0)));
              const zf::Path p1537 = zf::Path::cat(K1, p1536);
              zf::S s1538;
              {
                zf::Acc acc1542(st);
                for (zf::Arcs it1539(st, t1518); it1539.next();) {
                  if (!(it1539.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1540 = it1539.label;
                  const zf::S t1541 = it1539.target;
                  const zf::S s1544 = zf::has_depth_in(st, t1541, 1, {2}, true) ? L1 : zf::kEmpty;
                  const zf::S r1543 = s1544;
                  acc1542.add(r1543);
                }
                s1538 = acc1542.done();
              }
              const zf::S s1545 = zf::mat(st, zf::uni(zf::base(b2), zf::base(b0)));
              const zf::Path p1546 = zf::Path::cat(K4, p1536);
              const zf::S r1520 = zf::mat(st, zf::uni(zf::cat(zf::base(s1521), zf::mat(st, zf::wrap(zf::base(s1534), p1537))), zf::cat(zf::base(s1538), zf::mat(st, zf::wrap(zf::base(s1545), p1546)))));
              acc1519.add(r1520);
            }
            s1515 = acc1519.done();
          }
          zf::S s1547 = zf::kEmpty;
          if (zf::has_depth_in(st, t1512, 1, {2}, true)) {
            const zf::S s1548 = zf::mat(st, zf::uni(zf::base(b3), zf::base(b0)));
            const zf::Path p1549 = zf::Path::cat(K3, p1536);
            s1547 = zf::mat(st, zf::wrap(zf::base(s1548), p1549));
          }
          const zf::S r1514 = zf::mat(st, zf::uni(zf::base(s1515), zf::base(s1547)));
          acc1513.add(r1514);
        }
        s1509 = acc1513.done();
      }
      const zf::S r1501 = zf::mat(st, zf::uni(zf::base(s1502), zf::base(s1509)));
      acc1500.add(r1501);
    }
    s1494 = acc1500.done();
  }
  zf::S s1550;
  {
    zf::Acc acc1554(st);
    for (zf::Arcs it1551(st, s1496); it1551.next();) {
      if (!(it1551.label == 2)) continue;
      rt.tick();
      const zf::Label h1552 = it1551.label;
      const zf::S t1553 = it1551.target;
      zf::S s1556;
      {
        zf::Acc acc1560(st);
        for (zf::Arcs it1557(st, t1553); it1557.next();) {
          if (!(it1557.label == 1)) continue;
          rt.tick();
          const zf::Label h1558 = it1557.label;
          const zf::S t1559 = it1557.target;
          const zf::S s1562 = r18(rt, K7, a1, a2, a0, t1559, b0);
          const zf::S r1561 = s1562;
          acc1560.add(r1561);
        }
        s1556 = acc1560.done();
      }
      zf::S s1563 = zf::kEmpty;
      if (zf::has_depth_in(st, t1553, 1, {2}, true)) {
        const zf::S s1564 = zf::mat(st, zf::uni(zf::base(b4), zf::base(b0)));
        const zf::Path p1565 = zf::Path::cat(K6, p1536);
        s1563 = zf::mat(st, zf::wrap(zf::base(s1564), p1565));
      }
      const zf::S r1555 = zf::mat(st, zf::uni(zf::base(s1556), zf::base(s1563)));
      acc1554.add(r1555);
    }
    s1550 = acc1554.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1494), zf::base(s1550)));
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::Path p1588 = zf::Path::cat(a1, a2);
  const zf::Path p1589 = zf::Path::cat(p1588, a3);
  zf::S s1566;
  {
    zf::Acc acc1570(st);
    for (zf::Arcs it1567(st, b0); it1567.next();) {
      if (!(it1567.label == 1)) continue;
      rt.tick();
      const zf::Label h1568 = it1567.label;
      const zf::S t1569 = it1567.target;
      zf::S s1572;
      {
        zf::Acc acc1576(st);
        for (zf::Arcs it1573(st, t1569); it1573.next();) {
          if (!(it1573.label == 1)) continue;
          rt.tick();
          const zf::Label h1574 = it1573.label;
          const zf::S t1575 = it1573.target;
          zf::S s1578;
          {
            zf::Acc acc1582(st);
            for (zf::Arcs it1579(st, t1575); it1579.next();) {
              if (!(it1579.label == 2)) continue;
              rt.tick();
              const zf::Label h1580 = it1579.label;
              const zf::S t1581 = it1579.target;
              const zf::S s1584 = zf::has_depth_in(st, t1581, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r1583 = s1584;
              acc1582.add(r1583);
            }
            s1578 = acc1582.done();
          }
          const zf::S r1577 = s1578;
          acc1576.add(r1577);
        }
        s1572 = acc1576.done();
      }
      const zf::Path p1585 = zf::Path::cat(a0, K5);
      const zf::S s1586 = r1(rt, p1585, K3, K3);
      const zf::S s1587 = zf::mat(st, zf::uni(zf::base(s1586), zf::base(b1)));
      const zf::Path p1590 = zf::Path::cat(p1585, p1589);
      zf::S s1591;
      {
        zf::Acc acc1595(st);
        for (zf::Arcs it1592(st, t1569); it1592.next();) {
          if (!(it1592.label == 2)) continue;
          rt.tick();
          const zf::Label h1593 = it1592.label;
          const zf::S t1594 = it1592.target;
          const zf::S s1597 = zf::has_depth_in(st, t1594, 1, {2}, true) ? L1 : zf::kEmpty;
          const zf::S r1596 = s1597;
          acc1595.add(r1596);
        }
        s1591 = acc1595.done();
      }
      const zf::Path p1598 = zf::Path::cat(a0, K3);
      const zf::S s1599 = r1(rt, p1598, K3, K3);
      const zf::S s1600 = zf::mat(st, zf::uni(zf::base(s1599), zf::base(b1)));
      const zf::Path p1601 = zf::Path::cat(p1598, p1589);
      const zf::S r1571 = zf::mat(st, zf::uni(zf::cat(zf::base(s1572), zf::mat(st, zf::wrap(zf::base(s1587), p1590))), zf::cat(zf::base(s1591), zf::mat(st, zf::wrap(zf::base(s1600), p1601)))));
      acc1570.add(r1571);
    }
    s1566 = acc1570.done();
  }
  zf::S s1602;
  {
    zf::Acc acc1606(st);
    for (zf::Arcs it1603(st, b0); it1603.next();) {
      if (!(it1603.label == 2)) continue;
      rt.tick();
      const zf::Label h1604 = it1603.label;
      const zf::S t1605 = it1603.target;
      zf::S s1608;
      {
        zf::Acc acc1612(st);
        for (zf::Arcs it1609(st, t1605); it1609.next();) {
          if (!(it1609.label == 1)) continue;
          rt.tick();
          const zf::Label h1610 = it1609.label;
          const zf::S t1611 = it1609.target;
          zf::S s1614;
          {
            zf::Acc acc1618(st);
            for (zf::Arcs it1615(st, t1611); it1615.next();) {
              if (!(it1615.label == 2)) continue;
              rt.tick();
              const zf::Label h1616 = it1615.label;
              const zf::S t1617 = it1615.target;
              const zf::S s1620 = zf::has_depth_in(st, t1617, 1, {2}, true) ? L1 : zf::kEmpty;
              const zf::S r1619 = s1620;
              acc1618.add(r1619);
            }
            s1614 = acc1618.done();
          }
          const zf::S r1613 = s1614;
          acc1612.add(r1613);
        }
        s1608 = acc1612.done();
      }
      const zf::Path p1621 = zf::Path::cat(a0, K8);
      const zf::S s1622 = r1(rt, p1621, K3, K3);
      const zf::S s1623 = zf::mat(st, zf::uni(zf::base(s1622), zf::base(b1)));
      const zf::Path p1624 = zf::Path::cat(p1621, p1589);
      zf::S s1625 = zf::kEmpty;
      if (zf::has_depth_in(st, t1605, 1, {2}, true)) {
        const zf::Path p1626 = zf::Path::cat(a0, K6);
        const zf::S s1627 = r1(rt, p1626, K3, K3);
        const zf::S s1628 = zf::mat(st, zf::uni(zf::base(s1627), zf::base(b1)));
        const zf::Path p1629 = zf::Path::cat(p1626, p1589);
        s1625 = zf::mat(st, zf::wrap(zf::base(s1628), p1629));
      }
      const zf::S r1607 = zf::mat(st, zf::uni(zf::cat(zf::base(s1608), zf::mat(st, zf::wrap(zf::base(s1623), p1624))), zf::base(s1625)));
      acc1606.add(r1607);
    }
    s1602 = acc1606.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1566), zf::base(s1602)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 4);
  L1 = rt.st.lit(L1d, L1e, 1);
  L2 = rt.st.lit(L2d, L2e, 10);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 16);
  L5 = rt.st.lit(L5d, L5e, 10);
  L6 = rt.st.lit(L6d, L6e, 1);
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
          if (!(it11.label == 1)) continue;
          rt.tick();
          const zf::Label h12 = it11.label;
          const zf::S t13 = it11.target;
          const zf::S s16 = r0(rt, K0, t13);
          const zf::S r15 = s16;
          acc14.add(r15);
        }
        s10 = acc14.done();
      }
      zf::S s17;
      {
        zf::Acc acc21(st);
        for (zf::Arcs it18(st, t7); it18.next();) {
          if (!(it18.label == 2)) continue;
          rt.tick();
          const zf::Label h19 = it18.label;
          const zf::S t20 = it18.target;
          zf::S s23;
          {
            zf::Acc acc27(st);
            for (zf::Arcs it24(st, t20); it24.next();) {
              if (!(it24.label == 1)) continue;
              rt.tick();
              const zf::Label h25 = it24.label;
              const zf::S t26 = it24.target;
              zf::S s29;
              {
                zf::Acc acc33(st);
                for (zf::Arcs it30(st, t26); it30.next();) {
                  if (!(it30.label == 1)) continue;
                  rt.tick();
                  const zf::Label h31 = it30.label;
                  const zf::S t32 = it30.target;
                  zf::S s35;
                  {
                    zf::Acc acc39(st);
                    for (zf::Arcs it36(st, t32); it36.next();) {
                      if (!(it36.label == 2)) continue;
                      rt.tick();
                      const zf::Label h37 = it36.label;
                      const zf::S t38 = it36.target;
                      const zf::S s41 = zf::has_depth_in(st, t38, 1, {2}, true) ? L1 : zf::kEmpty;
                      const zf::S r40 = s41;
                      acc39.add(r40);
                    }
                    s35 = acc39.done();
                  }
                  const zf::S r34 = s35;
                  acc33.add(r34);
                }
                s29 = acc33.done();
              }
              const zf::S s42 = r1(rt, K1, K2, K3);
              zf::S s43;
              {
                zf::Acc acc47(st);
                for (zf::Arcs it44(st, t26); it44.next();) {
                  if (!(it44.label == 2)) continue;
                  rt.tick();
                  const zf::Label h45 = it44.label;
                  const zf::S t46 = it44.target;
                  const zf::S s49 = zf::has_depth_in(st, t46, 1, {2}, true) ? L1 : zf::kEmpty;
                  const zf::S r48 = s49;
                  acc47.add(r48);
                }
                s43 = acc47.done();
              }
              const zf::S s50 = r1(rt, K4, K2, K3);
              const zf::S r28 = zf::mat(st, zf::uni(zf::cat(zf::base(s29), zf::mat(st, zf::wrap(zf::base(s42), K1))), zf::cat(zf::base(s43), zf::mat(st, zf::wrap(zf::base(s50), K4)))));
              acc27.add(r28);
            }
            s23 = acc27.done();
          }
          zf::S s51 = zf::kEmpty;
          if (zf::has_depth_in(st, t20, 1, {2}, true)) {
            const zf::S s52 = r1(rt, K3, K2, K3);
            s51 = zf::mat(st, zf::wrap(zf::base(s52), K3));
          }
          const zf::S r22 = zf::mat(st, zf::uni(zf::base(s23), zf::base(s51)));
          acc21.add(r22);
        }
        s17 = acc21.done();
      }
      const zf::S r9 = zf::mat(st, zf::uni(zf::base(s10), zf::base(s17)));
      acc8.add(r9);
    }
    s4 = acc8.done();
  }
  zf::S m64 = zf::kUnset;
  auto mk65 = [&]() -> zf::S {
    const zf::S s66 = r1(rt, K1, K5, K3);
    return s66;
  };
  zf::S m67 = zf::kUnset;
  auto mk68 = [&]() -> zf::S {
    const zf::S s69 = r1(rt, K4, K5, K3);
    return s69;
  };
  zf::S m70 = zf::kUnset;
  auto mk71 = [&]() -> zf::S {
    const zf::S s72 = r1(rt, K3, K5, K3);
    return s72;
  };
  zf::S m73 = zf::kUnset;
  auto mk74 = [&]() -> zf::S {
    const zf::S s75 = r1(rt, K6, K5, K3);
    return s75;
  };
  zf::S s3;
  {
    zf::Acc acc56(st);
    for (zf::Arcs it53(st, s4); it53.next();) {
      if (!(it53.label == 1)) continue;
      rt.tick();
      const zf::Label h54 = it53.label;
      const zf::S t55 = it53.target;
      zf::S s58;
      {
        zf::Acc acc62(st);
        for (zf::Arcs it59(st, t55); it59.next();) {
          if (!(it59.label == 1)) continue;
          rt.tick();
          const zf::Label h60 = it59.label;
          const zf::S t61 = it59.target;
          if (m64 == zf::kUnset) m64 = mk65();
          if (m67 == zf::kUnset) m67 = mk68();
          if (m70 == zf::kUnset) m70 = mk71();
          if (m73 == zf::kUnset) m73 = mk74();
          const zf::S s76 = r2(rt, K0, t61, m64, m67, m70, m73);
          const zf::S r63 = s76;
          acc62.add(r63);
        }
        s58 = acc62.done();
      }
      zf::S s77;
      {
        zf::Acc acc81(st);
        for (zf::Arcs it78(st, t55); it78.next();) {
          if (!(it78.label == 2)) continue;
          rt.tick();
          const zf::Label h79 = it78.label;
          const zf::S t80 = it78.target;
          zf::S s83;
          {
            zf::Acc acc87(st);
            for (zf::Arcs it84(st, t80); it84.next();) {
              if (!(it84.label == 1)) continue;
              rt.tick();
              const zf::Label h85 = it84.label;
              const zf::S t86 = it84.target;
              zf::S s89;
              {
                zf::Acc acc93(st);
                for (zf::Arcs it90(st, t86); it90.next();) {
                  if (!(it90.label == 1)) continue;
                  rt.tick();
                  const zf::Label h91 = it90.label;
                  const zf::S t92 = it90.target;
                  zf::S s95;
                  {
                    zf::Acc acc99(st);
                    for (zf::Arcs it96(st, t92); it96.next();) {
                      if (!(it96.label == 2)) continue;
                      rt.tick();
                      const zf::Label h97 = it96.label;
                      const zf::S t98 = it96.target;
                      zf::S s101;
                      {
                        zf::Acc acc105(st);
                        for (zf::Arcs it102(st, t98); it102.next();) {
                          if (!(it102.label == 2)) continue;
                          rt.tick();
                          const zf::Label h103 = it102.label;
                          const zf::S t104 = it102.target;
                          if (m64 == zf::kUnset) m64 = mk65();
                          if (m67 == zf::kUnset) m67 = mk68();
                          if (m70 == zf::kUnset) m70 = mk71();
                          if (m73 == zf::kUnset) m73 = mk74();
                          const zf::S s107 = r3(rt, K1, t104, m64, m67, m70, m73);
                          const zf::S r106 = s107;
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
              zf::S s108;
              {
                zf::Acc acc112(st);
                for (zf::Arcs it109(st, t86); it109.next();) {
                  if (!(it109.label == 2)) continue;
                  rt.tick();
                  const zf::Label h110 = it109.label;
                  const zf::S t111 = it109.target;
                  zf::S s114;
                  {
                    zf::Acc acc118(st);
                    for (zf::Arcs it115(st, t111); it115.next();) {
                      if (!(it115.label == 2)) continue;
                      rt.tick();
                      const zf::Label h116 = it115.label;
                      const zf::S t117 = it115.target;
                      if (m64 == zf::kUnset) m64 = mk65();
                      if (m67 == zf::kUnset) m67 = mk68();
                      if (m70 == zf::kUnset) m70 = mk71();
                      if (m73 == zf::kUnset) m73 = mk74();
                      const zf::S s120 = r3(rt, K4, t117, m64, m67, m70, m73);
                      const zf::S r119 = s120;
                      acc118.add(r119);
                    }
                    s114 = acc118.done();
                  }
                  const zf::S r113 = s114;
                  acc112.add(r113);
                }
                s108 = acc112.done();
              }
              const zf::S r88 = zf::mat(st, zf::uni(zf::base(s89), zf::base(s108)));
              acc87.add(r88);
            }
            s83 = acc87.done();
          }
          zf::S s121;
          {
            zf::Acc acc125(st);
            for (zf::Arcs it122(st, t80); it122.next();) {
              if (!(it122.label == 2)) continue;
              rt.tick();
              const zf::Label h123 = it122.label;
              const zf::S t124 = it122.target;
              if (m64 == zf::kUnset) m64 = mk65();
              if (m67 == zf::kUnset) m67 = mk68();
              if (m70 == zf::kUnset) m70 = mk71();
              if (m73 == zf::kUnset) m73 = mk74();
              const zf::S s127 = r3(rt, K3, t124, m64, m67, m70, m73);
              const zf::S r126 = s127;
              acc125.add(r126);
            }
            s121 = acc125.done();
          }
          const zf::S r82 = zf::mat(st, zf::uni(zf::base(s83), zf::base(s121)));
          acc81.add(r82);
        }
        s77 = acc81.done();
      }
      const zf::S r57 = zf::mat(st, zf::uni(zf::base(s58), zf::base(s77)));
      acc56.add(r57);
    }
    s3 = acc56.done();
  }
  zf::S s128;
  {
    zf::Acc acc132(st);
    for (zf::Arcs it129(st, s4); it129.next();) {
      if (!(it129.label == 2)) continue;
      rt.tick();
      const zf::Label h130 = it129.label;
      const zf::S t131 = it129.target;
      zf::S s134;
      {
        zf::Acc acc138(st);
        for (zf::Arcs it135(st, t131); it135.next();) {
          if (!(it135.label == 1)) continue;
          rt.tick();
          const zf::Label h136 = it135.label;
          const zf::S t137 = it135.target;
          if (m64 == zf::kUnset) m64 = mk65();
          if (m67 == zf::kUnset) m67 = mk68();
          if (m70 == zf::kUnset) m70 = mk71();
          if (m73 == zf::kUnset) m73 = mk74();
          const zf::S s140 = r2(rt, K7, t137, m64, m67, m70, m73);
          const zf::S r139 = s140;
          acc138.add(r139);
        }
        s134 = acc138.done();
      }
      zf::S s141;
      {
        zf::Acc acc145(st);
        for (zf::Arcs it142(st, t131); it142.next();) {
          if (!(it142.label == 2)) continue;
          rt.tick();
          const zf::Label h143 = it142.label;
          const zf::S t144 = it142.target;
          if (m64 == zf::kUnset) m64 = mk65();
          if (m67 == zf::kUnset) m67 = mk68();
          if (m70 == zf::kUnset) m70 = mk71();
          if (m73 == zf::kUnset) m73 = mk74();
          const zf::S s147 = r3(rt, K6, t144, m64, m67, m70, m73);
          const zf::S r146 = s147;
          acc145.add(r146);
        }
        s141 = acc145.done();
      }
      const zf::S r133 = zf::mat(st, zf::uni(zf::base(s134), zf::base(s141)));
      acc132.add(r133);
    }
    s128 = acc132.done();
  }
  const zf::S s148 = zf::mat(st, zf::uni(zf::base(s3), zf::base(s128)));
  zf::S m160 = zf::kUnset;
  auto mk161 = [&]() -> zf::S {
    const zf::S s162 = r1(rt, K1, K4, K3);
    return s162;
  };
  zf::S m163 = zf::kUnset;
  auto mk164 = [&]() -> zf::S {
    const zf::S s165 = r1(rt, K4, K4, K3);
    return s165;
  };
  zf::S m166 = zf::kUnset;
  auto mk167 = [&]() -> zf::S {
    const zf::S s168 = r1(rt, K3, K4, K3);
    return s168;
  };
  zf::S m169 = zf::kUnset;
  auto mk170 = [&]() -> zf::S {
    const zf::S s171 = r1(rt, K6, K4, K3);
    return s171;
  };
  zf::S s2;
  {
    zf::Acc acc152(st);
    for (zf::Arcs it149(st, s148); it149.next();) {
      if (!(it149.label == 1)) continue;
      rt.tick();
      const zf::Label h150 = it149.label;
      const zf::S t151 = it149.target;
      zf::S s154;
      {
        zf::Acc acc158(st);
        for (zf::Arcs it155(st, t151); it155.next();) {
          if (!(it155.label == 1)) continue;
          rt.tick();
          const zf::Label h156 = it155.label;
          const zf::S t157 = it155.target;
          if (m160 == zf::kUnset) m160 = mk161();
          if (m163 == zf::kUnset) m163 = mk164();
          if (m166 == zf::kUnset) m166 = mk167();
          if (m169 == zf::kUnset) m169 = mk170();
          const zf::S s172 = r4(rt, K0, t157, m160, m163, m166, m169);
          const zf::S r159 = s172;
          acc158.add(r159);
        }
        s154 = acc158.done();
      }
      zf::S s173;
      {
        zf::Acc acc177(st);
        for (zf::Arcs it174(st, t151); it174.next();) {
          if (!(it174.label == 2)) continue;
          rt.tick();
          const zf::Label h175 = it174.label;
          const zf::S t176 = it174.target;
          zf::S s179;
          {
            zf::Acc acc183(st);
            for (zf::Arcs it180(st, t176); it180.next();) {
              if (!(it180.label == 1)) continue;
              rt.tick();
              const zf::Label h181 = it180.label;
              const zf::S t182 = it180.target;
              zf::S s185;
              {
                zf::Acc acc189(st);
                for (zf::Arcs it186(st, t182); it186.next();) {
                  if (!(it186.label == 1)) continue;
                  rt.tick();
                  const zf::Label h187 = it186.label;
                  const zf::S t188 = it186.target;
                  zf::S s191;
                  {
                    zf::Acc acc195(st);
                    for (zf::Arcs it192(st, t188); it192.next();) {
                      if (!(it192.label == 2)) continue;
                      rt.tick();
                      const zf::Label h193 = it192.label;
                      const zf::S t194 = it192.target;
                      zf::S s197;
                      {
                        zf::Acc acc201(st);
                        for (zf::Arcs it198(st, t194); it198.next();) {
                          if (!(it198.label == 2)) continue;
                          rt.tick();
                          const zf::Label h199 = it198.label;
                          const zf::S t200 = it198.target;
                          if (m160 == zf::kUnset) m160 = mk161();
                          if (m163 == zf::kUnset) m163 = mk164();
                          if (m166 == zf::kUnset) m166 = mk167();
                          if (m169 == zf::kUnset) m169 = mk170();
                          const zf::S s203 = r5(rt, K1, t200, m160, m163, m166, m169);
                          const zf::S r202 = s203;
                          acc201.add(r202);
                        }
                        s197 = acc201.done();
                      }
                      const zf::S r196 = s197;
                      acc195.add(r196);
                    }
                    s191 = acc195.done();
                  }
                  const zf::S r190 = s191;
                  acc189.add(r190);
                }
                s185 = acc189.done();
              }
              zf::S s204;
              {
                zf::Acc acc208(st);
                for (zf::Arcs it205(st, t182); it205.next();) {
                  if (!(it205.label == 2)) continue;
                  rt.tick();
                  const zf::Label h206 = it205.label;
                  const zf::S t207 = it205.target;
                  zf::S s210;
                  {
                    zf::Acc acc214(st);
                    for (zf::Arcs it211(st, t207); it211.next();) {
                      if (!(it211.label == 2)) continue;
                      rt.tick();
                      const zf::Label h212 = it211.label;
                      const zf::S t213 = it211.target;
                      if (m160 == zf::kUnset) m160 = mk161();
                      if (m163 == zf::kUnset) m163 = mk164();
                      if (m166 == zf::kUnset) m166 = mk167();
                      if (m169 == zf::kUnset) m169 = mk170();
                      const zf::S s216 = r5(rt, K4, t213, m160, m163, m166, m169);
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
              const zf::S r184 = zf::mat(st, zf::uni(zf::base(s185), zf::base(s204)));
              acc183.add(r184);
            }
            s179 = acc183.done();
          }
          zf::S s217;
          {
            zf::Acc acc221(st);
            for (zf::Arcs it218(st, t176); it218.next();) {
              if (!(it218.label == 2)) continue;
              rt.tick();
              const zf::Label h219 = it218.label;
              const zf::S t220 = it218.target;
              if (m160 == zf::kUnset) m160 = mk161();
              if (m163 == zf::kUnset) m163 = mk164();
              if (m166 == zf::kUnset) m166 = mk167();
              if (m169 == zf::kUnset) m169 = mk170();
              const zf::S s223 = r5(rt, K3, t220, m160, m163, m166, m169);
              const zf::S r222 = s223;
              acc221.add(r222);
            }
            s217 = acc221.done();
          }
          const zf::S r178 = zf::mat(st, zf::uni(zf::base(s179), zf::base(s217)));
          acc177.add(r178);
        }
        s173 = acc177.done();
      }
      const zf::S r153 = zf::mat(st, zf::uni(zf::base(s154), zf::base(s173)));
      acc152.add(r153);
    }
    s2 = acc152.done();
  }
  zf::S s224;
  {
    zf::Acc acc228(st);
    for (zf::Arcs it225(st, s148); it225.next();) {
      if (!(it225.label == 2)) continue;
      rt.tick();
      const zf::Label h226 = it225.label;
      const zf::S t227 = it225.target;
      zf::S s230;
      {
        zf::Acc acc234(st);
        for (zf::Arcs it231(st, t227); it231.next();) {
          if (!(it231.label == 1)) continue;
          rt.tick();
          const zf::Label h232 = it231.label;
          const zf::S t233 = it231.target;
          if (m160 == zf::kUnset) m160 = mk161();
          if (m163 == zf::kUnset) m163 = mk164();
          if (m166 == zf::kUnset) m166 = mk167();
          if (m169 == zf::kUnset) m169 = mk170();
          const zf::S s236 = r4(rt, K7, t233, m160, m163, m166, m169);
          const zf::S r235 = s236;
          acc234.add(r235);
        }
        s230 = acc234.done();
      }
      zf::S s237;
      {
        zf::Acc acc241(st);
        for (zf::Arcs it238(st, t227); it238.next();) {
          if (!(it238.label == 2)) continue;
          rt.tick();
          const zf::Label h239 = it238.label;
          const zf::S t240 = it238.target;
          if (m160 == zf::kUnset) m160 = mk161();
          if (m163 == zf::kUnset) m163 = mk164();
          if (m166 == zf::kUnset) m166 = mk167();
          if (m169 == zf::kUnset) m169 = mk170();
          const zf::S s243 = r5(rt, K6, t240, m160, m163, m166, m169);
          const zf::S r242 = s243;
          acc241.add(r242);
        }
        s237 = acc241.done();
      }
      const zf::S r229 = zf::mat(st, zf::uni(zf::base(s230), zf::base(s237)));
      acc228.add(r229);
    }
    s224 = acc228.done();
  }
  const zf::S s244 = zf::mat(st, zf::uni(zf::base(s2), zf::base(s224)));
  zf::S m256 = zf::kUnset;
  auto mk257 = [&]() -> zf::S {
    const zf::S s258 = r1(rt, K1, K3, K3);
    return s258;
  };
  zf::S m259 = zf::kUnset;
  auto mk260 = [&]() -> zf::S {
    const zf::S s261 = r1(rt, K4, K3, K3);
    return s261;
  };
  zf::S m262 = zf::kUnset;
  auto mk263 = [&]() -> zf::S {
    const zf::S s264 = r1(rt, K3, K3, K3);
    return s264;
  };
  zf::S m265 = zf::kUnset;
  auto mk266 = [&]() -> zf::S {
    const zf::S s267 = r1(rt, K6, K3, K3);
    return s267;
  };
  zf::S s1;
  {
    zf::Acc acc248(st);
    for (zf::Arcs it245(st, s244); it245.next();) {
      if (!(it245.label == 1)) continue;
      rt.tick();
      const zf::Label h246 = it245.label;
      const zf::S t247 = it245.target;
      zf::S s250;
      {
        zf::Acc acc254(st);
        for (zf::Arcs it251(st, t247); it251.next();) {
          if (!(it251.label == 1)) continue;
          rt.tick();
          const zf::Label h252 = it251.label;
          const zf::S t253 = it251.target;
          if (m256 == zf::kUnset) m256 = mk257();
          if (m259 == zf::kUnset) m259 = mk260();
          if (m262 == zf::kUnset) m262 = mk263();
          if (m265 == zf::kUnset) m265 = mk266();
          const zf::S s268 = r6(rt, K0, t253, m256, m259, m262, m265);
          const zf::S r255 = s268;
          acc254.add(r255);
        }
        s250 = acc254.done();
      }
      zf::S s269;
      {
        zf::Acc acc273(st);
        for (zf::Arcs it270(st, t247); it270.next();) {
          if (!(it270.label == 2)) continue;
          rt.tick();
          const zf::Label h271 = it270.label;
          const zf::S t272 = it270.target;
          zf::S s275;
          {
            zf::Acc acc279(st);
            for (zf::Arcs it276(st, t272); it276.next();) {
              if (!(it276.label == 1)) continue;
              rt.tick();
              const zf::Label h277 = it276.label;
              const zf::S t278 = it276.target;
              zf::S s281;
              {
                zf::Acc acc285(st);
                for (zf::Arcs it282(st, t278); it282.next();) {
                  if (!(it282.label == 1)) continue;
                  rt.tick();
                  const zf::Label h283 = it282.label;
                  const zf::S t284 = it282.target;
                  zf::S s287;
                  {
                    zf::Acc acc291(st);
                    for (zf::Arcs it288(st, t284); it288.next();) {
                      if (!(it288.label == 2)) continue;
                      rt.tick();
                      const zf::Label h289 = it288.label;
                      const zf::S t290 = it288.target;
                      zf::S s293;
                      {
                        zf::Acc acc297(st);
                        for (zf::Arcs it294(st, t290); it294.next();) {
                          if (!(it294.label == 2)) continue;
                          rt.tick();
                          const zf::Label h295 = it294.label;
                          const zf::S t296 = it294.target;
                          if (m256 == zf::kUnset) m256 = mk257();
                          if (m259 == zf::kUnset) m259 = mk260();
                          if (m262 == zf::kUnset) m262 = mk263();
                          if (m265 == zf::kUnset) m265 = mk266();
                          const zf::S s299 = r7(rt, K1, t296, m256, m259, m262, m265);
                          const zf::S r298 = s299;
                          acc297.add(r298);
                        }
                        s293 = acc297.done();
                      }
                      const zf::S r292 = s293;
                      acc291.add(r292);
                    }
                    s287 = acc291.done();
                  }
                  const zf::S r286 = s287;
                  acc285.add(r286);
                }
                s281 = acc285.done();
              }
              zf::S s300;
              {
                zf::Acc acc304(st);
                for (zf::Arcs it301(st, t278); it301.next();) {
                  if (!(it301.label == 2)) continue;
                  rt.tick();
                  const zf::Label h302 = it301.label;
                  const zf::S t303 = it301.target;
                  zf::S s306;
                  {
                    zf::Acc acc310(st);
                    for (zf::Arcs it307(st, t303); it307.next();) {
                      if (!(it307.label == 2)) continue;
                      rt.tick();
                      const zf::Label h308 = it307.label;
                      const zf::S t309 = it307.target;
                      if (m256 == zf::kUnset) m256 = mk257();
                      if (m259 == zf::kUnset) m259 = mk260();
                      if (m262 == zf::kUnset) m262 = mk263();
                      if (m265 == zf::kUnset) m265 = mk266();
                      const zf::S s312 = r7(rt, K4, t309, m256, m259, m262, m265);
                      const zf::S r311 = s312;
                      acc310.add(r311);
                    }
                    s306 = acc310.done();
                  }
                  const zf::S r305 = s306;
                  acc304.add(r305);
                }
                s300 = acc304.done();
              }
              const zf::S r280 = zf::mat(st, zf::uni(zf::base(s281), zf::base(s300)));
              acc279.add(r280);
            }
            s275 = acc279.done();
          }
          zf::S s313;
          {
            zf::Acc acc317(st);
            for (zf::Arcs it314(st, t272); it314.next();) {
              if (!(it314.label == 2)) continue;
              rt.tick();
              const zf::Label h315 = it314.label;
              const zf::S t316 = it314.target;
              if (m256 == zf::kUnset) m256 = mk257();
              if (m259 == zf::kUnset) m259 = mk260();
              if (m262 == zf::kUnset) m262 = mk263();
              if (m265 == zf::kUnset) m265 = mk266();
              const zf::S s319 = r7(rt, K3, t316, m256, m259, m262, m265);
              const zf::S r318 = s319;
              acc317.add(r318);
            }
            s313 = acc317.done();
          }
          const zf::S r274 = zf::mat(st, zf::uni(zf::base(s275), zf::base(s313)));
          acc273.add(r274);
        }
        s269 = acc273.done();
      }
      const zf::S r249 = zf::mat(st, zf::uni(zf::base(s250), zf::base(s269)));
      acc248.add(r249);
    }
    s1 = acc248.done();
  }
  zf::S s320;
  {
    zf::Acc acc324(st);
    for (zf::Arcs it321(st, s244); it321.next();) {
      if (!(it321.label == 2)) continue;
      rt.tick();
      const zf::Label h322 = it321.label;
      const zf::S t323 = it321.target;
      zf::S s326;
      {
        zf::Acc acc330(st);
        for (zf::Arcs it327(st, t323); it327.next();) {
          if (!(it327.label == 1)) continue;
          rt.tick();
          const zf::Label h328 = it327.label;
          const zf::S t329 = it327.target;
          if (m256 == zf::kUnset) m256 = mk257();
          if (m259 == zf::kUnset) m259 = mk260();
          if (m262 == zf::kUnset) m262 = mk263();
          if (m265 == zf::kUnset) m265 = mk266();
          const zf::S s332 = r6(rt, K7, t329, m256, m259, m262, m265);
          const zf::S r331 = s332;
          acc330.add(r331);
        }
        s326 = acc330.done();
      }
      zf::S s333;
      {
        zf::Acc acc337(st);
        for (zf::Arcs it334(st, t323); it334.next();) {
          if (!(it334.label == 2)) continue;
          rt.tick();
          const zf::Label h335 = it334.label;
          const zf::S t336 = it334.target;
          if (m256 == zf::kUnset) m256 = mk257();
          if (m259 == zf::kUnset) m259 = mk260();
          if (m262 == zf::kUnset) m262 = mk263();
          if (m265 == zf::kUnset) m265 = mk266();
          const zf::S s339 = r7(rt, K6, t336, m256, m259, m262, m265);
          const zf::S r338 = s339;
          acc337.add(r338);
        }
        s333 = acc337.done();
      }
      const zf::S r325 = zf::mat(st, zf::uni(zf::base(s326), zf::base(s333)));
      acc324.add(r325);
    }
    s320 = acc324.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1), zf::base(s320)));
}
}

static const zf::Program programs[] = {
  {"8c926d02b8ca1792a062", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
