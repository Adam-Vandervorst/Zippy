// cornerstone puzzle15: one BFS expansion of the 15-puzzle: n-ary iterations, `superpose`/`collapse` routines
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 36d426ff36d6e291d68c
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"frontier", 1 paths
// value: 2 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 01-symbols.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{28};
static const zf::Path K1{18};
static const zf::Path K2{25};
static const zf::Path K3{26};
static const zf::Path K4{27};
static const zf::Path K5{29};
static const zf::Path K6{30};
static const zf::Path K7{31};
static const zf::Path K8{32};
static const zf::Path K9{19};
static const zf::Path K10{20};
static const zf::Path K11{21};
static const zf::Path K12{22};
static const zf::Path K13{24};
static const zf::Path K14{23};
static const zf::Path K15{17};
static const zf::Label L0d[] = {17};
static const uint32_t L0e[] = {1};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {17, 16};
static const uint32_t L1e[] = {2};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {18};
static const uint32_t L2e[] = {1};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {18, 16};
static const uint32_t L3e[] = {2};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {25};
static const uint32_t L4e[] = {1};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {25, 16};
static const uint32_t L5e[] = {2};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {26};
static const uint32_t L6e[] = {1};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {26, 16};
static const uint32_t L7e[] = {2};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {27};
static const uint32_t L8e[] = {1};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {27, 16};
static const uint32_t L9e[] = {2};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {28};
static const uint32_t L10e[] = {1};
static zf::S L10 = zf::kEmpty;
static const zf::Label L11d[] = {28, 16};
static const uint32_t L11e[] = {2};
static zf::S L11 = zf::kEmpty;
static const zf::Label L12d[] = {29};
static const uint32_t L12e[] = {1};
static zf::S L12 = zf::kEmpty;
static const zf::Label L13d[] = {29, 16};
static const uint32_t L13e[] = {2};
static zf::S L13 = zf::kEmpty;
static const zf::Label L14d[] = {30};
static const uint32_t L14e[] = {1};
static zf::S L14 = zf::kEmpty;
static const zf::Label L15d[] = {30, 16};
static const uint32_t L15e[] = {2};
static zf::S L15 = zf::kEmpty;
static const zf::Label L16d[] = {31};
static const uint32_t L16e[] = {1};
static zf::S L16 = zf::kEmpty;
static const zf::Label L17d[] = {31, 16};
static const uint32_t L17e[] = {2};
static zf::S L17 = zf::kEmpty;
static const zf::Label L18d[] = {32};
static const uint32_t L18e[] = {1};
static zf::S L18 = zf::kEmpty;
static const zf::Label L19d[] = {32, 16};
static const uint32_t L19e[] = {2};
static zf::S L19 = zf::kEmpty;
static const zf::Label L20d[] = {19};
static const uint32_t L20e[] = {1};
static zf::S L20 = zf::kEmpty;
static const zf::Label L21d[] = {19, 16};
static const uint32_t L21e[] = {2};
static zf::S L21 = zf::kEmpty;
static const zf::Label L22d[] = {20};
static const uint32_t L22e[] = {1};
static zf::S L22 = zf::kEmpty;
static const zf::Label L23d[] = {20, 16};
static const uint32_t L23e[] = {2};
static zf::S L23 = zf::kEmpty;
static const zf::Label L24d[] = {21};
static const uint32_t L24e[] = {1};
static zf::S L24 = zf::kEmpty;
static const zf::Label L25d[] = {21, 16};
static const uint32_t L25e[] = {2};
static zf::S L25 = zf::kEmpty;
static const zf::Label L26d[] = {22};
static const uint32_t L26e[] = {1};
static zf::S L26 = zf::kEmpty;
static const zf::Label L27d[] = {22, 16};
static const uint32_t L27e[] = {2};
static zf::S L27 = zf::kEmpty;
static const zf::Label L28d[] = {23};
static const uint32_t L28e[] = {1};
static zf::S L28 = zf::kEmpty;
static const zf::Label L29d[] = {23, 16};
static const uint32_t L29e[] = {2};
static zf::S L29 = zf::kEmpty;
static const zf::Label L30d[] = {24};
static const uint32_t L30e[] = {1};
static zf::S L30 = zf::kEmpty;
static const zf::Label L31d[] = {24, 16};
static const uint32_t L31e[] = {2};
static zf::S L31 = zf::kEmpty;
static const zf::Label L32d[] = {17, 18, 17, 18, 17, 18, 18, 17, 17, 27, 17, 27, 17, 27, 27, 17, 18, 17, 17, 18, 18, 17, 18, 17, 18, 25, 18, 25, 18, 25, 25, 18, 18, 28, 18, 28, 18, 28, 28, 18, 19, 20, 19, 20, 19, 20, 20, 19, 19, 23, 19, 23, 19, 23, 23, 19, 19, 29, 19, 29, 19, 29, 29, 19, 19, 32, 19, 32, 19, 32, 32, 19, 20, 19, 19, 20, 20, 19, 20, 19, 20, 24, 20, 24, 20, 24, 24, 20, 20, 30, 20, 30, 20, 30, 30, 20, 21, 22, 21, 22, 21, 22, 22, 21, 21, 31, 21, 31, 21, 31, 31, 21, 22, 21, 21, 22, 22, 21, 22, 21, 22, 23, 22, 23, 22, 23, 23, 22, 22, 32, 22, 32, 22, 32, 32, 22, 23, 19, 19, 23, 23, 19, 23, 19, 23, 22, 22, 23, 23, 22, 23, 22, 23, 24, 23, 24, 23, 24, 24, 23, 24, 20, 20, 24, 24, 20, 24, 20, 24, 23, 23, 24, 24, 23, 24, 23, 25, 18, 18, 25, 25, 18, 25, 18, 25, 26, 25, 26, 25, 26, 26, 25, 25, 29, 25, 29, 25, 29, 29, 25, 26, 25, 25, 26, 26, 25, 26, 25, 26, 30, 26, 30, 26, 30, 30, 26, 27, 17, 17, 27, 27, 17, 27, 17, 27, 28, 27, 28, 27, 28, 28, 27, 27, 31, 27, 31, 27, 31, 31, 27, 28, 18, 18, 28, 28, 18, 28, 18, 28, 27, 27, 28, 28, 27, 28, 27, 28, 29, 28, 29, 28, 29, 29, 28, 28, 32, 28, 32, 28, 32, 32, 28, 29, 19, 19, 29, 29, 19, 29, 19, 29, 25, 25, 29, 29, 25, 29, 25, 29, 28, 28, 29, 29, 28, 29, 28, 29, 30, 29, 30, 29, 30, 30, 29, 30, 20, 20, 30, 30, 20, 30, 20, 30, 26, 26, 30, 30, 26, 30, 26, 30, 29, 29, 30, 30, 29, 30, 29, 31, 21, 21, 31, 31, 21, 31, 21, 31, 27, 27, 31, 31, 27, 31, 27, 31, 32, 31, 32, 31, 32, 32, 31, 32, 19, 19, 32, 32, 19, 32, 19, 32, 22, 22, 32, 32, 22, 32, 22, 32, 28, 28, 32, 32, 28, 32, 28, 32, 31, 31, 32, 32, 31, 32, 31};
static const uint32_t L32e[] = {4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 64, 68, 72, 76, 80, 84, 88, 92, 96, 100, 104, 108, 112, 116, 120, 124, 128, 132, 136, 140, 144, 148, 152, 156, 160, 164, 168, 172, 176, 180, 184, 188, 192, 196, 200, 204, 208, 212, 216, 220, 224, 228, 232, 236, 240, 244, 248, 252, 256, 260, 264, 268, 272, 276, 280, 284, 288, 292, 296, 300, 304, 308, 312, 316, 320, 324, 328, 332, 336, 340, 344, 348, 352, 356, 360, 364, 368, 372, 376, 380, 384};
static zf::S L32 = zf::kEmpty;
static const zf::Label L33d[] = {17, 17, 18, 18, 19, 19, 20, 20, 21, 21, 22, 22, 23, 23, 24, 24, 25, 25, 26, 26, 27, 27, 28, 28, 29, 29, 30, 30, 31, 31, 32, 32};
static const uint32_t L33e[] = {2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 32};
static zf::S L33 = zf::kEmpty;
static zf::S f170(zf::Rt& rt, zf::S q156, zf::S q169);
static zf::S f309(zf::Rt& rt, zf::S q295, zf::S q308);
static zf::S f448(zf::Rt& rt, zf::S q434, zf::S q447);
static zf::S f587(zf::Rt& rt, zf::S q573, zf::S q586);
static zf::S f726(zf::Rt& rt, zf::S q712, zf::S q725);
static zf::S f865(zf::Rt& rt, zf::S q851, zf::S q864);
static zf::S f1004(zf::Rt& rt, zf::S q990, zf::S q1003);
static zf::S f1143(zf::Rt& rt, zf::S q1129, zf::S q1142);
static zf::S f1282(zf::Rt& rt, zf::S q1268, zf::S q1281);
static zf::S f1421(zf::Rt& rt, zf::S q1407, zf::S q1420);
static zf::S f1560(zf::Rt& rt, zf::S q1546, zf::S q1559);
static zf::S f1699(zf::Rt& rt, zf::S q1685, zf::S q1698);
static zf::S f1838(zf::Rt& rt, zf::S q1824, zf::S q1837);
static zf::S f1977(zf::Rt& rt, zf::S q1963, zf::S q1976);
static zf::S f2116(zf::Rt& rt, zf::S q2102, zf::S q2115);
static zf::S f2255(zf::Rt& rt, zf::S q2241, zf::S q2254);
static zf::S f170(zf::Rt& rt, zf::S q156, zf::S q169) {
  zf::Store& st = rt.st;
  zf::S s171;
  {
    zf::Acc acc175(st);
    for (zf::Arcs it172(st, q156); it172.next();) {
      rt.tick();
      const zf::Label h173 = it172.label;
      const zf::S t174 = it172.target;
      const zf::Path hp240 = zf::Path::one(h173);
      const zf::Path p241 = zf::Path::cat(K0, hp240);
      const zf::S s242 = zf::mat(st, zf::uni(zf::base(q169), zf::single(st, p241)));
      zf::S s177;
      {
        zf::Acc acc181(st);
        for (zf::Arcs it178(st, t174); it178.next();) {
          rt.tick();
          const zf::Label h179 = it178.label;
          const zf::S t180 = it178.target;
          const zf::Path hp243 = zf::Path::one(h179);
          const zf::Path p244 = zf::Path::cat(K5, hp243);
          const zf::S s245 = zf::mat(st, zf::uni(zf::base(s242), zf::single(st, p244)));
          zf::S s183;
          {
            zf::Acc acc187(st);
            for (zf::Arcs it184(st, t180); it184.next();) {
              rt.tick();
              const zf::Label h185 = it184.label;
              const zf::S t186 = it184.target;
              const zf::Path hp246 = zf::Path::one(h185);
              const zf::Path p247 = zf::Path::cat(K6, hp246);
              const zf::S s248 = zf::mat(st, zf::uni(zf::base(s245), zf::single(st, p247)));
              zf::S s189;
              {
                zf::Acc acc193(st);
                for (zf::Arcs it190(st, t186); it190.next();) {
                  rt.tick();
                  const zf::Label h191 = it190.label;
                  const zf::S t192 = it190.target;
                  const zf::Path hp249 = zf::Path::one(h191);
                  const zf::Path p250 = zf::Path::cat(K7, hp249);
                  const zf::S s251 = zf::mat(st, zf::uni(zf::base(s248), zf::single(st, p250)));
                  zf::S s195;
                  {
                    zf::Acc acc199(st);
                    for (zf::Arcs it196(st, t192); it196.next();) {
                      rt.tick();
                      const zf::Label h197 = it196.label;
                      const zf::S t198 = it196.target;
                      const zf::Path hp252 = zf::Path::one(h197);
                      const zf::Path p253 = zf::Path::cat(K8, hp252);
                      const zf::S s254 = zf::mat(st, zf::uni(zf::base(s251), zf::single(st, p253)));
                      zf::S s201;
                      {
                        zf::Acc acc205(st);
                        for (zf::Arcs it202(st, t198); it202.next();) {
                          rt.tick();
                          const zf::Label h203 = it202.label;
                          const zf::S t204 = it202.target;
                          const zf::Path hp255 = zf::Path::one(h203);
                          const zf::Path p256 = zf::Path::cat(K9, hp255);
                          const zf::S s257 = zf::mat(st, zf::uni(zf::base(s254), zf::single(st, p256)));
                          zf::S s207;
                          {
                            zf::Acc acc211(st);
                            for (zf::Arcs it208(st, t204); it208.next();) {
                              rt.tick();
                              const zf::Label h209 = it208.label;
                              const zf::S t210 = it208.target;
                              const zf::Path hp258 = zf::Path::one(h209);
                              const zf::Path p259 = zf::Path::cat(K10, hp258);
                              const zf::S s260 = zf::mat(st, zf::uni(zf::base(s257), zf::single(st, p259)));
                              zf::S s213;
                              {
                                zf::Acc acc217(st);
                                for (zf::Arcs it214(st, t210); it214.next();) {
                                  rt.tick();
                                  const zf::Label h215 = it214.label;
                                  const zf::S t216 = it214.target;
                                  const zf::Path hp261 = zf::Path::one(h215);
                                  const zf::Path p262 = zf::Path::cat(K11, hp261);
                                  const zf::S s263 = zf::mat(st, zf::uni(zf::base(s260), zf::single(st, p262)));
                                  zf::S s219;
                                  {
                                    zf::Acc acc223(st);
                                    for (zf::Arcs it220(st, t216); it220.next();) {
                                      rt.tick();
                                      const zf::Label h221 = it220.label;
                                      const zf::S t222 = it220.target;
                                      const zf::Path hp264 = zf::Path::one(h221);
                                      const zf::Path p265 = zf::Path::cat(K12, hp264);
                                      const zf::S s266 = zf::mat(st, zf::uni(zf::base(s263), zf::single(st, p265)));
                                      zf::S s225;
                                      {
                                        zf::Acc acc229(st);
                                        for (zf::Arcs it226(st, t222); it226.next();) {
                                          rt.tick();
                                          const zf::Label h227 = it226.label;
                                          const zf::S t228 = it226.target;
                                          zf::S s231;
                                          {
                                            zf::Acc acc235(st);
                                            for (zf::Arcs it232(st, t228); it232.next();) {
                                              rt.tick();
                                              const zf::Label h233 = it232.label;
                                              const zf::S t234 = it232.target;
                                              const zf::Path hp237 = zf::Path::one(h233);
                                              const zf::Path p238 = zf::Path::cat(K13, hp237);
                                              const zf::S r236 = zf::mat(st, zf::single(st, p238));
                                              acc235.add(r236);
                                            }
                                            s231 = acc235.done();
                                          }
                                          const zf::Path hp267 = zf::Path::one(h227);
                                          zf::S s239 = zf::kEmpty;
                                          if (zf::has_groups(st, t228)) {
                                            const zf::Path p268 = zf::Path::cat(K14, hp267);
                                            s239 = zf::mat(st, zf::uni(zf::base(s266), zf::single(st, p268)));
                                          }
                                          const zf::S r230 = zf::mat(st, zf::uni(zf::base(s231), zf::base(s239)));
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
  return s171;
}
static zf::S f309(zf::Rt& rt, zf::S q295, zf::S q308) {
  zf::Store& st = rt.st;
  zf::S s310;
  {
    zf::Acc acc314(st);
    for (zf::Arcs it311(st, q295); it311.next();) {
      rt.tick();
      const zf::Label h312 = it311.label;
      const zf::S t313 = it311.target;
      const zf::Path hp379 = zf::Path::one(h312);
      const zf::Path p380 = zf::Path::cat(K0, hp379);
      const zf::S s381 = zf::mat(st, zf::uni(zf::base(q308), zf::single(st, p380)));
      zf::S s316;
      {
        zf::Acc acc320(st);
        for (zf::Arcs it317(st, t313); it317.next();) {
          rt.tick();
          const zf::Label h318 = it317.label;
          const zf::S t319 = it317.target;
          const zf::Path hp382 = zf::Path::one(h318);
          const zf::Path p383 = zf::Path::cat(K5, hp382);
          const zf::S s384 = zf::mat(st, zf::uni(zf::base(s381), zf::single(st, p383)));
          zf::S s322;
          {
            zf::Acc acc326(st);
            for (zf::Arcs it323(st, t319); it323.next();) {
              rt.tick();
              const zf::Label h324 = it323.label;
              const zf::S t325 = it323.target;
              const zf::Path hp385 = zf::Path::one(h324);
              const zf::Path p386 = zf::Path::cat(K6, hp385);
              const zf::S s387 = zf::mat(st, zf::uni(zf::base(s384), zf::single(st, p386)));
              zf::S s328;
              {
                zf::Acc acc332(st);
                for (zf::Arcs it329(st, t325); it329.next();) {
                  rt.tick();
                  const zf::Label h330 = it329.label;
                  const zf::S t331 = it329.target;
                  const zf::Path hp388 = zf::Path::one(h330);
                  const zf::Path p389 = zf::Path::cat(K7, hp388);
                  const zf::S s390 = zf::mat(st, zf::uni(zf::base(s387), zf::single(st, p389)));
                  zf::S s334;
                  {
                    zf::Acc acc338(st);
                    for (zf::Arcs it335(st, t331); it335.next();) {
                      rt.tick();
                      const zf::Label h336 = it335.label;
                      const zf::S t337 = it335.target;
                      const zf::Path hp391 = zf::Path::one(h336);
                      const zf::Path p392 = zf::Path::cat(K8, hp391);
                      const zf::S s393 = zf::mat(st, zf::uni(zf::base(s390), zf::single(st, p392)));
                      zf::S s340;
                      {
                        zf::Acc acc344(st);
                        for (zf::Arcs it341(st, t337); it341.next();) {
                          rt.tick();
                          const zf::Label h342 = it341.label;
                          const zf::S t343 = it341.target;
                          const zf::Path hp394 = zf::Path::one(h342);
                          const zf::Path p395 = zf::Path::cat(K9, hp394);
                          const zf::S s396 = zf::mat(st, zf::uni(zf::base(s393), zf::single(st, p395)));
                          zf::S s346;
                          {
                            zf::Acc acc350(st);
                            for (zf::Arcs it347(st, t343); it347.next();) {
                              rt.tick();
                              const zf::Label h348 = it347.label;
                              const zf::S t349 = it347.target;
                              const zf::Path hp397 = zf::Path::one(h348);
                              const zf::Path p398 = zf::Path::cat(K10, hp397);
                              const zf::S s399 = zf::mat(st, zf::uni(zf::base(s396), zf::single(st, p398)));
                              zf::S s352;
                              {
                                zf::Acc acc356(st);
                                for (zf::Arcs it353(st, t349); it353.next();) {
                                  rt.tick();
                                  const zf::Label h354 = it353.label;
                                  const zf::S t355 = it353.target;
                                  const zf::Path hp400 = zf::Path::one(h354);
                                  const zf::Path p401 = zf::Path::cat(K11, hp400);
                                  const zf::S s402 = zf::mat(st, zf::uni(zf::base(s399), zf::single(st, p401)));
                                  zf::S s358;
                                  {
                                    zf::Acc acc362(st);
                                    for (zf::Arcs it359(st, t355); it359.next();) {
                                      rt.tick();
                                      const zf::Label h360 = it359.label;
                                      const zf::S t361 = it359.target;
                                      const zf::Path hp403 = zf::Path::one(h360);
                                      const zf::Path p404 = zf::Path::cat(K12, hp403);
                                      const zf::S s405 = zf::mat(st, zf::uni(zf::base(s402), zf::single(st, p404)));
                                      zf::S s364;
                                      {
                                        zf::Acc acc368(st);
                                        for (zf::Arcs it365(st, t361); it365.next();) {
                                          rt.tick();
                                          const zf::Label h366 = it365.label;
                                          const zf::S t367 = it365.target;
                                          zf::S s370;
                                          {
                                            zf::Acc acc374(st);
                                            for (zf::Arcs it371(st, t367); it371.next();) {
                                              rt.tick();
                                              const zf::Label h372 = it371.label;
                                              const zf::S t373 = it371.target;
                                              const zf::Path hp376 = zf::Path::one(h372);
                                              const zf::Path p377 = zf::Path::cat(K13, hp376);
                                              const zf::S r375 = zf::mat(st, zf::single(st, p377));
                                              acc374.add(r375);
                                            }
                                            s370 = acc374.done();
                                          }
                                          const zf::Path hp406 = zf::Path::one(h366);
                                          zf::S s378 = zf::kEmpty;
                                          if (zf::has_groups(st, t367)) {
                                            const zf::Path p407 = zf::Path::cat(K14, hp406);
                                            s378 = zf::mat(st, zf::uni(zf::base(s405), zf::single(st, p407)));
                                          }
                                          const zf::S r369 = zf::mat(st, zf::uni(zf::base(s370), zf::base(s378)));
                                          acc368.add(r369);
                                        }
                                        s364 = acc368.done();
                                      }
                                      const zf::S r363 = s364;
                                      acc362.add(r363);
                                    }
                                    s358 = acc362.done();
                                  }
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
                          const zf::S r345 = s346;
                          acc344.add(r345);
                        }
                        s340 = acc344.done();
                      }
                      const zf::S r339 = s340;
                      acc338.add(r339);
                    }
                    s334 = acc338.done();
                  }
                  const zf::S r333 = s334;
                  acc332.add(r333);
                }
                s328 = acc332.done();
              }
              const zf::S r327 = s328;
              acc326.add(r327);
            }
            s322 = acc326.done();
          }
          const zf::S r321 = s322;
          acc320.add(r321);
        }
        s316 = acc320.done();
      }
      const zf::S r315 = s316;
      acc314.add(r315);
    }
    s310 = acc314.done();
  }
  return s310;
}
static zf::S f448(zf::Rt& rt, zf::S q434, zf::S q447) {
  zf::Store& st = rt.st;
  zf::S s449;
  {
    zf::Acc acc453(st);
    for (zf::Arcs it450(st, q434); it450.next();) {
      rt.tick();
      const zf::Label h451 = it450.label;
      const zf::S t452 = it450.target;
      const zf::Path hp518 = zf::Path::one(h451);
      const zf::Path p519 = zf::Path::cat(K0, hp518);
      const zf::S s520 = zf::mat(st, zf::uni(zf::base(q447), zf::single(st, p519)));
      zf::S s455;
      {
        zf::Acc acc459(st);
        for (zf::Arcs it456(st, t452); it456.next();) {
          rt.tick();
          const zf::Label h457 = it456.label;
          const zf::S t458 = it456.target;
          const zf::Path hp521 = zf::Path::one(h457);
          const zf::Path p522 = zf::Path::cat(K5, hp521);
          const zf::S s523 = zf::mat(st, zf::uni(zf::base(s520), zf::single(st, p522)));
          zf::S s461;
          {
            zf::Acc acc465(st);
            for (zf::Arcs it462(st, t458); it462.next();) {
              rt.tick();
              const zf::Label h463 = it462.label;
              const zf::S t464 = it462.target;
              const zf::Path hp524 = zf::Path::one(h463);
              const zf::Path p525 = zf::Path::cat(K6, hp524);
              const zf::S s526 = zf::mat(st, zf::uni(zf::base(s523), zf::single(st, p525)));
              zf::S s467;
              {
                zf::Acc acc471(st);
                for (zf::Arcs it468(st, t464); it468.next();) {
                  rt.tick();
                  const zf::Label h469 = it468.label;
                  const zf::S t470 = it468.target;
                  const zf::Path hp527 = zf::Path::one(h469);
                  const zf::Path p528 = zf::Path::cat(K7, hp527);
                  const zf::S s529 = zf::mat(st, zf::uni(zf::base(s526), zf::single(st, p528)));
                  zf::S s473;
                  {
                    zf::Acc acc477(st);
                    for (zf::Arcs it474(st, t470); it474.next();) {
                      rt.tick();
                      const zf::Label h475 = it474.label;
                      const zf::S t476 = it474.target;
                      const zf::Path hp530 = zf::Path::one(h475);
                      const zf::Path p531 = zf::Path::cat(K8, hp530);
                      const zf::S s532 = zf::mat(st, zf::uni(zf::base(s529), zf::single(st, p531)));
                      zf::S s479;
                      {
                        zf::Acc acc483(st);
                        for (zf::Arcs it480(st, t476); it480.next();) {
                          rt.tick();
                          const zf::Label h481 = it480.label;
                          const zf::S t482 = it480.target;
                          const zf::Path hp533 = zf::Path::one(h481);
                          const zf::Path p534 = zf::Path::cat(K9, hp533);
                          const zf::S s535 = zf::mat(st, zf::uni(zf::base(s532), zf::single(st, p534)));
                          zf::S s485;
                          {
                            zf::Acc acc489(st);
                            for (zf::Arcs it486(st, t482); it486.next();) {
                              rt.tick();
                              const zf::Label h487 = it486.label;
                              const zf::S t488 = it486.target;
                              const zf::Path hp536 = zf::Path::one(h487);
                              const zf::Path p537 = zf::Path::cat(K10, hp536);
                              const zf::S s538 = zf::mat(st, zf::uni(zf::base(s535), zf::single(st, p537)));
                              zf::S s491;
                              {
                                zf::Acc acc495(st);
                                for (zf::Arcs it492(st, t488); it492.next();) {
                                  rt.tick();
                                  const zf::Label h493 = it492.label;
                                  const zf::S t494 = it492.target;
                                  const zf::Path hp539 = zf::Path::one(h493);
                                  const zf::Path p540 = zf::Path::cat(K11, hp539);
                                  const zf::S s541 = zf::mat(st, zf::uni(zf::base(s538), zf::single(st, p540)));
                                  zf::S s497;
                                  {
                                    zf::Acc acc501(st);
                                    for (zf::Arcs it498(st, t494); it498.next();) {
                                      rt.tick();
                                      const zf::Label h499 = it498.label;
                                      const zf::S t500 = it498.target;
                                      const zf::Path hp542 = zf::Path::one(h499);
                                      const zf::Path p543 = zf::Path::cat(K12, hp542);
                                      const zf::S s544 = zf::mat(st, zf::uni(zf::base(s541), zf::single(st, p543)));
                                      zf::S s503;
                                      {
                                        zf::Acc acc507(st);
                                        for (zf::Arcs it504(st, t500); it504.next();) {
                                          rt.tick();
                                          const zf::Label h505 = it504.label;
                                          const zf::S t506 = it504.target;
                                          zf::S s509;
                                          {
                                            zf::Acc acc513(st);
                                            for (zf::Arcs it510(st, t506); it510.next();) {
                                              rt.tick();
                                              const zf::Label h511 = it510.label;
                                              const zf::S t512 = it510.target;
                                              const zf::Path hp515 = zf::Path::one(h511);
                                              const zf::Path p516 = zf::Path::cat(K13, hp515);
                                              const zf::S r514 = zf::mat(st, zf::single(st, p516));
                                              acc513.add(r514);
                                            }
                                            s509 = acc513.done();
                                          }
                                          const zf::Path hp545 = zf::Path::one(h505);
                                          zf::S s517 = zf::kEmpty;
                                          if (zf::has_groups(st, t506)) {
                                            const zf::Path p546 = zf::Path::cat(K14, hp545);
                                            s517 = zf::mat(st, zf::uni(zf::base(s544), zf::single(st, p546)));
                                          }
                                          const zf::S r508 = zf::mat(st, zf::uni(zf::base(s509), zf::base(s517)));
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
                          const zf::S r484 = s485;
                          acc483.add(r484);
                        }
                        s479 = acc483.done();
                      }
                      const zf::S r478 = s479;
                      acc477.add(r478);
                    }
                    s473 = acc477.done();
                  }
                  const zf::S r472 = s473;
                  acc471.add(r472);
                }
                s467 = acc471.done();
              }
              const zf::S r466 = s467;
              acc465.add(r466);
            }
            s461 = acc465.done();
          }
          const zf::S r460 = s461;
          acc459.add(r460);
        }
        s455 = acc459.done();
      }
      const zf::S r454 = s455;
      acc453.add(r454);
    }
    s449 = acc453.done();
  }
  return s449;
}
static zf::S f587(zf::Rt& rt, zf::S q573, zf::S q586) {
  zf::Store& st = rt.st;
  zf::S s588;
  {
    zf::Acc acc592(st);
    for (zf::Arcs it589(st, q573); it589.next();) {
      rt.tick();
      const zf::Label h590 = it589.label;
      const zf::S t591 = it589.target;
      const zf::Path hp657 = zf::Path::one(h590);
      const zf::Path p658 = zf::Path::cat(K0, hp657);
      const zf::S s659 = zf::mat(st, zf::uni(zf::base(q586), zf::single(st, p658)));
      zf::S s594;
      {
        zf::Acc acc598(st);
        for (zf::Arcs it595(st, t591); it595.next();) {
          rt.tick();
          const zf::Label h596 = it595.label;
          const zf::S t597 = it595.target;
          const zf::Path hp660 = zf::Path::one(h596);
          const zf::Path p661 = zf::Path::cat(K5, hp660);
          const zf::S s662 = zf::mat(st, zf::uni(zf::base(s659), zf::single(st, p661)));
          zf::S s600;
          {
            zf::Acc acc604(st);
            for (zf::Arcs it601(st, t597); it601.next();) {
              rt.tick();
              const zf::Label h602 = it601.label;
              const zf::S t603 = it601.target;
              const zf::Path hp663 = zf::Path::one(h602);
              const zf::Path p664 = zf::Path::cat(K6, hp663);
              const zf::S s665 = zf::mat(st, zf::uni(zf::base(s662), zf::single(st, p664)));
              zf::S s606;
              {
                zf::Acc acc610(st);
                for (zf::Arcs it607(st, t603); it607.next();) {
                  rt.tick();
                  const zf::Label h608 = it607.label;
                  const zf::S t609 = it607.target;
                  const zf::Path hp666 = zf::Path::one(h608);
                  const zf::Path p667 = zf::Path::cat(K7, hp666);
                  const zf::S s668 = zf::mat(st, zf::uni(zf::base(s665), zf::single(st, p667)));
                  zf::S s612;
                  {
                    zf::Acc acc616(st);
                    for (zf::Arcs it613(st, t609); it613.next();) {
                      rt.tick();
                      const zf::Label h614 = it613.label;
                      const zf::S t615 = it613.target;
                      const zf::Path hp669 = zf::Path::one(h614);
                      const zf::Path p670 = zf::Path::cat(K8, hp669);
                      const zf::S s671 = zf::mat(st, zf::uni(zf::base(s668), zf::single(st, p670)));
                      zf::S s618;
                      {
                        zf::Acc acc622(st);
                        for (zf::Arcs it619(st, t615); it619.next();) {
                          rt.tick();
                          const zf::Label h620 = it619.label;
                          const zf::S t621 = it619.target;
                          const zf::Path hp672 = zf::Path::one(h620);
                          const zf::Path p673 = zf::Path::cat(K9, hp672);
                          const zf::S s674 = zf::mat(st, zf::uni(zf::base(s671), zf::single(st, p673)));
                          zf::S s624;
                          {
                            zf::Acc acc628(st);
                            for (zf::Arcs it625(st, t621); it625.next();) {
                              rt.tick();
                              const zf::Label h626 = it625.label;
                              const zf::S t627 = it625.target;
                              const zf::Path hp675 = zf::Path::one(h626);
                              const zf::Path p676 = zf::Path::cat(K10, hp675);
                              const zf::S s677 = zf::mat(st, zf::uni(zf::base(s674), zf::single(st, p676)));
                              zf::S s630;
                              {
                                zf::Acc acc634(st);
                                for (zf::Arcs it631(st, t627); it631.next();) {
                                  rt.tick();
                                  const zf::Label h632 = it631.label;
                                  const zf::S t633 = it631.target;
                                  const zf::Path hp678 = zf::Path::one(h632);
                                  const zf::Path p679 = zf::Path::cat(K11, hp678);
                                  const zf::S s680 = zf::mat(st, zf::uni(zf::base(s677), zf::single(st, p679)));
                                  zf::S s636;
                                  {
                                    zf::Acc acc640(st);
                                    for (zf::Arcs it637(st, t633); it637.next();) {
                                      rt.tick();
                                      const zf::Label h638 = it637.label;
                                      const zf::S t639 = it637.target;
                                      const zf::Path hp681 = zf::Path::one(h638);
                                      const zf::Path p682 = zf::Path::cat(K12, hp681);
                                      const zf::S s683 = zf::mat(st, zf::uni(zf::base(s680), zf::single(st, p682)));
                                      zf::S s642;
                                      {
                                        zf::Acc acc646(st);
                                        for (zf::Arcs it643(st, t639); it643.next();) {
                                          rt.tick();
                                          const zf::Label h644 = it643.label;
                                          const zf::S t645 = it643.target;
                                          zf::S s648;
                                          {
                                            zf::Acc acc652(st);
                                            for (zf::Arcs it649(st, t645); it649.next();) {
                                              rt.tick();
                                              const zf::Label h650 = it649.label;
                                              const zf::S t651 = it649.target;
                                              const zf::Path hp654 = zf::Path::one(h650);
                                              const zf::Path p655 = zf::Path::cat(K13, hp654);
                                              const zf::S r653 = zf::mat(st, zf::single(st, p655));
                                              acc652.add(r653);
                                            }
                                            s648 = acc652.done();
                                          }
                                          const zf::Path hp684 = zf::Path::one(h644);
                                          zf::S s656 = zf::kEmpty;
                                          if (zf::has_groups(st, t645)) {
                                            const zf::Path p685 = zf::Path::cat(K14, hp684);
                                            s656 = zf::mat(st, zf::uni(zf::base(s683), zf::single(st, p685)));
                                          }
                                          const zf::S r647 = zf::mat(st, zf::uni(zf::base(s648), zf::base(s656)));
                                          acc646.add(r647);
                                        }
                                        s642 = acc646.done();
                                      }
                                      const zf::S r641 = s642;
                                      acc640.add(r641);
                                    }
                                    s636 = acc640.done();
                                  }
                                  const zf::S r635 = s636;
                                  acc634.add(r635);
                                }
                                s630 = acc634.done();
                              }
                              const zf::S r629 = s630;
                              acc628.add(r629);
                            }
                            s624 = acc628.done();
                          }
                          const zf::S r623 = s624;
                          acc622.add(r623);
                        }
                        s618 = acc622.done();
                      }
                      const zf::S r617 = s618;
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
          const zf::S r599 = s600;
          acc598.add(r599);
        }
        s594 = acc598.done();
      }
      const zf::S r593 = s594;
      acc592.add(r593);
    }
    s588 = acc592.done();
  }
  return s588;
}
static zf::S f726(zf::Rt& rt, zf::S q712, zf::S q725) {
  zf::Store& st = rt.st;
  zf::S s727;
  {
    zf::Acc acc731(st);
    for (zf::Arcs it728(st, q712); it728.next();) {
      rt.tick();
      const zf::Label h729 = it728.label;
      const zf::S t730 = it728.target;
      const zf::Path hp796 = zf::Path::one(h729);
      const zf::Path p797 = zf::Path::cat(K0, hp796);
      const zf::S s798 = zf::mat(st, zf::uni(zf::base(q725), zf::single(st, p797)));
      zf::S s733;
      {
        zf::Acc acc737(st);
        for (zf::Arcs it734(st, t730); it734.next();) {
          rt.tick();
          const zf::Label h735 = it734.label;
          const zf::S t736 = it734.target;
          const zf::Path hp799 = zf::Path::one(h735);
          const zf::Path p800 = zf::Path::cat(K5, hp799);
          const zf::S s801 = zf::mat(st, zf::uni(zf::base(s798), zf::single(st, p800)));
          zf::S s739;
          {
            zf::Acc acc743(st);
            for (zf::Arcs it740(st, t736); it740.next();) {
              rt.tick();
              const zf::Label h741 = it740.label;
              const zf::S t742 = it740.target;
              const zf::Path hp802 = zf::Path::one(h741);
              const zf::Path p803 = zf::Path::cat(K6, hp802);
              const zf::S s804 = zf::mat(st, zf::uni(zf::base(s801), zf::single(st, p803)));
              zf::S s745;
              {
                zf::Acc acc749(st);
                for (zf::Arcs it746(st, t742); it746.next();) {
                  rt.tick();
                  const zf::Label h747 = it746.label;
                  const zf::S t748 = it746.target;
                  const zf::Path hp805 = zf::Path::one(h747);
                  const zf::Path p806 = zf::Path::cat(K7, hp805);
                  const zf::S s807 = zf::mat(st, zf::uni(zf::base(s804), zf::single(st, p806)));
                  zf::S s751;
                  {
                    zf::Acc acc755(st);
                    for (zf::Arcs it752(st, t748); it752.next();) {
                      rt.tick();
                      const zf::Label h753 = it752.label;
                      const zf::S t754 = it752.target;
                      const zf::Path hp808 = zf::Path::one(h753);
                      const zf::Path p809 = zf::Path::cat(K8, hp808);
                      const zf::S s810 = zf::mat(st, zf::uni(zf::base(s807), zf::single(st, p809)));
                      zf::S s757;
                      {
                        zf::Acc acc761(st);
                        for (zf::Arcs it758(st, t754); it758.next();) {
                          rt.tick();
                          const zf::Label h759 = it758.label;
                          const zf::S t760 = it758.target;
                          const zf::Path hp811 = zf::Path::one(h759);
                          const zf::Path p812 = zf::Path::cat(K9, hp811);
                          const zf::S s813 = zf::mat(st, zf::uni(zf::base(s810), zf::single(st, p812)));
                          zf::S s763;
                          {
                            zf::Acc acc767(st);
                            for (zf::Arcs it764(st, t760); it764.next();) {
                              rt.tick();
                              const zf::Label h765 = it764.label;
                              const zf::S t766 = it764.target;
                              const zf::Path hp814 = zf::Path::one(h765);
                              const zf::Path p815 = zf::Path::cat(K10, hp814);
                              const zf::S s816 = zf::mat(st, zf::uni(zf::base(s813), zf::single(st, p815)));
                              zf::S s769;
                              {
                                zf::Acc acc773(st);
                                for (zf::Arcs it770(st, t766); it770.next();) {
                                  rt.tick();
                                  const zf::Label h771 = it770.label;
                                  const zf::S t772 = it770.target;
                                  const zf::Path hp817 = zf::Path::one(h771);
                                  const zf::Path p818 = zf::Path::cat(K11, hp817);
                                  const zf::S s819 = zf::mat(st, zf::uni(zf::base(s816), zf::single(st, p818)));
                                  zf::S s775;
                                  {
                                    zf::Acc acc779(st);
                                    for (zf::Arcs it776(st, t772); it776.next();) {
                                      rt.tick();
                                      const zf::Label h777 = it776.label;
                                      const zf::S t778 = it776.target;
                                      const zf::Path hp820 = zf::Path::one(h777);
                                      const zf::Path p821 = zf::Path::cat(K12, hp820);
                                      const zf::S s822 = zf::mat(st, zf::uni(zf::base(s819), zf::single(st, p821)));
                                      zf::S s781;
                                      {
                                        zf::Acc acc785(st);
                                        for (zf::Arcs it782(st, t778); it782.next();) {
                                          rt.tick();
                                          const zf::Label h783 = it782.label;
                                          const zf::S t784 = it782.target;
                                          zf::S s787;
                                          {
                                            zf::Acc acc791(st);
                                            for (zf::Arcs it788(st, t784); it788.next();) {
                                              rt.tick();
                                              const zf::Label h789 = it788.label;
                                              const zf::S t790 = it788.target;
                                              const zf::Path hp793 = zf::Path::one(h789);
                                              const zf::Path p794 = zf::Path::cat(K13, hp793);
                                              const zf::S r792 = zf::mat(st, zf::single(st, p794));
                                              acc791.add(r792);
                                            }
                                            s787 = acc791.done();
                                          }
                                          const zf::Path hp823 = zf::Path::one(h783);
                                          zf::S s795 = zf::kEmpty;
                                          if (zf::has_groups(st, t784)) {
                                            const zf::Path p824 = zf::Path::cat(K14, hp823);
                                            s795 = zf::mat(st, zf::uni(zf::base(s822), zf::single(st, p824)));
                                          }
                                          const zf::S r786 = zf::mat(st, zf::uni(zf::base(s787), zf::base(s795)));
                                          acc785.add(r786);
                                        }
                                        s781 = acc785.done();
                                      }
                                      const zf::S r780 = s781;
                                      acc779.add(r780);
                                    }
                                    s775 = acc779.done();
                                  }
                                  const zf::S r774 = s775;
                                  acc773.add(r774);
                                }
                                s769 = acc773.done();
                              }
                              const zf::S r768 = s769;
                              acc767.add(r768);
                            }
                            s763 = acc767.done();
                          }
                          const zf::S r762 = s763;
                          acc761.add(r762);
                        }
                        s757 = acc761.done();
                      }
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
              const zf::S r744 = s745;
              acc743.add(r744);
            }
            s739 = acc743.done();
          }
          const zf::S r738 = s739;
          acc737.add(r738);
        }
        s733 = acc737.done();
      }
      const zf::S r732 = s733;
      acc731.add(r732);
    }
    s727 = acc731.done();
  }
  return s727;
}
static zf::S f865(zf::Rt& rt, zf::S q851, zf::S q864) {
  zf::Store& st = rt.st;
  zf::S s866;
  {
    zf::Acc acc870(st);
    for (zf::Arcs it867(st, q851); it867.next();) {
      rt.tick();
      const zf::Label h868 = it867.label;
      const zf::S t869 = it867.target;
      const zf::Path hp935 = zf::Path::one(h868);
      const zf::Path p936 = zf::Path::cat(K4, hp935);
      const zf::S s937 = zf::mat(st, zf::uni(zf::base(q864), zf::single(st, p936)));
      zf::S s872;
      {
        zf::Acc acc876(st);
        for (zf::Arcs it873(st, t869); it873.next();) {
          rt.tick();
          const zf::Label h874 = it873.label;
          const zf::S t875 = it873.target;
          const zf::Path hp938 = zf::Path::one(h874);
          const zf::Path p939 = zf::Path::cat(K5, hp938);
          const zf::S s940 = zf::mat(st, zf::uni(zf::base(s937), zf::single(st, p939)));
          zf::S s878;
          {
            zf::Acc acc882(st);
            for (zf::Arcs it879(st, t875); it879.next();) {
              rt.tick();
              const zf::Label h880 = it879.label;
              const zf::S t881 = it879.target;
              const zf::Path hp941 = zf::Path::one(h880);
              const zf::Path p942 = zf::Path::cat(K6, hp941);
              const zf::S s943 = zf::mat(st, zf::uni(zf::base(s940), zf::single(st, p942)));
              zf::S s884;
              {
                zf::Acc acc888(st);
                for (zf::Arcs it885(st, t881); it885.next();) {
                  rt.tick();
                  const zf::Label h886 = it885.label;
                  const zf::S t887 = it885.target;
                  const zf::Path hp944 = zf::Path::one(h886);
                  const zf::Path p945 = zf::Path::cat(K7, hp944);
                  const zf::S s946 = zf::mat(st, zf::uni(zf::base(s943), zf::single(st, p945)));
                  zf::S s890;
                  {
                    zf::Acc acc894(st);
                    for (zf::Arcs it891(st, t887); it891.next();) {
                      rt.tick();
                      const zf::Label h892 = it891.label;
                      const zf::S t893 = it891.target;
                      const zf::Path hp947 = zf::Path::one(h892);
                      const zf::Path p948 = zf::Path::cat(K8, hp947);
                      const zf::S s949 = zf::mat(st, zf::uni(zf::base(s946), zf::single(st, p948)));
                      zf::S s896;
                      {
                        zf::Acc acc900(st);
                        for (zf::Arcs it897(st, t893); it897.next();) {
                          rt.tick();
                          const zf::Label h898 = it897.label;
                          const zf::S t899 = it897.target;
                          const zf::Path hp950 = zf::Path::one(h898);
                          const zf::Path p951 = zf::Path::cat(K9, hp950);
                          const zf::S s952 = zf::mat(st, zf::uni(zf::base(s949), zf::single(st, p951)));
                          zf::S s902;
                          {
                            zf::Acc acc906(st);
                            for (zf::Arcs it903(st, t899); it903.next();) {
                              rt.tick();
                              const zf::Label h904 = it903.label;
                              const zf::S t905 = it903.target;
                              const zf::Path hp953 = zf::Path::one(h904);
                              const zf::Path p954 = zf::Path::cat(K10, hp953);
                              const zf::S s955 = zf::mat(st, zf::uni(zf::base(s952), zf::single(st, p954)));
                              zf::S s908;
                              {
                                zf::Acc acc912(st);
                                for (zf::Arcs it909(st, t905); it909.next();) {
                                  rt.tick();
                                  const zf::Label h910 = it909.label;
                                  const zf::S t911 = it909.target;
                                  const zf::Path hp956 = zf::Path::one(h910);
                                  const zf::Path p957 = zf::Path::cat(K11, hp956);
                                  const zf::S s958 = zf::mat(st, zf::uni(zf::base(s955), zf::single(st, p957)));
                                  zf::S s914;
                                  {
                                    zf::Acc acc918(st);
                                    for (zf::Arcs it915(st, t911); it915.next();) {
                                      rt.tick();
                                      const zf::Label h916 = it915.label;
                                      const zf::S t917 = it915.target;
                                      const zf::Path hp959 = zf::Path::one(h916);
                                      const zf::Path p960 = zf::Path::cat(K12, hp959);
                                      const zf::S s961 = zf::mat(st, zf::uni(zf::base(s958), zf::single(st, p960)));
                                      zf::S s920;
                                      {
                                        zf::Acc acc924(st);
                                        for (zf::Arcs it921(st, t917); it921.next();) {
                                          rt.tick();
                                          const zf::Label h922 = it921.label;
                                          const zf::S t923 = it921.target;
                                          zf::S s926;
                                          {
                                            zf::Acc acc930(st);
                                            for (zf::Arcs it927(st, t923); it927.next();) {
                                              rt.tick();
                                              const zf::Label h928 = it927.label;
                                              const zf::S t929 = it927.target;
                                              const zf::Path hp932 = zf::Path::one(h928);
                                              const zf::Path p933 = zf::Path::cat(K13, hp932);
                                              const zf::S r931 = zf::mat(st, zf::single(st, p933));
                                              acc930.add(r931);
                                            }
                                            s926 = acc930.done();
                                          }
                                          const zf::Path hp962 = zf::Path::one(h922);
                                          zf::S s934 = zf::kEmpty;
                                          if (zf::has_groups(st, t923)) {
                                            const zf::Path p963 = zf::Path::cat(K14, hp962);
                                            s934 = zf::mat(st, zf::uni(zf::base(s961), zf::single(st, p963)));
                                          }
                                          const zf::S r925 = zf::mat(st, zf::uni(zf::base(s926), zf::base(s934)));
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
      const zf::S r871 = s872;
      acc870.add(r871);
    }
    s866 = acc870.done();
  }
  return s866;
}
static zf::S f1004(zf::Rt& rt, zf::S q990, zf::S q1003) {
  zf::Store& st = rt.st;
  zf::S s1005;
  {
    zf::Acc acc1009(st);
    for (zf::Arcs it1006(st, q990); it1006.next();) {
      rt.tick();
      const zf::Label h1007 = it1006.label;
      const zf::S t1008 = it1006.target;
      const zf::Path hp1074 = zf::Path::one(h1007);
      const zf::Path p1075 = zf::Path::cat(K4, hp1074);
      const zf::S s1076 = zf::mat(st, zf::uni(zf::base(q1003), zf::single(st, p1075)));
      zf::S s1011;
      {
        zf::Acc acc1015(st);
        for (zf::Arcs it1012(st, t1008); it1012.next();) {
          rt.tick();
          const zf::Label h1013 = it1012.label;
          const zf::S t1014 = it1012.target;
          const zf::Path hp1077 = zf::Path::one(h1013);
          const zf::Path p1078 = zf::Path::cat(K0, hp1077);
          const zf::S s1079 = zf::mat(st, zf::uni(zf::base(s1076), zf::single(st, p1078)));
          zf::S s1017;
          {
            zf::Acc acc1021(st);
            for (zf::Arcs it1018(st, t1014); it1018.next();) {
              rt.tick();
              const zf::Label h1019 = it1018.label;
              const zf::S t1020 = it1018.target;
              const zf::Path hp1080 = zf::Path::one(h1019);
              const zf::Path p1081 = zf::Path::cat(K6, hp1080);
              const zf::S s1082 = zf::mat(st, zf::uni(zf::base(s1079), zf::single(st, p1081)));
              zf::S s1023;
              {
                zf::Acc acc1027(st);
                for (zf::Arcs it1024(st, t1020); it1024.next();) {
                  rt.tick();
                  const zf::Label h1025 = it1024.label;
                  const zf::S t1026 = it1024.target;
                  const zf::Path hp1083 = zf::Path::one(h1025);
                  const zf::Path p1084 = zf::Path::cat(K7, hp1083);
                  const zf::S s1085 = zf::mat(st, zf::uni(zf::base(s1082), zf::single(st, p1084)));
                  zf::S s1029;
                  {
                    zf::Acc acc1033(st);
                    for (zf::Arcs it1030(st, t1026); it1030.next();) {
                      rt.tick();
                      const zf::Label h1031 = it1030.label;
                      const zf::S t1032 = it1030.target;
                      const zf::Path hp1086 = zf::Path::one(h1031);
                      const zf::Path p1087 = zf::Path::cat(K8, hp1086);
                      const zf::S s1088 = zf::mat(st, zf::uni(zf::base(s1085), zf::single(st, p1087)));
                      zf::S s1035;
                      {
                        zf::Acc acc1039(st);
                        for (zf::Arcs it1036(st, t1032); it1036.next();) {
                          rt.tick();
                          const zf::Label h1037 = it1036.label;
                          const zf::S t1038 = it1036.target;
                          const zf::Path hp1089 = zf::Path::one(h1037);
                          const zf::Path p1090 = zf::Path::cat(K9, hp1089);
                          const zf::S s1091 = zf::mat(st, zf::uni(zf::base(s1088), zf::single(st, p1090)));
                          zf::S s1041;
                          {
                            zf::Acc acc1045(st);
                            for (zf::Arcs it1042(st, t1038); it1042.next();) {
                              rt.tick();
                              const zf::Label h1043 = it1042.label;
                              const zf::S t1044 = it1042.target;
                              const zf::Path hp1092 = zf::Path::one(h1043);
                              const zf::Path p1093 = zf::Path::cat(K10, hp1092);
                              const zf::S s1094 = zf::mat(st, zf::uni(zf::base(s1091), zf::single(st, p1093)));
                              zf::S s1047;
                              {
                                zf::Acc acc1051(st);
                                for (zf::Arcs it1048(st, t1044); it1048.next();) {
                                  rt.tick();
                                  const zf::Label h1049 = it1048.label;
                                  const zf::S t1050 = it1048.target;
                                  const zf::Path hp1095 = zf::Path::one(h1049);
                                  const zf::Path p1096 = zf::Path::cat(K11, hp1095);
                                  const zf::S s1097 = zf::mat(st, zf::uni(zf::base(s1094), zf::single(st, p1096)));
                                  zf::S s1053;
                                  {
                                    zf::Acc acc1057(st);
                                    for (zf::Arcs it1054(st, t1050); it1054.next();) {
                                      rt.tick();
                                      const zf::Label h1055 = it1054.label;
                                      const zf::S t1056 = it1054.target;
                                      const zf::Path hp1098 = zf::Path::one(h1055);
                                      const zf::Path p1099 = zf::Path::cat(K12, hp1098);
                                      const zf::S s1100 = zf::mat(st, zf::uni(zf::base(s1097), zf::single(st, p1099)));
                                      zf::S s1059;
                                      {
                                        zf::Acc acc1063(st);
                                        for (zf::Arcs it1060(st, t1056); it1060.next();) {
                                          rt.tick();
                                          const zf::Label h1061 = it1060.label;
                                          const zf::S t1062 = it1060.target;
                                          zf::S s1065;
                                          {
                                            zf::Acc acc1069(st);
                                            for (zf::Arcs it1066(st, t1062); it1066.next();) {
                                              rt.tick();
                                              const zf::Label h1067 = it1066.label;
                                              const zf::S t1068 = it1066.target;
                                              const zf::Path hp1071 = zf::Path::one(h1067);
                                              const zf::Path p1072 = zf::Path::cat(K13, hp1071);
                                              const zf::S r1070 = zf::mat(st, zf::single(st, p1072));
                                              acc1069.add(r1070);
                                            }
                                            s1065 = acc1069.done();
                                          }
                                          const zf::Path hp1101 = zf::Path::one(h1061);
                                          zf::S s1073 = zf::kEmpty;
                                          if (zf::has_groups(st, t1062)) {
                                            const zf::Path p1102 = zf::Path::cat(K14, hp1101);
                                            s1073 = zf::mat(st, zf::uni(zf::base(s1100), zf::single(st, p1102)));
                                          }
                                          const zf::S r1064 = zf::mat(st, zf::uni(zf::base(s1065), zf::base(s1073)));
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
                  const zf::S r1028 = s1029;
                  acc1027.add(r1028);
                }
                s1023 = acc1027.done();
              }
              const zf::S r1022 = s1023;
              acc1021.add(r1022);
            }
            s1017 = acc1021.done();
          }
          const zf::S r1016 = s1017;
          acc1015.add(r1016);
        }
        s1011 = acc1015.done();
      }
      const zf::S r1010 = s1011;
      acc1009.add(r1010);
    }
    s1005 = acc1009.done();
  }
  return s1005;
}
static zf::S f1143(zf::Rt& rt, zf::S q1129, zf::S q1142) {
  zf::Store& st = rt.st;
  zf::S s1144;
  {
    zf::Acc acc1148(st);
    for (zf::Arcs it1145(st, q1129); it1145.next();) {
      rt.tick();
      const zf::Label h1146 = it1145.label;
      const zf::S t1147 = it1145.target;
      const zf::Path hp1213 = zf::Path::one(h1146);
      const zf::Path p1214 = zf::Path::cat(K4, hp1213);
      const zf::S s1215 = zf::mat(st, zf::uni(zf::base(q1142), zf::single(st, p1214)));
      zf::S s1150;
      {
        zf::Acc acc1154(st);
        for (zf::Arcs it1151(st, t1147); it1151.next();) {
          rt.tick();
          const zf::Label h1152 = it1151.label;
          const zf::S t1153 = it1151.target;
          const zf::Path hp1216 = zf::Path::one(h1152);
          const zf::Path p1217 = zf::Path::cat(K0, hp1216);
          const zf::S s1218 = zf::mat(st, zf::uni(zf::base(s1215), zf::single(st, p1217)));
          zf::S s1156;
          {
            zf::Acc acc1160(st);
            for (zf::Arcs it1157(st, t1153); it1157.next();) {
              rt.tick();
              const zf::Label h1158 = it1157.label;
              const zf::S t1159 = it1157.target;
              const zf::Path hp1219 = zf::Path::one(h1158);
              const zf::Path p1220 = zf::Path::cat(K5, hp1219);
              const zf::S s1221 = zf::mat(st, zf::uni(zf::base(s1218), zf::single(st, p1220)));
              zf::S s1162;
              {
                zf::Acc acc1166(st);
                for (zf::Arcs it1163(st, t1159); it1163.next();) {
                  rt.tick();
                  const zf::Label h1164 = it1163.label;
                  const zf::S t1165 = it1163.target;
                  const zf::Path hp1222 = zf::Path::one(h1164);
                  const zf::Path p1223 = zf::Path::cat(K7, hp1222);
                  const zf::S s1224 = zf::mat(st, zf::uni(zf::base(s1221), zf::single(st, p1223)));
                  zf::S s1168;
                  {
                    zf::Acc acc1172(st);
                    for (zf::Arcs it1169(st, t1165); it1169.next();) {
                      rt.tick();
                      const zf::Label h1170 = it1169.label;
                      const zf::S t1171 = it1169.target;
                      const zf::Path hp1225 = zf::Path::one(h1170);
                      const zf::Path p1226 = zf::Path::cat(K8, hp1225);
                      const zf::S s1227 = zf::mat(st, zf::uni(zf::base(s1224), zf::single(st, p1226)));
                      zf::S s1174;
                      {
                        zf::Acc acc1178(st);
                        for (zf::Arcs it1175(st, t1171); it1175.next();) {
                          rt.tick();
                          const zf::Label h1176 = it1175.label;
                          const zf::S t1177 = it1175.target;
                          const zf::Path hp1228 = zf::Path::one(h1176);
                          const zf::Path p1229 = zf::Path::cat(K9, hp1228);
                          const zf::S s1230 = zf::mat(st, zf::uni(zf::base(s1227), zf::single(st, p1229)));
                          zf::S s1180;
                          {
                            zf::Acc acc1184(st);
                            for (zf::Arcs it1181(st, t1177); it1181.next();) {
                              rt.tick();
                              const zf::Label h1182 = it1181.label;
                              const zf::S t1183 = it1181.target;
                              const zf::Path hp1231 = zf::Path::one(h1182);
                              const zf::Path p1232 = zf::Path::cat(K10, hp1231);
                              const zf::S s1233 = zf::mat(st, zf::uni(zf::base(s1230), zf::single(st, p1232)));
                              zf::S s1186;
                              {
                                zf::Acc acc1190(st);
                                for (zf::Arcs it1187(st, t1183); it1187.next();) {
                                  rt.tick();
                                  const zf::Label h1188 = it1187.label;
                                  const zf::S t1189 = it1187.target;
                                  const zf::Path hp1234 = zf::Path::one(h1188);
                                  const zf::Path p1235 = zf::Path::cat(K11, hp1234);
                                  const zf::S s1236 = zf::mat(st, zf::uni(zf::base(s1233), zf::single(st, p1235)));
                                  zf::S s1192;
                                  {
                                    zf::Acc acc1196(st);
                                    for (zf::Arcs it1193(st, t1189); it1193.next();) {
                                      rt.tick();
                                      const zf::Label h1194 = it1193.label;
                                      const zf::S t1195 = it1193.target;
                                      const zf::Path hp1237 = zf::Path::one(h1194);
                                      const zf::Path p1238 = zf::Path::cat(K12, hp1237);
                                      const zf::S s1239 = zf::mat(st, zf::uni(zf::base(s1236), zf::single(st, p1238)));
                                      zf::S s1198;
                                      {
                                        zf::Acc acc1202(st);
                                        for (zf::Arcs it1199(st, t1195); it1199.next();) {
                                          rt.tick();
                                          const zf::Label h1200 = it1199.label;
                                          const zf::S t1201 = it1199.target;
                                          zf::S s1204;
                                          {
                                            zf::Acc acc1208(st);
                                            for (zf::Arcs it1205(st, t1201); it1205.next();) {
                                              rt.tick();
                                              const zf::Label h1206 = it1205.label;
                                              const zf::S t1207 = it1205.target;
                                              const zf::Path hp1210 = zf::Path::one(h1206);
                                              const zf::Path p1211 = zf::Path::cat(K13, hp1210);
                                              const zf::S r1209 = zf::mat(st, zf::single(st, p1211));
                                              acc1208.add(r1209);
                                            }
                                            s1204 = acc1208.done();
                                          }
                                          const zf::Path hp1240 = zf::Path::one(h1200);
                                          zf::S s1212 = zf::kEmpty;
                                          if (zf::has_groups(st, t1201)) {
                                            const zf::Path p1241 = zf::Path::cat(K14, hp1240);
                                            s1212 = zf::mat(st, zf::uni(zf::base(s1239), zf::single(st, p1241)));
                                          }
                                          const zf::S r1203 = zf::mat(st, zf::uni(zf::base(s1204), zf::base(s1212)));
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
  return s1144;
}
static zf::S f1282(zf::Rt& rt, zf::S q1268, zf::S q1281) {
  zf::Store& st = rt.st;
  zf::S s1283;
  {
    zf::Acc acc1287(st);
    for (zf::Arcs it1284(st, q1268); it1284.next();) {
      rt.tick();
      const zf::Label h1285 = it1284.label;
      const zf::S t1286 = it1284.target;
      const zf::Path hp1352 = zf::Path::one(h1285);
      const zf::Path p1353 = zf::Path::cat(K4, hp1352);
      const zf::S s1354 = zf::mat(st, zf::uni(zf::base(q1281), zf::single(st, p1353)));
      zf::S s1289;
      {
        zf::Acc acc1293(st);
        for (zf::Arcs it1290(st, t1286); it1290.next();) {
          rt.tick();
          const zf::Label h1291 = it1290.label;
          const zf::S t1292 = it1290.target;
          const zf::Path hp1355 = zf::Path::one(h1291);
          const zf::Path p1356 = zf::Path::cat(K0, hp1355);
          const zf::S s1357 = zf::mat(st, zf::uni(zf::base(s1354), zf::single(st, p1356)));
          zf::S s1295;
          {
            zf::Acc acc1299(st);
            for (zf::Arcs it1296(st, t1292); it1296.next();) {
              rt.tick();
              const zf::Label h1297 = it1296.label;
              const zf::S t1298 = it1296.target;
              const zf::Path hp1358 = zf::Path::one(h1297);
              const zf::Path p1359 = zf::Path::cat(K5, hp1358);
              const zf::S s1360 = zf::mat(st, zf::uni(zf::base(s1357), zf::single(st, p1359)));
              zf::S s1301;
              {
                zf::Acc acc1305(st);
                for (zf::Arcs it1302(st, t1298); it1302.next();) {
                  rt.tick();
                  const zf::Label h1303 = it1302.label;
                  const zf::S t1304 = it1302.target;
                  const zf::Path hp1361 = zf::Path::one(h1303);
                  const zf::Path p1362 = zf::Path::cat(K6, hp1361);
                  const zf::S s1363 = zf::mat(st, zf::uni(zf::base(s1360), zf::single(st, p1362)));
                  zf::S s1307;
                  {
                    zf::Acc acc1311(st);
                    for (zf::Arcs it1308(st, t1304); it1308.next();) {
                      rt.tick();
                      const zf::Label h1309 = it1308.label;
                      const zf::S t1310 = it1308.target;
                      const zf::Path hp1364 = zf::Path::one(h1309);
                      const zf::Path p1365 = zf::Path::cat(K8, hp1364);
                      const zf::S s1366 = zf::mat(st, zf::uni(zf::base(s1363), zf::single(st, p1365)));
                      zf::S s1313;
                      {
                        zf::Acc acc1317(st);
                        for (zf::Arcs it1314(st, t1310); it1314.next();) {
                          rt.tick();
                          const zf::Label h1315 = it1314.label;
                          const zf::S t1316 = it1314.target;
                          const zf::Path hp1367 = zf::Path::one(h1315);
                          const zf::Path p1368 = zf::Path::cat(K9, hp1367);
                          const zf::S s1369 = zf::mat(st, zf::uni(zf::base(s1366), zf::single(st, p1368)));
                          zf::S s1319;
                          {
                            zf::Acc acc1323(st);
                            for (zf::Arcs it1320(st, t1316); it1320.next();) {
                              rt.tick();
                              const zf::Label h1321 = it1320.label;
                              const zf::S t1322 = it1320.target;
                              const zf::Path hp1370 = zf::Path::one(h1321);
                              const zf::Path p1371 = zf::Path::cat(K10, hp1370);
                              const zf::S s1372 = zf::mat(st, zf::uni(zf::base(s1369), zf::single(st, p1371)));
                              zf::S s1325;
                              {
                                zf::Acc acc1329(st);
                                for (zf::Arcs it1326(st, t1322); it1326.next();) {
                                  rt.tick();
                                  const zf::Label h1327 = it1326.label;
                                  const zf::S t1328 = it1326.target;
                                  const zf::Path hp1373 = zf::Path::one(h1327);
                                  const zf::Path p1374 = zf::Path::cat(K11, hp1373);
                                  const zf::S s1375 = zf::mat(st, zf::uni(zf::base(s1372), zf::single(st, p1374)));
                                  zf::S s1331;
                                  {
                                    zf::Acc acc1335(st);
                                    for (zf::Arcs it1332(st, t1328); it1332.next();) {
                                      rt.tick();
                                      const zf::Label h1333 = it1332.label;
                                      const zf::S t1334 = it1332.target;
                                      const zf::Path hp1376 = zf::Path::one(h1333);
                                      const zf::Path p1377 = zf::Path::cat(K12, hp1376);
                                      const zf::S s1378 = zf::mat(st, zf::uni(zf::base(s1375), zf::single(st, p1377)));
                                      zf::S s1337;
                                      {
                                        zf::Acc acc1341(st);
                                        for (zf::Arcs it1338(st, t1334); it1338.next();) {
                                          rt.tick();
                                          const zf::Label h1339 = it1338.label;
                                          const zf::S t1340 = it1338.target;
                                          zf::S s1343;
                                          {
                                            zf::Acc acc1347(st);
                                            for (zf::Arcs it1344(st, t1340); it1344.next();) {
                                              rt.tick();
                                              const zf::Label h1345 = it1344.label;
                                              const zf::S t1346 = it1344.target;
                                              const zf::Path hp1349 = zf::Path::one(h1345);
                                              const zf::Path p1350 = zf::Path::cat(K13, hp1349);
                                              const zf::S r1348 = zf::mat(st, zf::single(st, p1350));
                                              acc1347.add(r1348);
                                            }
                                            s1343 = acc1347.done();
                                          }
                                          const zf::Path hp1379 = zf::Path::one(h1339);
                                          zf::S s1351 = zf::kEmpty;
                                          if (zf::has_groups(st, t1340)) {
                                            const zf::Path p1380 = zf::Path::cat(K14, hp1379);
                                            s1351 = zf::mat(st, zf::uni(zf::base(s1378), zf::single(st, p1380)));
                                          }
                                          const zf::S r1342 = zf::mat(st, zf::uni(zf::base(s1343), zf::base(s1351)));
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
  return s1283;
}
static zf::S f1421(zf::Rt& rt, zf::S q1407, zf::S q1420) {
  zf::Store& st = rt.st;
  zf::S s1422;
  {
    zf::Acc acc1426(st);
    for (zf::Arcs it1423(st, q1407); it1423.next();) {
      rt.tick();
      const zf::Label h1424 = it1423.label;
      const zf::S t1425 = it1423.target;
      const zf::Path hp1491 = zf::Path::one(h1424);
      const zf::Path p1492 = zf::Path::cat(K4, hp1491);
      const zf::S s1493 = zf::mat(st, zf::uni(zf::base(q1420), zf::single(st, p1492)));
      zf::S s1428;
      {
        zf::Acc acc1432(st);
        for (zf::Arcs it1429(st, t1425); it1429.next();) {
          rt.tick();
          const zf::Label h1430 = it1429.label;
          const zf::S t1431 = it1429.target;
          const zf::Path hp1494 = zf::Path::one(h1430);
          const zf::Path p1495 = zf::Path::cat(K0, hp1494);
          const zf::S s1496 = zf::mat(st, zf::uni(zf::base(s1493), zf::single(st, p1495)));
          zf::S s1434;
          {
            zf::Acc acc1438(st);
            for (zf::Arcs it1435(st, t1431); it1435.next();) {
              rt.tick();
              const zf::Label h1436 = it1435.label;
              const zf::S t1437 = it1435.target;
              const zf::Path hp1497 = zf::Path::one(h1436);
              const zf::Path p1498 = zf::Path::cat(K5, hp1497);
              const zf::S s1499 = zf::mat(st, zf::uni(zf::base(s1496), zf::single(st, p1498)));
              zf::S s1440;
              {
                zf::Acc acc1444(st);
                for (zf::Arcs it1441(st, t1437); it1441.next();) {
                  rt.tick();
                  const zf::Label h1442 = it1441.label;
                  const zf::S t1443 = it1441.target;
                  const zf::Path hp1500 = zf::Path::one(h1442);
                  const zf::Path p1501 = zf::Path::cat(K6, hp1500);
                  const zf::S s1502 = zf::mat(st, zf::uni(zf::base(s1499), zf::single(st, p1501)));
                  zf::S s1446;
                  {
                    zf::Acc acc1450(st);
                    for (zf::Arcs it1447(st, t1443); it1447.next();) {
                      rt.tick();
                      const zf::Label h1448 = it1447.label;
                      const zf::S t1449 = it1447.target;
                      const zf::Path hp1503 = zf::Path::one(h1448);
                      const zf::Path p1504 = zf::Path::cat(K7, hp1503);
                      const zf::S s1505 = zf::mat(st, zf::uni(zf::base(s1502), zf::single(st, p1504)));
                      zf::S s1452;
                      {
                        zf::Acc acc1456(st);
                        for (zf::Arcs it1453(st, t1449); it1453.next();) {
                          rt.tick();
                          const zf::Label h1454 = it1453.label;
                          const zf::S t1455 = it1453.target;
                          const zf::Path hp1506 = zf::Path::one(h1454);
                          const zf::Path p1507 = zf::Path::cat(K9, hp1506);
                          const zf::S s1508 = zf::mat(st, zf::uni(zf::base(s1505), zf::single(st, p1507)));
                          zf::S s1458;
                          {
                            zf::Acc acc1462(st);
                            for (zf::Arcs it1459(st, t1455); it1459.next();) {
                              rt.tick();
                              const zf::Label h1460 = it1459.label;
                              const zf::S t1461 = it1459.target;
                              const zf::Path hp1509 = zf::Path::one(h1460);
                              const zf::Path p1510 = zf::Path::cat(K10, hp1509);
                              const zf::S s1511 = zf::mat(st, zf::uni(zf::base(s1508), zf::single(st, p1510)));
                              zf::S s1464;
                              {
                                zf::Acc acc1468(st);
                                for (zf::Arcs it1465(st, t1461); it1465.next();) {
                                  rt.tick();
                                  const zf::Label h1466 = it1465.label;
                                  const zf::S t1467 = it1465.target;
                                  const zf::Path hp1512 = zf::Path::one(h1466);
                                  const zf::Path p1513 = zf::Path::cat(K11, hp1512);
                                  const zf::S s1514 = zf::mat(st, zf::uni(zf::base(s1511), zf::single(st, p1513)));
                                  zf::S s1470;
                                  {
                                    zf::Acc acc1474(st);
                                    for (zf::Arcs it1471(st, t1467); it1471.next();) {
                                      rt.tick();
                                      const zf::Label h1472 = it1471.label;
                                      const zf::S t1473 = it1471.target;
                                      const zf::Path hp1515 = zf::Path::one(h1472);
                                      const zf::Path p1516 = zf::Path::cat(K12, hp1515);
                                      const zf::S s1517 = zf::mat(st, zf::uni(zf::base(s1514), zf::single(st, p1516)));
                                      zf::S s1476;
                                      {
                                        zf::Acc acc1480(st);
                                        for (zf::Arcs it1477(st, t1473); it1477.next();) {
                                          rt.tick();
                                          const zf::Label h1478 = it1477.label;
                                          const zf::S t1479 = it1477.target;
                                          zf::S s1482;
                                          {
                                            zf::Acc acc1486(st);
                                            for (zf::Arcs it1483(st, t1479); it1483.next();) {
                                              rt.tick();
                                              const zf::Label h1484 = it1483.label;
                                              const zf::S t1485 = it1483.target;
                                              const zf::Path hp1488 = zf::Path::one(h1484);
                                              const zf::Path p1489 = zf::Path::cat(K13, hp1488);
                                              const zf::S r1487 = zf::mat(st, zf::single(st, p1489));
                                              acc1486.add(r1487);
                                            }
                                            s1482 = acc1486.done();
                                          }
                                          const zf::Path hp1518 = zf::Path::one(h1478);
                                          zf::S s1490 = zf::kEmpty;
                                          if (zf::has_groups(st, t1479)) {
                                            const zf::Path p1519 = zf::Path::cat(K14, hp1518);
                                            s1490 = zf::mat(st, zf::uni(zf::base(s1517), zf::single(st, p1519)));
                                          }
                                          const zf::S r1481 = zf::mat(st, zf::uni(zf::base(s1482), zf::base(s1490)));
                                          acc1480.add(r1481);
                                        }
                                        s1476 = acc1480.done();
                                      }
                                      const zf::S r1475 = s1476;
                                      acc1474.add(r1475);
                                    }
                                    s1470 = acc1474.done();
                                  }
                                  const zf::S r1469 = s1470;
                                  acc1468.add(r1469);
                                }
                                s1464 = acc1468.done();
                              }
                              const zf::S r1463 = s1464;
                              acc1462.add(r1463);
                            }
                            s1458 = acc1462.done();
                          }
                          const zf::S r1457 = s1458;
                          acc1456.add(r1457);
                        }
                        s1452 = acc1456.done();
                      }
                      const zf::S r1451 = s1452;
                      acc1450.add(r1451);
                    }
                    s1446 = acc1450.done();
                  }
                  const zf::S r1445 = s1446;
                  acc1444.add(r1445);
                }
                s1440 = acc1444.done();
              }
              const zf::S r1439 = s1440;
              acc1438.add(r1439);
            }
            s1434 = acc1438.done();
          }
          const zf::S r1433 = s1434;
          acc1432.add(r1433);
        }
        s1428 = acc1432.done();
      }
      const zf::S r1427 = s1428;
      acc1426.add(r1427);
    }
    s1422 = acc1426.done();
  }
  return s1422;
}
static zf::S f1560(zf::Rt& rt, zf::S q1546, zf::S q1559) {
  zf::Store& st = rt.st;
  zf::S s1561;
  {
    zf::Acc acc1565(st);
    for (zf::Arcs it1562(st, q1546); it1562.next();) {
      rt.tick();
      const zf::Label h1563 = it1562.label;
      const zf::S t1564 = it1562.target;
      const zf::Path hp1630 = zf::Path::one(h1563);
      const zf::Path p1631 = zf::Path::cat(K4, hp1630);
      const zf::S s1632 = zf::mat(st, zf::uni(zf::base(q1559), zf::single(st, p1631)));
      zf::S s1567;
      {
        zf::Acc acc1571(st);
        for (zf::Arcs it1568(st, t1564); it1568.next();) {
          rt.tick();
          const zf::Label h1569 = it1568.label;
          const zf::S t1570 = it1568.target;
          const zf::Path hp1633 = zf::Path::one(h1569);
          const zf::Path p1634 = zf::Path::cat(K0, hp1633);
          const zf::S s1635 = zf::mat(st, zf::uni(zf::base(s1632), zf::single(st, p1634)));
          zf::S s1573;
          {
            zf::Acc acc1577(st);
            for (zf::Arcs it1574(st, t1570); it1574.next();) {
              rt.tick();
              const zf::Label h1575 = it1574.label;
              const zf::S t1576 = it1574.target;
              const zf::Path hp1636 = zf::Path::one(h1575);
              const zf::Path p1637 = zf::Path::cat(K5, hp1636);
              const zf::S s1638 = zf::mat(st, zf::uni(zf::base(s1635), zf::single(st, p1637)));
              zf::S s1579;
              {
                zf::Acc acc1583(st);
                for (zf::Arcs it1580(st, t1576); it1580.next();) {
                  rt.tick();
                  const zf::Label h1581 = it1580.label;
                  const zf::S t1582 = it1580.target;
                  const zf::Path hp1639 = zf::Path::one(h1581);
                  const zf::Path p1640 = zf::Path::cat(K6, hp1639);
                  const zf::S s1641 = zf::mat(st, zf::uni(zf::base(s1638), zf::single(st, p1640)));
                  zf::S s1585;
                  {
                    zf::Acc acc1589(st);
                    for (zf::Arcs it1586(st, t1582); it1586.next();) {
                      rt.tick();
                      const zf::Label h1587 = it1586.label;
                      const zf::S t1588 = it1586.target;
                      const zf::Path hp1642 = zf::Path::one(h1587);
                      const zf::Path p1643 = zf::Path::cat(K7, hp1642);
                      const zf::S s1644 = zf::mat(st, zf::uni(zf::base(s1641), zf::single(st, p1643)));
                      zf::S s1591;
                      {
                        zf::Acc acc1595(st);
                        for (zf::Arcs it1592(st, t1588); it1592.next();) {
                          rt.tick();
                          const zf::Label h1593 = it1592.label;
                          const zf::S t1594 = it1592.target;
                          const zf::Path hp1645 = zf::Path::one(h1593);
                          const zf::Path p1646 = zf::Path::cat(K8, hp1645);
                          const zf::S s1647 = zf::mat(st, zf::uni(zf::base(s1644), zf::single(st, p1646)));
                          zf::S s1597;
                          {
                            zf::Acc acc1601(st);
                            for (zf::Arcs it1598(st, t1594); it1598.next();) {
                              rt.tick();
                              const zf::Label h1599 = it1598.label;
                              const zf::S t1600 = it1598.target;
                              const zf::Path hp1648 = zf::Path::one(h1599);
                              const zf::Path p1649 = zf::Path::cat(K10, hp1648);
                              const zf::S s1650 = zf::mat(st, zf::uni(zf::base(s1647), zf::single(st, p1649)));
                              zf::S s1603;
                              {
                                zf::Acc acc1607(st);
                                for (zf::Arcs it1604(st, t1600); it1604.next();) {
                                  rt.tick();
                                  const zf::Label h1605 = it1604.label;
                                  const zf::S t1606 = it1604.target;
                                  const zf::Path hp1651 = zf::Path::one(h1605);
                                  const zf::Path p1652 = zf::Path::cat(K11, hp1651);
                                  const zf::S s1653 = zf::mat(st, zf::uni(zf::base(s1650), zf::single(st, p1652)));
                                  zf::S s1609;
                                  {
                                    zf::Acc acc1613(st);
                                    for (zf::Arcs it1610(st, t1606); it1610.next();) {
                                      rt.tick();
                                      const zf::Label h1611 = it1610.label;
                                      const zf::S t1612 = it1610.target;
                                      const zf::Path hp1654 = zf::Path::one(h1611);
                                      const zf::Path p1655 = zf::Path::cat(K12, hp1654);
                                      const zf::S s1656 = zf::mat(st, zf::uni(zf::base(s1653), zf::single(st, p1655)));
                                      zf::S s1615;
                                      {
                                        zf::Acc acc1619(st);
                                        for (zf::Arcs it1616(st, t1612); it1616.next();) {
                                          rt.tick();
                                          const zf::Label h1617 = it1616.label;
                                          const zf::S t1618 = it1616.target;
                                          zf::S s1621;
                                          {
                                            zf::Acc acc1625(st);
                                            for (zf::Arcs it1622(st, t1618); it1622.next();) {
                                              rt.tick();
                                              const zf::Label h1623 = it1622.label;
                                              const zf::S t1624 = it1622.target;
                                              const zf::Path hp1627 = zf::Path::one(h1623);
                                              const zf::Path p1628 = zf::Path::cat(K13, hp1627);
                                              const zf::S r1626 = zf::mat(st, zf::single(st, p1628));
                                              acc1625.add(r1626);
                                            }
                                            s1621 = acc1625.done();
                                          }
                                          const zf::Path hp1657 = zf::Path::one(h1617);
                                          zf::S s1629 = zf::kEmpty;
                                          if (zf::has_groups(st, t1618)) {
                                            const zf::Path p1658 = zf::Path::cat(K14, hp1657);
                                            s1629 = zf::mat(st, zf::uni(zf::base(s1656), zf::single(st, p1658)));
                                          }
                                          const zf::S r1620 = zf::mat(st, zf::uni(zf::base(s1621), zf::base(s1629)));
                                          acc1619.add(r1620);
                                        }
                                        s1615 = acc1619.done();
                                      }
                                      const zf::S r1614 = s1615;
                                      acc1613.add(r1614);
                                    }
                                    s1609 = acc1613.done();
                                  }
                                  const zf::S r1608 = s1609;
                                  acc1607.add(r1608);
                                }
                                s1603 = acc1607.done();
                              }
                              const zf::S r1602 = s1603;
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
      const zf::S r1566 = s1567;
      acc1565.add(r1566);
    }
    s1561 = acc1565.done();
  }
  return s1561;
}
static zf::S f1699(zf::Rt& rt, zf::S q1685, zf::S q1698) {
  zf::Store& st = rt.st;
  zf::S s1700;
  {
    zf::Acc acc1704(st);
    for (zf::Arcs it1701(st, q1685); it1701.next();) {
      rt.tick();
      const zf::Label h1702 = it1701.label;
      const zf::S t1703 = it1701.target;
      const zf::Path hp1769 = zf::Path::one(h1702);
      const zf::Path p1770 = zf::Path::cat(K4, hp1769);
      const zf::S s1771 = zf::mat(st, zf::uni(zf::base(q1698), zf::single(st, p1770)));
      zf::S s1706;
      {
        zf::Acc acc1710(st);
        for (zf::Arcs it1707(st, t1703); it1707.next();) {
          rt.tick();
          const zf::Label h1708 = it1707.label;
          const zf::S t1709 = it1707.target;
          const zf::Path hp1772 = zf::Path::one(h1708);
          const zf::Path p1773 = zf::Path::cat(K0, hp1772);
          const zf::S s1774 = zf::mat(st, zf::uni(zf::base(s1771), zf::single(st, p1773)));
          zf::S s1712;
          {
            zf::Acc acc1716(st);
            for (zf::Arcs it1713(st, t1709); it1713.next();) {
              rt.tick();
              const zf::Label h1714 = it1713.label;
              const zf::S t1715 = it1713.target;
              const zf::Path hp1775 = zf::Path::one(h1714);
              const zf::Path p1776 = zf::Path::cat(K5, hp1775);
              const zf::S s1777 = zf::mat(st, zf::uni(zf::base(s1774), zf::single(st, p1776)));
              zf::S s1718;
              {
                zf::Acc acc1722(st);
                for (zf::Arcs it1719(st, t1715); it1719.next();) {
                  rt.tick();
                  const zf::Label h1720 = it1719.label;
                  const zf::S t1721 = it1719.target;
                  const zf::Path hp1778 = zf::Path::one(h1720);
                  const zf::Path p1779 = zf::Path::cat(K6, hp1778);
                  const zf::S s1780 = zf::mat(st, zf::uni(zf::base(s1777), zf::single(st, p1779)));
                  zf::S s1724;
                  {
                    zf::Acc acc1728(st);
                    for (zf::Arcs it1725(st, t1721); it1725.next();) {
                      rt.tick();
                      const zf::Label h1726 = it1725.label;
                      const zf::S t1727 = it1725.target;
                      const zf::Path hp1781 = zf::Path::one(h1726);
                      const zf::Path p1782 = zf::Path::cat(K7, hp1781);
                      const zf::S s1783 = zf::mat(st, zf::uni(zf::base(s1780), zf::single(st, p1782)));
                      zf::S s1730;
                      {
                        zf::Acc acc1734(st);
                        for (zf::Arcs it1731(st, t1727); it1731.next();) {
                          rt.tick();
                          const zf::Label h1732 = it1731.label;
                          const zf::S t1733 = it1731.target;
                          const zf::Path hp1784 = zf::Path::one(h1732);
                          const zf::Path p1785 = zf::Path::cat(K8, hp1784);
                          const zf::S s1786 = zf::mat(st, zf::uni(zf::base(s1783), zf::single(st, p1785)));
                          zf::S s1736;
                          {
                            zf::Acc acc1740(st);
                            for (zf::Arcs it1737(st, t1733); it1737.next();) {
                              rt.tick();
                              const zf::Label h1738 = it1737.label;
                              const zf::S t1739 = it1737.target;
                              const zf::Path hp1787 = zf::Path::one(h1738);
                              const zf::Path p1788 = zf::Path::cat(K9, hp1787);
                              const zf::S s1789 = zf::mat(st, zf::uni(zf::base(s1786), zf::single(st, p1788)));
                              zf::S s1742;
                              {
                                zf::Acc acc1746(st);
                                for (zf::Arcs it1743(st, t1739); it1743.next();) {
                                  rt.tick();
                                  const zf::Label h1744 = it1743.label;
                                  const zf::S t1745 = it1743.target;
                                  const zf::Path hp1790 = zf::Path::one(h1744);
                                  const zf::Path p1791 = zf::Path::cat(K11, hp1790);
                                  const zf::S s1792 = zf::mat(st, zf::uni(zf::base(s1789), zf::single(st, p1791)));
                                  zf::S s1748;
                                  {
                                    zf::Acc acc1752(st);
                                    for (zf::Arcs it1749(st, t1745); it1749.next();) {
                                      rt.tick();
                                      const zf::Label h1750 = it1749.label;
                                      const zf::S t1751 = it1749.target;
                                      const zf::Path hp1793 = zf::Path::one(h1750);
                                      const zf::Path p1794 = zf::Path::cat(K12, hp1793);
                                      const zf::S s1795 = zf::mat(st, zf::uni(zf::base(s1792), zf::single(st, p1794)));
                                      zf::S s1754;
                                      {
                                        zf::Acc acc1758(st);
                                        for (zf::Arcs it1755(st, t1751); it1755.next();) {
                                          rt.tick();
                                          const zf::Label h1756 = it1755.label;
                                          const zf::S t1757 = it1755.target;
                                          zf::S s1760;
                                          {
                                            zf::Acc acc1764(st);
                                            for (zf::Arcs it1761(st, t1757); it1761.next();) {
                                              rt.tick();
                                              const zf::Label h1762 = it1761.label;
                                              const zf::S t1763 = it1761.target;
                                              const zf::Path hp1766 = zf::Path::one(h1762);
                                              const zf::Path p1767 = zf::Path::cat(K13, hp1766);
                                              const zf::S r1765 = zf::mat(st, zf::single(st, p1767));
                                              acc1764.add(r1765);
                                            }
                                            s1760 = acc1764.done();
                                          }
                                          const zf::Path hp1796 = zf::Path::one(h1756);
                                          zf::S s1768 = zf::kEmpty;
                                          if (zf::has_groups(st, t1757)) {
                                            const zf::Path p1797 = zf::Path::cat(K14, hp1796);
                                            s1768 = zf::mat(st, zf::uni(zf::base(s1795), zf::single(st, p1797)));
                                          }
                                          const zf::S r1759 = zf::mat(st, zf::uni(zf::base(s1760), zf::base(s1768)));
                                          acc1758.add(r1759);
                                        }
                                        s1754 = acc1758.done();
                                      }
                                      const zf::S r1753 = s1754;
                                      acc1752.add(r1753);
                                    }
                                    s1748 = acc1752.done();
                                  }
                                  const zf::S r1747 = s1748;
                                  acc1746.add(r1747);
                                }
                                s1742 = acc1746.done();
                              }
                              const zf::S r1741 = s1742;
                              acc1740.add(r1741);
                            }
                            s1736 = acc1740.done();
                          }
                          const zf::S r1735 = s1736;
                          acc1734.add(r1735);
                        }
                        s1730 = acc1734.done();
                      }
                      const zf::S r1729 = s1730;
                      acc1728.add(r1729);
                    }
                    s1724 = acc1728.done();
                  }
                  const zf::S r1723 = s1724;
                  acc1722.add(r1723);
                }
                s1718 = acc1722.done();
              }
              const zf::S r1717 = s1718;
              acc1716.add(r1717);
            }
            s1712 = acc1716.done();
          }
          const zf::S r1711 = s1712;
          acc1710.add(r1711);
        }
        s1706 = acc1710.done();
      }
      const zf::S r1705 = s1706;
      acc1704.add(r1705);
    }
    s1700 = acc1704.done();
  }
  return s1700;
}
static zf::S f1838(zf::Rt& rt, zf::S q1824, zf::S q1837) {
  zf::Store& st = rt.st;
  zf::S s1839;
  {
    zf::Acc acc1843(st);
    for (zf::Arcs it1840(st, q1824); it1840.next();) {
      rt.tick();
      const zf::Label h1841 = it1840.label;
      const zf::S t1842 = it1840.target;
      const zf::Path hp1908 = zf::Path::one(h1841);
      const zf::Path p1909 = zf::Path::cat(K4, hp1908);
      const zf::S s1910 = zf::mat(st, zf::uni(zf::base(q1837), zf::single(st, p1909)));
      zf::S s1845;
      {
        zf::Acc acc1849(st);
        for (zf::Arcs it1846(st, t1842); it1846.next();) {
          rt.tick();
          const zf::Label h1847 = it1846.label;
          const zf::S t1848 = it1846.target;
          const zf::Path hp1911 = zf::Path::one(h1847);
          const zf::Path p1912 = zf::Path::cat(K0, hp1911);
          const zf::S s1913 = zf::mat(st, zf::uni(zf::base(s1910), zf::single(st, p1912)));
          zf::S s1851;
          {
            zf::Acc acc1855(st);
            for (zf::Arcs it1852(st, t1848); it1852.next();) {
              rt.tick();
              const zf::Label h1853 = it1852.label;
              const zf::S t1854 = it1852.target;
              const zf::Path hp1914 = zf::Path::one(h1853);
              const zf::Path p1915 = zf::Path::cat(K5, hp1914);
              const zf::S s1916 = zf::mat(st, zf::uni(zf::base(s1913), zf::single(st, p1915)));
              zf::S s1857;
              {
                zf::Acc acc1861(st);
                for (zf::Arcs it1858(st, t1854); it1858.next();) {
                  rt.tick();
                  const zf::Label h1859 = it1858.label;
                  const zf::S t1860 = it1858.target;
                  const zf::Path hp1917 = zf::Path::one(h1859);
                  const zf::Path p1918 = zf::Path::cat(K6, hp1917);
                  const zf::S s1919 = zf::mat(st, zf::uni(zf::base(s1916), zf::single(st, p1918)));
                  zf::S s1863;
                  {
                    zf::Acc acc1867(st);
                    for (zf::Arcs it1864(st, t1860); it1864.next();) {
                      rt.tick();
                      const zf::Label h1865 = it1864.label;
                      const zf::S t1866 = it1864.target;
                      const zf::Path hp1920 = zf::Path::one(h1865);
                      const zf::Path p1921 = zf::Path::cat(K7, hp1920);
                      const zf::S s1922 = zf::mat(st, zf::uni(zf::base(s1919), zf::single(st, p1921)));
                      zf::S s1869;
                      {
                        zf::Acc acc1873(st);
                        for (zf::Arcs it1870(st, t1866); it1870.next();) {
                          rt.tick();
                          const zf::Label h1871 = it1870.label;
                          const zf::S t1872 = it1870.target;
                          const zf::Path hp1923 = zf::Path::one(h1871);
                          const zf::Path p1924 = zf::Path::cat(K8, hp1923);
                          const zf::S s1925 = zf::mat(st, zf::uni(zf::base(s1922), zf::single(st, p1924)));
                          zf::S s1875;
                          {
                            zf::Acc acc1879(st);
                            for (zf::Arcs it1876(st, t1872); it1876.next();) {
                              rt.tick();
                              const zf::Label h1877 = it1876.label;
                              const zf::S t1878 = it1876.target;
                              const zf::Path hp1926 = zf::Path::one(h1877);
                              const zf::Path p1927 = zf::Path::cat(K9, hp1926);
                              const zf::S s1928 = zf::mat(st, zf::uni(zf::base(s1925), zf::single(st, p1927)));
                              zf::S s1881;
                              {
                                zf::Acc acc1885(st);
                                for (zf::Arcs it1882(st, t1878); it1882.next();) {
                                  rt.tick();
                                  const zf::Label h1883 = it1882.label;
                                  const zf::S t1884 = it1882.target;
                                  const zf::Path hp1929 = zf::Path::one(h1883);
                                  const zf::Path p1930 = zf::Path::cat(K10, hp1929);
                                  const zf::S s1931 = zf::mat(st, zf::uni(zf::base(s1928), zf::single(st, p1930)));
                                  zf::S s1887;
                                  {
                                    zf::Acc acc1891(st);
                                    for (zf::Arcs it1888(st, t1884); it1888.next();) {
                                      rt.tick();
                                      const zf::Label h1889 = it1888.label;
                                      const zf::S t1890 = it1888.target;
                                      const zf::Path hp1932 = zf::Path::one(h1889);
                                      const zf::Path p1933 = zf::Path::cat(K12, hp1932);
                                      const zf::S s1934 = zf::mat(st, zf::uni(zf::base(s1931), zf::single(st, p1933)));
                                      zf::S s1893;
                                      {
                                        zf::Acc acc1897(st);
                                        for (zf::Arcs it1894(st, t1890); it1894.next();) {
                                          rt.tick();
                                          const zf::Label h1895 = it1894.label;
                                          const zf::S t1896 = it1894.target;
                                          zf::S s1899;
                                          {
                                            zf::Acc acc1903(st);
                                            for (zf::Arcs it1900(st, t1896); it1900.next();) {
                                              rt.tick();
                                              const zf::Label h1901 = it1900.label;
                                              const zf::S t1902 = it1900.target;
                                              const zf::Path hp1905 = zf::Path::one(h1901);
                                              const zf::Path p1906 = zf::Path::cat(K13, hp1905);
                                              const zf::S r1904 = zf::mat(st, zf::single(st, p1906));
                                              acc1903.add(r1904);
                                            }
                                            s1899 = acc1903.done();
                                          }
                                          const zf::Path hp1935 = zf::Path::one(h1895);
                                          zf::S s1907 = zf::kEmpty;
                                          if (zf::has_groups(st, t1896)) {
                                            const zf::Path p1936 = zf::Path::cat(K14, hp1935);
                                            s1907 = zf::mat(st, zf::uni(zf::base(s1934), zf::single(st, p1936)));
                                          }
                                          const zf::S r1898 = zf::mat(st, zf::uni(zf::base(s1899), zf::base(s1907)));
                                          acc1897.add(r1898);
                                        }
                                        s1893 = acc1897.done();
                                      }
                                      const zf::S r1892 = s1893;
                                      acc1891.add(r1892);
                                    }
                                    s1887 = acc1891.done();
                                  }
                                  const zf::S r1886 = s1887;
                                  acc1885.add(r1886);
                                }
                                s1881 = acc1885.done();
                              }
                              const zf::S r1880 = s1881;
                              acc1879.add(r1880);
                            }
                            s1875 = acc1879.done();
                          }
                          const zf::S r1874 = s1875;
                          acc1873.add(r1874);
                        }
                        s1869 = acc1873.done();
                      }
                      const zf::S r1868 = s1869;
                      acc1867.add(r1868);
                    }
                    s1863 = acc1867.done();
                  }
                  const zf::S r1862 = s1863;
                  acc1861.add(r1862);
                }
                s1857 = acc1861.done();
              }
              const zf::S r1856 = s1857;
              acc1855.add(r1856);
            }
            s1851 = acc1855.done();
          }
          const zf::S r1850 = s1851;
          acc1849.add(r1850);
        }
        s1845 = acc1849.done();
      }
      const zf::S r1844 = s1845;
      acc1843.add(r1844);
    }
    s1839 = acc1843.done();
  }
  return s1839;
}
static zf::S f1977(zf::Rt& rt, zf::S q1963, zf::S q1976) {
  zf::Store& st = rt.st;
  zf::S s1978;
  {
    zf::Acc acc1982(st);
    for (zf::Arcs it1979(st, q1963); it1979.next();) {
      rt.tick();
      const zf::Label h1980 = it1979.label;
      const zf::S t1981 = it1979.target;
      const zf::Path hp2047 = zf::Path::one(h1980);
      const zf::Path p2048 = zf::Path::cat(K4, hp2047);
      const zf::S s2049 = zf::mat(st, zf::uni(zf::base(q1976), zf::single(st, p2048)));
      zf::S s1984;
      {
        zf::Acc acc1988(st);
        for (zf::Arcs it1985(st, t1981); it1985.next();) {
          rt.tick();
          const zf::Label h1986 = it1985.label;
          const zf::S t1987 = it1985.target;
          const zf::Path hp2050 = zf::Path::one(h1986);
          const zf::Path p2051 = zf::Path::cat(K0, hp2050);
          const zf::S s2052 = zf::mat(st, zf::uni(zf::base(s2049), zf::single(st, p2051)));
          zf::S s1990;
          {
            zf::Acc acc1994(st);
            for (zf::Arcs it1991(st, t1987); it1991.next();) {
              rt.tick();
              const zf::Label h1992 = it1991.label;
              const zf::S t1993 = it1991.target;
              const zf::Path hp2053 = zf::Path::one(h1992);
              const zf::Path p2054 = zf::Path::cat(K5, hp2053);
              const zf::S s2055 = zf::mat(st, zf::uni(zf::base(s2052), zf::single(st, p2054)));
              zf::S s1996;
              {
                zf::Acc acc2000(st);
                for (zf::Arcs it1997(st, t1993); it1997.next();) {
                  rt.tick();
                  const zf::Label h1998 = it1997.label;
                  const zf::S t1999 = it1997.target;
                  const zf::Path hp2056 = zf::Path::one(h1998);
                  const zf::Path p2057 = zf::Path::cat(K6, hp2056);
                  const zf::S s2058 = zf::mat(st, zf::uni(zf::base(s2055), zf::single(st, p2057)));
                  zf::S s2002;
                  {
                    zf::Acc acc2006(st);
                    for (zf::Arcs it2003(st, t1999); it2003.next();) {
                      rt.tick();
                      const zf::Label h2004 = it2003.label;
                      const zf::S t2005 = it2003.target;
                      const zf::Path hp2059 = zf::Path::one(h2004);
                      const zf::Path p2060 = zf::Path::cat(K7, hp2059);
                      const zf::S s2061 = zf::mat(st, zf::uni(zf::base(s2058), zf::single(st, p2060)));
                      zf::S s2008;
                      {
                        zf::Acc acc2012(st);
                        for (zf::Arcs it2009(st, t2005); it2009.next();) {
                          rt.tick();
                          const zf::Label h2010 = it2009.label;
                          const zf::S t2011 = it2009.target;
                          const zf::Path hp2062 = zf::Path::one(h2010);
                          const zf::Path p2063 = zf::Path::cat(K8, hp2062);
                          const zf::S s2064 = zf::mat(st, zf::uni(zf::base(s2061), zf::single(st, p2063)));
                          zf::S s2014;
                          {
                            zf::Acc acc2018(st);
                            for (zf::Arcs it2015(st, t2011); it2015.next();) {
                              rt.tick();
                              const zf::Label h2016 = it2015.label;
                              const zf::S t2017 = it2015.target;
                              const zf::Path hp2065 = zf::Path::one(h2016);
                              const zf::Path p2066 = zf::Path::cat(K9, hp2065);
                              const zf::S s2067 = zf::mat(st, zf::uni(zf::base(s2064), zf::single(st, p2066)));
                              zf::S s2020;
                              {
                                zf::Acc acc2024(st);
                                for (zf::Arcs it2021(st, t2017); it2021.next();) {
                                  rt.tick();
                                  const zf::Label h2022 = it2021.label;
                                  const zf::S t2023 = it2021.target;
                                  const zf::Path hp2068 = zf::Path::one(h2022);
                                  const zf::Path p2069 = zf::Path::cat(K10, hp2068);
                                  const zf::S s2070 = zf::mat(st, zf::uni(zf::base(s2067), zf::single(st, p2069)));
                                  zf::S s2026;
                                  {
                                    zf::Acc acc2030(st);
                                    for (zf::Arcs it2027(st, t2023); it2027.next();) {
                                      rt.tick();
                                      const zf::Label h2028 = it2027.label;
                                      const zf::S t2029 = it2027.target;
                                      const zf::Path hp2071 = zf::Path::one(h2028);
                                      const zf::Path p2072 = zf::Path::cat(K11, hp2071);
                                      const zf::S s2073 = zf::mat(st, zf::uni(zf::base(s2070), zf::single(st, p2072)));
                                      zf::S s2032;
                                      {
                                        zf::Acc acc2036(st);
                                        for (zf::Arcs it2033(st, t2029); it2033.next();) {
                                          rt.tick();
                                          const zf::Label h2034 = it2033.label;
                                          const zf::S t2035 = it2033.target;
                                          zf::S s2038;
                                          {
                                            zf::Acc acc2042(st);
                                            for (zf::Arcs it2039(st, t2035); it2039.next();) {
                                              rt.tick();
                                              const zf::Label h2040 = it2039.label;
                                              const zf::S t2041 = it2039.target;
                                              const zf::Path hp2044 = zf::Path::one(h2040);
                                              const zf::Path p2045 = zf::Path::cat(K13, hp2044);
                                              const zf::S r2043 = zf::mat(st, zf::single(st, p2045));
                                              acc2042.add(r2043);
                                            }
                                            s2038 = acc2042.done();
                                          }
                                          const zf::Path hp2074 = zf::Path::one(h2034);
                                          zf::S s2046 = zf::kEmpty;
                                          if (zf::has_groups(st, t2035)) {
                                            const zf::Path p2075 = zf::Path::cat(K14, hp2074);
                                            s2046 = zf::mat(st, zf::uni(zf::base(s2073), zf::single(st, p2075)));
                                          }
                                          const zf::S r2037 = zf::mat(st, zf::uni(zf::base(s2038), zf::base(s2046)));
                                          acc2036.add(r2037);
                                        }
                                        s2032 = acc2036.done();
                                      }
                                      const zf::S r2031 = s2032;
                                      acc2030.add(r2031);
                                    }
                                    s2026 = acc2030.done();
                                  }
                                  const zf::S r2025 = s2026;
                                  acc2024.add(r2025);
                                }
                                s2020 = acc2024.done();
                              }
                              const zf::S r2019 = s2020;
                              acc2018.add(r2019);
                            }
                            s2014 = acc2018.done();
                          }
                          const zf::S r2013 = s2014;
                          acc2012.add(r2013);
                        }
                        s2008 = acc2012.done();
                      }
                      const zf::S r2007 = s2008;
                      acc2006.add(r2007);
                    }
                    s2002 = acc2006.done();
                  }
                  const zf::S r2001 = s2002;
                  acc2000.add(r2001);
                }
                s1996 = acc2000.done();
              }
              const zf::S r1995 = s1996;
              acc1994.add(r1995);
            }
            s1990 = acc1994.done();
          }
          const zf::S r1989 = s1990;
          acc1988.add(r1989);
        }
        s1984 = acc1988.done();
      }
      const zf::S r1983 = s1984;
      acc1982.add(r1983);
    }
    s1978 = acc1982.done();
  }
  return s1978;
}
static zf::S f2116(zf::Rt& rt, zf::S q2102, zf::S q2115) {
  zf::Store& st = rt.st;
  zf::S s2117;
  {
    zf::Acc acc2121(st);
    for (zf::Arcs it2118(st, q2102); it2118.next();) {
      rt.tick();
      const zf::Label h2119 = it2118.label;
      const zf::S t2120 = it2118.target;
      const zf::Path hp2186 = zf::Path::one(h2119);
      const zf::Path p2187 = zf::Path::cat(K4, hp2186);
      const zf::S s2188 = zf::mat(st, zf::uni(zf::base(q2115), zf::single(st, p2187)));
      zf::S s2123;
      {
        zf::Acc acc2127(st);
        for (zf::Arcs it2124(st, t2120); it2124.next();) {
          rt.tick();
          const zf::Label h2125 = it2124.label;
          const zf::S t2126 = it2124.target;
          const zf::Path hp2189 = zf::Path::one(h2125);
          const zf::Path p2190 = zf::Path::cat(K0, hp2189);
          const zf::S s2191 = zf::mat(st, zf::uni(zf::base(s2188), zf::single(st, p2190)));
          zf::S s2129;
          {
            zf::Acc acc2133(st);
            for (zf::Arcs it2130(st, t2126); it2130.next();) {
              rt.tick();
              const zf::Label h2131 = it2130.label;
              const zf::S t2132 = it2130.target;
              const zf::Path hp2192 = zf::Path::one(h2131);
              const zf::Path p2193 = zf::Path::cat(K5, hp2192);
              const zf::S s2194 = zf::mat(st, zf::uni(zf::base(s2191), zf::single(st, p2193)));
              zf::S s2135;
              {
                zf::Acc acc2139(st);
                for (zf::Arcs it2136(st, t2132); it2136.next();) {
                  rt.tick();
                  const zf::Label h2137 = it2136.label;
                  const zf::S t2138 = it2136.target;
                  const zf::Path hp2195 = zf::Path::one(h2137);
                  const zf::Path p2196 = zf::Path::cat(K6, hp2195);
                  const zf::S s2197 = zf::mat(st, zf::uni(zf::base(s2194), zf::single(st, p2196)));
                  zf::S s2141;
                  {
                    zf::Acc acc2145(st);
                    for (zf::Arcs it2142(st, t2138); it2142.next();) {
                      rt.tick();
                      const zf::Label h2143 = it2142.label;
                      const zf::S t2144 = it2142.target;
                      const zf::Path hp2198 = zf::Path::one(h2143);
                      const zf::Path p2199 = zf::Path::cat(K7, hp2198);
                      const zf::S s2200 = zf::mat(st, zf::uni(zf::base(s2197), zf::single(st, p2199)));
                      zf::S s2147;
                      {
                        zf::Acc acc2151(st);
                        for (zf::Arcs it2148(st, t2144); it2148.next();) {
                          rt.tick();
                          const zf::Label h2149 = it2148.label;
                          const zf::S t2150 = it2148.target;
                          const zf::Path hp2201 = zf::Path::one(h2149);
                          const zf::Path p2202 = zf::Path::cat(K8, hp2201);
                          const zf::S s2203 = zf::mat(st, zf::uni(zf::base(s2200), zf::single(st, p2202)));
                          zf::S s2153;
                          {
                            zf::Acc acc2157(st);
                            for (zf::Arcs it2154(st, t2150); it2154.next();) {
                              rt.tick();
                              const zf::Label h2155 = it2154.label;
                              const zf::S t2156 = it2154.target;
                              const zf::Path hp2204 = zf::Path::one(h2155);
                              const zf::Path p2205 = zf::Path::cat(K9, hp2204);
                              const zf::S s2206 = zf::mat(st, zf::uni(zf::base(s2203), zf::single(st, p2205)));
                              zf::S s2159;
                              {
                                zf::Acc acc2163(st);
                                for (zf::Arcs it2160(st, t2156); it2160.next();) {
                                  rt.tick();
                                  const zf::Label h2161 = it2160.label;
                                  const zf::S t2162 = it2160.target;
                                  const zf::Path hp2207 = zf::Path::one(h2161);
                                  const zf::Path p2208 = zf::Path::cat(K10, hp2207);
                                  const zf::S s2209 = zf::mat(st, zf::uni(zf::base(s2206), zf::single(st, p2208)));
                                  zf::S s2165;
                                  {
                                    zf::Acc acc2169(st);
                                    for (zf::Arcs it2166(st, t2162); it2166.next();) {
                                      rt.tick();
                                      const zf::Label h2167 = it2166.label;
                                      const zf::S t2168 = it2166.target;
                                      const zf::Path hp2210 = zf::Path::one(h2167);
                                      const zf::Path p2211 = zf::Path::cat(K11, hp2210);
                                      const zf::S s2212 = zf::mat(st, zf::uni(zf::base(s2209), zf::single(st, p2211)));
                                      zf::S s2171;
                                      {
                                        zf::Acc acc2175(st);
                                        for (zf::Arcs it2172(st, t2168); it2172.next();) {
                                          rt.tick();
                                          const zf::Label h2173 = it2172.label;
                                          const zf::S t2174 = it2172.target;
                                          zf::S s2177;
                                          {
                                            zf::Acc acc2181(st);
                                            for (zf::Arcs it2178(st, t2174); it2178.next();) {
                                              rt.tick();
                                              const zf::Label h2179 = it2178.label;
                                              const zf::S t2180 = it2178.target;
                                              const zf::Path hp2183 = zf::Path::one(h2179);
                                              const zf::Path p2184 = zf::Path::cat(K13, hp2183);
                                              const zf::S r2182 = zf::mat(st, zf::single(st, p2184));
                                              acc2181.add(r2182);
                                            }
                                            s2177 = acc2181.done();
                                          }
                                          const zf::Path hp2213 = zf::Path::one(h2173);
                                          zf::S s2185 = zf::kEmpty;
                                          if (zf::has_groups(st, t2174)) {
                                            const zf::Path p2214 = zf::Path::cat(K12, hp2213);
                                            s2185 = zf::mat(st, zf::uni(zf::base(s2212), zf::single(st, p2214)));
                                          }
                                          const zf::S r2176 = zf::mat(st, zf::uni(zf::base(s2177), zf::base(s2185)));
                                          acc2175.add(r2176);
                                        }
                                        s2171 = acc2175.done();
                                      }
                                      const zf::S r2170 = s2171;
                                      acc2169.add(r2170);
                                    }
                                    s2165 = acc2169.done();
                                  }
                                  const zf::S r2164 = s2165;
                                  acc2163.add(r2164);
                                }
                                s2159 = acc2163.done();
                              }
                              const zf::S r2158 = s2159;
                              acc2157.add(r2158);
                            }
                            s2153 = acc2157.done();
                          }
                          const zf::S r2152 = s2153;
                          acc2151.add(r2152);
                        }
                        s2147 = acc2151.done();
                      }
                      const zf::S r2146 = s2147;
                      acc2145.add(r2146);
                    }
                    s2141 = acc2145.done();
                  }
                  const zf::S r2140 = s2141;
                  acc2139.add(r2140);
                }
                s2135 = acc2139.done();
              }
              const zf::S r2134 = s2135;
              acc2133.add(r2134);
            }
            s2129 = acc2133.done();
          }
          const zf::S r2128 = s2129;
          acc2127.add(r2128);
        }
        s2123 = acc2127.done();
      }
      const zf::S r2122 = s2123;
      acc2121.add(r2122);
    }
    s2117 = acc2121.done();
  }
  return s2117;
}
static zf::S f2255(zf::Rt& rt, zf::S q2241, zf::S q2254) {
  zf::Store& st = rt.st;
  zf::S s2256;
  {
    zf::Acc acc2260(st);
    for (zf::Arcs it2257(st, q2241); it2257.next();) {
      rt.tick();
      const zf::Label h2258 = it2257.label;
      const zf::S t2259 = it2257.target;
      const zf::Path hp2325 = zf::Path::one(h2258);
      const zf::Path p2326 = zf::Path::cat(K4, hp2325);
      const zf::S s2327 = zf::mat(st, zf::uni(zf::base(q2254), zf::single(st, p2326)));
      zf::S s2262;
      {
        zf::Acc acc2266(st);
        for (zf::Arcs it2263(st, t2259); it2263.next();) {
          rt.tick();
          const zf::Label h2264 = it2263.label;
          const zf::S t2265 = it2263.target;
          const zf::Path hp2328 = zf::Path::one(h2264);
          const zf::Path p2329 = zf::Path::cat(K0, hp2328);
          const zf::S s2330 = zf::mat(st, zf::uni(zf::base(s2327), zf::single(st, p2329)));
          zf::S s2268;
          {
            zf::Acc acc2272(st);
            for (zf::Arcs it2269(st, t2265); it2269.next();) {
              rt.tick();
              const zf::Label h2270 = it2269.label;
              const zf::S t2271 = it2269.target;
              const zf::Path hp2331 = zf::Path::one(h2270);
              const zf::Path p2332 = zf::Path::cat(K5, hp2331);
              const zf::S s2333 = zf::mat(st, zf::uni(zf::base(s2330), zf::single(st, p2332)));
              zf::S s2274;
              {
                zf::Acc acc2278(st);
                for (zf::Arcs it2275(st, t2271); it2275.next();) {
                  rt.tick();
                  const zf::Label h2276 = it2275.label;
                  const zf::S t2277 = it2275.target;
                  const zf::Path hp2334 = zf::Path::one(h2276);
                  const zf::Path p2335 = zf::Path::cat(K6, hp2334);
                  const zf::S s2336 = zf::mat(st, zf::uni(zf::base(s2333), zf::single(st, p2335)));
                  zf::S s2280;
                  {
                    zf::Acc acc2284(st);
                    for (zf::Arcs it2281(st, t2277); it2281.next();) {
                      rt.tick();
                      const zf::Label h2282 = it2281.label;
                      const zf::S t2283 = it2281.target;
                      const zf::Path hp2337 = zf::Path::one(h2282);
                      const zf::Path p2338 = zf::Path::cat(K7, hp2337);
                      const zf::S s2339 = zf::mat(st, zf::uni(zf::base(s2336), zf::single(st, p2338)));
                      zf::S s2286;
                      {
                        zf::Acc acc2290(st);
                        for (zf::Arcs it2287(st, t2283); it2287.next();) {
                          rt.tick();
                          const zf::Label h2288 = it2287.label;
                          const zf::S t2289 = it2287.target;
                          const zf::Path hp2340 = zf::Path::one(h2288);
                          const zf::Path p2341 = zf::Path::cat(K8, hp2340);
                          const zf::S s2342 = zf::mat(st, zf::uni(zf::base(s2339), zf::single(st, p2341)));
                          zf::S s2292;
                          {
                            zf::Acc acc2296(st);
                            for (zf::Arcs it2293(st, t2289); it2293.next();) {
                              rt.tick();
                              const zf::Label h2294 = it2293.label;
                              const zf::S t2295 = it2293.target;
                              const zf::Path hp2343 = zf::Path::one(h2294);
                              const zf::Path p2344 = zf::Path::cat(K9, hp2343);
                              const zf::S s2345 = zf::mat(st, zf::uni(zf::base(s2342), zf::single(st, p2344)));
                              zf::S s2298;
                              {
                                zf::Acc acc2302(st);
                                for (zf::Arcs it2299(st, t2295); it2299.next();) {
                                  rt.tick();
                                  const zf::Label h2300 = it2299.label;
                                  const zf::S t2301 = it2299.target;
                                  const zf::Path hp2346 = zf::Path::one(h2300);
                                  const zf::Path p2347 = zf::Path::cat(K10, hp2346);
                                  const zf::S s2348 = zf::mat(st, zf::uni(zf::base(s2345), zf::single(st, p2347)));
                                  zf::S s2304;
                                  {
                                    zf::Acc acc2308(st);
                                    for (zf::Arcs it2305(st, t2301); it2305.next();) {
                                      rt.tick();
                                      const zf::Label h2306 = it2305.label;
                                      const zf::S t2307 = it2305.target;
                                      const zf::Path hp2349 = zf::Path::one(h2306);
                                      const zf::Path p2350 = zf::Path::cat(K11, hp2349);
                                      const zf::S s2351 = zf::mat(st, zf::uni(zf::base(s2348), zf::single(st, p2350)));
                                      zf::S s2310;
                                      {
                                        zf::Acc acc2314(st);
                                        for (zf::Arcs it2311(st, t2307); it2311.next();) {
                                          rt.tick();
                                          const zf::Label h2312 = it2311.label;
                                          const zf::S t2313 = it2311.target;
                                          zf::S s2316;
                                          {
                                            zf::Acc acc2320(st);
                                            for (zf::Arcs it2317(st, t2313); it2317.next();) {
                                              rt.tick();
                                              const zf::Label h2318 = it2317.label;
                                              const zf::S t2319 = it2317.target;
                                              const zf::Path hp2322 = zf::Path::one(h2318);
                                              const zf::Path p2323 = zf::Path::cat(K14, hp2322);
                                              const zf::S r2321 = zf::mat(st, zf::single(st, p2323));
                                              acc2320.add(r2321);
                                            }
                                            s2316 = acc2320.done();
                                          }
                                          const zf::Path hp2352 = zf::Path::one(h2312);
                                          zf::S s2324 = zf::kEmpty;
                                          if (zf::has_groups(st, t2313)) {
                                            const zf::Path p2353 = zf::Path::cat(K12, hp2352);
                                            s2324 = zf::mat(st, zf::uni(zf::base(s2351), zf::single(st, p2353)));
                                          }
                                          const zf::S r2315 = zf::mat(st, zf::uni(zf::base(s2316), zf::base(s2324)));
                                          acc2314.add(r2315);
                                        }
                                        s2310 = acc2314.done();
                                      }
                                      const zf::S r2309 = s2310;
                                      acc2308.add(r2309);
                                    }
                                    s2304 = acc2308.done();
                                  }
                                  const zf::S r2303 = s2304;
                                  acc2302.add(r2303);
                                }
                                s2298 = acc2302.done();
                              }
                              const zf::S r2297 = s2298;
                              acc2296.add(r2297);
                            }
                            s2292 = acc2296.done();
                          }
                          const zf::S r2291 = s2292;
                          acc2290.add(r2291);
                        }
                        s2286 = acc2290.done();
                      }
                      const zf::S r2285 = s2286;
                      acc2284.add(r2285);
                    }
                    s2280 = acc2284.done();
                  }
                  const zf::S r2279 = s2280;
                  acc2278.add(r2279);
                }
                s2274 = acc2278.done();
              }
              const zf::S r2273 = s2274;
              acc2272.add(r2273);
            }
            s2268 = acc2272.done();
          }
          const zf::S r2267 = s2268;
          acc2266.add(r2267);
        }
        s2262 = acc2266.done();
      }
      const zf::S r2261 = s2262;
      acc2260.add(r2261);
    }
    s2256 = acc2260.done();
  }
  return s2256;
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
  L9 = rt.st.lit(L9d, L9e, 1);
  L10 = rt.st.lit(L10d, L10e, 1);
  L11 = rt.st.lit(L11d, L11e, 1);
  L12 = rt.st.lit(L12d, L12e, 1);
  L13 = rt.st.lit(L13d, L13e, 1);
  L14 = rt.st.lit(L14d, L14e, 1);
  L15 = rt.st.lit(L15d, L15e, 1);
  L16 = rt.st.lit(L16d, L16e, 1);
  L17 = rt.st.lit(L17d, L17e, 1);
  L18 = rt.st.lit(L18d, L18e, 1);
  L19 = rt.st.lit(L19d, L19e, 1);
  L20 = rt.st.lit(L20d, L20e, 1);
  L21 = rt.st.lit(L21d, L21e, 1);
  L22 = rt.st.lit(L22d, L22e, 1);
  L23 = rt.st.lit(L23d, L23e, 1);
  L24 = rt.st.lit(L24d, L24e, 1);
  L25 = rt.st.lit(L25d, L25e, 1);
  L26 = rt.st.lit(L26d, L26e, 1);
  L27 = rt.st.lit(L27d, L27e, 1);
  L28 = rt.st.lit(L28d, L28e, 1);
  L29 = rt.st.lit(L29d, L29e, 1);
  L30 = rt.st.lit(L30d, L30e, 1);
  L31 = rt.st.lit(L31d, L31e, 1);
  L32 = rt.st.lit(L32d, L32e, 96);
  L33 = rt.st.lit(L33d, L33e, 16);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s2362;
  {
    zf::Acc acc2366(st);
    for (zf::Arcs it2363(st, L32); it2363.next();) {
      rt.tick();
      const zf::Label h2364 = it2363.label;
      const zf::S t2365 = it2363.target;
      const zf::Path hp2376 = zf::Path::one(h2364);
      zf::S s2368;
      {
        zf::Acc acc2372(st);
        for (zf::Arcs it2369(st, t2365); it2369.next();) {
          rt.tick();
          const zf::Label h2370 = it2369.label;
          const zf::S t2371 = it2369.target;
          const zf::S s2374 = st.heads(t2371);
          const zf::S s2375 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L33), zf::base(s2374)), zf::base(t2371)));
          const zf::Path hp2377 = zf::Path::one(h2370);
          const zf::Path p2378 = zf::Path::cat(hp2376, hp2377);
          const zf::S r2373 = zf::mat(st, zf::wrap(zf::base(s2375), p2378));
          acc2372.add(r2373);
        }
        s2368 = acc2372.done();
      }
      const zf::S r2367 = s2368;
      acc2366.add(r2367);
    }
    s2362 = acc2366.done();
  }
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      const zf::Path hp99 = zf::Path::one(h3);
      const zf::S s100 = zf::mat(st, zf::single(st, hp99));
      const zf::S s101 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L0))));
      const zf::S s270 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L2))));
      const zf::S s409 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L4))));
      const zf::S s548 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L6))));
      const zf::S s687 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L8))));
      const zf::S s826 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L10))));
      const zf::S s965 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L12))));
      const zf::S s1104 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L14))));
      const zf::S s1243 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L16))));
      const zf::S s1382 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L18))));
      const zf::S s1521 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L20))));
      const zf::S s1660 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L22))));
      const zf::S s1799 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L24))));
      const zf::S s1938 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L26))));
      const zf::S s2077 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L28))));
      const zf::S s2216 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s100), zf::base(L30))));
      const zf::S s2379 = st.unwrap(s2362, hp99);
      zf::S s7;
      {
        zf::Acc acc11(st);
        for (zf::Arcs it8(st, t4); it8.next();) {
          rt.tick();
          const zf::Label h9 = it8.label;
          const zf::S t10 = it8.target;
          const zf::Path hp103 = zf::Path::one(h9);
          zf::S s13;
          {
            zf::Acc acc17(st);
            for (zf::Arcs it14(st, t10); it14.next();) {
              rt.tick();
              const zf::Label h15 = it14.label;
              const zf::S t16 = it14.target;
              const zf::Path hp104 = zf::Path::one(h15);
              const zf::Path p105 = zf::Path::cat(hp103, hp104);
              zf::S s19;
              {
                zf::Acc acc23(st);
                for (zf::Arcs it20(st, t16); it20.next();) {
                  rt.tick();
                  const zf::Label h21 = it20.label;
                  const zf::S t22 = it20.target;
                  const zf::Path hp106 = zf::Path::one(h21);
                  const zf::Path p107 = zf::Path::cat(p105, hp106);
                  zf::S s25;
                  {
                    zf::Acc acc29(st);
                    for (zf::Arcs it26(st, t22); it26.next();) {
                      rt.tick();
                      const zf::Label h27 = it26.label;
                      const zf::S t28 = it26.target;
                      const zf::Path hp108 = zf::Path::one(h27);
                      const zf::Path p109 = zf::Path::cat(p107, hp108);
                      zf::S s31;
                      {
                        zf::Acc acc35(st);
                        for (zf::Arcs it32(st, t28); it32.next();) {
                          rt.tick();
                          const zf::Label h33 = it32.label;
                          const zf::S t34 = it32.target;
                          const zf::Path hp110 = zf::Path::one(h33);
                          const zf::Path p111 = zf::Path::cat(p109, hp110);
                          zf::S s37;
                          {
                            zf::Acc acc41(st);
                            for (zf::Arcs it38(st, t34); it38.next();) {
                              rt.tick();
                              const zf::Label h39 = it38.label;
                              const zf::S t40 = it38.target;
                              const zf::Path hp112 = zf::Path::one(h39);
                              const zf::Path p113 = zf::Path::cat(p111, hp112);
                              zf::S s43;
                              {
                                zf::Acc acc47(st);
                                for (zf::Arcs it44(st, t40); it44.next();) {
                                  rt.tick();
                                  const zf::Label h45 = it44.label;
                                  const zf::S t46 = it44.target;
                                  const zf::Path hp114 = zf::Path::one(h45);
                                  const zf::Path p115 = zf::Path::cat(p113, hp114);
                                  zf::S s49;
                                  {
                                    zf::Acc acc53(st);
                                    for (zf::Arcs it50(st, t46); it50.next();) {
                                      rt.tick();
                                      const zf::Label h51 = it50.label;
                                      const zf::S t52 = it50.target;
                                      const zf::Path hp116 = zf::Path::one(h51);
                                      const zf::Path p117 = zf::Path::cat(p115, hp116);
                                      zf::S s55;
                                      {
                                        zf::Acc acc59(st);
                                        for (zf::Arcs it56(st, t52); it56.next();) {
                                          rt.tick();
                                          const zf::Label h57 = it56.label;
                                          const zf::S t58 = it56.target;
                                          const zf::Path hp118 = zf::Path::one(h57);
                                          const zf::Path p119 = zf::Path::cat(p117, hp118);
                                          zf::S s61;
                                          {
                                            zf::Acc acc65(st);
                                            for (zf::Arcs it62(st, t58); it62.next();) {
                                              rt.tick();
                                              const zf::Label h63 = it62.label;
                                              const zf::S t64 = it62.target;
                                              const zf::Path hp120 = zf::Path::one(h63);
                                              const zf::Path p121 = zf::Path::cat(p119, hp120);
                                              zf::S s67;
                                              {
                                                zf::Acc acc71(st);
                                                for (zf::Arcs it68(st, t64); it68.next();) {
                                                rt.tick();
                                                const zf::Label h69 = it68.label;
                                                const zf::S t70 = it68.target;
                                                const zf::Path hp122 = zf::Path::one(h69);
                                                const zf::Path p123 = zf::Path::cat(p121, hp122);
                                                zf::S s73;
                                                {
                                                zf::Acc acc77(st);
                                                for (zf::Arcs it74(st, t70); it74.next();) {
                                                rt.tick();
                                                const zf::Label h75 = it74.label;
                                                const zf::S t76 = it74.target;
                                                const zf::Path hp124 = zf::Path::one(h75);
                                                const zf::Path p125 = zf::Path::cat(p123, hp124);
                                                zf::S s79;
                                                {
                                                zf::Acc acc83(st);
                                                for (zf::Arcs it80(st, t76); it80.next();) {
                                                rt.tick();
                                                const zf::Label h81 = it80.label;
                                                const zf::S t82 = it80.target;
                                                const zf::Path hp126 = zf::Path::one(h81);
                                                const zf::Path p127 = zf::Path::cat(p125, hp126);
                                                zf::S s85;
                                                {
                                                zf::Acc acc89(st);
                                                for (zf::Arcs it86(st, t82); it86.next();) {
                                                rt.tick();
                                                const zf::Label h87 = it86.label;
                                                const zf::S t88 = it86.target;
                                                const zf::Path hp128 = zf::Path::one(h87);
                                                const zf::Path p129 = zf::Path::cat(p127, hp128);
                                                zf::S s91;
                                                {
                                                zf::Acc acc95(st);
                                                for (zf::Arcs it92(st, t88); it92.next();) {
                                                rt.tick();
                                                const zf::Label h93 = it92.label;
                                                const zf::S t94 = it92.target;
                                                const zf::Path hp130 = zf::Path::one(h93);
                                                const zf::Path p131 = zf::Path::cat(p129, hp130);
                                                const zf::S s132 = zf::mat(st, zf::single(st, p131));
                                                zf::S s102;
                                                {
                                                zf::Acc acc136(st);
                                                for (zf::Arcs it133(st, s132); it133.next();) {
                                                rt.tick();
                                                const zf::Label h134 = it133.label;
                                                const zf::S t135 = it133.target;
                                                const zf::Path hp157 = zf::Path::one(h134);
                                                const zf::Path p158 = zf::Path::cat(K1, hp157);
                                                const zf::S s159 = zf::mat(st, zf::uni(zf::base(L1), zf::single(st, p158)));
                                                zf::S s138;
                                                {
                                                zf::Acc acc142(st);
                                                for (zf::Arcs it139(st, t135); it139.next();) {
                                                rt.tick();
                                                const zf::Label h140 = it139.label;
                                                const zf::S t141 = it139.target;
                                                const zf::Path hp160 = zf::Path::one(h140);
                                                const zf::Path p161 = zf::Path::cat(K2, hp160);
                                                const zf::S s162 = zf::mat(st, zf::uni(zf::base(s159), zf::single(st, p161)));
                                                zf::S s144;
                                                {
                                                zf::Acc acc148(st);
                                                for (zf::Arcs it145(st, t141); it145.next();) {
                                                rt.tick();
                                                const zf::Label h146 = it145.label;
                                                const zf::S t147 = it145.target;
                                                const zf::Path hp163 = zf::Path::one(h146);
                                                const zf::Path p164 = zf::Path::cat(K3, hp163);
                                                const zf::S s165 = zf::mat(st, zf::uni(zf::base(s162), zf::single(st, p164)));
                                                zf::S s150;
                                                {
                                                zf::Acc acc154(st);
                                                for (zf::Arcs it151(st, t147); it151.next();) {
                                                rt.tick();
                                                const zf::Label h152 = it151.label;
                                                const zf::S t153 = it151.target;
                                                const zf::Path hp166 = zf::Path::one(h152);
                                                const zf::Path p167 = zf::Path::cat(K4, hp166);
                                                const zf::S s168 = zf::mat(st, zf::uni(zf::base(s165), zf::single(st, p167)));
                                                const zf::S s269 = f170(rt, t153, s168);
                                                const zf::S r155 = s269;
                                                acc154.add(r155);
                                                }
                                                s150 = acc154.done();
                                                }
                                                const zf::S r149 = s150;
                                                acc148.add(r149);
                                                }
                                                s144 = acc148.done();
                                                }
                                                const zf::S r143 = s144;
                                                acc142.add(r143);
                                                }
                                                s138 = acc142.done();
                                                }
                                                const zf::S r137 = s138;
                                                acc136.add(r137);
                                                }
                                                s102 = acc136.done();
                                                }
                                                zf::S s271;
                                                {
                                                zf::Acc acc275(st);
                                                for (zf::Arcs it272(st, s132); it272.next();) {
                                                rt.tick();
                                                const zf::Label h273 = it272.label;
                                                const zf::S t274 = it272.target;
                                                const zf::Path hp296 = zf::Path::one(h273);
                                                const zf::Path p297 = zf::Path::cat(K15, hp296);
                                                const zf::S s298 = zf::mat(st, zf::uni(zf::base(L3), zf::single(st, p297)));
                                                zf::S s277;
                                                {
                                                zf::Acc acc281(st);
                                                for (zf::Arcs it278(st, t274); it278.next();) {
                                                rt.tick();
                                                const zf::Label h279 = it278.label;
                                                const zf::S t280 = it278.target;
                                                const zf::Path hp299 = zf::Path::one(h279);
                                                const zf::Path p300 = zf::Path::cat(K2, hp299);
                                                const zf::S s301 = zf::mat(st, zf::uni(zf::base(s298), zf::single(st, p300)));
                                                zf::S s283;
                                                {
                                                zf::Acc acc287(st);
                                                for (zf::Arcs it284(st, t280); it284.next();) {
                                                rt.tick();
                                                const zf::Label h285 = it284.label;
                                                const zf::S t286 = it284.target;
                                                const zf::Path hp302 = zf::Path::one(h285);
                                                const zf::Path p303 = zf::Path::cat(K3, hp302);
                                                const zf::S s304 = zf::mat(st, zf::uni(zf::base(s301), zf::single(st, p303)));
                                                zf::S s289;
                                                {
                                                zf::Acc acc293(st);
                                                for (zf::Arcs it290(st, t286); it290.next();) {
                                                rt.tick();
                                                const zf::Label h291 = it290.label;
                                                const zf::S t292 = it290.target;
                                                const zf::Path hp305 = zf::Path::one(h291);
                                                const zf::Path p306 = zf::Path::cat(K4, hp305);
                                                const zf::S s307 = zf::mat(st, zf::uni(zf::base(s304), zf::single(st, p306)));
                                                const zf::S s408 = f309(rt, t292, s307);
                                                const zf::S r294 = s408;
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
                                                zf::S s410;
                                                {
                                                zf::Acc acc414(st);
                                                for (zf::Arcs it411(st, s132); it411.next();) {
                                                rt.tick();
                                                const zf::Label h412 = it411.label;
                                                const zf::S t413 = it411.target;
                                                const zf::Path hp435 = zf::Path::one(h412);
                                                const zf::Path p436 = zf::Path::cat(K15, hp435);
                                                const zf::S s437 = zf::mat(st, zf::uni(zf::base(L5), zf::single(st, p436)));
                                                zf::S s416;
                                                {
                                                zf::Acc acc420(st);
                                                for (zf::Arcs it417(st, t413); it417.next();) {
                                                rt.tick();
                                                const zf::Label h418 = it417.label;
                                                const zf::S t419 = it417.target;
                                                const zf::Path hp438 = zf::Path::one(h418);
                                                const zf::Path p439 = zf::Path::cat(K1, hp438);
                                                const zf::S s440 = zf::mat(st, zf::uni(zf::base(s437), zf::single(st, p439)));
                                                zf::S s422;
                                                {
                                                zf::Acc acc426(st);
                                                for (zf::Arcs it423(st, t419); it423.next();) {
                                                rt.tick();
                                                const zf::Label h424 = it423.label;
                                                const zf::S t425 = it423.target;
                                                const zf::Path hp441 = zf::Path::one(h424);
                                                const zf::Path p442 = zf::Path::cat(K3, hp441);
                                                const zf::S s443 = zf::mat(st, zf::uni(zf::base(s440), zf::single(st, p442)));
                                                zf::S s428;
                                                {
                                                zf::Acc acc432(st);
                                                for (zf::Arcs it429(st, t425); it429.next();) {
                                                rt.tick();
                                                const zf::Label h430 = it429.label;
                                                const zf::S t431 = it429.target;
                                                const zf::Path hp444 = zf::Path::one(h430);
                                                const zf::Path p445 = zf::Path::cat(K4, hp444);
                                                const zf::S s446 = zf::mat(st, zf::uni(zf::base(s443), zf::single(st, p445)));
                                                const zf::S s547 = f448(rt, t431, s446);
                                                const zf::S r433 = s547;
                                                acc432.add(r433);
                                                }
                                                s428 = acc432.done();
                                                }
                                                const zf::S r427 = s428;
                                                acc426.add(r427);
                                                }
                                                s422 = acc426.done();
                                                }
                                                const zf::S r421 = s422;
                                                acc420.add(r421);
                                                }
                                                s416 = acc420.done();
                                                }
                                                const zf::S r415 = s416;
                                                acc414.add(r415);
                                                }
                                                s410 = acc414.done();
                                                }
                                                zf::S s549;
                                                {
                                                zf::Acc acc553(st);
                                                for (zf::Arcs it550(st, s132); it550.next();) {
                                                rt.tick();
                                                const zf::Label h551 = it550.label;
                                                const zf::S t552 = it550.target;
                                                const zf::Path hp574 = zf::Path::one(h551);
                                                const zf::Path p575 = zf::Path::cat(K15, hp574);
                                                const zf::S s576 = zf::mat(st, zf::uni(zf::base(L7), zf::single(st, p575)));
                                                zf::S s555;
                                                {
                                                zf::Acc acc559(st);
                                                for (zf::Arcs it556(st, t552); it556.next();) {
                                                rt.tick();
                                                const zf::Label h557 = it556.label;
                                                const zf::S t558 = it556.target;
                                                const zf::Path hp577 = zf::Path::one(h557);
                                                const zf::Path p578 = zf::Path::cat(K1, hp577);
                                                const zf::S s579 = zf::mat(st, zf::uni(zf::base(s576), zf::single(st, p578)));
                                                zf::S s561;
                                                {
                                                zf::Acc acc565(st);
                                                for (zf::Arcs it562(st, t558); it562.next();) {
                                                rt.tick();
                                                const zf::Label h563 = it562.label;
                                                const zf::S t564 = it562.target;
                                                const zf::Path hp580 = zf::Path::one(h563);
                                                const zf::Path p581 = zf::Path::cat(K2, hp580);
                                                const zf::S s582 = zf::mat(st, zf::uni(zf::base(s579), zf::single(st, p581)));
                                                zf::S s567;
                                                {
                                                zf::Acc acc571(st);
                                                for (zf::Arcs it568(st, t564); it568.next();) {
                                                rt.tick();
                                                const zf::Label h569 = it568.label;
                                                const zf::S t570 = it568.target;
                                                const zf::Path hp583 = zf::Path::one(h569);
                                                const zf::Path p584 = zf::Path::cat(K4, hp583);
                                                const zf::S s585 = zf::mat(st, zf::uni(zf::base(s582), zf::single(st, p584)));
                                                const zf::S s686 = f587(rt, t570, s585);
                                                const zf::S r572 = s686;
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
                                                zf::S s688;
                                                {
                                                zf::Acc acc692(st);
                                                for (zf::Arcs it689(st, s132); it689.next();) {
                                                rt.tick();
                                                const zf::Label h690 = it689.label;
                                                const zf::S t691 = it689.target;
                                                const zf::Path hp713 = zf::Path::one(h690);
                                                const zf::Path p714 = zf::Path::cat(K15, hp713);
                                                const zf::S s715 = zf::mat(st, zf::uni(zf::base(L9), zf::single(st, p714)));
                                                zf::S s694;
                                                {
                                                zf::Acc acc698(st);
                                                for (zf::Arcs it695(st, t691); it695.next();) {
                                                rt.tick();
                                                const zf::Label h696 = it695.label;
                                                const zf::S t697 = it695.target;
                                                const zf::Path hp716 = zf::Path::one(h696);
                                                const zf::Path p717 = zf::Path::cat(K1, hp716);
                                                const zf::S s718 = zf::mat(st, zf::uni(zf::base(s715), zf::single(st, p717)));
                                                zf::S s700;
                                                {
                                                zf::Acc acc704(st);
                                                for (zf::Arcs it701(st, t697); it701.next();) {
                                                rt.tick();
                                                const zf::Label h702 = it701.label;
                                                const zf::S t703 = it701.target;
                                                const zf::Path hp719 = zf::Path::one(h702);
                                                const zf::Path p720 = zf::Path::cat(K2, hp719);
                                                const zf::S s721 = zf::mat(st, zf::uni(zf::base(s718), zf::single(st, p720)));
                                                zf::S s706;
                                                {
                                                zf::Acc acc710(st);
                                                for (zf::Arcs it707(st, t703); it707.next();) {
                                                rt.tick();
                                                const zf::Label h708 = it707.label;
                                                const zf::S t709 = it707.target;
                                                const zf::Path hp722 = zf::Path::one(h708);
                                                const zf::Path p723 = zf::Path::cat(K3, hp722);
                                                const zf::S s724 = zf::mat(st, zf::uni(zf::base(s721), zf::single(st, p723)));
                                                const zf::S s825 = f726(rt, t709, s724);
                                                const zf::S r711 = s825;
                                                acc710.add(r711);
                                                }
                                                s706 = acc710.done();
                                                }
                                                const zf::S r705 = s706;
                                                acc704.add(r705);
                                                }
                                                s700 = acc704.done();
                                                }
                                                const zf::S r699 = s700;
                                                acc698.add(r699);
                                                }
                                                s694 = acc698.done();
                                                }
                                                const zf::S r693 = s694;
                                                acc692.add(r693);
                                                }
                                                s688 = acc692.done();
                                                }
                                                zf::S s827;
                                                {
                                                zf::Acc acc831(st);
                                                for (zf::Arcs it828(st, s132); it828.next();) {
                                                rt.tick();
                                                const zf::Label h829 = it828.label;
                                                const zf::S t830 = it828.target;
                                                const zf::Path hp852 = zf::Path::one(h829);
                                                const zf::Path p853 = zf::Path::cat(K15, hp852);
                                                const zf::S s854 = zf::mat(st, zf::uni(zf::base(L11), zf::single(st, p853)));
                                                zf::S s833;
                                                {
                                                zf::Acc acc837(st);
                                                for (zf::Arcs it834(st, t830); it834.next();) {
                                                rt.tick();
                                                const zf::Label h835 = it834.label;
                                                const zf::S t836 = it834.target;
                                                const zf::Path hp855 = zf::Path::one(h835);
                                                const zf::Path p856 = zf::Path::cat(K1, hp855);
                                                const zf::S s857 = zf::mat(st, zf::uni(zf::base(s854), zf::single(st, p856)));
                                                zf::S s839;
                                                {
                                                zf::Acc acc843(st);
                                                for (zf::Arcs it840(st, t836); it840.next();) {
                                                rt.tick();
                                                const zf::Label h841 = it840.label;
                                                const zf::S t842 = it840.target;
                                                const zf::Path hp858 = zf::Path::one(h841);
                                                const zf::Path p859 = zf::Path::cat(K2, hp858);
                                                const zf::S s860 = zf::mat(st, zf::uni(zf::base(s857), zf::single(st, p859)));
                                                zf::S s845;
                                                {
                                                zf::Acc acc849(st);
                                                for (zf::Arcs it846(st, t842); it846.next();) {
                                                rt.tick();
                                                const zf::Label h847 = it846.label;
                                                const zf::S t848 = it846.target;
                                                const zf::Path hp861 = zf::Path::one(h847);
                                                const zf::Path p862 = zf::Path::cat(K3, hp861);
                                                const zf::S s863 = zf::mat(st, zf::uni(zf::base(s860), zf::single(st, p862)));
                                                const zf::S s964 = f865(rt, t848, s863);
                                                const zf::S r850 = s964;
                                                acc849.add(r850);
                                                }
                                                s845 = acc849.done();
                                                }
                                                const zf::S r844 = s845;
                                                acc843.add(r844);
                                                }
                                                s839 = acc843.done();
                                                }
                                                const zf::S r838 = s839;
                                                acc837.add(r838);
                                                }
                                                s833 = acc837.done();
                                                }
                                                const zf::S r832 = s833;
                                                acc831.add(r832);
                                                }
                                                s827 = acc831.done();
                                                }
                                                zf::S s966;
                                                {
                                                zf::Acc acc970(st);
                                                for (zf::Arcs it967(st, s132); it967.next();) {
                                                rt.tick();
                                                const zf::Label h968 = it967.label;
                                                const zf::S t969 = it967.target;
                                                const zf::Path hp991 = zf::Path::one(h968);
                                                const zf::Path p992 = zf::Path::cat(K15, hp991);
                                                const zf::S s993 = zf::mat(st, zf::uni(zf::base(L13), zf::single(st, p992)));
                                                zf::S s972;
                                                {
                                                zf::Acc acc976(st);
                                                for (zf::Arcs it973(st, t969); it973.next();) {
                                                rt.tick();
                                                const zf::Label h974 = it973.label;
                                                const zf::S t975 = it973.target;
                                                const zf::Path hp994 = zf::Path::one(h974);
                                                const zf::Path p995 = zf::Path::cat(K1, hp994);
                                                const zf::S s996 = zf::mat(st, zf::uni(zf::base(s993), zf::single(st, p995)));
                                                zf::S s978;
                                                {
                                                zf::Acc acc982(st);
                                                for (zf::Arcs it979(st, t975); it979.next();) {
                                                rt.tick();
                                                const zf::Label h980 = it979.label;
                                                const zf::S t981 = it979.target;
                                                const zf::Path hp997 = zf::Path::one(h980);
                                                const zf::Path p998 = zf::Path::cat(K2, hp997);
                                                const zf::S s999 = zf::mat(st, zf::uni(zf::base(s996), zf::single(st, p998)));
                                                zf::S s984;
                                                {
                                                zf::Acc acc988(st);
                                                for (zf::Arcs it985(st, t981); it985.next();) {
                                                rt.tick();
                                                const zf::Label h986 = it985.label;
                                                const zf::S t987 = it985.target;
                                                const zf::Path hp1000 = zf::Path::one(h986);
                                                const zf::Path p1001 = zf::Path::cat(K3, hp1000);
                                                const zf::S s1002 = zf::mat(st, zf::uni(zf::base(s999), zf::single(st, p1001)));
                                                const zf::S s1103 = f1004(rt, t987, s1002);
                                                const zf::S r989 = s1103;
                                                acc988.add(r989);
                                                }
                                                s984 = acc988.done();
                                                }
                                                const zf::S r983 = s984;
                                                acc982.add(r983);
                                                }
                                                s978 = acc982.done();
                                                }
                                                const zf::S r977 = s978;
                                                acc976.add(r977);
                                                }
                                                s972 = acc976.done();
                                                }
                                                const zf::S r971 = s972;
                                                acc970.add(r971);
                                                }
                                                s966 = acc970.done();
                                                }
                                                zf::S s1105;
                                                {
                                                zf::Acc acc1109(st);
                                                for (zf::Arcs it1106(st, s132); it1106.next();) {
                                                rt.tick();
                                                const zf::Label h1107 = it1106.label;
                                                const zf::S t1108 = it1106.target;
                                                const zf::Path hp1130 = zf::Path::one(h1107);
                                                const zf::Path p1131 = zf::Path::cat(K15, hp1130);
                                                const zf::S s1132 = zf::mat(st, zf::uni(zf::base(L15), zf::single(st, p1131)));
                                                zf::S s1111;
                                                {
                                                zf::Acc acc1115(st);
                                                for (zf::Arcs it1112(st, t1108); it1112.next();) {
                                                rt.tick();
                                                const zf::Label h1113 = it1112.label;
                                                const zf::S t1114 = it1112.target;
                                                const zf::Path hp1133 = zf::Path::one(h1113);
                                                const zf::Path p1134 = zf::Path::cat(K1, hp1133);
                                                const zf::S s1135 = zf::mat(st, zf::uni(zf::base(s1132), zf::single(st, p1134)));
                                                zf::S s1117;
                                                {
                                                zf::Acc acc1121(st);
                                                for (zf::Arcs it1118(st, t1114); it1118.next();) {
                                                rt.tick();
                                                const zf::Label h1119 = it1118.label;
                                                const zf::S t1120 = it1118.target;
                                                const zf::Path hp1136 = zf::Path::one(h1119);
                                                const zf::Path p1137 = zf::Path::cat(K2, hp1136);
                                                const zf::S s1138 = zf::mat(st, zf::uni(zf::base(s1135), zf::single(st, p1137)));
                                                zf::S s1123;
                                                {
                                                zf::Acc acc1127(st);
                                                for (zf::Arcs it1124(st, t1120); it1124.next();) {
                                                rt.tick();
                                                const zf::Label h1125 = it1124.label;
                                                const zf::S t1126 = it1124.target;
                                                const zf::Path hp1139 = zf::Path::one(h1125);
                                                const zf::Path p1140 = zf::Path::cat(K3, hp1139);
                                                const zf::S s1141 = zf::mat(st, zf::uni(zf::base(s1138), zf::single(st, p1140)));
                                                const zf::S s1242 = f1143(rt, t1126, s1141);
                                                const zf::S r1128 = s1242;
                                                acc1127.add(r1128);
                                                }
                                                s1123 = acc1127.done();
                                                }
                                                const zf::S r1122 = s1123;
                                                acc1121.add(r1122);
                                                }
                                                s1117 = acc1121.done();
                                                }
                                                const zf::S r1116 = s1117;
                                                acc1115.add(r1116);
                                                }
                                                s1111 = acc1115.done();
                                                }
                                                const zf::S r1110 = s1111;
                                                acc1109.add(r1110);
                                                }
                                                s1105 = acc1109.done();
                                                }
                                                zf::S s1244;
                                                {
                                                zf::Acc acc1248(st);
                                                for (zf::Arcs it1245(st, s132); it1245.next();) {
                                                rt.tick();
                                                const zf::Label h1246 = it1245.label;
                                                const zf::S t1247 = it1245.target;
                                                const zf::Path hp1269 = zf::Path::one(h1246);
                                                const zf::Path p1270 = zf::Path::cat(K15, hp1269);
                                                const zf::S s1271 = zf::mat(st, zf::uni(zf::base(L17), zf::single(st, p1270)));
                                                zf::S s1250;
                                                {
                                                zf::Acc acc1254(st);
                                                for (zf::Arcs it1251(st, t1247); it1251.next();) {
                                                rt.tick();
                                                const zf::Label h1252 = it1251.label;
                                                const zf::S t1253 = it1251.target;
                                                const zf::Path hp1272 = zf::Path::one(h1252);
                                                const zf::Path p1273 = zf::Path::cat(K1, hp1272);
                                                const zf::S s1274 = zf::mat(st, zf::uni(zf::base(s1271), zf::single(st, p1273)));
                                                zf::S s1256;
                                                {
                                                zf::Acc acc1260(st);
                                                for (zf::Arcs it1257(st, t1253); it1257.next();) {
                                                rt.tick();
                                                const zf::Label h1258 = it1257.label;
                                                const zf::S t1259 = it1257.target;
                                                const zf::Path hp1275 = zf::Path::one(h1258);
                                                const zf::Path p1276 = zf::Path::cat(K2, hp1275);
                                                const zf::S s1277 = zf::mat(st, zf::uni(zf::base(s1274), zf::single(st, p1276)));
                                                zf::S s1262;
                                                {
                                                zf::Acc acc1266(st);
                                                for (zf::Arcs it1263(st, t1259); it1263.next();) {
                                                rt.tick();
                                                const zf::Label h1264 = it1263.label;
                                                const zf::S t1265 = it1263.target;
                                                const zf::Path hp1278 = zf::Path::one(h1264);
                                                const zf::Path p1279 = zf::Path::cat(K3, hp1278);
                                                const zf::S s1280 = zf::mat(st, zf::uni(zf::base(s1277), zf::single(st, p1279)));
                                                const zf::S s1381 = f1282(rt, t1265, s1280);
                                                const zf::S r1267 = s1381;
                                                acc1266.add(r1267);
                                                }
                                                s1262 = acc1266.done();
                                                }
                                                const zf::S r1261 = s1262;
                                                acc1260.add(r1261);
                                                }
                                                s1256 = acc1260.done();
                                                }
                                                const zf::S r1255 = s1256;
                                                acc1254.add(r1255);
                                                }
                                                s1250 = acc1254.done();
                                                }
                                                const zf::S r1249 = s1250;
                                                acc1248.add(r1249);
                                                }
                                                s1244 = acc1248.done();
                                                }
                                                zf::S s1383;
                                                {
                                                zf::Acc acc1387(st);
                                                for (zf::Arcs it1384(st, s132); it1384.next();) {
                                                rt.tick();
                                                const zf::Label h1385 = it1384.label;
                                                const zf::S t1386 = it1384.target;
                                                const zf::Path hp1408 = zf::Path::one(h1385);
                                                const zf::Path p1409 = zf::Path::cat(K15, hp1408);
                                                const zf::S s1410 = zf::mat(st, zf::uni(zf::base(L19), zf::single(st, p1409)));
                                                zf::S s1389;
                                                {
                                                zf::Acc acc1393(st);
                                                for (zf::Arcs it1390(st, t1386); it1390.next();) {
                                                rt.tick();
                                                const zf::Label h1391 = it1390.label;
                                                const zf::S t1392 = it1390.target;
                                                const zf::Path hp1411 = zf::Path::one(h1391);
                                                const zf::Path p1412 = zf::Path::cat(K1, hp1411);
                                                const zf::S s1413 = zf::mat(st, zf::uni(zf::base(s1410), zf::single(st, p1412)));
                                                zf::S s1395;
                                                {
                                                zf::Acc acc1399(st);
                                                for (zf::Arcs it1396(st, t1392); it1396.next();) {
                                                rt.tick();
                                                const zf::Label h1397 = it1396.label;
                                                const zf::S t1398 = it1396.target;
                                                const zf::Path hp1414 = zf::Path::one(h1397);
                                                const zf::Path p1415 = zf::Path::cat(K2, hp1414);
                                                const zf::S s1416 = zf::mat(st, zf::uni(zf::base(s1413), zf::single(st, p1415)));
                                                zf::S s1401;
                                                {
                                                zf::Acc acc1405(st);
                                                for (zf::Arcs it1402(st, t1398); it1402.next();) {
                                                rt.tick();
                                                const zf::Label h1403 = it1402.label;
                                                const zf::S t1404 = it1402.target;
                                                const zf::Path hp1417 = zf::Path::one(h1403);
                                                const zf::Path p1418 = zf::Path::cat(K3, hp1417);
                                                const zf::S s1419 = zf::mat(st, zf::uni(zf::base(s1416), zf::single(st, p1418)));
                                                const zf::S s1520 = f1421(rt, t1404, s1419);
                                                const zf::S r1406 = s1520;
                                                acc1405.add(r1406);
                                                }
                                                s1401 = acc1405.done();
                                                }
                                                const zf::S r1400 = s1401;
                                                acc1399.add(r1400);
                                                }
                                                s1395 = acc1399.done();
                                                }
                                                const zf::S r1394 = s1395;
                                                acc1393.add(r1394);
                                                }
                                                s1389 = acc1393.done();
                                                }
                                                const zf::S r1388 = s1389;
                                                acc1387.add(r1388);
                                                }
                                                s1383 = acc1387.done();
                                                }
                                                zf::S s1522;
                                                {
                                                zf::Acc acc1526(st);
                                                for (zf::Arcs it1523(st, s132); it1523.next();) {
                                                rt.tick();
                                                const zf::Label h1524 = it1523.label;
                                                const zf::S t1525 = it1523.target;
                                                const zf::Path hp1547 = zf::Path::one(h1524);
                                                const zf::Path p1548 = zf::Path::cat(K15, hp1547);
                                                const zf::S s1549 = zf::mat(st, zf::uni(zf::base(L21), zf::single(st, p1548)));
                                                zf::S s1528;
                                                {
                                                zf::Acc acc1532(st);
                                                for (zf::Arcs it1529(st, t1525); it1529.next();) {
                                                rt.tick();
                                                const zf::Label h1530 = it1529.label;
                                                const zf::S t1531 = it1529.target;
                                                const zf::Path hp1550 = zf::Path::one(h1530);
                                                const zf::Path p1551 = zf::Path::cat(K1, hp1550);
                                                const zf::S s1552 = zf::mat(st, zf::uni(zf::base(s1549), zf::single(st, p1551)));
                                                zf::S s1534;
                                                {
                                                zf::Acc acc1538(st);
                                                for (zf::Arcs it1535(st, t1531); it1535.next();) {
                                                rt.tick();
                                                const zf::Label h1536 = it1535.label;
                                                const zf::S t1537 = it1535.target;
                                                const zf::Path hp1553 = zf::Path::one(h1536);
                                                const zf::Path p1554 = zf::Path::cat(K2, hp1553);
                                                const zf::S s1555 = zf::mat(st, zf::uni(zf::base(s1552), zf::single(st, p1554)));
                                                zf::S s1540;
                                                {
                                                zf::Acc acc1544(st);
                                                for (zf::Arcs it1541(st, t1537); it1541.next();) {
                                                rt.tick();
                                                const zf::Label h1542 = it1541.label;
                                                const zf::S t1543 = it1541.target;
                                                const zf::Path hp1556 = zf::Path::one(h1542);
                                                const zf::Path p1557 = zf::Path::cat(K3, hp1556);
                                                const zf::S s1558 = zf::mat(st, zf::uni(zf::base(s1555), zf::single(st, p1557)));
                                                const zf::S s1659 = f1560(rt, t1543, s1558);
                                                const zf::S r1545 = s1659;
                                                acc1544.add(r1545);
                                                }
                                                s1540 = acc1544.done();
                                                }
                                                const zf::S r1539 = s1540;
                                                acc1538.add(r1539);
                                                }
                                                s1534 = acc1538.done();
                                                }
                                                const zf::S r1533 = s1534;
                                                acc1532.add(r1533);
                                                }
                                                s1528 = acc1532.done();
                                                }
                                                const zf::S r1527 = s1528;
                                                acc1526.add(r1527);
                                                }
                                                s1522 = acc1526.done();
                                                }
                                                zf::S s1661;
                                                {
                                                zf::Acc acc1665(st);
                                                for (zf::Arcs it1662(st, s132); it1662.next();) {
                                                rt.tick();
                                                const zf::Label h1663 = it1662.label;
                                                const zf::S t1664 = it1662.target;
                                                const zf::Path hp1686 = zf::Path::one(h1663);
                                                const zf::Path p1687 = zf::Path::cat(K15, hp1686);
                                                const zf::S s1688 = zf::mat(st, zf::uni(zf::base(L23), zf::single(st, p1687)));
                                                zf::S s1667;
                                                {
                                                zf::Acc acc1671(st);
                                                for (zf::Arcs it1668(st, t1664); it1668.next();) {
                                                rt.tick();
                                                const zf::Label h1669 = it1668.label;
                                                const zf::S t1670 = it1668.target;
                                                const zf::Path hp1689 = zf::Path::one(h1669);
                                                const zf::Path p1690 = zf::Path::cat(K1, hp1689);
                                                const zf::S s1691 = zf::mat(st, zf::uni(zf::base(s1688), zf::single(st, p1690)));
                                                zf::S s1673;
                                                {
                                                zf::Acc acc1677(st);
                                                for (zf::Arcs it1674(st, t1670); it1674.next();) {
                                                rt.tick();
                                                const zf::Label h1675 = it1674.label;
                                                const zf::S t1676 = it1674.target;
                                                const zf::Path hp1692 = zf::Path::one(h1675);
                                                const zf::Path p1693 = zf::Path::cat(K2, hp1692);
                                                const zf::S s1694 = zf::mat(st, zf::uni(zf::base(s1691), zf::single(st, p1693)));
                                                zf::S s1679;
                                                {
                                                zf::Acc acc1683(st);
                                                for (zf::Arcs it1680(st, t1676); it1680.next();) {
                                                rt.tick();
                                                const zf::Label h1681 = it1680.label;
                                                const zf::S t1682 = it1680.target;
                                                const zf::Path hp1695 = zf::Path::one(h1681);
                                                const zf::Path p1696 = zf::Path::cat(K3, hp1695);
                                                const zf::S s1697 = zf::mat(st, zf::uni(zf::base(s1694), zf::single(st, p1696)));
                                                const zf::S s1798 = f1699(rt, t1682, s1697);
                                                const zf::S r1684 = s1798;
                                                acc1683.add(r1684);
                                                }
                                                s1679 = acc1683.done();
                                                }
                                                const zf::S r1678 = s1679;
                                                acc1677.add(r1678);
                                                }
                                                s1673 = acc1677.done();
                                                }
                                                const zf::S r1672 = s1673;
                                                acc1671.add(r1672);
                                                }
                                                s1667 = acc1671.done();
                                                }
                                                const zf::S r1666 = s1667;
                                                acc1665.add(r1666);
                                                }
                                                s1661 = acc1665.done();
                                                }
                                                zf::S s1800;
                                                {
                                                zf::Acc acc1804(st);
                                                for (zf::Arcs it1801(st, s132); it1801.next();) {
                                                rt.tick();
                                                const zf::Label h1802 = it1801.label;
                                                const zf::S t1803 = it1801.target;
                                                const zf::Path hp1825 = zf::Path::one(h1802);
                                                const zf::Path p1826 = zf::Path::cat(K15, hp1825);
                                                const zf::S s1827 = zf::mat(st, zf::uni(zf::base(L25), zf::single(st, p1826)));
                                                zf::S s1806;
                                                {
                                                zf::Acc acc1810(st);
                                                for (zf::Arcs it1807(st, t1803); it1807.next();) {
                                                rt.tick();
                                                const zf::Label h1808 = it1807.label;
                                                const zf::S t1809 = it1807.target;
                                                const zf::Path hp1828 = zf::Path::one(h1808);
                                                const zf::Path p1829 = zf::Path::cat(K1, hp1828);
                                                const zf::S s1830 = zf::mat(st, zf::uni(zf::base(s1827), zf::single(st, p1829)));
                                                zf::S s1812;
                                                {
                                                zf::Acc acc1816(st);
                                                for (zf::Arcs it1813(st, t1809); it1813.next();) {
                                                rt.tick();
                                                const zf::Label h1814 = it1813.label;
                                                const zf::S t1815 = it1813.target;
                                                const zf::Path hp1831 = zf::Path::one(h1814);
                                                const zf::Path p1832 = zf::Path::cat(K2, hp1831);
                                                const zf::S s1833 = zf::mat(st, zf::uni(zf::base(s1830), zf::single(st, p1832)));
                                                zf::S s1818;
                                                {
                                                zf::Acc acc1822(st);
                                                for (zf::Arcs it1819(st, t1815); it1819.next();) {
                                                rt.tick();
                                                const zf::Label h1820 = it1819.label;
                                                const zf::S t1821 = it1819.target;
                                                const zf::Path hp1834 = zf::Path::one(h1820);
                                                const zf::Path p1835 = zf::Path::cat(K3, hp1834);
                                                const zf::S s1836 = zf::mat(st, zf::uni(zf::base(s1833), zf::single(st, p1835)));
                                                const zf::S s1937 = f1838(rt, t1821, s1836);
                                                const zf::S r1823 = s1937;
                                                acc1822.add(r1823);
                                                }
                                                s1818 = acc1822.done();
                                                }
                                                const zf::S r1817 = s1818;
                                                acc1816.add(r1817);
                                                }
                                                s1812 = acc1816.done();
                                                }
                                                const zf::S r1811 = s1812;
                                                acc1810.add(r1811);
                                                }
                                                s1806 = acc1810.done();
                                                }
                                                const zf::S r1805 = s1806;
                                                acc1804.add(r1805);
                                                }
                                                s1800 = acc1804.done();
                                                }
                                                zf::S s1939;
                                                {
                                                zf::Acc acc1943(st);
                                                for (zf::Arcs it1940(st, s132); it1940.next();) {
                                                rt.tick();
                                                const zf::Label h1941 = it1940.label;
                                                const zf::S t1942 = it1940.target;
                                                const zf::Path hp1964 = zf::Path::one(h1941);
                                                const zf::Path p1965 = zf::Path::cat(K15, hp1964);
                                                const zf::S s1966 = zf::mat(st, zf::uni(zf::base(L27), zf::single(st, p1965)));
                                                zf::S s1945;
                                                {
                                                zf::Acc acc1949(st);
                                                for (zf::Arcs it1946(st, t1942); it1946.next();) {
                                                rt.tick();
                                                const zf::Label h1947 = it1946.label;
                                                const zf::S t1948 = it1946.target;
                                                const zf::Path hp1967 = zf::Path::one(h1947);
                                                const zf::Path p1968 = zf::Path::cat(K1, hp1967);
                                                const zf::S s1969 = zf::mat(st, zf::uni(zf::base(s1966), zf::single(st, p1968)));
                                                zf::S s1951;
                                                {
                                                zf::Acc acc1955(st);
                                                for (zf::Arcs it1952(st, t1948); it1952.next();) {
                                                rt.tick();
                                                const zf::Label h1953 = it1952.label;
                                                const zf::S t1954 = it1952.target;
                                                const zf::Path hp1970 = zf::Path::one(h1953);
                                                const zf::Path p1971 = zf::Path::cat(K2, hp1970);
                                                const zf::S s1972 = zf::mat(st, zf::uni(zf::base(s1969), zf::single(st, p1971)));
                                                zf::S s1957;
                                                {
                                                zf::Acc acc1961(st);
                                                for (zf::Arcs it1958(st, t1954); it1958.next();) {
                                                rt.tick();
                                                const zf::Label h1959 = it1958.label;
                                                const zf::S t1960 = it1958.target;
                                                const zf::Path hp1973 = zf::Path::one(h1959);
                                                const zf::Path p1974 = zf::Path::cat(K3, hp1973);
                                                const zf::S s1975 = zf::mat(st, zf::uni(zf::base(s1972), zf::single(st, p1974)));
                                                const zf::S s2076 = f1977(rt, t1960, s1975);
                                                const zf::S r1962 = s2076;
                                                acc1961.add(r1962);
                                                }
                                                s1957 = acc1961.done();
                                                }
                                                const zf::S r1956 = s1957;
                                                acc1955.add(r1956);
                                                }
                                                s1951 = acc1955.done();
                                                }
                                                const zf::S r1950 = s1951;
                                                acc1949.add(r1950);
                                                }
                                                s1945 = acc1949.done();
                                                }
                                                const zf::S r1944 = s1945;
                                                acc1943.add(r1944);
                                                }
                                                s1939 = acc1943.done();
                                                }
                                                zf::S s2078;
                                                {
                                                zf::Acc acc2082(st);
                                                for (zf::Arcs it2079(st, s132); it2079.next();) {
                                                rt.tick();
                                                const zf::Label h2080 = it2079.label;
                                                const zf::S t2081 = it2079.target;
                                                const zf::Path hp2103 = zf::Path::one(h2080);
                                                const zf::Path p2104 = zf::Path::cat(K15, hp2103);
                                                const zf::S s2105 = zf::mat(st, zf::uni(zf::base(L29), zf::single(st, p2104)));
                                                zf::S s2084;
                                                {
                                                zf::Acc acc2088(st);
                                                for (zf::Arcs it2085(st, t2081); it2085.next();) {
                                                rt.tick();
                                                const zf::Label h2086 = it2085.label;
                                                const zf::S t2087 = it2085.target;
                                                const zf::Path hp2106 = zf::Path::one(h2086);
                                                const zf::Path p2107 = zf::Path::cat(K1, hp2106);
                                                const zf::S s2108 = zf::mat(st, zf::uni(zf::base(s2105), zf::single(st, p2107)));
                                                zf::S s2090;
                                                {
                                                zf::Acc acc2094(st);
                                                for (zf::Arcs it2091(st, t2087); it2091.next();) {
                                                rt.tick();
                                                const zf::Label h2092 = it2091.label;
                                                const zf::S t2093 = it2091.target;
                                                const zf::Path hp2109 = zf::Path::one(h2092);
                                                const zf::Path p2110 = zf::Path::cat(K2, hp2109);
                                                const zf::S s2111 = zf::mat(st, zf::uni(zf::base(s2108), zf::single(st, p2110)));
                                                zf::S s2096;
                                                {
                                                zf::Acc acc2100(st);
                                                for (zf::Arcs it2097(st, t2093); it2097.next();) {
                                                rt.tick();
                                                const zf::Label h2098 = it2097.label;
                                                const zf::S t2099 = it2097.target;
                                                const zf::Path hp2112 = zf::Path::one(h2098);
                                                const zf::Path p2113 = zf::Path::cat(K3, hp2112);
                                                const zf::S s2114 = zf::mat(st, zf::uni(zf::base(s2111), zf::single(st, p2113)));
                                                const zf::S s2215 = f2116(rt, t2099, s2114);
                                                const zf::S r2101 = s2215;
                                                acc2100.add(r2101);
                                                }
                                                s2096 = acc2100.done();
                                                }
                                                const zf::S r2095 = s2096;
                                                acc2094.add(r2095);
                                                }
                                                s2090 = acc2094.done();
                                                }
                                                const zf::S r2089 = s2090;
                                                acc2088.add(r2089);
                                                }
                                                s2084 = acc2088.done();
                                                }
                                                const zf::S r2083 = s2084;
                                                acc2082.add(r2083);
                                                }
                                                s2078 = acc2082.done();
                                                }
                                                zf::S s2217;
                                                {
                                                zf::Acc acc2221(st);
                                                for (zf::Arcs it2218(st, s132); it2218.next();) {
                                                rt.tick();
                                                const zf::Label h2219 = it2218.label;
                                                const zf::S t2220 = it2218.target;
                                                const zf::Path hp2242 = zf::Path::one(h2219);
                                                const zf::Path p2243 = zf::Path::cat(K15, hp2242);
                                                const zf::S s2244 = zf::mat(st, zf::uni(zf::base(L31), zf::single(st, p2243)));
                                                zf::S s2223;
                                                {
                                                zf::Acc acc2227(st);
                                                for (zf::Arcs it2224(st, t2220); it2224.next();) {
                                                rt.tick();
                                                const zf::Label h2225 = it2224.label;
                                                const zf::S t2226 = it2224.target;
                                                const zf::Path hp2245 = zf::Path::one(h2225);
                                                const zf::Path p2246 = zf::Path::cat(K1, hp2245);
                                                const zf::S s2247 = zf::mat(st, zf::uni(zf::base(s2244), zf::single(st, p2246)));
                                                zf::S s2229;
                                                {
                                                zf::Acc acc2233(st);
                                                for (zf::Arcs it2230(st, t2226); it2230.next();) {
                                                rt.tick();
                                                const zf::Label h2231 = it2230.label;
                                                const zf::S t2232 = it2230.target;
                                                const zf::Path hp2248 = zf::Path::one(h2231);
                                                const zf::Path p2249 = zf::Path::cat(K2, hp2248);
                                                const zf::S s2250 = zf::mat(st, zf::uni(zf::base(s2247), zf::single(st, p2249)));
                                                zf::S s2235;
                                                {
                                                zf::Acc acc2239(st);
                                                for (zf::Arcs it2236(st, t2232); it2236.next();) {
                                                rt.tick();
                                                const zf::Label h2237 = it2236.label;
                                                const zf::S t2238 = it2236.target;
                                                const zf::Path hp2251 = zf::Path::one(h2237);
                                                const zf::Path p2252 = zf::Path::cat(K3, hp2251);
                                                const zf::S s2253 = zf::mat(st, zf::uni(zf::base(s2250), zf::single(st, p2252)));
                                                const zf::S s2354 = f2255(rt, t2238, s2253);
                                                const zf::S r2240 = s2354;
                                                acc2239.add(r2240);
                                                }
                                                s2235 = acc2239.done();
                                                }
                                                const zf::S r2234 = s2235;
                                                acc2233.add(r2234);
                                                }
                                                s2229 = acc2233.done();
                                                }
                                                const zf::S r2228 = s2229;
                                                acc2227.add(r2228);
                                                }
                                                s2223 = acc2227.done();
                                                }
                                                const zf::S r2222 = s2223;
                                                acc2221.add(r2222);
                                                }
                                                s2217 = acc2221.done();
                                                }
                                                const zf::S s2355 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(s101), s102)), zf::mat(st, zf::cat(zf::base(s270), s271)), zf::mat(st, zf::cat(zf::base(s409), s410)), zf::mat(st, zf::cat(zf::base(s548), s549)), zf::mat(st, zf::cat(zf::base(s687), s688)), zf::mat(st, zf::cat(zf::base(s826), s827)), zf::mat(st, zf::cat(zf::base(s965), s966)), zf::mat(st, zf::cat(zf::base(s1104), s1105)), zf::mat(st, zf::cat(zf::base(s1243), s1244)), zf::mat(st, zf::cat(zf::base(s1382), s1383)), zf::mat(st, zf::cat(zf::base(s1521), s1522)), zf::mat(st, zf::cat(zf::base(s1660), s1661)), zf::mat(st, zf::cat(zf::base(s1799), s1800)), zf::mat(st, zf::cat(zf::base(s1938), s1939)), zf::mat(st, zf::cat(zf::base(s2077), s2078)), zf::mat(st, zf::cat(zf::base(s2216), s2217))}));
                                                zf::S s98;
                                                {
                                                zf::Acc acc2359(st);
                                                for (zf::Arcs it2356(st, s2355); it2356.next();) {
                                                rt.tick();
                                                const zf::Label h2357 = it2356.label;
                                                const zf::S t2358 = it2356.target;
                                                const zf::Path hp2385 = zf::Path::one(h2357);
                                                zf::S s2361;
                                                {
                                                zf::Acc acc2383(st);
                                                for (zf::Arcs it2380(st, s2379); it2380.next();) {
                                                rt.tick();
                                                const zf::Label h2381 = it2380.label;
                                                const zf::S t2382 = it2380.target;
                                                const zf::S s2386 = st.unwrap(t2382, hp2385);
                                                const zf::S r2384 = s2386;
                                                acc2383.arc(h2381, r2384);
                                                }
                                                s2361 = acc2383.done();
                                                }
                                                const zf::S r2360 = zf::mat(st, zf::cat(zf::base(s2361), t2358));
                                                acc2359.add(r2360);
                                                }
                                                s98 = acc2359.done();
                                                }
                                                zf::S s97;
                                                {
                                                zf::Acc acc2390(st);
                                                for (zf::Arcs it2387(st, s98); it2387.next();) {
                                                rt.tick();
                                                const zf::Label h2388 = it2387.label;
                                                const zf::S t2389 = it2387.target;
                                                const zf::Path hp2393 = zf::Path::one(h2388);
                                                const zf::Path p2394 = zf::Path::cat(hp99, hp2393);
                                                const zf::Path p2395 = zf::Path::cat(p2394, hp99);
                                                const zf::S s2396 = st.unwrap(s2362, p2395);
                                                const zf::S s2404 = st.unwrap(t2389, K1);
                                                const zf::S s2405 = st.unwrap(t2389, K2);
                                                const zf::S s2406 = st.unwrap(t2389, K3);
                                                const zf::S s2407 = st.unwrap(t2389, K4);
                                                const zf::S s2408 = st.unwrap(t2389, K0);
                                                const zf::S s2409 = st.unwrap(t2389, K5);
                                                const zf::S s2410 = st.unwrap(t2389, K6);
                                                const zf::S s2411 = st.unwrap(t2389, K7);
                                                const zf::S s2412 = st.unwrap(t2389, K8);
                                                const zf::S s2413 = st.unwrap(t2389, K9);
                                                const zf::S s2414 = st.unwrap(t2389, K10);
                                                const zf::S s2415 = st.unwrap(t2389, K11);
                                                const zf::S s2416 = st.unwrap(t2389, K12);
                                                const zf::S s2417 = st.unwrap(t2389, K14);
                                                const zf::S s2418 = st.unwrap(t2389, K13);
                                                const zf::S s2419 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2404), s2405), s2406), s2407), s2408), s2409), s2410), s2411), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2420 = st.unwrap(t2389, K15);
                                                const zf::S s2421 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2420), s2405), s2406), s2407), s2408), s2409), s2410), s2411), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2422 = zf::mat(st, zf::cat(zf::base(s2420), s2404));
                                                const zf::S s2423 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2422), s2406), s2407), s2408), s2409), s2410), s2411), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2424 = zf::mat(st, zf::cat(zf::base(s2422), s2405));
                                                const zf::S s2425 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2424), s2407), s2408), s2409), s2410), s2411), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2426 = zf::mat(st, zf::cat(zf::base(s2424), s2406));
                                                const zf::S s2427 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2426), s2408), s2409), s2410), s2411), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2428 = zf::mat(st, zf::cat(zf::base(s2426), s2407));
                                                const zf::S s2429 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2428), s2409), s2410), s2411), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2430 = zf::mat(st, zf::cat(zf::base(s2428), s2408));
                                                const zf::S s2431 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2430), s2410), s2411), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2432 = zf::mat(st, zf::cat(zf::base(s2430), s2409));
                                                const zf::S s2433 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2432), s2411), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2434 = zf::mat(st, zf::cat(zf::base(s2432), s2410));
                                                const zf::S s2435 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2434), s2412), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2436 = zf::mat(st, zf::cat(zf::base(s2434), s2411));
                                                const zf::S s2437 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2436), s2413), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2438 = zf::mat(st, zf::cat(zf::base(s2436), s2412));
                                                const zf::S s2439 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2438), s2414), s2415), s2416), s2417), s2418));
                                                const zf::S s2440 = zf::mat(st, zf::cat(zf::base(s2438), s2413));
                                                const zf::S s2441 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::cat(zf::base(s2440), s2415), s2416), s2417), s2418));
                                                const zf::S s2442 = zf::mat(st, zf::cat(zf::base(s2440), s2414));
                                                const zf::S s2443 = zf::mat(st, zf::cat(zf::cat(zf::cat(zf::base(s2442), s2416), s2417), s2418));
                                                const zf::S s2444 = zf::mat(st, zf::cat(zf::base(s2442), s2415));
                                                const zf::S s2445 = zf::mat(st, zf::cat(zf::cat(zf::base(s2444), s2417), s2418));
                                                const zf::S s2446 = zf::mat(st, zf::cat(zf::base(s2444), s2416));
                                                const zf::S s2447 = zf::mat(st, zf::cat(zf::base(s2446), s2418));
                                                const zf::S s2448 = zf::mat(st, zf::cat(zf::base(s2446), s2417));
                                                zf::S s2392;
                                                {
                                                zf::Acc acc2400(st);
                                                for (zf::Arcs it2397(st, s2396); it2397.next();) {
                                                rt.tick();
                                                const zf::Label h2398 = it2397.label;
                                                const zf::S t2399 = it2397.target;
                                                const zf::Path hp2402 = zf::Path::one(h2398);
                                                const zf::S s2403 = zf::mat(st, zf::single(st, hp2402));
                                                const zf::S r2401 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L0)), s2419)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L2)), s2421)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L4)), s2423)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L6)), s2425)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L8)), s2427)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L10)), s2429)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L12)), s2431)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L14)), s2433)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L16)), s2435)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L18)), s2437)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L20)), s2439)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L22)), s2441)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L24)), s2443)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L26)), s2445)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L28)), s2447)), zf::mat(st, zf::cat(zf::inter(zf::base(s2403), zf::base(L30)), s2448))}));
                                                acc2400.add(r2401);
                                                }
                                                s2392 = acc2400.done();
                                                }
                                                const zf::S r2391 = s2392;
                                                acc2390.add(r2391);
                                                }
                                                s97 = acc2390.done();
                                                }
                                                const zf::S r96 = s97;
                                                acc95.add(r96);
                                                }
                                                s91 = acc95.done();
                                                }
                                                const zf::S r90 = s91;
                                                acc89.add(r90);
                                                }
                                                s85 = acc89.done();
                                                }
                                                const zf::S r84 = s85;
                                                acc83.add(r84);
                                                }
                                                s79 = acc83.done();
                                                }
                                                const zf::S r78 = s79;
                                                acc77.add(r78);
                                                }
                                                s73 = acc77.done();
                                                }
                                                const zf::S r72 = s73;
                                                acc71.add(r72);
                                                }
                                                s67 = acc71.done();
                                              }
                                              const zf::S r66 = s67;
                                              acc65.add(r66);
                                            }
                                            s61 = acc65.done();
                                          }
                                          const zf::S r60 = s61;
                                          acc59.add(r60);
                                        }
                                        s55 = acc59.done();
                                      }
                                      const zf::S r54 = s55;
                                      acc53.add(r54);
                                    }
                                    s49 = acc53.done();
                                  }
                                  const zf::S r48 = s49;
                                  acc47.add(r48);
                                }
                                s43 = acc47.done();
                              }
                              const zf::S r42 = s43;
                              acc41.add(r42);
                            }
                            s37 = acc41.done();
                          }
                          const zf::S r36 = s37;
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
              const zf::S r18 = s19;
              acc17.add(r18);
            }
            s13 = acc17.done();
          }
          const zf::S r12 = s13;
          acc11.add(r12);
        }
        s7 = acc11.done();
      }
      const zf::S r6 = s7;
      acc5.add(r6);
    }
    s1 = acc5.done();
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"36d426ff36d6e291d68c", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
