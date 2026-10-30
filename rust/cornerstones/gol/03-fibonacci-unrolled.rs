// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 38522e07d84dcf054f90
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "1.1"
//   K[1] = ""
//   K[2] = "0"
//   K[3] = "1"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 6 paths
//   L[3] = a literal, 7 paths
//   L[4] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k35 = rt.key(1);
    k35.path(a0);
    k35.space(rt, b0);
    k35.space(rt, b1);
    if let Some(v) = rt.look(&k35) {
        return v;
    }
    rt.enter();
    let s38 = zp::res(b0, &i.l[0]);
    let p43 = zp::cat_path(a0, &i.k[2]);
    let s37 = {
      let mut acc41 = zp::Acc::new();
      for (h39, t40) in zp::groups(&s38) {
        rt.tick();
        let s44 = r5(rt, i, &p43, &t40, b1);
        acc41.add(s44);
      }
      acc41.done()
    };
    let s46 = zp::res(b0, &i.l[1]);
    let p51 = zp::cat_path(a0, &i.k[3]);
    let s45 = {
      let mut acc49 = zp::Acc::new();
      for (h47, t48) in zp::groups(&s46) {
        rt.tick();
        let s52 = r6(rt, i, &p51, &t48, b1);
        acc49.add(s52);
      }
      acc49.done()
    };
    let s53 = zp::union(&s37, &s45);
    let res36 = s53;
    rt.leave();
    rt.keep(k35, &res36);
    res36
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k54 = rt.key(2);
    k54.path(a0);
    k54.space(rt, b0);
    k54.space(rt, b1);
    if let Some(v) = rt.look(&k54) {
        return v;
    }
    rt.enter();
    let s57 = zp::res(b0, &i.l[0]);
    let p62 = zp::cat_path(a0, &i.k[2]);
    let s56 = {
      let mut acc60 = zp::Acc::new();
      for (h58, t59) in zp::groups(&s57) {
        rt.tick();
        let s63 = r5(rt, i, &p62, &t59, b1);
        acc60.add(s63);
      }
      acc60.done()
    };
    let s65 = zp::res(b0, &i.l[1]);
    let p70 = zp::cat_path(a0, &i.k[3]);
    let s64 = {
      let mut acc68 = zp::Acc::new();
      for (h66, t67) in zp::groups(&s65) {
        rt.tick();
        let s71 = r7(rt, i, &p70, &t67, b1);
        acc68.add(s71);
      }
      acc68.done()
    };
    let s72 = zp::union(&s56, &s64);
    let res55 = s72;
    rt.leave();
    rt.keep(k54, &res55);
    res55
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k73 = rt.key(3);
    k73.path(a0);
    k73.space(rt, b0);
    if let Some(v) = rt.look(&k73) {
        return v;
    }
    rt.enter();
    let s76 = zp::res(b0, &i.l[0]);
    let p81 = zp::cat_path(a0, &i.k[2]);
    let s75 = {
      let mut acc79 = zp::Acc::new();
      for (h77, t78) in zp::groups(&s76) {
        rt.tick();
        let s82 = r8(rt, i, &p81, &t78);
        acc79.add(s82);
      }
      acc79.done()
    };
    let s84 = zp::res(b0, &i.l[1]);
    let p89 = zp::cat_path(a0, &i.k[3]);
    let s83 = {
      let mut acc87 = zp::Acc::new();
      for (h85, t86) in zp::groups(&s84) {
        rt.tick();
        let s90 = r9(rt, i, &p89, &t86);
        acc87.add(s90);
      }
      acc87.done()
    };
    let s91 = zp::union(&s75, &s83);
    let res74 = s91;
    rt.leave();
    rt.keep(k73, &res74);
    res74
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k92 = rt.key(4);
    k92.path(a0);
    k92.space(rt, b0);
    k92.space(rt, b1);
    if let Some(v) = rt.look(&k92) {
        return v;
    }
    rt.enter();
    let s95 = zp::res(b0, &i.l[0]);
    let p100 = zp::cat_path(a0, &i.k[2]);
    let s94 = {
      let mut acc98 = zp::Acc::new();
      for (h96, t97) in zp::groups(&s95) {
        rt.tick();
        let s101 = r10(rt, i, &p100, &t97, b1);
        acc98.add(s101);
      }
      acc98.done()
    };
    let s103 = zp::res(b0, &i.l[1]);
    let p108 = zp::cat_path(a0, &i.k[3]);
    let s102 = {
      let mut acc106 = zp::Acc::new();
      for (h104, t105) in zp::groups(&s103) {
        rt.tick();
        let s109 = r11(rt, i, &p108, &t105, b1);
        acc106.add(s109);
      }
      acc106.done()
    };
    let s110 = zp::union(&s94, &s102);
    let res93 = s110;
    rt.leave();
    rt.keep(k92, &res93);
    res93
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k111 = rt.key(5);
    k111.path(a0);
    k111.space(rt, b0);
    k111.space(rt, b1);
    if let Some(v) = rt.look(&k111) {
        return v;
    }
    rt.enter();
    let s114 = zp::res(b0, &i.l[0]);
    let p119 = zp::cat_path(a0, &i.k[2]);
    let s113 = {
      let mut acc117 = zp::Acc::new();
      for (h115, t116) in zp::groups(&s114) {
        rt.tick();
        let s120 = r10(rt, i, &p119, &t116, b1);
        acc117.add(s120);
      }
      acc117.done()
    };
    let s122 = zp::res(b0, &i.l[1]);
    let p127 = zp::cat_path(a0, &i.k[3]);
    let s121 = {
      let mut acc125 = zp::Acc::new();
      for (h123, t124) in zp::groups(&s122) {
        rt.tick();
        let s128 = r12(rt, i, &p127, &t124, b1);
        acc125.add(s128);
      }
      acc125.done()
    };
    let s129 = zp::union(&s113, &s121);
    let res112 = s129;
    rt.leave();
    rt.keep(k111, &res112);
    res112
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k130 = rt.key(6);
    k130.path(a0);
    k130.space(rt, b0);
    k130.space(rt, b1);
    if let Some(v) = rt.look(&k130) {
        return v;
    }
    rt.enter();
    let s133 = zp::res(b0, &i.l[0]);
    let p138 = zp::cat_path(a0, &i.k[2]);
    let s132 = {
      let mut acc136 = zp::Acc::new();
      for (h134, t135) in zp::groups(&s133) {
        rt.tick();
        let s139 = r13(rt, i, &p138, &t135, b1);
        acc136.add(s139);
      }
      acc136.done()
    };
    let s141 = zp::res(b0, &i.l[1]);
    let p146 = zp::cat_path(a0, &i.k[3]);
    let s140 = {
      let mut acc144 = zp::Acc::new();
      for (h142, t143) in zp::groups(&s141) {
        rt.tick();
        let s147 = r14(rt, i, &p146, &t143, b1);
        acc144.add(s147);
      }
      acc144.done()
    };
    let s148 = zp::union(&s132, &s140);
    let res131 = s148;
    rt.leave();
    rt.keep(k130, &res131);
    res131
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k149 = rt.key(7);
    k149.path(a0);
    k149.space(rt, b0);
    k149.space(rt, b1);
    if let Some(v) = rt.look(&k149) {
        return v;
    }
    rt.enter();
    let s152 = zp::res(b0, &i.l[0]);
    let p157 = zp::cat_path(a0, &i.k[2]);
    let s151 = {
      let mut acc155 = zp::Acc::new();
      for (h153, t154) in zp::groups(&s152) {
        rt.tick();
        let s158 = r13(rt, i, &p157, &t154, b1);
        acc155.add(s158);
      }
      acc155.done()
    };
    let s160 = zp::res(b0, &i.l[1]);
    let p165 = zp::cat_path(a0, &i.k[3]);
    let s159 = {
      let mut acc163 = zp::Acc::new();
      for (h161, t162) in zp::groups(&s160) {
        rt.tick();
        let s166 = r7(rt, i, &p165, &t162, b1);
        acc163.add(s166);
      }
      acc163.done()
    };
    let s167 = zp::union(&s151, &s159);
    let res150 = s167;
    rt.leave();
    rt.keep(k149, &res150);
    res150
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k168 = rt.key(8);
    k168.path(a0);
    k168.space(rt, b0);
    k168.space(rt, b1);
    if let Some(v) = rt.look(&k168) {
        return v;
    }
    rt.enter();
    let s171 = zp::res(b0, &i.l[0]);
    let p176 = zp::cat_path(&i.k[1], &i.k[2]);
    let s170 = {
      let mut acc174 = zp::Acc::new();
      for (h172, t173) in zp::groups(&s171) {
        rt.tick();
        let s177 = r15(rt, i, &p176, a0, &t173, b1);
        acc174.add(s177);
      }
      acc174.done()
    };
    let s179 = zp::res(b0, &i.l[1]);
    let p184 = zp::cat_path(&i.k[1], &i.k[3]);
    let s178 = {
      let mut acc182 = zp::Acc::new();
      for (h180, t181) in zp::groups(&s179) {
        rt.tick();
        let s185 = r16(rt, i, &p184, a0, &t181, b1);
        acc182.add(s185);
      }
      acc182.done()
    };
    let s186 = zp::union(&s170, &s178);
    let res169 = s186;
    rt.leave();
    rt.keep(k168, &res169);
    res169
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k187 = rt.key(9);
    k187.path(a0);
    k187.space(rt, b0);
    if let Some(v) = rt.look(&k187) {
        return v;
    }
    rt.enter();
    let s190 = zp::res(b0, &i.l[0]);
    let p195 = zp::cat_path(a0, &i.k[2]);
    let s189 = {
      let mut acc193 = zp::Acc::new();
      for (h191, t192) in zp::groups(&s190) {
        rt.tick();
        let s196 = r17(rt, i, &p195, &t192);
        acc193.add(s196);
      }
      acc193.done()
    };
    let s198 = zp::res(b0, &i.l[1]);
    let p203 = zp::cat_path(a0, &i.k[3]);
    let s197 = {
      let mut acc201 = zp::Acc::new();
      for (h199, t200) in zp::groups(&s198) {
        rt.tick();
        let s204 = r18(rt, i, &p203, &t200);
        acc201.add(s204);
      }
      acc201.done()
    };
    let s205 = zp::union(&s189, &s197);
    let res188 = s205;
    rt.leave();
    rt.keep(k187, &res188);
    res188
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k206 = rt.key(10);
    k206.path(a0);
    k206.space(rt, b0);
    if let Some(v) = rt.look(&k206) {
        return v;
    }
    rt.enter();
    let s209 = zp::res(b0, &i.l[0]);
    let p214 = zp::cat_path(a0, &i.k[2]);
    let s208 = {
      let mut acc212 = zp::Acc::new();
      for (h210, t211) in zp::groups(&s209) {
        rt.tick();
        let s215 = r17(rt, i, &p214, &t211);
        acc212.add(s215);
      }
      acc212.done()
    };
    let s217 = zp::res(b0, &i.l[1]);
    let p222 = zp::cat_path(a0, &i.k[3]);
    let s216 = {
      let mut acc220 = zp::Acc::new();
      for (h218, t219) in zp::groups(&s217) {
        rt.tick();
        let s223 = r19(rt, i, &p222, &t219);
        acc220.add(s223);
      }
      acc220.done()
    };
    let s224 = zp::union(&s208, &s216);
    let res207 = s224;
    rt.leave();
    rt.keep(k206, &res207);
    res207
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k225 = rt.key(11);
    k225.path(a0);
    k225.space(rt, b0);
    k225.space(rt, b1);
    if let Some(v) = rt.look(&k225) {
        return v;
    }
    rt.enter();
    let s228 = zp::res(b0, &i.l[0]);
    let p233 = zp::cat_path(a0, &i.k[2]);
    let s227 = {
      let mut acc231 = zp::Acc::new();
      for (h229, t230) in zp::groups(&s228) {
        rt.tick();
        let s234 = r20(rt, i, &p233, &t230, b1);
        acc231.add(s234);
      }
      acc231.done()
    };
    let s236 = zp::res(b0, &i.l[1]);
    let p241 = zp::cat_path(a0, &i.k[3]);
    let s235 = {
      let mut acc239 = zp::Acc::new();
      for (h237, t238) in zp::groups(&s236) {
        rt.tick();
        let s242 = r21(rt, i, &p241, &t238, b1);
        acc239.add(s242);
      }
      acc239.done()
    };
    let s243 = zp::union(&s227, &s235);
    let res226 = s243;
    rt.leave();
    rt.keep(k225, &res226);
    res226
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k244 = rt.key(12);
    k244.path(a0);
    k244.space(rt, b0);
    k244.space(rt, b1);
    if let Some(v) = rt.look(&k244) {
        return v;
    }
    rt.enter();
    let s247 = zp::res(b0, &i.l[0]);
    let p252 = zp::cat_path(a0, &i.k[2]);
    let s246 = {
      let mut acc250 = zp::Acc::new();
      for (h248, t249) in zp::groups(&s247) {
        rt.tick();
        let s253 = r20(rt, i, &p252, &t249, b1);
        acc250.add(s253);
      }
      acc250.done()
    };
    let s255 = zp::res(b0, &i.l[1]);
    let p260 = zp::cat_path(a0, &i.k[3]);
    let s254 = {
      let mut acc258 = zp::Acc::new();
      for (h256, t257) in zp::groups(&s255) {
        rt.tick();
        let s261 = r12(rt, i, &p260, &t257, b1);
        acc258.add(s261);
      }
      acc258.done()
    };
    let s262 = zp::union(&s246, &s254);
    let res245 = s262;
    rt.leave();
    rt.keep(k244, &res245);
    res245
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k263 = rt.key(13);
    k263.path(a0);
    k263.space(rt, b0);
    k263.space(rt, b1);
    if let Some(v) = rt.look(&k263) {
        return v;
    }
    rt.enter();
    let s266 = zp::res(b0, &i.l[0]);
    let p271 = zp::cat_path(&i.k[1], &i.k[2]);
    let s265 = {
      let mut acc269 = zp::Acc::new();
      for (h267, t268) in zp::groups(&s266) {
        rt.tick();
        let s272 = r22(rt, i, &p271, a0, &t268, b1);
        acc269.add(s272);
      }
      acc269.done()
    };
    let s274 = zp::res(b0, &i.l[1]);
    let p279 = zp::cat_path(&i.k[1], &i.k[3]);
    let s273 = {
      let mut acc277 = zp::Acc::new();
      for (h275, t276) in zp::groups(&s274) {
        rt.tick();
        let s280 = r23(rt, i, &p279, a0, &t276, b1);
        acc277.add(s280);
      }
      acc277.done()
    };
    let s281 = zp::union(&s265, &s273);
    let res264 = s281;
    rt.leave();
    rt.keep(k263, &res264);
    res264
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k282 = rt.key(14);
    k282.path(a0);
    k282.space(rt, b0);
    k282.space(rt, b1);
    if let Some(v) = rt.look(&k282) {
        return v;
    }
    rt.enter();
    let s285 = zp::res(b0, &i.l[0]);
    let p290 = zp::cat_path(a0, &i.k[2]);
    let s284 = {
      let mut acc288 = zp::Acc::new();
      for (h286, t287) in zp::groups(&s285) {
        rt.tick();
        let s291 = r24(rt, i, &p290, &t287, b1);
        acc288.add(s291);
      }
      acc288.done()
    };
    let s293 = zp::res(b0, &i.l[1]);
    let p298 = zp::cat_path(a0, &i.k[3]);
    let s292 = {
      let mut acc296 = zp::Acc::new();
      for (h294, t295) in zp::groups(&s293) {
        rt.tick();
        let s299 = r25(rt, i, &p298, &t295, b1);
        acc296.add(s299);
      }
      acc296.done()
    };
    let s300 = zp::union(&s284, &s292);
    let res283 = s300;
    rt.leave();
    rt.keep(k282, &res283);
    res283
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k301 = rt.key(15);
    k301.path(a0);
    k301.space(rt, b0);
    k301.space(rt, b1);
    if let Some(v) = rt.look(&k301) {
        return v;
    }
    rt.enter();
    let s304 = zp::res(b0, &i.l[0]);
    let p309 = zp::cat_path(a0, &i.k[2]);
    let s303 = {
      let mut acc307 = zp::Acc::new();
      for (h305, t306) in zp::groups(&s304) {
        rt.tick();
        let s310 = r24(rt, i, &p309, &t306, b1);
        acc307.add(s310);
      }
      acc307.done()
    };
    let s312 = zp::res(b0, &i.l[1]);
    let p317 = zp::cat_path(a0, &i.k[3]);
    let s311 = {
      let mut acc315 = zp::Acc::new();
      for (h313, t314) in zp::groups(&s312) {
        rt.tick();
        let s318 = r7(rt, i, &p317, &t314, b1);
        acc315.add(s318);
      }
      acc315.done()
    };
    let s319 = zp::union(&s303, &s311);
    let res302 = s319;
    rt.leave();
    rt.keep(k301, &res302);
    res302
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k320 = rt.key(16);
    k320.path(a0);
    k320.path(a1);
    k320.space(rt, b0);
    k320.space(rt, b1);
    if let Some(v) = rt.look(&k320) {
        return v;
    }
    rt.enter();
    let s323 = zp::res(b0, &i.l[0]);
    let p328 = zp::cat_path(a0, &i.k[2]);
    let s322 = {
      let mut acc326 = zp::Acc::new();
      for (h324, t325) in zp::groups(&s323) {
        rt.tick();
        let s329 = r26(rt, i, &p328, a1, &t325, b1);
        acc326.add(s329);
      }
      acc326.done()
    };
    let s331 = zp::res(b0, &i.l[1]);
    let p336 = zp::cat_path(a0, &i.k[3]);
    let s330 = {
      let mut acc334 = zp::Acc::new();
      for (h332, t333) in zp::groups(&s331) {
        rt.tick();
        let s337 = r27(rt, i, &p336, a1, &t333, b1);
        acc334.add(s337);
      }
      acc334.done()
    };
    let s338 = zp::union(&s322, &s330);
    let res321 = s338;
    rt.leave();
    rt.keep(k320, &res321);
    res321
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k339 = rt.key(17);
    k339.path(a0);
    k339.path(a1);
    k339.space(rt, b0);
    k339.space(rt, b1);
    if let Some(v) = rt.look(&k339) {
        return v;
    }
    rt.enter();
    let s342 = zp::res(b0, &i.l[0]);
    let p347 = zp::cat_path(a0, &i.k[2]);
    let s341 = {
      let mut acc345 = zp::Acc::new();
      for (h343, t344) in zp::groups(&s342) {
        rt.tick();
        let s348 = r26(rt, i, &p347, a1, &t344, b1);
        acc345.add(s348);
      }
      acc345.done()
    };
    let s350 = zp::res(b0, &i.l[1]);
    let p355 = zp::cat_path(a0, &i.k[3]);
    let s349 = {
      let mut acc353 = zp::Acc::new();
      for (h351, t352) in zp::groups(&s350) {
        rt.tick();
        let s356 = r28(rt, i, &p355, a1, &t352, b1);
        acc353.add(s356);
      }
      acc353.done()
    };
    let s357 = zp::union(&s341, &s349);
    let res340 = s357;
    rt.leave();
    rt.keep(k339, &res340);
    res340
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k358 = rt.key(18);
    k358.path(a0);
    k358.space(rt, b0);
    if let Some(v) = rt.look(&k358) {
        return v;
    }
    rt.enter();
    let s361 = zp::res(b0, &i.l[0]);
    let p366 = zp::cat_path(a0, &i.k[2]);
    let s360 = {
      let mut acc364 = zp::Acc::new();
      for (h362, t363) in zp::groups(&s361) {
        rt.tick();
        let s367 = r29(rt, i, &p366, &t363);
        acc364.add(s367);
      }
      acc364.done()
    };
    let s369 = zp::res(b0, &i.l[1]);
    let p374 = zp::cat_path(a0, &i.k[3]);
    let s368 = {
      let mut acc372 = zp::Acc::new();
      for (h370, t371) in zp::groups(&s369) {
        rt.tick();
        let s375 = r30(rt, i, &p374, &t371);
        acc372.add(s375);
      }
      acc372.done()
    };
    let s376 = zp::union(&s360, &s368);
    let res359 = s376;
    rt.leave();
    rt.keep(k358, &res359);
    res359
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k377 = rt.key(19);
    k377.path(a0);
    k377.space(rt, b0);
    if let Some(v) = rt.look(&k377) {
        return v;
    }
    rt.enter();
    let s380 = zp::res(b0, &i.l[0]);
    let p385 = zp::cat_path(a0, &i.k[2]);
    let s379 = {
      let mut acc383 = zp::Acc::new();
      for (h381, t382) in zp::groups(&s380) {
        rt.tick();
        let s386 = r29(rt, i, &p385, &t382);
        acc383.add(s386);
      }
      acc383.done()
    };
    let s388 = zp::res(b0, &i.l[1]);
    let p393 = zp::cat_path(a0, &i.k[3]);
    let s387 = {
      let mut acc391 = zp::Acc::new();
      for (h389, t390) in zp::groups(&s388) {
        rt.tick();
        let s394 = r19(rt, i, &p393, &t390);
        acc391.add(s394);
      }
      acc391.done()
    };
    let s395 = zp::union(&s379, &s387);
    let res378 = s395;
    rt.leave();
    rt.keep(k377, &res378);
    res378
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k396 = rt.key(20);
    k396.path(a0);
    k396.space(rt, b0);
    if let Some(v) = rt.look(&k396) {
        return v;
    }
    rt.enter();
    let s398 = r31(rt, i, &i.k[1], a0, b0);
    let res397 = s398;
    rt.leave();
    rt.keep(k396, &res397);
    res397
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k399 = rt.key(21);
    k399.path(a0);
    k399.space(rt, b0);
    k399.space(rt, b1);
    if let Some(v) = rt.look(&k399) {
        return v;
    }
    rt.enter();
    let s402 = zp::res(b0, &i.l[0]);
    let p407 = zp::cat_path(a0, &i.k[2]);
    let s401 = {
      let mut acc405 = zp::Acc::new();
      for (h403, t404) in zp::groups(&s402) {
        rt.tick();
        let s408 = r32(rt, i, &p407, &t404, b1);
        acc405.add(s408);
      }
      acc405.done()
    };
    let s410 = zp::res(b0, &i.l[1]);
    let p415 = zp::cat_path(a0, &i.k[3]);
    let s409 = {
      let mut acc413 = zp::Acc::new();
      for (h411, t412) in zp::groups(&s410) {
        rt.tick();
        let s416 = r33(rt, i, &p415, &t412, b1);
        acc413.add(s416);
      }
      acc413.done()
    };
    let s417 = zp::union(&s401, &s409);
    let res400 = s417;
    rt.leave();
    rt.keep(k399, &res400);
    res400
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k418 = rt.key(22);
    k418.path(a0);
    k418.space(rt, b0);
    k418.space(rt, b1);
    if let Some(v) = rt.look(&k418) {
        return v;
    }
    rt.enter();
    let s421 = zp::res(b0, &i.l[0]);
    let p426 = zp::cat_path(a0, &i.k[2]);
    let s420 = {
      let mut acc424 = zp::Acc::new();
      for (h422, t423) in zp::groups(&s421) {
        rt.tick();
        let s427 = r32(rt, i, &p426, &t423, b1);
        acc424.add(s427);
      }
      acc424.done()
    };
    let s429 = zp::res(b0, &i.l[1]);
    let p434 = zp::cat_path(a0, &i.k[3]);
    let s428 = {
      let mut acc432 = zp::Acc::new();
      for (h430, t431) in zp::groups(&s429) {
        rt.tick();
        let s435 = r12(rt, i, &p434, &t431, b1);
        acc432.add(s435);
      }
      acc432.done()
    };
    let s436 = zp::union(&s420, &s428);
    let res419 = s436;
    rt.leave();
    rt.keep(k418, &res419);
    res419
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k437 = rt.key(23);
    k437.path(a0);
    k437.path(a1);
    k437.space(rt, b0);
    k437.space(rt, b1);
    if let Some(v) = rt.look(&k437) {
        return v;
    }
    rt.enter();
    let s440 = zp::res(b0, &i.l[0]);
    let p445 = zp::cat_path(a0, &i.k[2]);
    let s439 = {
      let mut acc443 = zp::Acc::new();
      for (h441, t442) in zp::groups(&s440) {
        rt.tick();
        let s446 = r34(rt, i, &p445, a1, &t442, b1);
        acc443.add(s446);
      }
      acc443.done()
    };
    let s448 = zp::res(b0, &i.l[1]);
    let p453 = zp::cat_path(a0, &i.k[3]);
    let s447 = {
      let mut acc451 = zp::Acc::new();
      for (h449, t450) in zp::groups(&s448) {
        rt.tick();
        let s454 = r35(rt, i, &p453, a1, &t450, b1);
        acc451.add(s454);
      }
      acc451.done()
    };
    let s455 = zp::union(&s439, &s447);
    let res438 = s455;
    rt.leave();
    rt.keep(k437, &res438);
    res438
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k456 = rt.key(24);
    k456.path(a0);
    k456.path(a1);
    k456.space(rt, b0);
    k456.space(rt, b1);
    if let Some(v) = rt.look(&k456) {
        return v;
    }
    rt.enter();
    let s459 = zp::res(b0, &i.l[0]);
    let p464 = zp::cat_path(a0, &i.k[2]);
    let s458 = {
      let mut acc462 = zp::Acc::new();
      for (h460, t461) in zp::groups(&s459) {
        rt.tick();
        let s465 = r34(rt, i, &p464, a1, &t461, b1);
        acc462.add(s465);
      }
      acc462.done()
    };
    let s467 = zp::res(b0, &i.l[1]);
    let p472 = zp::cat_path(a0, &i.k[3]);
    let s466 = {
      let mut acc470 = zp::Acc::new();
      for (h468, t469) in zp::groups(&s467) {
        rt.tick();
        let s473 = r36(rt, i, &p472, a1, &t469, b1);
        acc470.add(s473);
      }
      acc470.done()
    };
    let s474 = zp::union(&s458, &s466);
    let res457 = s474;
    rt.leave();
    rt.keep(k456, &res457);
    res457
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k475 = rt.key(25);
    k475.path(a0);
    k475.space(rt, b0);
    k475.space(rt, b1);
    if let Some(v) = rt.look(&k475) {
        return v;
    }
    rt.enter();
    let s478 = zp::res(b0, &i.l[1]);
    let p483 = zp::cat_path(a0, &i.k[3]);
    let s477 = {
      let mut acc481 = zp::Acc::new();
      for (h479, t480) in zp::groups(&s478) {
        rt.tick();
        let s484 = r37(rt, i, &p483, &t480, b1);
        acc481.add(s484);
      }
      acc481.done()
    };
    let res476 = s477;
    rt.leave();
    rt.keep(k475, &res476);
    res476
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k485 = rt.key(26);
    k485.path(a0);
    k485.space(rt, b0);
    k485.space(rt, b1);
    if let Some(v) = rt.look(&k485) {
        return v;
    }
    rt.enter();
    let s488 = zp::res(b0, &i.l[1]);
    let p493 = zp::cat_path(a0, &i.k[3]);
    let s487 = {
      let mut acc491 = zp::Acc::new();
      for (h489, t490) in zp::groups(&s488) {
        rt.tick();
        let s494 = r7(rt, i, &p493, &t490, b1);
        acc491.add(s494);
      }
      acc491.done()
    };
    let res486 = s487;
    rt.leave();
    rt.keep(k485, &res486);
    res486
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k495 = rt.key(27);
    k495.path(a0);
    k495.path(a1);
    k495.space(rt, b0);
    k495.space(rt, b1);
    if let Some(v) = rt.look(&k495) {
        return v;
    }
    rt.enter();
    let s498 = zp::res(b0, &i.l[0]);
    let p503 = zp::cat_path(a0, &i.k[2]);
    let s497 = {
      let mut acc501 = zp::Acc::new();
      for (h499, t500) in zp::groups(&s498) {
        rt.tick();
        let s504 = r38(rt, i, &p503, a1, &t500, b1);
        acc501.add(s504);
      }
      acc501.done()
    };
    let s506 = zp::res(b0, &i.l[1]);
    let p511 = zp::cat_path(a0, &i.k[3]);
    let s505 = {
      let mut acc509 = zp::Acc::new();
      for (h507, t508) in zp::groups(&s506) {
        rt.tick();
        let s512 = r39(rt, i, &p511, a1, &t508, b1);
        acc509.add(s512);
      }
      acc509.done()
    };
    let s513 = zp::union(&s497, &s505);
    let res496 = s513;
    rt.leave();
    rt.keep(k495, &res496);
    res496
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k514 = rt.key(28);
    k514.path(a0);
    k514.path(a1);
    k514.space(rt, b0);
    k514.space(rt, b1);
    if let Some(v) = rt.look(&k514) {
        return v;
    }
    rt.enter();
    let s517 = zp::res(b0, &i.l[0]);
    let p522 = zp::cat_path(a0, &i.k[2]);
    let s516 = {
      let mut acc520 = zp::Acc::new();
      for (h518, t519) in zp::groups(&s517) {
        rt.tick();
        let s523 = r38(rt, i, &p522, a1, &t519, b1);
        acc520.add(s523);
      }
      acc520.done()
    };
    let s525 = zp::res(b0, &i.l[1]);
    let p530 = zp::cat_path(a0, &i.k[3]);
    let s524 = {
      let mut acc528 = zp::Acc::new();
      for (h526, t527) in zp::groups(&s525) {
        rt.tick();
        let s531 = r28(rt, i, &p530, a1, &t527, b1);
        acc528.add(s531);
      }
      acc528.done()
    };
    let s532 = zp::union(&s516, &s524);
    let res515 = s532;
    rt.leave();
    rt.keep(k514, &res515);
    res515
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k533 = rt.key(29);
    k533.path(a0);
    k533.path(a1);
    k533.space(rt, b0);
    k533.space(rt, b1);
    if let Some(v) = rt.look(&k533) {
        return v;
    }
    rt.enter();
    let s536 = r40(rt, i, a1, a0);
    let s537 = zp::unwrap(b1, &i.k[0]);
    let s538 = zp::inter(&s536, &s537);
    let s539 = zp::range(&s538, 2, 3);
    let s540 = zp::res(&s539, &i.l[0]);
    let s535 = {
      let mut acc543 = zp::Acc::new();
      for (h541, t542) in zp::groups(&s540) {
        rt.tick();
        let s545 = r41(rt, i, a1, a0, &t542);
        acc543.add(s545);
      }
      acc543.done()
    };
    let s547 = zp::res(&s539, &i.l[1]);
    let s546 = {
      let mut acc550 = zp::Acc::new();
      for (h548, t549) in zp::groups(&s547) {
        rt.tick();
        let s552 = r42(rt, i, a1, a0, &t549);
        acc550.add(s552);
      }
      acc550.done()
    };
    let s553 = zp::union(&s535, &s546);
    let s555 = zp::range(&s538, 3, 4);
    let s556 = zp::res(&s555, &i.l[0]);
    let s554 = {
      let mut acc559 = zp::Acc::new();
      for (h557, t558) in zp::groups(&s556) {
        rt.tick();
        let s561 = r41(rt, i, a1, a0, &t558);
        acc559.add(s561);
      }
      acc559.done()
    };
    let s563 = zp::res(&s555, &i.l[1]);
    let s562 = {
      let mut acc566 = zp::Acc::new();
      for (h564, t565) in zp::groups(&s563) {
        rt.tick();
        let s568 = r42(rt, i, a1, a0, &t565);
        acc566.add(s568);
      }
      acc566.done()
    };
    let s569 = zp::union(&s554, &s562);
    let s570 = zp::sub(&s553, &s569);
    let res534 = s570;
    rt.leave();
    rt.keep(k533, &res534);
    res534
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k571 = rt.key(30);
    k571.path(a0);
    k571.space(rt, b0);
    if let Some(v) = rt.look(&k571) {
        return v;
    }
    rt.enter();
    let s574 = zp::res(b0, &i.l[0]);
    let p579 = zp::cat_path(a0, &i.k[2]);
    let s573 = {
      let mut acc577 = zp::Acc::new();
      for (h575, t576) in zp::groups(&s574) {
        rt.tick();
        let s580 = r43(rt, i, &p579, &t576);
        acc577.add(s580);
      }
      acc577.done()
    };
    let s582 = zp::res(b0, &i.l[1]);
    let p587 = zp::cat_path(a0, &i.k[3]);
    let s581 = {
      let mut acc585 = zp::Acc::new();
      for (h583, t584) in zp::groups(&s582) {
        rt.tick();
        let s588 = r44(rt, i, &p587, &t584);
        acc585.add(s588);
      }
      acc585.done()
    };
    let s589 = zp::union(&s573, &s581);
    let res572 = s589;
    rt.leave();
    rt.keep(k571, &res572);
    res572
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k590 = rt.key(31);
    k590.path(a0);
    k590.space(rt, b0);
    if let Some(v) = rt.look(&k590) {
        return v;
    }
    rt.enter();
    let s593 = zp::res(b0, &i.l[0]);
    let p598 = zp::cat_path(a0, &i.k[2]);
    let s592 = {
      let mut acc596 = zp::Acc::new();
      for (h594, t595) in zp::groups(&s593) {
        rt.tick();
        let s599 = r43(rt, i, &p598, &t595);
        acc596.add(s599);
      }
      acc596.done()
    };
    let s601 = zp::res(b0, &i.l[1]);
    let p606 = zp::cat_path(a0, &i.k[3]);
    let s600 = {
      let mut acc604 = zp::Acc::new();
      for (h602, t603) in zp::groups(&s601) {
        rt.tick();
        let s607 = r19(rt, i, &p606, &t603);
        acc604.add(s607);
      }
      acc604.done()
    };
    let s608 = zp::union(&s592, &s600);
    let res591 = s608;
    rt.leave();
    rt.keep(k590, &res591);
    res591
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k609 = rt.key(32);
    k609.path(a0);
    k609.path(a1);
    k609.space(rt, b0);
    if let Some(v) = rt.look(&k609) {
        return v;
    }
    rt.enter();
    let s612 = zp::res(b0, &i.l[0]);
    let p617 = zp::cat_path(a0, &i.k[2]);
    let s611 = {
      let mut acc615 = zp::Acc::new();
      for (h613, t614) in zp::groups(&s612) {
        rt.tick();
        let s618 = r45(rt, i, &p617, a1, &t614);
        acc615.add(s618);
      }
      acc615.done()
    };
    let s620 = zp::res(b0, &i.l[1]);
    let p625 = zp::cat_path(a0, &i.k[3]);
    let s619 = {
      let mut acc623 = zp::Acc::new();
      for (h621, t622) in zp::groups(&s620) {
        rt.tick();
        let s626 = r46(rt, i, &p625, a1, &t622);
        acc623.add(s626);
      }
      acc623.done()
    };
    let s627 = zp::union(&s611, &s619);
    let res610 = s627;
    rt.leave();
    rt.keep(k609, &res610);
    res610
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k628 = rt.key(33);
    k628.path(a0);
    k628.space(rt, b0);
    k628.space(rt, b1);
    if let Some(v) = rt.look(&k628) {
        return v;
    }
    rt.enter();
    let s631 = zp::res(b0, &i.l[1]);
    let p636 = zp::cat_path(a0, &i.k[3]);
    let s630 = {
      let mut acc634 = zp::Acc::new();
      for (h632, t633) in zp::groups(&s631) {
        rt.tick();
        let s637 = r47(rt, i, &p636, &t633, b1);
        acc634.add(s637);
      }
      acc634.done()
    };
    let res629 = s630;
    rt.leave();
    rt.keep(k628, &res629);
    res629
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k638 = rt.key(34);
    k638.path(a0);
    k638.space(rt, b0);
    k638.space(rt, b1);
    if let Some(v) = rt.look(&k638) {
        return v;
    }
    rt.enter();
    let s641 = zp::res(b0, &i.l[1]);
    let p646 = zp::cat_path(a0, &i.k[3]);
    let s640 = {
      let mut acc644 = zp::Acc::new();
      for (h642, t643) in zp::groups(&s641) {
        rt.tick();
        let s647 = r12(rt, i, &p646, &t643, b1);
        acc644.add(s647);
      }
      acc644.done()
    };
    let res639 = s640;
    rt.leave();
    rt.keep(k638, &res639);
    res639
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k648 = rt.key(35);
    k648.path(a0);
    k648.path(a1);
    k648.space(rt, b0);
    k648.space(rt, b1);
    if let Some(v) = rt.look(&k648) {
        return v;
    }
    rt.enter();
    let s651 = zp::res(b0, &i.l[0]);
    let p656 = zp::cat_path(a0, &i.k[2]);
    let s650 = {
      let mut acc654 = zp::Acc::new();
      for (h652, t653) in zp::groups(&s651) {
        rt.tick();
        let s657 = r48(rt, i, &p656, a1, &t653, b1);
        acc654.add(s657);
      }
      acc654.done()
    };
    let s659 = zp::res(b0, &i.l[1]);
    let p664 = zp::cat_path(a0, &i.k[3]);
    let s658 = {
      let mut acc662 = zp::Acc::new();
      for (h660, t661) in zp::groups(&s659) {
        rt.tick();
        let s665 = r49(rt, i, &p664, a1, &t661, b1);
        acc662.add(s665);
      }
      acc662.done()
    };
    let s666 = zp::union(&s650, &s658);
    let res649 = s666;
    rt.leave();
    rt.keep(k648, &res649);
    res649
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k667 = rt.key(36);
    k667.path(a0);
    k667.path(a1);
    k667.space(rt, b0);
    k667.space(rt, b1);
    if let Some(v) = rt.look(&k667) {
        return v;
    }
    rt.enter();
    let s670 = zp::res(b0, &i.l[0]);
    let p675 = zp::cat_path(a0, &i.k[2]);
    let s669 = {
      let mut acc673 = zp::Acc::new();
      for (h671, t672) in zp::groups(&s670) {
        rt.tick();
        let s676 = r48(rt, i, &p675, a1, &t672, b1);
        acc673.add(s676);
      }
      acc673.done()
    };
    let s678 = zp::res(b0, &i.l[1]);
    let p683 = zp::cat_path(a0, &i.k[3]);
    let s677 = {
      let mut acc681 = zp::Acc::new();
      for (h679, t680) in zp::groups(&s678) {
        rt.tick();
        let s684 = r36(rt, i, &p683, a1, &t680, b1);
        acc681.add(s684);
      }
      acc681.done()
    };
    let s685 = zp::union(&s669, &s677);
    let res668 = s685;
    rt.leave();
    rt.keep(k667, &res668);
    res668
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k686 = rt.key(37);
    k686.path(a0);
    k686.path(a1);
    k686.space(rt, b0);
    k686.space(rt, b1);
    if let Some(v) = rt.look(&k686) {
        return v;
    }
    rt.enter();
    let s689 = r40(rt, i, a1, a0);
    let s690 = zp::unwrap(b1, &i.k[0]);
    let s691 = zp::inter(&s689, &s690);
    let s692 = zp::range(&s691, 3, 4);
    let s693 = zp::res(&s692, &i.l[0]);
    let s688 = {
      let mut acc696 = zp::Acc::new();
      for (h694, t695) in zp::groups(&s693) {
        rt.tick();
        let s698 = r41(rt, i, a1, a0, &t695);
        acc696.add(s698);
      }
      acc696.done()
    };
    let s700 = zp::res(&s692, &i.l[1]);
    let s699 = {
      let mut acc703 = zp::Acc::new();
      for (h701, t702) in zp::groups(&s700) {
        rt.tick();
        let s705 = r42(rt, i, a1, a0, &t702);
        acc703.add(s705);
      }
      acc703.done()
    };
    let s706 = zp::union(&s688, &s699);
    let s708 = zp::range(&s691, 4, 5);
    let s709 = zp::res(&s708, &i.l[0]);
    let s707 = {
      let mut acc712 = zp::Acc::new();
      for (h710, t711) in zp::groups(&s709) {
        rt.tick();
        let s714 = r41(rt, i, a1, a0, &t711);
        acc712.add(s714);
      }
      acc712.done()
    };
    let s716 = zp::res(&s708, &i.l[1]);
    let s715 = {
      let mut acc719 = zp::Acc::new();
      for (h717, t718) in zp::groups(&s716) {
        rt.tick();
        let s721 = r42(rt, i, a1, a0, &t718);
        acc719.add(s721);
      }
      acc719.done()
    };
    let s722 = zp::union(&s707, &s715);
    let s723 = zp::sub(&s706, &s722);
    let res687 = s723;
    rt.leave();
    rt.keep(k686, &res687);
    res687
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k724 = rt.key(38);
    k724.path(a0);
    k724.space(rt, b0);
    k724.space(rt, b1);
    if let Some(v) = rt.look(&k724) {
        return v;
    }
    rt.enter();
    let s727 = zp::res(b0, &i.l[1]);
    let p732 = zp::cat_path(a0, &i.k[3]);
    let s726 = {
      let mut acc730 = zp::Acc::new();
      for (h728, t729) in zp::groups(&s727) {
        rt.tick();
        let s733 = r7(rt, i, &p732, &t729, b1);
        acc730.add(s733);
      }
      acc730.done()
    };
    let res725 = s726;
    rt.leave();
    rt.keep(k724, &res725);
    res725
}

fn r38(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k734 = rt.key(39);
    k734.path(a0);
    k734.path(a1);
    k734.space(rt, b0);
    k734.space(rt, b1);
    if let Some(v) = rt.look(&k734) {
        return v;
    }
    rt.enter();
    let s737 = zp::res(b0, &i.l[0]);
    let p742 = zp::cat_path(a0, &i.k[2]);
    let s736 = {
      let mut acc740 = zp::Acc::new();
      for (h738, t739) in zp::groups(&s737) {
        rt.tick();
        let s743 = r50(rt, i, &p742, a1, &t739, b1);
        acc740.add(s743);
      }
      acc740.done()
    };
    let s745 = zp::res(b0, &i.l[1]);
    let p750 = zp::cat_path(a0, &i.k[3]);
    let s744 = {
      let mut acc748 = zp::Acc::new();
      for (h746, t747) in zp::groups(&s745) {
        rt.tick();
        let s751 = r51(rt, i, &p750, a1, &t747, b1);
        acc748.add(s751);
      }
      acc748.done()
    };
    let s752 = zp::union(&s736, &s744);
    let res735 = s752;
    rt.leave();
    rt.keep(k734, &res735);
    res735
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k753 = rt.key(40);
    k753.path(a0);
    k753.path(a1);
    k753.space(rt, b0);
    k753.space(rt, b1);
    if let Some(v) = rt.look(&k753) {
        return v;
    }
    rt.enter();
    let s756 = zp::res(b0, &i.l[0]);
    let p761 = zp::cat_path(a0, &i.k[2]);
    let s755 = {
      let mut acc759 = zp::Acc::new();
      for (h757, t758) in zp::groups(&s756) {
        rt.tick();
        let s762 = r50(rt, i, &p761, a1, &t758, b1);
        acc759.add(s762);
      }
      acc759.done()
    };
    let s764 = zp::res(b0, &i.l[1]);
    let p769 = zp::cat_path(a0, &i.k[3]);
    let s763 = {
      let mut acc767 = zp::Acc::new();
      for (h765, t766) in zp::groups(&s764) {
        rt.tick();
        let s770 = r28(rt, i, &p769, a1, &t766, b1);
        acc767.add(s770);
      }
      acc767.done()
    };
    let s771 = zp::union(&s755, &s763);
    let res754 = s771;
    rt.leave();
    rt.keep(k753, &res754);
    res754
}

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8]) -> zp::Space {
    let mut k772 = rt.key(41);
    k772.path(a0);
    k772.path(a1);
    if let Some(v) = rt.look(&k772) {
        return v;
    }
    rt.enter();
    let s774 = zp::unwrap(&i.l[2], a0);
    let s775 = zp::unwrap(&i.l[2], a1);
    let s776 = zp::cat(&s774, &s775);
    let s777 = zp::unwrap(&i.l[3], a1);
    let s778 = zp::cat(&s774, &s777);
    let s779 = zp::unwrap(&i.l[4], a1);
    let s780 = zp::cat(&s774, &s779);
    let s781 = zp::unwrap(&i.l[3], a0);
    let s782 = zp::cat(&s781, &s775);
    let s783 = zp::cat(&s781, &s777);
    let s784 = zp::cat(&s781, &s779);
    let s785 = zp::unwrap(&i.l[4], a0);
    let s786 = zp::cat(&s785, &s775);
    let s787 = zp::cat(&s785, &s777);
    let s788 = zp::cat(&s785, &s779);
    let s789 = zp::union_all(&[&s776, &s778, &s780, &s782, &s783, &s784, &s786, &s787, &s788]);
    let s790 = zp::single(a1);
    let s791 = zp::wrap(&s790, a0);
    let s792 = zp::sub(&s789, &s791);
    let res773 = s792;
    rt.leave();
    rt.keep(k772, &res773);
    res773
}

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k793 = rt.key(42);
    k793.path(a0);
    k793.path(a1);
    k793.space(rt, b0);
    if let Some(v) = rt.look(&k793) {
        return v;
    }
    rt.enter();
    let s796 = zp::res(b0, &i.l[0]);
    let s795 = {
      let mut acc799 = zp::Acc::new();
      for (h797, t798) in zp::groups(&s796) {
        rt.tick();
        let s801 = r52(rt, i, a0, a1, &t798);
        acc799.add(s801);
      }
      acc799.done()
    };
    let s803 = zp::res(b0, &i.l[1]);
    let s802 = {
      let mut acc806 = zp::Acc::new();
      for (h804, t805) in zp::groups(&s803) {
        rt.tick();
        let s808 = r53(rt, i, a0, a1, &t805);
        acc806.add(s808);
      }
      acc806.done()
    };
    let s809 = zp::union(&s795, &s802);
    let res794 = s809;
    rt.leave();
    rt.keep(k793, &res794);
    res794
}

fn r42(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k810 = rt.key(43);
    k810.path(a0);
    k810.path(a1);
    k810.space(rt, b0);
    if let Some(v) = rt.look(&k810) {
        return v;
    }
    rt.enter();
    let s813 = zp::res(b0, &i.l[0]);
    let s812 = {
      let mut acc816 = zp::Acc::new();
      for (h814, t815) in zp::groups(&s813) {
        rt.tick();
        let s818 = r52(rt, i, a0, a1, &t815);
        acc816.add(s818);
      }
      acc816.done()
    };
    let s820 = zp::res(b0, &i.l[1]);
    let s819 = {
      let mut acc823 = zp::Acc::new();
      for (h821, t822) in zp::groups(&s820) {
        rt.tick();
        let s825 = r54(rt, i, a0, a1, &t822);
        acc823.add(s825);
      }
      acc823.done()
    };
    let s826 = zp::union(&s812, &s819);
    let res811 = s826;
    rt.leave();
    rt.keep(k810, &res811);
    res811
}

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k827 = rt.key(44);
    k827.path(a0);
    k827.space(rt, b0);
    if let Some(v) = rt.look(&k827) {
        return v;
    }
    rt.enter();
    let s830 = zp::res(b0, &i.l[1]);
    let p835 = zp::cat_path(a0, &i.k[3]);
    let s829 = {
      let mut acc833 = zp::Acc::new();
      for (h831, t832) in zp::groups(&s830) {
        rt.tick();
        let s836 = r55(rt, i, &p835, &t832);
        acc833.add(s836);
      }
      acc833.done()
    };
    let res828 = s829;
    rt.leave();
    rt.keep(k827, &res828);
    res828
}

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k837 = rt.key(45);
    k837.path(a0);
    k837.space(rt, b0);
    if let Some(v) = rt.look(&k837) {
        return v;
    }
    rt.enter();
    let s840 = zp::res(b0, &i.l[1]);
    let p845 = zp::cat_path(a0, &i.k[3]);
    let s839 = {
      let mut acc843 = zp::Acc::new();
      for (h841, t842) in zp::groups(&s840) {
        rt.tick();
        let s846 = r19(rt, i, &p845, &t842);
        acc843.add(s846);
      }
      acc843.done()
    };
    let res838 = s839;
    rt.leave();
    rt.keep(k837, &res838);
    res838
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k847 = rt.key(46);
    k847.path(a0);
    k847.path(a1);
    k847.space(rt, b0);
    if let Some(v) = rt.look(&k847) {
        return v;
    }
    rt.enter();
    let s850 = zp::res(b0, &i.l[0]);
    let p855 = zp::cat_path(a0, &i.k[2]);
    let s849 = {
      let mut acc853 = zp::Acc::new();
      for (h851, t852) in zp::groups(&s850) {
        rt.tick();
        let s856 = r56(rt, i, &p855, a1, &t852);
        acc853.add(s856);
      }
      acc853.done()
    };
    let s858 = zp::res(b0, &i.l[1]);
    let p863 = zp::cat_path(a0, &i.k[3]);
    let s857 = {
      let mut acc861 = zp::Acc::new();
      for (h859, t860) in zp::groups(&s858) {
        rt.tick();
        let s864 = r57(rt, i, &p863, a1, &t860);
        acc861.add(s864);
      }
      acc861.done()
    };
    let s865 = zp::union(&s849, &s857);
    let res848 = s865;
    rt.leave();
    rt.keep(k847, &res848);
    res848
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k866 = rt.key(47);
    k866.path(a0);
    k866.path(a1);
    k866.space(rt, b0);
    if let Some(v) = rt.look(&k866) {
        return v;
    }
    rt.enter();
    let s869 = zp::res(b0, &i.l[0]);
    let p874 = zp::cat_path(a0, &i.k[2]);
    let s868 = {
      let mut acc872 = zp::Acc::new();
      for (h870, t871) in zp::groups(&s869) {
        rt.tick();
        let s875 = r56(rt, i, &p874, a1, &t871);
        acc872.add(s875);
      }
      acc872.done()
    };
    let s877 = zp::res(b0, &i.l[1]);
    let p882 = zp::cat_path(a0, &i.k[3]);
    let s876 = {
      let mut acc880 = zp::Acc::new();
      for (h878, t879) in zp::groups(&s877) {
        rt.tick();
        let s883 = r58(rt, i, &p882, a1, &t879);
        acc880.add(s883);
      }
      acc880.done()
    };
    let s884 = zp::union(&s868, &s876);
    let res867 = s884;
    rt.leave();
    rt.keep(k866, &res867);
    res867
}

fn r47(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k885 = rt.key(48);
    k885.path(a0);
    k885.space(rt, b0);
    k885.space(rt, b1);
    if let Some(v) = rt.look(&k885) {
        return v;
    }
    rt.enter();
    let s888 = zp::res(b0, &i.l[1]);
    let p893 = zp::cat_path(a0, &i.k[3]);
    let s887 = {
      let mut acc891 = zp::Acc::new();
      for (h889, t890) in zp::groups(&s888) {
        rt.tick();
        let s894 = r12(rt, i, &p893, &t890, b1);
        acc891.add(s894);
      }
      acc891.done()
    };
    let res886 = s887;
    rt.leave();
    rt.keep(k885, &res886);
    res886
}

fn r48(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k895 = rt.key(49);
    k895.path(a0);
    k895.path(a1);
    k895.space(rt, b0);
    k895.space(rt, b1);
    if let Some(v) = rt.look(&k895) {
        return v;
    }
    rt.enter();
    let s898 = zp::res(b0, &i.l[0]);
    let p903 = zp::cat_path(a0, &i.k[2]);
    let s897 = {
      let mut acc901 = zp::Acc::new();
      for (h899, t900) in zp::groups(&s898) {
        rt.tick();
        let s904 = r59(rt, i, &p903, a1, &t900, b1);
        acc901.add(s904);
      }
      acc901.done()
    };
    let s906 = zp::res(b0, &i.l[1]);
    let p911 = zp::cat_path(a0, &i.k[3]);
    let s905 = {
      let mut acc909 = zp::Acc::new();
      for (h907, t908) in zp::groups(&s906) {
        rt.tick();
        let s912 = r60(rt, i, &p911, a1, &t908, b1);
        acc909.add(s912);
      }
      acc909.done()
    };
    let s913 = zp::union(&s897, &s905);
    let res896 = s913;
    rt.leave();
    rt.keep(k895, &res896);
    res896
}

fn r49(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k914 = rt.key(50);
    k914.path(a0);
    k914.path(a1);
    k914.space(rt, b0);
    k914.space(rt, b1);
    if let Some(v) = rt.look(&k914) {
        return v;
    }
    rt.enter();
    let s917 = zp::res(b0, &i.l[0]);
    let p922 = zp::cat_path(a0, &i.k[2]);
    let s916 = {
      let mut acc920 = zp::Acc::new();
      for (h918, t919) in zp::groups(&s917) {
        rt.tick();
        let s923 = r59(rt, i, &p922, a1, &t919, b1);
        acc920.add(s923);
      }
      acc920.done()
    };
    let s925 = zp::res(b0, &i.l[1]);
    let p930 = zp::cat_path(a0, &i.k[3]);
    let s924 = {
      let mut acc928 = zp::Acc::new();
      for (h926, t927) in zp::groups(&s925) {
        rt.tick();
        let s931 = r36(rt, i, &p930, a1, &t927, b1);
        acc928.add(s931);
      }
      acc928.done()
    };
    let s932 = zp::union(&s916, &s924);
    let res915 = s932;
    rt.leave();
    rt.keep(k914, &res915);
    res915
}

fn r50(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k933 = rt.key(51);
    k933.path(a0);
    k933.path(a1);
    k933.space(rt, b0);
    k933.space(rt, b1);
    if let Some(v) = rt.look(&k933) {
        return v;
    }
    rt.enter();
    let s936 = zp::res(b0, &i.l[1]);
    let p941 = zp::cat_path(a0, &i.k[3]);
    let s935 = {
      let mut acc939 = zp::Acc::new();
      for (h937, t938) in zp::groups(&s936) {
        rt.tick();
        let s942 = r61(rt, i, &p941, a1, &t938, b1);
        acc939.add(s942);
      }
      acc939.done()
    };
    let res934 = s935;
    rt.leave();
    rt.keep(k933, &res934);
    res934
}

fn r51(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k943 = rt.key(52);
    k943.path(a0);
    k943.path(a1);
    k943.space(rt, b0);
    k943.space(rt, b1);
    if let Some(v) = rt.look(&k943) {
        return v;
    }
    rt.enter();
    let s946 = zp::res(b0, &i.l[1]);
    let p951 = zp::cat_path(a0, &i.k[3]);
    let s945 = {
      let mut acc949 = zp::Acc::new();
      for (h947, t948) in zp::groups(&s946) {
        rt.tick();
        let s952 = r28(rt, i, &p951, a1, &t948, b1);
        acc949.add(s952);
      }
      acc949.done()
    };
    let res944 = s945;
    rt.leave();
    rt.keep(k943, &res944);
    res944
}

fn r52(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k953 = rt.key(53);
    k953.path(a0);
    k953.path(a1);
    k953.space(rt, b0);
    if let Some(v) = rt.look(&k953) {
        return v;
    }
    rt.enter();
    let s956 = zp::res(b0, &i.l[0]);
    let s955 = {
      let mut acc959 = zp::Acc::new();
      for (h957, t958) in zp::groups(&s956) {
        rt.tick();
        let s961 = r62(rt, i, a0, a1, &t958);
        acc959.add(s961);
      }
      acc959.done()
    };
    let s963 = zp::res(b0, &i.l[1]);
    let s962 = {
      let mut acc966 = zp::Acc::new();
      for (h964, t965) in zp::groups(&s963) {
        rt.tick();
        let s968 = r63(rt, i, a0, a1, &t965);
        acc966.add(s968);
      }
      acc966.done()
    };
    let s969 = zp::union(&s955, &s962);
    let res954 = s969;
    rt.leave();
    rt.keep(k953, &res954);
    res954
}

fn r53(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k970 = rt.key(54);
    k970.path(a0);
    k970.path(a1);
    k970.space(rt, b0);
    if let Some(v) = rt.look(&k970) {
        return v;
    }
    rt.enter();
    let s973 = zp::res(b0, &i.l[0]);
    let s972 = {
      let mut acc976 = zp::Acc::new();
      for (h974, t975) in zp::groups(&s973) {
        rt.tick();
        let s978 = r62(rt, i, a0, a1, &t975);
        acc976.add(s978);
      }
      acc976.done()
    };
    let s980 = zp::res(b0, &i.l[1]);
    let s979 = {
      let mut acc983 = zp::Acc::new();
      for (h981, t982) in zp::groups(&s980) {
        rt.tick();
        let s985 = r54(rt, i, a0, a1, &t982);
        acc983.add(s985);
      }
      acc983.done()
    };
    let s986 = zp::union(&s972, &s979);
    let res971 = s986;
    rt.leave();
    rt.keep(k970, &res971);
    res971
}

fn r54(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let p989 = zp::cat_path(a0, a1);
    let s990 = zp::single(&p989);
    let res988 = s990;
    res988
}

fn r55(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k991 = rt.key(55);
    k991.path(a0);
    k991.space(rt, b0);
    if let Some(v) = rt.look(&k991) {
        return v;
    }
    rt.enter();
    let s994 = zp::res(b0, &i.l[1]);
    let p999 = zp::cat_path(a0, &i.k[3]);
    let s993 = {
      let mut acc997 = zp::Acc::new();
      for (h995, t996) in zp::groups(&s994) {
        rt.tick();
        let s1000 = r19(rt, i, &p999, &t996);
        acc997.add(s1000);
      }
      acc997.done()
    };
    let res992 = s993;
    rt.leave();
    rt.keep(k991, &res992);
    res992
}

fn r56(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1001 = rt.key(56);
    k1001.path(a0);
    k1001.path(a1);
    k1001.space(rt, b0);
    if let Some(v) = rt.look(&k1001) {
        return v;
    }
    rt.enter();
    let s1004 = zp::res(b0, &i.l[0]);
    let p1009 = zp::cat_path(a0, &i.k[2]);
    let s1003 = {
      let mut acc1007 = zp::Acc::new();
      for (h1005, t1006) in zp::groups(&s1004) {
        rt.tick();
        let s1010 = r64(rt, i, &p1009, a1, &t1006);
        acc1007.add(s1010);
      }
      acc1007.done()
    };
    let s1012 = zp::res(b0, &i.l[1]);
    let p1017 = zp::cat_path(a0, &i.k[3]);
    let s1011 = {
      let mut acc1015 = zp::Acc::new();
      for (h1013, t1014) in zp::groups(&s1012) {
        rt.tick();
        let s1018 = r65(rt, i, &p1017, a1, &t1014);
        acc1015.add(s1018);
      }
      acc1015.done()
    };
    let s1019 = zp::union(&s1003, &s1011);
    let res1002 = s1019;
    rt.leave();
    rt.keep(k1001, &res1002);
    res1002
}

fn r57(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1020 = rt.key(57);
    k1020.path(a0);
    k1020.path(a1);
    k1020.space(rt, b0);
    if let Some(v) = rt.look(&k1020) {
        return v;
    }
    rt.enter();
    let s1023 = zp::res(b0, &i.l[0]);
    let p1028 = zp::cat_path(a0, &i.k[2]);
    let s1022 = {
      let mut acc1026 = zp::Acc::new();
      for (h1024, t1025) in zp::groups(&s1023) {
        rt.tick();
        let s1029 = r64(rt, i, &p1028, a1, &t1025);
        acc1026.add(s1029);
      }
      acc1026.done()
    };
    let s1031 = zp::res(b0, &i.l[1]);
    let p1036 = zp::cat_path(a0, &i.k[3]);
    let s1030 = {
      let mut acc1034 = zp::Acc::new();
      for (h1032, t1033) in zp::groups(&s1031) {
        rt.tick();
        let s1037 = r58(rt, i, &p1036, a1, &t1033);
        acc1034.add(s1037);
      }
      acc1034.done()
    };
    let s1038 = zp::union(&s1022, &s1030);
    let res1021 = s1038;
    rt.leave();
    rt.keep(k1020, &res1021);
    res1021
}

fn r58(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1039 = rt.key(58);
    k1039.path(a0);
    k1039.path(a1);
    k1039.space(rt, b0);
    if let Some(v) = rt.look(&k1039) {
        return v;
    }
    rt.enter();
    let s1041 = r40(rt, i, a1, a0);
    let res1040 = s1041;
    rt.leave();
    rt.keep(k1039, &res1040);
    res1040
}

fn r59(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1042 = rt.key(59);
    k1042.path(a0);
    k1042.path(a1);
    k1042.space(rt, b0);
    k1042.space(rt, b1);
    if let Some(v) = rt.look(&k1042) {
        return v;
    }
    rt.enter();
    let s1045 = zp::res(b0, &i.l[1]);
    let p1050 = zp::cat_path(a0, &i.k[3]);
    let s1044 = {
      let mut acc1048 = zp::Acc::new();
      for (h1046, t1047) in zp::groups(&s1045) {
        rt.tick();
        let s1051 = r66(rt, i, &p1050, a1, &t1047, b1);
        acc1048.add(s1051);
      }
      acc1048.done()
    };
    let res1043 = s1044;
    rt.leave();
    rt.keep(k1042, &res1043);
    res1043
}

fn r60(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1052 = rt.key(60);
    k1052.path(a0);
    k1052.path(a1);
    k1052.space(rt, b0);
    k1052.space(rt, b1);
    if let Some(v) = rt.look(&k1052) {
        return v;
    }
    rt.enter();
    let s1055 = zp::res(b0, &i.l[1]);
    let p1060 = zp::cat_path(a0, &i.k[3]);
    let s1054 = {
      let mut acc1058 = zp::Acc::new();
      for (h1056, t1057) in zp::groups(&s1055) {
        rt.tick();
        let s1061 = r36(rt, i, &p1060, a1, &t1057, b1);
        acc1058.add(s1061);
      }
      acc1058.done()
    };
    let res1053 = s1054;
    rt.leave();
    rt.keep(k1052, &res1053);
    res1053
}

fn r61(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1062 = rt.key(61);
    k1062.path(a0);
    k1062.path(a1);
    k1062.space(rt, b0);
    k1062.space(rt, b1);
    if let Some(v) = rt.look(&k1062) {
        return v;
    }
    rt.enter();
    let s1065 = zp::res(b0, &i.l[1]);
    let p1070 = zp::cat_path(a0, &i.k[3]);
    let s1064 = {
      let mut acc1068 = zp::Acc::new();
      for (h1066, t1067) in zp::groups(&s1065) {
        rt.tick();
        let s1071 = r28(rt, i, &p1070, a1, &t1067, b1);
        acc1068.add(s1071);
      }
      acc1068.done()
    };
    let res1063 = s1064;
    rt.leave();
    rt.keep(k1062, &res1063);
    res1063
}

fn r62(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1072 = rt.key(62);
    k1072.path(a0);
    k1072.path(a1);
    k1072.space(rt, b0);
    if let Some(v) = rt.look(&k1072) {
        return v;
    }
    rt.enter();
    let s1075 = zp::res(b0, &i.l[0]);
    let s1074 = {
      let mut acc1078 = zp::Acc::new();
      for (h1076, t1077) in zp::groups(&s1075) {
        rt.tick();
        let s1080 = r67(rt, i, a0, a1, &t1077);
        acc1078.add(s1080);
      }
      acc1078.done()
    };
    let s1082 = zp::res(b0, &i.l[1]);
    let s1081 = {
      let mut acc1085 = zp::Acc::new();
      for (h1083, t1084) in zp::groups(&s1082) {
        rt.tick();
        let s1087 = r68(rt, i, a0, a1, &t1084);
        acc1085.add(s1087);
      }
      acc1085.done()
    };
    let s1088 = zp::union(&s1074, &s1081);
    let res1073 = s1088;
    rt.leave();
    rt.keep(k1072, &res1073);
    res1073
}

fn r63(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1089 = rt.key(63);
    k1089.path(a0);
    k1089.path(a1);
    k1089.space(rt, b0);
    if let Some(v) = rt.look(&k1089) {
        return v;
    }
    rt.enter();
    let s1092 = zp::res(b0, &i.l[0]);
    let s1091 = {
      let mut acc1095 = zp::Acc::new();
      for (h1093, t1094) in zp::groups(&s1092) {
        rt.tick();
        let s1097 = r67(rt, i, a0, a1, &t1094);
        acc1095.add(s1097);
      }
      acc1095.done()
    };
    let s1099 = zp::res(b0, &i.l[1]);
    let s1098 = {
      let mut acc1102 = zp::Acc::new();
      for (h1100, t1101) in zp::groups(&s1099) {
        rt.tick();
        let s1104 = r54(rt, i, a0, a1, &t1101);
        acc1102.add(s1104);
      }
      acc1102.done()
    };
    let s1105 = zp::union(&s1091, &s1098);
    let res1090 = s1105;
    rt.leave();
    rt.keep(k1089, &res1090);
    res1090
}

fn r64(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1106 = rt.key(64);
    k1106.path(a0);
    k1106.path(a1);
    k1106.space(rt, b0);
    if let Some(v) = rt.look(&k1106) {
        return v;
    }
    rt.enter();
    let s1109 = zp::res(b0, &i.l[0]);
    let p1114 = zp::cat_path(a0, &i.k[2]);
    let s1108 = {
      let mut acc1112 = zp::Acc::new();
      for (h1110, t1111) in zp::groups(&s1109) {
        rt.tick();
        let s1115 = r69(rt, i, &p1114, a1, &t1111);
        acc1112.add(s1115);
      }
      acc1112.done()
    };
    let s1117 = zp::res(b0, &i.l[1]);
    let p1122 = zp::cat_path(a0, &i.k[3]);
    let s1116 = {
      let mut acc1120 = zp::Acc::new();
      for (h1118, t1119) in zp::groups(&s1117) {
        rt.tick();
        let s1123 = r70(rt, i, &p1122, a1, &t1119);
        acc1120.add(s1123);
      }
      acc1120.done()
    };
    let s1124 = zp::union(&s1108, &s1116);
    let res1107 = s1124;
    rt.leave();
    rt.keep(k1106, &res1107);
    res1107
}

fn r65(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1125 = rt.key(65);
    k1125.path(a0);
    k1125.path(a1);
    k1125.space(rt, b0);
    if let Some(v) = rt.look(&k1125) {
        return v;
    }
    rt.enter();
    let s1128 = zp::res(b0, &i.l[0]);
    let p1133 = zp::cat_path(a0, &i.k[2]);
    let s1127 = {
      let mut acc1131 = zp::Acc::new();
      for (h1129, t1130) in zp::groups(&s1128) {
        rt.tick();
        let s1134 = r69(rt, i, &p1133, a1, &t1130);
        acc1131.add(s1134);
      }
      acc1131.done()
    };
    let s1136 = zp::res(b0, &i.l[1]);
    let p1141 = zp::cat_path(a0, &i.k[3]);
    let s1135 = {
      let mut acc1139 = zp::Acc::new();
      for (h1137, t1138) in zp::groups(&s1136) {
        rt.tick();
        let s1142 = r58(rt, i, &p1141, a1, &t1138);
        acc1139.add(s1142);
      }
      acc1139.done()
    };
    let s1143 = zp::union(&s1127, &s1135);
    let res1126 = s1143;
    rt.leave();
    rt.keep(k1125, &res1126);
    res1126
}

fn r66(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1144 = rt.key(66);
    k1144.path(a0);
    k1144.path(a1);
    k1144.space(rt, b0);
    k1144.space(rt, b1);
    if let Some(v) = rt.look(&k1144) {
        return v;
    }
    rt.enter();
    let s1147 = zp::res(b0, &i.l[1]);
    let p1152 = zp::cat_path(a0, &i.k[3]);
    let s1146 = {
      let mut acc1150 = zp::Acc::new();
      for (h1148, t1149) in zp::groups(&s1147) {
        rt.tick();
        let s1153 = r36(rt, i, &p1152, a1, &t1149, b1);
        acc1150.add(s1153);
      }
      acc1150.done()
    };
    let res1145 = s1146;
    rt.leave();
    rt.keep(k1144, &res1145);
    res1145
}

fn r67(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1154 = rt.key(67);
    k1154.path(a0);
    k1154.path(a1);
    k1154.space(rt, b0);
    if let Some(v) = rt.look(&k1154) {
        return v;
    }
    rt.enter();
    let s1157 = zp::res(b0, &i.l[1]);
    let s1156 = {
      let mut acc1160 = zp::Acc::new();
      for (h1158, t1159) in zp::groups(&s1157) {
        rt.tick();
        let s1162 = r71(rt, i, a0, a1, &t1159);
        acc1160.add(s1162);
      }
      acc1160.done()
    };
    let res1155 = s1156;
    rt.leave();
    rt.keep(k1154, &res1155);
    res1155
}

fn r68(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1163 = rt.key(68);
    k1163.path(a0);
    k1163.path(a1);
    k1163.space(rt, b0);
    if let Some(v) = rt.look(&k1163) {
        return v;
    }
    rt.enter();
    let s1166 = zp::res(b0, &i.l[1]);
    let s1165 = {
      let mut acc1169 = zp::Acc::new();
      for (h1167, t1168) in zp::groups(&s1166) {
        rt.tick();
        let s1171 = r54(rt, i, a0, a1, &t1168);
        acc1169.add(s1171);
      }
      acc1169.done()
    };
    let res1164 = s1165;
    rt.leave();
    rt.keep(k1163, &res1164);
    res1164
}

fn r69(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1172 = rt.key(69);
    k1172.path(a0);
    k1172.path(a1);
    k1172.space(rt, b0);
    if let Some(v) = rt.look(&k1172) {
        return v;
    }
    rt.enter();
    let s1175 = zp::res(b0, &i.l[1]);
    let p1180 = zp::cat_path(a0, &i.k[3]);
    let s1174 = {
      let mut acc1178 = zp::Acc::new();
      for (h1176, t1177) in zp::groups(&s1175) {
        rt.tick();
        let s1181 = r72(rt, i, &p1180, a1, &t1177);
        acc1178.add(s1181);
      }
      acc1178.done()
    };
    let res1173 = s1174;
    rt.leave();
    rt.keep(k1172, &res1173);
    res1173
}

fn r70(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1182 = rt.key(70);
    k1182.path(a0);
    k1182.path(a1);
    k1182.space(rt, b0);
    if let Some(v) = rt.look(&k1182) {
        return v;
    }
    rt.enter();
    let s1185 = zp::res(b0, &i.l[1]);
    let p1190 = zp::cat_path(a0, &i.k[3]);
    let s1184 = {
      let mut acc1188 = zp::Acc::new();
      for (h1186, t1187) in zp::groups(&s1185) {
        rt.tick();
        let s1191 = r58(rt, i, &p1190, a1, &t1187);
        acc1188.add(s1191);
      }
      acc1188.done()
    };
    let res1183 = s1184;
    rt.leave();
    rt.keep(k1182, &res1183);
    res1183
}

fn r71(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1192 = rt.key(71);
    k1192.path(a0);
    k1192.path(a1);
    k1192.space(rt, b0);
    if let Some(v) = rt.look(&k1192) {
        return v;
    }
    rt.enter();
    let s1195 = zp::res(b0, &i.l[1]);
    let s1194 = {
      let mut acc1198 = zp::Acc::new();
      for (h1196, t1197) in zp::groups(&s1195) {
        rt.tick();
        let s1200 = r54(rt, i, a0, a1, &t1197);
        acc1198.add(s1200);
      }
      acc1198.done()
    };
    let res1193 = s1194;
    rt.leave();
    rt.keep(k1192, &res1193);
    res1193
}

fn r72(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1201 = rt.key(72);
    k1201.path(a0);
    k1201.path(a1);
    k1201.space(rt, b0);
    if let Some(v) = rt.look(&k1201) {
        return v;
    }
    rt.enter();
    let s1204 = zp::res(b0, &i.l[1]);
    let p1209 = zp::cat_path(a0, &i.k[3]);
    let s1203 = {
      let mut acc1207 = zp::Acc::new();
      for (h1205, t1206) in zp::groups(&s1204) {
        rt.tick();
        let s1210 = r58(rt, i, &p1209, a1, &t1206);
        acc1207.add(s1210);
      }
      acc1207.done()
    };
    let res1202 = s1203;
    rt.leave();
    rt.keep(k1201, &res1202);
    res1202
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s2 = zp::unwrap(&i.m[0], &i.k[0]);
    let s3 = zp::res(&s2, &i.l[0]);
    let p8 = zp::cat_path(&i.k[1], &i.k[2]);
    let s1 = {
      let mut acc6 = zp::Acc::new();
      for (h4, t5) in zp::groups(&s3) {
        rt.tick();
        let s9 = r0(rt, i, &p8, &t5, &i.m[0]);
        acc6.add(s9);
      }
      acc6.done()
    };
    let s11 = zp::res(&s2, &i.l[1]);
    let p16 = zp::cat_path(&i.k[1], &i.k[3]);
    let s10 = {
      let mut acc14 = zp::Acc::new();
      for (h12, t13) in zp::groups(&s11) {
        rt.tick();
        let s17 = r1(rt, i, &p16, &t13, &i.m[0]);
        acc14.add(s17);
      }
      acc14.done()
    };
    let s19 = r2(rt, i, &i.k[1], &s2);
    let s20 = zp::res(&s19, &i.l[0]);
    let s18 = {
      let mut acc23 = zp::Acc::new();
      for (h21, t22) in zp::groups(&s20) {
        rt.tick();
        let s25 = r3(rt, i, &p8, &t22, &i.m[0]);
        acc23.add(s25);
      }
      acc23.done()
    };
    let s27 = zp::res(&s19, &i.l[1]);
    let s26 = {
      let mut acc30 = zp::Acc::new();
      for (h28, t29) in zp::groups(&s27) {
        rt.tick();
        let s32 = r4(rt, i, &p16, &t29, &i.m[0]);
        acc30.add(s32);
      }
      acc30.done()
    };
    let s33 = zp::union_all(&[&s1, &s10, &s18, &s26]);
    let s34 = zp::wrap(&s33, &i.k[0]);
    s34
}
// inputs: K 4, L 5, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "38522e07d84dcf054f90", run: p0::run, consts: 4, lits: 5, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
