// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 7881c95fc291e43dc0bd
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{68, 102, 109, 109, 1};
static const zf::Path K1{1};
static const zf::Label L0d[] = {46, 50, 1, 46, 51, 1, 49, 1, 46, 50, 1, 50, 1, 49, 1, 51, 1, 50, 1, 52, 1, 51, 1, 53, 1, 52, 1};
static const uint32_t L0e[] = {6, 11, 15, 19, 23, 27};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {46, 50, 1, 46, 50, 1, 46, 51, 1, 46, 51, 1, 49, 1, 49, 1, 50, 1, 50, 1, 51, 1, 51, 1, 52, 1, 52, 1, 53, 1, 53, 1};
static const uint32_t L1e[] = {6, 12, 16, 20, 24, 28, 32};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {46, 50, 1, 49, 1, 46, 51, 1, 46, 50, 1, 49, 1, 50, 1, 50, 1, 51, 1, 51, 1, 52, 1, 52, 1, 53, 1};
static const uint32_t L2e[] = {5, 11, 15, 19, 23, 27};
static zf::S L2 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s214;
  {
    zf::Acc acc218(st);
    for (zf::Arcs it215(st, b0); it215.next();) {
      if (!(it215.label == 1)) continue;
      rt.tick();
      const zf::Label h216 = it215.label;
      const zf::S t217 = it215.target;
      const zf::S r219 = zf::kEmpty;
      acc218.add(r219);
    }
    s214 = acc218.done();
  }
  zf::S m227 = zf::kUnset;
  auto mk228 = [&]() -> zf::S {
    const zf::S s229 = st.unwrap(L0, a0);
    const zf::S s230 = st.unwrap(L1, a0);
    const zf::S s231 = st.unwrap(L2, a0);
    const zf::S s232 = zf::mat(st, zf::union_of({s229, s230, s231}));
    return s232;
  };
  zf::S m239 = zf::kUnset;
  auto mk240 = [&]() -> zf::S {
    const zf::S s241 = st.unwrap(b1, K0);
    return s241;
  };
  zf::S s220;
  {
    zf::Acc acc224(st);
    for (zf::Arcs it221(st, b0); it221.next();) {
      if (it221.label == 1) continue;
      rt.tick();
      const zf::Label h222 = it221.label;
      const zf::S t223 = it221.target;
      const zf::Path hp233 = zf::Path::one(h222);
      zf::S s226 = zf::kEmpty;
      if (zf::has_depth_in(st, t223, 1, {1}, true)) {
        if (m227 == zf::kUnset) m227 = mk228();
        const zf::Path p234 = zf::Path::cat(hp233, K1);
        const zf::S s235 = st.unwrap(L0, p234);
        const zf::S s236 = st.unwrap(L1, p234);
        const zf::S s237 = st.unwrap(L2, p234);
        const zf::S s238 = zf::mat(st, zf::single(st, p234));
        if (m239 == zf::kUnset) m239 = mk240();
        const zf::S s242 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(m227), zf::mat(st, zf::union_of({s235, s236, s237}))), zf::wrap(zf::base(s238), a0)), zf::base(m239)));
        const zf::S s243 = st.take(s242, 1, 2u);
        const zf::Path p244 = zf::Path::cat(a0, p234);
        const zf::S s245 = zf::mat(st, zf::single(st, p244));
        const zf::S s246 = zf::has_groups(st, s243) ? s245 : zf::kEmpty;
        const zf::S s247 = st.take(s242, 2, 3u);
        const zf::S s248 = zf::has_groups(st, s247) ? s245 : zf::kEmpty;
        s226 = zf::mat(st, zf::sub(zf::base(s246), zf::base(s248)));
      }
      zf::S s249;
      {
        zf::Acc acc253(st);
        for (zf::Arcs it250(st, t223); it250.next();) {
          if (it250.label == 1) continue;
          rt.tick();
          const zf::Label h251 = it250.label;
          const zf::S t252 = it250.target;
          const zf::Path hp256 = zf::Path::one(h251);
          zf::S s255 = zf::kEmpty;
          if (zf::has_depth_in(st, t252, 1, {1}, true)) {
            if (m227 == zf::kUnset) m227 = mk228();
            const zf::Path p257 = zf::Path::cat(hp233, hp256);
            const zf::Path p258 = zf::Path::cat(p257, K1);
            const zf::S s259 = st.unwrap(L0, p258);
            const zf::S s260 = st.unwrap(L1, p258);
            const zf::S s261 = st.unwrap(L2, p258);
            const zf::S s262 = zf::mat(st, zf::single(st, p258));
            if (m239 == zf::kUnset) m239 = mk240();
            const zf::S s263 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(m227), zf::mat(st, zf::union_of({s259, s260, s261}))), zf::wrap(zf::base(s262), a0)), zf::base(m239)));
            const zf::S s264 = st.take(s263, 1, 2u);
            const zf::Path p265 = zf::Path::cat(a0, p258);
            const zf::S s266 = zf::mat(st, zf::single(st, p265));
            const zf::S s267 = zf::has_groups(st, s264) ? s266 : zf::kEmpty;
            const zf::S s268 = st.take(s263, 2, 3u);
            const zf::S s269 = zf::has_groups(st, s268) ? s266 : zf::kEmpty;
            s255 = zf::mat(st, zf::sub(zf::base(s267), zf::base(s269)));
          }
          const zf::Path p277 = zf::Path::cat(hp233, hp256);
          zf::S s270;
          {
            zf::Acc acc274(st);
            for (zf::Arcs it271(st, t252); it271.next();) {
              if (it271.label == 1) continue;
              rt.tick();
              const zf::Label h272 = it271.label;
              const zf::S t273 = it271.target;
              const zf::Path hp278 = zf::Path::one(h272);
              zf::S s276 = zf::kEmpty;
              if (zf::has_depth_in(st, t273, 1, {1}, true)) {
                if (m227 == zf::kUnset) m227 = mk228();
                const zf::Path p279 = zf::Path::cat(p277, hp278);
                const zf::Path p280 = zf::Path::cat(p279, K1);
                const zf::S s281 = st.unwrap(L0, p280);
                const zf::S s282 = st.unwrap(L1, p280);
                const zf::S s283 = st.unwrap(L2, p280);
                const zf::S s284 = zf::mat(st, zf::single(st, p280));
                if (m239 == zf::kUnset) m239 = mk240();
                const zf::S s285 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(m227), zf::mat(st, zf::union_of({s281, s282, s283}))), zf::wrap(zf::base(s284), a0)), zf::base(m239)));
                const zf::S s286 = st.take(s285, 1, 2u);
                const zf::Path p287 = zf::Path::cat(a0, p280);
                const zf::S s288 = zf::mat(st, zf::single(st, p287));
                const zf::S s289 = zf::has_groups(st, s286) ? s288 : zf::kEmpty;
                const zf::S s290 = st.take(s285, 2, 3u);
                const zf::S s291 = zf::has_groups(st, s290) ? s288 : zf::kEmpty;
                s276 = zf::mat(st, zf::sub(zf::base(s289), zf::base(s291)));
              }
              const zf::Path p299 = zf::Path::cat(p277, hp278);
              zf::S s292;
              {
                zf::Acc acc296(st);
                for (zf::Arcs it293(st, t273); it293.next();) {
                  if (it293.label == 1) continue;
                  rt.tick();
                  const zf::Label h294 = it293.label;
                  const zf::S t295 = it293.target;
                  const zf::Path hp300 = zf::Path::one(h294);
                  zf::S s298 = zf::kEmpty;
                  if (zf::has_depth_in(st, t295, 1, {1}, true)) {
                    if (m227 == zf::kUnset) m227 = mk228();
                    const zf::Path p301 = zf::Path::cat(p299, hp300);
                    const zf::Path p302 = zf::Path::cat(p301, K1);
                    const zf::S s303 = st.unwrap(L0, p302);
                    const zf::S s304 = st.unwrap(L1, p302);
                    const zf::S s305 = st.unwrap(L2, p302);
                    const zf::S s306 = zf::mat(st, zf::single(st, p302));
                    if (m239 == zf::kUnset) m239 = mk240();
                    const zf::S s307 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(m227), zf::mat(st, zf::union_of({s303, s304, s305}))), zf::wrap(zf::base(s306), a0)), zf::base(m239)));
                    const zf::S s308 = st.take(s307, 1, 2u);
                    const zf::Path p309 = zf::Path::cat(a0, p302);
                    const zf::S s310 = zf::mat(st, zf::single(st, p309));
                    const zf::S s311 = zf::has_groups(st, s308) ? s310 : zf::kEmpty;
                    const zf::S s312 = st.take(s307, 2, 3u);
                    const zf::S s313 = zf::has_groups(st, s312) ? s310 : zf::kEmpty;
                    s298 = zf::mat(st, zf::sub(zf::base(s311), zf::base(s313)));
                  }
                  const zf::S r297 = s298;
                  acc296.add(r297);
                }
                s292 = acc296.done();
              }
              const zf::S r275 = zf::mat(st, zf::uni(zf::base(s276), zf::base(s292)));
              acc274.add(r275);
            }
            s270 = acc274.done();
          }
          const zf::S r254 = zf::mat(st, zf::uni(zf::base(s255), zf::base(s270)));
          acc253.add(r254);
        }
        s249 = acc253.done();
      }
      const zf::S r225 = zf::mat(st, zf::uni(zf::base(s226), zf::base(s249)));
      acc224.add(r225);
    }
    s220 = acc224.done();
  }
  return zf::mat(st, zf::uni(zf::base(s214), zf::base(s220)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s314;
  {
    zf::Acc acc318(st);
    for (zf::Arcs it315(st, b0); it315.next();) {
      if (!(it315.label == 1)) continue;
      rt.tick();
      const zf::Label h316 = it315.label;
      const zf::S t317 = it315.target;
      const zf::S r319 = zf::kEmpty;
      acc318.add(r319);
    }
    s314 = acc318.done();
  }
  zf::S m327 = zf::kUnset;
  auto mk328 = [&]() -> zf::S {
    const zf::S s329 = st.unwrap(L0, a0);
    const zf::S s330 = st.unwrap(L1, a0);
    const zf::S s331 = st.unwrap(L2, a0);
    const zf::S s332 = zf::mat(st, zf::union_of({s329, s330, s331}));
    return s332;
  };
  zf::S s320;
  {
    zf::Acc acc324(st);
    for (zf::Arcs it321(st, b0); it321.next();) {
      if (it321.label == 1) continue;
      rt.tick();
      const zf::Label h322 = it321.label;
      const zf::S t323 = it321.target;
      const zf::Path hp333 = zf::Path::one(h322);
      zf::S s326 = zf::kEmpty;
      if (zf::has_depth_in(st, t323, 1, {1}, true)) {
        if (m327 == zf::kUnset) m327 = mk328();
        const zf::Path p334 = zf::Path::cat(hp333, K1);
        const zf::S s335 = st.unwrap(L0, p334);
        const zf::S s336 = st.unwrap(L1, p334);
        const zf::S s337 = st.unwrap(L2, p334);
        const zf::S s338 = zf::mat(st, zf::single(st, p334));
        s326 = zf::mat(st, zf::sub(zf::cat(zf::base(m327), zf::mat(st, zf::union_of({s335, s336, s337}))), zf::wrap(zf::base(s338), a0)));
      }
      zf::S s339;
      {
        zf::Acc acc343(st);
        for (zf::Arcs it340(st, t323); it340.next();) {
          if (it340.label == 1) continue;
          rt.tick();
          const zf::Label h341 = it340.label;
          const zf::S t342 = it340.target;
          const zf::Path hp346 = zf::Path::one(h341);
          zf::S s345 = zf::kEmpty;
          if (zf::has_depth_in(st, t342, 1, {1}, true)) {
            if (m327 == zf::kUnset) m327 = mk328();
            const zf::Path p347 = zf::Path::cat(hp333, hp346);
            const zf::Path p348 = zf::Path::cat(p347, K1);
            const zf::S s349 = st.unwrap(L0, p348);
            const zf::S s350 = st.unwrap(L1, p348);
            const zf::S s351 = st.unwrap(L2, p348);
            const zf::S s352 = zf::mat(st, zf::single(st, p348));
            s345 = zf::mat(st, zf::sub(zf::cat(zf::base(m327), zf::mat(st, zf::union_of({s349, s350, s351}))), zf::wrap(zf::base(s352), a0)));
          }
          const zf::Path p360 = zf::Path::cat(hp333, hp346);
          zf::S s353;
          {
            zf::Acc acc357(st);
            for (zf::Arcs it354(st, t342); it354.next();) {
              if (it354.label == 1) continue;
              rt.tick();
              const zf::Label h355 = it354.label;
              const zf::S t356 = it354.target;
              const zf::Path hp361 = zf::Path::one(h355);
              zf::S s359 = zf::kEmpty;
              if (zf::has_depth_in(st, t356, 1, {1}, true)) {
                if (m327 == zf::kUnset) m327 = mk328();
                const zf::Path p362 = zf::Path::cat(p360, hp361);
                const zf::Path p363 = zf::Path::cat(p362, K1);
                const zf::S s364 = st.unwrap(L0, p363);
                const zf::S s365 = st.unwrap(L1, p363);
                const zf::S s366 = st.unwrap(L2, p363);
                const zf::S s367 = zf::mat(st, zf::single(st, p363));
                s359 = zf::mat(st, zf::sub(zf::cat(zf::base(m327), zf::mat(st, zf::union_of({s364, s365, s366}))), zf::wrap(zf::base(s367), a0)));
              }
              const zf::Path p375 = zf::Path::cat(p360, hp361);
              zf::S s368;
              {
                zf::Acc acc372(st);
                for (zf::Arcs it369(st, t356); it369.next();) {
                  if (it369.label == 1) continue;
                  rt.tick();
                  const zf::Label h370 = it369.label;
                  const zf::S t371 = it369.target;
                  const zf::Path hp376 = zf::Path::one(h370);
                  zf::S s374 = zf::kEmpty;
                  if (zf::has_depth_in(st, t371, 1, {1}, true)) {
                    if (m327 == zf::kUnset) m327 = mk328();
                    const zf::Path p377 = zf::Path::cat(p375, hp376);
                    const zf::Path p378 = zf::Path::cat(p377, K1);
                    const zf::S s379 = st.unwrap(L0, p378);
                    const zf::S s380 = st.unwrap(L1, p378);
                    const zf::S s381 = st.unwrap(L2, p378);
                    const zf::S s382 = zf::mat(st, zf::single(st, p378));
                    s374 = zf::mat(st, zf::sub(zf::cat(zf::base(m327), zf::mat(st, zf::union_of({s379, s380, s381}))), zf::wrap(zf::base(s382), a0)));
                  }
                  const zf::S r373 = s374;
                  acc372.add(r373);
                }
                s368 = acc372.done();
              }
              const zf::S r358 = zf::mat(st, zf::uni(zf::base(s359), zf::base(s368)));
              acc357.add(r358);
            }
            s353 = acc357.done();
          }
          const zf::S r344 = zf::mat(st, zf::uni(zf::base(s345), zf::base(s353)));
          acc343.add(r344);
        }
        s339 = acc343.done();
      }
      const zf::S r325 = zf::mat(st, zf::uni(zf::base(s326), zf::base(s339)));
      acc324.add(r325);
    }
    s320 = acc324.done();
  }
  return zf::mat(st, zf::uni(zf::base(s314), zf::base(s320)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s383;
  {
    zf::Acc acc387(st);
    for (zf::Arcs it384(st, b0); it384.next();) {
      if (!(it384.label == 1)) continue;
      rt.tick();
      const zf::Label h385 = it384.label;
      const zf::S t386 = it384.target;
      const zf::S r388 = zf::kEmpty;
      acc387.add(r388);
    }
    s383 = acc387.done();
  }
  zf::S m396 = zf::kUnset;
  auto mk397 = [&]() -> zf::S {
    const zf::S s398 = st.unwrap(L0, a0);
    const zf::S s399 = st.unwrap(L1, a0);
    const zf::S s400 = st.unwrap(L2, a0);
    const zf::S s401 = zf::mat(st, zf::union_of({s398, s399, s400}));
    return s401;
  };
  zf::S m408 = zf::kUnset;
  auto mk409 = [&]() -> zf::S {
    const zf::S s410 = st.unwrap(b1, K0);
    return s410;
  };
  zf::S s389;
  {
    zf::Acc acc393(st);
    for (zf::Arcs it390(st, b0); it390.next();) {
      if (it390.label == 1) continue;
      rt.tick();
      const zf::Label h391 = it390.label;
      const zf::S t392 = it390.target;
      const zf::Path hp402 = zf::Path::one(h391);
      zf::S s395 = zf::kEmpty;
      if (zf::has_depth_in(st, t392, 1, {1}, true)) {
        if (m396 == zf::kUnset) m396 = mk397();
        const zf::Path p403 = zf::Path::cat(hp402, K1);
        const zf::S s404 = st.unwrap(L0, p403);
        const zf::S s405 = st.unwrap(L1, p403);
        const zf::S s406 = st.unwrap(L2, p403);
        const zf::S s407 = zf::mat(st, zf::single(st, p403));
        if (m408 == zf::kUnset) m408 = mk409();
        const zf::S s411 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(m396), zf::mat(st, zf::union_of({s404, s405, s406}))), zf::wrap(zf::base(s407), a0)), zf::base(m408)));
        const zf::S s412 = st.take(s411, 2, 3u);
        const zf::Path p413 = zf::Path::cat(a0, p403);
        const zf::S s414 = zf::mat(st, zf::single(st, p413));
        const zf::S s415 = zf::has_groups(st, s412) ? s414 : zf::kEmpty;
        const zf::S s416 = st.take(s411, 3, 4u);
        const zf::S s417 = zf::has_groups(st, s416) ? s414 : zf::kEmpty;
        s395 = zf::mat(st, zf::sub(zf::base(s415), zf::base(s417)));
      }
      zf::S s418;
      {
        zf::Acc acc422(st);
        for (zf::Arcs it419(st, t392); it419.next();) {
          if (it419.label == 1) continue;
          rt.tick();
          const zf::Label h420 = it419.label;
          const zf::S t421 = it419.target;
          const zf::Path hp425 = zf::Path::one(h420);
          zf::S s424 = zf::kEmpty;
          if (zf::has_depth_in(st, t421, 1, {1}, true)) {
            if (m396 == zf::kUnset) m396 = mk397();
            const zf::Path p426 = zf::Path::cat(hp402, hp425);
            const zf::Path p427 = zf::Path::cat(p426, K1);
            const zf::S s428 = st.unwrap(L0, p427);
            const zf::S s429 = st.unwrap(L1, p427);
            const zf::S s430 = st.unwrap(L2, p427);
            const zf::S s431 = zf::mat(st, zf::single(st, p427));
            if (m408 == zf::kUnset) m408 = mk409();
            const zf::S s432 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(m396), zf::mat(st, zf::union_of({s428, s429, s430}))), zf::wrap(zf::base(s431), a0)), zf::base(m408)));
            const zf::S s433 = st.take(s432, 2, 3u);
            const zf::Path p434 = zf::Path::cat(a0, p427);
            const zf::S s435 = zf::mat(st, zf::single(st, p434));
            const zf::S s436 = zf::has_groups(st, s433) ? s435 : zf::kEmpty;
            const zf::S s437 = st.take(s432, 3, 4u);
            const zf::S s438 = zf::has_groups(st, s437) ? s435 : zf::kEmpty;
            s424 = zf::mat(st, zf::sub(zf::base(s436), zf::base(s438)));
          }
          const zf::Path p446 = zf::Path::cat(hp402, hp425);
          zf::S s439;
          {
            zf::Acc acc443(st);
            for (zf::Arcs it440(st, t421); it440.next();) {
              if (it440.label == 1) continue;
              rt.tick();
              const zf::Label h441 = it440.label;
              const zf::S t442 = it440.target;
              const zf::Path hp447 = zf::Path::one(h441);
              zf::S s445 = zf::kEmpty;
              if (zf::has_depth_in(st, t442, 1, {1}, true)) {
                if (m396 == zf::kUnset) m396 = mk397();
                const zf::Path p448 = zf::Path::cat(p446, hp447);
                const zf::Path p449 = zf::Path::cat(p448, K1);
                const zf::S s450 = st.unwrap(L0, p449);
                const zf::S s451 = st.unwrap(L1, p449);
                const zf::S s452 = st.unwrap(L2, p449);
                const zf::S s453 = zf::mat(st, zf::single(st, p449));
                if (m408 == zf::kUnset) m408 = mk409();
                const zf::S s454 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(m396), zf::mat(st, zf::union_of({s450, s451, s452}))), zf::wrap(zf::base(s453), a0)), zf::base(m408)));
                const zf::S s455 = st.take(s454, 2, 3u);
                const zf::Path p456 = zf::Path::cat(a0, p449);
                const zf::S s457 = zf::mat(st, zf::single(st, p456));
                const zf::S s458 = zf::has_groups(st, s455) ? s457 : zf::kEmpty;
                const zf::S s459 = st.take(s454, 3, 4u);
                const zf::S s460 = zf::has_groups(st, s459) ? s457 : zf::kEmpty;
                s445 = zf::mat(st, zf::sub(zf::base(s458), zf::base(s460)));
              }
              const zf::Path p468 = zf::Path::cat(p446, hp447);
              zf::S s461;
              {
                zf::Acc acc465(st);
                for (zf::Arcs it462(st, t442); it462.next();) {
                  if (it462.label == 1) continue;
                  rt.tick();
                  const zf::Label h463 = it462.label;
                  const zf::S t464 = it462.target;
                  const zf::Path hp469 = zf::Path::one(h463);
                  zf::S s467 = zf::kEmpty;
                  if (zf::has_depth_in(st, t464, 1, {1}, true)) {
                    if (m396 == zf::kUnset) m396 = mk397();
                    const zf::Path p470 = zf::Path::cat(p468, hp469);
                    const zf::Path p471 = zf::Path::cat(p470, K1);
                    const zf::S s472 = st.unwrap(L0, p471);
                    const zf::S s473 = st.unwrap(L1, p471);
                    const zf::S s474 = st.unwrap(L2, p471);
                    const zf::S s475 = zf::mat(st, zf::single(st, p471));
                    if (m408 == zf::kUnset) m408 = mk409();
                    const zf::S s476 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(m396), zf::mat(st, zf::union_of({s472, s473, s474}))), zf::wrap(zf::base(s475), a0)), zf::base(m408)));
                    const zf::S s477 = st.take(s476, 2, 3u);
                    const zf::Path p478 = zf::Path::cat(a0, p471);
                    const zf::S s479 = zf::mat(st, zf::single(st, p478));
                    const zf::S s480 = zf::has_groups(st, s477) ? s479 : zf::kEmpty;
                    const zf::S s481 = st.take(s476, 3, 4u);
                    const zf::S s482 = zf::has_groups(st, s481) ? s479 : zf::kEmpty;
                    s467 = zf::mat(st, zf::sub(zf::base(s480), zf::base(s482)));
                  }
                  const zf::S r466 = s467;
                  acc465.add(r466);
                }
                s461 = acc465.done();
              }
              const zf::S r444 = zf::mat(st, zf::uni(zf::base(s445), zf::base(s461)));
              acc443.add(r444);
            }
            s439 = acc443.done();
          }
          const zf::S r423 = zf::mat(st, zf::uni(zf::base(s424), zf::base(s439)));
          acc422.add(r423);
        }
        s418 = acc422.done();
      }
      const zf::S r394 = zf::mat(st, zf::uni(zf::base(s395), zf::base(s418)));
      acc393.add(r394);
    }
    s389 = acc393.done();
  }
  return zf::mat(st, zf::uni(zf::base(s383), zf::base(s389)));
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
      if (!(it3.label == 1)) continue;
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::S s8 = r0(rt, K1, t5, M[0]);
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s1 = acc6.done();
  }
  zf::S s9;
  {
    zf::Acc acc13(st);
    for (zf::Arcs it10(st, s2); it10.next();) {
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
          const zf::S s23 = r0(rt, p22, t18, M[0]);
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
              const zf::S s39 = r0(rt, p38, t33, M[0]);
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
                  const zf::S s55 = r0(rt, p54, t49, M[0]);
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
                      const zf::S s71 = r0(rt, p70, t65, M[0]);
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
  zf::S s73;
  {
    zf::Acc acc77(st);
    for (zf::Arcs it74(st, s2); it74.next();) {
      if (!(it74.label == 1)) continue;
      rt.tick();
      const zf::Label h75 = it74.label;
      const zf::S t76 = it74.target;
      const zf::S s79 = r1(rt, K1, t76);
      const zf::S r78 = s79;
      acc77.add(r78);
    }
    s73 = acc77.done();
  }
  zf::S s80;
  {
    zf::Acc acc84(st);
    for (zf::Arcs it81(st, s2); it81.next();) {
      if (it81.label == 1) continue;
      rt.tick();
      const zf::Label h82 = it81.label;
      const zf::S t83 = it81.target;
      const zf::Path hp92 = zf::Path::one(h82);
      zf::S s86;
      {
        zf::Acc acc90(st);
        for (zf::Arcs it87(st, t83); it87.next();) {
          if (!(it87.label == 1)) continue;
          rt.tick();
          const zf::Label h88 = it87.label;
          const zf::S t89 = it87.target;
          const zf::Path p93 = zf::Path::cat(hp92, K1);
          const zf::S s94 = r1(rt, p93, t89);
          const zf::S r91 = s94;
          acc90.add(r91);
        }
        s86 = acc90.done();
      }
      zf::S s95;
      {
        zf::Acc acc99(st);
        for (zf::Arcs it96(st, t83); it96.next();) {
          if (it96.label == 1) continue;
          rt.tick();
          const zf::Label h97 = it96.label;
          const zf::S t98 = it96.target;
          const zf::Path hp107 = zf::Path::one(h97);
          const zf::Path p108 = zf::Path::cat(hp92, hp107);
          zf::S s101;
          {
            zf::Acc acc105(st);
            for (zf::Arcs it102(st, t98); it102.next();) {
              if (!(it102.label == 1)) continue;
              rt.tick();
              const zf::Label h103 = it102.label;
              const zf::S t104 = it102.target;
              const zf::Path p109 = zf::Path::cat(p108, K1);
              const zf::S s110 = r1(rt, p109, t104);
              const zf::S r106 = s110;
              acc105.add(r106);
            }
            s101 = acc105.done();
          }
          zf::S s111;
          {
            zf::Acc acc115(st);
            for (zf::Arcs it112(st, t98); it112.next();) {
              if (it112.label == 1) continue;
              rt.tick();
              const zf::Label h113 = it112.label;
              const zf::S t114 = it112.target;
              const zf::Path hp123 = zf::Path::one(h113);
              const zf::Path p124 = zf::Path::cat(p108, hp123);
              zf::S s117;
              {
                zf::Acc acc121(st);
                for (zf::Arcs it118(st, t114); it118.next();) {
                  if (!(it118.label == 1)) continue;
                  rt.tick();
                  const zf::Label h119 = it118.label;
                  const zf::S t120 = it118.target;
                  const zf::Path p125 = zf::Path::cat(p124, K1);
                  const zf::S s126 = r1(rt, p125, t120);
                  const zf::S r122 = s126;
                  acc121.add(r122);
                }
                s117 = acc121.done();
              }
              zf::S s127;
              {
                zf::Acc acc131(st);
                for (zf::Arcs it128(st, t114); it128.next();) {
                  if (it128.label == 1) continue;
                  rt.tick();
                  const zf::Label h129 = it128.label;
                  const zf::S t130 = it128.target;
                  const zf::Path hp139 = zf::Path::one(h129);
                  zf::S s133;
                  {
                    zf::Acc acc137(st);
                    for (zf::Arcs it134(st, t130); it134.next();) {
                      if (!(it134.label == 1)) continue;
                      rt.tick();
                      const zf::Label h135 = it134.label;
                      const zf::S t136 = it134.target;
                      const zf::Path p140 = zf::Path::cat(p124, hp139);
                      const zf::Path p141 = zf::Path::cat(p140, K1);
                      const zf::S s142 = r1(rt, p141, t136);
                      const zf::S r138 = s142;
                      acc137.add(r138);
                    }
                    s133 = acc137.done();
                  }
                  const zf::S r132 = s133;
                  acc131.add(r132);
                }
                s127 = acc131.done();
              }
              const zf::S r116 = zf::mat(st, zf::uni(zf::base(s117), zf::base(s127)));
              acc115.add(r116);
            }
            s111 = acc115.done();
          }
          const zf::S r100 = zf::mat(st, zf::uni(zf::base(s101), zf::base(s111)));
          acc99.add(r100);
        }
        s95 = acc99.done();
      }
      const zf::S r85 = zf::mat(st, zf::uni(zf::base(s86), zf::base(s95)));
      acc84.add(r85);
    }
    s80 = acc84.done();
  }
  const zf::S s143 = zf::mat(st, zf::uni(zf::base(s73), zf::base(s80)));
  zf::S s72;
  {
    zf::Acc acc147(st);
    for (zf::Arcs it144(st, s143); it144.next();) {
      if (!(it144.label == 1)) continue;
      rt.tick();
      const zf::Label h145 = it144.label;
      const zf::S t146 = it144.target;
      const zf::S s149 = r2(rt, K1, t146, M[0]);
      const zf::S r148 = s149;
      acc147.add(r148);
    }
    s72 = acc147.done();
  }
  zf::S s150;
  {
    zf::Acc acc154(st);
    for (zf::Arcs it151(st, s143); it151.next();) {
      if (it151.label == 1) continue;
      rt.tick();
      const zf::Label h152 = it151.label;
      const zf::S t153 = it151.target;
      const zf::Path hp162 = zf::Path::one(h152);
      zf::S s156;
      {
        zf::Acc acc160(st);
        for (zf::Arcs it157(st, t153); it157.next();) {
          if (!(it157.label == 1)) continue;
          rt.tick();
          const zf::Label h158 = it157.label;
          const zf::S t159 = it157.target;
          const zf::Path p163 = zf::Path::cat(hp162, K1);
          const zf::S s164 = r2(rt, p163, t159, M[0]);
          const zf::S r161 = s164;
          acc160.add(r161);
        }
        s156 = acc160.done();
      }
      zf::S s165;
      {
        zf::Acc acc169(st);
        for (zf::Arcs it166(st, t153); it166.next();) {
          if (it166.label == 1) continue;
          rt.tick();
          const zf::Label h167 = it166.label;
          const zf::S t168 = it166.target;
          const zf::Path hp177 = zf::Path::one(h167);
          const zf::Path p178 = zf::Path::cat(hp162, hp177);
          zf::S s171;
          {
            zf::Acc acc175(st);
            for (zf::Arcs it172(st, t168); it172.next();) {
              if (!(it172.label == 1)) continue;
              rt.tick();
              const zf::Label h173 = it172.label;
              const zf::S t174 = it172.target;
              const zf::Path p179 = zf::Path::cat(p178, K1);
              const zf::S s180 = r2(rt, p179, t174, M[0]);
              const zf::S r176 = s180;
              acc175.add(r176);
            }
            s171 = acc175.done();
          }
          zf::S s181;
          {
            zf::Acc acc185(st);
            for (zf::Arcs it182(st, t168); it182.next();) {
              if (it182.label == 1) continue;
              rt.tick();
              const zf::Label h183 = it182.label;
              const zf::S t184 = it182.target;
              const zf::Path hp193 = zf::Path::one(h183);
              const zf::Path p194 = zf::Path::cat(p178, hp193);
              zf::S s187;
              {
                zf::Acc acc191(st);
                for (zf::Arcs it188(st, t184); it188.next();) {
                  if (!(it188.label == 1)) continue;
                  rt.tick();
                  const zf::Label h189 = it188.label;
                  const zf::S t190 = it188.target;
                  const zf::Path p195 = zf::Path::cat(p194, K1);
                  const zf::S s196 = r2(rt, p195, t190, M[0]);
                  const zf::S r192 = s196;
                  acc191.add(r192);
                }
                s187 = acc191.done();
              }
              zf::S s197;
              {
                zf::Acc acc201(st);
                for (zf::Arcs it198(st, t184); it198.next();) {
                  if (it198.label == 1) continue;
                  rt.tick();
                  const zf::Label h199 = it198.label;
                  const zf::S t200 = it198.target;
                  const zf::Path hp209 = zf::Path::one(h199);
                  zf::S s203;
                  {
                    zf::Acc acc207(st);
                    for (zf::Arcs it204(st, t200); it204.next();) {
                      if (!(it204.label == 1)) continue;
                      rt.tick();
                      const zf::Label h205 = it204.label;
                      const zf::S t206 = it204.target;
                      const zf::Path p210 = zf::Path::cat(p194, hp209);
                      const zf::Path p211 = zf::Path::cat(p210, K1);
                      const zf::S s212 = r2(rt, p211, t206, M[0]);
                      const zf::S r208 = s212;
                      acc207.add(r208);
                    }
                    s203 = acc207.done();
                  }
                  const zf::S r202 = s203;
                  acc201.add(r202);
                }
                s197 = acc201.done();
              }
              const zf::S r186 = zf::mat(st, zf::uni(zf::base(s187), zf::base(s197)));
              acc185.add(r186);
            }
            s181 = acc185.done();
          }
          const zf::S r170 = zf::mat(st, zf::uni(zf::base(s171), zf::base(s181)));
          acc169.add(r170);
        }
        s165 = acc169.done();
      }
      const zf::S r155 = zf::mat(st, zf::uni(zf::base(s156), zf::base(s165)));
      acc154.add(r155);
    }
    s150 = acc154.done();
  }
  const zf::S s213 = zf::mat(st, zf::union_of({s1, s9, s72, s150}));
  return zf::mat(st, zf::wrap(zf::base(s213), K0));
}
}

static const zf::Program programs[] = {
  {"7881c95fc291e43dc0bd", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
