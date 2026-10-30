// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key f9902128b1a72ff64070
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0"
//   K[2] = "1"
//   K[3] = "0.0.0.0.1.1"
//   K[4] = "1.0.1.1"
//   K[5] = "1.0.0.0.1.1"
//   K[6] = "1.0.0.1.1"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k19 = rt.key(1);
    k19.path(a0);
    k19.space(rt, b0);
    k19.space(rt, b1);
    if let Some(v) = rt.look(&k19) {
        return v;
    }
    rt.enter();
    let s22 = zp::res(b0, &i.l[0]);
    let p27 = zp::cat_path(a0, &i.k[1]);
    let s21 = {
      let mut acc25 = zp::Acc::new();
      for (h23, t24) in zp::groups(&s22) {
        rt.tick();
        let s28 = r2(rt, i, &p27, &t24, b1);
        acc25.add(s28);
      }
      acc25.done()
    };
    let s30 = zp::res(b0, &i.l[1]);
    let p35 = zp::cat_path(a0, &i.k[2]);
    let s29 = {
      let mut acc33 = zp::Acc::new();
      for (h31, t32) in zp::groups(&s30) {
        rt.tick();
        let s36 = r3(rt, i, &p35, &t32, b1);
        acc33.add(s36);
      }
      acc33.done()
    };
    let s37 = zp::union(&s21, &s29);
    let res20 = s37;
    rt.leave();
    rt.keep(k19, &res20);
    res20
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k38 = rt.key(2);
    k38.path(a0);
    k38.space(rt, b0);
    k38.space(rt, b1);
    if let Some(v) = rt.look(&k38) {
        return v;
    }
    rt.enter();
    let s41 = zp::res(b0, &i.l[0]);
    let p46 = zp::cat_path(a0, &i.k[1]);
    let s40 = {
      let mut acc44 = zp::Acc::new();
      for (h42, t43) in zp::groups(&s41) {
        rt.tick();
        let s47 = r2(rt, i, &p46, &t43, b1);
        acc44.add(s47);
      }
      acc44.done()
    };
    let s49 = zp::res(b0, &i.l[1]);
    let p54 = zp::cat_path(a0, &i.k[2]);
    let s48 = {
      let mut acc52 = zp::Acc::new();
      for (h50, t51) in zp::groups(&s49) {
        rt.tick();
        let s55 = r4(rt, i, &p54, &t51, b1);
        acc52.add(s55);
      }
      acc52.done()
    };
    let s56 = zp::union(&s40, &s48);
    let res39 = s56;
    rt.leave();
    rt.keep(k38, &res39);
    res39
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k57 = rt.key(3);
    k57.path(a0);
    k57.space(rt, b0);
    k57.space(rt, b1);
    if let Some(v) = rt.look(&k57) {
        return v;
    }
    rt.enter();
    let s60 = zp::res(b0, &i.l[0]);
    let p65 = zp::cat_path(a0, &i.k[1]);
    let s59 = {
      let mut acc63 = zp::Acc::new();
      for (h61, t62) in zp::groups(&s60) {
        rt.tick();
        let s66 = r5(rt, i, &p65, &t62, b1);
        acc63.add(s66);
      }
      acc63.done()
    };
    let s68 = zp::res(b0, &i.l[1]);
    let p73 = zp::cat_path(a0, &i.k[2]);
    let s67 = {
      let mut acc71 = zp::Acc::new();
      for (h69, t70) in zp::groups(&s68) {
        rt.tick();
        let s74 = r6(rt, i, &p73, &t70, b1);
        acc71.add(s74);
      }
      acc71.done()
    };
    let s75 = zp::union(&s59, &s67);
    let res58 = s75;
    rt.leave();
    rt.keep(k57, &res58);
    res58
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k76 = rt.key(4);
    k76.path(a0);
    k76.space(rt, b0);
    k76.space(rt, b1);
    if let Some(v) = rt.look(&k76) {
        return v;
    }
    rt.enter();
    let s79 = zp::res(b0, &i.l[0]);
    let p84 = zp::cat_path(a0, &i.k[1]);
    let s78 = {
      let mut acc82 = zp::Acc::new();
      for (h80, t81) in zp::groups(&s79) {
        rt.tick();
        let s85 = r5(rt, i, &p84, &t81, b1);
        acc82.add(s85);
      }
      acc82.done()
    };
    let s87 = zp::res(b0, &i.l[1]);
    let p92 = zp::cat_path(a0, &i.k[2]);
    let s86 = {
      let mut acc90 = zp::Acc::new();
      for (h88, t89) in zp::groups(&s87) {
        rt.tick();
        let s93 = r4(rt, i, &p92, &t89, b1);
        acc90.add(s93);
      }
      acc90.done()
    };
    let s94 = zp::union(&s78, &s86);
    let res77 = s94;
    rt.leave();
    rt.keep(k76, &res77);
    res77
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k95 = rt.key(5);
    k95.path(a0);
    k95.space(rt, b0);
    k95.space(rt, b1);
    if let Some(v) = rt.look(&k95) {
        return v;
    }
    rt.enter();
    let s98 = zp::unwrap(b1, &i.k[4]);
    let s100 = zp::unwrap(b1, &i.k[5]);
    let p101 = zp::cat_path(&i.k[5], a0);
    let s102 = zp::unwrap(b1, &p101);
    let s103 = zp::res(&s100, &s102);
    let s104 = zp::res(&s103, &i.l[0]);
    let s99 = {
      let mut acc107 = zp::Acc::new();
      for (h105, t106) in zp::groups(&s104) {
        rt.tick();
        let s109 = r7(rt, i, &t106);
        acc107.add(s109);
      }
      acc107.done()
    };
    let s111 = zp::res(&s103, &i.l[1]);
    let s110 = {
      let mut acc114 = zp::Acc::new();
      for (h112, t113) in zp::groups(&s111) {
        rt.tick();
        let s116 = r8(rt, i, &t113);
        acc114.add(s116);
      }
      acc114.done()
    };
    let s117 = zp::union(&s99, &s110);
    let s118 = zp::res(&s98, &s117);
    let s119 = zp::res(&s118, &i.l[0]);
    let s97 = {
      let mut acc122 = zp::Acc::new();
      for (h120, t121) in zp::groups(&s119) {
        rt.tick();
        let s124 = r7(rt, i, &t121);
        acc122.add(s124);
      }
      acc122.done()
    };
    let s126 = zp::res(&s118, &i.l[1]);
    let s125 = {
      let mut acc129 = zp::Acc::new();
      for (h127, t128) in zp::groups(&s126) {
        rt.tick();
        let s131 = r8(rt, i, &t128);
        acc129.add(s131);
      }
      acc129.done()
    };
    let s132 = zp::union(&s97, &s125);
    let s133 = zp::sub(&s132, &s102);
    let s134 = zp::unwrap(b1, &i.k[6]);
    let s135 = zp::inter(&s133, &s134);
    let s136 = zp::wrap(&s135, a0);
    let res96 = s136;
    rt.leave();
    rt.keep(k95, &res96);
    res96
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k137 = rt.key(6);
    k137.path(a0);
    k137.space(rt, b0);
    k137.space(rt, b1);
    if let Some(v) = rt.look(&k137) {
        return v;
    }
    rt.enter();
    let s140 = zp::res(b0, &i.l[0]);
    let p145 = zp::cat_path(a0, &i.k[1]);
    let s139 = {
      let mut acc143 = zp::Acc::new();
      for (h141, t142) in zp::groups(&s140) {
        rt.tick();
        let s146 = r9(rt, i, &p145, &t142, b1);
        acc143.add(s146);
      }
      acc143.done()
    };
    let s148 = zp::res(b0, &i.l[1]);
    let p153 = zp::cat_path(a0, &i.k[2]);
    let s147 = {
      let mut acc151 = zp::Acc::new();
      for (h149, t150) in zp::groups(&s148) {
        rt.tick();
        let s154 = r10(rt, i, &p153, &t150, b1);
        acc151.add(s154);
      }
      acc151.done()
    };
    let s155 = zp::union(&s139, &s147);
    let res138 = s155;
    rt.leave();
    rt.keep(k137, &res138);
    res138
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k156 = rt.key(7);
    k156.path(a0);
    k156.space(rt, b0);
    k156.space(rt, b1);
    if let Some(v) = rt.look(&k156) {
        return v;
    }
    rt.enter();
    let s159 = zp::res(b0, &i.l[0]);
    let p164 = zp::cat_path(a0, &i.k[1]);
    let s158 = {
      let mut acc162 = zp::Acc::new();
      for (h160, t161) in zp::groups(&s159) {
        rt.tick();
        let s165 = r9(rt, i, &p164, &t161, b1);
        acc162.add(s165);
      }
      acc162.done()
    };
    let s167 = zp::res(b0, &i.l[1]);
    let p172 = zp::cat_path(a0, &i.k[2]);
    let s166 = {
      let mut acc170 = zp::Acc::new();
      for (h168, t169) in zp::groups(&s167) {
        rt.tick();
        let s173 = r4(rt, i, &p172, &t169, b1);
        acc170.add(s173);
      }
      acc170.done()
    };
    let s174 = zp::union(&s158, &s166);
    let res157 = s174;
    rt.leave();
    rt.keep(k156, &res157);
    res157
}

fn r7(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k175 = rt.key(8);
    k175.space(rt, b0);
    if let Some(v) = rt.look(&k175) {
        return v;
    }
    rt.enter();
    let s178 = zp::res(b0, &i.l[0]);
    let s177 = {
      let mut acc181 = zp::Acc::new();
      for (h179, t180) in zp::groups(&s178) {
        rt.tick();
        let s183 = r11(rt, i, &t180);
        acc181.add(s183);
      }
      acc181.done()
    };
    let s185 = zp::res(b0, &i.l[1]);
    let s184 = {
      let mut acc188 = zp::Acc::new();
      for (h186, t187) in zp::groups(&s185) {
        rt.tick();
        let s190 = r12(rt, i, &t187);
        acc188.add(s190);
      }
      acc188.done()
    };
    let s191 = zp::union(&s177, &s184);
    let res176 = s191;
    rt.leave();
    rt.keep(k175, &res176);
    res176
}

fn r8(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k192 = rt.key(9);
    k192.space(rt, b0);
    if let Some(v) = rt.look(&k192) {
        return v;
    }
    rt.enter();
    let s195 = zp::res(b0, &i.l[0]);
    let s194 = {
      let mut acc198 = zp::Acc::new();
      for (h196, t197) in zp::groups(&s195) {
        rt.tick();
        let s200 = r11(rt, i, &t197);
        acc198.add(s200);
      }
      acc198.done()
    };
    let s202 = zp::res(b0, &i.l[1]);
    let s201 = zp::tails_union(&s202);
    let s203 = zp::union(&s194, &s201);
    let res193 = s203;
    rt.leave();
    rt.keep(k192, &res193);
    res193
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k204 = rt.key(10);
    k204.path(a0);
    k204.space(rt, b0);
    k204.space(rt, b1);
    if let Some(v) = rt.look(&k204) {
        return v;
    }
    rt.enter();
    let s207 = zp::res(b0, &i.l[0]);
    let p212 = zp::cat_path(a0, &i.k[1]);
    let s206 = {
      let mut acc210 = zp::Acc::new();
      for (h208, t209) in zp::groups(&s207) {
        rt.tick();
        let s213 = r13(rt, i, &p212, &t209, b1);
        acc210.add(s213);
      }
      acc210.done()
    };
    let s215 = zp::res(b0, &i.l[1]);
    let p220 = zp::cat_path(a0, &i.k[2]);
    let s214 = {
      let mut acc218 = zp::Acc::new();
      for (h216, t217) in zp::groups(&s215) {
        rt.tick();
        let s221 = r14(rt, i, &p220, &t217, b1);
        acc218.add(s221);
      }
      acc218.done()
    };
    let s222 = zp::union(&s206, &s214);
    let res205 = s222;
    rt.leave();
    rt.keep(k204, &res205);
    res205
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k223 = rt.key(11);
    k223.path(a0);
    k223.space(rt, b0);
    k223.space(rt, b1);
    if let Some(v) = rt.look(&k223) {
        return v;
    }
    rt.enter();
    let s226 = zp::res(b0, &i.l[0]);
    let p231 = zp::cat_path(a0, &i.k[1]);
    let s225 = {
      let mut acc229 = zp::Acc::new();
      for (h227, t228) in zp::groups(&s226) {
        rt.tick();
        let s232 = r13(rt, i, &p231, &t228, b1);
        acc229.add(s232);
      }
      acc229.done()
    };
    let s234 = zp::res(b0, &i.l[1]);
    let p239 = zp::cat_path(a0, &i.k[2]);
    let s233 = {
      let mut acc237 = zp::Acc::new();
      for (h235, t236) in zp::groups(&s234) {
        rt.tick();
        let s240 = r4(rt, i, &p239, &t236, b1);
        acc237.add(s240);
      }
      acc237.done()
    };
    let s241 = zp::union(&s225, &s233);
    let res224 = s241;
    rt.leave();
    rt.keep(k223, &res224);
    res224
}

fn r11(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k242 = rt.key(12);
    k242.space(rt, b0);
    if let Some(v) = rt.look(&k242) {
        return v;
    }
    rt.enter();
    let s245 = zp::res(b0, &i.l[0]);
    let s244 = {
      let mut acc248 = zp::Acc::new();
      for (h246, t247) in zp::groups(&s245) {
        rt.tick();
        let s250 = r15(rt, i, &t247);
        acc248.add(s250);
      }
      acc248.done()
    };
    let s252 = zp::res(b0, &i.l[1]);
    let s251 = {
      let mut acc255 = zp::Acc::new();
      for (h253, t254) in zp::groups(&s252) {
        rt.tick();
        let s257 = r16(rt, i, &t254);
        acc255.add(s257);
      }
      acc255.done()
    };
    let s258 = zp::union(&s244, &s251);
    let res243 = s258;
    rt.leave();
    rt.keep(k242, &res243);
    res243
}

fn r12(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k259 = rt.key(13);
    k259.space(rt, b0);
    if let Some(v) = rt.look(&k259) {
        return v;
    }
    rt.enter();
    let s262 = zp::res(b0, &i.l[0]);
    let s261 = {
      let mut acc265 = zp::Acc::new();
      for (h263, t264) in zp::groups(&s262) {
        rt.tick();
        let s267 = r15(rt, i, &t264);
        acc265.add(s267);
      }
      acc265.done()
    };
    let s269 = zp::res(b0, &i.l[1]);
    let s268 = zp::tails_union(&s269);
    let s270 = zp::union(&s261, &s268);
    let res260 = s270;
    rt.leave();
    rt.keep(k259, &res260);
    res260
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k271 = rt.key(14);
    k271.path(a0);
    k271.space(rt, b0);
    k271.space(rt, b1);
    if let Some(v) = rt.look(&k271) {
        return v;
    }
    rt.enter();
    let s274 = zp::res(b0, &i.l[1]);
    let p279 = zp::cat_path(a0, &i.k[2]);
    let s273 = {
      let mut acc277 = zp::Acc::new();
      for (h275, t276) in zp::groups(&s274) {
        rt.tick();
        let s280 = r17(rt, i, &p279, &t276, b1);
        acc277.add(s280);
      }
      acc277.done()
    };
    let res272 = s273;
    rt.leave();
    rt.keep(k271, &res272);
    res272
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k281 = rt.key(15);
    k281.path(a0);
    k281.space(rt, b0);
    k281.space(rt, b1);
    if let Some(v) = rt.look(&k281) {
        return v;
    }
    rt.enter();
    let s284 = zp::res(b0, &i.l[1]);
    let p289 = zp::cat_path(a0, &i.k[2]);
    let s283 = {
      let mut acc287 = zp::Acc::new();
      for (h285, t286) in zp::groups(&s284) {
        rt.tick();
        let s290 = r4(rt, i, &p289, &t286, b1);
        acc287.add(s290);
      }
      acc287.done()
    };
    let res282 = s283;
    rt.leave();
    rt.keep(k281, &res282);
    res282
}

fn r15(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k291 = rt.key(16);
    k291.space(rt, b0);
    if let Some(v) = rt.look(&k291) {
        return v;
    }
    rt.enter();
    let s294 = zp::res(b0, &i.l[0]);
    let s293 = {
      let mut acc297 = zp::Acc::new();
      for (h295, t296) in zp::groups(&s294) {
        rt.tick();
        let s299 = r18(rt, i, &t296);
        acc297.add(s299);
      }
      acc297.done()
    };
    let s301 = zp::res(b0, &i.l[1]);
    let s300 = {
      let mut acc304 = zp::Acc::new();
      for (h302, t303) in zp::groups(&s301) {
        rt.tick();
        let s306 = r19(rt, i, &t303);
        acc304.add(s306);
      }
      acc304.done()
    };
    let s307 = zp::union(&s293, &s300);
    let res292 = s307;
    rt.leave();
    rt.keep(k291, &res292);
    res292
}

fn r16(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k308 = rt.key(17);
    k308.space(rt, b0);
    if let Some(v) = rt.look(&k308) {
        return v;
    }
    rt.enter();
    let s311 = zp::res(b0, &i.l[0]);
    let s310 = {
      let mut acc314 = zp::Acc::new();
      for (h312, t313) in zp::groups(&s311) {
        rt.tick();
        let s316 = r18(rt, i, &t313);
        acc314.add(s316);
      }
      acc314.done()
    };
    let s318 = zp::res(b0, &i.l[1]);
    let s317 = zp::tails_union(&s318);
    let s319 = zp::union(&s310, &s317);
    let res309 = s319;
    rt.leave();
    rt.keep(k308, &res309);
    res309
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k320 = rt.key(18);
    k320.path(a0);
    k320.space(rt, b0);
    k320.space(rt, b1);
    if let Some(v) = rt.look(&k320) {
        return v;
    }
    rt.enter();
    let s323 = zp::res(b0, &i.l[1]);
    let p328 = zp::cat_path(a0, &i.k[2]);
    let s322 = {
      let mut acc326 = zp::Acc::new();
      for (h324, t325) in zp::groups(&s323) {
        rt.tick();
        let s329 = r4(rt, i, &p328, &t325, b1);
        acc326.add(s329);
      }
      acc326.done()
    };
    let res321 = s322;
    rt.leave();
    rt.keep(k320, &res321);
    res321
}

fn r18(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k330 = rt.key(19);
    k330.space(rt, b0);
    if let Some(v) = rt.look(&k330) {
        return v;
    }
    rt.enter();
    let s333 = zp::res(b0, &i.l[0]);
    let s332 = {
      let mut acc336 = zp::Acc::new();
      for (h334, t335) in zp::groups(&s333) {
        rt.tick();
        let s338 = r20(rt, i, &t335);
        acc336.add(s338);
      }
      acc336.done()
    };
    let s340 = zp::res(b0, &i.l[1]);
    let s339 = {
      let mut acc343 = zp::Acc::new();
      for (h341, t342) in zp::groups(&s340) {
        rt.tick();
        let s345 = r21(rt, i, &t342);
        acc343.add(s345);
      }
      acc343.done()
    };
    let s346 = zp::union(&s332, &s339);
    let res331 = s346;
    rt.leave();
    rt.keep(k330, &res331);
    res331
}

fn r19(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k347 = rt.key(20);
    k347.space(rt, b0);
    if let Some(v) = rt.look(&k347) {
        return v;
    }
    rt.enter();
    let s350 = zp::res(b0, &i.l[0]);
    let s349 = {
      let mut acc353 = zp::Acc::new();
      for (h351, t352) in zp::groups(&s350) {
        rt.tick();
        let s355 = r20(rt, i, &t352);
        acc353.add(s355);
      }
      acc353.done()
    };
    let s357 = zp::res(b0, &i.l[1]);
    let s356 = zp::tails_union(&s357);
    let s358 = zp::union(&s349, &s356);
    let res348 = s358;
    rt.leave();
    rt.keep(k347, &res348);
    res348
}

fn r20(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k359 = rt.key(21);
    k359.space(rt, b0);
    if let Some(v) = rt.look(&k359) {
        return v;
    }
    rt.enter();
    let s362 = zp::res(b0, &i.l[1]);
    let s361 = {
      let mut acc365 = zp::Acc::new();
      for (h363, t364) in zp::groups(&s362) {
        rt.tick();
        let s367 = r22(rt, i, &t364);
        acc365.add(s367);
      }
      acc365.done()
    };
    let res360 = s361;
    rt.leave();
    rt.keep(k359, &res360);
    res360
}

fn r21(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k368 = rt.key(22);
    k368.space(rt, b0);
    if let Some(v) = rt.look(&k368) {
        return v;
    }
    rt.enter();
    let s371 = zp::res(b0, &i.l[1]);
    let s370 = zp::tails_union(&s371);
    let res369 = s370;
    rt.leave();
    rt.keep(k368, &res369);
    res369
}

fn r22(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k372 = rt.key(23);
    k372.space(rt, b0);
    if let Some(v) = rt.look(&k372) {
        return v;
    }
    rt.enter();
    let s375 = zp::res(b0, &i.l[1]);
    let s374 = zp::tails_union(&s375);
    let res373 = s374;
    rt.leave();
    rt.keep(k372, &res373);
    res373
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s2 = zp::res(&i.m[0], &i.l[0]);
    let p7 = zp::cat_path(&i.k[0], &i.k[1]);
    let s1 = {
      let mut acc5 = zp::Acc::new();
      for (h3, t4) in zp::groups(&s2) {
        rt.tick();
        let s8 = r0(rt, i, &p7, &t4, &i.m[1]);
        acc5.add(s8);
      }
      acc5.done()
    };
    let s10 = zp::res(&i.m[0], &i.l[1]);
    let p15 = zp::cat_path(&i.k[0], &i.k[2]);
    let s9 = {
      let mut acc13 = zp::Acc::new();
      for (h11, t12) in zp::groups(&s10) {
        rt.tick();
        let s16 = r1(rt, i, &p15, &t12, &i.m[1]);
        acc13.add(s16);
      }
      acc13.done()
    };
    let s17 = zp::union(&s1, &s9);
    let s18 = zp::wrap(&s17, &i.k[3]);
    s18
}
// inputs: K 7, L 2, R 0, M 2
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f9902128b1a72ff64070", run: p0::run, consts: 7, lits: 2, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
