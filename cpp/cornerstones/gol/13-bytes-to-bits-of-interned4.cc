// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key e2da53ef9f952ef990b1
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2};
static const zf::Label L0d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2};
static const uint32_t L0e[] = {64, 128, 192, 256, 320, 384};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1};
static const uint32_t L1e[] = {64, 128, 192, 256, 320, 384, 448};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1};
static const uint32_t L2e[] = {64, 128, 192, 256, 320, 384};
static zf::S L2 = zf::kEmpty;
static zf::S f484(zf::Rt& rt, zf::S q441, const zf::Path& q445, const zf::Path& q480, zf::S q481, const zf::Path& q482, zf::S q483);
static zf::S f326(zf::Rt& rt, zf::S q279, const zf::Path& q293, zf::S q323, const zf::Path& q324, zf::S q325);
static zf::S f164(zf::Rt& rt, zf::S q122, const zf::Path& q130, const zf::Path& q162, zf::S q163);
static zf::S f1028(zf::Rt& rt, zf::S q986, const zf::Path& q990, const zf::Path& q1025, zf::S q1026, const zf::Path& q1027);
static zf::S f871(zf::Rt& rt, zf::S q825, const zf::Path& q839, zf::S q869, const zf::Path& q870);
static zf::S f710(zf::Rt& rt, zf::S q669, const zf::Path& q677, const zf::Path& q709);
static zf::S f1566(zf::Rt& rt, zf::S q1523, const zf::Path& q1527, const zf::Path& q1562, zf::S q1563, const zf::Path& q1564, zf::S q1565);
static zf::S f1408(zf::Rt& rt, zf::S q1361, const zf::Path& q1375, zf::S q1405, const zf::Path& q1406, zf::S q1407);
static zf::S f1246(zf::Rt& rt, zf::S q1204, const zf::Path& q1212, const zf::Path& q1244, zf::S q1245);
static zf::S f484(zf::Rt& rt, zf::S q441, const zf::Path& q445, const zf::Path& q480, zf::S q481, const zf::Path& q482, zf::S q483) {
  zf::Store& st = rt.st;
  zf::S s485;
  {
    zf::Acc acc489(st);
    for (zf::Arcs it486(st, q441); it486.next();) {
      rt.tick();
      const zf::Label h487 = it486.label;
      const zf::S t488 = it486.target;
      const zf::Path hp521 = zf::Path::one(h487);
      const zf::Path p522 = zf::Path::cat(q445, hp521);
      zf::S s491;
      {
        zf::Acc acc495(st);
        for (zf::Arcs it492(st, t488); it492.next();) {
          rt.tick();
          const zf::Label h493 = it492.label;
          const zf::S t494 = it492.target;
          const zf::Path hp523 = zf::Path::one(h493);
          const zf::Path p524 = zf::Path::cat(p522, hp523);
          zf::S s497;
          {
            zf::Acc acc501(st);
            for (zf::Arcs it498(st, t494); it498.next();) {
              rt.tick();
              const zf::Label h499 = it498.label;
              const zf::S t500 = it498.target;
              const zf::Path hp525 = zf::Path::one(h499);
              const zf::Path p526 = zf::Path::cat(p524, hp525);
              zf::S s503;
              {
                zf::Acc acc507(st);
                for (zf::Arcs it504(st, t500); it504.next();) {
                  rt.tick();
                  const zf::Label h505 = it504.label;
                  const zf::S t506 = it504.target;
                  const zf::Path hp527 = zf::Path::one(h505);
                  const zf::Path p528 = zf::Path::cat(p526, hp527);
                  zf::S s509;
                  {
                    zf::Acc acc513(st);
                    for (zf::Arcs it510(st, t506); it510.next();) {
                      rt.tick();
                      const zf::Label h511 = it510.label;
                      const zf::S t512 = it510.target;
                      const zf::Path hp529 = zf::Path::one(h511);
                      const zf::Path p530 = zf::Path::cat(p528, hp529);
                      zf::S s515;
                      {
                        zf::Acc acc519(st);
                        for (zf::Arcs it516(st, t512); it516.next();) {
                          rt.tick();
                          const zf::Label h517 = it516.label;
                          const zf::S t518 = it516.target;
                          const zf::Path hp531 = zf::Path::one(h517);
                          const zf::Path p532 = zf::Path::cat(p530, hp531);
                          const zf::Path p533 = zf::Path::cat(q480, p532);
                          const zf::S s534 = st.unwrap(L0, p533);
                          const zf::S s535 = st.unwrap(L1, p533);
                          const zf::S s536 = st.unwrap(L2, p533);
                          const zf::S s537 = zf::mat(st, zf::single(st, p533));
                          const zf::S s538 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(q481), zf::mat(st, zf::union_of({s534, s535, s536}))), zf::wrap(zf::base(s537), q482)), zf::base(q483)));
                          const zf::S s539 = st.take(s538, 1, 2u);
                          const zf::Path p540 = zf::Path::cat(q482, p533);
                          const zf::S s541 = zf::mat(st, zf::single(st, p540));
                          const zf::S s542 = zf::has_groups(st, s539) ? s541 : zf::kEmpty;
                          const zf::S s543 = st.take(s538, 2, 3u);
                          const zf::S s544 = zf::has_groups(st, s543) ? s541 : zf::kEmpty;
                          const zf::S r520 = zf::mat(st, zf::sub(zf::base(s542), zf::base(s544)));
                          acc519.add(r520);
                        }
                        s515 = acc519.done();
                      }
                      const zf::S r514 = s515;
                      acc513.add(r514);
                    }
                    s509 = acc513.done();
                  }
                  const zf::S r508 = s509;
                  acc507.add(r508);
                }
                s503 = acc507.done();
              }
              const zf::S r502 = s503;
              acc501.add(r502);
            }
            s497 = acc501.done();
          }
          const zf::S r496 = s497;
          acc495.add(r496);
        }
        s491 = acc495.done();
      }
      const zf::S r490 = s491;
      acc489.add(r490);
    }
    s485 = acc489.done();
  }
  return s485;
}
static zf::S f326(zf::Rt& rt, zf::S q279, const zf::Path& q293, zf::S q323, const zf::Path& q324, zf::S q325) {
  zf::Store& st = rt.st;
  zf::S s327;
  {
    zf::Acc acc331(st);
    for (zf::Arcs it328(st, q279); it328.next();) {
      rt.tick();
      const zf::Label h329 = it328.label;
      const zf::S t330 = it328.target;
      const zf::Path hp446 = zf::Path::one(h329);
      const zf::Path p447 = zf::Path::cat(q293, hp446);
      zf::S s333;
      {
        zf::Acc acc337(st);
        for (zf::Arcs it334(st, t330); it334.next();) {
          rt.tick();
          const zf::Label h335 = it334.label;
          const zf::S t336 = it334.target;
          const zf::Path hp448 = zf::Path::one(h335);
          zf::S s339;
          {
            zf::Acc acc343(st);
            for (zf::Arcs it340(st, t336); it340.next();) {
              rt.tick();
              const zf::Label h341 = it340.label;
              const zf::S t342 = it340.target;
              const zf::Path hp449 = zf::Path::one(h341);
              const zf::Path p450 = zf::Path::cat(hp448, hp449);
              zf::S s345;
              {
                zf::Acc acc349(st);
                for (zf::Arcs it346(st, t342); it346.next();) {
                  rt.tick();
                  const zf::Label h347 = it346.label;
                  const zf::S t348 = it346.target;
                  const zf::Path hp451 = zf::Path::one(h347);
                  const zf::Path p452 = zf::Path::cat(p450, hp451);
                  zf::S s351;
                  {
                    zf::Acc acc355(st);
                    for (zf::Arcs it352(st, t348); it352.next();) {
                      rt.tick();
                      const zf::Label h353 = it352.label;
                      const zf::S t354 = it352.target;
                      const zf::Path hp453 = zf::Path::one(h353);
                      const zf::Path p454 = zf::Path::cat(p452, hp453);
                      zf::S s357;
                      {
                        zf::Acc acc361(st);
                        for (zf::Arcs it358(st, t354); it358.next();) {
                          rt.tick();
                          const zf::Label h359 = it358.label;
                          const zf::S t360 = it358.target;
                          const zf::Path hp455 = zf::Path::one(h359);
                          const zf::Path p456 = zf::Path::cat(p454, hp455);
                          zf::S s363;
                          {
                            zf::Acc acc367(st);
                            for (zf::Arcs it364(st, t360); it364.next();) {
                              rt.tick();
                              const zf::Label h365 = it364.label;
                              const zf::S t366 = it364.target;
                              const zf::Path hp457 = zf::Path::one(h365);
                              const zf::Path p458 = zf::Path::cat(p456, hp457);
                              zf::S s369;
                              {
                                zf::Acc acc373(st);
                                for (zf::Arcs it370(st, t366); it370.next();) {
                                  rt.tick();
                                  const zf::Label h371 = it370.label;
                                  const zf::S t372 = it370.target;
                                  const zf::Path hp459 = zf::Path::one(h371);
                                  const zf::Path p460 = zf::Path::cat(p458, hp459);
                                  zf::S s375;
                                  {
                                    zf::Acc acc379(st);
                                    for (zf::Arcs it376(st, t372); it376.next();) {
                                      rt.tick();
                                      const zf::Label h377 = it376.label;
                                      const zf::S t378 = it376.target;
                                      const zf::Path hp461 = zf::Path::one(h377);
                                      const zf::Path p462 = zf::Path::cat(p460, hp461);
                                      const zf::Path p463 = zf::Path::cat(p447, p462);
                                      zf::S s381;
                                      {
                                        zf::Acc acc385(st);
                                        for (zf::Arcs it382(st, t378); it382.next();) {
                                          rt.tick();
                                          const zf::Label h383 = it382.label;
                                          const zf::S t384 = it382.target;
                                          const zf::Path hp464 = zf::Path::one(h383);
                                          zf::S s387;
                                          {
                                            zf::Acc acc391(st);
                                            for (zf::Arcs it388(st, t384); it388.next();) {
                                              rt.tick();
                                              const zf::Label h389 = it388.label;
                                              const zf::S t390 = it388.target;
                                              const zf::Path hp465 = zf::Path::one(h389);
                                              const zf::Path p466 = zf::Path::cat(hp464, hp465);
                                              zf::S s393;
                                              {
                                                zf::Acc acc397(st);
                                                for (zf::Arcs it394(st, t390); it394.next();) {
                                                rt.tick();
                                                const zf::Label h395 = it394.label;
                                                const zf::S t396 = it394.target;
                                                const zf::Path hp467 = zf::Path::one(h395);
                                                const zf::Path p468 = zf::Path::cat(p466, hp467);
                                                zf::S s399;
                                                {
                                                zf::Acc acc403(st);
                                                for (zf::Arcs it400(st, t396); it400.next();) {
                                                rt.tick();
                                                const zf::Label h401 = it400.label;
                                                const zf::S t402 = it400.target;
                                                const zf::Path hp469 = zf::Path::one(h401);
                                                const zf::Path p470 = zf::Path::cat(p468, hp469);
                                                zf::S s405;
                                                {
                                                zf::Acc acc409(st);
                                                for (zf::Arcs it406(st, t402); it406.next();) {
                                                rt.tick();
                                                const zf::Label h407 = it406.label;
                                                const zf::S t408 = it406.target;
                                                const zf::Path hp471 = zf::Path::one(h407);
                                                const zf::Path p472 = zf::Path::cat(p470, hp471);
                                                zf::S s411;
                                                {
                                                zf::Acc acc415(st);
                                                for (zf::Arcs it412(st, t408); it412.next();) {
                                                rt.tick();
                                                const zf::Label h413 = it412.label;
                                                const zf::S t414 = it412.target;
                                                const zf::Path hp473 = zf::Path::one(h413);
                                                const zf::Path p474 = zf::Path::cat(p472, hp473);
                                                zf::S s417;
                                                {
                                                zf::Acc acc421(st);
                                                for (zf::Arcs it418(st, t414); it418.next();) {
                                                rt.tick();
                                                const zf::Label h419 = it418.label;
                                                const zf::S t420 = it418.target;
                                                const zf::Path hp475 = zf::Path::one(h419);
                                                const zf::Path p476 = zf::Path::cat(p474, hp475);
                                                zf::S s423;
                                                {
                                                zf::Acc acc427(st);
                                                for (zf::Arcs it424(st, t420); it424.next();) {
                                                rt.tick();
                                                const zf::Label h425 = it424.label;
                                                const zf::S t426 = it424.target;
                                                const zf::Path hp477 = zf::Path::one(h425);
                                                const zf::Path p478 = zf::Path::cat(p476, hp477);
                                                const zf::Path p479 = zf::Path::cat(p463, p478);
                                                zf::S s429;
                                                {
                                                zf::Acc acc433(st);
                                                for (zf::Arcs it430(st, t426); it430.next();) {
                                                rt.tick();
                                                const zf::Label h431 = it430.label;
                                                const zf::S t432 = it430.target;
                                                const zf::Path hp442 = zf::Path::one(h431);
                                                zf::S s435;
                                                {
                                                zf::Acc acc439(st);
                                                for (zf::Arcs it436(st, t432); it436.next();) {
                                                rt.tick();
                                                const zf::Label h437 = it436.label;
                                                const zf::S t438 = it436.target;
                                                const zf::Path hp443 = zf::Path::one(h437);
                                                const zf::Path p444 = zf::Path::cat(hp442, hp443);
                                                const zf::S s545 = f484(rt, t438, p444, p479, q323, q324, q325);
                                                const zf::S r440 = s545;
                                                acc439.add(r440);
                                                }
                                                s435 = acc439.done();
                                                }
                                                const zf::S r434 = s435;
                                                acc433.add(r434);
                                                }
                                                s429 = acc433.done();
                                                }
                                                const zf::S r428 = s429;
                                                acc427.add(r428);
                                                }
                                                s423 = acc427.done();
                                                }
                                                const zf::S r422 = s423;
                                                acc421.add(r422);
                                                }
                                                s417 = acc421.done();
                                                }
                                                const zf::S r416 = s417;
                                                acc415.add(r416);
                                                }
                                                s411 = acc415.done();
                                                }
                                                const zf::S r410 = s411;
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
                                              const zf::S r392 = s393;
                                              acc391.add(r392);
                                            }
                                            s387 = acc391.done();
                                          }
                                          const zf::S r386 = s387;
                                          acc385.add(r386);
                                        }
                                        s381 = acc385.done();
                                      }
                                      const zf::S r380 = s381;
                                      acc379.add(r380);
                                    }
                                    s375 = acc379.done();
                                  }
                                  const zf::S r374 = s375;
                                  acc373.add(r374);
                                }
                                s369 = acc373.done();
                              }
                              const zf::S r368 = s369;
                              acc367.add(r368);
                            }
                            s363 = acc367.done();
                          }
                          const zf::S r362 = s363;
                          acc361.add(r362);
                        }
                        s357 = acc361.done();
                      }
                      const zf::S r356 = s357;
                      acc355.add(r356);
                    }
                    s351 = acc355.done();
                  }
                  const zf::S r350 = s351;
                  acc349.add(r350);
                }
                s345 = acc349.done();
              }
              const zf::S r344 = s345;
              acc343.add(r344);
            }
            s339 = acc343.done();
          }
          const zf::S r338 = s339;
          acc337.add(r338);
        }
        s333 = acc337.done();
      }
      const zf::S r332 = s333;
      acc331.add(r332);
    }
    s327 = acc331.done();
  }
  return s327;
}
static zf::S f164(zf::Rt& rt, zf::S q122, const zf::Path& q130, const zf::Path& q162, zf::S q163) {
  zf::Store& st = rt.st;
  zf::S s165;
  {
    zf::Acc acc169(st);
    for (zf::Arcs it166(st, q122); it166.next();) {
      rt.tick();
      const zf::Label h167 = it166.label;
      const zf::S t168 = it166.target;
      const zf::Path hp294 = zf::Path::one(h167);
      const zf::Path p295 = zf::Path::cat(q130, hp294);
      zf::S s171;
      {
        zf::Acc acc175(st);
        for (zf::Arcs it172(st, t168); it172.next();) {
          rt.tick();
          const zf::Label h173 = it172.label;
          const zf::S t174 = it172.target;
          const zf::Path hp296 = zf::Path::one(h173);
          const zf::Path p297 = zf::Path::cat(p295, hp296);
          zf::S s177;
          {
            zf::Acc acc181(st);
            for (zf::Arcs it178(st, t174); it178.next();) {
              rt.tick();
              const zf::Label h179 = it178.label;
              const zf::S t180 = it178.target;
              const zf::Path hp298 = zf::Path::one(h179);
              const zf::Path p299 = zf::Path::cat(p297, hp298);
              zf::S s183;
              {
                zf::Acc acc187(st);
                for (zf::Arcs it184(st, t180); it184.next();) {
                  rt.tick();
                  const zf::Label h185 = it184.label;
                  const zf::S t186 = it184.target;
                  const zf::Path hp300 = zf::Path::one(h185);
                  const zf::Path p301 = zf::Path::cat(p299, hp300);
                  const zf::Path p302 = zf::Path::cat(q162, p301);
                  zf::S s189;
                  {
                    zf::Acc acc193(st);
                    for (zf::Arcs it190(st, t186); it190.next();) {
                      rt.tick();
                      const zf::Label h191 = it190.label;
                      const zf::S t192 = it190.target;
                      const zf::Path hp303 = zf::Path::one(h191);
                      zf::S s195;
                      {
                        zf::Acc acc199(st);
                        for (zf::Arcs it196(st, t192); it196.next();) {
                          rt.tick();
                          const zf::Label h197 = it196.label;
                          const zf::S t198 = it196.target;
                          const zf::Path hp304 = zf::Path::one(h197);
                          const zf::Path p305 = zf::Path::cat(hp303, hp304);
                          zf::S s201;
                          {
                            zf::Acc acc205(st);
                            for (zf::Arcs it202(st, t198); it202.next();) {
                              rt.tick();
                              const zf::Label h203 = it202.label;
                              const zf::S t204 = it202.target;
                              const zf::Path hp306 = zf::Path::one(h203);
                              const zf::Path p307 = zf::Path::cat(p305, hp306);
                              zf::S s207;
                              {
                                zf::Acc acc211(st);
                                for (zf::Arcs it208(st, t204); it208.next();) {
                                  rt.tick();
                                  const zf::Label h209 = it208.label;
                                  const zf::S t210 = it208.target;
                                  const zf::Path hp308 = zf::Path::one(h209);
                                  const zf::Path p309 = zf::Path::cat(p307, hp308);
                                  zf::S s213;
                                  {
                                    zf::Acc acc217(st);
                                    for (zf::Arcs it214(st, t210); it214.next();) {
                                      rt.tick();
                                      const zf::Label h215 = it214.label;
                                      const zf::S t216 = it214.target;
                                      const zf::Path hp310 = zf::Path::one(h215);
                                      const zf::Path p311 = zf::Path::cat(p309, hp310);
                                      zf::S s219;
                                      {
                                        zf::Acc acc223(st);
                                        for (zf::Arcs it220(st, t216); it220.next();) {
                                          rt.tick();
                                          const zf::Label h221 = it220.label;
                                          const zf::S t222 = it220.target;
                                          const zf::Path hp312 = zf::Path::one(h221);
                                          const zf::Path p313 = zf::Path::cat(p311, hp312);
                                          zf::S s225;
                                          {
                                            zf::Acc acc229(st);
                                            for (zf::Arcs it226(st, t222); it226.next();) {
                                              rt.tick();
                                              const zf::Label h227 = it226.label;
                                              const zf::S t228 = it226.target;
                                              const zf::Path hp314 = zf::Path::one(h227);
                                              const zf::Path p315 = zf::Path::cat(p313, hp314);
                                              zf::S s231;
                                              {
                                                zf::Acc acc235(st);
                                                for (zf::Arcs it232(st, t228); it232.next();) {
                                                rt.tick();
                                                const zf::Label h233 = it232.label;
                                                const zf::S t234 = it232.target;
                                                const zf::Path hp316 = zf::Path::one(h233);
                                                const zf::Path p317 = zf::Path::cat(p315, hp316);
                                                const zf::Path p318 = zf::Path::cat(p302, p317);
                                                const zf::S s319 = st.unwrap(L0, p318);
                                                const zf::S s320 = st.unwrap(L1, p318);
                                                const zf::S s321 = st.unwrap(L2, p318);
                                                const zf::S s322 = zf::mat(st, zf::union_of({s319, s320, s321}));
                                                zf::S s237;
                                                {
                                                zf::Acc acc241(st);
                                                for (zf::Arcs it238(st, t234); it238.next();) {
                                                rt.tick();
                                                const zf::Label h239 = it238.label;
                                                const zf::S t240 = it238.target;
                                                const zf::Path hp280 = zf::Path::one(h239);
                                                zf::S s243;
                                                {
                                                zf::Acc acc247(st);
                                                for (zf::Arcs it244(st, t240); it244.next();) {
                                                rt.tick();
                                                const zf::Label h245 = it244.label;
                                                const zf::S t246 = it244.target;
                                                const zf::Path hp281 = zf::Path::one(h245);
                                                const zf::Path p282 = zf::Path::cat(hp280, hp281);
                                                zf::S s249;
                                                {
                                                zf::Acc acc253(st);
                                                for (zf::Arcs it250(st, t246); it250.next();) {
                                                rt.tick();
                                                const zf::Label h251 = it250.label;
                                                const zf::S t252 = it250.target;
                                                const zf::Path hp283 = zf::Path::one(h251);
                                                const zf::Path p284 = zf::Path::cat(p282, hp283);
                                                zf::S s255;
                                                {
                                                zf::Acc acc259(st);
                                                for (zf::Arcs it256(st, t252); it256.next();) {
                                                rt.tick();
                                                const zf::Label h257 = it256.label;
                                                const zf::S t258 = it256.target;
                                                const zf::Path hp285 = zf::Path::one(h257);
                                                const zf::Path p286 = zf::Path::cat(p284, hp285);
                                                zf::S s261;
                                                {
                                                zf::Acc acc265(st);
                                                for (zf::Arcs it262(st, t258); it262.next();) {
                                                rt.tick();
                                                const zf::Label h263 = it262.label;
                                                const zf::S t264 = it262.target;
                                                const zf::Path hp287 = zf::Path::one(h263);
                                                const zf::Path p288 = zf::Path::cat(p286, hp287);
                                                zf::S s267;
                                                {
                                                zf::Acc acc271(st);
                                                for (zf::Arcs it268(st, t264); it268.next();) {
                                                rt.tick();
                                                const zf::Label h269 = it268.label;
                                                const zf::S t270 = it268.target;
                                                const zf::Path hp289 = zf::Path::one(h269);
                                                const zf::Path p290 = zf::Path::cat(p288, hp289);
                                                zf::S s273;
                                                {
                                                zf::Acc acc277(st);
                                                for (zf::Arcs it274(st, t270); it274.next();) {
                                                rt.tick();
                                                const zf::Label h275 = it274.label;
                                                const zf::S t276 = it274.target;
                                                const zf::Path hp291 = zf::Path::one(h275);
                                                const zf::Path p292 = zf::Path::cat(p290, hp291);
                                                const zf::S s546 = f326(rt, t276, p292, s322, p318, q163);
                                                const zf::S r278 = s546;
                                                acc277.add(r278);
                                                }
                                                s273 = acc277.done();
                                                }
                                                const zf::S r272 = s273;
                                                acc271.add(r272);
                                                }
                                                s267 = acc271.done();
                                                }
                                                const zf::S r266 = s267;
                                                acc265.add(r266);
                                                }
                                                s261 = acc265.done();
                                                }
                                                const zf::S r260 = s261;
                                                acc259.add(r260);
                                                }
                                                s255 = acc259.done();
                                                }
                                                const zf::S r254 = s255;
                                                acc253.add(r254);
                                                }
                                                s249 = acc253.done();
                                                }
                                                const zf::S r248 = s249;
                                                acc247.add(r248);
                                                }
                                                s243 = acc247.done();
                                                }
                                                const zf::S r242 = s243;
                                                acc241.add(r242);
                                                }
                                                s237 = acc241.done();
                                                }
                                                const zf::S r236 = s237;
                                                acc235.add(r236);
                                                }
                                                s231 = acc235.done();
                                              }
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
                                      const zf::S r218 = s219;
                                      acc217.add(r218);
                                    }
                                    s213 = acc217.done();
                                  }
                                  const zf::S r212 = s213;
                                  acc211.add(r212);
                                }
                                s207 = acc211.done();
                              }
                              const zf::S r206 = s207;
                              acc205.add(r206);
                            }
                            s201 = acc205.done();
                          }
                          const zf::S r200 = s201;
                          acc199.add(r200);
                        }
                        s195 = acc199.done();
                      }
                      const zf::S r194 = s195;
                      acc193.add(r194);
                    }
                    s189 = acc193.done();
                  }
                  const zf::S r188 = s189;
                  acc187.add(r188);
                }
                s183 = acc187.done();
              }
              const zf::S r182 = s183;
              acc181.add(r182);
            }
            s177 = acc181.done();
          }
          const zf::S r176 = s177;
          acc175.add(r176);
        }
        s171 = acc175.done();
      }
      const zf::S r170 = s171;
      acc169.add(r170);
    }
    s165 = acc169.done();
  }
  return s165;
}
static zf::S f1028(zf::Rt& rt, zf::S q986, const zf::Path& q990, const zf::Path& q1025, zf::S q1026, const zf::Path& q1027) {
  zf::Store& st = rt.st;
  zf::S s1029;
  {
    zf::Acc acc1033(st);
    for (zf::Arcs it1030(st, q986); it1030.next();) {
      rt.tick();
      const zf::Label h1031 = it1030.label;
      const zf::S t1032 = it1030.target;
      const zf::Path hp1065 = zf::Path::one(h1031);
      const zf::Path p1066 = zf::Path::cat(q990, hp1065);
      zf::S s1035;
      {
        zf::Acc acc1039(st);
        for (zf::Arcs it1036(st, t1032); it1036.next();) {
          rt.tick();
          const zf::Label h1037 = it1036.label;
          const zf::S t1038 = it1036.target;
          const zf::Path hp1067 = zf::Path::one(h1037);
          const zf::Path p1068 = zf::Path::cat(p1066, hp1067);
          zf::S s1041;
          {
            zf::Acc acc1045(st);
            for (zf::Arcs it1042(st, t1038); it1042.next();) {
              rt.tick();
              const zf::Label h1043 = it1042.label;
              const zf::S t1044 = it1042.target;
              const zf::Path hp1069 = zf::Path::one(h1043);
              const zf::Path p1070 = zf::Path::cat(p1068, hp1069);
              zf::S s1047;
              {
                zf::Acc acc1051(st);
                for (zf::Arcs it1048(st, t1044); it1048.next();) {
                  rt.tick();
                  const zf::Label h1049 = it1048.label;
                  const zf::S t1050 = it1048.target;
                  const zf::Path hp1071 = zf::Path::one(h1049);
                  const zf::Path p1072 = zf::Path::cat(p1070, hp1071);
                  zf::S s1053;
                  {
                    zf::Acc acc1057(st);
                    for (zf::Arcs it1054(st, t1050); it1054.next();) {
                      rt.tick();
                      const zf::Label h1055 = it1054.label;
                      const zf::S t1056 = it1054.target;
                      const zf::Path hp1073 = zf::Path::one(h1055);
                      const zf::Path p1074 = zf::Path::cat(p1072, hp1073);
                      zf::S s1059;
                      {
                        zf::Acc acc1063(st);
                        for (zf::Arcs it1060(st, t1056); it1060.next();) {
                          rt.tick();
                          const zf::Label h1061 = it1060.label;
                          const zf::S t1062 = it1060.target;
                          const zf::Path hp1075 = zf::Path::one(h1061);
                          const zf::Path p1076 = zf::Path::cat(p1074, hp1075);
                          const zf::Path p1077 = zf::Path::cat(q1025, p1076);
                          const zf::S s1078 = st.unwrap(L0, p1077);
                          const zf::S s1079 = st.unwrap(L1, p1077);
                          const zf::S s1080 = st.unwrap(L2, p1077);
                          const zf::S s1081 = zf::mat(st, zf::single(st, p1077));
                          const zf::S r1064 = zf::mat(st, zf::sub(zf::cat(zf::base(q1026), zf::mat(st, zf::union_of({s1078, s1079, s1080}))), zf::wrap(zf::base(s1081), q1027)));
                          acc1063.add(r1064);
                        }
                        s1059 = acc1063.done();
                      }
                      const zf::S r1058 = s1059;
                      acc1057.add(r1058);
                    }
                    s1053 = acc1057.done();
                  }
                  const zf::S r1052 = s1053;
                  acc1051.add(r1052);
                }
                s1047 = acc1051.done();
              }
              const zf::S r1046 = s1047;
              acc1045.add(r1046);
            }
            s1041 = acc1045.done();
          }
          const zf::S r1040 = s1041;
          acc1039.add(r1040);
        }
        s1035 = acc1039.done();
      }
      const zf::S r1034 = s1035;
      acc1033.add(r1034);
    }
    s1029 = acc1033.done();
  }
  return s1029;
}
static zf::S f871(zf::Rt& rt, zf::S q825, const zf::Path& q839, zf::S q869, const zf::Path& q870) {
  zf::Store& st = rt.st;
  zf::S s872;
  {
    zf::Acc acc876(st);
    for (zf::Arcs it873(st, q825); it873.next();) {
      rt.tick();
      const zf::Label h874 = it873.label;
      const zf::S t875 = it873.target;
      const zf::Path hp991 = zf::Path::one(h874);
      const zf::Path p992 = zf::Path::cat(q839, hp991);
      zf::S s878;
      {
        zf::Acc acc882(st);
        for (zf::Arcs it879(st, t875); it879.next();) {
          rt.tick();
          const zf::Label h880 = it879.label;
          const zf::S t881 = it879.target;
          const zf::Path hp993 = zf::Path::one(h880);
          zf::S s884;
          {
            zf::Acc acc888(st);
            for (zf::Arcs it885(st, t881); it885.next();) {
              rt.tick();
              const zf::Label h886 = it885.label;
              const zf::S t887 = it885.target;
              const zf::Path hp994 = zf::Path::one(h886);
              const zf::Path p995 = zf::Path::cat(hp993, hp994);
              zf::S s890;
              {
                zf::Acc acc894(st);
                for (zf::Arcs it891(st, t887); it891.next();) {
                  rt.tick();
                  const zf::Label h892 = it891.label;
                  const zf::S t893 = it891.target;
                  const zf::Path hp996 = zf::Path::one(h892);
                  const zf::Path p997 = zf::Path::cat(p995, hp996);
                  zf::S s896;
                  {
                    zf::Acc acc900(st);
                    for (zf::Arcs it897(st, t893); it897.next();) {
                      rt.tick();
                      const zf::Label h898 = it897.label;
                      const zf::S t899 = it897.target;
                      const zf::Path hp998 = zf::Path::one(h898);
                      const zf::Path p999 = zf::Path::cat(p997, hp998);
                      zf::S s902;
                      {
                        zf::Acc acc906(st);
                        for (zf::Arcs it903(st, t899); it903.next();) {
                          rt.tick();
                          const zf::Label h904 = it903.label;
                          const zf::S t905 = it903.target;
                          const zf::Path hp1000 = zf::Path::one(h904);
                          const zf::Path p1001 = zf::Path::cat(p999, hp1000);
                          zf::S s908;
                          {
                            zf::Acc acc912(st);
                            for (zf::Arcs it909(st, t905); it909.next();) {
                              rt.tick();
                              const zf::Label h910 = it909.label;
                              const zf::S t911 = it909.target;
                              const zf::Path hp1002 = zf::Path::one(h910);
                              const zf::Path p1003 = zf::Path::cat(p1001, hp1002);
                              zf::S s914;
                              {
                                zf::Acc acc918(st);
                                for (zf::Arcs it915(st, t911); it915.next();) {
                                  rt.tick();
                                  const zf::Label h916 = it915.label;
                                  const zf::S t917 = it915.target;
                                  const zf::Path hp1004 = zf::Path::one(h916);
                                  const zf::Path p1005 = zf::Path::cat(p1003, hp1004);
                                  zf::S s920;
                                  {
                                    zf::Acc acc924(st);
                                    for (zf::Arcs it921(st, t917); it921.next();) {
                                      rt.tick();
                                      const zf::Label h922 = it921.label;
                                      const zf::S t923 = it921.target;
                                      const zf::Path hp1006 = zf::Path::one(h922);
                                      const zf::Path p1007 = zf::Path::cat(p1005, hp1006);
                                      const zf::Path p1008 = zf::Path::cat(p992, p1007);
                                      zf::S s926;
                                      {
                                        zf::Acc acc930(st);
                                        for (zf::Arcs it927(st, t923); it927.next();) {
                                          rt.tick();
                                          const zf::Label h928 = it927.label;
                                          const zf::S t929 = it927.target;
                                          const zf::Path hp1009 = zf::Path::one(h928);
                                          zf::S s932;
                                          {
                                            zf::Acc acc936(st);
                                            for (zf::Arcs it933(st, t929); it933.next();) {
                                              rt.tick();
                                              const zf::Label h934 = it933.label;
                                              const zf::S t935 = it933.target;
                                              const zf::Path hp1010 = zf::Path::one(h934);
                                              const zf::Path p1011 = zf::Path::cat(hp1009, hp1010);
                                              zf::S s938;
                                              {
                                                zf::Acc acc942(st);
                                                for (zf::Arcs it939(st, t935); it939.next();) {
                                                rt.tick();
                                                const zf::Label h940 = it939.label;
                                                const zf::S t941 = it939.target;
                                                const zf::Path hp1012 = zf::Path::one(h940);
                                                const zf::Path p1013 = zf::Path::cat(p1011, hp1012);
                                                zf::S s944;
                                                {
                                                zf::Acc acc948(st);
                                                for (zf::Arcs it945(st, t941); it945.next();) {
                                                rt.tick();
                                                const zf::Label h946 = it945.label;
                                                const zf::S t947 = it945.target;
                                                const zf::Path hp1014 = zf::Path::one(h946);
                                                const zf::Path p1015 = zf::Path::cat(p1013, hp1014);
                                                zf::S s950;
                                                {
                                                zf::Acc acc954(st);
                                                for (zf::Arcs it951(st, t947); it951.next();) {
                                                rt.tick();
                                                const zf::Label h952 = it951.label;
                                                const zf::S t953 = it951.target;
                                                const zf::Path hp1016 = zf::Path::one(h952);
                                                const zf::Path p1017 = zf::Path::cat(p1015, hp1016);
                                                zf::S s956;
                                                {
                                                zf::Acc acc960(st);
                                                for (zf::Arcs it957(st, t953); it957.next();) {
                                                rt.tick();
                                                const zf::Label h958 = it957.label;
                                                const zf::S t959 = it957.target;
                                                const zf::Path hp1018 = zf::Path::one(h958);
                                                const zf::Path p1019 = zf::Path::cat(p1017, hp1018);
                                                zf::S s962;
                                                {
                                                zf::Acc acc966(st);
                                                for (zf::Arcs it963(st, t959); it963.next();) {
                                                rt.tick();
                                                const zf::Label h964 = it963.label;
                                                const zf::S t965 = it963.target;
                                                const zf::Path hp1020 = zf::Path::one(h964);
                                                const zf::Path p1021 = zf::Path::cat(p1019, hp1020);
                                                zf::S s968;
                                                {
                                                zf::Acc acc972(st);
                                                for (zf::Arcs it969(st, t965); it969.next();) {
                                                rt.tick();
                                                const zf::Label h970 = it969.label;
                                                const zf::S t971 = it969.target;
                                                const zf::Path hp1022 = zf::Path::one(h970);
                                                const zf::Path p1023 = zf::Path::cat(p1021, hp1022);
                                                const zf::Path p1024 = zf::Path::cat(p1008, p1023);
                                                zf::S s974;
                                                {
                                                zf::Acc acc978(st);
                                                for (zf::Arcs it975(st, t971); it975.next();) {
                                                rt.tick();
                                                const zf::Label h976 = it975.label;
                                                const zf::S t977 = it975.target;
                                                const zf::Path hp987 = zf::Path::one(h976);
                                                zf::S s980;
                                                {
                                                zf::Acc acc984(st);
                                                for (zf::Arcs it981(st, t977); it981.next();) {
                                                rt.tick();
                                                const zf::Label h982 = it981.label;
                                                const zf::S t983 = it981.target;
                                                const zf::Path hp988 = zf::Path::one(h982);
                                                const zf::Path p989 = zf::Path::cat(hp987, hp988);
                                                const zf::S s1082 = f1028(rt, t983, p989, p1024, q869, q870);
                                                const zf::S r985 = s1082;
                                                acc984.add(r985);
                                                }
                                                s980 = acc984.done();
                                                }
                                                const zf::S r979 = s980;
                                                acc978.add(r979);
                                                }
                                                s974 = acc978.done();
                                                }
                                                const zf::S r973 = s974;
                                                acc972.add(r973);
                                                }
                                                s968 = acc972.done();
                                                }
                                                const zf::S r967 = s968;
                                                acc966.add(r967);
                                                }
                                                s962 = acc966.done();
                                                }
                                                const zf::S r961 = s962;
                                                acc960.add(r961);
                                                }
                                                s956 = acc960.done();
                                                }
                                                const zf::S r955 = s956;
                                                acc954.add(r955);
                                                }
                                                s950 = acc954.done();
                                                }
                                                const zf::S r949 = s950;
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
                                          const zf::S r931 = s932;
                                          acc930.add(r931);
                                        }
                                        s926 = acc930.done();
                                      }
                                      const zf::S r925 = s926;
                                      acc924.add(r925);
                                    }
                                    s920 = acc924.done();
                                  }
                                  const zf::S r919 = s920;
                                  acc918.add(r919);
                                }
                                s914 = acc918.done();
                              }
                              const zf::S r913 = s914;
                              acc912.add(r913);
                            }
                            s908 = acc912.done();
                          }
                          const zf::S r907 = s908;
                          acc906.add(r907);
                        }
                        s902 = acc906.done();
                      }
                      const zf::S r901 = s902;
                      acc900.add(r901);
                    }
                    s896 = acc900.done();
                  }
                  const zf::S r895 = s896;
                  acc894.add(r895);
                }
                s890 = acc894.done();
              }
              const zf::S r889 = s890;
              acc888.add(r889);
            }
            s884 = acc888.done();
          }
          const zf::S r883 = s884;
          acc882.add(r883);
        }
        s878 = acc882.done();
      }
      const zf::S r877 = s878;
      acc876.add(r877);
    }
    s872 = acc876.done();
  }
  return s872;
}
static zf::S f710(zf::Rt& rt, zf::S q669, const zf::Path& q677, const zf::Path& q709) {
  zf::Store& st = rt.st;
  zf::S s711;
  {
    zf::Acc acc715(st);
    for (zf::Arcs it712(st, q669); it712.next();) {
      rt.tick();
      const zf::Label h713 = it712.label;
      const zf::S t714 = it712.target;
      const zf::Path hp840 = zf::Path::one(h713);
      const zf::Path p841 = zf::Path::cat(q677, hp840);
      zf::S s717;
      {
        zf::Acc acc721(st);
        for (zf::Arcs it718(st, t714); it718.next();) {
          rt.tick();
          const zf::Label h719 = it718.label;
          const zf::S t720 = it718.target;
          const zf::Path hp842 = zf::Path::one(h719);
          const zf::Path p843 = zf::Path::cat(p841, hp842);
          zf::S s723;
          {
            zf::Acc acc727(st);
            for (zf::Arcs it724(st, t720); it724.next();) {
              rt.tick();
              const zf::Label h725 = it724.label;
              const zf::S t726 = it724.target;
              const zf::Path hp844 = zf::Path::one(h725);
              const zf::Path p845 = zf::Path::cat(p843, hp844);
              zf::S s729;
              {
                zf::Acc acc733(st);
                for (zf::Arcs it730(st, t726); it730.next();) {
                  rt.tick();
                  const zf::Label h731 = it730.label;
                  const zf::S t732 = it730.target;
                  const zf::Path hp846 = zf::Path::one(h731);
                  const zf::Path p847 = zf::Path::cat(p845, hp846);
                  const zf::Path p848 = zf::Path::cat(q709, p847);
                  zf::S s735;
                  {
                    zf::Acc acc739(st);
                    for (zf::Arcs it736(st, t732); it736.next();) {
                      rt.tick();
                      const zf::Label h737 = it736.label;
                      const zf::S t738 = it736.target;
                      const zf::Path hp849 = zf::Path::one(h737);
                      zf::S s741;
                      {
                        zf::Acc acc745(st);
                        for (zf::Arcs it742(st, t738); it742.next();) {
                          rt.tick();
                          const zf::Label h743 = it742.label;
                          const zf::S t744 = it742.target;
                          const zf::Path hp850 = zf::Path::one(h743);
                          const zf::Path p851 = zf::Path::cat(hp849, hp850);
                          zf::S s747;
                          {
                            zf::Acc acc751(st);
                            for (zf::Arcs it748(st, t744); it748.next();) {
                              rt.tick();
                              const zf::Label h749 = it748.label;
                              const zf::S t750 = it748.target;
                              const zf::Path hp852 = zf::Path::one(h749);
                              const zf::Path p853 = zf::Path::cat(p851, hp852);
                              zf::S s753;
                              {
                                zf::Acc acc757(st);
                                for (zf::Arcs it754(st, t750); it754.next();) {
                                  rt.tick();
                                  const zf::Label h755 = it754.label;
                                  const zf::S t756 = it754.target;
                                  const zf::Path hp854 = zf::Path::one(h755);
                                  const zf::Path p855 = zf::Path::cat(p853, hp854);
                                  zf::S s759;
                                  {
                                    zf::Acc acc763(st);
                                    for (zf::Arcs it760(st, t756); it760.next();) {
                                      rt.tick();
                                      const zf::Label h761 = it760.label;
                                      const zf::S t762 = it760.target;
                                      const zf::Path hp856 = zf::Path::one(h761);
                                      const zf::Path p857 = zf::Path::cat(p855, hp856);
                                      zf::S s765;
                                      {
                                        zf::Acc acc769(st);
                                        for (zf::Arcs it766(st, t762); it766.next();) {
                                          rt.tick();
                                          const zf::Label h767 = it766.label;
                                          const zf::S t768 = it766.target;
                                          const zf::Path hp858 = zf::Path::one(h767);
                                          const zf::Path p859 = zf::Path::cat(p857, hp858);
                                          zf::S s771;
                                          {
                                            zf::Acc acc775(st);
                                            for (zf::Arcs it772(st, t768); it772.next();) {
                                              rt.tick();
                                              const zf::Label h773 = it772.label;
                                              const zf::S t774 = it772.target;
                                              const zf::Path hp860 = zf::Path::one(h773);
                                              const zf::Path p861 = zf::Path::cat(p859, hp860);
                                              zf::S s777;
                                              {
                                                zf::Acc acc781(st);
                                                for (zf::Arcs it778(st, t774); it778.next();) {
                                                rt.tick();
                                                const zf::Label h779 = it778.label;
                                                const zf::S t780 = it778.target;
                                                const zf::Path hp862 = zf::Path::one(h779);
                                                const zf::Path p863 = zf::Path::cat(p861, hp862);
                                                const zf::Path p864 = zf::Path::cat(p848, p863);
                                                const zf::S s865 = st.unwrap(L0, p864);
                                                const zf::S s866 = st.unwrap(L1, p864);
                                                const zf::S s867 = st.unwrap(L2, p864);
                                                const zf::S s868 = zf::mat(st, zf::union_of({s865, s866, s867}));
                                                zf::S s783;
                                                {
                                                zf::Acc acc787(st);
                                                for (zf::Arcs it784(st, t780); it784.next();) {
                                                rt.tick();
                                                const zf::Label h785 = it784.label;
                                                const zf::S t786 = it784.target;
                                                const zf::Path hp826 = zf::Path::one(h785);
                                                zf::S s789;
                                                {
                                                zf::Acc acc793(st);
                                                for (zf::Arcs it790(st, t786); it790.next();) {
                                                rt.tick();
                                                const zf::Label h791 = it790.label;
                                                const zf::S t792 = it790.target;
                                                const zf::Path hp827 = zf::Path::one(h791);
                                                const zf::Path p828 = zf::Path::cat(hp826, hp827);
                                                zf::S s795;
                                                {
                                                zf::Acc acc799(st);
                                                for (zf::Arcs it796(st, t792); it796.next();) {
                                                rt.tick();
                                                const zf::Label h797 = it796.label;
                                                const zf::S t798 = it796.target;
                                                const zf::Path hp829 = zf::Path::one(h797);
                                                const zf::Path p830 = zf::Path::cat(p828, hp829);
                                                zf::S s801;
                                                {
                                                zf::Acc acc805(st);
                                                for (zf::Arcs it802(st, t798); it802.next();) {
                                                rt.tick();
                                                const zf::Label h803 = it802.label;
                                                const zf::S t804 = it802.target;
                                                const zf::Path hp831 = zf::Path::one(h803);
                                                const zf::Path p832 = zf::Path::cat(p830, hp831);
                                                zf::S s807;
                                                {
                                                zf::Acc acc811(st);
                                                for (zf::Arcs it808(st, t804); it808.next();) {
                                                rt.tick();
                                                const zf::Label h809 = it808.label;
                                                const zf::S t810 = it808.target;
                                                const zf::Path hp833 = zf::Path::one(h809);
                                                const zf::Path p834 = zf::Path::cat(p832, hp833);
                                                zf::S s813;
                                                {
                                                zf::Acc acc817(st);
                                                for (zf::Arcs it814(st, t810); it814.next();) {
                                                rt.tick();
                                                const zf::Label h815 = it814.label;
                                                const zf::S t816 = it814.target;
                                                const zf::Path hp835 = zf::Path::one(h815);
                                                const zf::Path p836 = zf::Path::cat(p834, hp835);
                                                zf::S s819;
                                                {
                                                zf::Acc acc823(st);
                                                for (zf::Arcs it820(st, t816); it820.next();) {
                                                rt.tick();
                                                const zf::Label h821 = it820.label;
                                                const zf::S t822 = it820.target;
                                                const zf::Path hp837 = zf::Path::one(h821);
                                                const zf::Path p838 = zf::Path::cat(p836, hp837);
                                                const zf::S s1083 = f871(rt, t822, p838, s868, p864);
                                                const zf::S r824 = s1083;
                                                acc823.add(r824);
                                                }
                                                s819 = acc823.done();
                                                }
                                                const zf::S r818 = s819;
                                                acc817.add(r818);
                                                }
                                                s813 = acc817.done();
                                                }
                                                const zf::S r812 = s813;
                                                acc811.add(r812);
                                                }
                                                s807 = acc811.done();
                                                }
                                                const zf::S r806 = s807;
                                                acc805.add(r806);
                                                }
                                                s801 = acc805.done();
                                                }
                                                const zf::S r800 = s801;
                                                acc799.add(r800);
                                                }
                                                s795 = acc799.done();
                                                }
                                                const zf::S r794 = s795;
                                                acc793.add(r794);
                                                }
                                                s789 = acc793.done();
                                                }
                                                const zf::S r788 = s789;
                                                acc787.add(r788);
                                                }
                                                s783 = acc787.done();
                                                }
                                                const zf::S r782 = s783;
                                                acc781.add(r782);
                                                }
                                                s777 = acc781.done();
                                              }
                                              const zf::S r776 = s777;
                                              acc775.add(r776);
                                            }
                                            s771 = acc775.done();
                                          }
                                          const zf::S r770 = s771;
                                          acc769.add(r770);
                                        }
                                        s765 = acc769.done();
                                      }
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
                              const zf::S r752 = s753;
                              acc751.add(r752);
                            }
                            s747 = acc751.done();
                          }
                          const zf::S r746 = s747;
                          acc745.add(r746);
                        }
                        s741 = acc745.done();
                      }
                      const zf::S r740 = s741;
                      acc739.add(r740);
                    }
                    s735 = acc739.done();
                  }
                  const zf::S r734 = s735;
                  acc733.add(r734);
                }
                s729 = acc733.done();
              }
              const zf::S r728 = s729;
              acc727.add(r728);
            }
            s723 = acc727.done();
          }
          const zf::S r722 = s723;
          acc721.add(r722);
        }
        s717 = acc721.done();
      }
      const zf::S r716 = s717;
      acc715.add(r716);
    }
    s711 = acc715.done();
  }
  return s711;
}
static zf::S f1566(zf::Rt& rt, zf::S q1523, const zf::Path& q1527, const zf::Path& q1562, zf::S q1563, const zf::Path& q1564, zf::S q1565) {
  zf::Store& st = rt.st;
  zf::S s1567;
  {
    zf::Acc acc1571(st);
    for (zf::Arcs it1568(st, q1523); it1568.next();) {
      rt.tick();
      const zf::Label h1569 = it1568.label;
      const zf::S t1570 = it1568.target;
      const zf::Path hp1603 = zf::Path::one(h1569);
      const zf::Path p1604 = zf::Path::cat(q1527, hp1603);
      zf::S s1573;
      {
        zf::Acc acc1577(st);
        for (zf::Arcs it1574(st, t1570); it1574.next();) {
          rt.tick();
          const zf::Label h1575 = it1574.label;
          const zf::S t1576 = it1574.target;
          const zf::Path hp1605 = zf::Path::one(h1575);
          const zf::Path p1606 = zf::Path::cat(p1604, hp1605);
          zf::S s1579;
          {
            zf::Acc acc1583(st);
            for (zf::Arcs it1580(st, t1576); it1580.next();) {
              rt.tick();
              const zf::Label h1581 = it1580.label;
              const zf::S t1582 = it1580.target;
              const zf::Path hp1607 = zf::Path::one(h1581);
              const zf::Path p1608 = zf::Path::cat(p1606, hp1607);
              zf::S s1585;
              {
                zf::Acc acc1589(st);
                for (zf::Arcs it1586(st, t1582); it1586.next();) {
                  rt.tick();
                  const zf::Label h1587 = it1586.label;
                  const zf::S t1588 = it1586.target;
                  const zf::Path hp1609 = zf::Path::one(h1587);
                  const zf::Path p1610 = zf::Path::cat(p1608, hp1609);
                  zf::S s1591;
                  {
                    zf::Acc acc1595(st);
                    for (zf::Arcs it1592(st, t1588); it1592.next();) {
                      rt.tick();
                      const zf::Label h1593 = it1592.label;
                      const zf::S t1594 = it1592.target;
                      const zf::Path hp1611 = zf::Path::one(h1593);
                      const zf::Path p1612 = zf::Path::cat(p1610, hp1611);
                      zf::S s1597;
                      {
                        zf::Acc acc1601(st);
                        for (zf::Arcs it1598(st, t1594); it1598.next();) {
                          rt.tick();
                          const zf::Label h1599 = it1598.label;
                          const zf::S t1600 = it1598.target;
                          const zf::Path hp1613 = zf::Path::one(h1599);
                          const zf::Path p1614 = zf::Path::cat(p1612, hp1613);
                          const zf::Path p1615 = zf::Path::cat(q1562, p1614);
                          const zf::S s1616 = st.unwrap(L0, p1615);
                          const zf::S s1617 = st.unwrap(L1, p1615);
                          const zf::S s1618 = st.unwrap(L2, p1615);
                          const zf::S s1619 = zf::mat(st, zf::single(st, p1615));
                          const zf::S s1620 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(q1563), zf::mat(st, zf::union_of({s1616, s1617, s1618}))), zf::wrap(zf::base(s1619), q1564)), zf::base(q1565)));
                          const zf::S s1621 = st.take(s1620, 2, 3u);
                          const zf::Path p1622 = zf::Path::cat(q1564, p1615);
                          const zf::S s1623 = zf::mat(st, zf::single(st, p1622));
                          const zf::S s1624 = zf::has_groups(st, s1621) ? s1623 : zf::kEmpty;
                          const zf::S s1625 = st.take(s1620, 3, 4u);
                          const zf::S s1626 = zf::has_groups(st, s1625) ? s1623 : zf::kEmpty;
                          const zf::S r1602 = zf::mat(st, zf::sub(zf::base(s1624), zf::base(s1626)));
                          acc1601.add(r1602);
                        }
                        s1597 = acc1601.done();
                      }
                      const zf::S r1596 = s1597;
                      acc1595.add(r1596);
                    }
                    s1591 = acc1595.done();
                  }
                  const zf::S r1590 = s1591;
                  acc1589.add(r1590);
                }
                s1585 = acc1589.done();
              }
              const zf::S r1584 = s1585;
              acc1583.add(r1584);
            }
            s1579 = acc1583.done();
          }
          const zf::S r1578 = s1579;
          acc1577.add(r1578);
        }
        s1573 = acc1577.done();
      }
      const zf::S r1572 = s1573;
      acc1571.add(r1572);
    }
    s1567 = acc1571.done();
  }
  return s1567;
}
static zf::S f1408(zf::Rt& rt, zf::S q1361, const zf::Path& q1375, zf::S q1405, const zf::Path& q1406, zf::S q1407) {
  zf::Store& st = rt.st;
  zf::S s1409;
  {
    zf::Acc acc1413(st);
    for (zf::Arcs it1410(st, q1361); it1410.next();) {
      rt.tick();
      const zf::Label h1411 = it1410.label;
      const zf::S t1412 = it1410.target;
      const zf::Path hp1528 = zf::Path::one(h1411);
      const zf::Path p1529 = zf::Path::cat(q1375, hp1528);
      zf::S s1415;
      {
        zf::Acc acc1419(st);
        for (zf::Arcs it1416(st, t1412); it1416.next();) {
          rt.tick();
          const zf::Label h1417 = it1416.label;
          const zf::S t1418 = it1416.target;
          const zf::Path hp1530 = zf::Path::one(h1417);
          zf::S s1421;
          {
            zf::Acc acc1425(st);
            for (zf::Arcs it1422(st, t1418); it1422.next();) {
              rt.tick();
              const zf::Label h1423 = it1422.label;
              const zf::S t1424 = it1422.target;
              const zf::Path hp1531 = zf::Path::one(h1423);
              const zf::Path p1532 = zf::Path::cat(hp1530, hp1531);
              zf::S s1427;
              {
                zf::Acc acc1431(st);
                for (zf::Arcs it1428(st, t1424); it1428.next();) {
                  rt.tick();
                  const zf::Label h1429 = it1428.label;
                  const zf::S t1430 = it1428.target;
                  const zf::Path hp1533 = zf::Path::one(h1429);
                  const zf::Path p1534 = zf::Path::cat(p1532, hp1533);
                  zf::S s1433;
                  {
                    zf::Acc acc1437(st);
                    for (zf::Arcs it1434(st, t1430); it1434.next();) {
                      rt.tick();
                      const zf::Label h1435 = it1434.label;
                      const zf::S t1436 = it1434.target;
                      const zf::Path hp1535 = zf::Path::one(h1435);
                      const zf::Path p1536 = zf::Path::cat(p1534, hp1535);
                      zf::S s1439;
                      {
                        zf::Acc acc1443(st);
                        for (zf::Arcs it1440(st, t1436); it1440.next();) {
                          rt.tick();
                          const zf::Label h1441 = it1440.label;
                          const zf::S t1442 = it1440.target;
                          const zf::Path hp1537 = zf::Path::one(h1441);
                          const zf::Path p1538 = zf::Path::cat(p1536, hp1537);
                          zf::S s1445;
                          {
                            zf::Acc acc1449(st);
                            for (zf::Arcs it1446(st, t1442); it1446.next();) {
                              rt.tick();
                              const zf::Label h1447 = it1446.label;
                              const zf::S t1448 = it1446.target;
                              const zf::Path hp1539 = zf::Path::one(h1447);
                              const zf::Path p1540 = zf::Path::cat(p1538, hp1539);
                              zf::S s1451;
                              {
                                zf::Acc acc1455(st);
                                for (zf::Arcs it1452(st, t1448); it1452.next();) {
                                  rt.tick();
                                  const zf::Label h1453 = it1452.label;
                                  const zf::S t1454 = it1452.target;
                                  const zf::Path hp1541 = zf::Path::one(h1453);
                                  const zf::Path p1542 = zf::Path::cat(p1540, hp1541);
                                  zf::S s1457;
                                  {
                                    zf::Acc acc1461(st);
                                    for (zf::Arcs it1458(st, t1454); it1458.next();) {
                                      rt.tick();
                                      const zf::Label h1459 = it1458.label;
                                      const zf::S t1460 = it1458.target;
                                      const zf::Path hp1543 = zf::Path::one(h1459);
                                      const zf::Path p1544 = zf::Path::cat(p1542, hp1543);
                                      const zf::Path p1545 = zf::Path::cat(p1529, p1544);
                                      zf::S s1463;
                                      {
                                        zf::Acc acc1467(st);
                                        for (zf::Arcs it1464(st, t1460); it1464.next();) {
                                          rt.tick();
                                          const zf::Label h1465 = it1464.label;
                                          const zf::S t1466 = it1464.target;
                                          const zf::Path hp1546 = zf::Path::one(h1465);
                                          zf::S s1469;
                                          {
                                            zf::Acc acc1473(st);
                                            for (zf::Arcs it1470(st, t1466); it1470.next();) {
                                              rt.tick();
                                              const zf::Label h1471 = it1470.label;
                                              const zf::S t1472 = it1470.target;
                                              const zf::Path hp1547 = zf::Path::one(h1471);
                                              const zf::Path p1548 = zf::Path::cat(hp1546, hp1547);
                                              zf::S s1475;
                                              {
                                                zf::Acc acc1479(st);
                                                for (zf::Arcs it1476(st, t1472); it1476.next();) {
                                                rt.tick();
                                                const zf::Label h1477 = it1476.label;
                                                const zf::S t1478 = it1476.target;
                                                const zf::Path hp1549 = zf::Path::one(h1477);
                                                const zf::Path p1550 = zf::Path::cat(p1548, hp1549);
                                                zf::S s1481;
                                                {
                                                zf::Acc acc1485(st);
                                                for (zf::Arcs it1482(st, t1478); it1482.next();) {
                                                rt.tick();
                                                const zf::Label h1483 = it1482.label;
                                                const zf::S t1484 = it1482.target;
                                                const zf::Path hp1551 = zf::Path::one(h1483);
                                                const zf::Path p1552 = zf::Path::cat(p1550, hp1551);
                                                zf::S s1487;
                                                {
                                                zf::Acc acc1491(st);
                                                for (zf::Arcs it1488(st, t1484); it1488.next();) {
                                                rt.tick();
                                                const zf::Label h1489 = it1488.label;
                                                const zf::S t1490 = it1488.target;
                                                const zf::Path hp1553 = zf::Path::one(h1489);
                                                const zf::Path p1554 = zf::Path::cat(p1552, hp1553);
                                                zf::S s1493;
                                                {
                                                zf::Acc acc1497(st);
                                                for (zf::Arcs it1494(st, t1490); it1494.next();) {
                                                rt.tick();
                                                const zf::Label h1495 = it1494.label;
                                                const zf::S t1496 = it1494.target;
                                                const zf::Path hp1555 = zf::Path::one(h1495);
                                                const zf::Path p1556 = zf::Path::cat(p1554, hp1555);
                                                zf::S s1499;
                                                {
                                                zf::Acc acc1503(st);
                                                for (zf::Arcs it1500(st, t1496); it1500.next();) {
                                                rt.tick();
                                                const zf::Label h1501 = it1500.label;
                                                const zf::S t1502 = it1500.target;
                                                const zf::Path hp1557 = zf::Path::one(h1501);
                                                const zf::Path p1558 = zf::Path::cat(p1556, hp1557);
                                                zf::S s1505;
                                                {
                                                zf::Acc acc1509(st);
                                                for (zf::Arcs it1506(st, t1502); it1506.next();) {
                                                rt.tick();
                                                const zf::Label h1507 = it1506.label;
                                                const zf::S t1508 = it1506.target;
                                                const zf::Path hp1559 = zf::Path::one(h1507);
                                                const zf::Path p1560 = zf::Path::cat(p1558, hp1559);
                                                const zf::Path p1561 = zf::Path::cat(p1545, p1560);
                                                zf::S s1511;
                                                {
                                                zf::Acc acc1515(st);
                                                for (zf::Arcs it1512(st, t1508); it1512.next();) {
                                                rt.tick();
                                                const zf::Label h1513 = it1512.label;
                                                const zf::S t1514 = it1512.target;
                                                const zf::Path hp1524 = zf::Path::one(h1513);
                                                zf::S s1517;
                                                {
                                                zf::Acc acc1521(st);
                                                for (zf::Arcs it1518(st, t1514); it1518.next();) {
                                                rt.tick();
                                                const zf::Label h1519 = it1518.label;
                                                const zf::S t1520 = it1518.target;
                                                const zf::Path hp1525 = zf::Path::one(h1519);
                                                const zf::Path p1526 = zf::Path::cat(hp1524, hp1525);
                                                const zf::S s1627 = f1566(rt, t1520, p1526, p1561, q1405, q1406, q1407);
                                                const zf::S r1522 = s1627;
                                                acc1521.add(r1522);
                                                }
                                                s1517 = acc1521.done();
                                                }
                                                const zf::S r1516 = s1517;
                                                acc1515.add(r1516);
                                                }
                                                s1511 = acc1515.done();
                                                }
                                                const zf::S r1510 = s1511;
                                                acc1509.add(r1510);
                                                }
                                                s1505 = acc1509.done();
                                                }
                                                const zf::S r1504 = s1505;
                                                acc1503.add(r1504);
                                                }
                                                s1499 = acc1503.done();
                                                }
                                                const zf::S r1498 = s1499;
                                                acc1497.add(r1498);
                                                }
                                                s1493 = acc1497.done();
                                                }
                                                const zf::S r1492 = s1493;
                                                acc1491.add(r1492);
                                                }
                                                s1487 = acc1491.done();
                                                }
                                                const zf::S r1486 = s1487;
                                                acc1485.add(r1486);
                                                }
                                                s1481 = acc1485.done();
                                                }
                                                const zf::S r1480 = s1481;
                                                acc1479.add(r1480);
                                                }
                                                s1475 = acc1479.done();
                                              }
                                              const zf::S r1474 = s1475;
                                              acc1473.add(r1474);
                                            }
                                            s1469 = acc1473.done();
                                          }
                                          const zf::S r1468 = s1469;
                                          acc1467.add(r1468);
                                        }
                                        s1463 = acc1467.done();
                                      }
                                      const zf::S r1462 = s1463;
                                      acc1461.add(r1462);
                                    }
                                    s1457 = acc1461.done();
                                  }
                                  const zf::S r1456 = s1457;
                                  acc1455.add(r1456);
                                }
                                s1451 = acc1455.done();
                              }
                              const zf::S r1450 = s1451;
                              acc1449.add(r1450);
                            }
                            s1445 = acc1449.done();
                          }
                          const zf::S r1444 = s1445;
                          acc1443.add(r1444);
                        }
                        s1439 = acc1443.done();
                      }
                      const zf::S r1438 = s1439;
                      acc1437.add(r1438);
                    }
                    s1433 = acc1437.done();
                  }
                  const zf::S r1432 = s1433;
                  acc1431.add(r1432);
                }
                s1427 = acc1431.done();
              }
              const zf::S r1426 = s1427;
              acc1425.add(r1426);
            }
            s1421 = acc1425.done();
          }
          const zf::S r1420 = s1421;
          acc1419.add(r1420);
        }
        s1415 = acc1419.done();
      }
      const zf::S r1414 = s1415;
      acc1413.add(r1414);
    }
    s1409 = acc1413.done();
  }
  return s1409;
}
static zf::S f1246(zf::Rt& rt, zf::S q1204, const zf::Path& q1212, const zf::Path& q1244, zf::S q1245) {
  zf::Store& st = rt.st;
  zf::S s1247;
  {
    zf::Acc acc1251(st);
    for (zf::Arcs it1248(st, q1204); it1248.next();) {
      rt.tick();
      const zf::Label h1249 = it1248.label;
      const zf::S t1250 = it1248.target;
      const zf::Path hp1376 = zf::Path::one(h1249);
      const zf::Path p1377 = zf::Path::cat(q1212, hp1376);
      zf::S s1253;
      {
        zf::Acc acc1257(st);
        for (zf::Arcs it1254(st, t1250); it1254.next();) {
          rt.tick();
          const zf::Label h1255 = it1254.label;
          const zf::S t1256 = it1254.target;
          const zf::Path hp1378 = zf::Path::one(h1255);
          const zf::Path p1379 = zf::Path::cat(p1377, hp1378);
          zf::S s1259;
          {
            zf::Acc acc1263(st);
            for (zf::Arcs it1260(st, t1256); it1260.next();) {
              rt.tick();
              const zf::Label h1261 = it1260.label;
              const zf::S t1262 = it1260.target;
              const zf::Path hp1380 = zf::Path::one(h1261);
              const zf::Path p1381 = zf::Path::cat(p1379, hp1380);
              zf::S s1265;
              {
                zf::Acc acc1269(st);
                for (zf::Arcs it1266(st, t1262); it1266.next();) {
                  rt.tick();
                  const zf::Label h1267 = it1266.label;
                  const zf::S t1268 = it1266.target;
                  const zf::Path hp1382 = zf::Path::one(h1267);
                  const zf::Path p1383 = zf::Path::cat(p1381, hp1382);
                  const zf::Path p1384 = zf::Path::cat(q1244, p1383);
                  zf::S s1271;
                  {
                    zf::Acc acc1275(st);
                    for (zf::Arcs it1272(st, t1268); it1272.next();) {
                      rt.tick();
                      const zf::Label h1273 = it1272.label;
                      const zf::S t1274 = it1272.target;
                      const zf::Path hp1385 = zf::Path::one(h1273);
                      zf::S s1277;
                      {
                        zf::Acc acc1281(st);
                        for (zf::Arcs it1278(st, t1274); it1278.next();) {
                          rt.tick();
                          const zf::Label h1279 = it1278.label;
                          const zf::S t1280 = it1278.target;
                          const zf::Path hp1386 = zf::Path::one(h1279);
                          const zf::Path p1387 = zf::Path::cat(hp1385, hp1386);
                          zf::S s1283;
                          {
                            zf::Acc acc1287(st);
                            for (zf::Arcs it1284(st, t1280); it1284.next();) {
                              rt.tick();
                              const zf::Label h1285 = it1284.label;
                              const zf::S t1286 = it1284.target;
                              const zf::Path hp1388 = zf::Path::one(h1285);
                              const zf::Path p1389 = zf::Path::cat(p1387, hp1388);
                              zf::S s1289;
                              {
                                zf::Acc acc1293(st);
                                for (zf::Arcs it1290(st, t1286); it1290.next();) {
                                  rt.tick();
                                  const zf::Label h1291 = it1290.label;
                                  const zf::S t1292 = it1290.target;
                                  const zf::Path hp1390 = zf::Path::one(h1291);
                                  const zf::Path p1391 = zf::Path::cat(p1389, hp1390);
                                  zf::S s1295;
                                  {
                                    zf::Acc acc1299(st);
                                    for (zf::Arcs it1296(st, t1292); it1296.next();) {
                                      rt.tick();
                                      const zf::Label h1297 = it1296.label;
                                      const zf::S t1298 = it1296.target;
                                      const zf::Path hp1392 = zf::Path::one(h1297);
                                      const zf::Path p1393 = zf::Path::cat(p1391, hp1392);
                                      zf::S s1301;
                                      {
                                        zf::Acc acc1305(st);
                                        for (zf::Arcs it1302(st, t1298); it1302.next();) {
                                          rt.tick();
                                          const zf::Label h1303 = it1302.label;
                                          const zf::S t1304 = it1302.target;
                                          const zf::Path hp1394 = zf::Path::one(h1303);
                                          const zf::Path p1395 = zf::Path::cat(p1393, hp1394);
                                          zf::S s1307;
                                          {
                                            zf::Acc acc1311(st);
                                            for (zf::Arcs it1308(st, t1304); it1308.next();) {
                                              rt.tick();
                                              const zf::Label h1309 = it1308.label;
                                              const zf::S t1310 = it1308.target;
                                              const zf::Path hp1396 = zf::Path::one(h1309);
                                              const zf::Path p1397 = zf::Path::cat(p1395, hp1396);
                                              zf::S s1313;
                                              {
                                                zf::Acc acc1317(st);
                                                for (zf::Arcs it1314(st, t1310); it1314.next();) {
                                                rt.tick();
                                                const zf::Label h1315 = it1314.label;
                                                const zf::S t1316 = it1314.target;
                                                const zf::Path hp1398 = zf::Path::one(h1315);
                                                const zf::Path p1399 = zf::Path::cat(p1397, hp1398);
                                                const zf::Path p1400 = zf::Path::cat(p1384, p1399);
                                                const zf::S s1401 = st.unwrap(L0, p1400);
                                                const zf::S s1402 = st.unwrap(L1, p1400);
                                                const zf::S s1403 = st.unwrap(L2, p1400);
                                                const zf::S s1404 = zf::mat(st, zf::union_of({s1401, s1402, s1403}));
                                                zf::S s1319;
                                                {
                                                zf::Acc acc1323(st);
                                                for (zf::Arcs it1320(st, t1316); it1320.next();) {
                                                rt.tick();
                                                const zf::Label h1321 = it1320.label;
                                                const zf::S t1322 = it1320.target;
                                                const zf::Path hp1362 = zf::Path::one(h1321);
                                                zf::S s1325;
                                                {
                                                zf::Acc acc1329(st);
                                                for (zf::Arcs it1326(st, t1322); it1326.next();) {
                                                rt.tick();
                                                const zf::Label h1327 = it1326.label;
                                                const zf::S t1328 = it1326.target;
                                                const zf::Path hp1363 = zf::Path::one(h1327);
                                                const zf::Path p1364 = zf::Path::cat(hp1362, hp1363);
                                                zf::S s1331;
                                                {
                                                zf::Acc acc1335(st);
                                                for (zf::Arcs it1332(st, t1328); it1332.next();) {
                                                rt.tick();
                                                const zf::Label h1333 = it1332.label;
                                                const zf::S t1334 = it1332.target;
                                                const zf::Path hp1365 = zf::Path::one(h1333);
                                                const zf::Path p1366 = zf::Path::cat(p1364, hp1365);
                                                zf::S s1337;
                                                {
                                                zf::Acc acc1341(st);
                                                for (zf::Arcs it1338(st, t1334); it1338.next();) {
                                                rt.tick();
                                                const zf::Label h1339 = it1338.label;
                                                const zf::S t1340 = it1338.target;
                                                const zf::Path hp1367 = zf::Path::one(h1339);
                                                const zf::Path p1368 = zf::Path::cat(p1366, hp1367);
                                                zf::S s1343;
                                                {
                                                zf::Acc acc1347(st);
                                                for (zf::Arcs it1344(st, t1340); it1344.next();) {
                                                rt.tick();
                                                const zf::Label h1345 = it1344.label;
                                                const zf::S t1346 = it1344.target;
                                                const zf::Path hp1369 = zf::Path::one(h1345);
                                                const zf::Path p1370 = zf::Path::cat(p1368, hp1369);
                                                zf::S s1349;
                                                {
                                                zf::Acc acc1353(st);
                                                for (zf::Arcs it1350(st, t1346); it1350.next();) {
                                                rt.tick();
                                                const zf::Label h1351 = it1350.label;
                                                const zf::S t1352 = it1350.target;
                                                const zf::Path hp1371 = zf::Path::one(h1351);
                                                const zf::Path p1372 = zf::Path::cat(p1370, hp1371);
                                                zf::S s1355;
                                                {
                                                zf::Acc acc1359(st);
                                                for (zf::Arcs it1356(st, t1352); it1356.next();) {
                                                rt.tick();
                                                const zf::Label h1357 = it1356.label;
                                                const zf::S t1358 = it1356.target;
                                                const zf::Path hp1373 = zf::Path::one(h1357);
                                                const zf::Path p1374 = zf::Path::cat(p1372, hp1373);
                                                const zf::S s1628 = f1408(rt, t1358, p1374, s1404, p1400, q1245);
                                                const zf::S r1360 = s1628;
                                                acc1359.add(r1360);
                                                }
                                                s1355 = acc1359.done();
                                                }
                                                const zf::S r1354 = s1355;
                                                acc1353.add(r1354);
                                                }
                                                s1349 = acc1353.done();
                                                }
                                                const zf::S r1348 = s1349;
                                                acc1347.add(r1348);
                                                }
                                                s1343 = acc1347.done();
                                                }
                                                const zf::S r1342 = s1343;
                                                acc1341.add(r1342);
                                                }
                                                s1337 = acc1341.done();
                                                }
                                                const zf::S r1336 = s1337;
                                                acc1335.add(r1336);
                                                }
                                                s1331 = acc1335.done();
                                                }
                                                const zf::S r1330 = s1331;
                                                acc1329.add(r1330);
                                                }
                                                s1325 = acc1329.done();
                                                }
                                                const zf::S r1324 = s1325;
                                                acc1323.add(r1324);
                                                }
                                                s1319 = acc1323.done();
                                                }
                                                const zf::S r1318 = s1319;
                                                acc1317.add(r1318);
                                                }
                                                s1313 = acc1317.done();
                                              }
                                              const zf::S r1312 = s1313;
                                              acc1311.add(r1312);
                                            }
                                            s1307 = acc1311.done();
                                          }
                                          const zf::S r1306 = s1307;
                                          acc1305.add(r1306);
                                        }
                                        s1301 = acc1305.done();
                                      }
                                      const zf::S r1300 = s1301;
                                      acc1299.add(r1300);
                                    }
                                    s1295 = acc1299.done();
                                  }
                                  const zf::S r1294 = s1295;
                                  acc1293.add(r1294);
                                }
                                s1289 = acc1293.done();
                              }
                              const zf::S r1288 = s1289;
                              acc1287.add(r1288);
                            }
                            s1283 = acc1287.done();
                          }
                          const zf::S r1282 = s1283;
                          acc1281.add(r1282);
                        }
                        s1277 = acc1281.done();
                      }
                      const zf::S r1276 = s1277;
                      acc1275.add(r1276);
                    }
                    s1271 = acc1275.done();
                  }
                  const zf::S r1270 = s1271;
                  acc1269.add(r1270);
                }
                s1265 = acc1269.done();
              }
              const zf::S r1264 = s1265;
              acc1263.add(r1264);
            }
            s1259 = acc1263.done();
          }
          const zf::S r1258 = s1259;
          acc1257.add(r1258);
        }
        s1253 = acc1257.done();
      }
      const zf::S r1252 = s1253;
      acc1251.add(r1252);
    }
    s1247 = acc1251.done();
  }
  return s1247;
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 6);
  L1 = rt.st.lit(L1d, L1e, 7);
  L2 = rt.st.lit(L2d, L2e, 6);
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
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp131 = zf::Path::one(h4);
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp132 = zf::Path::one(h10);
          const zf::Path p133 = zf::Path::cat(hp131, hp132);
          zf::S s14;
          {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp134 = zf::Path::one(h16);
              const zf::Path p135 = zf::Path::cat(p133, hp134);
              zf::S s20;
              {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::Path hp136 = zf::Path::one(h22);
                  const zf::Path p137 = zf::Path::cat(p135, hp136);
                  zf::S s26;
                  {
                    zf::Acc acc30(st);
                    for (zf::Arcs it27(st, t23); it27.next();) {
                      rt.tick();
                      const zf::Label h28 = it27.label;
                      const zf::S t29 = it27.target;
                      const zf::Path hp138 = zf::Path::one(h28);
                      const zf::Path p139 = zf::Path::cat(p137, hp138);
                      zf::S s32;
                      {
                        zf::Acc acc36(st);
                        for (zf::Arcs it33(st, t29); it33.next();) {
                          rt.tick();
                          const zf::Label h34 = it33.label;
                          const zf::S t35 = it33.target;
                          const zf::Path hp140 = zf::Path::one(h34);
                          const zf::Path p141 = zf::Path::cat(p139, hp140);
                          zf::S s38;
                          {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t35); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              const zf::Path hp142 = zf::Path::one(h40);
                              const zf::Path p143 = zf::Path::cat(p141, hp142);
                              zf::S s44;
                              {
                                zf::Acc acc48(st);
                                for (zf::Arcs it45(st, t41); it45.next();) {
                                  rt.tick();
                                  const zf::Label h46 = it45.label;
                                  const zf::S t47 = it45.target;
                                  const zf::Path hp144 = zf::Path::one(h46);
                                  const zf::Path p145 = zf::Path::cat(p143, hp144);
                                  zf::S s50;
                                  {
                                    zf::Acc acc54(st);
                                    for (zf::Arcs it51(st, t47); it51.next();) {
                                      rt.tick();
                                      const zf::Label h52 = it51.label;
                                      const zf::S t53 = it51.target;
                                      const zf::Path hp146 = zf::Path::one(h52);
                                      zf::S s56;
                                      {
                                        zf::Acc acc60(st);
                                        for (zf::Arcs it57(st, t53); it57.next();) {
                                          rt.tick();
                                          const zf::Label h58 = it57.label;
                                          const zf::S t59 = it57.target;
                                          const zf::Path hp147 = zf::Path::one(h58);
                                          const zf::Path p148 = zf::Path::cat(hp146, hp147);
                                          zf::S s62;
                                          {
                                            zf::Acc acc66(st);
                                            for (zf::Arcs it63(st, t59); it63.next();) {
                                              rt.tick();
                                              const zf::Label h64 = it63.label;
                                              const zf::S t65 = it63.target;
                                              const zf::Path hp149 = zf::Path::one(h64);
                                              const zf::Path p150 = zf::Path::cat(p148, hp149);
                                              zf::S s68;
                                              {
                                                zf::Acc acc72(st);
                                                for (zf::Arcs it69(st, t65); it69.next();) {
                                                rt.tick();
                                                const zf::Label h70 = it69.label;
                                                const zf::S t71 = it69.target;
                                                const zf::Path hp151 = zf::Path::one(h70);
                                                const zf::Path p152 = zf::Path::cat(p150, hp151);
                                                zf::S s74;
                                                {
                                                zf::Acc acc78(st);
                                                for (zf::Arcs it75(st, t71); it75.next();) {
                                                rt.tick();
                                                const zf::Label h76 = it75.label;
                                                const zf::S t77 = it75.target;
                                                const zf::Path hp153 = zf::Path::one(h76);
                                                const zf::Path p154 = zf::Path::cat(p152, hp153);
                                                zf::S s80;
                                                {
                                                zf::Acc acc84(st);
                                                for (zf::Arcs it81(st, t77); it81.next();) {
                                                rt.tick();
                                                const zf::Label h82 = it81.label;
                                                const zf::S t83 = it81.target;
                                                const zf::Path hp155 = zf::Path::one(h82);
                                                const zf::Path p156 = zf::Path::cat(p154, hp155);
                                                zf::S s86;
                                                {
                                                zf::Acc acc90(st);
                                                for (zf::Arcs it87(st, t83); it87.next();) {
                                                rt.tick();
                                                const zf::Label h88 = it87.label;
                                                const zf::S t89 = it87.target;
                                                const zf::Path hp157 = zf::Path::one(h88);
                                                const zf::Path p158 = zf::Path::cat(p156, hp157);
                                                zf::S s92;
                                                {
                                                zf::Acc acc96(st);
                                                for (zf::Arcs it93(st, t89); it93.next();) {
                                                rt.tick();
                                                const zf::Label h94 = it93.label;
                                                const zf::S t95 = it93.target;
                                                const zf::Path hp159 = zf::Path::one(h94);
                                                const zf::Path p160 = zf::Path::cat(p158, hp159);
                                                const zf::Path p161 = zf::Path::cat(p145, p160);
                                                zf::S s98;
                                                {
                                                zf::Acc acc102(st);
                                                for (zf::Arcs it99(st, t95); it99.next();) {
                                                rt.tick();
                                                const zf::Label h100 = it99.label;
                                                const zf::S t101 = it99.target;
                                                const zf::Path hp123 = zf::Path::one(h100);
                                                zf::S s104;
                                                {
                                                zf::Acc acc108(st);
                                                for (zf::Arcs it105(st, t101); it105.next();) {
                                                rt.tick();
                                                const zf::Label h106 = it105.label;
                                                const zf::S t107 = it105.target;
                                                const zf::Path hp124 = zf::Path::one(h106);
                                                const zf::Path p125 = zf::Path::cat(hp123, hp124);
                                                zf::S s110;
                                                {
                                                zf::Acc acc114(st);
                                                for (zf::Arcs it111(st, t107); it111.next();) {
                                                rt.tick();
                                                const zf::Label h112 = it111.label;
                                                const zf::S t113 = it111.target;
                                                const zf::Path hp126 = zf::Path::one(h112);
                                                const zf::Path p127 = zf::Path::cat(p125, hp126);
                                                zf::S s116;
                                                {
                                                zf::Acc acc120(st);
                                                for (zf::Arcs it117(st, t113); it117.next();) {
                                                rt.tick();
                                                const zf::Label h118 = it117.label;
                                                const zf::S t119 = it117.target;
                                                const zf::Path hp128 = zf::Path::one(h118);
                                                const zf::Path p129 = zf::Path::cat(p127, hp128);
                                                const zf::S s547 = f164(rt, t119, p129, p161, s2);
                                                const zf::S r121 = s547;
                                                acc120.add(r121);
                                                }
                                                s116 = acc120.done();
                                                }
                                                const zf::S r115 = s116;
                                                acc114.add(r115);
                                                }
                                                s110 = acc114.done();
                                                }
                                                const zf::S r109 = s110;
                                                acc108.add(r109);
                                                }
                                                s104 = acc108.done();
                                                }
                                                const zf::S r103 = s104;
                                                acc102.add(r103);
                                                }
                                                s98 = acc102.done();
                                                }
                                                const zf::S r97 = s98;
                                                acc96.add(r97);
                                                }
                                                s92 = acc96.done();
                                                }
                                                const zf::S r91 = s92;
                                                acc90.add(r91);
                                                }
                                                s86 = acc90.done();
                                                }
                                                const zf::S r85 = s86;
                                                acc84.add(r85);
                                                }
                                                s80 = acc84.done();
                                                }
                                                const zf::S r79 = s80;
                                                acc78.add(r79);
                                                }
                                                s74 = acc78.done();
                                                }
                                                const zf::S r73 = s74;
                                                acc72.add(r73);
                                                }
                                                s68 = acc72.done();
                                              }
                                              const zf::S r67 = s68;
                                              acc66.add(r67);
                                            }
                                            s62 = acc66.done();
                                          }
                                          const zf::S r61 = s62;
                                          acc60.add(r61);
                                        }
                                        s56 = acc60.done();
                                      }
                                      const zf::S r55 = s56;
                                      acc54.add(r55);
                                    }
                                    s50 = acc54.done();
                                  }
                                  const zf::S r49 = s50;
                                  acc48.add(r49);
                                }
                                s44 = acc48.done();
                              }
                              const zf::S r43 = s44;
                              acc42.add(r43);
                            }
                            s38 = acc42.done();
                          }
                          const zf::S r37 = s38;
                          acc36.add(r37);
                        }
                        s32 = acc36.done();
                      }
                      const zf::S r31 = s32;
                      acc30.add(r31);
                    }
                    s26 = acc30.done();
                  }
                  const zf::S r25 = s26;
                  acc24.add(r25);
                }
                s20 = acc24.done();
              }
              const zf::S r19 = s20;
              acc18.add(r19);
            }
            s14 = acc18.done();
          }
          const zf::S r13 = s14;
          acc12.add(r13);
        }
        s8 = acc12.done();
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s1 = acc6.done();
  }
  zf::S s549;
  {
    zf::Acc acc553(st);
    for (zf::Arcs it550(st, s2); it550.next();) {
      rt.tick();
      const zf::Label h551 = it550.label;
      const zf::S t552 = it550.target;
      const zf::Path hp678 = zf::Path::one(h551);
      zf::S s555;
      {
        zf::Acc acc559(st);
        for (zf::Arcs it556(st, t552); it556.next();) {
          rt.tick();
          const zf::Label h557 = it556.label;
          const zf::S t558 = it556.target;
          const zf::Path hp679 = zf::Path::one(h557);
          const zf::Path p680 = zf::Path::cat(hp678, hp679);
          zf::S s561;
          {
            zf::Acc acc565(st);
            for (zf::Arcs it562(st, t558); it562.next();) {
              rt.tick();
              const zf::Label h563 = it562.label;
              const zf::S t564 = it562.target;
              const zf::Path hp681 = zf::Path::one(h563);
              const zf::Path p682 = zf::Path::cat(p680, hp681);
              zf::S s567;
              {
                zf::Acc acc571(st);
                for (zf::Arcs it568(st, t564); it568.next();) {
                  rt.tick();
                  const zf::Label h569 = it568.label;
                  const zf::S t570 = it568.target;
                  const zf::Path hp683 = zf::Path::one(h569);
                  const zf::Path p684 = zf::Path::cat(p682, hp683);
                  zf::S s573;
                  {
                    zf::Acc acc577(st);
                    for (zf::Arcs it574(st, t570); it574.next();) {
                      rt.tick();
                      const zf::Label h575 = it574.label;
                      const zf::S t576 = it574.target;
                      const zf::Path hp685 = zf::Path::one(h575);
                      const zf::Path p686 = zf::Path::cat(p684, hp685);
                      zf::S s579;
                      {
                        zf::Acc acc583(st);
                        for (zf::Arcs it580(st, t576); it580.next();) {
                          rt.tick();
                          const zf::Label h581 = it580.label;
                          const zf::S t582 = it580.target;
                          const zf::Path hp687 = zf::Path::one(h581);
                          const zf::Path p688 = zf::Path::cat(p686, hp687);
                          zf::S s585;
                          {
                            zf::Acc acc589(st);
                            for (zf::Arcs it586(st, t582); it586.next();) {
                              rt.tick();
                              const zf::Label h587 = it586.label;
                              const zf::S t588 = it586.target;
                              const zf::Path hp689 = zf::Path::one(h587);
                              const zf::Path p690 = zf::Path::cat(p688, hp689);
                              zf::S s591;
                              {
                                zf::Acc acc595(st);
                                for (zf::Arcs it592(st, t588); it592.next();) {
                                  rt.tick();
                                  const zf::Label h593 = it592.label;
                                  const zf::S t594 = it592.target;
                                  const zf::Path hp691 = zf::Path::one(h593);
                                  const zf::Path p692 = zf::Path::cat(p690, hp691);
                                  zf::S s597;
                                  {
                                    zf::Acc acc601(st);
                                    for (zf::Arcs it598(st, t594); it598.next();) {
                                      rt.tick();
                                      const zf::Label h599 = it598.label;
                                      const zf::S t600 = it598.target;
                                      const zf::Path hp693 = zf::Path::one(h599);
                                      zf::S s603;
                                      {
                                        zf::Acc acc607(st);
                                        for (zf::Arcs it604(st, t600); it604.next();) {
                                          rt.tick();
                                          const zf::Label h605 = it604.label;
                                          const zf::S t606 = it604.target;
                                          const zf::Path hp694 = zf::Path::one(h605);
                                          const zf::Path p695 = zf::Path::cat(hp693, hp694);
                                          zf::S s609;
                                          {
                                            zf::Acc acc613(st);
                                            for (zf::Arcs it610(st, t606); it610.next();) {
                                              rt.tick();
                                              const zf::Label h611 = it610.label;
                                              const zf::S t612 = it610.target;
                                              const zf::Path hp696 = zf::Path::one(h611);
                                              const zf::Path p697 = zf::Path::cat(p695, hp696);
                                              zf::S s615;
                                              {
                                                zf::Acc acc619(st);
                                                for (zf::Arcs it616(st, t612); it616.next();) {
                                                rt.tick();
                                                const zf::Label h617 = it616.label;
                                                const zf::S t618 = it616.target;
                                                const zf::Path hp698 = zf::Path::one(h617);
                                                const zf::Path p699 = zf::Path::cat(p697, hp698);
                                                zf::S s621;
                                                {
                                                zf::Acc acc625(st);
                                                for (zf::Arcs it622(st, t618); it622.next();) {
                                                rt.tick();
                                                const zf::Label h623 = it622.label;
                                                const zf::S t624 = it622.target;
                                                const zf::Path hp700 = zf::Path::one(h623);
                                                const zf::Path p701 = zf::Path::cat(p699, hp700);
                                                zf::S s627;
                                                {
                                                zf::Acc acc631(st);
                                                for (zf::Arcs it628(st, t624); it628.next();) {
                                                rt.tick();
                                                const zf::Label h629 = it628.label;
                                                const zf::S t630 = it628.target;
                                                const zf::Path hp702 = zf::Path::one(h629);
                                                const zf::Path p703 = zf::Path::cat(p701, hp702);
                                                zf::S s633;
                                                {
                                                zf::Acc acc637(st);
                                                for (zf::Arcs it634(st, t630); it634.next();) {
                                                rt.tick();
                                                const zf::Label h635 = it634.label;
                                                const zf::S t636 = it634.target;
                                                const zf::Path hp704 = zf::Path::one(h635);
                                                const zf::Path p705 = zf::Path::cat(p703, hp704);
                                                zf::S s639;
                                                {
                                                zf::Acc acc643(st);
                                                for (zf::Arcs it640(st, t636); it640.next();) {
                                                rt.tick();
                                                const zf::Label h641 = it640.label;
                                                const zf::S t642 = it640.target;
                                                const zf::Path hp706 = zf::Path::one(h641);
                                                const zf::Path p707 = zf::Path::cat(p705, hp706);
                                                const zf::Path p708 = zf::Path::cat(p692, p707);
                                                zf::S s645;
                                                {
                                                zf::Acc acc649(st);
                                                for (zf::Arcs it646(st, t642); it646.next();) {
                                                rt.tick();
                                                const zf::Label h647 = it646.label;
                                                const zf::S t648 = it646.target;
                                                const zf::Path hp670 = zf::Path::one(h647);
                                                zf::S s651;
                                                {
                                                zf::Acc acc655(st);
                                                for (zf::Arcs it652(st, t648); it652.next();) {
                                                rt.tick();
                                                const zf::Label h653 = it652.label;
                                                const zf::S t654 = it652.target;
                                                const zf::Path hp671 = zf::Path::one(h653);
                                                const zf::Path p672 = zf::Path::cat(hp670, hp671);
                                                zf::S s657;
                                                {
                                                zf::Acc acc661(st);
                                                for (zf::Arcs it658(st, t654); it658.next();) {
                                                rt.tick();
                                                const zf::Label h659 = it658.label;
                                                const zf::S t660 = it658.target;
                                                const zf::Path hp673 = zf::Path::one(h659);
                                                const zf::Path p674 = zf::Path::cat(p672, hp673);
                                                zf::S s663;
                                                {
                                                zf::Acc acc667(st);
                                                for (zf::Arcs it664(st, t660); it664.next();) {
                                                rt.tick();
                                                const zf::Label h665 = it664.label;
                                                const zf::S t666 = it664.target;
                                                const zf::Path hp675 = zf::Path::one(h665);
                                                const zf::Path p676 = zf::Path::cat(p674, hp675);
                                                const zf::S s1084 = f710(rt, t666, p676, p708);
                                                const zf::S r668 = s1084;
                                                acc667.add(r668);
                                                }
                                                s663 = acc667.done();
                                                }
                                                const zf::S r662 = s663;
                                                acc661.add(r662);
                                                }
                                                s657 = acc661.done();
                                                }
                                                const zf::S r656 = s657;
                                                acc655.add(r656);
                                                }
                                                s651 = acc655.done();
                                                }
                                                const zf::S r650 = s651;
                                                acc649.add(r650);
                                                }
                                                s645 = acc649.done();
                                                }
                                                const zf::S r644 = s645;
                                                acc643.add(r644);
                                                }
                                                s639 = acc643.done();
                                                }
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
                                                const zf::S r626 = s627;
                                                acc625.add(r626);
                                                }
                                                s621 = acc625.done();
                                                }
                                                const zf::S r620 = s621;
                                                acc619.add(r620);
                                                }
                                                s615 = acc619.done();
                                              }
                                              const zf::S r614 = s615;
                                              acc613.add(r614);
                                            }
                                            s609 = acc613.done();
                                          }
                                          const zf::S r608 = s609;
                                          acc607.add(r608);
                                        }
                                        s603 = acc607.done();
                                      }
                                      const zf::S r602 = s603;
                                      acc601.add(r602);
                                    }
                                    s597 = acc601.done();
                                  }
                                  const zf::S r596 = s597;
                                  acc595.add(r596);
                                }
                                s591 = acc595.done();
                              }
                              const zf::S r590 = s591;
                              acc589.add(r590);
                            }
                            s585 = acc589.done();
                          }
                          const zf::S r584 = s585;
                          acc583.add(r584);
                        }
                        s579 = acc583.done();
                      }
                      const zf::S r578 = s579;
                      acc577.add(r578);
                    }
                    s573 = acc577.done();
                  }
                  const zf::S r572 = s573;
                  acc571.add(r572);
                }
                s567 = acc571.done();
              }
              const zf::S r566 = s567;
              acc565.add(r566);
            }
            s561 = acc565.done();
          }
          const zf::S r560 = s561;
          acc559.add(r560);
        }
        s555 = acc559.done();
      }
      const zf::S r554 = s555;
      acc553.add(r554);
    }
    s549 = acc553.done();
  }
  zf::S s548;
  {
    zf::Acc acc1088(st);
    for (zf::Arcs it1085(st, s549); it1085.next();) {
      rt.tick();
      const zf::Label h1086 = it1085.label;
      const zf::S t1087 = it1085.target;
      const zf::Path hp1213 = zf::Path::one(h1086);
      zf::S s1090;
      {
        zf::Acc acc1094(st);
        for (zf::Arcs it1091(st, t1087); it1091.next();) {
          rt.tick();
          const zf::Label h1092 = it1091.label;
          const zf::S t1093 = it1091.target;
          const zf::Path hp1214 = zf::Path::one(h1092);
          const zf::Path p1215 = zf::Path::cat(hp1213, hp1214);
          zf::S s1096;
          {
            zf::Acc acc1100(st);
            for (zf::Arcs it1097(st, t1093); it1097.next();) {
              rt.tick();
              const zf::Label h1098 = it1097.label;
              const zf::S t1099 = it1097.target;
              const zf::Path hp1216 = zf::Path::one(h1098);
              const zf::Path p1217 = zf::Path::cat(p1215, hp1216);
              zf::S s1102;
              {
                zf::Acc acc1106(st);
                for (zf::Arcs it1103(st, t1099); it1103.next();) {
                  rt.tick();
                  const zf::Label h1104 = it1103.label;
                  const zf::S t1105 = it1103.target;
                  const zf::Path hp1218 = zf::Path::one(h1104);
                  const zf::Path p1219 = zf::Path::cat(p1217, hp1218);
                  zf::S s1108;
                  {
                    zf::Acc acc1112(st);
                    for (zf::Arcs it1109(st, t1105); it1109.next();) {
                      rt.tick();
                      const zf::Label h1110 = it1109.label;
                      const zf::S t1111 = it1109.target;
                      const zf::Path hp1220 = zf::Path::one(h1110);
                      const zf::Path p1221 = zf::Path::cat(p1219, hp1220);
                      zf::S s1114;
                      {
                        zf::Acc acc1118(st);
                        for (zf::Arcs it1115(st, t1111); it1115.next();) {
                          rt.tick();
                          const zf::Label h1116 = it1115.label;
                          const zf::S t1117 = it1115.target;
                          const zf::Path hp1222 = zf::Path::one(h1116);
                          const zf::Path p1223 = zf::Path::cat(p1221, hp1222);
                          zf::S s1120;
                          {
                            zf::Acc acc1124(st);
                            for (zf::Arcs it1121(st, t1117); it1121.next();) {
                              rt.tick();
                              const zf::Label h1122 = it1121.label;
                              const zf::S t1123 = it1121.target;
                              const zf::Path hp1224 = zf::Path::one(h1122);
                              const zf::Path p1225 = zf::Path::cat(p1223, hp1224);
                              zf::S s1126;
                              {
                                zf::Acc acc1130(st);
                                for (zf::Arcs it1127(st, t1123); it1127.next();) {
                                  rt.tick();
                                  const zf::Label h1128 = it1127.label;
                                  const zf::S t1129 = it1127.target;
                                  const zf::Path hp1226 = zf::Path::one(h1128);
                                  const zf::Path p1227 = zf::Path::cat(p1225, hp1226);
                                  zf::S s1132;
                                  {
                                    zf::Acc acc1136(st);
                                    for (zf::Arcs it1133(st, t1129); it1133.next();) {
                                      rt.tick();
                                      const zf::Label h1134 = it1133.label;
                                      const zf::S t1135 = it1133.target;
                                      const zf::Path hp1228 = zf::Path::one(h1134);
                                      zf::S s1138;
                                      {
                                        zf::Acc acc1142(st);
                                        for (zf::Arcs it1139(st, t1135); it1139.next();) {
                                          rt.tick();
                                          const zf::Label h1140 = it1139.label;
                                          const zf::S t1141 = it1139.target;
                                          const zf::Path hp1229 = zf::Path::one(h1140);
                                          const zf::Path p1230 = zf::Path::cat(hp1228, hp1229);
                                          zf::S s1144;
                                          {
                                            zf::Acc acc1148(st);
                                            for (zf::Arcs it1145(st, t1141); it1145.next();) {
                                              rt.tick();
                                              const zf::Label h1146 = it1145.label;
                                              const zf::S t1147 = it1145.target;
                                              const zf::Path hp1231 = zf::Path::one(h1146);
                                              const zf::Path p1232 = zf::Path::cat(p1230, hp1231);
                                              zf::S s1150;
                                              {
                                                zf::Acc acc1154(st);
                                                for (zf::Arcs it1151(st, t1147); it1151.next();) {
                                                rt.tick();
                                                const zf::Label h1152 = it1151.label;
                                                const zf::S t1153 = it1151.target;
                                                const zf::Path hp1233 = zf::Path::one(h1152);
                                                const zf::Path p1234 = zf::Path::cat(p1232, hp1233);
                                                zf::S s1156;
                                                {
                                                zf::Acc acc1160(st);
                                                for (zf::Arcs it1157(st, t1153); it1157.next();) {
                                                rt.tick();
                                                const zf::Label h1158 = it1157.label;
                                                const zf::S t1159 = it1157.target;
                                                const zf::Path hp1235 = zf::Path::one(h1158);
                                                const zf::Path p1236 = zf::Path::cat(p1234, hp1235);
                                                zf::S s1162;
                                                {
                                                zf::Acc acc1166(st);
                                                for (zf::Arcs it1163(st, t1159); it1163.next();) {
                                                rt.tick();
                                                const zf::Label h1164 = it1163.label;
                                                const zf::S t1165 = it1163.target;
                                                const zf::Path hp1237 = zf::Path::one(h1164);
                                                const zf::Path p1238 = zf::Path::cat(p1236, hp1237);
                                                zf::S s1168;
                                                {
                                                zf::Acc acc1172(st);
                                                for (zf::Arcs it1169(st, t1165); it1169.next();) {
                                                rt.tick();
                                                const zf::Label h1170 = it1169.label;
                                                const zf::S t1171 = it1169.target;
                                                const zf::Path hp1239 = zf::Path::one(h1170);
                                                const zf::Path p1240 = zf::Path::cat(p1238, hp1239);
                                                zf::S s1174;
                                                {
                                                zf::Acc acc1178(st);
                                                for (zf::Arcs it1175(st, t1171); it1175.next();) {
                                                rt.tick();
                                                const zf::Label h1176 = it1175.label;
                                                const zf::S t1177 = it1175.target;
                                                const zf::Path hp1241 = zf::Path::one(h1176);
                                                const zf::Path p1242 = zf::Path::cat(p1240, hp1241);
                                                const zf::Path p1243 = zf::Path::cat(p1227, p1242);
                                                zf::S s1180;
                                                {
                                                zf::Acc acc1184(st);
                                                for (zf::Arcs it1181(st, t1177); it1181.next();) {
                                                rt.tick();
                                                const zf::Label h1182 = it1181.label;
                                                const zf::S t1183 = it1181.target;
                                                const zf::Path hp1205 = zf::Path::one(h1182);
                                                zf::S s1186;
                                                {
                                                zf::Acc acc1190(st);
                                                for (zf::Arcs it1187(st, t1183); it1187.next();) {
                                                rt.tick();
                                                const zf::Label h1188 = it1187.label;
                                                const zf::S t1189 = it1187.target;
                                                const zf::Path hp1206 = zf::Path::one(h1188);
                                                const zf::Path p1207 = zf::Path::cat(hp1205, hp1206);
                                                zf::S s1192;
                                                {
                                                zf::Acc acc1196(st);
                                                for (zf::Arcs it1193(st, t1189); it1193.next();) {
                                                rt.tick();
                                                const zf::Label h1194 = it1193.label;
                                                const zf::S t1195 = it1193.target;
                                                const zf::Path hp1208 = zf::Path::one(h1194);
                                                const zf::Path p1209 = zf::Path::cat(p1207, hp1208);
                                                zf::S s1198;
                                                {
                                                zf::Acc acc1202(st);
                                                for (zf::Arcs it1199(st, t1195); it1199.next();) {
                                                rt.tick();
                                                const zf::Label h1200 = it1199.label;
                                                const zf::S t1201 = it1199.target;
                                                const zf::Path hp1210 = zf::Path::one(h1200);
                                                const zf::Path p1211 = zf::Path::cat(p1209, hp1210);
                                                const zf::S s1629 = f1246(rt, t1201, p1211, p1243, s2);
                                                const zf::S r1203 = s1629;
                                                acc1202.add(r1203);
                                                }
                                                s1198 = acc1202.done();
                                                }
                                                const zf::S r1197 = s1198;
                                                acc1196.add(r1197);
                                                }
                                                s1192 = acc1196.done();
                                                }
                                                const zf::S r1191 = s1192;
                                                acc1190.add(r1191);
                                                }
                                                s1186 = acc1190.done();
                                                }
                                                const zf::S r1185 = s1186;
                                                acc1184.add(r1185);
                                                }
                                                s1180 = acc1184.done();
                                                }
                                                const zf::S r1179 = s1180;
                                                acc1178.add(r1179);
                                                }
                                                s1174 = acc1178.done();
                                                }
                                                const zf::S r1173 = s1174;
                                                acc1172.add(r1173);
                                                }
                                                s1168 = acc1172.done();
                                                }
                                                const zf::S r1167 = s1168;
                                                acc1166.add(r1167);
                                                }
                                                s1162 = acc1166.done();
                                                }
                                                const zf::S r1161 = s1162;
                                                acc1160.add(r1161);
                                                }
                                                s1156 = acc1160.done();
                                                }
                                                const zf::S r1155 = s1156;
                                                acc1154.add(r1155);
                                                }
                                                s1150 = acc1154.done();
                                              }
                                              const zf::S r1149 = s1150;
                                              acc1148.add(r1149);
                                            }
                                            s1144 = acc1148.done();
                                          }
                                          const zf::S r1143 = s1144;
                                          acc1142.add(r1143);
                                        }
                                        s1138 = acc1142.done();
                                      }
                                      const zf::S r1137 = s1138;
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
                          const zf::S r1119 = s1120;
                          acc1118.add(r1119);
                        }
                        s1114 = acc1118.done();
                      }
                      const zf::S r1113 = s1114;
                      acc1112.add(r1113);
                    }
                    s1108 = acc1112.done();
                  }
                  const zf::S r1107 = s1108;
                  acc1106.add(r1107);
                }
                s1102 = acc1106.done();
              }
              const zf::S r1101 = s1102;
              acc1100.add(r1101);
            }
            s1096 = acc1100.done();
          }
          const zf::S r1095 = s1096;
          acc1094.add(r1095);
        }
        s1090 = acc1094.done();
      }
      const zf::S r1089 = s1090;
      acc1088.add(r1089);
    }
    s548 = acc1088.done();
  }
  const zf::S s1630 = zf::mat(st, zf::uni(zf::base(s1), zf::base(s548)));
  return zf::mat(st, zf::wrap(zf::base(s1630), K0));
}
}

static const zf::Program programs[] = {
  {"e2da53ef9f952ef990b1", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
