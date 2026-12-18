// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 4638e0a4c11d581bc3ec
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 2, 2};
static const zf::Path K1{};
static const zf::Path K2{1, 1, 1};
static const zf::Path K3{1, 2, 1};
static const zf::Path K4{2, 1, 1};
static const zf::Path K5{1, 1, 2, 1, 1, 2, 2};
static const zf::Path K6{1, 1, 2, 1, 2, 2};
static const zf::Path K7{1, 2, 2};
static const zf::Path K8{2, 1, 2, 1, 1, 2, 2};
static const zf::Path K9{2, 1, 2, 1, 2, 2};
static const zf::Path K10{2, 1, 2, 2};
static const zf::Path K11{2, 2};
static const zf::Path K12{1};
static const zf::Path K13{2};
static const zf::Label L0d[] = {0};
static const uint32_t L0e[] = {0};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 2, 1, 1, 2, 2};
static const uint32_t L1e[] = {7};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 2, 1, 2, 2};
static const uint32_t L2e[] = {6};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 2, 2};
static const uint32_t L3e[] = {4};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 2, 2};
static const uint32_t L4e[] = {3};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {2, 1, 2, 1, 1, 2, 2};
static const uint32_t L5e[] = {7};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {2, 1, 2, 1, 2, 2};
static const uint32_t L6e[] = {6};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {2, 1, 2, 2};
static const uint32_t L7e[] = {4};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {2, 2};
static const uint32_t L8e[] = {2};
static zf::S L8 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r15(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r18(zf::Rt& rt, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s242;
  {
    zf::Acc acc246(st);
    for (zf::Arcs it243(st, b0); it243.next();) {
      if (!(it243.label == 1)) continue;
      rt.tick();
      const zf::Label h244 = it243.label;
      const zf::S t245 = it243.target;
      zf::S s248;
      {
        zf::Acc acc252(st);
        for (zf::Arcs it249(st, t245); it249.next();) {
          if (!(it249.label == 1)) continue;
          rt.tick();
          const zf::Label h250 = it249.label;
          const zf::S t251 = it249.target;
          zf::S s254;
          {
            zf::Acc acc258(st);
            for (zf::Arcs it255(st, t251); it255.next();) {
              if (!(it255.label == 1)) continue;
              rt.tick();
              const zf::Label h256 = it255.label;
              const zf::S t257 = it255.target;
              const zf::Path p260 = zf::Path::cat(a0, K2);
              const zf::S s261 = r4(rt, p260, t257);
              const zf::S r259 = s261;
              acc258.add(r259);
            }
            s254 = acc258.done();
          }
          zf::S s262;
          {
            zf::Acc acc266(st);
            for (zf::Arcs it263(st, t251); it263.next();) {
              if (!(it263.label == 2)) continue;
              rt.tick();
              const zf::Label h264 = it263.label;
              const zf::S t265 = it263.target;
              zf::S s268;
              {
                zf::Acc acc272(st);
                for (zf::Arcs it269(st, t265); it269.next();) {
                  if (!(it269.label == 1)) continue;
                  rt.tick();
                  const zf::Label h270 = it269.label;
                  const zf::S t271 = it269.target;
                  zf::S s274;
                  {
                    zf::Acc acc278(st);
                    for (zf::Arcs it275(st, t271); it275.next();) {
                      if (!(it275.label == 1)) continue;
                      rt.tick();
                      const zf::Label h276 = it275.label;
                      const zf::S t277 = it275.target;
                      zf::S s280;
                      {
                        zf::Acc acc284(st);
                        for (zf::Arcs it281(st, t277); it281.next();) {
                          if (!(it281.label == 2)) continue;
                          rt.tick();
                          const zf::Label h282 = it281.label;
                          const zf::S t283 = it281.target;
                          zf::S s286;
                          {
                            zf::Acc acc290(st);
                            for (zf::Arcs it287(st, t283); it287.next();) {
                              if (!(it287.label == 2)) continue;
                              rt.tick();
                              const zf::Label h288 = it287.label;
                              const zf::S t289 = it287.target;
                              const zf::Path p292 = zf::Path::cat(a0, K5);
                              const zf::S s293 = r5(rt, p292, t289);
                              const zf::S r291 = s293;
                              acc290.add(r291);
                            }
                            s286 = acc290.done();
                          }
                          const zf::S r285 = s286;
                          acc284.add(r285);
                        }
                        s280 = acc284.done();
                      }
                      const zf::S r279 = s280;
                      acc278.add(r279);
                    }
                    s274 = acc278.done();
                  }
                  zf::S s294;
                  {
                    zf::Acc acc298(st);
                    for (zf::Arcs it295(st, t271); it295.next();) {
                      if (!(it295.label == 2)) continue;
                      rt.tick();
                      const zf::Label h296 = it295.label;
                      const zf::S t297 = it295.target;
                      zf::S s300;
                      {
                        zf::Acc acc304(st);
                        for (zf::Arcs it301(st, t297); it301.next();) {
                          if (!(it301.label == 2)) continue;
                          rt.tick();
                          const zf::Label h302 = it301.label;
                          const zf::S t303 = it301.target;
                          const zf::Path p306 = zf::Path::cat(a0, K6);
                          const zf::S s307 = r5(rt, p306, t303);
                          const zf::S r305 = s307;
                          acc304.add(r305);
                        }
                        s300 = acc304.done();
                      }
                      const zf::S r299 = s300;
                      acc298.add(r299);
                    }
                    s294 = acc298.done();
                  }
                  const zf::S r273 = zf::mat(st, zf::uni(zf::base(s274), zf::base(s294)));
                  acc272.add(r273);
                }
                s268 = acc272.done();
              }
              zf::S s308;
              {
                zf::Acc acc312(st);
                for (zf::Arcs it309(st, t265); it309.next();) {
                  if (!(it309.label == 2)) continue;
                  rt.tick();
                  const zf::Label h310 = it309.label;
                  const zf::S t311 = it309.target;
                  const zf::Path p314 = zf::Path::cat(a0, K0);
                  const zf::S s315 = r5(rt, p314, t311);
                  const zf::S r313 = s315;
                  acc312.add(r313);
                }
                s308 = acc312.done();
              }
              const zf::S r267 = zf::mat(st, zf::uni(zf::base(s268), zf::base(s308)));
              acc266.add(r267);
            }
            s262 = acc266.done();
          }
          const zf::S r253 = zf::mat(st, zf::uni(zf::base(s254), zf::base(s262)));
          acc252.add(r253);
        }
        s248 = acc252.done();
      }
      zf::S s316;
      {
        zf::Acc acc320(st);
        for (zf::Arcs it317(st, t245); it317.next();) {
          if (!(it317.label == 2)) continue;
          rt.tick();
          const zf::Label h318 = it317.label;
          const zf::S t319 = it317.target;
          zf::S s322;
          {
            zf::Acc acc326(st);
            for (zf::Arcs it323(st, t319); it323.next();) {
              if (!(it323.label == 1)) continue;
              rt.tick();
              const zf::Label h324 = it323.label;
              const zf::S t325 = it323.target;
              const zf::Path p328 = zf::Path::cat(a0, K3);
              const zf::S s329 = r4(rt, p328, t325);
              const zf::S r327 = s329;
              acc326.add(r327);
            }
            s322 = acc326.done();
          }
          zf::S s330;
          {
            zf::Acc acc334(st);
            for (zf::Arcs it331(st, t319); it331.next();) {
              if (!(it331.label == 2)) continue;
              rt.tick();
              const zf::Label h332 = it331.label;
              const zf::S t333 = it331.target;
              const zf::Path p336 = zf::Path::cat(a0, K7);
              const zf::S s337 = r5(rt, p336, t333);
              const zf::S r335 = s337;
              acc334.add(r335);
            }
            s330 = acc334.done();
          }
          const zf::S r321 = zf::mat(st, zf::uni(zf::base(s322), zf::base(s330)));
          acc320.add(r321);
        }
        s316 = acc320.done();
      }
      const zf::S r247 = zf::mat(st, zf::uni(zf::base(s248), zf::base(s316)));
      acc246.add(r247);
    }
    s242 = acc246.done();
  }
  zf::S s338;
  {
    zf::Acc acc342(st);
    for (zf::Arcs it339(st, b0); it339.next();) {
      if (!(it339.label == 2)) continue;
      rt.tick();
      const zf::Label h340 = it339.label;
      const zf::S t341 = it339.target;
      zf::S s344;
      {
        zf::Acc acc348(st);
        for (zf::Arcs it345(st, t341); it345.next();) {
          if (!(it345.label == 1)) continue;
          rt.tick();
          const zf::Label h346 = it345.label;
          const zf::S t347 = it345.target;
          zf::S s350;
          {
            zf::Acc acc354(st);
            for (zf::Arcs it351(st, t347); it351.next();) {
              if (!(it351.label == 1)) continue;
              rt.tick();
              const zf::Label h352 = it351.label;
              const zf::S t353 = it351.target;
              const zf::Path p356 = zf::Path::cat(a0, K4);
              const zf::S s357 = r4(rt, p356, t353);
              const zf::S r355 = s357;
              acc354.add(r355);
            }
            s350 = acc354.done();
          }
          zf::S s358;
          {
            zf::Acc acc362(st);
            for (zf::Arcs it359(st, t347); it359.next();) {
              if (!(it359.label == 2)) continue;
              rt.tick();
              const zf::Label h360 = it359.label;
              const zf::S t361 = it359.target;
              zf::S s364;
              {
                zf::Acc acc368(st);
                for (zf::Arcs it365(st, t361); it365.next();) {
                  if (!(it365.label == 1)) continue;
                  rt.tick();
                  const zf::Label h366 = it365.label;
                  const zf::S t367 = it365.target;
                  zf::S s370;
                  {
                    zf::Acc acc374(st);
                    for (zf::Arcs it371(st, t367); it371.next();) {
                      if (!(it371.label == 1)) continue;
                      rt.tick();
                      const zf::Label h372 = it371.label;
                      const zf::S t373 = it371.target;
                      zf::S s376;
                      {
                        zf::Acc acc380(st);
                        for (zf::Arcs it377(st, t373); it377.next();) {
                          if (!(it377.label == 2)) continue;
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
                              const zf::Path p388 = zf::Path::cat(a0, K8);
                              const zf::S s389 = r5(rt, p388, t385);
                              const zf::S r387 = s389;
                              acc386.add(r387);
                            }
                            s382 = acc386.done();
                          }
                          const zf::S r381 = s382;
                          acc380.add(r381);
                        }
                        s376 = acc380.done();
                      }
                      const zf::S r375 = s376;
                      acc374.add(r375);
                    }
                    s370 = acc374.done();
                  }
                  zf::S s390;
                  {
                    zf::Acc acc394(st);
                    for (zf::Arcs it391(st, t367); it391.next();) {
                      if (!(it391.label == 2)) continue;
                      rt.tick();
                      const zf::Label h392 = it391.label;
                      const zf::S t393 = it391.target;
                      zf::S s396;
                      {
                        zf::Acc acc400(st);
                        for (zf::Arcs it397(st, t393); it397.next();) {
                          if (!(it397.label == 2)) continue;
                          rt.tick();
                          const zf::Label h398 = it397.label;
                          const zf::S t399 = it397.target;
                          const zf::Path p402 = zf::Path::cat(a0, K9);
                          const zf::S s403 = r5(rt, p402, t399);
                          const zf::S r401 = s403;
                          acc400.add(r401);
                        }
                        s396 = acc400.done();
                      }
                      const zf::S r395 = s396;
                      acc394.add(r395);
                    }
                    s390 = acc394.done();
                  }
                  const zf::S r369 = zf::mat(st, zf::uni(zf::base(s370), zf::base(s390)));
                  acc368.add(r369);
                }
                s364 = acc368.done();
              }
              zf::S s404;
              {
                zf::Acc acc408(st);
                for (zf::Arcs it405(st, t361); it405.next();) {
                  if (!(it405.label == 2)) continue;
                  rt.tick();
                  const zf::Label h406 = it405.label;
                  const zf::S t407 = it405.target;
                  const zf::Path p410 = zf::Path::cat(a0, K10);
                  const zf::S s411 = r5(rt, p410, t407);
                  const zf::S r409 = s411;
                  acc408.add(r409);
                }
                s404 = acc408.done();
              }
              const zf::S r363 = zf::mat(st, zf::uni(zf::base(s364), zf::base(s404)));
              acc362.add(r363);
            }
            s358 = acc362.done();
          }
          const zf::S r349 = zf::mat(st, zf::uni(zf::base(s350), zf::base(s358)));
          acc348.add(r349);
        }
        s344 = acc348.done();
      }
      zf::S s412;
      {
        zf::Acc acc416(st);
        for (zf::Arcs it413(st, t341); it413.next();) {
          if (!(it413.label == 2)) continue;
          rt.tick();
          const zf::Label h414 = it413.label;
          const zf::S t415 = it413.target;
          const zf::Path p418 = zf::Path::cat(a0, K11);
          const zf::S s419 = r5(rt, p418, t415);
          const zf::S r417 = s419;
          acc416.add(r417);
        }
        s412 = acc416.done();
      }
      const zf::S r343 = zf::mat(st, zf::uni(zf::base(s344), zf::base(s412)));
      acc342.add(r343);
    }
    s338 = acc342.done();
  }
  return zf::mat(st, zf::uni(zf::base(s242), zf::base(s338)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s420;
  {
    zf::Acc acc424(st);
    for (zf::Arcs it421(st, b0); it421.next();) {
      if (!(it421.label == 1)) continue;
      rt.tick();
      const zf::Label h422 = it421.label;
      const zf::S t423 = it421.target;
      zf::S s426;
      {
        zf::Acc acc430(st);
        for (zf::Arcs it427(st, t423); it427.next();) {
          if (!(it427.label == 1)) continue;
          rt.tick();
          const zf::Label h428 = it427.label;
          const zf::S t429 = it427.target;
          zf::S s432;
          {
            zf::Acc acc436(st);
            for (zf::Arcs it433(st, t429); it433.next();) {
              if (!(it433.label == 2)) continue;
              rt.tick();
              const zf::Label h434 = it433.label;
              const zf::S t435 = it433.target;
              const zf::S s438 = zf::has_depth_in(st, t435, 1, {2}, true) ? L0 : zf::kEmpty;
              const zf::S r437 = s438;
              acc436.add(r437);
            }
            s432 = acc436.done();
          }
          const zf::S r431 = s432;
          acc430.add(r431);
        }
        s426 = acc430.done();
      }
      const zf::Path p439 = zf::Path::cat(a0, K0);
      zf::S s440;
      {
        zf::Acc acc444(st);
        for (zf::Arcs it441(st, t423); it441.next();) {
          if (!(it441.label == 2)) continue;
          rt.tick();
          const zf::Label h442 = it441.label;
          const zf::S t443 = it441.target;
          const zf::S s446 = zf::has_depth_in(st, t443, 1, {2}, true) ? L0 : zf::kEmpty;
          const zf::S r445 = s446;
          acc444.add(r445);
        }
        s440 = acc444.done();
      }
      const zf::Path p447 = zf::Path::cat(a0, K7);
      const zf::S r425 = zf::mat(st, zf::uni(zf::cat(zf::base(s426), zf::mat(st, zf::single(st, p439))), zf::cat(zf::base(s440), zf::mat(st, zf::single(st, p447)))));
      acc424.add(r425);
    }
    s420 = acc424.done();
  }
  zf::S s448;
  {
    zf::Acc acc452(st);
    for (zf::Arcs it449(st, b0); it449.next();) {
      if (!(it449.label == 2)) continue;
      rt.tick();
      const zf::Label h450 = it449.label;
      const zf::S t451 = it449.target;
      zf::S s454;
      {
        zf::Acc acc458(st);
        for (zf::Arcs it455(st, t451); it455.next();) {
          if (!(it455.label == 1)) continue;
          rt.tick();
          const zf::Label h456 = it455.label;
          const zf::S t457 = it455.target;
          zf::S s460;
          {
            zf::Acc acc464(st);
            for (zf::Arcs it461(st, t457); it461.next();) {
              if (!(it461.label == 2)) continue;
              rt.tick();
              const zf::Label h462 = it461.label;
              const zf::S t463 = it461.target;
              const zf::S s466 = zf::has_depth_in(st, t463, 1, {2}, true) ? L0 : zf::kEmpty;
              const zf::S r465 = s466;
              acc464.add(r465);
            }
            s460 = acc464.done();
          }
          const zf::S r459 = s460;
          acc458.add(r459);
        }
        s454 = acc458.done();
      }
      const zf::Path p467 = zf::Path::cat(a0, K10);
      zf::S s468 = zf::kEmpty;
      if (zf::has_depth_in(st, t451, 1, {2}, true)) {
        const zf::Path p469 = zf::Path::cat(a0, K11);
        s468 = zf::mat(st, zf::single(st, p469));
      }
      const zf::S r453 = zf::mat(st, zf::uni(zf::cat(zf::base(s454), zf::mat(st, zf::single(st, p467))), zf::base(s468)));
      acc452.add(r453);
    }
    s448 = acc452.done();
  }
  return zf::mat(st, zf::uni(zf::base(s420), zf::base(s448)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s470;
  {
    zf::Acc acc474(st);
    for (zf::Arcs it471(st, b0); it471.next();) {
      if (!(it471.label == 1)) continue;
      rt.tick();
      const zf::Label h472 = it471.label;
      const zf::S t473 = it471.target;
      zf::S s476;
      {
        zf::Acc acc480(st);
        for (zf::Arcs it477(st, t473); it477.next();) {
          if (!(it477.label == 1)) continue;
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
              const zf::S s488 = zf::has_depth_in(st, t485, 1, {2}, true) ? L0 : zf::kEmpty;
              const zf::S r487 = s488;
              acc486.add(r487);
            }
            s482 = acc486.done();
          }
          const zf::S r481 = s482;
          acc480.add(r481);
        }
        s476 = acc480.done();
      }
      const zf::Path p489 = zf::Path::cat(a0, K0);
      zf::S s490;
      {
        zf::Acc acc494(st);
        for (zf::Arcs it491(st, t473); it491.next();) {
          if (!(it491.label == 2)) continue;
          rt.tick();
          const zf::Label h492 = it491.label;
          const zf::S t493 = it491.target;
          const zf::S s496 = zf::has_depth_in(st, t493, 1, {2}, true) ? L0 : zf::kEmpty;
          const zf::S r495 = s496;
          acc494.add(r495);
        }
        s490 = acc494.done();
      }
      const zf::Path p497 = zf::Path::cat(a0, K7);
      const zf::S r475 = zf::mat(st, zf::uni(zf::cat(zf::base(s476), zf::mat(st, zf::single(st, p489))), zf::cat(zf::base(s490), zf::mat(st, zf::single(st, p497)))));
      acc474.add(r475);
    }
    s470 = acc474.done();
  }
  zf::S s498;
  {
    zf::Acc acc502(st);
    for (zf::Arcs it499(st, b0); it499.next();) {
      if (!(it499.label == 2)) continue;
      rt.tick();
      const zf::Label h500 = it499.label;
      const zf::S t501 = it499.target;
      zf::S s504;
      {
        zf::Acc acc508(st);
        for (zf::Arcs it505(st, t501); it505.next();) {
          if (!(it505.label == 1)) continue;
          rt.tick();
          const zf::Label h506 = it505.label;
          const zf::S t507 = it505.target;
          zf::S s510;
          {
            zf::Acc acc514(st);
            for (zf::Arcs it511(st, t507); it511.next();) {
              if (!(it511.label == 2)) continue;
              rt.tick();
              const zf::Label h512 = it511.label;
              const zf::S t513 = it511.target;
              const zf::S s516 = zf::has_depth_in(st, t513, 1, {2}, true) ? L0 : zf::kEmpty;
              const zf::S r515 = s516;
              acc514.add(r515);
            }
            s510 = acc514.done();
          }
          const zf::S r509 = s510;
          acc508.add(r509);
        }
        s504 = acc508.done();
      }
      const zf::Path p517 = zf::Path::cat(a0, K10);
      zf::S s518 = zf::kEmpty;
      if (zf::has_depth_in(st, t501, 1, {2}, true)) {
        const zf::Path p519 = zf::Path::cat(a0, K11);
        s518 = zf::mat(st, zf::single(st, p519));
      }
      const zf::S r503 = zf::mat(st, zf::uni(zf::cat(zf::base(s504), zf::mat(st, zf::single(st, p517))), zf::base(s518)));
      acc502.add(r503);
    }
    s498 = acc502.done();
  }
  return zf::mat(st, zf::uni(zf::base(s470), zf::base(s498)));
}
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s520 = st.take(b2, 0, 1u);
  const zf::S s521 = r6(rt, K1, s520, b1, b0, b2);
  return s521;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s522;
  {
    zf::Acc acc526(st);
    for (zf::Arcs it523(st, b0); it523.next();) {
      if (!(it523.label == 1)) continue;
      rt.tick();
      const zf::Label h524 = it523.label;
      const zf::S t525 = it523.target;
      zf::S s528;
      {
        zf::Acc acc532(st);
        for (zf::Arcs it529(st, t525); it529.next();) {
          if (!(it529.label == 1)) continue;
          rt.tick();
          const zf::Label h530 = it529.label;
          const zf::S t531 = it529.target;
          zf::S s534;
          {
            zf::Acc acc538(st);
            for (zf::Arcs it535(st, t531); it535.next();) {
              if (!(it535.label == 2)) continue;
              rt.tick();
              const zf::Label h536 = it535.label;
              const zf::S t537 = it535.target;
              zf::S s540;
              {
                zf::Acc acc544(st);
                for (zf::Arcs it541(st, t537); it541.next();) {
                  if (!(it541.label == 2)) continue;
                  rt.tick();
                  const zf::Label h542 = it541.label;
                  const zf::S t543 = it541.target;
                  const zf::Path p546 = zf::Path::cat(a0, K0);
                  const zf::S s547 = r5(rt, p546, t543);
                  const zf::S r545 = s547;
                  acc544.add(r545);
                }
                s540 = acc544.done();
              }
              const zf::S r539 = s540;
              acc538.add(r539);
            }
            s534 = acc538.done();
          }
          const zf::S r533 = s534;
          acc532.add(r533);
        }
        s528 = acc532.done();
      }
      zf::S s548;
      {
        zf::Acc acc552(st);
        for (zf::Arcs it549(st, t525); it549.next();) {
          if (!(it549.label == 2)) continue;
          rt.tick();
          const zf::Label h550 = it549.label;
          const zf::S t551 = it549.target;
          zf::S s554;
          {
            zf::Acc acc558(st);
            for (zf::Arcs it555(st, t551); it555.next();) {
              if (!(it555.label == 2)) continue;
              rt.tick();
              const zf::Label h556 = it555.label;
              const zf::S t557 = it555.target;
              const zf::Path p560 = zf::Path::cat(a0, K7);
              const zf::S s561 = r5(rt, p560, t557);
              const zf::S r559 = s561;
              acc558.add(r559);
            }
            s554 = acc558.done();
          }
          const zf::S r553 = s554;
          acc552.add(r553);
        }
        s548 = acc552.done();
      }
      const zf::S r527 = zf::mat(st, zf::uni(zf::base(s528), zf::base(s548)));
      acc526.add(r527);
    }
    s522 = acc526.done();
  }
  zf::S s562;
  {
    zf::Acc acc566(st);
    for (zf::Arcs it563(st, b0); it563.next();) {
      if (!(it563.label == 2)) continue;
      rt.tick();
      const zf::Label h564 = it563.label;
      const zf::S t565 = it563.target;
      zf::S s568;
      {
        zf::Acc acc572(st);
        for (zf::Arcs it569(st, t565); it569.next();) {
          if (!(it569.label == 1)) continue;
          rt.tick();
          const zf::Label h570 = it569.label;
          const zf::S t571 = it569.target;
          zf::S s574;
          {
            zf::Acc acc578(st);
            for (zf::Arcs it575(st, t571); it575.next();) {
              if (!(it575.label == 2)) continue;
              rt.tick();
              const zf::Label h576 = it575.label;
              const zf::S t577 = it575.target;
              zf::S s580;
              {
                zf::Acc acc584(st);
                for (zf::Arcs it581(st, t577); it581.next();) {
                  if (!(it581.label == 2)) continue;
                  rt.tick();
                  const zf::Label h582 = it581.label;
                  const zf::S t583 = it581.target;
                  const zf::Path p586 = zf::Path::cat(a0, K10);
                  const zf::S s587 = r5(rt, p586, t583);
                  const zf::S r585 = s587;
                  acc584.add(r585);
                }
                s580 = acc584.done();
              }
              const zf::S r579 = s580;
              acc578.add(r579);
            }
            s574 = acc578.done();
          }
          const zf::S r573 = s574;
          acc572.add(r573);
        }
        s568 = acc572.done();
      }
      zf::S s588;
      {
        zf::Acc acc592(st);
        for (zf::Arcs it589(st, t565); it589.next();) {
          if (!(it589.label == 2)) continue;
          rt.tick();
          const zf::Label h590 = it589.label;
          const zf::S t591 = it589.target;
          const zf::Path p594 = zf::Path::cat(a0, K11);
          const zf::S s595 = r5(rt, p594, t591);
          const zf::S r593 = s595;
          acc592.add(r593);
        }
        s588 = acc592.done();
      }
      const zf::S r567 = zf::mat(st, zf::uni(zf::base(s568), zf::base(s588)));
      acc566.add(r567);
    }
    s562 = acc566.done();
  }
  return zf::mat(st, zf::uni(zf::base(s522), zf::base(s562)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s596;
  {
    zf::Acc acc600(st);
    for (zf::Arcs it597(st, b0); it597.next();) {
      if (!(it597.label == 1)) continue;
      rt.tick();
      const zf::Label h598 = it597.label;
      const zf::S t599 = it597.target;
      zf::S s602;
      {
        zf::Acc acc606(st);
        for (zf::Arcs it603(st, t599); it603.next();) {
          if (!(it603.label == 1)) continue;
          rt.tick();
          const zf::Label h604 = it603.label;
          const zf::S t605 = it603.target;
          zf::S s608;
          {
            zf::Acc acc612(st);
            for (zf::Arcs it609(st, t605); it609.next();) {
              if (!(it609.label == 1)) continue;
              rt.tick();
              const zf::Label h610 = it609.label;
              const zf::S t611 = it609.target;
              const zf::S s614 = r7(rt, K2, a0, t611);
              const zf::S r613 = s614;
              acc612.add(r613);
            }
            s608 = acc612.done();
          }
          zf::S s615;
          {
            zf::Acc acc619(st);
            for (zf::Arcs it616(st, t605); it616.next();) {
              if (!(it616.label == 2)) continue;
              rt.tick();
              const zf::Label h617 = it616.label;
              const zf::S t618 = it616.target;
              zf::S s621;
              {
                zf::Acc acc625(st);
                for (zf::Arcs it622(st, t618); it622.next();) {
                  if (!(it622.label == 1)) continue;
                  rt.tick();
                  const zf::Label h623 = it622.label;
                  const zf::S t624 = it622.target;
                  zf::S s627;
                  {
                    zf::Acc acc631(st);
                    for (zf::Arcs it628(st, t624); it628.next();) {
                      if (!(it628.label == 1)) continue;
                      rt.tick();
                      const zf::Label h629 = it628.label;
                      const zf::S t630 = it628.target;
                      zf::S s633;
                      {
                        zf::Acc acc637(st);
                        for (zf::Arcs it634(st, t630); it634.next();) {
                          if (!(it634.label == 2)) continue;
                          rt.tick();
                          const zf::Label h635 = it634.label;
                          const zf::S t636 = it634.target;
                          const zf::S s639 = zf::has_depth_in(st, t636, 1, {2}, true) ? L0 : zf::kEmpty;
                          const zf::S r638 = s639;
                          acc637.add(r638);
                        }
                        s633 = acc637.done();
                      }
                      const zf::S r632 = s633;
                      acc631.add(r632);
                    }
                    s627 = acc631.done();
                  }
                  const zf::Path p640 = zf::Path::cat(K5, a0);
                  zf::S s641;
                  {
                    zf::Acc acc645(st);
                    for (zf::Arcs it642(st, t624); it642.next();) {
                      if (!(it642.label == 2)) continue;
                      rt.tick();
                      const zf::Label h643 = it642.label;
                      const zf::S t644 = it642.target;
                      const zf::S s647 = zf::has_depth_in(st, t644, 1, {2}, true) ? L0 : zf::kEmpty;
                      const zf::S r646 = s647;
                      acc645.add(r646);
                    }
                    s641 = acc645.done();
                  }
                  const zf::Path p648 = zf::Path::cat(K6, a0);
                  const zf::S r626 = zf::mat(st, zf::uni(zf::cat(zf::base(s627), zf::mat(st, zf::single(st, p640))), zf::cat(zf::base(s641), zf::mat(st, zf::single(st, p648)))));
                  acc625.add(r626);
                }
                s621 = acc625.done();
              }
              zf::S s649 = zf::kEmpty;
              if (zf::has_depth_in(st, t618, 1, {2}, true)) {
                const zf::Path p650 = zf::Path::cat(K0, a0);
                s649 = zf::mat(st, zf::single(st, p650));
              }
              const zf::S r620 = zf::mat(st, zf::uni(zf::base(s621), zf::base(s649)));
              acc619.add(r620);
            }
            s615 = acc619.done();
          }
          const zf::S r607 = zf::mat(st, zf::uni(zf::base(s608), zf::base(s615)));
          acc606.add(r607);
        }
        s602 = acc606.done();
      }
      zf::S s651;
      {
        zf::Acc acc655(st);
        for (zf::Arcs it652(st, t599); it652.next();) {
          if (!(it652.label == 2)) continue;
          rt.tick();
          const zf::Label h653 = it652.label;
          const zf::S t654 = it652.target;
          zf::S s657;
          {
            zf::Acc acc661(st);
            for (zf::Arcs it658(st, t654); it658.next();) {
              if (!(it658.label == 1)) continue;
              rt.tick();
              const zf::Label h659 = it658.label;
              const zf::S t660 = it658.target;
              const zf::S s663 = r7(rt, K3, a0, t660);
              const zf::S r662 = s663;
              acc661.add(r662);
            }
            s657 = acc661.done();
          }
          zf::S s664 = zf::kEmpty;
          if (zf::has_depth_in(st, t654, 1, {2}, true)) {
            const zf::Path p665 = zf::Path::cat(K7, a0);
            s664 = zf::mat(st, zf::single(st, p665));
          }
          const zf::S r656 = zf::mat(st, zf::uni(zf::base(s657), zf::base(s664)));
          acc655.add(r656);
        }
        s651 = acc655.done();
      }
      const zf::S r601 = zf::mat(st, zf::uni(zf::base(s602), zf::base(s651)));
      acc600.add(r601);
    }
    s596 = acc600.done();
  }
  zf::S s666;
  {
    zf::Acc acc670(st);
    for (zf::Arcs it667(st, b0); it667.next();) {
      if (!(it667.label == 2)) continue;
      rt.tick();
      const zf::Label h668 = it667.label;
      const zf::S t669 = it667.target;
      zf::S s672;
      {
        zf::Acc acc676(st);
        for (zf::Arcs it673(st, t669); it673.next();) {
          if (!(it673.label == 1)) continue;
          rt.tick();
          const zf::Label h674 = it673.label;
          const zf::S t675 = it673.target;
          zf::S s678;
          {
            zf::Acc acc682(st);
            for (zf::Arcs it679(st, t675); it679.next();) {
              if (!(it679.label == 1)) continue;
              rt.tick();
              const zf::Label h680 = it679.label;
              const zf::S t681 = it679.target;
              const zf::S s684 = r7(rt, K4, a0, t681);
              const zf::S r683 = s684;
              acc682.add(r683);
            }
            s678 = acc682.done();
          }
          zf::S s685;
          {
            zf::Acc acc689(st);
            for (zf::Arcs it686(st, t675); it686.next();) {
              if (!(it686.label == 2)) continue;
              rt.tick();
              const zf::Label h687 = it686.label;
              const zf::S t688 = it686.target;
              zf::S s691;
              {
                zf::Acc acc695(st);
                for (zf::Arcs it692(st, t688); it692.next();) {
                  if (!(it692.label == 1)) continue;
                  rt.tick();
                  const zf::Label h693 = it692.label;
                  const zf::S t694 = it692.target;
                  zf::S s697;
                  {
                    zf::Acc acc701(st);
                    for (zf::Arcs it698(st, t694); it698.next();) {
                      if (!(it698.label == 1)) continue;
                      rt.tick();
                      const zf::Label h699 = it698.label;
                      const zf::S t700 = it698.target;
                      zf::S s703;
                      {
                        zf::Acc acc707(st);
                        for (zf::Arcs it704(st, t700); it704.next();) {
                          if (!(it704.label == 2)) continue;
                          rt.tick();
                          const zf::Label h705 = it704.label;
                          const zf::S t706 = it704.target;
                          const zf::S s709 = zf::has_depth_in(st, t706, 1, {2}, true) ? L0 : zf::kEmpty;
                          const zf::S r708 = s709;
                          acc707.add(r708);
                        }
                        s703 = acc707.done();
                      }
                      const zf::S r702 = s703;
                      acc701.add(r702);
                    }
                    s697 = acc701.done();
                  }
                  const zf::Path p710 = zf::Path::cat(K8, a0);
                  zf::S s711;
                  {
                    zf::Acc acc715(st);
                    for (zf::Arcs it712(st, t694); it712.next();) {
                      if (!(it712.label == 2)) continue;
                      rt.tick();
                      const zf::Label h713 = it712.label;
                      const zf::S t714 = it712.target;
                      const zf::S s717 = zf::has_depth_in(st, t714, 1, {2}, true) ? L0 : zf::kEmpty;
                      const zf::S r716 = s717;
                      acc715.add(r716);
                    }
                    s711 = acc715.done();
                  }
                  const zf::Path p718 = zf::Path::cat(K9, a0);
                  const zf::S r696 = zf::mat(st, zf::uni(zf::cat(zf::base(s697), zf::mat(st, zf::single(st, p710))), zf::cat(zf::base(s711), zf::mat(st, zf::single(st, p718)))));
                  acc695.add(r696);
                }
                s691 = acc695.done();
              }
              zf::S s719 = zf::kEmpty;
              if (zf::has_depth_in(st, t688, 1, {2}, true)) {
                const zf::Path p720 = zf::Path::cat(K10, a0);
                s719 = zf::mat(st, zf::single(st, p720));
              }
              const zf::S r690 = zf::mat(st, zf::uni(zf::base(s691), zf::base(s719)));
              acc689.add(r690);
            }
            s685 = acc689.done();
          }
          const zf::S r677 = zf::mat(st, zf::uni(zf::base(s678), zf::base(s685)));
          acc676.add(r677);
        }
        s672 = acc676.done();
      }
      zf::S s721 = zf::kEmpty;
      if (zf::has_depth_in(st, t669, 1, {2}, true)) {
        const zf::Path p722 = zf::Path::cat(K11, a0);
        s721 = zf::mat(st, zf::single(st, p722));
      }
      const zf::S r671 = zf::mat(st, zf::uni(zf::base(s672), zf::base(s721)));
      acc670.add(r671);
    }
    s666 = acc670.done();
  }
  return zf::mat(st, zf::uni(zf::base(s596), zf::base(s666)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s723;
  {
    zf::Acc acc727(st);
    for (zf::Arcs it724(st, b0); it724.next();) {
      if (!(it724.label == 1)) continue;
      rt.tick();
      const zf::Label h725 = it724.label;
      const zf::S t726 = it724.target;
      const zf::Path p729 = zf::Path::cat(a0, K12);
      const zf::S s730 = r8(rt, p729, t726, b1, b2, b3);
      const zf::S r728 = s730;
      acc727.add(r728);
    }
    s723 = acc727.done();
  }
  zf::S s731;
  {
    zf::Acc acc735(st);
    for (zf::Arcs it732(st, b0); it732.next();) {
      if (!(it732.label == 2)) continue;
      rt.tick();
      const zf::Label h733 = it732.label;
      const zf::S t734 = it732.target;
      const zf::Path p737 = zf::Path::cat(a0, K13);
      const zf::S s738 = r9(rt, p737, t734, b1, b2, b3);
      const zf::S r736 = s738;
      acc735.add(r736);
    }
    s731 = acc735.done();
  }
  return zf::mat(st, zf::uni(zf::base(s723), zf::base(s731)));
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s739;
  {
    zf::Acc acc743(st);
    for (zf::Arcs it740(st, b0); it740.next();) {
      if (!(it740.label == 1)) continue;
      rt.tick();
      const zf::Label h741 = it740.label;
      const zf::S t742 = it740.target;
      zf::S s745;
      {
        zf::Acc acc749(st);
        for (zf::Arcs it746(st, t742); it746.next();) {
          if (!(it746.label == 1)) continue;
          rt.tick();
          const zf::Label h747 = it746.label;
          const zf::S t748 = it746.target;
          zf::S s751;
          {
            zf::Acc acc755(st);
            for (zf::Arcs it752(st, t748); it752.next();) {
              if (!(it752.label == 2)) continue;
              rt.tick();
              const zf::Label h753 = it752.label;
              const zf::S t754 = it752.target;
              const zf::S s757 = zf::has_depth_in(st, t754, 1, {2}, true) ? L0 : zf::kEmpty;
              const zf::S r756 = s757;
              acc755.add(r756);
            }
            s751 = acc755.done();
          }
          const zf::S r750 = s751;
          acc749.add(r750);
        }
        s745 = acc749.done();
      }
      const zf::Path p758 = zf::Path::cat(a0, K0);
      const zf::Path p759 = zf::Path::cat(p758, a1);
      zf::S s760;
      {
        zf::Acc acc764(st);
        for (zf::Arcs it761(st, t742); it761.next();) {
          if (!(it761.label == 2)) continue;
          rt.tick();
          const zf::Label h762 = it761.label;
          const zf::S t763 = it761.target;
          const zf::S s766 = zf::has_depth_in(st, t763, 1, {2}, true) ? L0 : zf::kEmpty;
          const zf::S r765 = s766;
          acc764.add(r765);
        }
        s760 = acc764.done();
      }
      const zf::Path p767 = zf::Path::cat(a0, K7);
      const zf::Path p768 = zf::Path::cat(p767, a1);
      const zf::S r744 = zf::mat(st, zf::uni(zf::cat(zf::base(s745), zf::mat(st, zf::single(st, p759))), zf::cat(zf::base(s760), zf::mat(st, zf::single(st, p768)))));
      acc743.add(r744);
    }
    s739 = acc743.done();
  }
  zf::S s769;
  {
    zf::Acc acc773(st);
    for (zf::Arcs it770(st, b0); it770.next();) {
      if (!(it770.label == 2)) continue;
      rt.tick();
      const zf::Label h771 = it770.label;
      const zf::S t772 = it770.target;
      zf::S s775;
      {
        zf::Acc acc779(st);
        for (zf::Arcs it776(st, t772); it776.next();) {
          if (!(it776.label == 1)) continue;
          rt.tick();
          const zf::Label h777 = it776.label;
          const zf::S t778 = it776.target;
          zf::S s781;
          {
            zf::Acc acc785(st);
            for (zf::Arcs it782(st, t778); it782.next();) {
              if (!(it782.label == 2)) continue;
              rt.tick();
              const zf::Label h783 = it782.label;
              const zf::S t784 = it782.target;
              const zf::S s787 = zf::has_depth_in(st, t784, 1, {2}, true) ? L0 : zf::kEmpty;
              const zf::S r786 = s787;
              acc785.add(r786);
            }
            s781 = acc785.done();
          }
          const zf::S r780 = s781;
          acc779.add(r780);
        }
        s775 = acc779.done();
      }
      const zf::Path p788 = zf::Path::cat(a0, K10);
      const zf::Path p789 = zf::Path::cat(p788, a1);
      zf::S s790 = zf::kEmpty;
      if (zf::has_depth_in(st, t772, 1, {2}, true)) {
        const zf::Path p791 = zf::Path::cat(a0, K11);
        const zf::Path p792 = zf::Path::cat(p791, a1);
        s790 = zf::mat(st, zf::single(st, p792));
      }
      const zf::S r774 = zf::mat(st, zf::uni(zf::cat(zf::base(s775), zf::mat(st, zf::single(st, p789))), zf::base(s790)));
      acc773.add(r774);
    }
    s769 = acc773.done();
  }
  return zf::mat(st, zf::uni(zf::base(s739), zf::base(s769)));
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s793;
  {
    zf::Acc acc797(st);
    for (zf::Arcs it794(st, b0); it794.next();) {
      if (!(it794.label == 1)) continue;
      rt.tick();
      const zf::Label h795 = it794.label;
      const zf::S t796 = it794.target;
      const zf::Path p799 = zf::Path::cat(a0, K12);
      const zf::S s800 = r10(rt, p799, t796, b1, b2, b3);
      const zf::S r798 = s800;
      acc797.add(r798);
    }
    s793 = acc797.done();
  }
  zf::S s801;
  {
    zf::Acc acc805(st);
    for (zf::Arcs it802(st, b0); it802.next();) {
      if (!(it802.label == 2)) continue;
      rt.tick();
      const zf::Label h803 = it802.label;
      const zf::S t804 = it802.target;
      const zf::Path p807 = zf::Path::cat(a0, K13);
      const zf::S s808 = r11(rt, p807, t804, b1, b2, b3);
      const zf::S r806 = s808;
      acc805.add(r806);
    }
    s801 = acc805.done();
  }
  return zf::mat(st, zf::uni(zf::base(s793), zf::base(s801)));
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s809;
  {
    zf::Acc acc813(st);
    for (zf::Arcs it810(st, b0); it810.next();) {
      if (!(it810.label == 1)) continue;
      rt.tick();
      const zf::Label h811 = it810.label;
      const zf::S t812 = it810.target;
      const zf::Path p815 = zf::Path::cat(a0, K12);
      const zf::S s816 = r10(rt, p815, t812, b1, b2, b3);
      const zf::S r814 = s816;
      acc813.add(r814);
    }
    s809 = acc813.done();
  }
  zf::S s817;
  {
    zf::Acc acc821(st);
    for (zf::Arcs it818(st, b0); it818.next();) {
      if (!(it818.label == 2)) continue;
      rt.tick();
      const zf::Label h819 = it818.label;
      const zf::S t820 = it818.target;
      const zf::Path p823 = zf::Path::cat(a0, K13);
      const zf::S s824 = r12(rt, p823, t820, b1, b2, b3);
      const zf::S r822 = s824;
      acc821.add(r822);
    }
    s817 = acc821.done();
  }
  return zf::mat(st, zf::uni(zf::base(s809), zf::base(s817)));
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s825;
  {
    zf::Acc acc829(st);
    for (zf::Arcs it826(st, b0); it826.next();) {
      if (!(it826.label == 1)) continue;
      rt.tick();
      const zf::Label h827 = it826.label;
      const zf::S t828 = it826.target;
      const zf::Path p831 = zf::Path::cat(a0, K12);
      const zf::S s832 = r13(rt, p831, t828, b1, b2, b3);
      const zf::S r830 = s832;
      acc829.add(r830);
    }
    s825 = acc829.done();
  }
  zf::S s833;
  {
    zf::Acc acc837(st);
    for (zf::Arcs it834(st, b0); it834.next();) {
      if (!(it834.label == 2)) continue;
      rt.tick();
      const zf::Label h835 = it834.label;
      const zf::S t836 = it834.target;
      const zf::Path p839 = zf::Path::cat(a0, K13);
      const zf::S s840 = r14(rt, p839, t836, b1, b2, b3);
      const zf::S r838 = s840;
      acc837.add(r838);
    }
    s833 = acc837.done();
  }
  return zf::mat(st, zf::uni(zf::base(s825), zf::base(s833)));
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s841;
  {
    zf::Acc acc845(st);
    for (zf::Arcs it842(st, b0); it842.next();) {
      if (!(it842.label == 1)) continue;
      rt.tick();
      const zf::Label h843 = it842.label;
      const zf::S t844 = it842.target;
      const zf::Path p847 = zf::Path::cat(a0, K12);
      const zf::S s848 = r13(rt, p847, t844, b1, b2, b3);
      const zf::S r846 = s848;
      acc845.add(r846);
    }
    s841 = acc845.done();
  }
  zf::S s849;
  {
    zf::Acc acc853(st);
    for (zf::Arcs it850(st, b0); it850.next();) {
      if (!(it850.label == 2)) continue;
      rt.tick();
      const zf::Label h851 = it850.label;
      const zf::S t852 = it850.target;
      const zf::Path p855 = zf::Path::cat(a0, K13);
      const zf::S s856 = r12(rt, p855, t852, b1, b2, b3);
      const zf::S r854 = s856;
      acc853.add(r854);
    }
    s849 = acc853.done();
  }
  return zf::mat(st, zf::uni(zf::base(s841), zf::base(s849)));
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s857 = zf::mat(st, zf::single(st, a0));
  const zf::S s858 = r15(rt, b2, b3, s857);
  const zf::S s859 = r15(rt, b1, b3, s857);
  const zf::S s860 = zf::mat(st, zf::sub(zf::inter(zf::base(s858), zf::base(s859)), zf::base(s857)));
  const zf::S s861 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s858), zf::base(s859))));
  const zf::S s862 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s859), zf::base(s858))));
  const zf::S s863 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s858)), zf::base(s859))));
  return zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s860), a0)), s861, s862, s863}));
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s864;
  {
    zf::Acc acc868(st);
    for (zf::Arcs it865(st, b0); it865.next();) {
      if (!(it865.label == 1)) continue;
      rt.tick();
      const zf::Label h866 = it865.label;
      const zf::S t867 = it865.target;
      const zf::Path p870 = zf::Path::cat(a0, K12);
      const zf::S s871 = r16(rt, p870, t867, b1, b2, b3);
      const zf::S r869 = s871;
      acc868.add(r869);
    }
    s864 = acc868.done();
  }
  zf::S s872;
  {
    zf::Acc acc876(st);
    for (zf::Arcs it873(st, b0); it873.next();) {
      if (!(it873.label == 2)) continue;
      rt.tick();
      const zf::Label h874 = it873.label;
      const zf::S t875 = it873.target;
      const zf::Path p878 = zf::Path::cat(a0, K13);
      const zf::S s879 = r17(rt, p878, t875, b1, b2, b3);
      const zf::S r877 = s879;
      acc876.add(r877);
    }
    s872 = acc876.done();
  }
  return zf::mat(st, zf::uni(zf::base(s864), zf::base(s872)));
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s880;
  {
    zf::Acc acc884(st);
    for (zf::Arcs it881(st, b0); it881.next();) {
      if (!(it881.label == 1)) continue;
      rt.tick();
      const zf::Label h882 = it881.label;
      const zf::S t883 = it881.target;
      const zf::Path p886 = zf::Path::cat(a0, K12);
      const zf::S s887 = r16(rt, p886, t883, b1, b2, b3);
      const zf::S r885 = s887;
      acc884.add(r885);
    }
    s880 = acc884.done();
  }
  zf::S s888;
  {
    zf::Acc acc892(st);
    for (zf::Arcs it889(st, b0); it889.next();) {
      if (!(it889.label == 2)) continue;
      rt.tick();
      const zf::Label h890 = it889.label;
      const zf::S t891 = it889.target;
      const zf::Path p894 = zf::Path::cat(a0, K13);
      const zf::S s895 = r12(rt, p894, t891, b1, b2, b3);
      const zf::S r893 = s895;
      acc892.add(r893);
    }
    s888 = acc892.done();
  }
  return zf::mat(st, zf::uni(zf::base(s880), zf::base(s888)));
}
static zf::S r15(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s896;
  {
    zf::S cur897 = b2;
    zf::S delta898 = b2;
    for (;;) {
      rt.tick();
      const zf::S s901 = zf::mat(st, zf::res(st, zf::base(b0), zf::inter(zf::base(delta898), zf::base(b1))));
      zf::S s900;
      {
        zf::Acc acc905(st);
        for (zf::Arcs it902(st, s901); it902.next();) {
          if (!(it902.label == 1)) continue;
          rt.tick();
          const zf::Label h903 = it902.label;
          const zf::S t904 = it902.target;
          zf::S s907;
          {
            zf::Acc acc911(st);
            for (zf::Arcs it908(st, t904); it908.next();) {
              if (!(it908.label == 1)) continue;
              rt.tick();
              const zf::Label h909 = it908.label;
              const zf::S t910 = it908.target;
              zf::S s913;
              {
                zf::Acc acc917(st);
                for (zf::Arcs it914(st, t910); it914.next();) {
                  if (!(it914.label == 1)) continue;
                  rt.tick();
                  const zf::Label h915 = it914.label;
                  const zf::S t916 = it914.target;
                  const zf::S s919 = r18(rt, t916);
                  const zf::S r918 = s919;
                  acc917.add(r918);
                }
                s913 = acc917.done();
              }
              zf::S s920;
              {
                zf::Acc acc924(st);
                for (zf::Arcs it921(st, t910); it921.next();) {
                  if (!(it921.label == 2)) continue;
                  rt.tick();
                  const zf::Label h922 = it921.label;
                  const zf::S t923 = it921.target;
                  zf::S s926;
                  {
                    zf::Acc acc930(st);
                    for (zf::Arcs it927(st, t923); it927.next();) {
                      if (!(it927.label == 1)) continue;
                      rt.tick();
                      const zf::Label h928 = it927.label;
                      const zf::S t929 = it927.target;
                      zf::S s932;
                      {
                        zf::Acc acc936(st);
                        for (zf::Arcs it933(st, t929); it933.next();) {
                          if (!(it933.label == 1)) continue;
                          rt.tick();
                          const zf::Label h934 = it933.label;
                          const zf::S t935 = it933.target;
                          zf::S s938;
                          {
                            zf::Acc acc942(st);
                            for (zf::Arcs it939(st, t935); it939.next();) {
                              if (!(it939.label == 2)) continue;
                              rt.tick();
                              const zf::Label h940 = it939.label;
                              const zf::S t941 = it939.target;
                              zf::S s944;
                              {
                                zf::Acc acc948(st);
                                for (zf::Arcs it945(st, t941); it945.next();) {
                                  if (!(it945.label == 2)) continue;
                                  rt.tick();
                                  const zf::Label h946 = it945.label;
                                  const zf::S t947 = it945.target;
                                  const zf::S r949 = t947;
                                  acc948.add(r949);
                                }
                                s944 = acc948.done();
                              }
                              const zf::S r943 = s944;
                              acc942.add(r943);
                            }
                            s938 = acc942.done();
                          }
                          const zf::S r937 = s938;
                          acc936.add(r937);
                        }
                        s932 = acc936.done();
                      }
                      zf::S s950;
                      {
                        zf::Acc acc954(st);
                        for (zf::Arcs it951(st, t929); it951.next();) {
                          if (!(it951.label == 2)) continue;
                          rt.tick();
                          const zf::Label h952 = it951.label;
                          const zf::S t953 = it951.target;
                          zf::S s956;
                          {
                            zf::Acc acc960(st);
                            for (zf::Arcs it957(st, t953); it957.next();) {
                              if (!(it957.label == 2)) continue;
                              rt.tick();
                              const zf::Label h958 = it957.label;
                              const zf::S t959 = it957.target;
                              const zf::S r961 = t959;
                              acc960.add(r961);
                            }
                            s956 = acc960.done();
                          }
                          const zf::S r955 = s956;
                          acc954.add(r955);
                        }
                        s950 = acc954.done();
                      }
                      const zf::S r931 = zf::mat(st, zf::uni(zf::base(s932), zf::base(s950)));
                      acc930.add(r931);
                    }
                    s926 = acc930.done();
                  }
                  zf::S s962;
                  {
                    zf::Acc acc966(st);
                    for (zf::Arcs it963(st, t923); it963.next();) {
                      if (!(it963.label == 2)) continue;
                      rt.tick();
                      const zf::Label h964 = it963.label;
                      const zf::S t965 = it963.target;
                      const zf::S r967 = t965;
                      acc966.add(r967);
                    }
                    s962 = acc966.done();
                  }
                  const zf::S r925 = zf::mat(st, zf::uni(zf::base(s926), zf::base(s962)));
                  acc924.add(r925);
                }
                s920 = acc924.done();
              }
              const zf::S r912 = zf::mat(st, zf::uni(zf::base(s913), zf::base(s920)));
              acc911.add(r912);
            }
            s907 = acc911.done();
          }
          zf::S s968;
          {
            zf::Acc acc972(st);
            for (zf::Arcs it969(st, t904); it969.next();) {
              if (!(it969.label == 2)) continue;
              rt.tick();
              const zf::Label h970 = it969.label;
              const zf::S t971 = it969.target;
              zf::S s974;
              {
                zf::Acc acc978(st);
                for (zf::Arcs it975(st, t971); it975.next();) {
                  if (!(it975.label == 1)) continue;
                  rt.tick();
                  const zf::Label h976 = it975.label;
                  const zf::S t977 = it975.target;
                  const zf::S s980 = r18(rt, t977);
                  const zf::S r979 = s980;
                  acc978.add(r979);
                }
                s974 = acc978.done();
              }
              zf::S s981;
              {
                zf::Acc acc985(st);
                for (zf::Arcs it982(st, t971); it982.next();) {
                  if (!(it982.label == 2)) continue;
                  rt.tick();
                  const zf::Label h983 = it982.label;
                  const zf::S t984 = it982.target;
                  const zf::S r986 = t984;
                  acc985.add(r986);
                }
                s981 = acc985.done();
              }
              const zf::S r973 = zf::mat(st, zf::uni(zf::base(s974), zf::base(s981)));
              acc972.add(r973);
            }
            s968 = acc972.done();
          }
          const zf::S r906 = zf::mat(st, zf::uni(zf::base(s907), zf::base(s968)));
          acc905.add(r906);
        }
        s900 = acc905.done();
      }
      zf::S s987;
      {
        zf::Acc acc991(st);
        for (zf::Arcs it988(st, s901); it988.next();) {
          if (!(it988.label == 2)) continue;
          rt.tick();
          const zf::Label h989 = it988.label;
          const zf::S t990 = it988.target;
          zf::S s993;
          {
            zf::Acc acc997(st);
            for (zf::Arcs it994(st, t990); it994.next();) {
              if (!(it994.label == 1)) continue;
              rt.tick();
              const zf::Label h995 = it994.label;
              const zf::S t996 = it994.target;
              zf::S s999;
              {
                zf::Acc acc1003(st);
                for (zf::Arcs it1000(st, t996); it1000.next();) {
                  if (!(it1000.label == 1)) continue;
                  rt.tick();
                  const zf::Label h1001 = it1000.label;
                  const zf::S t1002 = it1000.target;
                  const zf::S s1005 = r18(rt, t1002);
                  const zf::S r1004 = s1005;
                  acc1003.add(r1004);
                }
                s999 = acc1003.done();
              }
              zf::S s1006;
              {
                zf::Acc acc1010(st);
                for (zf::Arcs it1007(st, t996); it1007.next();) {
                  if (!(it1007.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1008 = it1007.label;
                  const zf::S t1009 = it1007.target;
                  zf::S s1012;
                  {
                    zf::Acc acc1016(st);
                    for (zf::Arcs it1013(st, t1009); it1013.next();) {
                      if (!(it1013.label == 1)) continue;
                      rt.tick();
                      const zf::Label h1014 = it1013.label;
                      const zf::S t1015 = it1013.target;
                      zf::S s1018;
                      {
                        zf::Acc acc1022(st);
                        for (zf::Arcs it1019(st, t1015); it1019.next();) {
                          if (!(it1019.label == 1)) continue;
                          rt.tick();
                          const zf::Label h1020 = it1019.label;
                          const zf::S t1021 = it1019.target;
                          zf::S s1024;
                          {
                            zf::Acc acc1028(st);
                            for (zf::Arcs it1025(st, t1021); it1025.next();) {
                              if (!(it1025.label == 2)) continue;
                              rt.tick();
                              const zf::Label h1026 = it1025.label;
                              const zf::S t1027 = it1025.target;
                              zf::S s1030;
                              {
                                zf::Acc acc1034(st);
                                for (zf::Arcs it1031(st, t1027); it1031.next();) {
                                  if (!(it1031.label == 2)) continue;
                                  rt.tick();
                                  const zf::Label h1032 = it1031.label;
                                  const zf::S t1033 = it1031.target;
                                  const zf::S r1035 = t1033;
                                  acc1034.add(r1035);
                                }
                                s1030 = acc1034.done();
                              }
                              const zf::S r1029 = s1030;
                              acc1028.add(r1029);
                            }
                            s1024 = acc1028.done();
                          }
                          const zf::S r1023 = s1024;
                          acc1022.add(r1023);
                        }
                        s1018 = acc1022.done();
                      }
                      zf::S s1036;
                      {
                        zf::Acc acc1040(st);
                        for (zf::Arcs it1037(st, t1015); it1037.next();) {
                          if (!(it1037.label == 2)) continue;
                          rt.tick();
                          const zf::Label h1038 = it1037.label;
                          const zf::S t1039 = it1037.target;
                          zf::S s1042;
                          {
                            zf::Acc acc1046(st);
                            for (zf::Arcs it1043(st, t1039); it1043.next();) {
                              if (!(it1043.label == 2)) continue;
                              rt.tick();
                              const zf::Label h1044 = it1043.label;
                              const zf::S t1045 = it1043.target;
                              const zf::S r1047 = t1045;
                              acc1046.add(r1047);
                            }
                            s1042 = acc1046.done();
                          }
                          const zf::S r1041 = s1042;
                          acc1040.add(r1041);
                        }
                        s1036 = acc1040.done();
                      }
                      const zf::S r1017 = zf::mat(st, zf::uni(zf::base(s1018), zf::base(s1036)));
                      acc1016.add(r1017);
                    }
                    s1012 = acc1016.done();
                  }
                  zf::S s1048;
                  {
                    zf::Acc acc1052(st);
                    for (zf::Arcs it1049(st, t1009); it1049.next();) {
                      if (!(it1049.label == 2)) continue;
                      rt.tick();
                      const zf::Label h1050 = it1049.label;
                      const zf::S t1051 = it1049.target;
                      const zf::S r1053 = t1051;
                      acc1052.add(r1053);
                    }
                    s1048 = acc1052.done();
                  }
                  const zf::S r1011 = zf::mat(st, zf::uni(zf::base(s1012), zf::base(s1048)));
                  acc1010.add(r1011);
                }
                s1006 = acc1010.done();
              }
              const zf::S r998 = zf::mat(st, zf::uni(zf::base(s999), zf::base(s1006)));
              acc997.add(r998);
            }
            s993 = acc997.done();
          }
          zf::S s1054;
          {
            zf::Acc acc1058(st);
            for (zf::Arcs it1055(st, t990); it1055.next();) {
              if (!(it1055.label == 2)) continue;
              rt.tick();
              const zf::Label h1056 = it1055.label;
              const zf::S t1057 = it1055.target;
              const zf::S r1059 = t1057;
              acc1058.add(r1059);
            }
            s1054 = acc1058.done();
          }
          const zf::S r992 = zf::mat(st, zf::uni(zf::base(s993), zf::base(s1054)));
          acc991.add(r992);
        }
        s987 = acc991.done();
      }
      const zf::S step899 = zf::mat(st, zf::inter(zf::union_of({delta898, s900, s987}), zf::base(b1)));
      delta898 = st.sub(step899, cur897);
      if (delta898 == zf::kEmpty) break;
      cur897 = st.uni(cur897, delta898);
    }
    s896 = cur897;
  }
  return s896;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1060;
  {
    zf::Acc acc1064(st);
    for (zf::Arcs it1061(st, b0); it1061.next();) {
      if (!(it1061.label == 1)) continue;
      rt.tick();
      const zf::Label h1062 = it1061.label;
      const zf::S t1063 = it1061.target;
      const zf::Path p1066 = zf::Path::cat(a0, K12);
      const zf::S s1067 = r19(rt, p1066, t1063, b1, b2, b3);
      const zf::S r1065 = s1067;
      acc1064.add(r1065);
    }
    s1060 = acc1064.done();
  }
  zf::S s1068;
  {
    zf::Acc acc1072(st);
    for (zf::Arcs it1069(st, b0); it1069.next();) {
      if (!(it1069.label == 2)) continue;
      rt.tick();
      const zf::Label h1070 = it1069.label;
      const zf::S t1071 = it1069.target;
      const zf::Path p1074 = zf::Path::cat(a0, K13);
      const zf::S s1075 = r20(rt, p1074, t1071, b1, b2, b3);
      const zf::S r1073 = s1075;
      acc1072.add(r1073);
    }
    s1068 = acc1072.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1060), zf::base(s1068)));
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1076;
  {
    zf::Acc acc1080(st);
    for (zf::Arcs it1077(st, b0); it1077.next();) {
      if (!(it1077.label == 1)) continue;
      rt.tick();
      const zf::Label h1078 = it1077.label;
      const zf::S t1079 = it1077.target;
      const zf::Path p1082 = zf::Path::cat(a0, K12);
      const zf::S s1083 = r19(rt, p1082, t1079, b1, b2, b3);
      const zf::S r1081 = s1083;
      acc1080.add(r1081);
    }
    s1076 = acc1080.done();
  }
  zf::S s1084;
  {
    zf::Acc acc1088(st);
    for (zf::Arcs it1085(st, b0); it1085.next();) {
      if (!(it1085.label == 2)) continue;
      rt.tick();
      const zf::Label h1086 = it1085.label;
      const zf::S t1087 = it1085.target;
      const zf::Path p1090 = zf::Path::cat(a0, K13);
      const zf::S s1091 = r12(rt, p1090, t1087, b1, b2, b3);
      const zf::S r1089 = s1091;
      acc1088.add(r1089);
    }
    s1084 = acc1088.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1076), zf::base(s1084)));
}
static zf::S r18(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1092;
  {
    zf::Acc acc1096(st);
    for (zf::Arcs it1093(st, b0); it1093.next();) {
      if (!(it1093.label == 1)) continue;
      rt.tick();
      const zf::Label h1094 = it1093.label;
      const zf::S t1095 = it1093.target;
      zf::S s1098;
      {
        zf::Acc acc1102(st);
        for (zf::Arcs it1099(st, t1095); it1099.next();) {
          if (!(it1099.label == 1)) continue;
          rt.tick();
          const zf::Label h1100 = it1099.label;
          const zf::S t1101 = it1099.target;
          zf::S s1104;
          {
            zf::Acc acc1108(st);
            for (zf::Arcs it1105(st, t1101); it1105.next();) {
              if (!(it1105.label == 2)) continue;
              rt.tick();
              const zf::Label h1106 = it1105.label;
              const zf::S t1107 = it1105.target;
              zf::S s1110;
              {
                zf::Acc acc1114(st);
                for (zf::Arcs it1111(st, t1107); it1111.next();) {
                  if (!(it1111.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1112 = it1111.label;
                  const zf::S t1113 = it1111.target;
                  const zf::S r1115 = t1113;
                  acc1114.add(r1115);
                }
                s1110 = acc1114.done();
              }
              const zf::S r1109 = s1110;
              acc1108.add(r1109);
            }
            s1104 = acc1108.done();
          }
          const zf::S r1103 = s1104;
          acc1102.add(r1103);
        }
        s1098 = acc1102.done();
      }
      zf::S s1116;
      {
        zf::Acc acc1120(st);
        for (zf::Arcs it1117(st, t1095); it1117.next();) {
          if (!(it1117.label == 2)) continue;
          rt.tick();
          const zf::Label h1118 = it1117.label;
          const zf::S t1119 = it1117.target;
          zf::S s1122;
          {
            zf::Acc acc1126(st);
            for (zf::Arcs it1123(st, t1119); it1123.next();) {
              if (!(it1123.label == 2)) continue;
              rt.tick();
              const zf::Label h1124 = it1123.label;
              const zf::S t1125 = it1123.target;
              const zf::S r1127 = t1125;
              acc1126.add(r1127);
            }
            s1122 = acc1126.done();
          }
          const zf::S r1121 = s1122;
          acc1120.add(r1121);
        }
        s1116 = acc1120.done();
      }
      const zf::S r1097 = zf::mat(st, zf::uni(zf::base(s1098), zf::base(s1116)));
      acc1096.add(r1097);
    }
    s1092 = acc1096.done();
  }
  zf::S s1128;
  {
    zf::Acc acc1132(st);
    for (zf::Arcs it1129(st, b0); it1129.next();) {
      if (!(it1129.label == 2)) continue;
      rt.tick();
      const zf::Label h1130 = it1129.label;
      const zf::S t1131 = it1129.target;
      zf::S s1134;
      {
        zf::Acc acc1138(st);
        for (zf::Arcs it1135(st, t1131); it1135.next();) {
          if (!(it1135.label == 1)) continue;
          rt.tick();
          const zf::Label h1136 = it1135.label;
          const zf::S t1137 = it1135.target;
          zf::S s1140;
          {
            zf::Acc acc1144(st);
            for (zf::Arcs it1141(st, t1137); it1141.next();) {
              if (!(it1141.label == 2)) continue;
              rt.tick();
              const zf::Label h1142 = it1141.label;
              const zf::S t1143 = it1141.target;
              zf::S s1146;
              {
                zf::Acc acc1150(st);
                for (zf::Arcs it1147(st, t1143); it1147.next();) {
                  if (!(it1147.label == 2)) continue;
                  rt.tick();
                  const zf::Label h1148 = it1147.label;
                  const zf::S t1149 = it1147.target;
                  const zf::S r1151 = t1149;
                  acc1150.add(r1151);
                }
                s1146 = acc1150.done();
              }
              const zf::S r1145 = s1146;
              acc1144.add(r1145);
            }
            s1140 = acc1144.done();
          }
          const zf::S r1139 = s1140;
          acc1138.add(r1139);
        }
        s1134 = acc1138.done();
      }
      zf::S s1152;
      {
        zf::Acc acc1156(st);
        for (zf::Arcs it1153(st, t1131); it1153.next();) {
          if (!(it1153.label == 2)) continue;
          rt.tick();
          const zf::Label h1154 = it1153.label;
          const zf::S t1155 = it1153.target;
          const zf::S r1157 = t1155;
          acc1156.add(r1157);
        }
        s1152 = acc1156.done();
      }
      const zf::S r1133 = zf::mat(st, zf::uni(zf::base(s1134), zf::base(s1152)));
      acc1132.add(r1133);
    }
    s1128 = acc1132.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1092), zf::base(s1128)));
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1158;
  {
    zf::Acc acc1162(st);
    for (zf::Arcs it1159(st, b0); it1159.next();) {
      if (!(it1159.label == 2)) continue;
      rt.tick();
      const zf::Label h1160 = it1159.label;
      const zf::S t1161 = it1159.target;
      const zf::Path p1164 = zf::Path::cat(a0, K13);
      const zf::S s1165 = r21(rt, p1164, t1161, b1, b2, b3);
      const zf::S r1163 = s1165;
      acc1162.add(r1163);
    }
    s1158 = acc1162.done();
  }
  return s1158;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1166;
  {
    zf::Acc acc1170(st);
    for (zf::Arcs it1167(st, b0); it1167.next();) {
      if (!(it1167.label == 2)) continue;
      rt.tick();
      const zf::Label h1168 = it1167.label;
      const zf::S t1169 = it1167.target;
      const zf::Path p1172 = zf::Path::cat(a0, K13);
      const zf::S s1173 = r12(rt, p1172, t1169, b1, b2, b3);
      const zf::S r1171 = s1173;
      acc1170.add(r1171);
    }
    s1166 = acc1170.done();
  }
  return s1166;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s1174;
  {
    zf::Acc acc1178(st);
    for (zf::Arcs it1175(st, b0); it1175.next();) {
      if (!(it1175.label == 2)) continue;
      rt.tick();
      const zf::Label h1176 = it1175.label;
      const zf::S t1177 = it1175.target;
      const zf::Path p1180 = zf::Path::cat(a0, K13);
      const zf::S s1181 = r12(rt, p1180, t1177, b1, b2, b3);
      const zf::S r1179 = s1181;
      acc1178.add(r1179);
    }
    s1174 = acc1178.done();
  }
  return s1174;
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 1);
  L2 = rt.st.lit(L2d, L2e, 1);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 1);
  L5 = rt.st.lit(L5d, L5e, 1);
  L6 = rt.st.lit(L6d, L6e, 1);
  L7 = rt.st.lit(L7d, L7e, 1);
  L8 = rt.st.lit(L8d, L8e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K0);
  const zf::S s2 = r0(rt, K1, s1);
  zf::S s3;
  {
    zf::Acc acc7(st);
    for (zf::Arcs it4(st, s1); it4.next();) {
      if (!(it4.label == 1)) continue;
      rt.tick();
      const zf::Label h5 = it4.label;
      const zf::S t6 = it4.target;
      zf::S s9;
      {
        zf::Acc acc13(st);
        for (zf::Arcs it10(st, t6); it10.next();) {
          if (!(it10.label == 1)) continue;
          rt.tick();
          const zf::Label h11 = it10.label;
          const zf::S t12 = it10.target;
          zf::S s15;
          {
            zf::Acc acc19(st);
            for (zf::Arcs it16(st, t12); it16.next();) {
              if (!(it16.label == 1)) continue;
              rt.tick();
              const zf::Label h17 = it16.label;
              const zf::S t18 = it16.target;
              const zf::S s21 = r1(rt, K2, t18);
              const zf::S r20 = s21;
              acc19.add(r20);
            }
            s15 = acc19.done();
          }
          zf::S s22;
          {
            zf::Acc acc26(st);
            for (zf::Arcs it23(st, t12); it23.next();) {
              if (!(it23.label == 2)) continue;
              rt.tick();
              const zf::Label h24 = it23.label;
              const zf::S t25 = it23.target;
              zf::S s28;
              {
                zf::Acc acc32(st);
                for (zf::Arcs it29(st, t25); it29.next();) {
                  if (!(it29.label == 1)) continue;
                  rt.tick();
                  const zf::Label h30 = it29.label;
                  const zf::S t31 = it29.target;
                  zf::S s34;
                  {
                    zf::Acc acc38(st);
                    for (zf::Arcs it35(st, t31); it35.next();) {
                      if (!(it35.label == 1)) continue;
                      rt.tick();
                      const zf::Label h36 = it35.label;
                      const zf::S t37 = it35.target;
                      zf::S s40;
                      {
                        zf::Acc acc44(st);
                        for (zf::Arcs it41(st, t37); it41.next();) {
                          if (!(it41.label == 2)) continue;
                          rt.tick();
                          const zf::Label h42 = it41.label;
                          const zf::S t43 = it41.target;
                          const zf::S s46 = zf::has_depth_in(st, t43, 1, {2}, true) ? L0 : zf::kEmpty;
                          const zf::S r45 = s46;
                          acc44.add(r45);
                        }
                        s40 = acc44.done();
                      }
                      const zf::S r39 = s40;
                      acc38.add(r39);
                    }
                    s34 = acc38.done();
                  }
                  zf::S s47;
                  {
                    zf::Acc acc51(st);
                    for (zf::Arcs it48(st, t31); it48.next();) {
                      if (!(it48.label == 2)) continue;
                      rt.tick();
                      const zf::Label h49 = it48.label;
                      const zf::S t50 = it48.target;
                      const zf::S s53 = zf::has_depth_in(st, t50, 1, {2}, true) ? L0 : zf::kEmpty;
                      const zf::S r52 = s53;
                      acc51.add(r52);
                    }
                    s47 = acc51.done();
                  }
                  const zf::S r33 = zf::mat(st, zf::uni(zf::cat(zf::base(s34), L1), zf::cat(zf::base(s47), L2)));
                  acc32.add(r33);
                }
                s28 = acc32.done();
              }
              const zf::S s54 = zf::has_depth_in(st, t25, 1, {2}, true) ? L3 : zf::kEmpty;
              const zf::S r27 = zf::mat(st, zf::uni(zf::base(s28), zf::base(s54)));
              acc26.add(r27);
            }
            s22 = acc26.done();
          }
          const zf::S r14 = zf::mat(st, zf::uni(zf::base(s15), zf::base(s22)));
          acc13.add(r14);
        }
        s9 = acc13.done();
      }
      zf::S s55;
      {
        zf::Acc acc59(st);
        for (zf::Arcs it56(st, t6); it56.next();) {
          if (!(it56.label == 2)) continue;
          rt.tick();
          const zf::Label h57 = it56.label;
          const zf::S t58 = it56.target;
          zf::S s61;
          {
            zf::Acc acc65(st);
            for (zf::Arcs it62(st, t58); it62.next();) {
              if (!(it62.label == 1)) continue;
              rt.tick();
              const zf::Label h63 = it62.label;
              const zf::S t64 = it62.target;
              const zf::S s67 = r1(rt, K3, t64);
              const zf::S r66 = s67;
              acc65.add(r66);
            }
            s61 = acc65.done();
          }
          const zf::S s68 = zf::has_depth_in(st, t58, 1, {2}, true) ? L4 : zf::kEmpty;
          const zf::S r60 = zf::mat(st, zf::uni(zf::base(s61), zf::base(s68)));
          acc59.add(r60);
        }
        s55 = acc59.done();
      }
      const zf::S r8 = zf::mat(st, zf::uni(zf::base(s9), zf::base(s55)));
      acc7.add(r8);
    }
    s3 = acc7.done();
  }
  zf::S s69;
  {
    zf::Acc acc73(st);
    for (zf::Arcs it70(st, s1); it70.next();) {
      if (!(it70.label == 2)) continue;
      rt.tick();
      const zf::Label h71 = it70.label;
      const zf::S t72 = it70.target;
      zf::S s75;
      {
        zf::Acc acc79(st);
        for (zf::Arcs it76(st, t72); it76.next();) {
          if (!(it76.label == 1)) continue;
          rt.tick();
          const zf::Label h77 = it76.label;
          const zf::S t78 = it76.target;
          zf::S s81;
          {
            zf::Acc acc85(st);
            for (zf::Arcs it82(st, t78); it82.next();) {
              if (!(it82.label == 1)) continue;
              rt.tick();
              const zf::Label h83 = it82.label;
              const zf::S t84 = it82.target;
              const zf::S s87 = r1(rt, K4, t84);
              const zf::S r86 = s87;
              acc85.add(r86);
            }
            s81 = acc85.done();
          }
          zf::S s88;
          {
            zf::Acc acc92(st);
            for (zf::Arcs it89(st, t78); it89.next();) {
              if (!(it89.label == 2)) continue;
              rt.tick();
              const zf::Label h90 = it89.label;
              const zf::S t91 = it89.target;
              zf::S s94;
              {
                zf::Acc acc98(st);
                for (zf::Arcs it95(st, t91); it95.next();) {
                  if (!(it95.label == 1)) continue;
                  rt.tick();
                  const zf::Label h96 = it95.label;
                  const zf::S t97 = it95.target;
                  zf::S s100;
                  {
                    zf::Acc acc104(st);
                    for (zf::Arcs it101(st, t97); it101.next();) {
                      if (!(it101.label == 1)) continue;
                      rt.tick();
                      const zf::Label h102 = it101.label;
                      const zf::S t103 = it101.target;
                      zf::S s106;
                      {
                        zf::Acc acc110(st);
                        for (zf::Arcs it107(st, t103); it107.next();) {
                          if (!(it107.label == 2)) continue;
                          rt.tick();
                          const zf::Label h108 = it107.label;
                          const zf::S t109 = it107.target;
                          const zf::S s112 = zf::has_depth_in(st, t109, 1, {2}, true) ? L0 : zf::kEmpty;
                          const zf::S r111 = s112;
                          acc110.add(r111);
                        }
                        s106 = acc110.done();
                      }
                      const zf::S r105 = s106;
                      acc104.add(r105);
                    }
                    s100 = acc104.done();
                  }
                  zf::S s113;
                  {
                    zf::Acc acc117(st);
                    for (zf::Arcs it114(st, t97); it114.next();) {
                      if (!(it114.label == 2)) continue;
                      rt.tick();
                      const zf::Label h115 = it114.label;
                      const zf::S t116 = it114.target;
                      const zf::S s119 = zf::has_depth_in(st, t116, 1, {2}, true) ? L0 : zf::kEmpty;
                      const zf::S r118 = s119;
                      acc117.add(r118);
                    }
                    s113 = acc117.done();
                  }
                  const zf::S r99 = zf::mat(st, zf::uni(zf::cat(zf::base(s100), L5), zf::cat(zf::base(s113), L6)));
                  acc98.add(r99);
                }
                s94 = acc98.done();
              }
              const zf::S s120 = zf::has_depth_in(st, t91, 1, {2}, true) ? L7 : zf::kEmpty;
              const zf::S r93 = zf::mat(st, zf::uni(zf::base(s94), zf::base(s120)));
              acc92.add(r93);
            }
            s88 = acc92.done();
          }
          const zf::S r80 = zf::mat(st, zf::uni(zf::base(s81), zf::base(s88)));
          acc79.add(r80);
        }
        s75 = acc79.done();
      }
      const zf::S s121 = zf::has_depth_in(st, t72, 1, {2}, true) ? L8 : zf::kEmpty;
      const zf::S r74 = zf::mat(st, zf::uni(zf::base(s75), zf::base(s121)));
      acc73.add(r74);
    }
    s69 = acc73.done();
  }
  zf::S s122;
  {
    zf::Acc acc126(st);
    for (zf::Arcs it123(st, s2); it123.next();) {
      if (!(it123.label == 1)) continue;
      rt.tick();
      const zf::Label h124 = it123.label;
      const zf::S t125 = it123.target;
      zf::S s128;
      {
        zf::Acc acc132(st);
        for (zf::Arcs it129(st, t125); it129.next();) {
          if (!(it129.label == 1)) continue;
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
              const zf::S s140 = r2(rt, K2, t137);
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
              zf::S s147;
              {
                zf::Acc acc151(st);
                for (zf::Arcs it148(st, t144); it148.next();) {
                  if (!(it148.label == 1)) continue;
                  rt.tick();
                  const zf::Label h149 = it148.label;
                  const zf::S t150 = it148.target;
                  zf::S s153;
                  {
                    zf::Acc acc157(st);
                    for (zf::Arcs it154(st, t150); it154.next();) {
                      if (!(it154.label == 1)) continue;
                      rt.tick();
                      const zf::Label h155 = it154.label;
                      const zf::S t156 = it154.target;
                      zf::S s159;
                      {
                        zf::Acc acc163(st);
                        for (zf::Arcs it160(st, t156); it160.next();) {
                          if (!(it160.label == 2)) continue;
                          rt.tick();
                          const zf::Label h161 = it160.label;
                          const zf::S t162 = it160.target;
                          const zf::S s165 = zf::has_depth_in(st, t162, 1, {2}, true) ? L0 : zf::kEmpty;
                          const zf::S r164 = s165;
                          acc163.add(r164);
                        }
                        s159 = acc163.done();
                      }
                      const zf::S r158 = s159;
                      acc157.add(r158);
                    }
                    s153 = acc157.done();
                  }
                  zf::S s166;
                  {
                    zf::Acc acc170(st);
                    for (zf::Arcs it167(st, t150); it167.next();) {
                      if (!(it167.label == 2)) continue;
                      rt.tick();
                      const zf::Label h168 = it167.label;
                      const zf::S t169 = it167.target;
                      const zf::S s172 = zf::has_depth_in(st, t169, 1, {2}, true) ? L0 : zf::kEmpty;
                      const zf::S r171 = s172;
                      acc170.add(r171);
                    }
                    s166 = acc170.done();
                  }
                  const zf::S r152 = zf::mat(st, zf::uni(zf::cat(zf::base(s153), L1), zf::cat(zf::base(s166), L2)));
                  acc151.add(r152);
                }
                s147 = acc151.done();
              }
              const zf::S s173 = zf::has_depth_in(st, t144, 1, {2}, true) ? L3 : zf::kEmpty;
              const zf::S r146 = zf::mat(st, zf::uni(zf::base(s147), zf::base(s173)));
              acc145.add(r146);
            }
            s141 = acc145.done();
          }
          const zf::S r133 = zf::mat(st, zf::uni(zf::base(s134), zf::base(s141)));
          acc132.add(r133);
        }
        s128 = acc132.done();
      }
      zf::S s174;
      {
        zf::Acc acc178(st);
        for (zf::Arcs it175(st, t125); it175.next();) {
          if (!(it175.label == 2)) continue;
          rt.tick();
          const zf::Label h176 = it175.label;
          const zf::S t177 = it175.target;
          zf::S s180;
          {
            zf::Acc acc184(st);
            for (zf::Arcs it181(st, t177); it181.next();) {
              if (!(it181.label == 1)) continue;
              rt.tick();
              const zf::Label h182 = it181.label;
              const zf::S t183 = it181.target;
              const zf::S s186 = r2(rt, K3, t183);
              const zf::S r185 = s186;
              acc184.add(r185);
            }
            s180 = acc184.done();
          }
          const zf::S s187 = zf::has_depth_in(st, t177, 1, {2}, true) ? L4 : zf::kEmpty;
          const zf::S r179 = zf::mat(st, zf::uni(zf::base(s180), zf::base(s187)));
          acc178.add(r179);
        }
        s174 = acc178.done();
      }
      const zf::S r127 = zf::mat(st, zf::uni(zf::base(s128), zf::base(s174)));
      acc126.add(r127);
    }
    s122 = acc126.done();
  }
  zf::S s188;
  {
    zf::Acc acc192(st);
    for (zf::Arcs it189(st, s2); it189.next();) {
      if (!(it189.label == 2)) continue;
      rt.tick();
      const zf::Label h190 = it189.label;
      const zf::S t191 = it189.target;
      zf::S s194;
      {
        zf::Acc acc198(st);
        for (zf::Arcs it195(st, t191); it195.next();) {
          if (!(it195.label == 1)) continue;
          rt.tick();
          const zf::Label h196 = it195.label;
          const zf::S t197 = it195.target;
          zf::S s200;
          {
            zf::Acc acc204(st);
            for (zf::Arcs it201(st, t197); it201.next();) {
              if (!(it201.label == 1)) continue;
              rt.tick();
              const zf::Label h202 = it201.label;
              const zf::S t203 = it201.target;
              const zf::S s206 = r2(rt, K4, t203);
              const zf::S r205 = s206;
              acc204.add(r205);
            }
            s200 = acc204.done();
          }
          zf::S s207;
          {
            zf::Acc acc211(st);
            for (zf::Arcs it208(st, t197); it208.next();) {
              if (!(it208.label == 2)) continue;
              rt.tick();
              const zf::Label h209 = it208.label;
              const zf::S t210 = it208.target;
              zf::S s213;
              {
                zf::Acc acc217(st);
                for (zf::Arcs it214(st, t210); it214.next();) {
                  if (!(it214.label == 1)) continue;
                  rt.tick();
                  const zf::Label h215 = it214.label;
                  const zf::S t216 = it214.target;
                  zf::S s219;
                  {
                    zf::Acc acc223(st);
                    for (zf::Arcs it220(st, t216); it220.next();) {
                      if (!(it220.label == 1)) continue;
                      rt.tick();
                      const zf::Label h221 = it220.label;
                      const zf::S t222 = it220.target;
                      zf::S s225;
                      {
                        zf::Acc acc229(st);
                        for (zf::Arcs it226(st, t222); it226.next();) {
                          if (!(it226.label == 2)) continue;
                          rt.tick();
                          const zf::Label h227 = it226.label;
                          const zf::S t228 = it226.target;
                          const zf::S s231 = zf::has_depth_in(st, t228, 1, {2}, true) ? L0 : zf::kEmpty;
                          const zf::S r230 = s231;
                          acc229.add(r230);
                        }
                        s225 = acc229.done();
                      }
                      const zf::S r224 = s225;
                      acc223.add(r224);
                    }
                    s219 = acc223.done();
                  }
                  zf::S s232;
                  {
                    zf::Acc acc236(st);
                    for (zf::Arcs it233(st, t216); it233.next();) {
                      if (!(it233.label == 2)) continue;
                      rt.tick();
                      const zf::Label h234 = it233.label;
                      const zf::S t235 = it233.target;
                      const zf::S s238 = zf::has_depth_in(st, t235, 1, {2}, true) ? L0 : zf::kEmpty;
                      const zf::S r237 = s238;
                      acc236.add(r237);
                    }
                    s232 = acc236.done();
                  }
                  const zf::S r218 = zf::mat(st, zf::uni(zf::cat(zf::base(s219), L5), zf::cat(zf::base(s232), L6)));
                  acc217.add(r218);
                }
                s213 = acc217.done();
              }
              const zf::S s239 = zf::has_depth_in(st, t210, 1, {2}, true) ? L7 : zf::kEmpty;
              const zf::S r212 = zf::mat(st, zf::uni(zf::base(s213), zf::base(s239)));
              acc211.add(r212);
            }
            s207 = acc211.done();
          }
          const zf::S r199 = zf::mat(st, zf::uni(zf::base(s200), zf::base(s207)));
          acc198.add(r199);
        }
        s194 = acc198.done();
      }
      const zf::S s240 = zf::has_depth_in(st, t191, 1, {2}, true) ? L8 : zf::kEmpty;
      const zf::S r193 = zf::mat(st, zf::uni(zf::base(s194), zf::base(s240)));
      acc192.add(r193);
    }
    s188 = acc192.done();
  }
  const zf::S s241 = r3(rt, s1, s2, zf::mat(st, zf::union_of({s3, s69, s122, s188})));
  return s241;
}
}

static const zf::Program programs[] = {
  {"4638e0a4c11d581bc3ec", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
