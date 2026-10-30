// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 9b7d6cb5350ec9e4dc9a
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "43.65.6c.6c.00"
//   K[1] = ""
//   K[2] = "00"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 6 paths
//   L[2] = a literal, 7 paths
//   L[3] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k38 = rt.key(1);
    k38.path(a0);
    k38.space(rt, b0);
    k38.space(rt, b1);
    if let Some(v) = rt.look(&k38) {
        return v;
    }
    rt.enter();
    let s41 = zp::res(b0, &i.l[0]);
    let p46 = zp::cat_path(&i.k[1], &i.k[2]);
    let s40 = {
      let mut acc44 = zp::Acc::new();
      for (h42, t43) in zp::groups(&s41) {
        rt.tick();
        let s47 = r5(rt, i, &p46, a0, &t43, b1);
        acc44.add(s47);
      }
      acc44.done()
    };
    let s49 = zp::raf(b0, &i.l[0]);
    let s48 = {
      let mut acc52 = zp::Acc::new();
      for (h50, t51) in zp::groups(&s49) {
        rt.tick();
        let hp54 = [h50];
        let p55 = zp::cat_path(&i.k[1], &hp54);
        let s56 = r6(rt, i, &p55, a0, &t51, b1);
        acc52.add(s56);
      }
      acc52.done()
    };
    let s57 = zp::union(&s40, &s48);
    let res39 = s57;
    rt.leave();
    rt.keep(k38, &res39);
    res39
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k58 = rt.key(2);
    k58.path(a0);
    k58.space(rt, b0);
    k58.space(rt, b1);
    if let Some(v) = rt.look(&k58) {
        return v;
    }
    rt.enter();
    let s61 = zp::res(b0, &i.l[0]);
    let p66 = zp::cat_path(a0, &i.k[2]);
    let s60 = {
      let mut acc64 = zp::Acc::new();
      for (h62, t63) in zp::groups(&s61) {
        rt.tick();
        let s67 = r0(rt, i, &p66, &t63, b1);
        acc64.add(s67);
      }
      acc64.done()
    };
    let s69 = zp::raf(b0, &i.l[0]);
    let s68 = {
      let mut acc72 = zp::Acc::new();
      for (h70, t71) in zp::groups(&s69) {
        rt.tick();
        let hp74 = [h70];
        let p75 = zp::cat_path(a0, &hp74);
        let s76 = r7(rt, i, &p75, &t71, b1);
        acc72.add(s76);
      }
      acc72.done()
    };
    let s77 = zp::union(&s60, &s68);
    let res59 = s77;
    rt.leave();
    rt.keep(k58, &res59);
    res59
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k78 = rt.key(3);
    k78.path(a0);
    k78.space(rt, b0);
    if let Some(v) = rt.look(&k78) {
        return v;
    }
    rt.enter();
    let s81 = zp::res(b0, &i.l[0]);
    let p86 = zp::cat_path(a0, &i.k[2]);
    let s80 = {
      let mut acc84 = zp::Acc::new();
      for (h82, t83) in zp::groups(&s81) {
        rt.tick();
        let s87 = r8(rt, i, &p86, &t83);
        acc84.add(s87);
      }
      acc84.done()
    };
    let s89 = zp::raf(b0, &i.l[0]);
    let s88 = {
      let mut acc92 = zp::Acc::new();
      for (h90, t91) in zp::groups(&s89) {
        rt.tick();
        let hp94 = [h90];
        let p95 = zp::cat_path(a0, &hp94);
        let s96 = r9(rt, i, &p95, &t91);
        acc92.add(s96);
      }
      acc92.done()
    };
    let s97 = zp::union(&s80, &s88);
    let res79 = s97;
    rt.leave();
    rt.keep(k78, &res79);
    res79
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k98 = rt.key(4);
    k98.path(a0);
    k98.space(rt, b0);
    k98.space(rt, b1);
    if let Some(v) = rt.look(&k98) {
        return v;
    }
    rt.enter();
    let s101 = zp::res(b0, &i.l[0]);
    let p106 = zp::cat_path(&i.k[1], &i.k[2]);
    let s100 = {
      let mut acc104 = zp::Acc::new();
      for (h102, t103) in zp::groups(&s101) {
        rt.tick();
        let s107 = r10(rt, i, &p106, a0, &t103, b1);
        acc104.add(s107);
      }
      acc104.done()
    };
    let s109 = zp::raf(b0, &i.l[0]);
    let s108 = {
      let mut acc112 = zp::Acc::new();
      for (h110, t111) in zp::groups(&s109) {
        rt.tick();
        let hp114 = [h110];
        let p115 = zp::cat_path(&i.k[1], &hp114);
        let s116 = r11(rt, i, &p115, a0, &t111, b1);
        acc112.add(s116);
      }
      acc112.done()
    };
    let s117 = zp::union(&s100, &s108);
    let res99 = s117;
    rt.leave();
    rt.keep(k98, &res99);
    res99
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k118 = rt.key(5);
    k118.path(a0);
    k118.space(rt, b0);
    k118.space(rt, b1);
    if let Some(v) = rt.look(&k118) {
        return v;
    }
    rt.enter();
    let s121 = zp::res(b0, &i.l[0]);
    let p126 = zp::cat_path(a0, &i.k[2]);
    let s120 = {
      let mut acc124 = zp::Acc::new();
      for (h122, t123) in zp::groups(&s121) {
        rt.tick();
        let s127 = r3(rt, i, &p126, &t123, b1);
        acc124.add(s127);
      }
      acc124.done()
    };
    let s129 = zp::raf(b0, &i.l[0]);
    let s128 = {
      let mut acc132 = zp::Acc::new();
      for (h130, t131) in zp::groups(&s129) {
        rt.tick();
        let hp134 = [h130];
        let p135 = zp::cat_path(a0, &hp134);
        let s136 = r12(rt, i, &p135, &t131, b1);
        acc132.add(s136);
      }
      acc132.done()
    };
    let s137 = zp::union(&s120, &s128);
    let res119 = s137;
    rt.leave();
    rt.keep(k118, &res119);
    res119
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k138 = rt.key(6);
    k138.path(a0);
    k138.path(a1);
    k138.space(rt, b0);
    k138.space(rt, b1);
    if let Some(v) = rt.look(&k138) {
        return v;
    }
    rt.enter();
    let s141 = r13(rt, i, a1, a0);
    let s142 = zp::unwrap(b1, &i.k[0]);
    let s143 = zp::inter(&s141, &s142);
    let s144 = zp::range(&s143, 2, 3);
    let s145 = zp::res(&s144, &i.l[0]);
    let s140 = {
      let mut acc148 = zp::Acc::new();
      for (h146, t147) in zp::groups(&s145) {
        rt.tick();
        let s150 = r14(rt, i, a1, a0, &t147);
        acc148.add(s150);
      }
      acc148.done()
    };
    let s152 = zp::raf(&s144, &i.l[0]);
    let s151 = {
      let mut acc155 = zp::Acc::new();
      for (h153, t154) in zp::groups(&s152) {
        rt.tick();
        let s157 = r15(rt, i, a1, a0, &t154);
        acc155.add(s157);
      }
      acc155.done()
    };
    let s158 = zp::union(&s140, &s151);
    let s160 = zp::range(&s143, 3, 4);
    let s161 = zp::res(&s160, &i.l[0]);
    let s159 = {
      let mut acc164 = zp::Acc::new();
      for (h162, t163) in zp::groups(&s161) {
        rt.tick();
        let s166 = r14(rt, i, a1, a0, &t163);
        acc164.add(s166);
      }
      acc164.done()
    };
    let s168 = zp::raf(&s160, &i.l[0]);
    let s167 = {
      let mut acc171 = zp::Acc::new();
      for (h169, t170) in zp::groups(&s168) {
        rt.tick();
        let s173 = r15(rt, i, a1, a0, &t170);
        acc171.add(s173);
      }
      acc171.done()
    };
    let s174 = zp::union(&s159, &s167);
    let s175 = zp::sub(&s158, &s174);
    let res139 = s175;
    rt.leave();
    rt.keep(k138, &res139);
    res139
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k176 = rt.key(7);
    k176.path(a0);
    k176.path(a1);
    k176.space(rt, b0);
    k176.space(rt, b1);
    if let Some(v) = rt.look(&k176) {
        return v;
    }
    rt.enter();
    let s179 = zp::res(b0, &i.l[0]);
    let p184 = zp::cat_path(a0, &i.k[2]);
    let s178 = {
      let mut acc182 = zp::Acc::new();
      for (h180, t181) in zp::groups(&s179) {
        rt.tick();
        let s185 = r5(rt, i, &p184, a1, &t181, b1);
        acc182.add(s185);
      }
      acc182.done()
    };
    let s187 = zp::raf(b0, &i.l[0]);
    let s186 = {
      let mut acc190 = zp::Acc::new();
      for (h188, t189) in zp::groups(&s187) {
        rt.tick();
        let hp192 = [h188];
        let p193 = zp::cat_path(a0, &hp192);
        let s194 = r16(rt, i, &p193, a1, &t189, b1);
        acc190.add(s194);
      }
      acc190.done()
    };
    let s195 = zp::union(&s178, &s186);
    let res177 = s195;
    rt.leave();
    rt.keep(k176, &res177);
    res177
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k196 = rt.key(8);
    k196.path(a0);
    k196.space(rt, b0);
    k196.space(rt, b1);
    if let Some(v) = rt.look(&k196) {
        return v;
    }
    rt.enter();
    let s199 = zp::res(b0, &i.l[0]);
    let p204 = zp::cat_path(a0, &i.k[2]);
    let s198 = {
      let mut acc202 = zp::Acc::new();
      for (h200, t201) in zp::groups(&s199) {
        rt.tick();
        let s205 = r0(rt, i, &p204, &t201, b1);
        acc202.add(s205);
      }
      acc202.done()
    };
    let s207 = zp::raf(b0, &i.l[0]);
    let s206 = {
      let mut acc210 = zp::Acc::new();
      for (h208, t209) in zp::groups(&s207) {
        rt.tick();
        let hp212 = [h208];
        let p213 = zp::cat_path(a0, &hp212);
        let s214 = r17(rt, i, &p213, &t209, b1);
        acc210.add(s214);
      }
      acc210.done()
    };
    let s215 = zp::union(&s198, &s206);
    let res197 = s215;
    rt.leave();
    rt.keep(k196, &res197);
    res197
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k216 = rt.key(9);
    k216.path(a0);
    k216.space(rt, b0);
    if let Some(v) = rt.look(&k216) {
        return v;
    }
    rt.enter();
    let s218 = r18(rt, i, &i.k[1], a0, b0);
    let res217 = s218;
    rt.leave();
    rt.keep(k216, &res217);
    res217
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k219 = rt.key(10);
    k219.path(a0);
    k219.space(rt, b0);
    if let Some(v) = rt.look(&k219) {
        return v;
    }
    rt.enter();
    let s222 = zp::res(b0, &i.l[0]);
    let p227 = zp::cat_path(a0, &i.k[2]);
    let s221 = {
      let mut acc225 = zp::Acc::new();
      for (h223, t224) in zp::groups(&s222) {
        rt.tick();
        let s228 = r8(rt, i, &p227, &t224);
        acc225.add(s228);
      }
      acc225.done()
    };
    let s230 = zp::raf(b0, &i.l[0]);
    let s229 = {
      let mut acc233 = zp::Acc::new();
      for (h231, t232) in zp::groups(&s230) {
        rt.tick();
        let hp235 = [h231];
        let p236 = zp::cat_path(a0, &hp235);
        let s237 = r19(rt, i, &p236, &t232);
        acc233.add(s237);
      }
      acc233.done()
    };
    let s238 = zp::union(&s221, &s229);
    let res220 = s238;
    rt.leave();
    rt.keep(k219, &res220);
    res220
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k239 = rt.key(11);
    k239.path(a0);
    k239.path(a1);
    k239.space(rt, b0);
    k239.space(rt, b1);
    if let Some(v) = rt.look(&k239) {
        return v;
    }
    rt.enter();
    let s242 = r13(rt, i, a1, a0);
    let s243 = zp::unwrap(b1, &i.k[0]);
    let s244 = zp::inter(&s242, &s243);
    let s245 = zp::range(&s244, 3, 4);
    let s246 = zp::res(&s245, &i.l[0]);
    let s241 = {
      let mut acc249 = zp::Acc::new();
      for (h247, t248) in zp::groups(&s246) {
        rt.tick();
        let s251 = r14(rt, i, a1, a0, &t248);
        acc249.add(s251);
      }
      acc249.done()
    };
    let s253 = zp::raf(&s245, &i.l[0]);
    let s252 = {
      let mut acc256 = zp::Acc::new();
      for (h254, t255) in zp::groups(&s253) {
        rt.tick();
        let s258 = r15(rt, i, a1, a0, &t255);
        acc256.add(s258);
      }
      acc256.done()
    };
    let s259 = zp::union(&s241, &s252);
    let s261 = zp::range(&s244, 4, 5);
    let s262 = zp::res(&s261, &i.l[0]);
    let s260 = {
      let mut acc265 = zp::Acc::new();
      for (h263, t264) in zp::groups(&s262) {
        rt.tick();
        let s267 = r14(rt, i, a1, a0, &t264);
        acc265.add(s267);
      }
      acc265.done()
    };
    let s269 = zp::raf(&s261, &i.l[0]);
    let s268 = {
      let mut acc272 = zp::Acc::new();
      for (h270, t271) in zp::groups(&s269) {
        rt.tick();
        let s274 = r15(rt, i, a1, a0, &t271);
        acc272.add(s274);
      }
      acc272.done()
    };
    let s275 = zp::union(&s260, &s268);
    let s276 = zp::sub(&s259, &s275);
    let res240 = s276;
    rt.leave();
    rt.keep(k239, &res240);
    res240
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k277 = rt.key(12);
    k277.path(a0);
    k277.path(a1);
    k277.space(rt, b0);
    k277.space(rt, b1);
    if let Some(v) = rt.look(&k277) {
        return v;
    }
    rt.enter();
    let s280 = zp::res(b0, &i.l[0]);
    let p285 = zp::cat_path(a0, &i.k[2]);
    let s279 = {
      let mut acc283 = zp::Acc::new();
      for (h281, t282) in zp::groups(&s280) {
        rt.tick();
        let s286 = r10(rt, i, &p285, a1, &t282, b1);
        acc283.add(s286);
      }
      acc283.done()
    };
    let s288 = zp::raf(b0, &i.l[0]);
    let s287 = {
      let mut acc291 = zp::Acc::new();
      for (h289, t290) in zp::groups(&s288) {
        rt.tick();
        let hp293 = [h289];
        let p294 = zp::cat_path(a0, &hp293);
        let s295 = r20(rt, i, &p294, a1, &t290, b1);
        acc291.add(s295);
      }
      acc291.done()
    };
    let s296 = zp::union(&s279, &s287);
    let res278 = s296;
    rt.leave();
    rt.keep(k277, &res278);
    res278
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k297 = rt.key(13);
    k297.path(a0);
    k297.space(rt, b0);
    k297.space(rt, b1);
    if let Some(v) = rt.look(&k297) {
        return v;
    }
    rt.enter();
    let s300 = zp::res(b0, &i.l[0]);
    let p305 = zp::cat_path(a0, &i.k[2]);
    let s299 = {
      let mut acc303 = zp::Acc::new();
      for (h301, t302) in zp::groups(&s300) {
        rt.tick();
        let s306 = r3(rt, i, &p305, &t302, b1);
        acc303.add(s306);
      }
      acc303.done()
    };
    let s308 = zp::raf(b0, &i.l[0]);
    let s307 = {
      let mut acc311 = zp::Acc::new();
      for (h309, t310) in zp::groups(&s308) {
        rt.tick();
        let hp313 = [h309];
        let p314 = zp::cat_path(a0, &hp313);
        let s315 = r21(rt, i, &p314, &t310, b1);
        acc311.add(s315);
      }
      acc311.done()
    };
    let s316 = zp::union(&s299, &s307);
    let res298 = s316;
    rt.leave();
    rt.keep(k297, &res298);
    res298
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8]) -> zp::Space {
    let mut k317 = rt.key(14);
    k317.path(a0);
    k317.path(a1);
    if let Some(v) = rt.look(&k317) {
        return v;
    }
    rt.enter();
    let s319 = zp::unwrap(&i.l[1], a0);
    let s320 = zp::unwrap(&i.l[1], a1);
    let s321 = zp::cat(&s319, &s320);
    let s322 = zp::unwrap(&i.l[2], a1);
    let s323 = zp::cat(&s319, &s322);
    let s324 = zp::unwrap(&i.l[3], a1);
    let s325 = zp::cat(&s319, &s324);
    let s326 = zp::unwrap(&i.l[2], a0);
    let s327 = zp::cat(&s326, &s320);
    let s328 = zp::cat(&s326, &s322);
    let s329 = zp::cat(&s326, &s324);
    let s330 = zp::unwrap(&i.l[3], a0);
    let s331 = zp::cat(&s330, &s320);
    let s332 = zp::cat(&s330, &s322);
    let s333 = zp::cat(&s330, &s324);
    let s334 = zp::union_all(&[&s321, &s323, &s325, &s327, &s328, &s329, &s331, &s332, &s333]);
    let s335 = zp::single(a1);
    let s336 = zp::wrap(&s335, a0);
    let s337 = zp::sub(&s334, &s336);
    let res318 = s337;
    rt.leave();
    rt.keep(k317, &res318);
    res318
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let p340 = zp::cat_path(a0, a1);
    let s341 = zp::single(&p340);
    let res339 = s341;
    res339
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k342 = rt.key(15);
    k342.path(a0);
    k342.path(a1);
    k342.space(rt, b0);
    if let Some(v) = rt.look(&k342) {
        return v;
    }
    rt.enter();
    let s345 = zp::res(b0, &i.l[0]);
    let s344 = {
      let mut acc348 = zp::Acc::new();
      for (h346, t347) in zp::groups(&s345) {
        rt.tick();
        let s350 = r14(rt, i, a0, a1, &t347);
        acc348.add(s350);
      }
      acc348.done()
    };
    let s352 = zp::raf(b0, &i.l[0]);
    let s351 = {
      let mut acc355 = zp::Acc::new();
      for (h353, t354) in zp::groups(&s352) {
        rt.tick();
        let s357 = r22(rt, i, a0, a1, &t354);
        acc355.add(s357);
      }
      acc355.done()
    };
    let s358 = zp::union(&s344, &s351);
    let res343 = s358;
    rt.leave();
    rt.keep(k342, &res343);
    res343
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k359 = rt.key(16);
    k359.path(a0);
    k359.path(a1);
    k359.space(rt, b0);
    k359.space(rt, b1);
    if let Some(v) = rt.look(&k359) {
        return v;
    }
    rt.enter();
    let s362 = zp::res(b0, &i.l[0]);
    let p367 = zp::cat_path(a0, &i.k[2]);
    let s361 = {
      let mut acc365 = zp::Acc::new();
      for (h363, t364) in zp::groups(&s362) {
        rt.tick();
        let s368 = r5(rt, i, &p367, a1, &t364, b1);
        acc365.add(s368);
      }
      acc365.done()
    };
    let s370 = zp::raf(b0, &i.l[0]);
    let s369 = {
      let mut acc373 = zp::Acc::new();
      for (h371, t372) in zp::groups(&s370) {
        rt.tick();
        let hp375 = [h371];
        let p376 = zp::cat_path(a0, &hp375);
        let s377 = r23(rt, i, &p376, a1, &t372, b1);
        acc373.add(s377);
      }
      acc373.done()
    };
    let s378 = zp::union(&s361, &s369);
    let res360 = s378;
    rt.leave();
    rt.keep(k359, &res360);
    res360
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k379 = rt.key(17);
    k379.path(a0);
    k379.space(rt, b0);
    k379.space(rt, b1);
    if let Some(v) = rt.look(&k379) {
        return v;
    }
    rt.enter();
    let s382 = zp::res(b0, &i.l[0]);
    let p387 = zp::cat_path(a0, &i.k[2]);
    let s381 = {
      let mut acc385 = zp::Acc::new();
      for (h383, t384) in zp::groups(&s382) {
        rt.tick();
        let s388 = r0(rt, i, &p387, &t384, b1);
        acc385.add(s388);
      }
      acc385.done()
    };
    let s390 = zp::raf(b0, &i.l[0]);
    let s389 = {
      let mut acc393 = zp::Acc::new();
      for (h391, t392) in zp::groups(&s390) {
        rt.tick();
        let hp395 = [h391];
        let p396 = zp::cat_path(a0, &hp395);
        let s397 = r24(rt, i, &p396, &t392, b1);
        acc393.add(s397);
      }
      acc393.done()
    };
    let s398 = zp::union(&s381, &s389);
    let res380 = s398;
    rt.leave();
    rt.keep(k379, &res380);
    res380
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k399 = rt.key(18);
    k399.path(a0);
    k399.path(a1);
    k399.space(rt, b0);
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
        let s408 = r25(rt, i, &p407, a1, &t404);
        acc405.add(s408);
      }
      acc405.done()
    };
    let s410 = zp::raf(b0, &i.l[0]);
    let s409 = {
      let mut acc413 = zp::Acc::new();
      for (h411, t412) in zp::groups(&s410) {
        rt.tick();
        let hp415 = [h411];
        let p416 = zp::cat_path(a0, &hp415);
        let s417 = r26(rt, i, &p416, a1, &t412);
        acc413.add(s417);
      }
      acc413.done()
    };
    let s418 = zp::union(&s401, &s409);
    let res400 = s418;
    rt.leave();
    rt.keep(k399, &res400);
    res400
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k419 = rt.key(19);
    k419.path(a0);
    k419.space(rt, b0);
    if let Some(v) = rt.look(&k419) {
        return v;
    }
    rt.enter();
    let s422 = zp::res(b0, &i.l[0]);
    let p427 = zp::cat_path(a0, &i.k[2]);
    let s421 = {
      let mut acc425 = zp::Acc::new();
      for (h423, t424) in zp::groups(&s422) {
        rt.tick();
        let s428 = r8(rt, i, &p427, &t424);
        acc425.add(s428);
      }
      acc425.done()
    };
    let s430 = zp::raf(b0, &i.l[0]);
    let s429 = {
      let mut acc433 = zp::Acc::new();
      for (h431, t432) in zp::groups(&s430) {
        rt.tick();
        let hp435 = [h431];
        let p436 = zp::cat_path(a0, &hp435);
        let s437 = r27(rt, i, &p436, &t432);
        acc433.add(s437);
      }
      acc433.done()
    };
    let s438 = zp::union(&s421, &s429);
    let res420 = s438;
    rt.leave();
    rt.keep(k419, &res420);
    res420
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k439 = rt.key(20);
    k439.path(a0);
    k439.path(a1);
    k439.space(rt, b0);
    k439.space(rt, b1);
    if let Some(v) = rt.look(&k439) {
        return v;
    }
    rt.enter();
    let s442 = zp::res(b0, &i.l[0]);
    let p447 = zp::cat_path(a0, &i.k[2]);
    let s441 = {
      let mut acc445 = zp::Acc::new();
      for (h443, t444) in zp::groups(&s442) {
        rt.tick();
        let s448 = r10(rt, i, &p447, a1, &t444, b1);
        acc445.add(s448);
      }
      acc445.done()
    };
    let s450 = zp::raf(b0, &i.l[0]);
    let s449 = {
      let mut acc453 = zp::Acc::new();
      for (h451, t452) in zp::groups(&s450) {
        rt.tick();
        let hp455 = [h451];
        let p456 = zp::cat_path(a0, &hp455);
        let s457 = r28(rt, i, &p456, a1, &t452, b1);
        acc453.add(s457);
      }
      acc453.done()
    };
    let s458 = zp::union(&s441, &s449);
    let res440 = s458;
    rt.leave();
    rt.keep(k439, &res440);
    res440
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k459 = rt.key(21);
    k459.path(a0);
    k459.space(rt, b0);
    k459.space(rt, b1);
    if let Some(v) = rt.look(&k459) {
        return v;
    }
    rt.enter();
    let s462 = zp::res(b0, &i.l[0]);
    let p467 = zp::cat_path(a0, &i.k[2]);
    let s461 = {
      let mut acc465 = zp::Acc::new();
      for (h463, t464) in zp::groups(&s462) {
        rt.tick();
        let s468 = r3(rt, i, &p467, &t464, b1);
        acc465.add(s468);
      }
      acc465.done()
    };
    let s470 = zp::raf(b0, &i.l[0]);
    let s469 = {
      let mut acc473 = zp::Acc::new();
      for (h471, t472) in zp::groups(&s470) {
        rt.tick();
        let hp475 = [h471];
        let p476 = zp::cat_path(a0, &hp475);
        let s477 = r29(rt, i, &p476, &t472, b1);
        acc473.add(s477);
      }
      acc473.done()
    };
    let s478 = zp::union(&s461, &s469);
    let res460 = s478;
    rt.leave();
    rt.keep(k459, &res460);
    res460
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k479 = rt.key(22);
    k479.path(a0);
    k479.path(a1);
    k479.space(rt, b0);
    if let Some(v) = rt.look(&k479) {
        return v;
    }
    rt.enter();
    let s482 = zp::res(b0, &i.l[0]);
    let s481 = {
      let mut acc485 = zp::Acc::new();
      for (h483, t484) in zp::groups(&s482) {
        rt.tick();
        let s487 = r14(rt, i, a0, a1, &t484);
        acc485.add(s487);
      }
      acc485.done()
    };
    let s489 = zp::raf(b0, &i.l[0]);
    let s488 = {
      let mut acc492 = zp::Acc::new();
      for (h490, t491) in zp::groups(&s489) {
        rt.tick();
        let s494 = r30(rt, i, a0, a1, &t491);
        acc492.add(s494);
      }
      acc492.done()
    };
    let s495 = zp::union(&s481, &s488);
    let res480 = s495;
    rt.leave();
    rt.keep(k479, &res480);
    res480
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k496 = rt.key(23);
    k496.path(a0);
    k496.path(a1);
    k496.space(rt, b0);
    k496.space(rt, b1);
    if let Some(v) = rt.look(&k496) {
        return v;
    }
    rt.enter();
    let s499 = zp::res(b0, &i.l[0]);
    let p504 = zp::cat_path(a0, &i.k[2]);
    let s498 = {
      let mut acc502 = zp::Acc::new();
      for (h500, t501) in zp::groups(&s499) {
        rt.tick();
        let s505 = r5(rt, i, &p504, a1, &t501, b1);
        acc502.add(s505);
      }
      acc502.done()
    };
    let s507 = zp::raf(b0, &i.l[0]);
    let s506 = {
      let mut acc510 = zp::Acc::new();
      for (h508, t509) in zp::groups(&s507) {
        rt.tick();
        let hp512 = [h508];
        let p513 = zp::cat_path(a0, &hp512);
        let s514 = r31(rt, i, &p513, a1, &t509, b1);
        acc510.add(s514);
      }
      acc510.done()
    };
    let s515 = zp::union(&s498, &s506);
    let res497 = s515;
    rt.leave();
    rt.keep(k496, &res497);
    res497
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k516 = rt.key(24);
    k516.path(a0);
    k516.space(rt, b0);
    k516.space(rt, b1);
    if let Some(v) = rt.look(&k516) {
        return v;
    }
    rt.enter();
    let s519 = zp::res(b0, &i.l[0]);
    let p524 = zp::cat_path(a0, &i.k[2]);
    let s518 = {
      let mut acc522 = zp::Acc::new();
      for (h520, t521) in zp::groups(&s519) {
        rt.tick();
        let s525 = r0(rt, i, &p524, &t521, b1);
        acc522.add(s525);
      }
      acc522.done()
    };
    let res517 = s518;
    rt.leave();
    rt.keep(k516, &res517);
    res517
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k526 = rt.key(25);
    k526.path(a0);
    k526.path(a1);
    k526.space(rt, b0);
    if let Some(v) = rt.look(&k526) {
        return v;
    }
    rt.enter();
    let s528 = r13(rt, i, a1, a0);
    let res527 = s528;
    rt.leave();
    rt.keep(k526, &res527);
    res527
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k529 = rt.key(26);
    k529.path(a0);
    k529.path(a1);
    k529.space(rt, b0);
    if let Some(v) = rt.look(&k529) {
        return v;
    }
    rt.enter();
    let s532 = zp::res(b0, &i.l[0]);
    let p537 = zp::cat_path(a0, &i.k[2]);
    let s531 = {
      let mut acc535 = zp::Acc::new();
      for (h533, t534) in zp::groups(&s532) {
        rt.tick();
        let s538 = r25(rt, i, &p537, a1, &t534);
        acc535.add(s538);
      }
      acc535.done()
    };
    let s540 = zp::raf(b0, &i.l[0]);
    let s539 = {
      let mut acc543 = zp::Acc::new();
      for (h541, t542) in zp::groups(&s540) {
        rt.tick();
        let hp545 = [h541];
        let p546 = zp::cat_path(a0, &hp545);
        let s547 = r32(rt, i, &p546, a1, &t542);
        acc543.add(s547);
      }
      acc543.done()
    };
    let s548 = zp::union(&s531, &s539);
    let res530 = s548;
    rt.leave();
    rt.keep(k529, &res530);
    res530
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k549 = rt.key(27);
    k549.path(a0);
    k549.space(rt, b0);
    if let Some(v) = rt.look(&k549) {
        return v;
    }
    rt.enter();
    let s552 = zp::res(b0, &i.l[0]);
    let p557 = zp::cat_path(a0, &i.k[2]);
    let s551 = {
      let mut acc555 = zp::Acc::new();
      for (h553, t554) in zp::groups(&s552) {
        rt.tick();
        let s558 = r8(rt, i, &p557, &t554);
        acc555.add(s558);
      }
      acc555.done()
    };
    let s560 = zp::raf(b0, &i.l[0]);
    let s559 = {
      let mut acc563 = zp::Acc::new();
      for (h561, t562) in zp::groups(&s560) {
        rt.tick();
        let hp565 = [h561];
        let p566 = zp::cat_path(a0, &hp565);
        let s567 = r33(rt, i, &p566, &t562);
        acc563.add(s567);
      }
      acc563.done()
    };
    let s568 = zp::union(&s551, &s559);
    let res550 = s568;
    rt.leave();
    rt.keep(k549, &res550);
    res550
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k569 = rt.key(28);
    k569.path(a0);
    k569.path(a1);
    k569.space(rt, b0);
    k569.space(rt, b1);
    if let Some(v) = rt.look(&k569) {
        return v;
    }
    rt.enter();
    let s572 = zp::res(b0, &i.l[0]);
    let p577 = zp::cat_path(a0, &i.k[2]);
    let s571 = {
      let mut acc575 = zp::Acc::new();
      for (h573, t574) in zp::groups(&s572) {
        rt.tick();
        let s578 = r10(rt, i, &p577, a1, &t574, b1);
        acc575.add(s578);
      }
      acc575.done()
    };
    let s580 = zp::raf(b0, &i.l[0]);
    let s579 = {
      let mut acc583 = zp::Acc::new();
      for (h581, t582) in zp::groups(&s580) {
        rt.tick();
        let hp585 = [h581];
        let p586 = zp::cat_path(a0, &hp585);
        let s587 = r34(rt, i, &p586, a1, &t582, b1);
        acc583.add(s587);
      }
      acc583.done()
    };
    let s588 = zp::union(&s571, &s579);
    let res570 = s588;
    rt.leave();
    rt.keep(k569, &res570);
    res570
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k589 = rt.key(29);
    k589.path(a0);
    k589.space(rt, b0);
    k589.space(rt, b1);
    if let Some(v) = rt.look(&k589) {
        return v;
    }
    rt.enter();
    let s592 = zp::res(b0, &i.l[0]);
    let p597 = zp::cat_path(a0, &i.k[2]);
    let s591 = {
      let mut acc595 = zp::Acc::new();
      for (h593, t594) in zp::groups(&s592) {
        rt.tick();
        let s598 = r3(rt, i, &p597, &t594, b1);
        acc595.add(s598);
      }
      acc595.done()
    };
    let res590 = s591;
    rt.leave();
    rt.keep(k589, &res590);
    res590
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k599 = rt.key(30);
    k599.path(a0);
    k599.path(a1);
    k599.space(rt, b0);
    if let Some(v) = rt.look(&k599) {
        return v;
    }
    rt.enter();
    let s602 = zp::res(b0, &i.l[0]);
    let s601 = {
      let mut acc605 = zp::Acc::new();
      for (h603, t604) in zp::groups(&s602) {
        rt.tick();
        let s607 = r14(rt, i, a0, a1, &t604);
        acc605.add(s607);
      }
      acc605.done()
    };
    let s609 = zp::raf(b0, &i.l[0]);
    let s608 = {
      let mut acc612 = zp::Acc::new();
      for (h610, t611) in zp::groups(&s609) {
        rt.tick();
        let s614 = r35(rt, i, a0, a1, &t611);
        acc612.add(s614);
      }
      acc612.done()
    };
    let s615 = zp::union(&s601, &s608);
    let res600 = s615;
    rt.leave();
    rt.keep(k599, &res600);
    res600
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k616 = rt.key(31);
    k616.path(a0);
    k616.path(a1);
    k616.space(rt, b0);
    k616.space(rt, b1);
    if let Some(v) = rt.look(&k616) {
        return v;
    }
    rt.enter();
    let s619 = zp::res(b0, &i.l[0]);
    let p624 = zp::cat_path(a0, &i.k[2]);
    let s618 = {
      let mut acc622 = zp::Acc::new();
      for (h620, t621) in zp::groups(&s619) {
        rt.tick();
        let s625 = r5(rt, i, &p624, a1, &t621, b1);
        acc622.add(s625);
      }
      acc622.done()
    };
    let res617 = s618;
    rt.leave();
    rt.keep(k616, &res617);
    res617
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k626 = rt.key(32);
    k626.path(a0);
    k626.path(a1);
    k626.space(rt, b0);
    if let Some(v) = rt.look(&k626) {
        return v;
    }
    rt.enter();
    let s629 = zp::res(b0, &i.l[0]);
    let p634 = zp::cat_path(a0, &i.k[2]);
    let s628 = {
      let mut acc632 = zp::Acc::new();
      for (h630, t631) in zp::groups(&s629) {
        rt.tick();
        let s635 = r25(rt, i, &p634, a1, &t631);
        acc632.add(s635);
      }
      acc632.done()
    };
    let s637 = zp::raf(b0, &i.l[0]);
    let s636 = {
      let mut acc640 = zp::Acc::new();
      for (h638, t639) in zp::groups(&s637) {
        rt.tick();
        let hp642 = [h638];
        let p643 = zp::cat_path(a0, &hp642);
        let s644 = r36(rt, i, &p643, a1, &t639);
        acc640.add(s644);
      }
      acc640.done()
    };
    let s645 = zp::union(&s628, &s636);
    let res627 = s645;
    rt.leave();
    rt.keep(k626, &res627);
    res627
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k646 = rt.key(33);
    k646.path(a0);
    k646.space(rt, b0);
    if let Some(v) = rt.look(&k646) {
        return v;
    }
    rt.enter();
    let s649 = zp::res(b0, &i.l[0]);
    let p654 = zp::cat_path(a0, &i.k[2]);
    let s648 = {
      let mut acc652 = zp::Acc::new();
      for (h650, t651) in zp::groups(&s649) {
        rt.tick();
        let s655 = r8(rt, i, &p654, &t651);
        acc652.add(s655);
      }
      acc652.done()
    };
    let res647 = s648;
    rt.leave();
    rt.keep(k646, &res647);
    res647
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k656 = rt.key(34);
    k656.path(a0);
    k656.path(a1);
    k656.space(rt, b0);
    k656.space(rt, b1);
    if let Some(v) = rt.look(&k656) {
        return v;
    }
    rt.enter();
    let s659 = zp::res(b0, &i.l[0]);
    let p664 = zp::cat_path(a0, &i.k[2]);
    let s658 = {
      let mut acc662 = zp::Acc::new();
      for (h660, t661) in zp::groups(&s659) {
        rt.tick();
        let s665 = r10(rt, i, &p664, a1, &t661, b1);
        acc662.add(s665);
      }
      acc662.done()
    };
    let res657 = s658;
    rt.leave();
    rt.keep(k656, &res657);
    res657
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k666 = rt.key(35);
    k666.path(a0);
    k666.path(a1);
    k666.space(rt, b0);
    if let Some(v) = rt.look(&k666) {
        return v;
    }
    rt.enter();
    let s669 = zp::res(b0, &i.l[0]);
    let s668 = {
      let mut acc672 = zp::Acc::new();
      for (h670, t671) in zp::groups(&s669) {
        rt.tick();
        let s674 = r14(rt, i, a0, a1, &t671);
        acc672.add(s674);
      }
      acc672.done()
    };
    let res667 = s668;
    rt.leave();
    rt.keep(k666, &res667);
    res667
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k675 = rt.key(36);
    k675.path(a0);
    k675.path(a1);
    k675.space(rt, b0);
    if let Some(v) = rt.look(&k675) {
        return v;
    }
    rt.enter();
    let s678 = zp::res(b0, &i.l[0]);
    let p683 = zp::cat_path(a0, &i.k[2]);
    let s677 = {
      let mut acc681 = zp::Acc::new();
      for (h679, t680) in zp::groups(&s678) {
        rt.tick();
        let s684 = r25(rt, i, &p683, a1, &t680);
        acc681.add(s684);
      }
      acc681.done()
    };
    let s686 = zp::raf(b0, &i.l[0]);
    let s685 = {
      let mut acc689 = zp::Acc::new();
      for (h687, t688) in zp::groups(&s686) {
        rt.tick();
        let hp691 = [h687];
        let p692 = zp::cat_path(a0, &hp691);
        let s693 = r37(rt, i, &p692, a1, &t688);
        acc689.add(s693);
      }
      acc689.done()
    };
    let s694 = zp::union(&s677, &s685);
    let res676 = s694;
    rt.leave();
    rt.keep(k675, &res676);
    res676
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k695 = rt.key(37);
    k695.path(a0);
    k695.path(a1);
    k695.space(rt, b0);
    if let Some(v) = rt.look(&k695) {
        return v;
    }
    rt.enter();
    let s698 = zp::res(b0, &i.l[0]);
    let p703 = zp::cat_path(a0, &i.k[2]);
    let s697 = {
      let mut acc701 = zp::Acc::new();
      for (h699, t700) in zp::groups(&s698) {
        rt.tick();
        let s704 = r25(rt, i, &p703, a1, &t700);
        acc701.add(s704);
      }
      acc701.done()
    };
    let res696 = s697;
    rt.leave();
    rt.keep(k695, &res696);
    res696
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
    let s11 = zp::raf(&s2, &i.l[0]);
    let s10 = {
      let mut acc14 = zp::Acc::new();
      for (h12, t13) in zp::groups(&s11) {
        rt.tick();
        let hp16 = [h12];
        let p17 = zp::cat_path(&i.k[1], &hp16);
        let s18 = r1(rt, i, &p17, &t13, &i.m[0]);
        acc14.add(s18);
      }
      acc14.done()
    };
    let s20 = r2(rt, i, &i.k[1], &s2);
    let s21 = zp::res(&s20, &i.l[0]);
    let s19 = {
      let mut acc24 = zp::Acc::new();
      for (h22, t23) in zp::groups(&s21) {
        rt.tick();
        let s26 = r3(rt, i, &p8, &t23, &i.m[0]);
        acc24.add(s26);
      }
      acc24.done()
    };
    let s28 = zp::raf(&s20, &i.l[0]);
    let s27 = {
      let mut acc31 = zp::Acc::new();
      for (h29, t30) in zp::groups(&s28) {
        rt.tick();
        let hp33 = [h29];
        let p34 = zp::cat_path(&i.k[1], &hp33);
        let s35 = r4(rt, i, &p34, &t30, &i.m[0]);
        acc31.add(s35);
      }
      acc31.done()
    };
    let s36 = zp::union_all(&[&s1, &s10, &s19, &s27]);
    let s37 = zp::wrap(&s36, &i.k[0]);
    s37
}
// inputs: K 3, L 4, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "9b7d6cb5350ec9e4dc9a", run: p0::run, consts: 3, lits: 4, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
