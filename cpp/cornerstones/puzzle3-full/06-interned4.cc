// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 2ac5e71f9d6e0d713bd4
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 6};
static const zf::Path K1{1, 1, 1, 8};
static const zf::Path K2{1, 1, 1, 7};
static const zf::Path K3{1, 1, 1, 5};
static const zf::Label L0d[] = {1, 1, 1, 5, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 3};
static const uint32_t L0e[] = {16};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 5};
static const uint32_t L1e[] = {4};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 5, 1, 1, 1, 4};
static const uint32_t L2e[] = {8};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 1, 6};
static const uint32_t L3e[] = {4};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {1, 1, 1, 6, 1, 1, 1, 4};
static const uint32_t L4e[] = {8};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {1, 1, 1, 7};
static const uint32_t L5e[] = {4};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {1, 1, 1, 7, 1, 1, 1, 4};
static const uint32_t L6e[] = {8};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {1, 1, 1, 8};
static const uint32_t L7e[] = {4};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {1, 1, 1, 8, 1, 1, 1, 4};
static const uint32_t L8e[] = {8};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 7, 1, 1, 1, 5, 1, 1, 1, 7, 1, 1, 1, 5, 1, 1, 1, 7, 1, 1, 1, 7, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 8, 1, 1, 1, 6, 1, 1, 1, 8, 1, 1, 1, 6, 1, 1, 1, 8, 1, 1, 1, 8, 1, 1, 1, 6, 1, 1, 1, 7, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 7, 1, 1, 1, 7, 1, 1, 1, 5, 1, 1, 1, 7, 1, 1, 1, 5, 1, 1, 1, 7, 1, 1, 1, 8, 1, 1, 1, 7, 1, 1, 1, 8, 1, 1, 1, 7, 1, 1, 1, 8, 1, 1, 1, 8, 1, 1, 1, 7, 1, 1, 1, 8, 1, 1, 1, 6, 1, 1, 1, 6, 1, 1, 1, 8, 1, 1, 1, 8, 1, 1, 1, 6, 1, 1, 1, 8, 1, 1, 1, 6, 1, 1, 1, 8, 1, 1, 1, 7, 1, 1, 1, 7, 1, 1, 1, 8, 1, 1, 1, 8, 1, 1, 1, 7, 1, 1, 1, 8, 1, 1, 1, 7};
static const uint32_t L9e[] = {16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 6, 1, 1, 1, 7, 1, 1, 1, 7, 1, 1, 1, 8, 1, 1, 1, 8};
static const uint32_t L10e[] = {8, 16, 24, 32};
static zf::S L10 = zf::kEmpty;
static zf::S f161(zf::Rt& rt, zf::S q154, const zf::Path& q160);
static zf::S f264(zf::Rt& rt, zf::S q257, const zf::Path& q263);
static zf::S f367(zf::Rt& rt, zf::S q360, const zf::Path& q366);
static zf::S f470(zf::Rt& rt, zf::S q463, const zf::Path& q469);
static zf::S f669(zf::Rt& rt, zf::S q565, const zf::Path& q571, zf::S q668);
static zf::S f737(zf::Rt& rt, zf::S q728, const zf::Path& q734, const zf::Path& q735, zf::S q736);
static zf::S f161(zf::Rt& rt, zf::S q154, const zf::Path& q160) {
  zf::Store& st = rt.st;
  zf::S s162;
  {
    zf::Acc acc166(st);
    for (zf::Arcs it163(st, q154); it163.next();) {
      rt.tick();
      const zf::Label h164 = it163.label;
      const zf::S t165 = it163.target;
      const zf::Path hp225 = zf::Path::one(h164);
      const zf::Path p226 = zf::Path::cat(q160, hp225);
      const zf::Path p227 = zf::Path::cat(K0, p226);
      const zf::S s228 = zf::mat(st, zf::uni(zf::base(L2), zf::single(st, p227)));
      zf::S s168;
      {
        zf::Acc acc172(st);
        for (zf::Arcs it169(st, t165); it169.next();) {
          rt.tick();
          const zf::Label h170 = it169.label;
          const zf::S t171 = it169.target;
          const zf::Path hp229 = zf::Path::one(h170);
          zf::S s174;
          {
            zf::Acc acc178(st);
            for (zf::Arcs it175(st, t171); it175.next();) {
              rt.tick();
              const zf::Label h176 = it175.label;
              const zf::S t177 = it175.target;
              const zf::Path hp230 = zf::Path::one(h176);
              const zf::Path p231 = zf::Path::cat(hp229, hp230);
              zf::S s180;
              {
                zf::Acc acc184(st);
                for (zf::Arcs it181(st, t177); it181.next();) {
                  rt.tick();
                  const zf::Label h182 = it181.label;
                  const zf::S t183 = it181.target;
                  const zf::Path hp232 = zf::Path::one(h182);
                  const zf::Path p233 = zf::Path::cat(p231, hp232);
                  zf::S s186;
                  {
                    zf::Acc acc190(st);
                    for (zf::Arcs it187(st, t183); it187.next();) {
                      rt.tick();
                      const zf::Label h188 = it187.label;
                      const zf::S t189 = it187.target;
                      zf::S s192;
                      {
                        zf::Acc acc196(st);
                        for (zf::Arcs it193(st, t189); it193.next();) {
                          rt.tick();
                          const zf::Label h194 = it193.label;
                          const zf::S t195 = it193.target;
                          const zf::Path hp216 = zf::Path::one(h194);
                          zf::S s198;
                          {
                            zf::Acc acc202(st);
                            for (zf::Arcs it199(st, t195); it199.next();) {
                              rt.tick();
                              const zf::Label h200 = it199.label;
                              const zf::S t201 = it199.target;
                              const zf::Path hp217 = zf::Path::one(h200);
                              const zf::Path p218 = zf::Path::cat(hp216, hp217);
                              zf::S s204;
                              {
                                zf::Acc acc208(st);
                                for (zf::Arcs it205(st, t201); it205.next();) {
                                  rt.tick();
                                  const zf::Label h206 = it205.label;
                                  const zf::S t207 = it205.target;
                                  const zf::Path hp219 = zf::Path::one(h206);
                                  const zf::Path p220 = zf::Path::cat(p218, hp219);
                                  zf::S s210;
                                  {
                                    zf::Acc acc214(st);
                                    for (zf::Arcs it211(st, t207); it211.next();) {
                                      rt.tick();
                                      const zf::Label h212 = it211.label;
                                      const zf::S t213 = it211.target;
                                      const zf::Path hp221 = zf::Path::one(h212);
                                      const zf::Path p222 = zf::Path::cat(p220, hp221);
                                      const zf::Path p223 = zf::Path::cat(K1, p222);
                                      const zf::S r215 = zf::mat(st, zf::single(st, p223));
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
                      const zf::Path hp234 = zf::Path::one(h188);
                      zf::S s224 = zf::kEmpty;
                      if (zf::has_groups(st, t189)) {
                        const zf::Path p235 = zf::Path::cat(p233, hp234);
                        const zf::Path p236 = zf::Path::cat(K2, p235);
                        s224 = zf::mat(st, zf::uni(zf::base(s228), zf::single(st, p236)));
                      }
                      const zf::S r191 = zf::mat(st, zf::uni(zf::base(s192), zf::base(s224)));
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
      const zf::S r167 = s168;
      acc166.add(r167);
    }
    s162 = acc166.done();
  }
  return s162;
}
static zf::S f264(zf::Rt& rt, zf::S q257, const zf::Path& q263) {
  zf::Store& st = rt.st;
  zf::S s265;
  {
    zf::Acc acc269(st);
    for (zf::Arcs it266(st, q257); it266.next();) {
      rt.tick();
      const zf::Label h267 = it266.label;
      const zf::S t268 = it266.target;
      const zf::Path hp328 = zf::Path::one(h267);
      const zf::Path p329 = zf::Path::cat(q263, hp328);
      const zf::Path p330 = zf::Path::cat(K3, p329);
      const zf::S s331 = zf::mat(st, zf::uni(zf::base(L4), zf::single(st, p330)));
      zf::S s271;
      {
        zf::Acc acc275(st);
        for (zf::Arcs it272(st, t268); it272.next();) {
          rt.tick();
          const zf::Label h273 = it272.label;
          const zf::S t274 = it272.target;
          const zf::Path hp332 = zf::Path::one(h273);
          zf::S s277;
          {
            zf::Acc acc281(st);
            for (zf::Arcs it278(st, t274); it278.next();) {
              rt.tick();
              const zf::Label h279 = it278.label;
              const zf::S t280 = it278.target;
              const zf::Path hp333 = zf::Path::one(h279);
              const zf::Path p334 = zf::Path::cat(hp332, hp333);
              zf::S s283;
              {
                zf::Acc acc287(st);
                for (zf::Arcs it284(st, t280); it284.next();) {
                  rt.tick();
                  const zf::Label h285 = it284.label;
                  const zf::S t286 = it284.target;
                  const zf::Path hp335 = zf::Path::one(h285);
                  const zf::Path p336 = zf::Path::cat(p334, hp335);
                  zf::S s289;
                  {
                    zf::Acc acc293(st);
                    for (zf::Arcs it290(st, t286); it290.next();) {
                      rt.tick();
                      const zf::Label h291 = it290.label;
                      const zf::S t292 = it290.target;
                      zf::S s295;
                      {
                        zf::Acc acc299(st);
                        for (zf::Arcs it296(st, t292); it296.next();) {
                          rt.tick();
                          const zf::Label h297 = it296.label;
                          const zf::S t298 = it296.target;
                          const zf::Path hp319 = zf::Path::one(h297);
                          zf::S s301;
                          {
                            zf::Acc acc305(st);
                            for (zf::Arcs it302(st, t298); it302.next();) {
                              rt.tick();
                              const zf::Label h303 = it302.label;
                              const zf::S t304 = it302.target;
                              const zf::Path hp320 = zf::Path::one(h303);
                              const zf::Path p321 = zf::Path::cat(hp319, hp320);
                              zf::S s307;
                              {
                                zf::Acc acc311(st);
                                for (zf::Arcs it308(st, t304); it308.next();) {
                                  rt.tick();
                                  const zf::Label h309 = it308.label;
                                  const zf::S t310 = it308.target;
                                  const zf::Path hp322 = zf::Path::one(h309);
                                  const zf::Path p323 = zf::Path::cat(p321, hp322);
                                  zf::S s313;
                                  {
                                    zf::Acc acc317(st);
                                    for (zf::Arcs it314(st, t310); it314.next();) {
                                      rt.tick();
                                      const zf::Label h315 = it314.label;
                                      const zf::S t316 = it314.target;
                                      const zf::Path hp324 = zf::Path::one(h315);
                                      const zf::Path p325 = zf::Path::cat(p323, hp324);
                                      const zf::Path p326 = zf::Path::cat(K1, p325);
                                      const zf::S r318 = zf::mat(st, zf::single(st, p326));
                                      acc317.add(r318);
                                    }
                                    s313 = acc317.done();
                                  }
                                  const zf::S r312 = s313;
                                  acc311.add(r312);
                                }
                                s307 = acc311.done();
                              }
                              const zf::S r306 = s307;
                              acc305.add(r306);
                            }
                            s301 = acc305.done();
                          }
                          const zf::S r300 = s301;
                          acc299.add(r300);
                        }
                        s295 = acc299.done();
                      }
                      const zf::Path hp337 = zf::Path::one(h291);
                      zf::S s327 = zf::kEmpty;
                      if (zf::has_groups(st, t292)) {
                        const zf::Path p338 = zf::Path::cat(p336, hp337);
                        const zf::Path p339 = zf::Path::cat(K2, p338);
                        s327 = zf::mat(st, zf::uni(zf::base(s331), zf::single(st, p339)));
                      }
                      const zf::S r294 = zf::mat(st, zf::uni(zf::base(s295), zf::base(s327)));
                      acc293.add(r294);
                    }
                    s289 = acc293.done();
                  }
                  const zf::S r288 = s289;
                  acc287.add(r288);
                }
                s283 = acc287.done();
              }
              const zf::S r282 = s283;
              acc281.add(r282);
            }
            s277 = acc281.done();
          }
          const zf::S r276 = s277;
          acc275.add(r276);
        }
        s271 = acc275.done();
      }
      const zf::S r270 = s271;
      acc269.add(r270);
    }
    s265 = acc269.done();
  }
  return s265;
}
static zf::S f367(zf::Rt& rt, zf::S q360, const zf::Path& q366) {
  zf::Store& st = rt.st;
  zf::S s368;
  {
    zf::Acc acc372(st);
    for (zf::Arcs it369(st, q360); it369.next();) {
      rt.tick();
      const zf::Label h370 = it369.label;
      const zf::S t371 = it369.target;
      const zf::Path hp431 = zf::Path::one(h370);
      const zf::Path p432 = zf::Path::cat(q366, hp431);
      const zf::Path p433 = zf::Path::cat(K3, p432);
      const zf::S s434 = zf::mat(st, zf::uni(zf::base(L6), zf::single(st, p433)));
      zf::S s374;
      {
        zf::Acc acc378(st);
        for (zf::Arcs it375(st, t371); it375.next();) {
          rt.tick();
          const zf::Label h376 = it375.label;
          const zf::S t377 = it375.target;
          const zf::Path hp435 = zf::Path::one(h376);
          zf::S s380;
          {
            zf::Acc acc384(st);
            for (zf::Arcs it381(st, t377); it381.next();) {
              rt.tick();
              const zf::Label h382 = it381.label;
              const zf::S t383 = it381.target;
              const zf::Path hp436 = zf::Path::one(h382);
              const zf::Path p437 = zf::Path::cat(hp435, hp436);
              zf::S s386;
              {
                zf::Acc acc390(st);
                for (zf::Arcs it387(st, t383); it387.next();) {
                  rt.tick();
                  const zf::Label h388 = it387.label;
                  const zf::S t389 = it387.target;
                  const zf::Path hp438 = zf::Path::one(h388);
                  const zf::Path p439 = zf::Path::cat(p437, hp438);
                  zf::S s392;
                  {
                    zf::Acc acc396(st);
                    for (zf::Arcs it393(st, t389); it393.next();) {
                      rt.tick();
                      const zf::Label h394 = it393.label;
                      const zf::S t395 = it393.target;
                      zf::S s398;
                      {
                        zf::Acc acc402(st);
                        for (zf::Arcs it399(st, t395); it399.next();) {
                          rt.tick();
                          const zf::Label h400 = it399.label;
                          const zf::S t401 = it399.target;
                          const zf::Path hp422 = zf::Path::one(h400);
                          zf::S s404;
                          {
                            zf::Acc acc408(st);
                            for (zf::Arcs it405(st, t401); it405.next();) {
                              rt.tick();
                              const zf::Label h406 = it405.label;
                              const zf::S t407 = it405.target;
                              const zf::Path hp423 = zf::Path::one(h406);
                              const zf::Path p424 = zf::Path::cat(hp422, hp423);
                              zf::S s410;
                              {
                                zf::Acc acc414(st);
                                for (zf::Arcs it411(st, t407); it411.next();) {
                                  rt.tick();
                                  const zf::Label h412 = it411.label;
                                  const zf::S t413 = it411.target;
                                  const zf::Path hp425 = zf::Path::one(h412);
                                  const zf::Path p426 = zf::Path::cat(p424, hp425);
                                  zf::S s416;
                                  {
                                    zf::Acc acc420(st);
                                    for (zf::Arcs it417(st, t413); it417.next();) {
                                      rt.tick();
                                      const zf::Label h418 = it417.label;
                                      const zf::S t419 = it417.target;
                                      const zf::Path hp427 = zf::Path::one(h418);
                                      const zf::Path p428 = zf::Path::cat(p426, hp427);
                                      const zf::Path p429 = zf::Path::cat(K1, p428);
                                      const zf::S r421 = zf::mat(st, zf::single(st, p429));
                                      acc420.add(r421);
                                    }
                                    s416 = acc420.done();
                                  }
                                  const zf::S r415 = s416;
                                  acc414.add(r415);
                                }
                                s410 = acc414.done();
                              }
                              const zf::S r409 = s410;
                              acc408.add(r409);
                            }
                            s404 = acc408.done();
                          }
                          const zf::S r403 = s404;
                          acc402.add(r403);
                        }
                        s398 = acc402.done();
                      }
                      const zf::Path hp440 = zf::Path::one(h394);
                      zf::S s430 = zf::kEmpty;
                      if (zf::has_groups(st, t395)) {
                        const zf::Path p441 = zf::Path::cat(p439, hp440);
                        const zf::Path p442 = zf::Path::cat(K0, p441);
                        s430 = zf::mat(st, zf::uni(zf::base(s434), zf::single(st, p442)));
                      }
                      const zf::S r397 = zf::mat(st, zf::uni(zf::base(s398), zf::base(s430)));
                      acc396.add(r397);
                    }
                    s392 = acc396.done();
                  }
                  const zf::S r391 = s392;
                  acc390.add(r391);
                }
                s386 = acc390.done();
              }
              const zf::S r385 = s386;
              acc384.add(r385);
            }
            s380 = acc384.done();
          }
          const zf::S r379 = s380;
          acc378.add(r379);
        }
        s374 = acc378.done();
      }
      const zf::S r373 = s374;
      acc372.add(r373);
    }
    s368 = acc372.done();
  }
  return s368;
}
static zf::S f470(zf::Rt& rt, zf::S q463, const zf::Path& q469) {
  zf::Store& st = rt.st;
  zf::S s471;
  {
    zf::Acc acc475(st);
    for (zf::Arcs it472(st, q463); it472.next();) {
      rt.tick();
      const zf::Label h473 = it472.label;
      const zf::S t474 = it472.target;
      const zf::Path hp534 = zf::Path::one(h473);
      const zf::Path p535 = zf::Path::cat(q469, hp534);
      const zf::Path p536 = zf::Path::cat(K3, p535);
      const zf::S s537 = zf::mat(st, zf::uni(zf::base(L8), zf::single(st, p536)));
      zf::S s477;
      {
        zf::Acc acc481(st);
        for (zf::Arcs it478(st, t474); it478.next();) {
          rt.tick();
          const zf::Label h479 = it478.label;
          const zf::S t480 = it478.target;
          const zf::Path hp538 = zf::Path::one(h479);
          zf::S s483;
          {
            zf::Acc acc487(st);
            for (zf::Arcs it484(st, t480); it484.next();) {
              rt.tick();
              const zf::Label h485 = it484.label;
              const zf::S t486 = it484.target;
              const zf::Path hp539 = zf::Path::one(h485);
              const zf::Path p540 = zf::Path::cat(hp538, hp539);
              zf::S s489;
              {
                zf::Acc acc493(st);
                for (zf::Arcs it490(st, t486); it490.next();) {
                  rt.tick();
                  const zf::Label h491 = it490.label;
                  const zf::S t492 = it490.target;
                  const zf::Path hp541 = zf::Path::one(h491);
                  const zf::Path p542 = zf::Path::cat(p540, hp541);
                  zf::S s495;
                  {
                    zf::Acc acc499(st);
                    for (zf::Arcs it496(st, t492); it496.next();) {
                      rt.tick();
                      const zf::Label h497 = it496.label;
                      const zf::S t498 = it496.target;
                      zf::S s501;
                      {
                        zf::Acc acc505(st);
                        for (zf::Arcs it502(st, t498); it502.next();) {
                          rt.tick();
                          const zf::Label h503 = it502.label;
                          const zf::S t504 = it502.target;
                          const zf::Path hp525 = zf::Path::one(h503);
                          zf::S s507;
                          {
                            zf::Acc acc511(st);
                            for (zf::Arcs it508(st, t504); it508.next();) {
                              rt.tick();
                              const zf::Label h509 = it508.label;
                              const zf::S t510 = it508.target;
                              const zf::Path hp526 = zf::Path::one(h509);
                              const zf::Path p527 = zf::Path::cat(hp525, hp526);
                              zf::S s513;
                              {
                                zf::Acc acc517(st);
                                for (zf::Arcs it514(st, t510); it514.next();) {
                                  rt.tick();
                                  const zf::Label h515 = it514.label;
                                  const zf::S t516 = it514.target;
                                  const zf::Path hp528 = zf::Path::one(h515);
                                  const zf::Path p529 = zf::Path::cat(p527, hp528);
                                  zf::S s519;
                                  {
                                    zf::Acc acc523(st);
                                    for (zf::Arcs it520(st, t516); it520.next();) {
                                      rt.tick();
                                      const zf::Label h521 = it520.label;
                                      const zf::S t522 = it520.target;
                                      const zf::Path hp530 = zf::Path::one(h521);
                                      const zf::Path p531 = zf::Path::cat(p529, hp530);
                                      const zf::Path p532 = zf::Path::cat(K2, p531);
                                      const zf::S r524 = zf::mat(st, zf::single(st, p532));
                                      acc523.add(r524);
                                    }
                                    s519 = acc523.done();
                                  }
                                  const zf::S r518 = s519;
                                  acc517.add(r518);
                                }
                                s513 = acc517.done();
                              }
                              const zf::S r512 = s513;
                              acc511.add(r512);
                            }
                            s507 = acc511.done();
                          }
                          const zf::S r506 = s507;
                          acc505.add(r506);
                        }
                        s501 = acc505.done();
                      }
                      const zf::Path hp543 = zf::Path::one(h497);
                      zf::S s533 = zf::kEmpty;
                      if (zf::has_groups(st, t498)) {
                        const zf::Path p544 = zf::Path::cat(p542, hp543);
                        const zf::Path p545 = zf::Path::cat(K0, p544);
                        s533 = zf::mat(st, zf::uni(zf::base(s537), zf::single(st, p545)));
                      }
                      const zf::S r500 = zf::mat(st, zf::uni(zf::base(s501), zf::base(s533)));
                      acc499.add(r500);
                    }
                    s495 = acc499.done();
                  }
                  const zf::S r494 = s495;
                  acc493.add(r494);
                }
                s489 = acc493.done();
              }
              const zf::S r488 = s489;
              acc487.add(r488);
            }
            s483 = acc487.done();
          }
          const zf::S r482 = s483;
          acc481.add(r482);
        }
        s477 = acc481.done();
      }
      const zf::S r476 = s477;
      acc475.add(r476);
    }
    s471 = acc475.done();
  }
  return s471;
}
static zf::S f669(zf::Rt& rt, zf::S q565, const zf::Path& q571, zf::S q668) {
  zf::Store& st = rt.st;
  zf::S s670;
  {
    zf::Acc acc674(st);
    for (zf::Arcs it671(st, q565); it671.next();) {
      rt.tick();
      const zf::Label h672 = it671.label;
      const zf::S t673 = it671.target;
      const zf::Path hp700 = zf::Path::one(h672);
      const zf::Path p701 = zf::Path::cat(q571, hp700);
      zf::S s676;
      {
        zf::Acc acc680(st);
        for (zf::Arcs it677(st, q668); it677.next();) {
          rt.tick();
          const zf::Label h678 = it677.label;
          const zf::S t679 = it677.target;
          const zf::Path hp703 = zf::Path::one(h678);
          zf::S s682;
          {
            zf::Acc acc686(st);
            for (zf::Arcs it683(st, t679); it683.next();) {
              rt.tick();
              const zf::Label h684 = it683.label;
              const zf::S t685 = it683.target;
              const zf::Path hp704 = zf::Path::one(h684);
              const zf::Path p705 = zf::Path::cat(hp703, hp704);
              zf::S s688;
              {
                zf::Acc acc692(st);
                for (zf::Arcs it689(st, t685); it689.next();) {
                  rt.tick();
                  const zf::Label h690 = it689.label;
                  const zf::S t691 = it689.target;
                  const zf::Path hp706 = zf::Path::one(h690);
                  const zf::Path p707 = zf::Path::cat(p705, hp706);
                  zf::S s694;
                  {
                    zf::Acc acc698(st);
                    for (zf::Arcs it695(st, t691); it695.next();) {
                      rt.tick();
                      const zf::Label h696 = it695.label;
                      const zf::S t697 = it695.target;
                      const zf::S s702 = st.unwrap(t697, p701);
                      const zf::Path hp708 = zf::Path::one(h696);
                      const zf::Path p709 = zf::Path::cat(p707, hp708);
                      const zf::S r699 = zf::mat(st, zf::wrap(zf::base(s702), p709));
                      acc698.add(r699);
                    }
                    s694 = acc698.done();
                  }
                  const zf::S r693 = s694;
                  acc692.add(r693);
                }
                s688 = acc692.done();
              }
              const zf::S r687 = s688;
              acc686.add(r687);
            }
            s682 = acc686.done();
          }
          const zf::S r681 = s682;
          acc680.add(r681);
        }
        s676 = acc680.done();
      }
      const zf::S r675 = zf::mat(st, zf::cat(zf::base(s676), t673));
      acc674.add(r675);
    }
    s670 = acc674.done();
  }
  return s670;
}
static zf::S f737(zf::Rt& rt, zf::S q728, const zf::Path& q734, const zf::Path& q735, zf::S q736) {
  zf::Store& st = rt.st;
  zf::S s738;
  {
    zf::Acc acc742(st);
    for (zf::Arcs it739(st, q728); it739.next();) {
      rt.tick();
      const zf::Label h740 = it739.label;
      const zf::S t741 = it739.target;
      const zf::Path hp745 = zf::Path::one(h740);
      const zf::Path p746 = zf::Path::cat(q734, hp745);
      const zf::Path p747 = zf::Path::cat(q735, p746);
      const zf::Path p748 = zf::Path::cat(p747, q735);
      const zf::S s749 = st.unwrap(q736, p748);
      const zf::S s781 = st.unwrap(t741, K0);
      const zf::S s782 = st.unwrap(t741, K2);
      const zf::S s783 = st.unwrap(t741, K1);
      const zf::S s784 = zf::mat(st, zf::cat(zf::cat(zf::base(s781), s782), s783));
      const zf::S s785 = st.unwrap(t741, K3);
      const zf::S s786 = zf::mat(st, zf::cat(zf::cat(zf::base(s785), s782), s783));
      const zf::S s787 = zf::mat(st, zf::cat(zf::base(s785), s781));
      const zf::S s788 = zf::mat(st, zf::cat(zf::base(s787), s783));
      const zf::S s789 = zf::mat(st, zf::cat(zf::base(s787), s782));
      zf::S s744;
      {
        zf::Acc acc753(st);
        for (zf::Arcs it750(st, s749); it750.next();) {
          rt.tick();
          const zf::Label h751 = it750.label;
          const zf::S t752 = it750.target;
          const zf::Path hp773 = zf::Path::one(h751);
          zf::S s755;
          {
            zf::Acc acc759(st);
            for (zf::Arcs it756(st, t752); it756.next();) {
              rt.tick();
              const zf::Label h757 = it756.label;
              const zf::S t758 = it756.target;
              const zf::Path hp774 = zf::Path::one(h757);
              const zf::Path p775 = zf::Path::cat(hp773, hp774);
              zf::S s761;
              {
                zf::Acc acc765(st);
                for (zf::Arcs it762(st, t758); it762.next();) {
                  rt.tick();
                  const zf::Label h763 = it762.label;
                  const zf::S t764 = it762.target;
                  const zf::Path hp776 = zf::Path::one(h763);
                  const zf::Path p777 = zf::Path::cat(p775, hp776);
                  zf::S s767;
                  {
                    zf::Acc acc771(st);
                    for (zf::Arcs it768(st, t764); it768.next();) {
                      rt.tick();
                      const zf::Label h769 = it768.label;
                      const zf::S t770 = it768.target;
                      const zf::Path hp778 = zf::Path::one(h769);
                      const zf::Path p779 = zf::Path::cat(p777, hp778);
                      const zf::S s780 = zf::mat(st, zf::single(st, p779));
                      const zf::S r772 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s780), zf::base(L1)), s784)), zf::mat(st, zf::cat(zf::inter(zf::base(s780), zf::base(L3)), s786)), zf::mat(st, zf::cat(zf::inter(zf::base(s780), zf::base(L5)), s788)), zf::mat(st, zf::cat(zf::inter(zf::base(s780), zf::base(L7)), s789))}));
                      acc771.add(r772);
                    }
                    s767 = acc771.done();
                  }
                  const zf::S r766 = s767;
                  acc765.add(r766);
                }
                s761 = acc765.done();
              }
              const zf::S r760 = s761;
              acc759.add(r760);
            }
            s755 = acc759.done();
          }
          const zf::S r754 = s755;
          acc753.add(r754);
        }
        s744 = acc753.done();
      }
      const zf::S r743 = s744;
      acc742.add(r743);
    }
    s738 = acc742.done();
  }
  return s738;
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
  L9 = rt.st.lit(L9d, L9e, 16);
  L10 = rt.st.lit(L10d, L10e, 4);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s572;
  {
    zf::Acc acc576(st);
    for (zf::Arcs it573(st, L9); it573.next();) {
      rt.tick();
      const zf::Label h574 = it573.label;
      const zf::S t575 = it573.target;
      const zf::Path hp652 = zf::Path::one(h574);
      zf::S s578;
      {
        zf::Acc acc582(st);
        for (zf::Arcs it579(st, t575); it579.next();) {
          rt.tick();
          const zf::Label h580 = it579.label;
          const zf::S t581 = it579.target;
          const zf::Path hp653 = zf::Path::one(h580);
          const zf::Path p654 = zf::Path::cat(hp652, hp653);
          zf::S s584;
          {
            zf::Acc acc588(st);
            for (zf::Arcs it585(st, t581); it585.next();) {
              rt.tick();
              const zf::Label h586 = it585.label;
              const zf::S t587 = it585.target;
              const zf::Path hp655 = zf::Path::one(h586);
              const zf::Path p656 = zf::Path::cat(p654, hp655);
              zf::S s590;
              {
                zf::Acc acc594(st);
                for (zf::Arcs it591(st, t587); it591.next();) {
                  rt.tick();
                  const zf::Label h592 = it591.label;
                  const zf::S t593 = it591.target;
                  const zf::Path hp657 = zf::Path::one(h592);
                  const zf::Path p658 = zf::Path::cat(p656, hp657);
                  zf::S s596;
                  {
                    zf::Acc acc600(st);
                    for (zf::Arcs it597(st, t593); it597.next();) {
                      rt.tick();
                      const zf::Label h598 = it597.label;
                      const zf::S t599 = it597.target;
                      const zf::Path hp659 = zf::Path::one(h598);
                      zf::S s602;
                      {
                        zf::Acc acc606(st);
                        for (zf::Arcs it603(st, t599); it603.next();) {
                          rt.tick();
                          const zf::Label h604 = it603.label;
                          const zf::S t605 = it603.target;
                          const zf::Path hp660 = zf::Path::one(h604);
                          const zf::Path p661 = zf::Path::cat(hp659, hp660);
                          zf::S s608;
                          {
                            zf::Acc acc612(st);
                            for (zf::Arcs it609(st, t605); it609.next();) {
                              rt.tick();
                              const zf::Label h610 = it609.label;
                              const zf::S t611 = it609.target;
                              const zf::Path hp662 = zf::Path::one(h610);
                              const zf::Path p663 = zf::Path::cat(p661, hp662);
                              zf::S s614;
                              {
                                zf::Acc acc618(st);
                                for (zf::Arcs it615(st, t611); it615.next();) {
                                  rt.tick();
                                  const zf::Label h616 = it615.label;
                                  const zf::S t617 = it615.target;
                                  zf::S s620;
                                  {
                                    zf::Acc acc624(st);
                                    for (zf::Arcs it621(st, t617); it621.next();) {
                                      rt.tick();
                                      const zf::Label h622 = it621.label;
                                      const zf::S t623 = it621.target;
                                      const zf::Path hp644 = zf::Path::one(h622);
                                      zf::S s626;
                                      {
                                        zf::Acc acc630(st);
                                        for (zf::Arcs it627(st, t623); it627.next();) {
                                          rt.tick();
                                          const zf::Label h628 = it627.label;
                                          const zf::S t629 = it627.target;
                                          const zf::Path hp645 = zf::Path::one(h628);
                                          const zf::Path p646 = zf::Path::cat(hp644, hp645);
                                          zf::S s632;
                                          {
                                            zf::Acc acc636(st);
                                            for (zf::Arcs it633(st, t629); it633.next();) {
                                              rt.tick();
                                              const zf::Label h634 = it633.label;
                                              const zf::S t635 = it633.target;
                                              const zf::Path hp647 = zf::Path::one(h634);
                                              const zf::Path p648 = zf::Path::cat(p646, hp647);
                                              zf::S s638;
                                              {
                                                zf::Acc acc642(st);
                                                for (zf::Arcs it639(st, t635); it639.next();) {
                                                rt.tick();
                                                const zf::Label h640 = it639.label;
                                                const zf::S t641 = it639.target;
                                                const zf::Path hp649 = zf::Path::one(h640);
                                                const zf::Path p650 = zf::Path::cat(p648, hp649);
                                                const zf::S r643 = zf::mat(st, zf::single(st, p650));
                                                acc642.add(r643);
                                                }
                                                s638 = acc642.done();
                                              }
                                              const zf::S r637 = s638;
                                              acc636.add(r637);
                                            }
                                            s632 = acc636.done();
                                          }
                                          const zf::S r631 = s632;
                                          acc630.add(r631);
                                        }
                                        s626 = acc630.done();
                                      }
                                      const zf::S r625 = s626;
                                      acc624.add(r625);
                                    }
                                    s620 = acc624.done();
                                  }
                                  const zf::S s651 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L10), zf::base(s620)), zf::base(t617)));
                                  const zf::Path hp664 = zf::Path::one(h616);
                                  const zf::Path p665 = zf::Path::cat(p663, hp664);
                                  const zf::Path p666 = zf::Path::cat(p658, p665);
                                  const zf::S r619 = zf::mat(st, zf::wrap(zf::base(s651), p666));
                                  acc618.add(r619);
                                }
                                s614 = acc618.done();
                              }
                              const zf::S r613 = s614;
                              acc612.add(r613);
                            }
                            s608 = acc612.done();
                          }
                          const zf::S r607 = s608;
                          acc606.add(r607);
                        }
                        s602 = acc606.done();
                      }
                      const zf::S r601 = s602;
                      acc600.add(r601);
                    }
                    s596 = acc600.done();
                  }
                  const zf::S r595 = s596;
                  acc594.add(r595);
                }
                s590 = acc594.done();
              }
              const zf::S r589 = s590;
              acc588.add(r589);
            }
            s584 = acc588.done();
          }
          const zf::S r583 = s584;
          acc582.add(r583);
        }
        s578 = acc582.done();
      }
      const zf::S r577 = s578;
      acc576.add(r577);
    }
    s572 = acc576.done();
  }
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
          rt.tick();
          const zf::Label h7 = it6.label;
          const zf::S t8 = it6.target;
          const zf::Path hp103 = zf::Path::one(h7);
          zf::S s11;
          {
            zf::Acc acc15(st);
            for (zf::Arcs it12(st, t8); it12.next();) {
              rt.tick();
              const zf::Label h13 = it12.label;
              const zf::S t14 = it12.target;
              const zf::Path hp104 = zf::Path::one(h13);
              const zf::Path p105 = zf::Path::cat(hp103, hp104);
              zf::S s17;
              {
                zf::Acc acc21(st);
                for (zf::Arcs it18(st, t14); it18.next();) {
                  rt.tick();
                  const zf::Label h19 = it18.label;
                  const zf::S t20 = it18.target;
                  const zf::Path hp106 = zf::Path::one(h19);
                  const zf::Path p107 = zf::Path::cat(p105, hp106);
                  zf::S s23;
                  {
                    zf::Acc acc27(st);
                    for (zf::Arcs it24(st, t20); it24.next();) {
                      rt.tick();
                      const zf::Label h25 = it24.label;
                      const zf::S t26 = it24.target;
                      const zf::Path hp108 = zf::Path::one(h25);
                      const zf::Path p109 = zf::Path::cat(p107, hp108);
                      const zf::S s110 = zf::mat(st, zf::single(st, p109));
                      const zf::S s111 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s110), zf::base(L1)))))));
                      const zf::S s238 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s110), zf::base(L3)))))));
                      const zf::S s341 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s110), zf::base(L5)))))));
                      const zf::S s444 = zf::mat(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::inter(zf::base(s110), zf::base(L7)))))));
                      const zf::S s667 = st.unwrap(s572, p109);
                      zf::S s29;
                      {
                        zf::Acc acc33(st);
                        for (zf::Arcs it30(st, t26); it30.next();) {
                          rt.tick();
                          const zf::Label h31 = it30.label;
                          const zf::S t32 = it30.target;
                          const zf::Path hp113 = zf::Path::one(h31);
                          zf::S s35;
                          {
                            zf::Acc acc39(st);
                            for (zf::Arcs it36(st, t32); it36.next();) {
                              rt.tick();
                              const zf::Label h37 = it36.label;
                              const zf::S t38 = it36.target;
                              const zf::Path hp114 = zf::Path::one(h37);
                              const zf::Path p115 = zf::Path::cat(hp113, hp114);
                              zf::S s41;
                              {
                                zf::Acc acc45(st);
                                for (zf::Arcs it42(st, t38); it42.next();) {
                                  rt.tick();
                                  const zf::Label h43 = it42.label;
                                  const zf::S t44 = it42.target;
                                  const zf::Path hp116 = zf::Path::one(h43);
                                  const zf::Path p117 = zf::Path::cat(p115, hp116);
                                  zf::S s47;
                                  {
                                    zf::Acc acc51(st);
                                    for (zf::Arcs it48(st, t44); it48.next();) {
                                      rt.tick();
                                      const zf::Label h49 = it48.label;
                                      const zf::S t50 = it48.target;
                                      const zf::Path hp118 = zf::Path::one(h49);
                                      const zf::Path p119 = zf::Path::cat(p117, hp118);
                                      zf::S s53;
                                      {
                                        zf::Acc acc57(st);
                                        for (zf::Arcs it54(st, t50); it54.next();) {
                                          rt.tick();
                                          const zf::Label h55 = it54.label;
                                          const zf::S t56 = it54.target;
                                          const zf::Path hp120 = zf::Path::one(h55);
                                          zf::S s59;
                                          {
                                            zf::Acc acc63(st);
                                            for (zf::Arcs it60(st, t56); it60.next();) {
                                              rt.tick();
                                              const zf::Label h61 = it60.label;
                                              const zf::S t62 = it60.target;
                                              const zf::Path hp121 = zf::Path::one(h61);
                                              const zf::Path p122 = zf::Path::cat(hp120, hp121);
                                              zf::S s65;
                                              {
                                                zf::Acc acc69(st);
                                                for (zf::Arcs it66(st, t62); it66.next();) {
                                                rt.tick();
                                                const zf::Label h67 = it66.label;
                                                const zf::S t68 = it66.target;
                                                const zf::Path hp123 = zf::Path::one(h67);
                                                const zf::Path p124 = zf::Path::cat(p122, hp123);
                                                zf::S s71;
                                                {
                                                zf::Acc acc75(st);
                                                for (zf::Arcs it72(st, t68); it72.next();) {
                                                rt.tick();
                                                const zf::Label h73 = it72.label;
                                                const zf::S t74 = it72.target;
                                                const zf::Path hp125 = zf::Path::one(h73);
                                                const zf::Path p126 = zf::Path::cat(p124, hp125);
                                                const zf::Path p127 = zf::Path::cat(p119, p126);
                                                zf::S s77;
                                                {
                                                zf::Acc acc81(st);
                                                for (zf::Arcs it78(st, t74); it78.next();) {
                                                rt.tick();
                                                const zf::Label h79 = it78.label;
                                                const zf::S t80 = it78.target;
                                                const zf::Path hp128 = zf::Path::one(h79);
                                                zf::S s83;
                                                {
                                                zf::Acc acc87(st);
                                                for (zf::Arcs it84(st, t80); it84.next();) {
                                                rt.tick();
                                                const zf::Label h85 = it84.label;
                                                const zf::S t86 = it84.target;
                                                const zf::Path hp129 = zf::Path::one(h85);
                                                const zf::Path p130 = zf::Path::cat(hp128, hp129);
                                                zf::S s89;
                                                {
                                                zf::Acc acc93(st);
                                                for (zf::Arcs it90(st, t86); it90.next();) {
                                                rt.tick();
                                                const zf::Label h91 = it90.label;
                                                const zf::S t92 = it90.target;
                                                const zf::Path hp131 = zf::Path::one(h91);
                                                const zf::Path p132 = zf::Path::cat(p130, hp131);
                                                zf::S s95;
                                                {
                                                zf::Acc acc99(st);
                                                for (zf::Arcs it96(st, t92); it96.next();) {
                                                rt.tick();
                                                const zf::Label h97 = it96.label;
                                                const zf::S t98 = it96.target;
                                                const zf::Path hp133 = zf::Path::one(h97);
                                                const zf::Path p134 = zf::Path::cat(p132, hp133);
                                                const zf::Path p135 = zf::Path::cat(p127, p134);
                                                const zf::S s136 = zf::mat(st, zf::single(st, p135));
                                                zf::S s112;
                                                {
                                                zf::Acc acc140(st);
                                                for (zf::Arcs it137(st, s136); it137.next();) {
                                                rt.tick();
                                                const zf::Label h138 = it137.label;
                                                const zf::S t139 = it137.target;
                                                const zf::Path hp155 = zf::Path::one(h138);
                                                zf::S s142;
                                                {
                                                zf::Acc acc146(st);
                                                for (zf::Arcs it143(st, t139); it143.next();) {
                                                rt.tick();
                                                const zf::Label h144 = it143.label;
                                                const zf::S t145 = it143.target;
                                                const zf::Path hp156 = zf::Path::one(h144);
                                                const zf::Path p157 = zf::Path::cat(hp155, hp156);
                                                zf::S s148;
                                                {
                                                zf::Acc acc152(st);
                                                for (zf::Arcs it149(st, t145); it149.next();) {
                                                rt.tick();
                                                const zf::Label h150 = it149.label;
                                                const zf::S t151 = it149.target;
                                                const zf::Path hp158 = zf::Path::one(h150);
                                                const zf::Path p159 = zf::Path::cat(p157, hp158);
                                                const zf::S s237 = f161(rt, t151, p159);
                                                const zf::S r153 = s237;
                                                acc152.add(r153);
                                                }
                                                s148 = acc152.done();
                                                }
                                                const zf::S r147 = s148;
                                                acc146.add(r147);
                                                }
                                                s142 = acc146.done();
                                                }
                                                const zf::S r141 = s142;
                                                acc140.add(r141);
                                                }
                                                s112 = acc140.done();
                                                }
                                                zf::S s239;
                                                {
                                                zf::Acc acc243(st);
                                                for (zf::Arcs it240(st, s136); it240.next();) {
                                                rt.tick();
                                                const zf::Label h241 = it240.label;
                                                const zf::S t242 = it240.target;
                                                const zf::Path hp258 = zf::Path::one(h241);
                                                zf::S s245;
                                                {
                                                zf::Acc acc249(st);
                                                for (zf::Arcs it246(st, t242); it246.next();) {
                                                rt.tick();
                                                const zf::Label h247 = it246.label;
                                                const zf::S t248 = it246.target;
                                                const zf::Path hp259 = zf::Path::one(h247);
                                                const zf::Path p260 = zf::Path::cat(hp258, hp259);
                                                zf::S s251;
                                                {
                                                zf::Acc acc255(st);
                                                for (zf::Arcs it252(st, t248); it252.next();) {
                                                rt.tick();
                                                const zf::Label h253 = it252.label;
                                                const zf::S t254 = it252.target;
                                                const zf::Path hp261 = zf::Path::one(h253);
                                                const zf::Path p262 = zf::Path::cat(p260, hp261);
                                                const zf::S s340 = f264(rt, t254, p262);
                                                const zf::S r256 = s340;
                                                acc255.add(r256);
                                                }
                                                s251 = acc255.done();
                                                }
                                                const zf::S r250 = s251;
                                                acc249.add(r250);
                                                }
                                                s245 = acc249.done();
                                                }
                                                const zf::S r244 = s245;
                                                acc243.add(r244);
                                                }
                                                s239 = acc243.done();
                                                }
                                                zf::S s342;
                                                {
                                                zf::Acc acc346(st);
                                                for (zf::Arcs it343(st, s136); it343.next();) {
                                                rt.tick();
                                                const zf::Label h344 = it343.label;
                                                const zf::S t345 = it343.target;
                                                const zf::Path hp361 = zf::Path::one(h344);
                                                zf::S s348;
                                                {
                                                zf::Acc acc352(st);
                                                for (zf::Arcs it349(st, t345); it349.next();) {
                                                rt.tick();
                                                const zf::Label h350 = it349.label;
                                                const zf::S t351 = it349.target;
                                                const zf::Path hp362 = zf::Path::one(h350);
                                                const zf::Path p363 = zf::Path::cat(hp361, hp362);
                                                zf::S s354;
                                                {
                                                zf::Acc acc358(st);
                                                for (zf::Arcs it355(st, t351); it355.next();) {
                                                rt.tick();
                                                const zf::Label h356 = it355.label;
                                                const zf::S t357 = it355.target;
                                                const zf::Path hp364 = zf::Path::one(h356);
                                                const zf::Path p365 = zf::Path::cat(p363, hp364);
                                                const zf::S s443 = f367(rt, t357, p365);
                                                const zf::S r359 = s443;
                                                acc358.add(r359);
                                                }
                                                s354 = acc358.done();
                                                }
                                                const zf::S r353 = s354;
                                                acc352.add(r353);
                                                }
                                                s348 = acc352.done();
                                                }
                                                const zf::S r347 = s348;
                                                acc346.add(r347);
                                                }
                                                s342 = acc346.done();
                                                }
                                                zf::S s445;
                                                {
                                                zf::Acc acc449(st);
                                                for (zf::Arcs it446(st, s136); it446.next();) {
                                                rt.tick();
                                                const zf::Label h447 = it446.label;
                                                const zf::S t448 = it446.target;
                                                const zf::Path hp464 = zf::Path::one(h447);
                                                zf::S s451;
                                                {
                                                zf::Acc acc455(st);
                                                for (zf::Arcs it452(st, t448); it452.next();) {
                                                rt.tick();
                                                const zf::Label h453 = it452.label;
                                                const zf::S t454 = it452.target;
                                                const zf::Path hp465 = zf::Path::one(h453);
                                                const zf::Path p466 = zf::Path::cat(hp464, hp465);
                                                zf::S s457;
                                                {
                                                zf::Acc acc461(st);
                                                for (zf::Arcs it458(st, t454); it458.next();) {
                                                rt.tick();
                                                const zf::Label h459 = it458.label;
                                                const zf::S t460 = it458.target;
                                                const zf::Path hp467 = zf::Path::one(h459);
                                                const zf::Path p468 = zf::Path::cat(p466, hp467);
                                                const zf::S s546 = f470(rt, t460, p468);
                                                const zf::S r462 = s546;
                                                acc461.add(r462);
                                                }
                                                s457 = acc461.done();
                                                }
                                                const zf::S r456 = s457;
                                                acc455.add(r456);
                                                }
                                                s451 = acc455.done();
                                                }
                                                const zf::S r450 = s451;
                                                acc449.add(r450);
                                                }
                                                s445 = acc449.done();
                                                }
                                                const zf::S s547 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(s111), s112)), zf::mat(st, zf::cat(zf::base(s238), s239)), zf::mat(st, zf::cat(zf::base(s341), s342)), zf::mat(st, zf::cat(zf::base(s444), s445))}));
                                                zf::S s102;
                                                {
                                                zf::Acc acc551(st);
                                                for (zf::Arcs it548(st, s547); it548.next();) {
                                                rt.tick();
                                                const zf::Label h549 = it548.label;
                                                const zf::S t550 = it548.target;
                                                const zf::Path hp566 = zf::Path::one(h549);
                                                zf::S s553;
                                                {
                                                zf::Acc acc557(st);
                                                for (zf::Arcs it554(st, t550); it554.next();) {
                                                rt.tick();
                                                const zf::Label h555 = it554.label;
                                                const zf::S t556 = it554.target;
                                                const zf::Path hp567 = zf::Path::one(h555);
                                                const zf::Path p568 = zf::Path::cat(hp566, hp567);
                                                zf::S s559;
                                                {
                                                zf::Acc acc563(st);
                                                for (zf::Arcs it560(st, t556); it560.next();) {
                                                rt.tick();
                                                const zf::Label h561 = it560.label;
                                                const zf::S t562 = it560.target;
                                                const zf::Path hp569 = zf::Path::one(h561);
                                                const zf::Path p570 = zf::Path::cat(p568, hp569);
                                                const zf::S s710 = f669(rt, t562, p570, s667);
                                                const zf::S r564 = s710;
                                                acc563.add(r564);
                                                }
                                                s559 = acc563.done();
                                                }
                                                const zf::S r558 = s559;
                                                acc557.add(r558);
                                                }
                                                s553 = acc557.done();
                                                }
                                                const zf::S r552 = s553;
                                                acc551.add(r552);
                                                }
                                                s102 = acc551.done();
                                                }
                                                zf::S s101;
                                                {
                                                zf::Acc acc714(st);
                                                for (zf::Arcs it711(st, s102); it711.next();) {
                                                rt.tick();
                                                const zf::Label h712 = it711.label;
                                                const zf::S t713 = it711.target;
                                                const zf::Path hp729 = zf::Path::one(h712);
                                                zf::S s716;
                                                {
                                                zf::Acc acc720(st);
                                                for (zf::Arcs it717(st, t713); it717.next();) {
                                                rt.tick();
                                                const zf::Label h718 = it717.label;
                                                const zf::S t719 = it717.target;
                                                const zf::Path hp730 = zf::Path::one(h718);
                                                const zf::Path p731 = zf::Path::cat(hp729, hp730);
                                                zf::S s722;
                                                {
                                                zf::Acc acc726(st);
                                                for (zf::Arcs it723(st, t719); it723.next();) {
                                                rt.tick();
                                                const zf::Label h724 = it723.label;
                                                const zf::S t725 = it723.target;
                                                const zf::Path hp732 = zf::Path::one(h724);
                                                const zf::Path p733 = zf::Path::cat(p731, hp732);
                                                const zf::S s790 = f737(rt, t725, p733, p109, s572);
                                                const zf::S r727 = s790;
                                                acc726.add(r727);
                                                }
                                                s722 = acc726.done();
                                                }
                                                const zf::S r721 = s722;
                                                acc720.add(r721);
                                                }
                                                s716 = acc720.done();
                                                }
                                                const zf::S r715 = s716;
                                                acc714.add(r715);
                                                }
                                                s101 = acc714.done();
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
                                                const zf::S r88 = s89;
                                                acc87.add(r88);
                                                }
                                                s83 = acc87.done();
                                                }
                                                const zf::S r82 = s83;
                                                acc81.add(r82);
                                                }
                                                s77 = acc81.done();
                                                }
                                                const zf::S r76 = s77;
                                                acc75.add(r76);
                                                }
                                                s71 = acc75.done();
                                                }
                                                const zf::S r70 = s71;
                                                acc69.add(r70);
                                                }
                                                s65 = acc69.done();
                                              }
                                              const zf::S r64 = s65;
                                              acc63.add(r64);
                                            }
                                            s59 = acc63.done();
                                          }
                                          const zf::S r58 = s59;
                                          acc57.add(r58);
                                        }
                                        s53 = acc57.done();
                                      }
                                      const zf::S r52 = s53;
                                      acc51.add(r52);
                                    }
                                    s47 = acc51.done();
                                  }
                                  const zf::S r46 = s47;
                                  acc45.add(r46);
                                }
                                s41 = acc45.done();
                              }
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
                      const zf::S r28 = s29;
                      acc27.add(r28);
                    }
                    s23 = acc27.done();
                  }
                  const zf::S r22 = s23;
                  acc21.add(r22);
                }
                s17 = acc21.done();
              }
              const zf::S r16 = s17;
              acc15.add(r16);
            }
            s11 = acc15.done();
          }
          const zf::S r10 = s11;
          acc9.add(r10);
        }
        s5 = acc9.done();
      }
      const zf::S step4 = zf::mat(st, zf::uni(zf::base(delta3), zf::base(s5)));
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
  {"2ac5e71f9d6e0d713bd4", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
