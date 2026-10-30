// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 7dbd49cc9565bdf33f49
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00"
//   K[2] = "63.30.00.63.32.00"
//   K[3] = "63.30.00.63.31.00"
//   K[4] = "63.31.00.63.33.00"
//   K[5] = "63.31.00.63.30.00"
//   K[6] = "63.32.00.63.30.00"
//   K[7] = "63.32.00.63.33.00"
//   K[8] = "63.33.00.63.31.00"
//   K[9] = "63.33.00.63.32.00"
//   K[10] = "63.31.00"
//   K[11] = "63.32.00"
//   K[12] = "63.33.00"
//   K[13] = "63.30.00"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 1 paths
//   L[3] = a literal, 1 paths
//   L[4] = a literal, 1 paths
//   L[5] = a literal, 1 paths
//   L[6] = a literal, 2 paths
//   L[7] = a literal, 2 paths
//   L[8] = a literal, 2 paths
//   L[9] = a literal, 2 paths
//   L[10] = a literal, 4 paths
//   L[11] = a literal, 1 paths
//   L[12] = a literal, 1 paths
//   L[13] = a literal, 1 paths
//   L[14] = a literal, 1 paths
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6 = rt.key(1);
    k6.path(a0);
    k6.space(rt, b0);
    if let Some(v) = rt.look(&k6) {
        return v;
    }
    rt.enter();
    let s9 = zp::res(b0, &i.l[1]);
    let p14 = zp::cat_path(a0, &i.k[1]);
    let s8 = {
      let mut acc12 = zp::Acc::new();
      for (h10, t11) in zp::groups(&s9) {
        rt.tick();
        let s15 = r1(rt, i, &p14, &t11);
        acc12.add(s15);
      }
      acc12.done()
    };
    let s17 = zp::raf(b0, &i.l[1]);
    let s16 = {
      let mut acc20 = zp::Acc::new();
      for (h18, t19) in zp::groups(&s17) {
        rt.tick();
        let hp22 = [h18];
        let p23 = zp::cat_path(a0, &hp22);
        let s24 = r2(rt, i, &p23, &t19);
        acc20.add(s24);
      }
      acc20.done()
    };
    let s25 = zp::union(&s8, &s16);
    let res7 = s25;
    rt.leave();
    rt.keep(k6, &res7);
    res7
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k26 = rt.key(2);
    k26.path(a0);
    k26.space(rt, b0);
    if let Some(v) = rt.look(&k26) {
        return v;
    }
    rt.enter();
    let s29 = zp::res(b0, &i.l[1]);
    let p34 = zp::cat_path(&i.k[0], &i.k[1]);
    let s28 = {
      let mut acc32 = zp::Acc::new();
      for (h30, t31) in zp::groups(&s29) {
        rt.tick();
        let s35 = r3(rt, i, &p34, a0, &t31);
        acc32.add(s35);
      }
      acc32.done()
    };
    let s37 = zp::raf(b0, &i.l[1]);
    let s36 = {
      let mut acc40 = zp::Acc::new();
      for (h38, t39) in zp::groups(&s37) {
        rt.tick();
        let hp42 = [h38];
        let p43 = zp::cat_path(&i.k[0], &hp42);
        let s44 = r4(rt, i, &p43, a0, &t39);
        acc40.add(s44);
      }
      acc40.done()
    };
    let s45 = zp::union(&s28, &s36);
    let res27 = s45;
    rt.leave();
    rt.keep(k26, &res27);
    res27
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k46 = rt.key(3);
    k46.path(a0);
    k46.space(rt, b0);
    if let Some(v) = rt.look(&k46) {
        return v;
    }
    rt.enter();
    let s49 = zp::res(b0, &i.l[1]);
    let p54 = zp::cat_path(a0, &i.k[1]);
    let s48 = {
      let mut acc52 = zp::Acc::new();
      for (h50, t51) in zp::groups(&s49) {
        rt.tick();
        let s55 = r1(rt, i, &p54, &t51);
        acc52.add(s55);
      }
      acc52.done()
    };
    let s57 = zp::raf(b0, &i.l[1]);
    let s56 = {
      let mut acc60 = zp::Acc::new();
      for (h58, t59) in zp::groups(&s57) {
        rt.tick();
        let hp62 = [h58];
        let p63 = zp::cat_path(a0, &hp62);
        let s64 = r5(rt, i, &p63, &t59);
        acc60.add(s64);
      }
      acc60.done()
    };
    let s65 = zp::union(&s48, &s56);
    let res47 = s65;
    rt.leave();
    rt.keep(k46, &res47);
    res47
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k66 = rt.key(4);
    k66.path(a0);
    k66.path(a1);
    k66.space(rt, b0);
    if let Some(v) = rt.look(&k66) {
        return v;
    }
    rt.enter();
    let s69 = zp::res(b0, &i.l[1]);
    let p74 = zp::cat_path(&i.k[0], &i.k[1]);
    let s68 = {
      let mut acc72 = zp::Acc::new();
      for (h70, t71) in zp::groups(&s69) {
        rt.tick();
        let s75 = r6(rt, i, &p74, a0, a1, &t71);
        acc72.add(s75);
      }
      acc72.done()
    };
    let s77 = zp::raf(b0, &i.l[1]);
    let s76 = {
      let mut acc80 = zp::Acc::new();
      for (h78, t79) in zp::groups(&s77) {
        rt.tick();
        let hp82 = [h78];
        let p83 = zp::cat_path(&i.k[0], &hp82);
        let s84 = r7(rt, i, &p83, a0, a1, &t79);
        acc80.add(s84);
      }
      acc80.done()
    };
    let s85 = zp::union(&s68, &s76);
    let res67 = s85;
    rt.leave();
    rt.keep(k66, &res67);
    res67
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k86 = rt.key(5);
    k86.path(a0);
    k86.path(a1);
    k86.space(rt, b0);
    if let Some(v) = rt.look(&k86) {
        return v;
    }
    rt.enter();
    let s89 = zp::res(b0, &i.l[1]);
    let p94 = zp::cat_path(a0, &i.k[1]);
    let s88 = {
      let mut acc92 = zp::Acc::new();
      for (h90, t91) in zp::groups(&s89) {
        rt.tick();
        let s95 = r3(rt, i, &p94, a1, &t91);
        acc92.add(s95);
      }
      acc92.done()
    };
    let s97 = zp::raf(b0, &i.l[1]);
    let s96 = {
      let mut acc100 = zp::Acc::new();
      for (h98, t99) in zp::groups(&s97) {
        rt.tick();
        let hp102 = [h98];
        let p103 = zp::cat_path(a0, &hp102);
        let s104 = r8(rt, i, &p103, a1, &t99);
        acc100.add(s104);
      }
      acc100.done()
    };
    let s105 = zp::union(&s88, &s96);
    let res87 = s105;
    rt.leave();
    rt.keep(k86, &res87);
    res87
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k106 = rt.key(6);
    k106.path(a0);
    k106.space(rt, b0);
    if let Some(v) = rt.look(&k106) {
        return v;
    }
    rt.enter();
    let s109 = zp::res(b0, &i.l[1]);
    let p114 = zp::cat_path(a0, &i.k[1]);
    let s108 = {
      let mut acc112 = zp::Acc::new();
      for (h110, t111) in zp::groups(&s109) {
        rt.tick();
        let s115 = r1(rt, i, &p114, &t111);
        acc112.add(s115);
      }
      acc112.done()
    };
    let res107 = s108;
    rt.leave();
    rt.keep(k106, &res107);
    res107
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k116 = rt.key(7);
    k116.path(a0);
    k116.path(a1);
    k116.path(a2);
    k116.space(rt, b0);
    if let Some(v) = rt.look(&k116) {
        return v;
    }
    rt.enter();
    let s119 = zp::res(b0, &i.l[1]);
    let p124 = zp::cat_path(&i.k[0], &i.k[1]);
    let s118 = {
      let mut acc122 = zp::Acc::new();
      for (h120, t121) in zp::groups(&s119) {
        rt.tick();
        let s125 = r9(rt, i, &p124, a1, a0, a2, &t121);
        acc122.add(s125);
      }
      acc122.done()
    };
    let s127 = zp::raf(b0, &i.l[1]);
    let s126 = {
      let mut acc130 = zp::Acc::new();
      for (h128, t129) in zp::groups(&s127) {
        rt.tick();
        let hp132 = [h128];
        let p133 = zp::cat_path(&i.k[0], &hp132);
        let s134 = r10(rt, i, &p133, a1, a0, a2, &t129);
        acc130.add(s134);
      }
      acc130.done()
    };
    let s135 = zp::union(&s118, &s126);
    let res117 = s135;
    rt.leave();
    rt.keep(k116, &res117);
    res117
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k136 = rt.key(8);
    k136.path(a0);
    k136.path(a1);
    k136.path(a2);
    k136.space(rt, b0);
    if let Some(v) = rt.look(&k136) {
        return v;
    }
    rt.enter();
    let s139 = zp::res(b0, &i.l[1]);
    let p144 = zp::cat_path(a0, &i.k[1]);
    let s138 = {
      let mut acc142 = zp::Acc::new();
      for (h140, t141) in zp::groups(&s139) {
        rt.tick();
        let s145 = r6(rt, i, &p144, a1, a2, &t141);
        acc142.add(s145);
      }
      acc142.done()
    };
    let s147 = zp::raf(b0, &i.l[1]);
    let s146 = {
      let mut acc150 = zp::Acc::new();
      for (h148, t149) in zp::groups(&s147) {
        rt.tick();
        let hp152 = [h148];
        let p153 = zp::cat_path(a0, &hp152);
        let s154 = r11(rt, i, &p153, a1, a2, &t149);
        acc150.add(s154);
      }
      acc150.done()
    };
    let s155 = zp::union(&s138, &s146);
    let res137 = s155;
    rt.leave();
    rt.keep(k136, &res137);
    res137
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k156 = rt.key(9);
    k156.path(a0);
    k156.path(a1);
    k156.space(rt, b0);
    if let Some(v) = rt.look(&k156) {
        return v;
    }
    rt.enter();
    let s159 = zp::res(b0, &i.l[1]);
    let p164 = zp::cat_path(a0, &i.k[1]);
    let s158 = {
      let mut acc162 = zp::Acc::new();
      for (h160, t161) in zp::groups(&s159) {
        rt.tick();
        let s165 = r3(rt, i, &p164, a1, &t161);
        acc162.add(s165);
      }
      acc162.done()
    };
    let res157 = s158;
    rt.leave();
    rt.keep(k156, &res157);
    res157
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k166 = rt.key(10);
    k166.path(a0);
    k166.path(a1);
    k166.path(a2);
    k166.path(a3);
    k166.space(rt, b0);
    if let Some(v) = rt.look(&k166) {
        return v;
    }
    rt.enter();
    let s169 = zp::single(a3);
    let s170 = zp::inter(&s169, &i.l[2]);
    let s171 = r12(rt, i, &s170);
    let p172 = zp::cat_path(a1, a2);
    let p173 = zp::cat_path(&p172, a0);
    let s174 = zp::single(&p173);
    let s175 = r13(rt, i, &i.k[0], &s174);
    let s176 = zp::cat(&s171, &s175);
    let s177 = zp::inter(&s169, &i.l[3]);
    let s178 = r12(rt, i, &s177);
    let s179 = r14(rt, i, &i.k[0], &s174);
    let s180 = zp::cat(&s178, &s179);
    let s181 = zp::inter(&s169, &i.l[4]);
    let s182 = r12(rt, i, &s181);
    let s183 = r15(rt, i, &i.k[0], &s174);
    let s184 = zp::cat(&s182, &s183);
    let s185 = zp::inter(&s169, &i.l[5]);
    let s186 = r12(rt, i, &s185);
    let s187 = r16(rt, i, &i.k[0], &s174);
    let s188 = zp::cat(&s186, &s187);
    let s189 = zp::union_all(&[&s176, &s180, &s184, &s188]);
    let s190 = r17(rt, i, &i.k[0], a3, &s189);
    let s191 = zp::res(&s190, &i.l[1]);
    let p196 = zp::cat_path(&i.k[0], &i.k[1]);
    let s168 = {
      let mut acc194 = zp::Acc::new();
      for (h192, t193) in zp::groups(&s191) {
        rt.tick();
        let s197 = r18(rt, i, &p196, a3, &t193);
        acc194.add(s197);
      }
      acc194.done()
    };
    let s199 = zp::raf(&s190, &i.l[1]);
    let s198 = {
      let mut acc202 = zp::Acc::new();
      for (h200, t201) in zp::groups(&s199) {
        rt.tick();
        let hp204 = [h200];
        let p205 = zp::cat_path(&i.k[0], &hp204);
        let s206 = r19(rt, i, &p205, a3, &t201);
        acc202.add(s206);
      }
      acc202.done()
    };
    let s207 = zp::union(&s168, &s198);
    let res167 = s207;
    rt.leave();
    rt.keep(k166, &res167);
    res167
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k208 = rt.key(11);
    k208.path(a0);
    k208.path(a1);
    k208.path(a2);
    k208.path(a3);
    k208.space(rt, b0);
    if let Some(v) = rt.look(&k208) {
        return v;
    }
    rt.enter();
    let s211 = zp::res(b0, &i.l[1]);
    let p216 = zp::cat_path(a0, &i.k[1]);
    let s210 = {
      let mut acc214 = zp::Acc::new();
      for (h212, t213) in zp::groups(&s211) {
        rt.tick();
        let s217 = r9(rt, i, &p216, a1, a2, a3, &t213);
        acc214.add(s217);
      }
      acc214.done()
    };
    let s219 = zp::raf(b0, &i.l[1]);
    let s218 = {
      let mut acc222 = zp::Acc::new();
      for (h220, t221) in zp::groups(&s219) {
        rt.tick();
        let hp224 = [h220];
        let p225 = zp::cat_path(a0, &hp224);
        let s226 = r20(rt, i, &p225, a1, a2, a3, &t221);
        acc222.add(s226);
      }
      acc222.done()
    };
    let s227 = zp::union(&s210, &s218);
    let res209 = s227;
    rt.leave();
    rt.keep(k208, &res209);
    res209
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k228 = rt.key(12);
    k228.path(a0);
    k228.path(a1);
    k228.path(a2);
    k228.space(rt, b0);
    if let Some(v) = rt.look(&k228) {
        return v;
    }
    rt.enter();
    let s231 = zp::res(b0, &i.l[1]);
    let p236 = zp::cat_path(a0, &i.k[1]);
    let s230 = {
      let mut acc234 = zp::Acc::new();
      for (h232, t233) in zp::groups(&s231) {
        rt.tick();
        let s237 = r6(rt, i, &p236, a1, a2, &t233);
        acc234.add(s237);
      }
      acc234.done()
    };
    let res229 = s230;
    rt.leave();
    rt.keep(k228, &res229);
    res229
}

fn r12(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k238 = rt.key(13);
    k238.space(rt, b0);
    if let Some(v) = rt.look(&k238) {
        return v;
    }
    rt.enter();
    let s241 = zp::res(b0, &i.l[1]);
    let s240 = zp::tails_union(&s241);
    let s243 = zp::raf(b0, &i.l[1]);
    let s242 = {
      let mut acc246 = zp::Acc::new();
      for (h244, t245) in zp::groups(&s243) {
        rt.tick();
        let s248 = r21(rt, i, &t245);
        acc246.add(s248);
      }
      acc246.done()
    };
    let s249 = zp::union(&s240, &s242);
    let res239 = s249;
    rt.leave();
    rt.keep(k238, &res239);
    res239
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k250 = rt.key(14);
    k250.path(a0);
    k250.space(rt, b0);
    if let Some(v) = rt.look(&k250) {
        return v;
    }
    rt.enter();
    let s253 = zp::res(b0, &i.l[1]);
    let p258 = zp::cat_path(a0, &i.k[1]);
    let s252 = {
      let mut acc256 = zp::Acc::new();
      for (h254, t255) in zp::groups(&s253) {
        rt.tick();
        let s259 = r22(rt, i, &p258, &t255);
        acc256.add(s259);
      }
      acc256.done()
    };
    let s261 = zp::raf(b0, &i.l[1]);
    let s260 = {
      let mut acc264 = zp::Acc::new();
      for (h262, t263) in zp::groups(&s261) {
        rt.tick();
        let hp266 = [h262];
        let p267 = zp::cat_path(a0, &hp266);
        let s268 = r23(rt, i, &p267, &t263);
        acc264.add(s268);
      }
      acc264.done()
    };
    let s269 = zp::union(&s252, &s260);
    let res251 = s269;
    rt.leave();
    rt.keep(k250, &res251);
    res251
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k270 = rt.key(15);
    k270.path(a0);
    k270.space(rt, b0);
    if let Some(v) = rt.look(&k270) {
        return v;
    }
    rt.enter();
    let s273 = zp::res(b0, &i.l[1]);
    let p278 = zp::cat_path(a0, &i.k[1]);
    let s272 = {
      let mut acc276 = zp::Acc::new();
      for (h274, t275) in zp::groups(&s273) {
        rt.tick();
        let s279 = r24(rt, i, &p278, &t275);
        acc276.add(s279);
      }
      acc276.done()
    };
    let s281 = zp::raf(b0, &i.l[1]);
    let s280 = {
      let mut acc284 = zp::Acc::new();
      for (h282, t283) in zp::groups(&s281) {
        rt.tick();
        let hp286 = [h282];
        let p287 = zp::cat_path(a0, &hp286);
        let s288 = r25(rt, i, &p287, &t283);
        acc284.add(s288);
      }
      acc284.done()
    };
    let s289 = zp::union(&s272, &s280);
    let res271 = s289;
    rt.leave();
    rt.keep(k270, &res271);
    res271
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k290 = rt.key(16);
    k290.path(a0);
    k290.space(rt, b0);
    if let Some(v) = rt.look(&k290) {
        return v;
    }
    rt.enter();
    let s293 = zp::res(b0, &i.l[1]);
    let p298 = zp::cat_path(a0, &i.k[1]);
    let s292 = {
      let mut acc296 = zp::Acc::new();
      for (h294, t295) in zp::groups(&s293) {
        rt.tick();
        let s299 = r26(rt, i, &p298, &t295);
        acc296.add(s299);
      }
      acc296.done()
    };
    let s301 = zp::raf(b0, &i.l[1]);
    let s300 = {
      let mut acc304 = zp::Acc::new();
      for (h302, t303) in zp::groups(&s301) {
        rt.tick();
        let hp306 = [h302];
        let p307 = zp::cat_path(a0, &hp306);
        let s308 = r27(rt, i, &p307, &t303);
        acc304.add(s308);
      }
      acc304.done()
    };
    let s309 = zp::union(&s292, &s300);
    let res291 = s309;
    rt.leave();
    rt.keep(k290, &res291);
    res291
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k310 = rt.key(17);
    k310.path(a0);
    k310.space(rt, b0);
    if let Some(v) = rt.look(&k310) {
        return v;
    }
    rt.enter();
    let s313 = zp::res(b0, &i.l[1]);
    let p318 = zp::cat_path(a0, &i.k[1]);
    let s312 = {
      let mut acc316 = zp::Acc::new();
      for (h314, t315) in zp::groups(&s313) {
        rt.tick();
        let s319 = r28(rt, i, &p318, &t315);
        acc316.add(s319);
      }
      acc316.done()
    };
    let s321 = zp::raf(b0, &i.l[1]);
    let s320 = {
      let mut acc324 = zp::Acc::new();
      for (h322, t323) in zp::groups(&s321) {
        rt.tick();
        let hp326 = [h322];
        let p327 = zp::cat_path(a0, &hp326);
        let s328 = r29(rt, i, &p327, &t323);
        acc324.add(s328);
      }
      acc324.done()
    };
    let s329 = zp::union(&s312, &s320);
    let res311 = s329;
    rt.leave();
    rt.keep(k310, &res311);
    res311
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k330 = rt.key(18);
    k330.path(a0);
    k330.path(a1);
    k330.space(rt, b0);
    if let Some(v) = rt.look(&k330) {
        return v;
    }
    rt.enter();
    let s333 = zp::res(b0, &i.l[1]);
    let p338 = zp::cat_path(a0, &i.k[1]);
    let s332 = {
      let mut acc336 = zp::Acc::new();
      for (h334, t335) in zp::groups(&s333) {
        rt.tick();
        let s339 = r30(rt, i, &p338, a1, &t335);
        acc336.add(s339);
      }
      acc336.done()
    };
    let s341 = zp::raf(b0, &i.l[1]);
    let s340 = {
      let mut acc344 = zp::Acc::new();
      for (h342, t343) in zp::groups(&s341) {
        rt.tick();
        let hp346 = [h342];
        let p347 = zp::cat_path(a0, &hp346);
        let s348 = r31(rt, i, &p347, a1, &t343);
        acc344.add(s348);
      }
      acc344.done()
    };
    let s349 = zp::union(&s332, &s340);
    let res331 = s349;
    rt.leave();
    rt.keep(k330, &res331);
    res331
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k350 = rt.key(19);
    k350.path(a0);
    k350.path(a1);
    k350.space(rt, b0);
    if let Some(v) = rt.look(&k350) {
        return v;
    }
    rt.enter();
    let s353 = zp::wrap(&i.l[6], &i.k[2]);
    let s354 = zp::wrap(&i.l[7], &i.k[3]);
    let s355 = zp::wrap(&i.l[8], &i.k[4]);
    let s356 = zp::wrap(&i.l[7], &i.k[5]);
    let s357 = zp::wrap(&i.l[6], &i.k[6]);
    let s358 = zp::wrap(&i.l[9], &i.k[7]);
    let s359 = zp::wrap(&i.l[8], &i.k[8]);
    let s360 = zp::wrap(&i.l[9], &i.k[9]);
    let s361 = zp::union_all(&[&s353, &s354, &s355, &s356, &s357, &s358, &s359, &s360]);
    let s362 = r32(rt, i, &i.k[0], &s361);
    let p363 = zp::cat_path(a1, a0);
    let p364 = zp::cat_path(&p363, a1);
    let s365 = zp::unwrap(&s362, &p364);
    let s366 = zp::res(&s365, &i.l[1]);
    let p371 = zp::cat_path(&i.k[0], &i.k[1]);
    let s352 = {
      let mut acc369 = zp::Acc::new();
      for (h367, t368) in zp::groups(&s366) {
        rt.tick();
        let s372 = r33(rt, i, &p371, &t368, b0);
        acc369.add(s372);
      }
      acc369.done()
    };
    let s374 = zp::raf(&s365, &i.l[1]);
    let s373 = {
      let mut acc377 = zp::Acc::new();
      for (h375, t376) in zp::groups(&s374) {
        rt.tick();
        let hp379 = [h375];
        let p380 = zp::cat_path(&i.k[0], &hp379);
        let s381 = r34(rt, i, &p380, &t376, b0);
        acc377.add(s381);
      }
      acc377.done()
    };
    let s382 = zp::union(&s352, &s373);
    let res351 = s382;
    rt.leave();
    rt.keep(k350, &res351);
    res351
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k383 = rt.key(20);
    k383.path(a0);
    k383.path(a1);
    k383.space(rt, b0);
    if let Some(v) = rt.look(&k383) {
        return v;
    }
    rt.enter();
    let s386 = zp::res(b0, &i.l[1]);
    let p391 = zp::cat_path(a0, &i.k[1]);
    let s385 = {
      let mut acc389 = zp::Acc::new();
      for (h387, t388) in zp::groups(&s386) {
        rt.tick();
        let s392 = r18(rt, i, &p391, a1, &t388);
        acc389.add(s392);
      }
      acc389.done()
    };
    let s394 = zp::raf(b0, &i.l[1]);
    let s393 = {
      let mut acc397 = zp::Acc::new();
      for (h395, t396) in zp::groups(&s394) {
        rt.tick();
        let hp399 = [h395];
        let p400 = zp::cat_path(a0, &hp399);
        let s401 = r35(rt, i, &p400, a1, &t396);
        acc397.add(s401);
      }
      acc397.done()
    };
    let s402 = zp::union(&s385, &s393);
    let res384 = s402;
    rt.leave();
    rt.keep(k383, &res384);
    res384
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k403 = rt.key(21);
    k403.path(a0);
    k403.path(a1);
    k403.path(a2);
    k403.path(a3);
    k403.space(rt, b0);
    if let Some(v) = rt.look(&k403) {
        return v;
    }
    rt.enter();
    let s406 = zp::res(b0, &i.l[1]);
    let p411 = zp::cat_path(a0, &i.k[1]);
    let s405 = {
      let mut acc409 = zp::Acc::new();
      for (h407, t408) in zp::groups(&s406) {
        rt.tick();
        let s412 = r9(rt, i, &p411, a1, a2, a3, &t408);
        acc409.add(s412);
      }
      acc409.done()
    };
    let res404 = s405;
    rt.leave();
    rt.keep(k403, &res404);
    res404
}

fn r21(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k413 = rt.key(22);
    k413.space(rt, b0);
    if let Some(v) = rt.look(&k413) {
        return v;
    }
    rt.enter();
    let s416 = zp::res(b0, &i.l[1]);
    let s415 = zp::tails_union(&s416);
    let s418 = zp::raf(b0, &i.l[1]);
    let s417 = {
      let mut acc421 = zp::Acc::new();
      for (h419, t420) in zp::groups(&s418) {
        rt.tick();
        let s423 = r36(rt, i, &t420);
        acc421.add(s423);
      }
      acc421.done()
    };
    let s424 = zp::union(&s415, &s417);
    let res414 = s424;
    rt.leave();
    rt.keep(k413, &res414);
    res414
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k425 = rt.key(23);
    k425.path(a0);
    k425.space(rt, b0);
    if let Some(v) = rt.look(&k425) {
        return v;
    }
    rt.enter();
    let s427 = r37(rt, i, &i.k[0], a0, b0);
    let res426 = s427;
    rt.leave();
    rt.keep(k425, &res426);
    res426
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k428 = rt.key(24);
    k428.path(a0);
    k428.space(rt, b0);
    if let Some(v) = rt.look(&k428) {
        return v;
    }
    rt.enter();
    let s431 = zp::res(b0, &i.l[1]);
    let p436 = zp::cat_path(a0, &i.k[1]);
    let s430 = {
      let mut acc434 = zp::Acc::new();
      for (h432, t433) in zp::groups(&s431) {
        rt.tick();
        let s437 = r22(rt, i, &p436, &t433);
        acc434.add(s437);
      }
      acc434.done()
    };
    let s439 = zp::raf(b0, &i.l[1]);
    let s438 = {
      let mut acc442 = zp::Acc::new();
      for (h440, t441) in zp::groups(&s439) {
        rt.tick();
        let hp444 = [h440];
        let p445 = zp::cat_path(a0, &hp444);
        let s446 = r38(rt, i, &p445, &t441);
        acc442.add(s446);
      }
      acc442.done()
    };
    let s447 = zp::union(&s430, &s438);
    let res429 = s447;
    rt.leave();
    rt.keep(k428, &res429);
    res429
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k448 = rt.key(25);
    k448.path(a0);
    k448.space(rt, b0);
    if let Some(v) = rt.look(&k448) {
        return v;
    }
    rt.enter();
    let s450 = r39(rt, i, &i.k[0], a0, b0);
    let res449 = s450;
    rt.leave();
    rt.keep(k448, &res449);
    res449
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k451 = rt.key(26);
    k451.path(a0);
    k451.space(rt, b0);
    if let Some(v) = rt.look(&k451) {
        return v;
    }
    rt.enter();
    let s454 = zp::res(b0, &i.l[1]);
    let p459 = zp::cat_path(a0, &i.k[1]);
    let s453 = {
      let mut acc457 = zp::Acc::new();
      for (h455, t456) in zp::groups(&s454) {
        rt.tick();
        let s460 = r24(rt, i, &p459, &t456);
        acc457.add(s460);
      }
      acc457.done()
    };
    let s462 = zp::raf(b0, &i.l[1]);
    let s461 = {
      let mut acc465 = zp::Acc::new();
      for (h463, t464) in zp::groups(&s462) {
        rt.tick();
        let hp467 = [h463];
        let p468 = zp::cat_path(a0, &hp467);
        let s469 = r40(rt, i, &p468, &t464);
        acc465.add(s469);
      }
      acc465.done()
    };
    let s470 = zp::union(&s453, &s461);
    let res452 = s470;
    rt.leave();
    rt.keep(k451, &res452);
    res452
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k471 = rt.key(27);
    k471.path(a0);
    k471.space(rt, b0);
    if let Some(v) = rt.look(&k471) {
        return v;
    }
    rt.enter();
    let s473 = r41(rt, i, &i.k[0], a0, b0);
    let res472 = s473;
    rt.leave();
    rt.keep(k471, &res472);
    res472
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k474 = rt.key(28);
    k474.path(a0);
    k474.space(rt, b0);
    if let Some(v) = rt.look(&k474) {
        return v;
    }
    rt.enter();
    let s477 = zp::res(b0, &i.l[1]);
    let p482 = zp::cat_path(a0, &i.k[1]);
    let s476 = {
      let mut acc480 = zp::Acc::new();
      for (h478, t479) in zp::groups(&s477) {
        rt.tick();
        let s483 = r26(rt, i, &p482, &t479);
        acc480.add(s483);
      }
      acc480.done()
    };
    let s485 = zp::raf(b0, &i.l[1]);
    let s484 = {
      let mut acc488 = zp::Acc::new();
      for (h486, t487) in zp::groups(&s485) {
        rt.tick();
        let hp490 = [h486];
        let p491 = zp::cat_path(a0, &hp490);
        let s492 = r42(rt, i, &p491, &t487);
        acc488.add(s492);
      }
      acc488.done()
    };
    let s493 = zp::union(&s476, &s484);
    let res475 = s493;
    rt.leave();
    rt.keep(k474, &res475);
    res475
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k494 = rt.key(29);
    k494.path(a0);
    k494.space(rt, b0);
    if let Some(v) = rt.look(&k494) {
        return v;
    }
    rt.enter();
    let s496 = r43(rt, i, &i.k[0], a0, b0);
    let res495 = s496;
    rt.leave();
    rt.keep(k494, &res495);
    res495
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k497 = rt.key(30);
    k497.path(a0);
    k497.space(rt, b0);
    if let Some(v) = rt.look(&k497) {
        return v;
    }
    rt.enter();
    let s500 = zp::res(b0, &i.l[1]);
    let p505 = zp::cat_path(a0, &i.k[1]);
    let s499 = {
      let mut acc503 = zp::Acc::new();
      for (h501, t502) in zp::groups(&s500) {
        rt.tick();
        let s506 = r28(rt, i, &p505, &t502);
        acc503.add(s506);
      }
      acc503.done()
    };
    let s508 = zp::raf(b0, &i.l[1]);
    let s507 = {
      let mut acc511 = zp::Acc::new();
      for (h509, t510) in zp::groups(&s508) {
        rt.tick();
        let hp513 = [h509];
        let p514 = zp::cat_path(a0, &hp513);
        let s515 = r44(rt, i, &p514, &t510);
        acc511.add(s515);
      }
      acc511.done()
    };
    let s516 = zp::union(&s499, &s507);
    let res498 = s516;
    rt.leave();
    rt.keep(k497, &res498);
    res498
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k517 = rt.key(31);
    k517.path(a0);
    k517.path(a1);
    k517.space(rt, b0);
    if let Some(v) = rt.look(&k517) {
        return v;
    }
    rt.enter();
    let s519 = zp::wrap(&i.l[6], &i.k[2]);
    let s520 = zp::wrap(&i.l[7], &i.k[3]);
    let s521 = zp::wrap(&i.l[8], &i.k[4]);
    let s522 = zp::wrap(&i.l[7], &i.k[5]);
    let s523 = zp::wrap(&i.l[6], &i.k[6]);
    let s524 = zp::wrap(&i.l[9], &i.k[7]);
    let s525 = zp::wrap(&i.l[8], &i.k[8]);
    let s526 = zp::wrap(&i.l[9], &i.k[9]);
    let s527 = zp::union_all(&[&s519, &s520, &s521, &s522, &s523, &s524, &s525, &s526]);
    let s528 = r32(rt, i, &i.k[0], &s527);
    let s529 = zp::unwrap(&s528, a1);
    let s530 = r45(rt, i, &i.k[0], a0, &s529, b0);
    let res518 = s530;
    rt.leave();
    rt.keep(k517, &res518);
    res518
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k531 = rt.key(32);
    k531.path(a0);
    k531.path(a1);
    k531.space(rt, b0);
    if let Some(v) = rt.look(&k531) {
        return v;
    }
    rt.enter();
    let s534 = zp::res(b0, &i.l[1]);
    let p539 = zp::cat_path(a0, &i.k[1]);
    let s533 = {
      let mut acc537 = zp::Acc::new();
      for (h535, t536) in zp::groups(&s534) {
        rt.tick();
        let s540 = r30(rt, i, &p539, a1, &t536);
        acc537.add(s540);
      }
      acc537.done()
    };
    let s542 = zp::raf(b0, &i.l[1]);
    let s541 = {
      let mut acc545 = zp::Acc::new();
      for (h543, t544) in zp::groups(&s542) {
        rt.tick();
        let hp547 = [h543];
        let p548 = zp::cat_path(a0, &hp547);
        let s549 = r46(rt, i, &p548, a1, &t544);
        acc545.add(s549);
      }
      acc545.done()
    };
    let s550 = zp::union(&s533, &s541);
    let res532 = s550;
    rt.leave();
    rt.keep(k531, &res532);
    res532
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k551 = rt.key(33);
    k551.path(a0);
    k551.space(rt, b0);
    if let Some(v) = rt.look(&k551) {
        return v;
    }
    rt.enter();
    let s554 = zp::res(b0, &i.l[1]);
    let p559 = zp::cat_path(a0, &i.k[1]);
    let s553 = {
      let mut acc557 = zp::Acc::new();
      for (h555, t556) in zp::groups(&s554) {
        rt.tick();
        let s560 = r47(rt, i, &p559, &t556);
        acc557.add(s560);
      }
      acc557.done()
    };
    let s562 = zp::raf(b0, &i.l[1]);
    let s561 = {
      let mut acc565 = zp::Acc::new();
      for (h563, t564) in zp::groups(&s562) {
        rt.tick();
        let hp567 = [h563];
        let p568 = zp::cat_path(a0, &hp567);
        let s569 = r48(rt, i, &p568, &t564);
        acc565.add(s569);
      }
      acc565.done()
    };
    let s570 = zp::union(&s553, &s561);
    let res552 = s570;
    rt.leave();
    rt.keep(k551, &res552);
    res552
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k571 = rt.key(34);
    k571.path(a0);
    k571.space(rt, b0);
    k571.space(rt, b1);
    if let Some(v) = rt.look(&k571) {
        return v;
    }
    rt.enter();
    let s573 = zp::single(a0);
    let s574 = zp::inter(&s573, &i.l[2]);
    let s575 = zp::unwrap(b1, &i.k[10]);
    let s576 = zp::unwrap(b1, &i.k[11]);
    let s577 = zp::cat(&s575, &s576);
    let s578 = zp::unwrap(b1, &i.k[12]);
    let s579 = zp::cat(&s577, &s578);
    let s580 = zp::cat(&s574, &s579);
    let s581 = zp::inter(&s573, &i.l[3]);
    let s582 = zp::unwrap(b1, &i.k[13]);
    let s583 = zp::cat(&s582, &s576);
    let s584 = zp::cat(&s583, &s578);
    let s585 = zp::cat(&s581, &s584);
    let s586 = zp::inter(&s573, &i.l[4]);
    let s587 = zp::cat(&s582, &s575);
    let s588 = zp::cat(&s587, &s578);
    let s589 = zp::cat(&s586, &s588);
    let s590 = zp::inter(&s573, &i.l[5]);
    let s591 = zp::cat(&s587, &s576);
    let s592 = zp::cat(&s590, &s591);
    let s593 = zp::union_all(&[&s580, &s585, &s589, &s592]);
    let res572 = s593;
    rt.leave();
    rt.keep(k571, &res572);
    res572
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k594 = rt.key(35);
    k594.path(a0);
    k594.space(rt, b0);
    k594.space(rt, b1);
    if let Some(v) = rt.look(&k594) {
        return v;
    }
    rt.enter();
    let s597 = zp::res(b0, &i.l[1]);
    let p602 = zp::cat_path(a0, &i.k[1]);
    let s596 = {
      let mut acc600 = zp::Acc::new();
      for (h598, t599) in zp::groups(&s597) {
        rt.tick();
        let s603 = r33(rt, i, &p602, &t599, b1);
        acc600.add(s603);
      }
      acc600.done()
    };
    let s605 = zp::raf(b0, &i.l[1]);
    let s604 = {
      let mut acc608 = zp::Acc::new();
      for (h606, t607) in zp::groups(&s605) {
        rt.tick();
        let hp610 = [h606];
        let p611 = zp::cat_path(a0, &hp610);
        let s612 = r49(rt, i, &p611, &t607, b1);
        acc608.add(s612);
      }
      acc608.done()
    };
    let s613 = zp::union(&s596, &s604);
    let res595 = s613;
    rt.leave();
    rt.keep(k594, &res595);
    res595
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k614 = rt.key(36);
    k614.path(a0);
    k614.path(a1);
    k614.space(rt, b0);
    if let Some(v) = rt.look(&k614) {
        return v;
    }
    rt.enter();
    let s617 = zp::res(b0, &i.l[1]);
    let p622 = zp::cat_path(a0, &i.k[1]);
    let s616 = {
      let mut acc620 = zp::Acc::new();
      for (h618, t619) in zp::groups(&s617) {
        rt.tick();
        let s623 = r18(rt, i, &p622, a1, &t619);
        acc620.add(s623);
      }
      acc620.done()
    };
    let res615 = s616;
    rt.leave();
    rt.keep(k614, &res615);
    res615
}

fn r36(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k624 = rt.key(37);
    k624.space(rt, b0);
    if let Some(v) = rt.look(&k624) {
        return v;
    }
    rt.enter();
    let s627 = zp::res(b0, &i.l[1]);
    let s626 = zp::tails_union(&s627);
    let res625 = s626;
    rt.leave();
    rt.keep(k624, &res625);
    res625
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k628 = rt.key(38);
    k628.path(a0);
    k628.path(a1);
    k628.space(rt, b0);
    if let Some(v) = rt.look(&k628) {
        return v;
    }
    rt.enter();
    let s631 = zp::res(b0, &i.l[1]);
    let p636 = zp::cat_path(a0, &i.k[1]);
    let s630 = {
      let mut acc634 = zp::Acc::new();
      for (h632, t633) in zp::groups(&s631) {
        rt.tick();
        let s637 = r50(rt, i, &p636, a1, &t633);
        acc634.add(s637);
      }
      acc634.done()
    };
    let s639 = zp::raf(b0, &i.l[1]);
    let s638 = {
      let mut acc642 = zp::Acc::new();
      for (h640, t641) in zp::groups(&s639) {
        rt.tick();
        let hp644 = [h640];
        let p645 = zp::cat_path(a0, &hp644);
        let s646 = r51(rt, i, &p645, a1, &t641);
        acc642.add(s646);
      }
      acc642.done()
    };
    let s647 = zp::union(&s630, &s638);
    let res629 = s647;
    rt.leave();
    rt.keep(k628, &res629);
    res629
}

fn r38(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k648 = rt.key(39);
    k648.path(a0);
    k648.space(rt, b0);
    if let Some(v) = rt.look(&k648) {
        return v;
    }
    rt.enter();
    let s651 = zp::res(b0, &i.l[1]);
    let p656 = zp::cat_path(a0, &i.k[1]);
    let s650 = {
      let mut acc654 = zp::Acc::new();
      for (h652, t653) in zp::groups(&s651) {
        rt.tick();
        let s657 = r22(rt, i, &p656, &t653);
        acc654.add(s657);
      }
      acc654.done()
    };
    let res649 = s650;
    rt.leave();
    rt.keep(k648, &res649);
    res649
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k658 = rt.key(40);
    k658.path(a0);
    k658.path(a1);
    k658.space(rt, b0);
    if let Some(v) = rt.look(&k658) {
        return v;
    }
    rt.enter();
    let s661 = zp::res(b0, &i.l[1]);
    let p666 = zp::cat_path(a0, &i.k[1]);
    let s660 = {
      let mut acc664 = zp::Acc::new();
      for (h662, t663) in zp::groups(&s661) {
        rt.tick();
        let s667 = r52(rt, i, &p666, a1, &t663);
        acc664.add(s667);
      }
      acc664.done()
    };
    let s669 = zp::raf(b0, &i.l[1]);
    let s668 = {
      let mut acc672 = zp::Acc::new();
      for (h670, t671) in zp::groups(&s669) {
        rt.tick();
        let hp674 = [h670];
        let p675 = zp::cat_path(a0, &hp674);
        let s676 = r53(rt, i, &p675, a1, &t671);
        acc672.add(s676);
      }
      acc672.done()
    };
    let s677 = zp::union(&s660, &s668);
    let res659 = s677;
    rt.leave();
    rt.keep(k658, &res659);
    res659
}

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k678 = rt.key(41);
    k678.path(a0);
    k678.space(rt, b0);
    if let Some(v) = rt.look(&k678) {
        return v;
    }
    rt.enter();
    let s681 = zp::res(b0, &i.l[1]);
    let p686 = zp::cat_path(a0, &i.k[1]);
    let s680 = {
      let mut acc684 = zp::Acc::new();
      for (h682, t683) in zp::groups(&s681) {
        rt.tick();
        let s687 = r24(rt, i, &p686, &t683);
        acc684.add(s687);
      }
      acc684.done()
    };
    let res679 = s680;
    rt.leave();
    rt.keep(k678, &res679);
    res679
}

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k688 = rt.key(42);
    k688.path(a0);
    k688.path(a1);
    k688.space(rt, b0);
    if let Some(v) = rt.look(&k688) {
        return v;
    }
    rt.enter();
    let s691 = zp::res(b0, &i.l[1]);
    let p696 = zp::cat_path(a0, &i.k[1]);
    let s690 = {
      let mut acc694 = zp::Acc::new();
      for (h692, t693) in zp::groups(&s691) {
        rt.tick();
        let s697 = r54(rt, i, &p696, a1, &t693);
        acc694.add(s697);
      }
      acc694.done()
    };
    let s699 = zp::raf(b0, &i.l[1]);
    let s698 = {
      let mut acc702 = zp::Acc::new();
      for (h700, t701) in zp::groups(&s699) {
        rt.tick();
        let hp704 = [h700];
        let p705 = zp::cat_path(a0, &hp704);
        let s706 = r55(rt, i, &p705, a1, &t701);
        acc702.add(s706);
      }
      acc702.done()
    };
    let s707 = zp::union(&s690, &s698);
    let res689 = s707;
    rt.leave();
    rt.keep(k688, &res689);
    res689
}

fn r42(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k708 = rt.key(43);
    k708.path(a0);
    k708.space(rt, b0);
    if let Some(v) = rt.look(&k708) {
        return v;
    }
    rt.enter();
    let s711 = zp::res(b0, &i.l[1]);
    let p716 = zp::cat_path(a0, &i.k[1]);
    let s710 = {
      let mut acc714 = zp::Acc::new();
      for (h712, t713) in zp::groups(&s711) {
        rt.tick();
        let s717 = r26(rt, i, &p716, &t713);
        acc714.add(s717);
      }
      acc714.done()
    };
    let res709 = s710;
    rt.leave();
    rt.keep(k708, &res709);
    res709
}

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k718 = rt.key(44);
    k718.path(a0);
    k718.path(a1);
    k718.space(rt, b0);
    if let Some(v) = rt.look(&k718) {
        return v;
    }
    rt.enter();
    let s721 = zp::res(b0, &i.l[1]);
    let p726 = zp::cat_path(a0, &i.k[1]);
    let s720 = {
      let mut acc724 = zp::Acc::new();
      for (h722, t723) in zp::groups(&s721) {
        rt.tick();
        let s727 = r56(rt, i, &p726, a1, &t723);
        acc724.add(s727);
      }
      acc724.done()
    };
    let s729 = zp::raf(b0, &i.l[1]);
    let s728 = {
      let mut acc732 = zp::Acc::new();
      for (h730, t731) in zp::groups(&s729) {
        rt.tick();
        let hp734 = [h730];
        let p735 = zp::cat_path(a0, &hp734);
        let s736 = r57(rt, i, &p735, a1, &t731);
        acc732.add(s736);
      }
      acc732.done()
    };
    let s737 = zp::union(&s720, &s728);
    let res719 = s737;
    rt.leave();
    rt.keep(k718, &res719);
    res719
}

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k738 = rt.key(45);
    k738.path(a0);
    k738.space(rt, b0);
    if let Some(v) = rt.look(&k738) {
        return v;
    }
    rt.enter();
    let s741 = zp::res(b0, &i.l[1]);
    let p746 = zp::cat_path(a0, &i.k[1]);
    let s740 = {
      let mut acc744 = zp::Acc::new();
      for (h742, t743) in zp::groups(&s741) {
        rt.tick();
        let s747 = r28(rt, i, &p746, &t743);
        acc744.add(s747);
      }
      acc744.done()
    };
    let res739 = s740;
    rt.leave();
    rt.keep(k738, &res739);
    res739
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k748 = rt.key(46);
    k748.path(a0);
    k748.path(a1);
    k748.space(rt, b0);
    k748.space(rt, b1);
    if let Some(v) = rt.look(&k748) {
        return v;
    }
    rt.enter();
    let s751 = zp::res(b0, &i.l[1]);
    let p756 = zp::cat_path(a0, &i.k[1]);
    let s750 = {
      let mut acc754 = zp::Acc::new();
      for (h752, t753) in zp::groups(&s751) {
        rt.tick();
        let s757 = r58(rt, i, &p756, a1, &t753, b1);
        acc754.add(s757);
      }
      acc754.done()
    };
    let s759 = zp::raf(b0, &i.l[1]);
    let s758 = {
      let mut acc762 = zp::Acc::new();
      for (h760, t761) in zp::groups(&s759) {
        rt.tick();
        let hp764 = [h760];
        let p765 = zp::cat_path(a0, &hp764);
        let s766 = r59(rt, i, &p765, a1, &t761, b1);
        acc762.add(s766);
      }
      acc762.done()
    };
    let s767 = zp::union(&s750, &s758);
    let res749 = s767;
    rt.leave();
    rt.keep(k748, &res749);
    res749
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k768 = rt.key(47);
    k768.path(a0);
    k768.path(a1);
    k768.space(rt, b0);
    if let Some(v) = rt.look(&k768) {
        return v;
    }
    rt.enter();
    let s771 = zp::res(b0, &i.l[1]);
    let p776 = zp::cat_path(a0, &i.k[1]);
    let s770 = {
      let mut acc774 = zp::Acc::new();
      for (h772, t773) in zp::groups(&s771) {
        rt.tick();
        let s777 = r30(rt, i, &p776, a1, &t773);
        acc774.add(s777);
      }
      acc774.done()
    };
    let res769 = s770;
    rt.leave();
    rt.keep(k768, &res769);
    res769
}

fn r47(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k778 = rt.key(48);
    k778.path(a0);
    k778.space(rt, b0);
    if let Some(v) = rt.look(&k778) {
        return v;
    }
    rt.enter();
    let s780 = r60(rt, i, &i.k[0], a0, b0);
    let res779 = s780;
    rt.leave();
    rt.keep(k778, &res779);
    res779
}

fn r48(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k781 = rt.key(49);
    k781.path(a0);
    k781.space(rt, b0);
    if let Some(v) = rt.look(&k781) {
        return v;
    }
    rt.enter();
    let s784 = zp::res(b0, &i.l[1]);
    let p789 = zp::cat_path(a0, &i.k[1]);
    let s783 = {
      let mut acc787 = zp::Acc::new();
      for (h785, t786) in zp::groups(&s784) {
        rt.tick();
        let s790 = r47(rt, i, &p789, &t786);
        acc787.add(s790);
      }
      acc787.done()
    };
    let s792 = zp::raf(b0, &i.l[1]);
    let s791 = {
      let mut acc795 = zp::Acc::new();
      for (h793, t794) in zp::groups(&s792) {
        rt.tick();
        let hp797 = [h793];
        let p798 = zp::cat_path(a0, &hp797);
        let s799 = r61(rt, i, &p798, &t794);
        acc795.add(s799);
      }
      acc795.done()
    };
    let s800 = zp::union(&s783, &s791);
    let res782 = s800;
    rt.leave();
    rt.keep(k781, &res782);
    res782
}

fn r49(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k801 = rt.key(50);
    k801.path(a0);
    k801.space(rt, b0);
    k801.space(rt, b1);
    if let Some(v) = rt.look(&k801) {
        return v;
    }
    rt.enter();
    let s804 = zp::res(b0, &i.l[1]);
    let p809 = zp::cat_path(a0, &i.k[1]);
    let s803 = {
      let mut acc807 = zp::Acc::new();
      for (h805, t806) in zp::groups(&s804) {
        rt.tick();
        let s810 = r33(rt, i, &p809, &t806, b1);
        acc807.add(s810);
      }
      acc807.done()
    };
    let res802 = s803;
    rt.leave();
    rt.keep(k801, &res802);
    res802
}

fn r50(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k811 = rt.key(51);
    k811.path(a0);
    k811.path(a1);
    k811.space(rt, b0);
    if let Some(v) = rt.look(&k811) {
        return v;
    }
    rt.enter();
    let s813 = r62(rt, i, &i.k[0], a1, a0, b0);
    let res812 = s813;
    rt.leave();
    rt.keep(k811, &res812);
    res812
}

fn r51(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k814 = rt.key(52);
    k814.path(a0);
    k814.path(a1);
    k814.space(rt, b0);
    if let Some(v) = rt.look(&k814) {
        return v;
    }
    rt.enter();
    let s817 = zp::res(b0, &i.l[1]);
    let p822 = zp::cat_path(a0, &i.k[1]);
    let s816 = {
      let mut acc820 = zp::Acc::new();
      for (h818, t819) in zp::groups(&s817) {
        rt.tick();
        let s823 = r50(rt, i, &p822, a1, &t819);
        acc820.add(s823);
      }
      acc820.done()
    };
    let s825 = zp::raf(b0, &i.l[1]);
    let s824 = {
      let mut acc828 = zp::Acc::new();
      for (h826, t827) in zp::groups(&s825) {
        rt.tick();
        let hp830 = [h826];
        let p831 = zp::cat_path(a0, &hp830);
        let s832 = r63(rt, i, &p831, a1, &t827);
        acc828.add(s832);
      }
      acc828.done()
    };
    let s833 = zp::union(&s816, &s824);
    let res815 = s833;
    rt.leave();
    rt.keep(k814, &res815);
    res815
}

fn r52(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k834 = rt.key(53);
    k834.path(a0);
    k834.path(a1);
    k834.space(rt, b0);
    if let Some(v) = rt.look(&k834) {
        return v;
    }
    rt.enter();
    let s836 = r64(rt, i, &i.k[0], a1, a0, b0);
    let res835 = s836;
    rt.leave();
    rt.keep(k834, &res835);
    res835
}

fn r53(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k837 = rt.key(54);
    k837.path(a0);
    k837.path(a1);
    k837.space(rt, b0);
    if let Some(v) = rt.look(&k837) {
        return v;
    }
    rt.enter();
    let s840 = zp::res(b0, &i.l[1]);
    let p845 = zp::cat_path(a0, &i.k[1]);
    let s839 = {
      let mut acc843 = zp::Acc::new();
      for (h841, t842) in zp::groups(&s840) {
        rt.tick();
        let s846 = r52(rt, i, &p845, a1, &t842);
        acc843.add(s846);
      }
      acc843.done()
    };
    let s848 = zp::raf(b0, &i.l[1]);
    let s847 = {
      let mut acc851 = zp::Acc::new();
      for (h849, t850) in zp::groups(&s848) {
        rt.tick();
        let hp853 = [h849];
        let p854 = zp::cat_path(a0, &hp853);
        let s855 = r65(rt, i, &p854, a1, &t850);
        acc851.add(s855);
      }
      acc851.done()
    };
    let s856 = zp::union(&s839, &s847);
    let res838 = s856;
    rt.leave();
    rt.keep(k837, &res838);
    res838
}

fn r54(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k857 = rt.key(55);
    k857.path(a0);
    k857.path(a1);
    k857.space(rt, b0);
    if let Some(v) = rt.look(&k857) {
        return v;
    }
    rt.enter();
    let s859 = r66(rt, i, &i.k[0], a1, a0, b0);
    let res858 = s859;
    rt.leave();
    rt.keep(k857, &res858);
    res858
}

fn r55(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k860 = rt.key(56);
    k860.path(a0);
    k860.path(a1);
    k860.space(rt, b0);
    if let Some(v) = rt.look(&k860) {
        return v;
    }
    rt.enter();
    let s863 = zp::res(b0, &i.l[1]);
    let p868 = zp::cat_path(a0, &i.k[1]);
    let s862 = {
      let mut acc866 = zp::Acc::new();
      for (h864, t865) in zp::groups(&s863) {
        rt.tick();
        let s869 = r54(rt, i, &p868, a1, &t865);
        acc866.add(s869);
      }
      acc866.done()
    };
    let s871 = zp::raf(b0, &i.l[1]);
    let s870 = {
      let mut acc874 = zp::Acc::new();
      for (h872, t873) in zp::groups(&s871) {
        rt.tick();
        let hp876 = [h872];
        let p877 = zp::cat_path(a0, &hp876);
        let s878 = r67(rt, i, &p877, a1, &t873);
        acc874.add(s878);
      }
      acc874.done()
    };
    let s879 = zp::union(&s862, &s870);
    let res861 = s879;
    rt.leave();
    rt.keep(k860, &res861);
    res861
}

fn r56(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k880 = rt.key(57);
    k880.path(a0);
    k880.path(a1);
    k880.space(rt, b0);
    if let Some(v) = rt.look(&k880) {
        return v;
    }
    rt.enter();
    let s882 = r68(rt, i, &i.k[0], a0, a1, b0);
    let res881 = s882;
    rt.leave();
    rt.keep(k880, &res881);
    res881
}

fn r57(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k883 = rt.key(58);
    k883.path(a0);
    k883.path(a1);
    k883.space(rt, b0);
    if let Some(v) = rt.look(&k883) {
        return v;
    }
    rt.enter();
    let s886 = zp::res(b0, &i.l[1]);
    let p891 = zp::cat_path(a0, &i.k[1]);
    let s885 = {
      let mut acc889 = zp::Acc::new();
      for (h887, t888) in zp::groups(&s886) {
        rt.tick();
        let s892 = r56(rt, i, &p891, a1, &t888);
        acc889.add(s892);
      }
      acc889.done()
    };
    let s894 = zp::raf(b0, &i.l[1]);
    let s893 = {
      let mut acc897 = zp::Acc::new();
      for (h895, t896) in zp::groups(&s894) {
        rt.tick();
        let hp899 = [h895];
        let p900 = zp::cat_path(a0, &hp899);
        let s901 = r69(rt, i, &p900, a1, &t896);
        acc897.add(s901);
      }
      acc897.done()
    };
    let s902 = zp::union(&s885, &s893);
    let res884 = s902;
    rt.leave();
    rt.keep(k883, &res884);
    res884
}

fn r58(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let s905 = zp::unwrap(b0, a1);
    let s906 = zp::wrap(&s905, a0);
    let s907 = zp::cat(&s906, b1);
    let res904 = s907;
    res904
}

fn r59(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k908 = rt.key(59);
    k908.path(a0);
    k908.path(a1);
    k908.space(rt, b0);
    k908.space(rt, b1);
    if let Some(v) = rt.look(&k908) {
        return v;
    }
    rt.enter();
    let s911 = zp::res(b0, &i.l[1]);
    let p916 = zp::cat_path(a0, &i.k[1]);
    let s910 = {
      let mut acc914 = zp::Acc::new();
      for (h912, t913) in zp::groups(&s911) {
        rt.tick();
        let s917 = r58(rt, i, &p916, a1, &t913, b1);
        acc914.add(s917);
      }
      acc914.done()
    };
    let s919 = zp::raf(b0, &i.l[1]);
    let s918 = {
      let mut acc922 = zp::Acc::new();
      for (h920, t921) in zp::groups(&s919) {
        rt.tick();
        let hp924 = [h920];
        let p925 = zp::cat_path(a0, &hp924);
        let s926 = r70(rt, i, &p925, a1, &t921, b1);
        acc922.add(s926);
      }
      acc922.done()
    };
    let s927 = zp::union(&s910, &s918);
    let res909 = s927;
    rt.leave();
    rt.keep(k908, &res909);
    res909
}

fn r60(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k928 = rt.key(60);
    k928.path(a0);
    k928.path(a1);
    k928.space(rt, b0);
    if let Some(v) = rt.look(&k928) {
        return v;
    }
    rt.enter();
    let s931 = zp::res(b0, &i.l[1]);
    let p936 = zp::cat_path(a0, &i.k[1]);
    let s930 = {
      let mut acc934 = zp::Acc::new();
      for (h932, t933) in zp::groups(&s931) {
        rt.tick();
        let s937 = r71(rt, i, &p936, a1, &t933);
        acc934.add(s937);
      }
      acc934.done()
    };
    let s939 = zp::raf(b0, &i.l[1]);
    let s938 = {
      let mut acc942 = zp::Acc::new();
      for (h940, t941) in zp::groups(&s939) {
        rt.tick();
        let hp944 = [h940];
        let p945 = zp::cat_path(a0, &hp944);
        let s946 = r72(rt, i, &p945, a1, &t941);
        acc942.add(s946);
      }
      acc942.done()
    };
    let s947 = zp::union(&s930, &s938);
    let res929 = s947;
    rt.leave();
    rt.keep(k928, &res929);
    res929
}

fn r61(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k948 = rt.key(61);
    k948.path(a0);
    k948.space(rt, b0);
    if let Some(v) = rt.look(&k948) {
        return v;
    }
    rt.enter();
    let s951 = zp::res(b0, &i.l[1]);
    let p956 = zp::cat_path(a0, &i.k[1]);
    let s950 = {
      let mut acc954 = zp::Acc::new();
      for (h952, t953) in zp::groups(&s951) {
        rt.tick();
        let s957 = r47(rt, i, &p956, &t953);
        acc954.add(s957);
      }
      acc954.done()
    };
    let res949 = s950;
    rt.leave();
    rt.keep(k948, &res949);
    res949
}

fn r62(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k958 = rt.key(62);
    k958.path(a0);
    k958.path(a1);
    k958.path(a2);
    k958.space(rt, b0);
    if let Some(v) = rt.look(&k958) {
        return v;
    }
    rt.enter();
    let s961 = zp::res(b0, &i.l[1]);
    let p966 = zp::cat_path(a0, &i.k[1]);
    let s960 = {
      let mut acc964 = zp::Acc::new();
      for (h962, t963) in zp::groups(&s961) {
        rt.tick();
        let s967 = r73(rt, i, &p966, a1, a2, &t963);
        acc964.add(s967);
      }
      acc964.done()
    };
    let s969 = zp::raf(b0, &i.l[1]);
    let s968 = {
      let mut acc972 = zp::Acc::new();
      for (h970, t971) in zp::groups(&s969) {
        rt.tick();
        let hp974 = [h970];
        let p975 = zp::cat_path(a0, &hp974);
        let s976 = r74(rt, i, &p975, a1, a2, &t971);
        acc972.add(s976);
      }
      acc972.done()
    };
    let s977 = zp::union(&s960, &s968);
    let res959 = s977;
    rt.leave();
    rt.keep(k958, &res959);
    res959
}

fn r63(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k978 = rt.key(63);
    k978.path(a0);
    k978.path(a1);
    k978.space(rt, b0);
    if let Some(v) = rt.look(&k978) {
        return v;
    }
    rt.enter();
    let s981 = zp::res(b0, &i.l[1]);
    let p986 = zp::cat_path(a0, &i.k[1]);
    let s980 = {
      let mut acc984 = zp::Acc::new();
      for (h982, t983) in zp::groups(&s981) {
        rt.tick();
        let s987 = r50(rt, i, &p986, a1, &t983);
        acc984.add(s987);
      }
      acc984.done()
    };
    let res979 = s980;
    rt.leave();
    rt.keep(k978, &res979);
    res979
}

fn r64(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k988 = rt.key(64);
    k988.path(a0);
    k988.path(a1);
    k988.path(a2);
    k988.space(rt, b0);
    if let Some(v) = rt.look(&k988) {
        return v;
    }
    rt.enter();
    let s991 = zp::res(b0, &i.l[1]);
    let p996 = zp::cat_path(a0, &i.k[1]);
    let s990 = {
      let mut acc994 = zp::Acc::new();
      for (h992, t993) in zp::groups(&s991) {
        rt.tick();
        let s997 = r75(rt, i, &p996, a1, a2, &t993);
        acc994.add(s997);
      }
      acc994.done()
    };
    let s999 = zp::raf(b0, &i.l[1]);
    let s998 = {
      let mut acc1002 = zp::Acc::new();
      for (h1000, t1001) in zp::groups(&s999) {
        rt.tick();
        let hp1004 = [h1000];
        let p1005 = zp::cat_path(a0, &hp1004);
        let s1006 = r76(rt, i, &p1005, a1, a2, &t1001);
        acc1002.add(s1006);
      }
      acc1002.done()
    };
    let s1007 = zp::union(&s990, &s998);
    let res989 = s1007;
    rt.leave();
    rt.keep(k988, &res989);
    res989
}

fn r65(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1008 = rt.key(65);
    k1008.path(a0);
    k1008.path(a1);
    k1008.space(rt, b0);
    if let Some(v) = rt.look(&k1008) {
        return v;
    }
    rt.enter();
    let s1011 = zp::res(b0, &i.l[1]);
    let p1016 = zp::cat_path(a0, &i.k[1]);
    let s1010 = {
      let mut acc1014 = zp::Acc::new();
      for (h1012, t1013) in zp::groups(&s1011) {
        rt.tick();
        let s1017 = r52(rt, i, &p1016, a1, &t1013);
        acc1014.add(s1017);
      }
      acc1014.done()
    };
    let res1009 = s1010;
    rt.leave();
    rt.keep(k1008, &res1009);
    res1009
}

fn r66(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1018 = rt.key(66);
    k1018.path(a0);
    k1018.path(a1);
    k1018.path(a2);
    k1018.space(rt, b0);
    if let Some(v) = rt.look(&k1018) {
        return v;
    }
    rt.enter();
    let s1021 = zp::res(b0, &i.l[1]);
    let p1026 = zp::cat_path(a0, &i.k[1]);
    let s1020 = {
      let mut acc1024 = zp::Acc::new();
      for (h1022, t1023) in zp::groups(&s1021) {
        rt.tick();
        let s1027 = r77(rt, i, &p1026, a1, a2, &t1023);
        acc1024.add(s1027);
      }
      acc1024.done()
    };
    let s1029 = zp::raf(b0, &i.l[1]);
    let s1028 = {
      let mut acc1032 = zp::Acc::new();
      for (h1030, t1031) in zp::groups(&s1029) {
        rt.tick();
        let hp1034 = [h1030];
        let p1035 = zp::cat_path(a0, &hp1034);
        let s1036 = r78(rt, i, &p1035, a1, a2, &t1031);
        acc1032.add(s1036);
      }
      acc1032.done()
    };
    let s1037 = zp::union(&s1020, &s1028);
    let res1019 = s1037;
    rt.leave();
    rt.keep(k1018, &res1019);
    res1019
}

fn r67(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1038 = rt.key(67);
    k1038.path(a0);
    k1038.path(a1);
    k1038.space(rt, b0);
    if let Some(v) = rt.look(&k1038) {
        return v;
    }
    rt.enter();
    let s1041 = zp::res(b0, &i.l[1]);
    let p1046 = zp::cat_path(a0, &i.k[1]);
    let s1040 = {
      let mut acc1044 = zp::Acc::new();
      for (h1042, t1043) in zp::groups(&s1041) {
        rt.tick();
        let s1047 = r54(rt, i, &p1046, a1, &t1043);
        acc1044.add(s1047);
      }
      acc1044.done()
    };
    let res1039 = s1040;
    rt.leave();
    rt.keep(k1038, &res1039);
    res1039
}

fn r68(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1048 = rt.key(68);
    k1048.path(a0);
    k1048.path(a1);
    k1048.path(a2);
    k1048.space(rt, b0);
    if let Some(v) = rt.look(&k1048) {
        return v;
    }
    rt.enter();
    let s1051 = zp::res(b0, &i.l[1]);
    let p1056 = zp::cat_path(a0, &i.k[1]);
    let s1050 = {
      let mut acc1054 = zp::Acc::new();
      for (h1052, t1053) in zp::groups(&s1051) {
        rt.tick();
        let s1057 = r79(rt, i, &p1056, a1, a2, &t1053);
        acc1054.add(s1057);
      }
      acc1054.done()
    };
    let s1059 = zp::raf(b0, &i.l[1]);
    let s1058 = {
      let mut acc1062 = zp::Acc::new();
      for (h1060, t1061) in zp::groups(&s1059) {
        rt.tick();
        let hp1064 = [h1060];
        let p1065 = zp::cat_path(a0, &hp1064);
        let s1066 = r80(rt, i, &p1065, a1, a2, &t1061);
        acc1062.add(s1066);
      }
      acc1062.done()
    };
    let s1067 = zp::union(&s1050, &s1058);
    let res1049 = s1067;
    rt.leave();
    rt.keep(k1048, &res1049);
    res1049
}

fn r69(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1068 = rt.key(69);
    k1068.path(a0);
    k1068.path(a1);
    k1068.space(rt, b0);
    if let Some(v) = rt.look(&k1068) {
        return v;
    }
    rt.enter();
    let s1071 = zp::res(b0, &i.l[1]);
    let p1076 = zp::cat_path(a0, &i.k[1]);
    let s1070 = {
      let mut acc1074 = zp::Acc::new();
      for (h1072, t1073) in zp::groups(&s1071) {
        rt.tick();
        let s1077 = r56(rt, i, &p1076, a1, &t1073);
        acc1074.add(s1077);
      }
      acc1074.done()
    };
    let res1069 = s1070;
    rt.leave();
    rt.keep(k1068, &res1069);
    res1069
}

fn r70(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1078 = rt.key(70);
    k1078.path(a0);
    k1078.path(a1);
    k1078.space(rt, b0);
    k1078.space(rt, b1);
    if let Some(v) = rt.look(&k1078) {
        return v;
    }
    rt.enter();
    let s1081 = zp::res(b0, &i.l[1]);
    let p1086 = zp::cat_path(a0, &i.k[1]);
    let s1080 = {
      let mut acc1084 = zp::Acc::new();
      for (h1082, t1083) in zp::groups(&s1081) {
        rt.tick();
        let s1087 = r58(rt, i, &p1086, a1, &t1083, b1);
        acc1084.add(s1087);
      }
      acc1084.done()
    };
    let res1079 = s1080;
    rt.leave();
    rt.keep(k1078, &res1079);
    res1079
}

fn r71(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1088 = rt.key(71);
    k1088.path(a0);
    k1088.path(a1);
    k1088.space(rt, b0);
    if let Some(v) = rt.look(&k1088) {
        return v;
    }
    rt.enter();
    let s1090 = r81(rt, i, &i.k[0], b0);
    let s1091 = zp::raf(&i.l[10], &s1090);
    let s1092 = zp::union(&s1091, b0);
    let p1093 = zp::cat_path(a1, a0);
    let s1094 = zp::wrap(&s1092, &p1093);
    let res1089 = s1094;
    rt.leave();
    rt.keep(k1088, &res1089);
    res1089
}

fn r72(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1095 = rt.key(72);
    k1095.path(a0);
    k1095.path(a1);
    k1095.space(rt, b0);
    if let Some(v) = rt.look(&k1095) {
        return v;
    }
    rt.enter();
    let s1098 = zp::res(b0, &i.l[1]);
    let p1103 = zp::cat_path(a0, &i.k[1]);
    let s1097 = {
      let mut acc1101 = zp::Acc::new();
      for (h1099, t1100) in zp::groups(&s1098) {
        rt.tick();
        let s1104 = r71(rt, i, &p1103, a1, &t1100);
        acc1101.add(s1104);
      }
      acc1101.done()
    };
    let s1106 = zp::raf(b0, &i.l[1]);
    let s1105 = {
      let mut acc1109 = zp::Acc::new();
      for (h1107, t1108) in zp::groups(&s1106) {
        rt.tick();
        let hp1111 = [h1107];
        let p1112 = zp::cat_path(a0, &hp1111);
        let s1113 = r82(rt, i, &p1112, a1, &t1108);
        acc1109.add(s1113);
      }
      acc1109.done()
    };
    let s1114 = zp::union(&s1097, &s1105);
    let res1096 = s1114;
    rt.leave();
    rt.keep(k1095, &res1096);
    res1096
}

fn r73(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1115 = rt.key(73);
    k1115.path(a0);
    k1115.path(a1);
    k1115.path(a2);
    k1115.space(rt, b0);
    if let Some(v) = rt.look(&k1115) {
        return v;
    }
    rt.enter();
    let s1117 = zp::single(a1);
    let s1118 = zp::wrap(&s1117, &i.k[10]);
    let s1119 = zp::single(a2);
    let s1120 = zp::wrap(&s1119, &i.k[11]);
    let s1121 = zp::single(a0);
    let s1122 = zp::wrap(&s1121, &i.k[12]);
    let s1123 = zp::union_all(&[&i.l[11], &s1118, &s1120, &s1122]);
    let res1116 = s1123;
    rt.leave();
    rt.keep(k1115, &res1116);
    res1116
}

fn r74(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1124 = rt.key(74);
    k1124.path(a0);
    k1124.path(a1);
    k1124.path(a2);
    k1124.space(rt, b0);
    if let Some(v) = rt.look(&k1124) {
        return v;
    }
    rt.enter();
    let s1127 = zp::res(b0, &i.l[1]);
    let p1132 = zp::cat_path(a0, &i.k[1]);
    let s1126 = {
      let mut acc1130 = zp::Acc::new();
      for (h1128, t1129) in zp::groups(&s1127) {
        rt.tick();
        let s1133 = r73(rt, i, &p1132, a1, a2, &t1129);
        acc1130.add(s1133);
      }
      acc1130.done()
    };
    let s1135 = zp::raf(b0, &i.l[1]);
    let s1134 = {
      let mut acc1138 = zp::Acc::new();
      for (h1136, t1137) in zp::groups(&s1135) {
        rt.tick();
        let hp1140 = [h1136];
        let p1141 = zp::cat_path(a0, &hp1140);
        let s1142 = r83(rt, i, &p1141, a1, a2, &t1137);
        acc1138.add(s1142);
      }
      acc1138.done()
    };
    let s1143 = zp::union(&s1126, &s1134);
    let res1125 = s1143;
    rt.leave();
    rt.keep(k1124, &res1125);
    res1125
}

fn r75(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1144 = rt.key(75);
    k1144.path(a0);
    k1144.path(a1);
    k1144.path(a2);
    k1144.space(rt, b0);
    if let Some(v) = rt.look(&k1144) {
        return v;
    }
    rt.enter();
    let s1146 = zp::single(a1);
    let s1147 = zp::wrap(&s1146, &i.k[13]);
    let s1148 = zp::single(a2);
    let s1149 = zp::wrap(&s1148, &i.k[11]);
    let s1150 = zp::single(a0);
    let s1151 = zp::wrap(&s1150, &i.k[12]);
    let s1152 = zp::union_all(&[&i.l[12], &s1147, &s1149, &s1151]);
    let res1145 = s1152;
    rt.leave();
    rt.keep(k1144, &res1145);
    res1145
}

fn r76(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1153 = rt.key(76);
    k1153.path(a0);
    k1153.path(a1);
    k1153.path(a2);
    k1153.space(rt, b0);
    if let Some(v) = rt.look(&k1153) {
        return v;
    }
    rt.enter();
    let s1156 = zp::res(b0, &i.l[1]);
    let p1161 = zp::cat_path(a0, &i.k[1]);
    let s1155 = {
      let mut acc1159 = zp::Acc::new();
      for (h1157, t1158) in zp::groups(&s1156) {
        rt.tick();
        let s1162 = r75(rt, i, &p1161, a1, a2, &t1158);
        acc1159.add(s1162);
      }
      acc1159.done()
    };
    let s1164 = zp::raf(b0, &i.l[1]);
    let s1163 = {
      let mut acc1167 = zp::Acc::new();
      for (h1165, t1166) in zp::groups(&s1164) {
        rt.tick();
        let hp1169 = [h1165];
        let p1170 = zp::cat_path(a0, &hp1169);
        let s1171 = r84(rt, i, &p1170, a1, a2, &t1166);
        acc1167.add(s1171);
      }
      acc1167.done()
    };
    let s1172 = zp::union(&s1155, &s1163);
    let res1154 = s1172;
    rt.leave();
    rt.keep(k1153, &res1154);
    res1154
}

fn r77(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1173 = rt.key(77);
    k1173.path(a0);
    k1173.path(a1);
    k1173.path(a2);
    k1173.space(rt, b0);
    if let Some(v) = rt.look(&k1173) {
        return v;
    }
    rt.enter();
    let s1175 = zp::single(a1);
    let s1176 = zp::wrap(&s1175, &i.k[13]);
    let s1177 = zp::single(a2);
    let s1178 = zp::wrap(&s1177, &i.k[10]);
    let s1179 = zp::single(a0);
    let s1180 = zp::wrap(&s1179, &i.k[12]);
    let s1181 = zp::union_all(&[&i.l[13], &s1176, &s1178, &s1180]);
    let res1174 = s1181;
    rt.leave();
    rt.keep(k1173, &res1174);
    res1174
}

fn r78(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1182 = rt.key(78);
    k1182.path(a0);
    k1182.path(a1);
    k1182.path(a2);
    k1182.space(rt, b0);
    if let Some(v) = rt.look(&k1182) {
        return v;
    }
    rt.enter();
    let s1185 = zp::res(b0, &i.l[1]);
    let p1190 = zp::cat_path(a0, &i.k[1]);
    let s1184 = {
      let mut acc1188 = zp::Acc::new();
      for (h1186, t1187) in zp::groups(&s1185) {
        rt.tick();
        let s1191 = r77(rt, i, &p1190, a1, a2, &t1187);
        acc1188.add(s1191);
      }
      acc1188.done()
    };
    let s1193 = zp::raf(b0, &i.l[1]);
    let s1192 = {
      let mut acc1196 = zp::Acc::new();
      for (h1194, t1195) in zp::groups(&s1193) {
        rt.tick();
        let hp1198 = [h1194];
        let p1199 = zp::cat_path(a0, &hp1198);
        let s1200 = r85(rt, i, &p1199, a1, a2, &t1195);
        acc1196.add(s1200);
      }
      acc1196.done()
    };
    let s1201 = zp::union(&s1184, &s1192);
    let res1183 = s1201;
    rt.leave();
    rt.keep(k1182, &res1183);
    res1183
}

fn r79(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1202 = rt.key(79);
    k1202.path(a0);
    k1202.path(a1);
    k1202.path(a2);
    k1202.space(rt, b0);
    if let Some(v) = rt.look(&k1202) {
        return v;
    }
    rt.enter();
    let s1204 = zp::single(a2);
    let s1205 = zp::wrap(&s1204, &i.k[13]);
    let s1206 = zp::single(a1);
    let s1207 = zp::wrap(&s1206, &i.k[10]);
    let s1208 = zp::single(a0);
    let s1209 = zp::wrap(&s1208, &i.k[11]);
    let s1210 = zp::union_all(&[&i.l[14], &s1205, &s1207, &s1209]);
    let res1203 = s1210;
    rt.leave();
    rt.keep(k1202, &res1203);
    res1203
}

fn r80(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1211 = rt.key(80);
    k1211.path(a0);
    k1211.path(a1);
    k1211.path(a2);
    k1211.space(rt, b0);
    if let Some(v) = rt.look(&k1211) {
        return v;
    }
    rt.enter();
    let s1214 = zp::res(b0, &i.l[1]);
    let p1219 = zp::cat_path(a0, &i.k[1]);
    let s1213 = {
      let mut acc1217 = zp::Acc::new();
      for (h1215, t1216) in zp::groups(&s1214) {
        rt.tick();
        let s1220 = r79(rt, i, &p1219, a1, a2, &t1216);
        acc1217.add(s1220);
      }
      acc1217.done()
    };
    let s1222 = zp::raf(b0, &i.l[1]);
    let s1221 = {
      let mut acc1225 = zp::Acc::new();
      for (h1223, t1224) in zp::groups(&s1222) {
        rt.tick();
        let hp1227 = [h1223];
        let p1228 = zp::cat_path(a0, &hp1227);
        let s1229 = r86(rt, i, &p1228, a1, a2, &t1224);
        acc1225.add(s1229);
      }
      acc1225.done()
    };
    let s1230 = zp::union(&s1213, &s1221);
    let res1212 = s1230;
    rt.leave();
    rt.keep(k1211, &res1212);
    res1212
}

fn r81(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1231 = rt.key(81);
    k1231.path(a0);
    k1231.space(rt, b0);
    if let Some(v) = rt.look(&k1231) {
        return v;
    }
    rt.enter();
    let s1234 = zp::res(b0, &i.l[1]);
    let p1239 = zp::cat_path(a0, &i.k[1]);
    let s1233 = {
      let mut acc1237 = zp::Acc::new();
      for (h1235, t1236) in zp::groups(&s1234) {
        rt.tick();
        let s1240 = r87(rt, i, &p1239, &t1236);
        acc1237.add(s1240);
      }
      acc1237.done()
    };
    let s1242 = zp::raf(b0, &i.l[1]);
    let s1241 = {
      let mut acc1245 = zp::Acc::new();
      for (h1243, t1244) in zp::groups(&s1242) {
        rt.tick();
        let hp1247 = [h1243];
        let p1248 = zp::cat_path(a0, &hp1247);
        let s1249 = r88(rt, i, &p1248, &t1244);
        acc1245.add(s1249);
      }
      acc1245.done()
    };
    let s1250 = zp::union(&s1233, &s1241);
    let res1232 = s1250;
    rt.leave();
    rt.keep(k1231, &res1232);
    res1232
}

fn r82(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1251 = rt.key(82);
    k1251.path(a0);
    k1251.path(a1);
    k1251.space(rt, b0);
    if let Some(v) = rt.look(&k1251) {
        return v;
    }
    rt.enter();
    let s1254 = zp::res(b0, &i.l[1]);
    let p1259 = zp::cat_path(a0, &i.k[1]);
    let s1253 = {
      let mut acc1257 = zp::Acc::new();
      for (h1255, t1256) in zp::groups(&s1254) {
        rt.tick();
        let s1260 = r71(rt, i, &p1259, a1, &t1256);
        acc1257.add(s1260);
      }
      acc1257.done()
    };
    let res1252 = s1253;
    rt.leave();
    rt.keep(k1251, &res1252);
    res1252
}

fn r83(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1261 = rt.key(83);
    k1261.path(a0);
    k1261.path(a1);
    k1261.path(a2);
    k1261.space(rt, b0);
    if let Some(v) = rt.look(&k1261) {
        return v;
    }
    rt.enter();
    let s1264 = zp::res(b0, &i.l[1]);
    let p1269 = zp::cat_path(a0, &i.k[1]);
    let s1263 = {
      let mut acc1267 = zp::Acc::new();
      for (h1265, t1266) in zp::groups(&s1264) {
        rt.tick();
        let s1270 = r73(rt, i, &p1269, a1, a2, &t1266);
        acc1267.add(s1270);
      }
      acc1267.done()
    };
    let res1262 = s1263;
    rt.leave();
    rt.keep(k1261, &res1262);
    res1262
}

fn r84(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1271 = rt.key(84);
    k1271.path(a0);
    k1271.path(a1);
    k1271.path(a2);
    k1271.space(rt, b0);
    if let Some(v) = rt.look(&k1271) {
        return v;
    }
    rt.enter();
    let s1274 = zp::res(b0, &i.l[1]);
    let p1279 = zp::cat_path(a0, &i.k[1]);
    let s1273 = {
      let mut acc1277 = zp::Acc::new();
      for (h1275, t1276) in zp::groups(&s1274) {
        rt.tick();
        let s1280 = r75(rt, i, &p1279, a1, a2, &t1276);
        acc1277.add(s1280);
      }
      acc1277.done()
    };
    let res1272 = s1273;
    rt.leave();
    rt.keep(k1271, &res1272);
    res1272
}

fn r85(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1281 = rt.key(85);
    k1281.path(a0);
    k1281.path(a1);
    k1281.path(a2);
    k1281.space(rt, b0);
    if let Some(v) = rt.look(&k1281) {
        return v;
    }
    rt.enter();
    let s1284 = zp::res(b0, &i.l[1]);
    let p1289 = zp::cat_path(a0, &i.k[1]);
    let s1283 = {
      let mut acc1287 = zp::Acc::new();
      for (h1285, t1286) in zp::groups(&s1284) {
        rt.tick();
        let s1290 = r77(rt, i, &p1289, a1, a2, &t1286);
        acc1287.add(s1290);
      }
      acc1287.done()
    };
    let res1282 = s1283;
    rt.leave();
    rt.keep(k1281, &res1282);
    res1282
}

fn r86(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1291 = rt.key(86);
    k1291.path(a0);
    k1291.path(a1);
    k1291.path(a2);
    k1291.space(rt, b0);
    if let Some(v) = rt.look(&k1291) {
        return v;
    }
    rt.enter();
    let s1294 = zp::res(b0, &i.l[1]);
    let p1299 = zp::cat_path(a0, &i.k[1]);
    let s1293 = {
      let mut acc1297 = zp::Acc::new();
      for (h1295, t1296) in zp::groups(&s1294) {
        rt.tick();
        let s1300 = r79(rt, i, &p1299, a1, a2, &t1296);
        acc1297.add(s1300);
      }
      acc1297.done()
    };
    let res1292 = s1293;
    rt.leave();
    rt.keep(k1291, &res1292);
    res1292
}

fn r87(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s1303 = zp::single(a0);
    let res1302 = s1303;
    res1302
}

fn r88(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1304 = rt.key(87);
    k1304.path(a0);
    k1304.space(rt, b0);
    if let Some(v) = rt.look(&k1304) {
        return v;
    }
    rt.enter();
    let s1307 = zp::res(b0, &i.l[1]);
    let p1312 = zp::cat_path(a0, &i.k[1]);
    let s1306 = {
      let mut acc1310 = zp::Acc::new();
      for (h1308, t1309) in zp::groups(&s1307) {
        rt.tick();
        let s1313 = r87(rt, i, &p1312, &t1309);
        acc1310.add(s1313);
      }
      acc1310.done()
    };
    let s1315 = zp::raf(b0, &i.l[1]);
    let s1314 = {
      let mut acc1318 = zp::Acc::new();
      for (h1316, t1317) in zp::groups(&s1315) {
        rt.tick();
        let hp1320 = [h1316];
        let p1321 = zp::cat_path(a0, &hp1320);
        let s1322 = r89(rt, i, &p1321, &t1317);
        acc1318.add(s1322);
      }
      acc1318.done()
    };
    let s1323 = zp::union(&s1306, &s1314);
    let res1305 = s1323;
    rt.leave();
    rt.keep(k1304, &res1305);
    res1305
}

fn r89(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1324 = rt.key(88);
    k1324.path(a0);
    k1324.space(rt, b0);
    if let Some(v) = rt.look(&k1324) {
        return v;
    }
    rt.enter();
    let s1327 = zp::res(b0, &i.l[1]);
    let p1332 = zp::cat_path(a0, &i.k[1]);
    let s1326 = {
      let mut acc1330 = zp::Acc::new();
      for (h1328, t1329) in zp::groups(&s1327) {
        rt.tick();
        let s1333 = r87(rt, i, &p1332, &t1329);
        acc1330.add(s1333);
      }
      acc1330.done()
    };
    let res1325 = s1326;
    rt.leave();
    rt.keep(k1324, &res1325);
    res1325
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = {
      let mut cur2 = i.l[0].clone();
      loop {
        rt.tick();
        let step3 = {
          let s4 = r0(rt, i, &i.k[0], &cur2);
          let s5 = zp::union(&cur2, &s4);
          s5
        };
        if !zp::grow(&mut cur2, step3) {
          break;
        }
      }
      cur2
    };
    s1
}
// inputs: K 14, L 15, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "7dbd49cc9565bdf33f49", run: p0::run, consts: 14, lits: 15, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
