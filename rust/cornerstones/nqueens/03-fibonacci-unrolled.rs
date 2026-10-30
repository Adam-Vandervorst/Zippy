// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key ffa6f2eef70b6c21eaba
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.1.1"
//   K[2] = "0"
//   K[3] = "1"
//   K[4] = "0.0.0.1.1"
//   K[5] = "0.0.1.1"
//   K[6] = "0.1.0.1.1"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 1 paths
//   L[3] = a literal, 16 paths
//   L[4] = a literal, 10 paths
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k23 = rt.key(1);
    k23.path(a0);
    k23.space(rt, b0);
    if let Some(v) = rt.look(&k23) {
        return v;
    }
    rt.enter();
    let s26 = zp::res(b0, &i.l[1]);
    let p31 = zp::cat_path(a0, &i.k[2]);
    let s25 = {
      let mut acc29 = zp::Acc::new();
      for (h27, t28) in zp::groups(&s26) {
        rt.tick();
        let s32 = r5(rt, i, &p31, &t28);
        acc29.add(s32);
      }
      acc29.done()
    };
    let s34 = zp::res(b0, &i.l[2]);
    let p39 = zp::cat_path(a0, &i.k[3]);
    let s33 = {
      let mut acc37 = zp::Acc::new();
      for (h35, t36) in zp::groups(&s34) {
        rt.tick();
        let s40 = r6(rt, i, &p39, &t36);
        acc37.add(s40);
      }
      acc37.done()
    };
    let s41 = zp::union(&s25, &s33);
    let res24 = s41;
    rt.leave();
    rt.keep(k23, &res24);
    res24
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k42 = rt.key(2);
    k42.path(a0);
    k42.space(rt, b0);
    if let Some(v) = rt.look(&k42) {
        return v;
    }
    rt.enter();
    let s45 = zp::res(b0, &i.l[1]);
    let p50 = zp::cat_path(a0, &i.k[2]);
    let s44 = {
      let mut acc48 = zp::Acc::new();
      for (h46, t47) in zp::groups(&s45) {
        rt.tick();
        let s51 = r7(rt, i, &p50, &t47);
        acc48.add(s51);
      }
      acc48.done()
    };
    let s53 = zp::res(b0, &i.l[2]);
    let p58 = zp::cat_path(a0, &i.k[3]);
    let s52 = {
      let mut acc56 = zp::Acc::new();
      for (h54, t55) in zp::groups(&s53) {
        rt.tick();
        let s59 = r8(rt, i, &p58, &t55);
        acc56.add(s59);
      }
      acc56.done()
    };
    let s60 = zp::union(&s44, &s52);
    let res43 = s60;
    rt.leave();
    rt.keep(k42, &res43);
    res43
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k61 = rt.key(3);
    k61.path(a0);
    k61.space(rt, b0);
    if let Some(v) = rt.look(&k61) {
        return v;
    }
    rt.enter();
    let s64 = zp::res(b0, &i.l[1]);
    let p69 = zp::cat_path(a0, &i.k[2]);
    let s63 = {
      let mut acc67 = zp::Acc::new();
      for (h65, t66) in zp::groups(&s64) {
        rt.tick();
        let s70 = r9(rt, i, &p69, &t66);
        acc67.add(s70);
      }
      acc67.done()
    };
    let s72 = zp::res(b0, &i.l[2]);
    let p77 = zp::cat_path(a0, &i.k[3]);
    let s71 = {
      let mut acc75 = zp::Acc::new();
      for (h73, t74) in zp::groups(&s72) {
        rt.tick();
        let s78 = r10(rt, i, &p77, &t74);
        acc75.add(s78);
      }
      acc75.done()
    };
    let s79 = zp::union(&s63, &s71);
    let res62 = s79;
    rt.leave();
    rt.keep(k61, &res62);
    res62
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k80 = rt.key(4);
    k80.path(a0);
    k80.space(rt, b0);
    if let Some(v) = rt.look(&k80) {
        return v;
    }
    rt.enter();
    let s83 = zp::res(b0, &i.l[1]);
    let p88 = zp::cat_path(a0, &i.k[2]);
    let s82 = {
      let mut acc86 = zp::Acc::new();
      for (h84, t85) in zp::groups(&s83) {
        rt.tick();
        let s89 = r11(rt, i, &p88, &t85);
        acc86.add(s89);
      }
      acc86.done()
    };
    let s91 = zp::res(b0, &i.l[2]);
    let p96 = zp::cat_path(a0, &i.k[3]);
    let s90 = {
      let mut acc94 = zp::Acc::new();
      for (h92, t93) in zp::groups(&s91) {
        rt.tick();
        let s97 = r12(rt, i, &p96, &t93);
        acc94.add(s97);
      }
      acc94.done()
    };
    let s98 = zp::union(&s82, &s90);
    let res81 = s98;
    rt.leave();
    rt.keep(k80, &res81);
    res81
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k99 = rt.key(5);
    k99.path(a0);
    k99.space(rt, b0);
    if let Some(v) = rt.look(&k99) {
        return v;
    }
    rt.enter();
    let s102 = zp::res(b0, &i.l[1]);
    let p107 = zp::cat_path(a0, &i.k[2]);
    let s101 = {
      let mut acc105 = zp::Acc::new();
      for (h103, t104) in zp::groups(&s102) {
        rt.tick();
        let s108 = r11(rt, i, &p107, &t104);
        acc105.add(s108);
      }
      acc105.done()
    };
    let s110 = zp::res(b0, &i.l[2]);
    let p115 = zp::cat_path(a0, &i.k[3]);
    let s109 = {
      let mut acc113 = zp::Acc::new();
      for (h111, t112) in zp::groups(&s110) {
        rt.tick();
        let s116 = r13(rt, i, &p115, &t112);
        acc113.add(s116);
      }
      acc113.done()
    };
    let s117 = zp::union(&s101, &s109);
    let res100 = s117;
    rt.leave();
    rt.keep(k99, &res100);
    res100
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k118 = rt.key(6);
    k118.path(a0);
    k118.space(rt, b0);
    if let Some(v) = rt.look(&k118) {
        return v;
    }
    rt.enter();
    let s121 = zp::res(b0, &i.l[1]);
    let p126 = zp::cat_path(a0, &i.k[2]);
    let s120 = {
      let mut acc124 = zp::Acc::new();
      for (h122, t123) in zp::groups(&s121) {
        rt.tick();
        let s127 = r14(rt, i, &p126, &t123);
        acc124.add(s127);
      }
      acc124.done()
    };
    let s129 = zp::res(b0, &i.l[2]);
    let p134 = zp::cat_path(a0, &i.k[3]);
    let s128 = {
      let mut acc132 = zp::Acc::new();
      for (h130, t131) in zp::groups(&s129) {
        rt.tick();
        let s135 = r15(rt, i, &p134, &t131);
        acc132.add(s135);
      }
      acc132.done()
    };
    let s136 = zp::union(&s120, &s128);
    let res119 = s136;
    rt.leave();
    rt.keep(k118, &res119);
    res119
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k137 = rt.key(7);
    k137.path(a0);
    k137.space(rt, b0);
    if let Some(v) = rt.look(&k137) {
        return v;
    }
    rt.enter();
    let s140 = zp::res(b0, &i.l[1]);
    let p145 = zp::cat_path(a0, &i.k[2]);
    let s139 = {
      let mut acc143 = zp::Acc::new();
      for (h141, t142) in zp::groups(&s140) {
        rt.tick();
        let s146 = r14(rt, i, &p145, &t142);
        acc143.add(s146);
      }
      acc143.done()
    };
    let s148 = zp::res(b0, &i.l[2]);
    let p153 = zp::cat_path(a0, &i.k[3]);
    let s147 = {
      let mut acc151 = zp::Acc::new();
      for (h149, t150) in zp::groups(&s148) {
        rt.tick();
        let s154 = r16(rt, i, &p153, &t150);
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

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k156 = rt.key(8);
    k156.path(a0);
    k156.space(rt, b0);
    if let Some(v) = rt.look(&k156) {
        return v;
    }
    rt.enter();
    let s159 = zp::res(b0, &i.l[1]);
    let p164 = zp::cat_path(a0, &i.k[2]);
    let s158 = {
      let mut acc162 = zp::Acc::new();
      for (h160, t161) in zp::groups(&s159) {
        rt.tick();
        let s165 = r17(rt, i, &p164, &t161);
        acc162.add(s165);
      }
      acc162.done()
    };
    let s167 = zp::res(b0, &i.l[2]);
    let p172 = zp::cat_path(a0, &i.k[3]);
    let s166 = {
      let mut acc170 = zp::Acc::new();
      for (h168, t169) in zp::groups(&s167) {
        rt.tick();
        let s173 = r18(rt, i, &p172, &t169);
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

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k175 = rt.key(9);
    k175.path(a0);
    k175.space(rt, b0);
    if let Some(v) = rt.look(&k175) {
        return v;
    }
    rt.enter();
    let s178 = zp::res(b0, &i.l[1]);
    let p183 = zp::cat_path(a0, &i.k[2]);
    let s177 = {
      let mut acc181 = zp::Acc::new();
      for (h179, t180) in zp::groups(&s178) {
        rt.tick();
        let s184 = r17(rt, i, &p183, &t180);
        acc181.add(s184);
      }
      acc181.done()
    };
    let s186 = zp::res(b0, &i.l[2]);
    let p191 = zp::cat_path(a0, &i.k[3]);
    let s185 = {
      let mut acc189 = zp::Acc::new();
      for (h187, t188) in zp::groups(&s186) {
        rt.tick();
        let s192 = r19(rt, i, &p191, &t188);
        acc189.add(s192);
      }
      acc189.done()
    };
    let s193 = zp::union(&s177, &s185);
    let res176 = s193;
    rt.leave();
    rt.keep(k175, &res176);
    res176
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k194 = rt.key(10);
    k194.path(a0);
    k194.space(rt, b0);
    if let Some(v) = rt.look(&k194) {
        return v;
    }
    rt.enter();
    let s197 = zp::res(b0, &i.l[1]);
    let p202 = zp::cat_path(a0, &i.k[2]);
    let s196 = {
      let mut acc200 = zp::Acc::new();
      for (h198, t199) in zp::groups(&s197) {
        rt.tick();
        let s203 = r20(rt, i, &p202, &t199);
        acc200.add(s203);
      }
      acc200.done()
    };
    let s205 = zp::res(b0, &i.l[2]);
    let p210 = zp::cat_path(a0, &i.k[3]);
    let s204 = {
      let mut acc208 = zp::Acc::new();
      for (h206, t207) in zp::groups(&s205) {
        rt.tick();
        let s211 = r21(rt, i, &p210, &t207);
        acc208.add(s211);
      }
      acc208.done()
    };
    let s212 = zp::union(&s196, &s204);
    let res195 = s212;
    rt.leave();
    rt.keep(k194, &res195);
    res195
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k213 = rt.key(11);
    k213.path(a0);
    k213.space(rt, b0);
    if let Some(v) = rt.look(&k213) {
        return v;
    }
    rt.enter();
    let s216 = zp::res(b0, &i.l[1]);
    let p221 = zp::cat_path(a0, &i.k[2]);
    let s215 = {
      let mut acc219 = zp::Acc::new();
      for (h217, t218) in zp::groups(&s216) {
        rt.tick();
        let s222 = r20(rt, i, &p221, &t218);
        acc219.add(s222);
      }
      acc219.done()
    };
    let s224 = zp::res(b0, &i.l[2]);
    let p229 = zp::cat_path(a0, &i.k[3]);
    let s223 = {
      let mut acc227 = zp::Acc::new();
      for (h225, t226) in zp::groups(&s224) {
        rt.tick();
        let s230 = r22(rt, i, &p229, &t226);
        acc227.add(s230);
      }
      acc227.done()
    };
    let s231 = zp::union(&s215, &s223);
    let res214 = s231;
    rt.leave();
    rt.keep(k213, &res214);
    res214
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k232 = rt.key(12);
    k232.path(a0);
    k232.space(rt, b0);
    if let Some(v) = rt.look(&k232) {
        return v;
    }
    rt.enter();
    let s235 = zp::res(b0, &i.l[1]);
    let p240 = zp::cat_path(a0, &i.k[2]);
    let s234 = {
      let mut acc238 = zp::Acc::new();
      for (h236, t237) in zp::groups(&s235) {
        rt.tick();
        let s241 = r23(rt, i, &p240, &t237);
        acc238.add(s241);
      }
      acc238.done()
    };
    let s243 = zp::res(b0, &i.l[2]);
    let p248 = zp::cat_path(a0, &i.k[3]);
    let s242 = {
      let mut acc246 = zp::Acc::new();
      for (h244, t245) in zp::groups(&s243) {
        rt.tick();
        let s249 = r24(rt, i, &p248, &t245);
        acc246.add(s249);
      }
      acc246.done()
    };
    let s250 = zp::union(&s234, &s242);
    let res233 = s250;
    rt.leave();
    rt.keep(k232, &res233);
    res233
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k251 = rt.key(13);
    k251.path(a0);
    k251.space(rt, b0);
    if let Some(v) = rt.look(&k251) {
        return v;
    }
    rt.enter();
    let s254 = zp::res(b0, &i.l[1]);
    let p259 = zp::cat_path(a0, &i.k[2]);
    let s253 = {
      let mut acc257 = zp::Acc::new();
      for (h255, t256) in zp::groups(&s254) {
        rt.tick();
        let s260 = r23(rt, i, &p259, &t256);
        acc257.add(s260);
      }
      acc257.done()
    };
    let s262 = zp::res(b0, &i.l[2]);
    let p267 = zp::cat_path(a0, &i.k[3]);
    let s261 = {
      let mut acc265 = zp::Acc::new();
      for (h263, t264) in zp::groups(&s262) {
        rt.tick();
        let s268 = r13(rt, i, &p267, &t264);
        acc265.add(s268);
      }
      acc265.done()
    };
    let s269 = zp::union(&s253, &s261);
    let res252 = s269;
    rt.leave();
    rt.keep(k251, &res252);
    res252
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k270 = rt.key(14);
    k270.path(a0);
    k270.space(rt, b0);
    if let Some(v) = rt.look(&k270) {
        return v;
    }
    rt.enter();
    let s273 = zp::res(b0, &i.l[1]);
    let p278 = zp::cat_path(&i.k[0], &i.k[2]);
    let s272 = {
      let mut acc276 = zp::Acc::new();
      for (h274, t275) in zp::groups(&s273) {
        rt.tick();
        let s279 = r25(rt, i, &p278, a0, &t275);
        acc276.add(s279);
      }
      acc276.done()
    };
    let s281 = zp::res(b0, &i.l[2]);
    let p286 = zp::cat_path(&i.k[0], &i.k[3]);
    let s280 = {
      let mut acc284 = zp::Acc::new();
      for (h282, t283) in zp::groups(&s281) {
        rt.tick();
        let s287 = r26(rt, i, &p286, a0, &t283);
        acc284.add(s287);
      }
      acc284.done()
    };
    let s288 = zp::union(&s272, &s280);
    let res271 = s288;
    rt.leave();
    rt.keep(k270, &res271);
    res271
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k289 = rt.key(15);
    k289.path(a0);
    k289.space(rt, b0);
    if let Some(v) = rt.look(&k289) {
        return v;
    }
    rt.enter();
    let s292 = zp::res(b0, &i.l[1]);
    let p297 = zp::cat_path(a0, &i.k[2]);
    let s291 = {
      let mut acc295 = zp::Acc::new();
      for (h293, t294) in zp::groups(&s292) {
        rt.tick();
        let s298 = r27(rt, i, &p297, &t294);
        acc295.add(s298);
      }
      acc295.done()
    };
    let s300 = zp::res(b0, &i.l[2]);
    let p305 = zp::cat_path(a0, &i.k[3]);
    let s299 = {
      let mut acc303 = zp::Acc::new();
      for (h301, t302) in zp::groups(&s300) {
        rt.tick();
        let s306 = r28(rt, i, &p305, &t302);
        acc303.add(s306);
      }
      acc303.done()
    };
    let s307 = zp::union(&s291, &s299);
    let res290 = s307;
    rt.leave();
    rt.keep(k289, &res290);
    res290
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k308 = rt.key(16);
    k308.path(a0);
    k308.space(rt, b0);
    if let Some(v) = rt.look(&k308) {
        return v;
    }
    rt.enter();
    let s311 = zp::res(b0, &i.l[1]);
    let p316 = zp::cat_path(a0, &i.k[2]);
    let s310 = {
      let mut acc314 = zp::Acc::new();
      for (h312, t313) in zp::groups(&s311) {
        rt.tick();
        let s317 = r27(rt, i, &p316, &t313);
        acc314.add(s317);
      }
      acc314.done()
    };
    let s319 = zp::res(b0, &i.l[2]);
    let p324 = zp::cat_path(a0, &i.k[3]);
    let s318 = {
      let mut acc322 = zp::Acc::new();
      for (h320, t321) in zp::groups(&s319) {
        rt.tick();
        let s325 = r16(rt, i, &p324, &t321);
        acc322.add(s325);
      }
      acc322.done()
    };
    let s326 = zp::union(&s310, &s318);
    let res309 = s326;
    rt.leave();
    rt.keep(k308, &res309);
    res309
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k327 = rt.key(17);
    k327.path(a0);
    k327.space(rt, b0);
    if let Some(v) = rt.look(&k327) {
        return v;
    }
    rt.enter();
    let s329 = r29(rt, i, a0, &i.k[4], &i.k[1]);
    let s330 = zp::wrap(&s329, &i.k[0]);
    let s331 = zp::wrap(&s330, a0);
    let res328 = s331;
    rt.leave();
    rt.keep(k327, &res328);
    res328
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k332 = rt.key(18);
    k332.path(a0);
    k332.space(rt, b0);
    if let Some(v) = rt.look(&k332) {
        return v;
    }
    rt.enter();
    let s335 = zp::res(b0, &i.l[1]);
    let p340 = zp::cat_path(a0, &i.k[2]);
    let s334 = {
      let mut acc338 = zp::Acc::new();
      for (h336, t337) in zp::groups(&s335) {
        rt.tick();
        let s341 = r30(rt, i, &p340, &t337);
        acc338.add(s341);
      }
      acc338.done()
    };
    let s343 = zp::res(b0, &i.l[2]);
    let p348 = zp::cat_path(a0, &i.k[3]);
    let s342 = {
      let mut acc346 = zp::Acc::new();
      for (h344, t345) in zp::groups(&s343) {
        rt.tick();
        let s349 = r31(rt, i, &p348, &t345);
        acc346.add(s349);
      }
      acc346.done()
    };
    let s350 = zp::union(&s334, &s342);
    let res333 = s350;
    rt.leave();
    rt.keep(k332, &res333);
    res333
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k351 = rt.key(19);
    k351.path(a0);
    k351.space(rt, b0);
    if let Some(v) = rt.look(&k351) {
        return v;
    }
    rt.enter();
    let s354 = zp::res(b0, &i.l[1]);
    let p359 = zp::cat_path(a0, &i.k[2]);
    let s353 = {
      let mut acc357 = zp::Acc::new();
      for (h355, t356) in zp::groups(&s354) {
        rt.tick();
        let s360 = r30(rt, i, &p359, &t356);
        acc357.add(s360);
      }
      acc357.done()
    };
    let s362 = zp::res(b0, &i.l[2]);
    let p367 = zp::cat_path(a0, &i.k[3]);
    let s361 = {
      let mut acc365 = zp::Acc::new();
      for (h363, t364) in zp::groups(&s362) {
        rt.tick();
        let s368 = r19(rt, i, &p367, &t364);
        acc365.add(s368);
      }
      acc365.done()
    };
    let s369 = zp::union(&s353, &s361);
    let res352 = s369;
    rt.leave();
    rt.keep(k351, &res352);
    res352
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k370 = rt.key(20);
    k370.path(a0);
    k370.space(rt, b0);
    if let Some(v) = rt.look(&k370) {
        return v;
    }
    rt.enter();
    let s372 = zp::unwrap(&i.l[0], &i.k[1]);
    let s373 = zp::unwrap(b0, &i.k[5]);
    let s374 = zp::sub(&s372, &s373);
    let s375 = r32(rt, i, &i.k[0], a0, &s374, b0);
    let res371 = s375;
    rt.leave();
    rt.keep(k370, &res371);
    res371
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k376 = rt.key(21);
    k376.path(a0);
    k376.space(rt, b0);
    if let Some(v) = rt.look(&k376) {
        return v;
    }
    rt.enter();
    let s379 = zp::res(b0, &i.l[1]);
    let p384 = zp::cat_path(a0, &i.k[2]);
    let s378 = {
      let mut acc382 = zp::Acc::new();
      for (h380, t381) in zp::groups(&s379) {
        rt.tick();
        let s385 = r33(rt, i, &p384, &t381);
        acc382.add(s385);
      }
      acc382.done()
    };
    let s387 = zp::res(b0, &i.l[2]);
    let p392 = zp::cat_path(a0, &i.k[3]);
    let s386 = {
      let mut acc390 = zp::Acc::new();
      for (h388, t389) in zp::groups(&s387) {
        rt.tick();
        let s393 = r34(rt, i, &p392, &t389);
        acc390.add(s393);
      }
      acc390.done()
    };
    let s394 = zp::union(&s378, &s386);
    let res377 = s394;
    rt.leave();
    rt.keep(k376, &res377);
    res377
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k395 = rt.key(22);
    k395.path(a0);
    k395.space(rt, b0);
    if let Some(v) = rt.look(&k395) {
        return v;
    }
    rt.enter();
    let s398 = zp::res(b0, &i.l[1]);
    let p403 = zp::cat_path(a0, &i.k[2]);
    let s397 = {
      let mut acc401 = zp::Acc::new();
      for (h399, t400) in zp::groups(&s398) {
        rt.tick();
        let s404 = r33(rt, i, &p403, &t400);
        acc401.add(s404);
      }
      acc401.done()
    };
    let s406 = zp::res(b0, &i.l[2]);
    let p411 = zp::cat_path(a0, &i.k[3]);
    let s405 = {
      let mut acc409 = zp::Acc::new();
      for (h407, t408) in zp::groups(&s406) {
        rt.tick();
        let s412 = r22(rt, i, &p411, &t408);
        acc409.add(s412);
      }
      acc409.done()
    };
    let s413 = zp::union(&s397, &s405);
    let res396 = s413;
    rt.leave();
    rt.keep(k395, &res396);
    res396
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k414 = rt.key(23);
    k414.path(a0);
    k414.space(rt, b0);
    if let Some(v) = rt.look(&k414) {
        return v;
    }
    rt.enter();
    let s416 = r35(rt, i, &i.k[0], a0, b0);
    let res415 = s416;
    rt.leave();
    rt.keep(k414, &res415);
    res415
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k417 = rt.key(24);
    k417.path(a0);
    k417.space(rt, b0);
    if let Some(v) = rt.look(&k417) {
        return v;
    }
    rt.enter();
    let s420 = zp::res(b0, &i.l[1]);
    let p425 = zp::cat_path(a0, &i.k[2]);
    let s419 = {
      let mut acc423 = zp::Acc::new();
      for (h421, t422) in zp::groups(&s420) {
        rt.tick();
        let s426 = r36(rt, i, &p425, &t422);
        acc423.add(s426);
      }
      acc423.done()
    };
    let s428 = zp::res(b0, &i.l[2]);
    let p433 = zp::cat_path(a0, &i.k[3]);
    let s427 = {
      let mut acc431 = zp::Acc::new();
      for (h429, t430) in zp::groups(&s428) {
        rt.tick();
        let s434 = r37(rt, i, &p433, &t430);
        acc431.add(s434);
      }
      acc431.done()
    };
    let s435 = zp::union(&s419, &s427);
    let res418 = s435;
    rt.leave();
    rt.keep(k417, &res418);
    res418
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k436 = rt.key(25);
    k436.path(a0);
    k436.space(rt, b0);
    if let Some(v) = rt.look(&k436) {
        return v;
    }
    rt.enter();
    let s439 = zp::res(b0, &i.l[1]);
    let p444 = zp::cat_path(a0, &i.k[2]);
    let s438 = {
      let mut acc442 = zp::Acc::new();
      for (h440, t441) in zp::groups(&s439) {
        rt.tick();
        let s445 = r36(rt, i, &p444, &t441);
        acc442.add(s445);
      }
      acc442.done()
    };
    let s447 = zp::res(b0, &i.l[2]);
    let p452 = zp::cat_path(a0, &i.k[3]);
    let s446 = {
      let mut acc450 = zp::Acc::new();
      for (h448, t449) in zp::groups(&s447) {
        rt.tick();
        let s453 = r13(rt, i, &p452, &t449);
        acc450.add(s453);
      }
      acc450.done()
    };
    let s454 = zp::union(&s438, &s446);
    let res437 = s454;
    rt.leave();
    rt.keep(k436, &res437);
    res437
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k455 = rt.key(26);
    k455.path(a0);
    k455.path(a1);
    k455.space(rt, b0);
    if let Some(v) = rt.look(&k455) {
        return v;
    }
    rt.enter();
    let s458 = zp::res(b0, &i.l[1]);
    let p463 = zp::cat_path(a0, &i.k[2]);
    let s457 = {
      let mut acc461 = zp::Acc::new();
      for (h459, t460) in zp::groups(&s458) {
        rt.tick();
        let s464 = r38(rt, i, &p463, a1, &t460);
        acc461.add(s464);
      }
      acc461.done()
    };
    let s466 = zp::res(b0, &i.l[2]);
    let p471 = zp::cat_path(a0, &i.k[3]);
    let s465 = {
      let mut acc469 = zp::Acc::new();
      for (h467, t468) in zp::groups(&s466) {
        rt.tick();
        let s472 = r39(rt, i, &p471, a1, &t468);
        acc469.add(s472);
      }
      acc469.done()
    };
    let s473 = zp::union(&s457, &s465);
    let res456 = s473;
    rt.leave();
    rt.keep(k455, &res456);
    res456
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k474 = rt.key(27);
    k474.path(a0);
    k474.path(a1);
    k474.space(rt, b0);
    if let Some(v) = rt.look(&k474) {
        return v;
    }
    rt.enter();
    let s477 = zp::res(b0, &i.l[1]);
    let p482 = zp::cat_path(a0, &i.k[2]);
    let s476 = {
      let mut acc480 = zp::Acc::new();
      for (h478, t479) in zp::groups(&s477) {
        rt.tick();
        let s483 = r38(rt, i, &p482, a1, &t479);
        acc480.add(s483);
      }
      acc480.done()
    };
    let s485 = zp::res(b0, &i.l[2]);
    let p490 = zp::cat_path(a0, &i.k[3]);
    let s484 = {
      let mut acc488 = zp::Acc::new();
      for (h486, t487) in zp::groups(&s485) {
        rt.tick();
        let s491 = r40(rt, i, &p490, a1, &t487);
        acc488.add(s491);
      }
      acc488.done()
    };
    let s492 = zp::union(&s476, &s484);
    let res475 = s492;
    rt.leave();
    rt.keep(k474, &res475);
    res475
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k493 = rt.key(28);
    k493.path(a0);
    k493.space(rt, b0);
    if let Some(v) = rt.look(&k493) {
        return v;
    }
    rt.enter();
    let s496 = zp::res(b0, &i.l[1]);
    let p501 = zp::cat_path(a0, &i.k[2]);
    let s495 = {
      let mut acc499 = zp::Acc::new();
      for (h497, t498) in zp::groups(&s496) {
        rt.tick();
        let s502 = r41(rt, i, &p501, &t498);
        acc499.add(s502);
      }
      acc499.done()
    };
    let s504 = zp::res(b0, &i.l[2]);
    let p509 = zp::cat_path(a0, &i.k[3]);
    let s503 = {
      let mut acc507 = zp::Acc::new();
      for (h505, t506) in zp::groups(&s504) {
        rt.tick();
        let s510 = r42(rt, i, &p509, &t506);
        acc507.add(s510);
      }
      acc507.done()
    };
    let s511 = zp::union(&s495, &s503);
    let res494 = s511;
    rt.leave();
    rt.keep(k493, &res494);
    res494
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k512 = rt.key(29);
    k512.path(a0);
    k512.space(rt, b0);
    if let Some(v) = rt.look(&k512) {
        return v;
    }
    rt.enter();
    let s515 = zp::res(b0, &i.l[1]);
    let p520 = zp::cat_path(a0, &i.k[2]);
    let s514 = {
      let mut acc518 = zp::Acc::new();
      for (h516, t517) in zp::groups(&s515) {
        rt.tick();
        let s521 = r41(rt, i, &p520, &t517);
        acc518.add(s521);
      }
      acc518.done()
    };
    let s523 = zp::res(b0, &i.l[2]);
    let p528 = zp::cat_path(a0, &i.k[3]);
    let s522 = {
      let mut acc526 = zp::Acc::new();
      for (h524, t525) in zp::groups(&s523) {
        rt.tick();
        let s529 = r16(rt, i, &p528, &t525);
        acc526.add(s529);
      }
      acc526.done()
    };
    let s530 = zp::union(&s514, &s522);
    let res513 = s530;
    rt.leave();
    rt.keep(k512, &res513);
    res513
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    let mut k531 = rt.key(30);
    k531.path(a0);
    k531.path(a1);
    k531.path(a2);
    if let Some(v) = rt.look(&k531) {
        return v;
    }
    rt.enter();
    let s533 = zp::unwrap(&i.l[0], a2);
    let s534 = zp::cat(&s533, &s533);
    let s536 = zp::res(&s533, &i.l[1]);
    let p541 = zp::cat_path(&i.k[0], &i.k[2]);
    let s535 = {
      let mut acc539 = zp::Acc::new();
      for (h537, t538) in zp::groups(&s536) {
        rt.tick();
        let s542 = r43(rt, i, &p541, a1, a0, &t538);
        acc539.add(s542);
      }
      acc539.done()
    };
    let s543 = zp::inter(&s535, &s534);
    let s545 = zp::res(&s533, &i.l[2]);
    let p550 = zp::cat_path(&i.k[0], &i.k[3]);
    let s544 = {
      let mut acc548 = zp::Acc::new();
      for (h546, t547) in zp::groups(&s545) {
        rt.tick();
        let s551 = r44(rt, i, &p550, a1, a0, &t547);
        acc548.add(s551);
      }
      acc548.done()
    };
    let s552 = zp::inter(&s544, &s534);
    let s553 = zp::union(&s543, &s552);
    let res532 = s553;
    rt.leave();
    rt.keep(k531, &res532);
    res532
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k554 = rt.key(31);
    k554.path(a0);
    k554.space(rt, b0);
    if let Some(v) = rt.look(&k554) {
        return v;
    }
    rt.enter();
    let s557 = zp::res(b0, &i.l[1]);
    let p562 = zp::cat_path(a0, &i.k[2]);
    let s556 = {
      let mut acc560 = zp::Acc::new();
      for (h558, t559) in zp::groups(&s557) {
        rt.tick();
        let s563 = r45(rt, i, &p562, &t559);
        acc560.add(s563);
      }
      acc560.done()
    };
    let s565 = zp::res(b0, &i.l[2]);
    let p570 = zp::cat_path(a0, &i.k[3]);
    let s564 = {
      let mut acc568 = zp::Acc::new();
      for (h566, t567) in zp::groups(&s565) {
        rt.tick();
        let s571 = r46(rt, i, &p570, &t567);
        acc568.add(s571);
      }
      acc568.done()
    };
    let s572 = zp::union(&s556, &s564);
    let res555 = s572;
    rt.leave();
    rt.keep(k554, &res555);
    res555
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k573 = rt.key(32);
    k573.path(a0);
    k573.space(rt, b0);
    if let Some(v) = rt.look(&k573) {
        return v;
    }
    rt.enter();
    let s576 = zp::res(b0, &i.l[1]);
    let p581 = zp::cat_path(a0, &i.k[2]);
    let s575 = {
      let mut acc579 = zp::Acc::new();
      for (h577, t578) in zp::groups(&s576) {
        rt.tick();
        let s582 = r45(rt, i, &p581, &t578);
        acc579.add(s582);
      }
      acc579.done()
    };
    let s584 = zp::res(b0, &i.l[2]);
    let p589 = zp::cat_path(a0, &i.k[3]);
    let s583 = {
      let mut acc587 = zp::Acc::new();
      for (h585, t586) in zp::groups(&s584) {
        rt.tick();
        let s590 = r19(rt, i, &p589, &t586);
        acc587.add(s590);
      }
      acc587.done()
    };
    let s591 = zp::union(&s575, &s583);
    let res574 = s591;
    rt.leave();
    rt.keep(k573, &res574);
    res574
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k592 = rt.key(33);
    k592.path(a0);
    k592.path(a1);
    k592.space(rt, b0);
    k592.space(rt, b1);
    if let Some(v) = rt.look(&k592) {
        return v;
    }
    rt.enter();
    let s595 = zp::res(b0, &i.l[1]);
    let p600 = zp::cat_path(a0, &i.k[2]);
    let s594 = {
      let mut acc598 = zp::Acc::new();
      for (h596, t597) in zp::groups(&s595) {
        rt.tick();
        let s601 = r47(rt, i, &p600, a1, &t597, b1);
        acc598.add(s601);
      }
      acc598.done()
    };
    let s603 = zp::res(b0, &i.l[2]);
    let p608 = zp::cat_path(a0, &i.k[3]);
    let s602 = {
      let mut acc606 = zp::Acc::new();
      for (h604, t605) in zp::groups(&s603) {
        rt.tick();
        let s609 = r48(rt, i, &p608, a1, &t605, b1);
        acc606.add(s609);
      }
      acc606.done()
    };
    let s610 = zp::union(&s594, &s602);
    let res593 = s610;
    rt.leave();
    rt.keep(k592, &res593);
    res593
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k611 = rt.key(34);
    k611.path(a0);
    k611.space(rt, b0);
    if let Some(v) = rt.look(&k611) {
        return v;
    }
    rt.enter();
    let s614 = zp::res(b0, &i.l[1]);
    let p619 = zp::cat_path(a0, &i.k[2]);
    let s613 = {
      let mut acc617 = zp::Acc::new();
      for (h615, t616) in zp::groups(&s614) {
        rt.tick();
        let s620 = r49(rt, i, &p619, &t616);
        acc617.add(s620);
      }
      acc617.done()
    };
    let s622 = zp::res(b0, &i.l[2]);
    let p627 = zp::cat_path(a0, &i.k[3]);
    let s621 = {
      let mut acc625 = zp::Acc::new();
      for (h623, t624) in zp::groups(&s622) {
        rt.tick();
        let s628 = r50(rt, i, &p627, &t624);
        acc625.add(s628);
      }
      acc625.done()
    };
    let s629 = zp::union(&s613, &s621);
    let res612 = s629;
    rt.leave();
    rt.keep(k611, &res612);
    res612
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k630 = rt.key(35);
    k630.path(a0);
    k630.space(rt, b0);
    if let Some(v) = rt.look(&k630) {
        return v;
    }
    rt.enter();
    let s633 = zp::res(b0, &i.l[1]);
    let p638 = zp::cat_path(a0, &i.k[2]);
    let s632 = {
      let mut acc636 = zp::Acc::new();
      for (h634, t635) in zp::groups(&s633) {
        rt.tick();
        let s639 = r49(rt, i, &p638, &t635);
        acc636.add(s639);
      }
      acc636.done()
    };
    let s641 = zp::res(b0, &i.l[2]);
    let p646 = zp::cat_path(a0, &i.k[3]);
    let s640 = {
      let mut acc644 = zp::Acc::new();
      for (h642, t643) in zp::groups(&s641) {
        rt.tick();
        let s647 = r22(rt, i, &p646, &t643);
        acc644.add(s647);
      }
      acc644.done()
    };
    let s648 = zp::union(&s632, &s640);
    let res631 = s648;
    rt.leave();
    rt.keep(k630, &res631);
    res631
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k649 = rt.key(36);
    k649.path(a0);
    k649.path(a1);
    k649.space(rt, b0);
    if let Some(v) = rt.look(&k649) {
        return v;
    }
    rt.enter();
    let s652 = zp::res(b0, &i.l[1]);
    let p657 = zp::cat_path(a0, &i.k[2]);
    let s651 = {
      let mut acc655 = zp::Acc::new();
      for (h653, t654) in zp::groups(&s652) {
        rt.tick();
        let s658 = r51(rt, i, &p657, a1, &t654);
        acc655.add(s658);
      }
      acc655.done()
    };
    let s660 = zp::res(b0, &i.l[2]);
    let p665 = zp::cat_path(a0, &i.k[3]);
    let s659 = {
      let mut acc663 = zp::Acc::new();
      for (h661, t662) in zp::groups(&s660) {
        rt.tick();
        let s666 = r52(rt, i, &p665, a1, &t662);
        acc663.add(s666);
      }
      acc663.done()
    };
    let s667 = zp::union(&s651, &s659);
    let res650 = s667;
    rt.leave();
    rt.keep(k649, &res650);
    res650
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k668 = rt.key(37);
    k668.path(a0);
    k668.space(rt, b0);
    if let Some(v) = rt.look(&k668) {
        return v;
    }
    rt.enter();
    let s671 = zp::res(b0, &i.l[2]);
    let p676 = zp::cat_path(a0, &i.k[3]);
    let s670 = {
      let mut acc674 = zp::Acc::new();
      for (h672, t673) in zp::groups(&s671) {
        rt.tick();
        let s677 = r53(rt, i, &p676, &t673);
        acc674.add(s677);
      }
      acc674.done()
    };
    let res669 = s670;
    rt.leave();
    rt.keep(k668, &res669);
    res669
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k678 = rt.key(38);
    k678.path(a0);
    k678.space(rt, b0);
    if let Some(v) = rt.look(&k678) {
        return v;
    }
    rt.enter();
    let s681 = zp::res(b0, &i.l[2]);
    let p686 = zp::cat_path(a0, &i.k[3]);
    let s680 = {
      let mut acc684 = zp::Acc::new();
      for (h682, t683) in zp::groups(&s681) {
        rt.tick();
        let s687 = r13(rt, i, &p686, &t683);
        acc684.add(s687);
      }
      acc684.done()
    };
    let res679 = s680;
    rt.leave();
    rt.keep(k678, &res679);
    res679
}

fn r38(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k688 = rt.key(39);
    k688.path(a0);
    k688.path(a1);
    k688.space(rt, b0);
    if let Some(v) = rt.look(&k688) {
        return v;
    }
    rt.enter();
    let s691 = zp::res(b0, &i.l[1]);
    let p696 = zp::cat_path(a0, &i.k[2]);
    let s690 = {
      let mut acc694 = zp::Acc::new();
      for (h692, t693) in zp::groups(&s691) {
        rt.tick();
        let s697 = r54(rt, i, &p696, a1, &t693);
        acc694.add(s697);
      }
      acc694.done()
    };
    let s699 = zp::res(b0, &i.l[2]);
    let p704 = zp::cat_path(a0, &i.k[3]);
    let s698 = {
      let mut acc702 = zp::Acc::new();
      for (h700, t701) in zp::groups(&s699) {
        rt.tick();
        let s705 = r55(rt, i, &p704, a1, &t701);
        acc702.add(s705);
      }
      acc702.done()
    };
    let s706 = zp::union(&s690, &s698);
    let res689 = s706;
    rt.leave();
    rt.keep(k688, &res689);
    res689
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k707 = rt.key(40);
    k707.path(a0);
    k707.path(a1);
    k707.space(rt, b0);
    if let Some(v) = rt.look(&k707) {
        return v;
    }
    rt.enter();
    let s710 = zp::res(b0, &i.l[1]);
    let p715 = zp::cat_path(a0, &i.k[2]);
    let s709 = {
      let mut acc713 = zp::Acc::new();
      for (h711, t712) in zp::groups(&s710) {
        rt.tick();
        let s716 = r54(rt, i, &p715, a1, &t712);
        acc713.add(s716);
      }
      acc713.done()
    };
    let s718 = zp::res(b0, &i.l[2]);
    let p723 = zp::cat_path(a0, &i.k[3]);
    let s717 = {
      let mut acc721 = zp::Acc::new();
      for (h719, t720) in zp::groups(&s718) {
        rt.tick();
        let s724 = r40(rt, i, &p723, a1, &t720);
        acc721.add(s724);
      }
      acc721.done()
    };
    let s725 = zp::union(&s709, &s717);
    let res708 = s725;
    rt.leave();
    rt.keep(k707, &res708);
    res708
}

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k726 = rt.key(41);
    k726.path(a0);
    k726.path(a1);
    k726.space(rt, b0);
    if let Some(v) = rt.look(&k726) {
        return v;
    }
    rt.enter();
    let s729 = zp::res(b0, &i.l[1]);
    let p734 = zp::cat_path(&i.k[0], &i.k[2]);
    let s728 = {
      let mut acc732 = zp::Acc::new();
      for (h730, t731) in zp::groups(&s729) {
        rt.tick();
        let s735 = r56(rt, i, &p734, a1, a0, &t731);
        acc732.add(s735);
      }
      acc732.done()
    };
    let s737 = zp::res(b0, &i.l[2]);
    let p742 = zp::cat_path(&i.k[0], &i.k[3]);
    let s736 = {
      let mut acc740 = zp::Acc::new();
      for (h738, t739) in zp::groups(&s737) {
        rt.tick();
        let s743 = r57(rt, i, &p742, a1, a0, &t739);
        acc740.add(s743);
      }
      acc740.done()
    };
    let s744 = zp::union(&s728, &s736);
    let res727 = s744;
    rt.leave();
    rt.keep(k726, &res727);
    res727
}

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k745 = rt.key(42);
    k745.path(a0);
    k745.space(rt, b0);
    if let Some(v) = rt.look(&k745) {
        return v;
    }
    rt.enter();
    let s748 = zp::res(b0, &i.l[2]);
    let p753 = zp::cat_path(a0, &i.k[3]);
    let s747 = {
      let mut acc751 = zp::Acc::new();
      for (h749, t750) in zp::groups(&s748) {
        rt.tick();
        let s754 = r58(rt, i, &p753, &t750);
        acc751.add(s754);
      }
      acc751.done()
    };
    let res746 = s747;
    rt.leave();
    rt.keep(k745, &res746);
    res746
}

fn r42(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k755 = rt.key(43);
    k755.path(a0);
    k755.space(rt, b0);
    if let Some(v) = rt.look(&k755) {
        return v;
    }
    rt.enter();
    let s758 = zp::res(b0, &i.l[2]);
    let p763 = zp::cat_path(a0, &i.k[3]);
    let s757 = {
      let mut acc761 = zp::Acc::new();
      for (h759, t760) in zp::groups(&s758) {
        rt.tick();
        let s764 = r16(rt, i, &p763, &t760);
        acc761.add(s764);
      }
      acc761.done()
    };
    let res756 = s757;
    rt.leave();
    rt.keep(k755, &res756);
    res756
}

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k765 = rt.key(44);
    k765.path(a0);
    k765.path(a1);
    k765.path(a2);
    k765.space(rt, b0);
    if let Some(v) = rt.look(&k765) {
        return v;
    }
    rt.enter();
    let s768 = zp::res(b0, &i.l[1]);
    let p773 = zp::cat_path(a0, &i.k[2]);
    let s767 = {
      let mut acc771 = zp::Acc::new();
      for (h769, t770) in zp::groups(&s768) {
        rt.tick();
        let s774 = r59(rt, i, &p773, a1, a2, &t770);
        acc771.add(s774);
      }
      acc771.done()
    };
    let s776 = zp::res(b0, &i.l[2]);
    let p781 = zp::cat_path(a0, &i.k[3]);
    let s775 = {
      let mut acc779 = zp::Acc::new();
      for (h777, t778) in zp::groups(&s776) {
        rt.tick();
        let s782 = r60(rt, i, &p781, a1, a2, &t778);
        acc779.add(s782);
      }
      acc779.done()
    };
    let s783 = zp::union(&s767, &s775);
    let res766 = s783;
    rt.leave();
    rt.keep(k765, &res766);
    res766
}

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k784 = rt.key(45);
    k784.path(a0);
    k784.path(a1);
    k784.path(a2);
    k784.space(rt, b0);
    if let Some(v) = rt.look(&k784) {
        return v;
    }
    rt.enter();
    let s787 = zp::res(b0, &i.l[1]);
    let p792 = zp::cat_path(a0, &i.k[2]);
    let s786 = {
      let mut acc790 = zp::Acc::new();
      for (h788, t789) in zp::groups(&s787) {
        rt.tick();
        let s793 = r59(rt, i, &p792, a1, a2, &t789);
        acc790.add(s793);
      }
      acc790.done()
    };
    let s795 = zp::res(b0, &i.l[2]);
    let p800 = zp::cat_path(a0, &i.k[3]);
    let s794 = {
      let mut acc798 = zp::Acc::new();
      for (h796, t797) in zp::groups(&s795) {
        rt.tick();
        let s801 = r61(rt, i, &p800, a1, a2, &t797);
        acc798.add(s801);
      }
      acc798.done()
    };
    let s802 = zp::union(&s786, &s794);
    let res785 = s802;
    rt.leave();
    rt.keep(k784, &res785);
    res785
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k803 = rt.key(46);
    k803.path(a0);
    k803.space(rt, b0);
    if let Some(v) = rt.look(&k803) {
        return v;
    }
    rt.enter();
    let s806 = zp::res(b0, &i.l[2]);
    let p811 = zp::cat_path(a0, &i.k[3]);
    let s805 = {
      let mut acc809 = zp::Acc::new();
      for (h807, t808) in zp::groups(&s806) {
        rt.tick();
        let s812 = r62(rt, i, &p811, &t808);
        acc809.add(s812);
      }
      acc809.done()
    };
    let res804 = s805;
    rt.leave();
    rt.keep(k803, &res804);
    res804
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k813 = rt.key(47);
    k813.path(a0);
    k813.space(rt, b0);
    if let Some(v) = rt.look(&k813) {
        return v;
    }
    rt.enter();
    let s816 = zp::res(b0, &i.l[2]);
    let p821 = zp::cat_path(a0, &i.k[3]);
    let s815 = {
      let mut acc819 = zp::Acc::new();
      for (h817, t818) in zp::groups(&s816) {
        rt.tick();
        let s822 = r19(rt, i, &p821, &t818);
        acc819.add(s822);
      }
      acc819.done()
    };
    let res814 = s815;
    rt.leave();
    rt.keep(k813, &res814);
    res814
}

fn r47(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k823 = rt.key(48);
    k823.path(a0);
    k823.path(a1);
    k823.space(rt, b0);
    k823.space(rt, b1);
    if let Some(v) = rt.look(&k823) {
        return v;
    }
    rt.enter();
    let s826 = zp::res(b0, &i.l[1]);
    let p831 = zp::cat_path(a0, &i.k[2]);
    let s825 = {
      let mut acc829 = zp::Acc::new();
      for (h827, t828) in zp::groups(&s826) {
        rt.tick();
        let s832 = r63(rt, i, &p831, a1, &t828, b1);
        acc829.add(s832);
      }
      acc829.done()
    };
    let s834 = zp::res(b0, &i.l[2]);
    let p839 = zp::cat_path(a0, &i.k[3]);
    let s833 = {
      let mut acc837 = zp::Acc::new();
      for (h835, t836) in zp::groups(&s834) {
        rt.tick();
        let s840 = r64(rt, i, &p839, a1, &t836, b1);
        acc837.add(s840);
      }
      acc837.done()
    };
    let s841 = zp::union(&s825, &s833);
    let res824 = s841;
    rt.leave();
    rt.keep(k823, &res824);
    res824
}

fn r48(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k842 = rt.key(49);
    k842.path(a0);
    k842.path(a1);
    k842.space(rt, b0);
    k842.space(rt, b1);
    if let Some(v) = rt.look(&k842) {
        return v;
    }
    rt.enter();
    let s845 = zp::res(b0, &i.l[1]);
    let p850 = zp::cat_path(a0, &i.k[2]);
    let s844 = {
      let mut acc848 = zp::Acc::new();
      for (h846, t847) in zp::groups(&s845) {
        rt.tick();
        let s851 = r63(rt, i, &p850, a1, &t847, b1);
        acc848.add(s851);
      }
      acc848.done()
    };
    let s853 = zp::res(b0, &i.l[2]);
    let p858 = zp::cat_path(a0, &i.k[3]);
    let s852 = {
      let mut acc856 = zp::Acc::new();
      for (h854, t855) in zp::groups(&s853) {
        rt.tick();
        let s859 = r65(rt, i, &p858, a1, &t855, b1);
        acc856.add(s859);
      }
      acc856.done()
    };
    let s860 = zp::union(&s844, &s852);
    let res843 = s860;
    rt.leave();
    rt.keep(k842, &res843);
    res843
}

fn r49(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k861 = rt.key(50);
    k861.path(a0);
    k861.space(rt, b0);
    if let Some(v) = rt.look(&k861) {
        return v;
    }
    rt.enter();
    let s864 = zp::res(b0, &i.l[2]);
    let p869 = zp::cat_path(a0, &i.k[3]);
    let s863 = {
      let mut acc867 = zp::Acc::new();
      for (h865, t866) in zp::groups(&s864) {
        rt.tick();
        let s870 = r66(rt, i, &p869, &t866);
        acc867.add(s870);
      }
      acc867.done()
    };
    let res862 = s863;
    rt.leave();
    rt.keep(k861, &res862);
    res862
}

fn r50(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k871 = rt.key(51);
    k871.path(a0);
    k871.space(rt, b0);
    if let Some(v) = rt.look(&k871) {
        return v;
    }
    rt.enter();
    let s874 = zp::res(b0, &i.l[2]);
    let p879 = zp::cat_path(a0, &i.k[3]);
    let s873 = {
      let mut acc877 = zp::Acc::new();
      for (h875, t876) in zp::groups(&s874) {
        rt.tick();
        let s880 = r22(rt, i, &p879, &t876);
        acc877.add(s880);
      }
      acc877.done()
    };
    let res872 = s873;
    rt.leave();
    rt.keep(k871, &res872);
    res872
}

fn r51(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k881 = rt.key(52);
    k881.path(a0);
    k881.path(a1);
    k881.space(rt, b0);
    if let Some(v) = rt.look(&k881) {
        return v;
    }
    rt.enter();
    let s884 = zp::res(b0, &i.l[1]);
    let p889 = zp::cat_path(a0, &i.k[2]);
    let s883 = {
      let mut acc887 = zp::Acc::new();
      for (h885, t886) in zp::groups(&s884) {
        rt.tick();
        let s890 = r67(rt, i, &p889, a1, &t886);
        acc887.add(s890);
      }
      acc887.done()
    };
    let s892 = zp::res(b0, &i.l[2]);
    let p897 = zp::cat_path(a0, &i.k[3]);
    let s891 = {
      let mut acc895 = zp::Acc::new();
      for (h893, t894) in zp::groups(&s892) {
        rt.tick();
        let s898 = r68(rt, i, &p897, a1, &t894);
        acc895.add(s898);
      }
      acc895.done()
    };
    let s899 = zp::union(&s883, &s891);
    let res882 = s899;
    rt.leave();
    rt.keep(k881, &res882);
    res882
}

fn r52(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k900 = rt.key(53);
    k900.path(a0);
    k900.path(a1);
    k900.space(rt, b0);
    if let Some(v) = rt.look(&k900) {
        return v;
    }
    rt.enter();
    let s903 = zp::res(b0, &i.l[1]);
    let p908 = zp::cat_path(a0, &i.k[2]);
    let s902 = {
      let mut acc906 = zp::Acc::new();
      for (h904, t905) in zp::groups(&s903) {
        rt.tick();
        let s909 = r67(rt, i, &p908, a1, &t905);
        acc906.add(s909);
      }
      acc906.done()
    };
    let s911 = zp::res(b0, &i.l[2]);
    let p916 = zp::cat_path(a0, &i.k[3]);
    let s910 = {
      let mut acc914 = zp::Acc::new();
      for (h912, t913) in zp::groups(&s911) {
        rt.tick();
        let s917 = r69(rt, i, &p916, a1, &t913);
        acc914.add(s917);
      }
      acc914.done()
    };
    let s918 = zp::union(&s902, &s910);
    let res901 = s918;
    rt.leave();
    rt.keep(k900, &res901);
    res901
}

fn r53(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k919 = rt.key(54);
    k919.path(a0);
    k919.space(rt, b0);
    if let Some(v) = rt.look(&k919) {
        return v;
    }
    rt.enter();
    let s922 = zp::res(b0, &i.l[2]);
    let p927 = zp::cat_path(a0, &i.k[3]);
    let s921 = {
      let mut acc925 = zp::Acc::new();
      for (h923, t924) in zp::groups(&s922) {
        rt.tick();
        let s928 = r13(rt, i, &p927, &t924);
        acc925.add(s928);
      }
      acc925.done()
    };
    let res920 = s921;
    rt.leave();
    rt.keep(k919, &res920);
    res920
}

fn r54(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k929 = rt.key(55);
    k929.path(a0);
    k929.path(a1);
    k929.space(rt, b0);
    if let Some(v) = rt.look(&k929) {
        return v;
    }
    rt.enter();
    let s932 = zp::res(b0, &i.l[1]);
    let p937 = zp::cat_path(a0, &i.k[2]);
    let s931 = {
      let mut acc935 = zp::Acc::new();
      for (h933, t934) in zp::groups(&s932) {
        rt.tick();
        let s938 = r70(rt, i, &p937, a1, &t934);
        acc935.add(s938);
      }
      acc935.done()
    };
    let s940 = zp::res(b0, &i.l[2]);
    let p945 = zp::cat_path(a0, &i.k[3]);
    let s939 = {
      let mut acc943 = zp::Acc::new();
      for (h941, t942) in zp::groups(&s940) {
        rt.tick();
        let s946 = r71(rt, i, &p945, a1, &t942);
        acc943.add(s946);
      }
      acc943.done()
    };
    let s947 = zp::union(&s931, &s939);
    let res930 = s947;
    rt.leave();
    rt.keep(k929, &res930);
    res930
}

fn r55(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k948 = rt.key(56);
    k948.path(a0);
    k948.path(a1);
    k948.space(rt, b0);
    if let Some(v) = rt.look(&k948) {
        return v;
    }
    rt.enter();
    let s951 = zp::res(b0, &i.l[1]);
    let p956 = zp::cat_path(a0, &i.k[2]);
    let s950 = {
      let mut acc954 = zp::Acc::new();
      for (h952, t953) in zp::groups(&s951) {
        rt.tick();
        let s957 = r70(rt, i, &p956, a1, &t953);
        acc954.add(s957);
      }
      acc954.done()
    };
    let s959 = zp::res(b0, &i.l[2]);
    let p964 = zp::cat_path(a0, &i.k[3]);
    let s958 = {
      let mut acc962 = zp::Acc::new();
      for (h960, t961) in zp::groups(&s959) {
        rt.tick();
        let s965 = r40(rt, i, &p964, a1, &t961);
        acc962.add(s965);
      }
      acc962.done()
    };
    let s966 = zp::union(&s950, &s958);
    let res949 = s966;
    rt.leave();
    rt.keep(k948, &res949);
    res949
}

fn r56(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k967 = rt.key(57);
    k967.path(a0);
    k967.path(a1);
    k967.path(a2);
    k967.space(rt, b0);
    if let Some(v) = rt.look(&k967) {
        return v;
    }
    rt.enter();
    let s970 = zp::res(b0, &i.l[1]);
    let p975 = zp::cat_path(a0, &i.k[2]);
    let s969 = {
      let mut acc973 = zp::Acc::new();
      for (h971, t972) in zp::groups(&s970) {
        rt.tick();
        let s976 = r72(rt, i, &p975, a1, a2, &t972);
        acc973.add(s976);
      }
      acc973.done()
    };
    let s978 = zp::res(b0, &i.l[2]);
    let p983 = zp::cat_path(a0, &i.k[3]);
    let s977 = {
      let mut acc981 = zp::Acc::new();
      for (h979, t980) in zp::groups(&s978) {
        rt.tick();
        let s984 = r73(rt, i, &p983, a1, a2, &t980);
        acc981.add(s984);
      }
      acc981.done()
    };
    let s985 = zp::union(&s969, &s977);
    let res968 = s985;
    rt.leave();
    rt.keep(k967, &res968);
    res968
}

fn r57(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k986 = rt.key(58);
    k986.path(a0);
    k986.path(a1);
    k986.path(a2);
    k986.space(rt, b0);
    if let Some(v) = rt.look(&k986) {
        return v;
    }
    rt.enter();
    let s989 = zp::res(b0, &i.l[1]);
    let p994 = zp::cat_path(a0, &i.k[2]);
    let s988 = {
      let mut acc992 = zp::Acc::new();
      for (h990, t991) in zp::groups(&s989) {
        rt.tick();
        let s995 = r72(rt, i, &p994, a1, a2, &t991);
        acc992.add(s995);
      }
      acc992.done()
    };
    let s997 = zp::res(b0, &i.l[2]);
    let p1002 = zp::cat_path(a0, &i.k[3]);
    let s996 = {
      let mut acc1000 = zp::Acc::new();
      for (h998, t999) in zp::groups(&s997) {
        rt.tick();
        let s1003 = r74(rt, i, &p1002, a1, a2, &t999);
        acc1000.add(s1003);
      }
      acc1000.done()
    };
    let s1004 = zp::union(&s988, &s996);
    let res987 = s1004;
    rt.leave();
    rt.keep(k986, &res987);
    res987
}

fn r58(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1005 = rt.key(59);
    k1005.path(a0);
    k1005.space(rt, b0);
    if let Some(v) = rt.look(&k1005) {
        return v;
    }
    rt.enter();
    let s1008 = zp::res(b0, &i.l[2]);
    let p1013 = zp::cat_path(a0, &i.k[3]);
    let s1007 = {
      let mut acc1011 = zp::Acc::new();
      for (h1009, t1010) in zp::groups(&s1008) {
        rt.tick();
        let s1014 = r16(rt, i, &p1013, &t1010);
        acc1011.add(s1014);
      }
      acc1011.done()
    };
    let res1006 = s1007;
    rt.leave();
    rt.keep(k1005, &res1006);
    res1006
}

fn r59(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1015 = rt.key(60);
    k1015.path(a0);
    k1015.path(a1);
    k1015.path(a2);
    k1015.space(rt, b0);
    if let Some(v) = rt.look(&k1015) {
        return v;
    }
    rt.enter();
    let s1018 = zp::res(b0, &i.l[1]);
    let p1023 = zp::cat_path(a0, &i.k[2]);
    let s1017 = {
      let mut acc1021 = zp::Acc::new();
      for (h1019, t1020) in zp::groups(&s1018) {
        rt.tick();
        let s1024 = r75(rt, i, &p1023, a1, a2, &t1020);
        acc1021.add(s1024);
      }
      acc1021.done()
    };
    let s1026 = zp::res(b0, &i.l[2]);
    let p1031 = zp::cat_path(a0, &i.k[3]);
    let s1025 = {
      let mut acc1029 = zp::Acc::new();
      for (h1027, t1028) in zp::groups(&s1026) {
        rt.tick();
        let s1032 = r76(rt, i, &p1031, a1, a2, &t1028);
        acc1029.add(s1032);
      }
      acc1029.done()
    };
    let s1033 = zp::union(&s1017, &s1025);
    let res1016 = s1033;
    rt.leave();
    rt.keep(k1015, &res1016);
    res1016
}

fn r60(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1034 = rt.key(61);
    k1034.path(a0);
    k1034.path(a1);
    k1034.path(a2);
    k1034.space(rt, b0);
    if let Some(v) = rt.look(&k1034) {
        return v;
    }
    rt.enter();
    let s1037 = zp::res(b0, &i.l[1]);
    let p1042 = zp::cat_path(a0, &i.k[2]);
    let s1036 = {
      let mut acc1040 = zp::Acc::new();
      for (h1038, t1039) in zp::groups(&s1037) {
        rt.tick();
        let s1043 = r75(rt, i, &p1042, a1, a2, &t1039);
        acc1040.add(s1043);
      }
      acc1040.done()
    };
    let s1045 = zp::res(b0, &i.l[2]);
    let p1050 = zp::cat_path(a0, &i.k[3]);
    let s1044 = {
      let mut acc1048 = zp::Acc::new();
      for (h1046, t1047) in zp::groups(&s1045) {
        rt.tick();
        let s1051 = r61(rt, i, &p1050, a1, a2, &t1047);
        acc1048.add(s1051);
      }
      acc1048.done()
    };
    let s1052 = zp::union(&s1036, &s1044);
    let res1035 = s1052;
    rt.leave();
    rt.keep(k1034, &res1035);
    res1035
}

fn r61(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1053 = rt.key(62);
    k1053.path(a0);
    k1053.path(a1);
    k1053.path(a2);
    k1053.space(rt, b0);
    if let Some(v) = rt.look(&k1053) {
        return v;
    }
    rt.enter();
    let s1055 = zp::single(a0);
    let s1056 = zp::wrap(&s1055, a1);
    let s1057 = zp::single(a2);
    let s1058 = zp::wrap(&s1057, a0);
    let s1059 = zp::unwrap(&i.l[3], a1);
    let s1060 = zp::unwrap(&s1059, a0);
    let s1061 = zp::unwrap(&i.l[3], a2);
    let s1062 = zp::unwrap(&s1061, a0);
    let s1063 = zp::cat(&s1060, &s1062);
    let s1064 = zp::unwrap(&i.l[4], a2);
    let s1065 = zp::unwrap(&s1064, a0);
    let s1066 = zp::cat(&s1060, &s1065);
    let s1067 = zp::unwrap(&i.l[4], a1);
    let s1068 = zp::unwrap(&s1067, a0);
    let s1069 = zp::cat(&s1068, &s1062);
    let s1070 = zp::cat(&s1068, &s1065);
    let s1071 = zp::union_all(&[&s1056, &s1058, &s1063, &s1066, &s1069, &s1070]);
    let res1054 = s1071;
    rt.leave();
    rt.keep(k1053, &res1054);
    res1054
}

fn r62(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1072 = rt.key(63);
    k1072.path(a0);
    k1072.space(rt, b0);
    if let Some(v) = rt.look(&k1072) {
        return v;
    }
    rt.enter();
    let s1075 = zp::res(b0, &i.l[2]);
    let p1080 = zp::cat_path(a0, &i.k[3]);
    let s1074 = {
      let mut acc1078 = zp::Acc::new();
      for (h1076, t1077) in zp::groups(&s1075) {
        rt.tick();
        let s1081 = r19(rt, i, &p1080, &t1077);
        acc1078.add(s1081);
      }
      acc1078.done()
    };
    let res1073 = s1074;
    rt.leave();
    rt.keep(k1072, &res1073);
    res1073
}

fn r63(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1082 = rt.key(64);
    k1082.path(a0);
    k1082.path(a1);
    k1082.space(rt, b0);
    k1082.space(rt, b1);
    if let Some(v) = rt.look(&k1082) {
        return v;
    }
    rt.enter();
    let s1085 = zp::res(b0, &i.l[1]);
    let p1090 = zp::cat_path(a0, &i.k[2]);
    let s1084 = {
      let mut acc1088 = zp::Acc::new();
      for (h1086, t1087) in zp::groups(&s1085) {
        rt.tick();
        let s1091 = r77(rt, i, &p1090, a1, &t1087, b1);
        acc1088.add(s1091);
      }
      acc1088.done()
    };
    let s1093 = zp::res(b0, &i.l[2]);
    let p1098 = zp::cat_path(a0, &i.k[3]);
    let s1092 = {
      let mut acc1096 = zp::Acc::new();
      for (h1094, t1095) in zp::groups(&s1093) {
        rt.tick();
        let s1099 = r78(rt, i, &p1098, a1, &t1095, b1);
        acc1096.add(s1099);
      }
      acc1096.done()
    };
    let s1100 = zp::union(&s1084, &s1092);
    let res1083 = s1100;
    rt.leave();
    rt.keep(k1082, &res1083);
    res1083
}

fn r64(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1101 = rt.key(65);
    k1101.path(a0);
    k1101.path(a1);
    k1101.space(rt, b0);
    k1101.space(rt, b1);
    if let Some(v) = rt.look(&k1101) {
        return v;
    }
    rt.enter();
    let s1104 = zp::res(b0, &i.l[1]);
    let p1109 = zp::cat_path(a0, &i.k[2]);
    let s1103 = {
      let mut acc1107 = zp::Acc::new();
      for (h1105, t1106) in zp::groups(&s1104) {
        rt.tick();
        let s1110 = r77(rt, i, &p1109, a1, &t1106, b1);
        acc1107.add(s1110);
      }
      acc1107.done()
    };
    let s1112 = zp::res(b0, &i.l[2]);
    let p1117 = zp::cat_path(a0, &i.k[3]);
    let s1111 = {
      let mut acc1115 = zp::Acc::new();
      for (h1113, t1114) in zp::groups(&s1112) {
        rt.tick();
        let s1118 = r65(rt, i, &p1117, a1, &t1114, b1);
        acc1115.add(s1118);
      }
      acc1115.done()
    };
    let s1119 = zp::union(&s1103, &s1111);
    let res1102 = s1119;
    rt.leave();
    rt.keep(k1101, &res1102);
    res1102
}

fn r65(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1120 = rt.key(66);
    k1120.path(a0);
    k1120.path(a1);
    k1120.space(rt, b0);
    k1120.space(rt, b1);
    if let Some(v) = rt.look(&k1120) {
        return v;
    }
    rt.enter();
    let s1122 = r29(rt, i, a0, &i.k[5], &i.k[1]);
    let s1123 = zp::union(&s1122, b1);
    let s1124 = zp::wrap(&s1123, a1);
    let s1125 = zp::wrap(&s1124, a0);
    let res1121 = s1125;
    rt.leave();
    rt.keep(k1120, &res1121);
    res1121
}

fn r66(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1126 = rt.key(67);
    k1126.path(a0);
    k1126.space(rt, b0);
    if let Some(v) = rt.look(&k1126) {
        return v;
    }
    rt.enter();
    let s1129 = zp::res(b0, &i.l[2]);
    let p1134 = zp::cat_path(a0, &i.k[3]);
    let s1128 = {
      let mut acc1132 = zp::Acc::new();
      for (h1130, t1131) in zp::groups(&s1129) {
        rt.tick();
        let s1135 = r22(rt, i, &p1134, &t1131);
        acc1132.add(s1135);
      }
      acc1132.done()
    };
    let res1127 = s1128;
    rt.leave();
    rt.keep(k1126, &res1127);
    res1127
}

fn r67(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1136 = rt.key(68);
    k1136.path(a0);
    k1136.path(a1);
    k1136.space(rt, b0);
    if let Some(v) = rt.look(&k1136) {
        return v;
    }
    rt.enter();
    let s1139 = zp::res(b0, &i.l[1]);
    let p1144 = zp::cat_path(a0, &i.k[2]);
    let s1138 = {
      let mut acc1142 = zp::Acc::new();
      for (h1140, t1141) in zp::groups(&s1139) {
        rt.tick();
        let s1145 = r79(rt, i, &p1144, a1, &t1141);
        acc1142.add(s1145);
      }
      acc1142.done()
    };
    let s1147 = zp::res(b0, &i.l[2]);
    let p1152 = zp::cat_path(a0, &i.k[3]);
    let s1146 = {
      let mut acc1150 = zp::Acc::new();
      for (h1148, t1149) in zp::groups(&s1147) {
        rt.tick();
        let s1153 = r80(rt, i, &p1152, a1, &t1149);
        acc1150.add(s1153);
      }
      acc1150.done()
    };
    let s1154 = zp::union(&s1138, &s1146);
    let res1137 = s1154;
    rt.leave();
    rt.keep(k1136, &res1137);
    res1137
}

fn r68(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1155 = rt.key(69);
    k1155.path(a0);
    k1155.path(a1);
    k1155.space(rt, b0);
    if let Some(v) = rt.look(&k1155) {
        return v;
    }
    rt.enter();
    let s1158 = zp::res(b0, &i.l[1]);
    let p1163 = zp::cat_path(a0, &i.k[2]);
    let s1157 = {
      let mut acc1161 = zp::Acc::new();
      for (h1159, t1160) in zp::groups(&s1158) {
        rt.tick();
        let s1164 = r79(rt, i, &p1163, a1, &t1160);
        acc1161.add(s1164);
      }
      acc1161.done()
    };
    let s1166 = zp::res(b0, &i.l[2]);
    let p1171 = zp::cat_path(a0, &i.k[3]);
    let s1165 = {
      let mut acc1169 = zp::Acc::new();
      for (h1167, t1168) in zp::groups(&s1166) {
        rt.tick();
        let s1172 = r69(rt, i, &p1171, a1, &t1168);
        acc1169.add(s1172);
      }
      acc1169.done()
    };
    let s1173 = zp::union(&s1157, &s1165);
    let res1156 = s1173;
    rt.leave();
    rt.keep(k1155, &res1156);
    res1156
}

fn r69(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1174 = rt.key(70);
    k1174.path(a0);
    k1174.path(a1);
    k1174.space(rt, b0);
    if let Some(v) = rt.look(&k1174) {
        return v;
    }
    rt.enter();
    let s1176 = zp::unwrap(&i.l[0], &i.k[1]);
    let s1177 = zp::unwrap(b0, &i.k[6]);
    let s1178 = zp::sub(&s1176, &s1177);
    let s1179 = r81(rt, i, &i.k[0], a1, a0, &s1178, b0);
    let res1175 = s1179;
    rt.leave();
    rt.keep(k1174, &res1175);
    res1175
}

fn r70(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1180 = rt.key(71);
    k1180.path(a0);
    k1180.path(a1);
    k1180.space(rt, b0);
    if let Some(v) = rt.look(&k1180) {
        return v;
    }
    rt.enter();
    let s1183 = zp::res(b0, &i.l[2]);
    let p1188 = zp::cat_path(a0, &i.k[3]);
    let s1182 = {
      let mut acc1186 = zp::Acc::new();
      for (h1184, t1185) in zp::groups(&s1183) {
        rt.tick();
        let s1189 = r82(rt, i, &p1188, a1, &t1185);
        acc1186.add(s1189);
      }
      acc1186.done()
    };
    let res1181 = s1182;
    rt.leave();
    rt.keep(k1180, &res1181);
    res1181
}

fn r71(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1190 = rt.key(72);
    k1190.path(a0);
    k1190.path(a1);
    k1190.space(rt, b0);
    if let Some(v) = rt.look(&k1190) {
        return v;
    }
    rt.enter();
    let s1193 = zp::res(b0, &i.l[2]);
    let p1198 = zp::cat_path(a0, &i.k[3]);
    let s1192 = {
      let mut acc1196 = zp::Acc::new();
      for (h1194, t1195) in zp::groups(&s1193) {
        rt.tick();
        let s1199 = r40(rt, i, &p1198, a1, &t1195);
        acc1196.add(s1199);
      }
      acc1196.done()
    };
    let res1191 = s1192;
    rt.leave();
    rt.keep(k1190, &res1191);
    res1191
}

fn r72(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1200 = rt.key(73);
    k1200.path(a0);
    k1200.path(a1);
    k1200.path(a2);
    k1200.space(rt, b0);
    if let Some(v) = rt.look(&k1200) {
        return v;
    }
    rt.enter();
    let s1203 = zp::res(b0, &i.l[1]);
    let p1208 = zp::cat_path(a0, &i.k[2]);
    let s1202 = {
      let mut acc1206 = zp::Acc::new();
      for (h1204, t1205) in zp::groups(&s1203) {
        rt.tick();
        let s1209 = r83(rt, i, &p1208, a1, a2, &t1205);
        acc1206.add(s1209);
      }
      acc1206.done()
    };
    let s1211 = zp::res(b0, &i.l[2]);
    let p1216 = zp::cat_path(a0, &i.k[3]);
    let s1210 = {
      let mut acc1214 = zp::Acc::new();
      for (h1212, t1213) in zp::groups(&s1211) {
        rt.tick();
        let s1217 = r84(rt, i, &p1216, a1, a2, &t1213);
        acc1214.add(s1217);
      }
      acc1214.done()
    };
    let s1218 = zp::union(&s1202, &s1210);
    let res1201 = s1218;
    rt.leave();
    rt.keep(k1200, &res1201);
    res1201
}

fn r73(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1219 = rt.key(74);
    k1219.path(a0);
    k1219.path(a1);
    k1219.path(a2);
    k1219.space(rt, b0);
    if let Some(v) = rt.look(&k1219) {
        return v;
    }
    rt.enter();
    let s1222 = zp::res(b0, &i.l[1]);
    let p1227 = zp::cat_path(a0, &i.k[2]);
    let s1221 = {
      let mut acc1225 = zp::Acc::new();
      for (h1223, t1224) in zp::groups(&s1222) {
        rt.tick();
        let s1228 = r83(rt, i, &p1227, a1, a2, &t1224);
        acc1225.add(s1228);
      }
      acc1225.done()
    };
    let s1230 = zp::res(b0, &i.l[2]);
    let p1235 = zp::cat_path(a0, &i.k[3]);
    let s1229 = {
      let mut acc1233 = zp::Acc::new();
      for (h1231, t1232) in zp::groups(&s1230) {
        rt.tick();
        let s1236 = r74(rt, i, &p1235, a1, a2, &t1232);
        acc1233.add(s1236);
      }
      acc1233.done()
    };
    let s1237 = zp::union(&s1221, &s1229);
    let res1220 = s1237;
    rt.leave();
    rt.keep(k1219, &res1220);
    res1220
}

fn r74(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1238 = rt.key(75);
    k1238.path(a0);
    k1238.path(a1);
    k1238.path(a2);
    k1238.space(rt, b0);
    if let Some(v) = rt.look(&k1238) {
        return v;
    }
    rt.enter();
    let s1241 = zp::unwrap(&i.l[0], &i.k[1]);
    let s1242 = zp::unwrap(b0, &i.k[1]);
    let s1243 = zp::sub(&s1241, &s1242);
    let s1244 = zp::res(&s1243, &i.l[1]);
    let p1249 = zp::cat_path(&i.k[0], &i.k[2]);
    let s1240 = {
      let mut acc1247 = zp::Acc::new();
      for (h1245, t1246) in zp::groups(&s1244) {
        rt.tick();
        let s1250 = r85(rt, i, &p1249, a1, a2, a0, &t1246, b0);
        acc1247.add(s1250);
      }
      acc1247.done()
    };
    let s1252 = zp::res(&s1243, &i.l[2]);
    let p1257 = zp::cat_path(&i.k[0], &i.k[3]);
    let s1251 = {
      let mut acc1255 = zp::Acc::new();
      for (h1253, t1254) in zp::groups(&s1252) {
        rt.tick();
        let s1258 = r86(rt, i, &p1257, a1, a2, a0, &t1254, b0);
        acc1255.add(s1258);
      }
      acc1255.done()
    };
    let s1259 = zp::union(&s1240, &s1251);
    let res1239 = s1259;
    rt.leave();
    rt.keep(k1238, &res1239);
    res1239
}

fn r75(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1260 = rt.key(76);
    k1260.path(a0);
    k1260.path(a1);
    k1260.path(a2);
    k1260.space(rt, b0);
    if let Some(v) = rt.look(&k1260) {
        return v;
    }
    rt.enter();
    let s1263 = zp::res(b0, &i.l[1]);
    let p1268 = zp::cat_path(a0, &i.k[2]);
    let s1262 = {
      let mut acc1266 = zp::Acc::new();
      for (h1264, t1265) in zp::groups(&s1263) {
        rt.tick();
        let s1269 = r87(rt, i, &p1268, a1, a2, &t1265);
        acc1266.add(s1269);
      }
      acc1266.done()
    };
    let s1271 = zp::res(b0, &i.l[2]);
    let p1276 = zp::cat_path(a0, &i.k[3]);
    let s1270 = {
      let mut acc1274 = zp::Acc::new();
      for (h1272, t1273) in zp::groups(&s1271) {
        rt.tick();
        let s1277 = r88(rt, i, &p1276, a1, a2, &t1273);
        acc1274.add(s1277);
      }
      acc1274.done()
    };
    let s1278 = zp::union(&s1262, &s1270);
    let res1261 = s1278;
    rt.leave();
    rt.keep(k1260, &res1261);
    res1261
}

fn r76(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1279 = rt.key(77);
    k1279.path(a0);
    k1279.path(a1);
    k1279.path(a2);
    k1279.space(rt, b0);
    if let Some(v) = rt.look(&k1279) {
        return v;
    }
    rt.enter();
    let s1282 = zp::res(b0, &i.l[1]);
    let p1287 = zp::cat_path(a0, &i.k[2]);
    let s1281 = {
      let mut acc1285 = zp::Acc::new();
      for (h1283, t1284) in zp::groups(&s1282) {
        rt.tick();
        let s1288 = r87(rt, i, &p1287, a1, a2, &t1284);
        acc1285.add(s1288);
      }
      acc1285.done()
    };
    let s1290 = zp::res(b0, &i.l[2]);
    let p1295 = zp::cat_path(a0, &i.k[3]);
    let s1289 = {
      let mut acc1293 = zp::Acc::new();
      for (h1291, t1292) in zp::groups(&s1290) {
        rt.tick();
        let s1296 = r61(rt, i, &p1295, a1, a2, &t1292);
        acc1293.add(s1296);
      }
      acc1293.done()
    };
    let s1297 = zp::union(&s1281, &s1289);
    let res1280 = s1297;
    rt.leave();
    rt.keep(k1279, &res1280);
    res1280
}

fn r77(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1298 = rt.key(78);
    k1298.path(a0);
    k1298.path(a1);
    k1298.space(rt, b0);
    k1298.space(rt, b1);
    if let Some(v) = rt.look(&k1298) {
        return v;
    }
    rt.enter();
    let s1301 = zp::res(b0, &i.l[1]);
    let p1306 = zp::cat_path(a0, &i.k[2]);
    let s1300 = {
      let mut acc1304 = zp::Acc::new();
      for (h1302, t1303) in zp::groups(&s1301) {
        rt.tick();
        let s1307 = r89(rt, i, &p1306, a1, &t1303, b1);
        acc1304.add(s1307);
      }
      acc1304.done()
    };
    let s1309 = zp::res(b0, &i.l[2]);
    let p1314 = zp::cat_path(a0, &i.k[3]);
    let s1308 = {
      let mut acc1312 = zp::Acc::new();
      for (h1310, t1311) in zp::groups(&s1309) {
        rt.tick();
        let s1315 = r90(rt, i, &p1314, a1, &t1311, b1);
        acc1312.add(s1315);
      }
      acc1312.done()
    };
    let s1316 = zp::union(&s1300, &s1308);
    let res1299 = s1316;
    rt.leave();
    rt.keep(k1298, &res1299);
    res1299
}

fn r78(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1317 = rt.key(79);
    k1317.path(a0);
    k1317.path(a1);
    k1317.space(rt, b0);
    k1317.space(rt, b1);
    if let Some(v) = rt.look(&k1317) {
        return v;
    }
    rt.enter();
    let s1320 = zp::res(b0, &i.l[1]);
    let p1325 = zp::cat_path(a0, &i.k[2]);
    let s1319 = {
      let mut acc1323 = zp::Acc::new();
      for (h1321, t1322) in zp::groups(&s1320) {
        rt.tick();
        let s1326 = r89(rt, i, &p1325, a1, &t1322, b1);
        acc1323.add(s1326);
      }
      acc1323.done()
    };
    let s1328 = zp::res(b0, &i.l[2]);
    let p1333 = zp::cat_path(a0, &i.k[3]);
    let s1327 = {
      let mut acc1331 = zp::Acc::new();
      for (h1329, t1330) in zp::groups(&s1328) {
        rt.tick();
        let s1334 = r65(rt, i, &p1333, a1, &t1330, b1);
        acc1331.add(s1334);
      }
      acc1331.done()
    };
    let s1335 = zp::union(&s1319, &s1327);
    let res1318 = s1335;
    rt.leave();
    rt.keep(k1317, &res1318);
    res1318
}

fn r79(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1336 = rt.key(80);
    k1336.path(a0);
    k1336.path(a1);
    k1336.space(rt, b0);
    if let Some(v) = rt.look(&k1336) {
        return v;
    }
    rt.enter();
    let s1339 = zp::res(b0, &i.l[1]);
    let p1344 = zp::cat_path(a0, &i.k[2]);
    let s1338 = {
      let mut acc1342 = zp::Acc::new();
      for (h1340, t1341) in zp::groups(&s1339) {
        rt.tick();
        let s1345 = r91(rt, i, &p1344, a1, &t1341);
        acc1342.add(s1345);
      }
      acc1342.done()
    };
    let s1347 = zp::res(b0, &i.l[2]);
    let p1352 = zp::cat_path(a0, &i.k[3]);
    let s1346 = {
      let mut acc1350 = zp::Acc::new();
      for (h1348, t1349) in zp::groups(&s1347) {
        rt.tick();
        let s1353 = r92(rt, i, &p1352, a1, &t1349);
        acc1350.add(s1353);
      }
      acc1350.done()
    };
    let s1354 = zp::union(&s1338, &s1346);
    let res1337 = s1354;
    rt.leave();
    rt.keep(k1336, &res1337);
    res1337
}

fn r80(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1355 = rt.key(81);
    k1355.path(a0);
    k1355.path(a1);
    k1355.space(rt, b0);
    if let Some(v) = rt.look(&k1355) {
        return v;
    }
    rt.enter();
    let s1358 = zp::res(b0, &i.l[1]);
    let p1363 = zp::cat_path(a0, &i.k[2]);
    let s1357 = {
      let mut acc1361 = zp::Acc::new();
      for (h1359, t1360) in zp::groups(&s1358) {
        rt.tick();
        let s1364 = r91(rt, i, &p1363, a1, &t1360);
        acc1361.add(s1364);
      }
      acc1361.done()
    };
    let s1366 = zp::res(b0, &i.l[2]);
    let p1371 = zp::cat_path(a0, &i.k[3]);
    let s1365 = {
      let mut acc1369 = zp::Acc::new();
      for (h1367, t1368) in zp::groups(&s1366) {
        rt.tick();
        let s1372 = r69(rt, i, &p1371, a1, &t1368);
        acc1369.add(s1372);
      }
      acc1369.done()
    };
    let s1373 = zp::union(&s1357, &s1365);
    let res1356 = s1373;
    rt.leave();
    rt.keep(k1355, &res1356);
    res1356
}

fn r81(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1374 = rt.key(82);
    k1374.path(a0);
    k1374.path(a1);
    k1374.path(a2);
    k1374.space(rt, b0);
    k1374.space(rt, b1);
    if let Some(v) = rt.look(&k1374) {
        return v;
    }
    rt.enter();
    let s1377 = zp::res(b0, &i.l[1]);
    let p1382 = zp::cat_path(a0, &i.k[2]);
    let s1376 = {
      let mut acc1380 = zp::Acc::new();
      for (h1378, t1379) in zp::groups(&s1377) {
        rt.tick();
        let s1383 = r93(rt, i, &p1382, a1, a2, &t1379, b1);
        acc1380.add(s1383);
      }
      acc1380.done()
    };
    let s1385 = zp::res(b0, &i.l[2]);
    let p1390 = zp::cat_path(a0, &i.k[3]);
    let s1384 = {
      let mut acc1388 = zp::Acc::new();
      for (h1386, t1387) in zp::groups(&s1385) {
        rt.tick();
        let s1391 = r94(rt, i, &p1390, a1, a2, &t1387, b1);
        acc1388.add(s1391);
      }
      acc1388.done()
    };
    let s1392 = zp::union(&s1376, &s1384);
    let res1375 = s1392;
    rt.leave();
    rt.keep(k1374, &res1375);
    res1375
}

fn r82(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1393 = rt.key(83);
    k1393.path(a0);
    k1393.path(a1);
    k1393.space(rt, b0);
    if let Some(v) = rt.look(&k1393) {
        return v;
    }
    rt.enter();
    let s1396 = zp::res(b0, &i.l[2]);
    let p1401 = zp::cat_path(a0, &i.k[3]);
    let s1395 = {
      let mut acc1399 = zp::Acc::new();
      for (h1397, t1398) in zp::groups(&s1396) {
        rt.tick();
        let s1402 = r40(rt, i, &p1401, a1, &t1398);
        acc1399.add(s1402);
      }
      acc1399.done()
    };
    let res1394 = s1395;
    rt.leave();
    rt.keep(k1393, &res1394);
    res1394
}

fn r83(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1403 = rt.key(84);
    k1403.path(a0);
    k1403.path(a1);
    k1403.path(a2);
    k1403.space(rt, b0);
    if let Some(v) = rt.look(&k1403) {
        return v;
    }
    rt.enter();
    let s1406 = zp::res(b0, &i.l[1]);
    let p1411 = zp::cat_path(a0, &i.k[2]);
    let s1405 = {
      let mut acc1409 = zp::Acc::new();
      for (h1407, t1408) in zp::groups(&s1406) {
        rt.tick();
        let s1412 = r95(rt, i, &p1411, a1, a2, &t1408);
        acc1409.add(s1412);
      }
      acc1409.done()
    };
    let s1414 = zp::res(b0, &i.l[2]);
    let p1419 = zp::cat_path(a0, &i.k[3]);
    let s1413 = {
      let mut acc1417 = zp::Acc::new();
      for (h1415, t1416) in zp::groups(&s1414) {
        rt.tick();
        let s1420 = r96(rt, i, &p1419, a1, a2, &t1416);
        acc1417.add(s1420);
      }
      acc1417.done()
    };
    let s1421 = zp::union(&s1405, &s1413);
    let res1404 = s1421;
    rt.leave();
    rt.keep(k1403, &res1404);
    res1404
}

fn r84(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1422 = rt.key(85);
    k1422.path(a0);
    k1422.path(a1);
    k1422.path(a2);
    k1422.space(rt, b0);
    if let Some(v) = rt.look(&k1422) {
        return v;
    }
    rt.enter();
    let s1425 = zp::res(b0, &i.l[1]);
    let p1430 = zp::cat_path(a0, &i.k[2]);
    let s1424 = {
      let mut acc1428 = zp::Acc::new();
      for (h1426, t1427) in zp::groups(&s1425) {
        rt.tick();
        let s1431 = r95(rt, i, &p1430, a1, a2, &t1427);
        acc1428.add(s1431);
      }
      acc1428.done()
    };
    let s1433 = zp::res(b0, &i.l[2]);
    let p1438 = zp::cat_path(a0, &i.k[3]);
    let s1432 = {
      let mut acc1436 = zp::Acc::new();
      for (h1434, t1435) in zp::groups(&s1433) {
        rt.tick();
        let s1439 = r74(rt, i, &p1438, a1, a2, &t1435);
        acc1436.add(s1439);
      }
      acc1436.done()
    };
    let s1440 = zp::union(&s1424, &s1432);
    let res1423 = s1440;
    rt.leave();
    rt.keep(k1422, &res1423);
    res1423
}

fn r85(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1441 = rt.key(86);
    k1441.path(a0);
    k1441.path(a1);
    k1441.path(a2);
    k1441.path(a3);
    k1441.space(rt, b0);
    k1441.space(rt, b1);
    if let Some(v) = rt.look(&k1441) {
        return v;
    }
    rt.enter();
    let s1444 = zp::res(b0, &i.l[1]);
    let p1449 = zp::cat_path(a0, &i.k[2]);
    let s1443 = {
      let mut acc1447 = zp::Acc::new();
      for (h1445, t1446) in zp::groups(&s1444) {
        rt.tick();
        let s1450 = r97(rt, i, &p1449, a1, a2, a3, &t1446, b1);
        acc1447.add(s1450);
      }
      acc1447.done()
    };
    let s1452 = zp::res(b0, &i.l[2]);
    let p1457 = zp::cat_path(a0, &i.k[3]);
    let s1451 = {
      let mut acc1455 = zp::Acc::new();
      for (h1453, t1454) in zp::groups(&s1452) {
        rt.tick();
        let s1458 = r98(rt, i, &p1457, a1, a2, a3, &t1454, b1);
        acc1455.add(s1458);
      }
      acc1455.done()
    };
    let s1459 = zp::union(&s1443, &s1451);
    let res1442 = s1459;
    rt.leave();
    rt.keep(k1441, &res1442);
    res1442
}

fn r86(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1460 = rt.key(87);
    k1460.path(a0);
    k1460.path(a1);
    k1460.path(a2);
    k1460.path(a3);
    k1460.space(rt, b0);
    k1460.space(rt, b1);
    if let Some(v) = rt.look(&k1460) {
        return v;
    }
    rt.enter();
    let s1463 = zp::res(b0, &i.l[1]);
    let p1468 = zp::cat_path(a0, &i.k[2]);
    let s1462 = {
      let mut acc1466 = zp::Acc::new();
      for (h1464, t1465) in zp::groups(&s1463) {
        rt.tick();
        let s1469 = r97(rt, i, &p1468, a1, a2, a3, &t1465, b1);
        acc1466.add(s1469);
      }
      acc1466.done()
    };
    let s1471 = zp::res(b0, &i.l[2]);
    let p1476 = zp::cat_path(a0, &i.k[3]);
    let s1470 = {
      let mut acc1474 = zp::Acc::new();
      for (h1472, t1473) in zp::groups(&s1471) {
        rt.tick();
        let s1477 = r99(rt, i, &p1476, a1, a2, a3, &t1473, b1);
        acc1474.add(s1477);
      }
      acc1474.done()
    };
    let s1478 = zp::union(&s1462, &s1470);
    let res1461 = s1478;
    rt.leave();
    rt.keep(k1460, &res1461);
    res1461
}

fn r87(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1479 = rt.key(88);
    k1479.path(a0);
    k1479.path(a1);
    k1479.path(a2);
    k1479.space(rt, b0);
    if let Some(v) = rt.look(&k1479) {
        return v;
    }
    rt.enter();
    let s1482 = zp::res(b0, &i.l[2]);
    let p1487 = zp::cat_path(a0, &i.k[3]);
    let s1481 = {
      let mut acc1485 = zp::Acc::new();
      for (h1483, t1484) in zp::groups(&s1482) {
        rt.tick();
        let s1488 = r100(rt, i, &p1487, a1, a2, &t1484);
        acc1485.add(s1488);
      }
      acc1485.done()
    };
    let res1480 = s1481;
    rt.leave();
    rt.keep(k1479, &res1480);
    res1480
}

fn r88(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1489 = rt.key(89);
    k1489.path(a0);
    k1489.path(a1);
    k1489.path(a2);
    k1489.space(rt, b0);
    if let Some(v) = rt.look(&k1489) {
        return v;
    }
    rt.enter();
    let s1492 = zp::res(b0, &i.l[2]);
    let p1497 = zp::cat_path(a0, &i.k[3]);
    let s1491 = {
      let mut acc1495 = zp::Acc::new();
      for (h1493, t1494) in zp::groups(&s1492) {
        rt.tick();
        let s1498 = r61(rt, i, &p1497, a1, a2, &t1494);
        acc1495.add(s1498);
      }
      acc1495.done()
    };
    let res1490 = s1491;
    rt.leave();
    rt.keep(k1489, &res1490);
    res1490
}

fn r89(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1499 = rt.key(90);
    k1499.path(a0);
    k1499.path(a1);
    k1499.space(rt, b0);
    k1499.space(rt, b1);
    if let Some(v) = rt.look(&k1499) {
        return v;
    }
    rt.enter();
    let s1502 = zp::res(b0, &i.l[2]);
    let p1507 = zp::cat_path(a0, &i.k[3]);
    let s1501 = {
      let mut acc1505 = zp::Acc::new();
      for (h1503, t1504) in zp::groups(&s1502) {
        rt.tick();
        let s1508 = r101(rt, i, &p1507, a1, &t1504, b1);
        acc1505.add(s1508);
      }
      acc1505.done()
    };
    let res1500 = s1501;
    rt.leave();
    rt.keep(k1499, &res1500);
    res1500
}

fn r90(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1509 = rt.key(91);
    k1509.path(a0);
    k1509.path(a1);
    k1509.space(rt, b0);
    k1509.space(rt, b1);
    if let Some(v) = rt.look(&k1509) {
        return v;
    }
    rt.enter();
    let s1512 = zp::res(b0, &i.l[2]);
    let p1517 = zp::cat_path(a0, &i.k[3]);
    let s1511 = {
      let mut acc1515 = zp::Acc::new();
      for (h1513, t1514) in zp::groups(&s1512) {
        rt.tick();
        let s1518 = r65(rt, i, &p1517, a1, &t1514, b1);
        acc1515.add(s1518);
      }
      acc1515.done()
    };
    let res1510 = s1511;
    rt.leave();
    rt.keep(k1509, &res1510);
    res1510
}

fn r91(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1519 = rt.key(92);
    k1519.path(a0);
    k1519.path(a1);
    k1519.space(rt, b0);
    if let Some(v) = rt.look(&k1519) {
        return v;
    }
    rt.enter();
    let s1522 = zp::res(b0, &i.l[2]);
    let p1527 = zp::cat_path(a0, &i.k[3]);
    let s1521 = {
      let mut acc1525 = zp::Acc::new();
      for (h1523, t1524) in zp::groups(&s1522) {
        rt.tick();
        let s1528 = r102(rt, i, &p1527, a1, &t1524);
        acc1525.add(s1528);
      }
      acc1525.done()
    };
    let res1520 = s1521;
    rt.leave();
    rt.keep(k1519, &res1520);
    res1520
}

fn r92(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1529 = rt.key(93);
    k1529.path(a0);
    k1529.path(a1);
    k1529.space(rt, b0);
    if let Some(v) = rt.look(&k1529) {
        return v;
    }
    rt.enter();
    let s1532 = zp::res(b0, &i.l[2]);
    let p1537 = zp::cat_path(a0, &i.k[3]);
    let s1531 = {
      let mut acc1535 = zp::Acc::new();
      for (h1533, t1534) in zp::groups(&s1532) {
        rt.tick();
        let s1538 = r69(rt, i, &p1537, a1, &t1534);
        acc1535.add(s1538);
      }
      acc1535.done()
    };
    let res1530 = s1531;
    rt.leave();
    rt.keep(k1529, &res1530);
    res1530
}

fn r93(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1539 = rt.key(94);
    k1539.path(a0);
    k1539.path(a1);
    k1539.path(a2);
    k1539.space(rt, b0);
    k1539.space(rt, b1);
    if let Some(v) = rt.look(&k1539) {
        return v;
    }
    rt.enter();
    let s1542 = zp::res(b0, &i.l[1]);
    let p1547 = zp::cat_path(a0, &i.k[2]);
    let s1541 = {
      let mut acc1545 = zp::Acc::new();
      for (h1543, t1544) in zp::groups(&s1542) {
        rt.tick();
        let s1548 = r103(rt, i, &p1547, a1, a2, &t1544, b1);
        acc1545.add(s1548);
      }
      acc1545.done()
    };
    let s1550 = zp::res(b0, &i.l[2]);
    let p1555 = zp::cat_path(a0, &i.k[3]);
    let s1549 = {
      let mut acc1553 = zp::Acc::new();
      for (h1551, t1552) in zp::groups(&s1550) {
        rt.tick();
        let s1556 = r104(rt, i, &p1555, a1, a2, &t1552, b1);
        acc1553.add(s1556);
      }
      acc1553.done()
    };
    let s1557 = zp::union(&s1541, &s1549);
    let res1540 = s1557;
    rt.leave();
    rt.keep(k1539, &res1540);
    res1540
}

fn r94(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1558 = rt.key(95);
    k1558.path(a0);
    k1558.path(a1);
    k1558.path(a2);
    k1558.space(rt, b0);
    k1558.space(rt, b1);
    if let Some(v) = rt.look(&k1558) {
        return v;
    }
    rt.enter();
    let s1561 = zp::res(b0, &i.l[1]);
    let p1566 = zp::cat_path(a0, &i.k[2]);
    let s1560 = {
      let mut acc1564 = zp::Acc::new();
      for (h1562, t1563) in zp::groups(&s1561) {
        rt.tick();
        let s1567 = r103(rt, i, &p1566, a1, a2, &t1563, b1);
        acc1564.add(s1567);
      }
      acc1564.done()
    };
    let s1569 = zp::res(b0, &i.l[2]);
    let p1574 = zp::cat_path(a0, &i.k[3]);
    let s1568 = {
      let mut acc1572 = zp::Acc::new();
      for (h1570, t1571) in zp::groups(&s1569) {
        rt.tick();
        let s1575 = r105(rt, i, &p1574, a1, a2, &t1571, b1);
        acc1572.add(s1575);
      }
      acc1572.done()
    };
    let s1576 = zp::union(&s1560, &s1568);
    let res1559 = s1576;
    rt.leave();
    rt.keep(k1558, &res1559);
    res1559
}

fn r95(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1577 = rt.key(96);
    k1577.path(a0);
    k1577.path(a1);
    k1577.path(a2);
    k1577.space(rt, b0);
    if let Some(v) = rt.look(&k1577) {
        return v;
    }
    rt.enter();
    let s1580 = zp::res(b0, &i.l[2]);
    let p1585 = zp::cat_path(a0, &i.k[3]);
    let s1579 = {
      let mut acc1583 = zp::Acc::new();
      for (h1581, t1582) in zp::groups(&s1580) {
        rt.tick();
        let s1586 = r106(rt, i, &p1585, a1, a2, &t1582);
        acc1583.add(s1586);
      }
      acc1583.done()
    };
    let res1578 = s1579;
    rt.leave();
    rt.keep(k1577, &res1578);
    res1578
}

fn r96(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1587 = rt.key(97);
    k1587.path(a0);
    k1587.path(a1);
    k1587.path(a2);
    k1587.space(rt, b0);
    if let Some(v) = rt.look(&k1587) {
        return v;
    }
    rt.enter();
    let s1590 = zp::res(b0, &i.l[2]);
    let p1595 = zp::cat_path(a0, &i.k[3]);
    let s1589 = {
      let mut acc1593 = zp::Acc::new();
      for (h1591, t1592) in zp::groups(&s1590) {
        rt.tick();
        let s1596 = r74(rt, i, &p1595, a1, a2, &t1592);
        acc1593.add(s1596);
      }
      acc1593.done()
    };
    let res1588 = s1589;
    rt.leave();
    rt.keep(k1587, &res1588);
    res1588
}

fn r97(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1597 = rt.key(98);
    k1597.path(a0);
    k1597.path(a1);
    k1597.path(a2);
    k1597.path(a3);
    k1597.space(rt, b0);
    k1597.space(rt, b1);
    if let Some(v) = rt.look(&k1597) {
        return v;
    }
    rt.enter();
    let s1600 = zp::res(b0, &i.l[1]);
    let p1605 = zp::cat_path(a0, &i.k[2]);
    let s1599 = {
      let mut acc1603 = zp::Acc::new();
      for (h1601, t1602) in zp::groups(&s1600) {
        rt.tick();
        let s1606 = r107(rt, i, &p1605, a1, a2, a3, &t1602, b1);
        acc1603.add(s1606);
      }
      acc1603.done()
    };
    let s1608 = zp::res(b0, &i.l[2]);
    let p1613 = zp::cat_path(a0, &i.k[3]);
    let s1607 = {
      let mut acc1611 = zp::Acc::new();
      for (h1609, t1610) in zp::groups(&s1608) {
        rt.tick();
        let s1614 = r108(rt, i, &p1613, a1, a2, a3, &t1610, b1);
        acc1611.add(s1614);
      }
      acc1611.done()
    };
    let s1615 = zp::union(&s1599, &s1607);
    let res1598 = s1615;
    rt.leave();
    rt.keep(k1597, &res1598);
    res1598
}

fn r98(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1616 = rt.key(99);
    k1616.path(a0);
    k1616.path(a1);
    k1616.path(a2);
    k1616.path(a3);
    k1616.space(rt, b0);
    k1616.space(rt, b1);
    if let Some(v) = rt.look(&k1616) {
        return v;
    }
    rt.enter();
    let s1619 = zp::res(b0, &i.l[1]);
    let p1624 = zp::cat_path(a0, &i.k[2]);
    let s1618 = {
      let mut acc1622 = zp::Acc::new();
      for (h1620, t1621) in zp::groups(&s1619) {
        rt.tick();
        let s1625 = r107(rt, i, &p1624, a1, a2, a3, &t1621, b1);
        acc1622.add(s1625);
      }
      acc1622.done()
    };
    let s1627 = zp::res(b0, &i.l[2]);
    let p1632 = zp::cat_path(a0, &i.k[3]);
    let s1626 = {
      let mut acc1630 = zp::Acc::new();
      for (h1628, t1629) in zp::groups(&s1627) {
        rt.tick();
        let s1633 = r99(rt, i, &p1632, a1, a2, a3, &t1629, b1);
        acc1630.add(s1633);
      }
      acc1630.done()
    };
    let s1634 = zp::union(&s1618, &s1626);
    let res1617 = s1634;
    rt.leave();
    rt.keep(k1616, &res1617);
    res1617
}

fn r99(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1635 = rt.key(100);
    k1635.path(a0);
    k1635.path(a1);
    k1635.path(a2);
    k1635.path(a3);
    k1635.space(rt, b0);
    k1635.space(rt, b1);
    if let Some(v) = rt.look(&k1635) {
        return v;
    }
    rt.enter();
    let s1637 = zp::unwrap(&i.l[0], &i.k[1]);
    let s1638 = zp::cat(&s1637, &s1637);
    let s1640 = zp::res(&s1637, &i.l[1]);
    let p1645 = zp::cat_path(&i.k[0], &i.k[2]);
    let s1639 = {
      let mut acc1643 = zp::Acc::new();
      for (h1641, t1642) in zp::groups(&s1640) {
        rt.tick();
        let s1646 = r43(rt, i, &p1645, &i.k[1], a0, &t1642);
        acc1643.add(s1646);
      }
      acc1643.done()
    };
    let s1647 = zp::inter(&s1639, &s1638);
    let s1649 = zp::res(&s1637, &i.l[2]);
    let p1654 = zp::cat_path(&i.k[0], &i.k[3]);
    let s1648 = {
      let mut acc1652 = zp::Acc::new();
      for (h1650, t1651) in zp::groups(&s1649) {
        rt.tick();
        let s1655 = r44(rt, i, &p1654, &i.k[1], a0, &t1651);
        acc1652.add(s1655);
      }
      acc1652.done()
    };
    let s1656 = zp::inter(&s1648, &s1638);
    let s1657 = zp::union(&s1647, &s1656);
    let s1658 = zp::union(&s1657, b1);
    let p1659 = zp::cat_path(a1, a2);
    let p1660 = zp::cat_path(&p1659, a3);
    let s1661 = zp::wrap(&s1658, &p1660);
    let s1662 = zp::wrap(&s1661, a0);
    let res1636 = s1662;
    rt.leave();
    rt.keep(k1635, &res1636);
    res1636
}

fn r100(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1663 = rt.key(101);
    k1663.path(a0);
    k1663.path(a1);
    k1663.path(a2);
    k1663.space(rt, b0);
    if let Some(v) = rt.look(&k1663) {
        return v;
    }
    rt.enter();
    let s1666 = zp::res(b0, &i.l[2]);
    let p1671 = zp::cat_path(a0, &i.k[3]);
    let s1665 = {
      let mut acc1669 = zp::Acc::new();
      for (h1667, t1668) in zp::groups(&s1666) {
        rt.tick();
        let s1672 = r61(rt, i, &p1671, a1, a2, &t1668);
        acc1669.add(s1672);
      }
      acc1669.done()
    };
    let res1664 = s1665;
    rt.leave();
    rt.keep(k1663, &res1664);
    res1664
}

fn r101(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1673 = rt.key(102);
    k1673.path(a0);
    k1673.path(a1);
    k1673.space(rt, b0);
    k1673.space(rt, b1);
    if let Some(v) = rt.look(&k1673) {
        return v;
    }
    rt.enter();
    let s1676 = zp::res(b0, &i.l[2]);
    let p1681 = zp::cat_path(a0, &i.k[3]);
    let s1675 = {
      let mut acc1679 = zp::Acc::new();
      for (h1677, t1678) in zp::groups(&s1676) {
        rt.tick();
        let s1682 = r65(rt, i, &p1681, a1, &t1678, b1);
        acc1679.add(s1682);
      }
      acc1679.done()
    };
    let res1674 = s1675;
    rt.leave();
    rt.keep(k1673, &res1674);
    res1674
}

fn r102(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1683 = rt.key(103);
    k1683.path(a0);
    k1683.path(a1);
    k1683.space(rt, b0);
    if let Some(v) = rt.look(&k1683) {
        return v;
    }
    rt.enter();
    let s1686 = zp::res(b0, &i.l[2]);
    let p1691 = zp::cat_path(a0, &i.k[3]);
    let s1685 = {
      let mut acc1689 = zp::Acc::new();
      for (h1687, t1688) in zp::groups(&s1686) {
        rt.tick();
        let s1692 = r69(rt, i, &p1691, a1, &t1688);
        acc1689.add(s1692);
      }
      acc1689.done()
    };
    let res1684 = s1685;
    rt.leave();
    rt.keep(k1683, &res1684);
    res1684
}

fn r103(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1693 = rt.key(104);
    k1693.path(a0);
    k1693.path(a1);
    k1693.path(a2);
    k1693.space(rt, b0);
    k1693.space(rt, b1);
    if let Some(v) = rt.look(&k1693) {
        return v;
    }
    rt.enter();
    let s1696 = zp::res(b0, &i.l[1]);
    let p1701 = zp::cat_path(a0, &i.k[2]);
    let s1695 = {
      let mut acc1699 = zp::Acc::new();
      for (h1697, t1698) in zp::groups(&s1696) {
        rt.tick();
        let s1702 = r109(rt, i, &p1701, a1, a2, &t1698, b1);
        acc1699.add(s1702);
      }
      acc1699.done()
    };
    let s1704 = zp::res(b0, &i.l[2]);
    let p1709 = zp::cat_path(a0, &i.k[3]);
    let s1703 = {
      let mut acc1707 = zp::Acc::new();
      for (h1705, t1706) in zp::groups(&s1704) {
        rt.tick();
        let s1710 = r110(rt, i, &p1709, a1, a2, &t1706, b1);
        acc1707.add(s1710);
      }
      acc1707.done()
    };
    let s1711 = zp::union(&s1695, &s1703);
    let res1694 = s1711;
    rt.leave();
    rt.keep(k1693, &res1694);
    res1694
}

fn r104(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1712 = rt.key(105);
    k1712.path(a0);
    k1712.path(a1);
    k1712.path(a2);
    k1712.space(rt, b0);
    k1712.space(rt, b1);
    if let Some(v) = rt.look(&k1712) {
        return v;
    }
    rt.enter();
    let s1715 = zp::res(b0, &i.l[1]);
    let p1720 = zp::cat_path(a0, &i.k[2]);
    let s1714 = {
      let mut acc1718 = zp::Acc::new();
      for (h1716, t1717) in zp::groups(&s1715) {
        rt.tick();
        let s1721 = r109(rt, i, &p1720, a1, a2, &t1717, b1);
        acc1718.add(s1721);
      }
      acc1718.done()
    };
    let s1723 = zp::res(b0, &i.l[2]);
    let p1728 = zp::cat_path(a0, &i.k[3]);
    let s1722 = {
      let mut acc1726 = zp::Acc::new();
      for (h1724, t1725) in zp::groups(&s1723) {
        rt.tick();
        let s1729 = r105(rt, i, &p1728, a1, a2, &t1725, b1);
        acc1726.add(s1729);
      }
      acc1726.done()
    };
    let s1730 = zp::union(&s1714, &s1722);
    let res1713 = s1730;
    rt.leave();
    rt.keep(k1712, &res1713);
    res1713
}

fn r105(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1731 = rt.key(106);
    k1731.path(a0);
    k1731.path(a1);
    k1731.path(a2);
    k1731.space(rt, b0);
    k1731.space(rt, b1);
    if let Some(v) = rt.look(&k1731) {
        return v;
    }
    rt.enter();
    let s1733 = r29(rt, i, a0, &i.k[6], &i.k[1]);
    let s1734 = zp::union(&s1733, b1);
    let p1735 = zp::cat_path(a1, a2);
    let s1736 = zp::wrap(&s1734, &p1735);
    let s1737 = zp::wrap(&s1736, a0);
    let res1732 = s1737;
    rt.leave();
    rt.keep(k1731, &res1732);
    res1732
}

fn r106(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1738 = rt.key(107);
    k1738.path(a0);
    k1738.path(a1);
    k1738.path(a2);
    k1738.space(rt, b0);
    if let Some(v) = rt.look(&k1738) {
        return v;
    }
    rt.enter();
    let s1741 = zp::res(b0, &i.l[2]);
    let p1746 = zp::cat_path(a0, &i.k[3]);
    let s1740 = {
      let mut acc1744 = zp::Acc::new();
      for (h1742, t1743) in zp::groups(&s1741) {
        rt.tick();
        let s1747 = r74(rt, i, &p1746, a1, a2, &t1743);
        acc1744.add(s1747);
      }
      acc1744.done()
    };
    let res1739 = s1740;
    rt.leave();
    rt.keep(k1738, &res1739);
    res1739
}

fn r107(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1748 = rt.key(108);
    k1748.path(a0);
    k1748.path(a1);
    k1748.path(a2);
    k1748.path(a3);
    k1748.space(rt, b0);
    k1748.space(rt, b1);
    if let Some(v) = rt.look(&k1748) {
        return v;
    }
    rt.enter();
    let s1751 = zp::res(b0, &i.l[1]);
    let p1756 = zp::cat_path(a0, &i.k[2]);
    let s1750 = {
      let mut acc1754 = zp::Acc::new();
      for (h1752, t1753) in zp::groups(&s1751) {
        rt.tick();
        let s1757 = r111(rt, i, &p1756, a1, a2, a3, &t1753, b1);
        acc1754.add(s1757);
      }
      acc1754.done()
    };
    let s1759 = zp::res(b0, &i.l[2]);
    let p1764 = zp::cat_path(a0, &i.k[3]);
    let s1758 = {
      let mut acc1762 = zp::Acc::new();
      for (h1760, t1761) in zp::groups(&s1759) {
        rt.tick();
        let s1765 = r112(rt, i, &p1764, a1, a2, a3, &t1761, b1);
        acc1762.add(s1765);
      }
      acc1762.done()
    };
    let s1766 = zp::union(&s1750, &s1758);
    let res1749 = s1766;
    rt.leave();
    rt.keep(k1748, &res1749);
    res1749
}

fn r108(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1767 = rt.key(109);
    k1767.path(a0);
    k1767.path(a1);
    k1767.path(a2);
    k1767.path(a3);
    k1767.space(rt, b0);
    k1767.space(rt, b1);
    if let Some(v) = rt.look(&k1767) {
        return v;
    }
    rt.enter();
    let s1770 = zp::res(b0, &i.l[1]);
    let p1775 = zp::cat_path(a0, &i.k[2]);
    let s1769 = {
      let mut acc1773 = zp::Acc::new();
      for (h1771, t1772) in zp::groups(&s1770) {
        rt.tick();
        let s1776 = r111(rt, i, &p1775, a1, a2, a3, &t1772, b1);
        acc1773.add(s1776);
      }
      acc1773.done()
    };
    let s1778 = zp::res(b0, &i.l[2]);
    let p1783 = zp::cat_path(a0, &i.k[3]);
    let s1777 = {
      let mut acc1781 = zp::Acc::new();
      for (h1779, t1780) in zp::groups(&s1778) {
        rt.tick();
        let s1784 = r99(rt, i, &p1783, a1, a2, a3, &t1780, b1);
        acc1781.add(s1784);
      }
      acc1781.done()
    };
    let s1785 = zp::union(&s1769, &s1777);
    let res1768 = s1785;
    rt.leave();
    rt.keep(k1767, &res1768);
    res1768
}

fn r109(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1786 = rt.key(110);
    k1786.path(a0);
    k1786.path(a1);
    k1786.path(a2);
    k1786.space(rt, b0);
    k1786.space(rt, b1);
    if let Some(v) = rt.look(&k1786) {
        return v;
    }
    rt.enter();
    let s1789 = zp::res(b0, &i.l[1]);
    let p1794 = zp::cat_path(a0, &i.k[2]);
    let s1788 = {
      let mut acc1792 = zp::Acc::new();
      for (h1790, t1791) in zp::groups(&s1789) {
        rt.tick();
        let s1795 = r113(rt, i, &p1794, a1, a2, &t1791, b1);
        acc1792.add(s1795);
      }
      acc1792.done()
    };
    let s1797 = zp::res(b0, &i.l[2]);
    let p1802 = zp::cat_path(a0, &i.k[3]);
    let s1796 = {
      let mut acc1800 = zp::Acc::new();
      for (h1798, t1799) in zp::groups(&s1797) {
        rt.tick();
        let s1803 = r114(rt, i, &p1802, a1, a2, &t1799, b1);
        acc1800.add(s1803);
      }
      acc1800.done()
    };
    let s1804 = zp::union(&s1788, &s1796);
    let res1787 = s1804;
    rt.leave();
    rt.keep(k1786, &res1787);
    res1787
}

fn r110(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1805 = rt.key(111);
    k1805.path(a0);
    k1805.path(a1);
    k1805.path(a2);
    k1805.space(rt, b0);
    k1805.space(rt, b1);
    if let Some(v) = rt.look(&k1805) {
        return v;
    }
    rt.enter();
    let s1808 = zp::res(b0, &i.l[1]);
    let p1813 = zp::cat_path(a0, &i.k[2]);
    let s1807 = {
      let mut acc1811 = zp::Acc::new();
      for (h1809, t1810) in zp::groups(&s1808) {
        rt.tick();
        let s1814 = r113(rt, i, &p1813, a1, a2, &t1810, b1);
        acc1811.add(s1814);
      }
      acc1811.done()
    };
    let s1816 = zp::res(b0, &i.l[2]);
    let p1821 = zp::cat_path(a0, &i.k[3]);
    let s1815 = {
      let mut acc1819 = zp::Acc::new();
      for (h1817, t1818) in zp::groups(&s1816) {
        rt.tick();
        let s1822 = r105(rt, i, &p1821, a1, a2, &t1818, b1);
        acc1819.add(s1822);
      }
      acc1819.done()
    };
    let s1823 = zp::union(&s1807, &s1815);
    let res1806 = s1823;
    rt.leave();
    rt.keep(k1805, &res1806);
    res1806
}

fn r111(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1824 = rt.key(112);
    k1824.path(a0);
    k1824.path(a1);
    k1824.path(a2);
    k1824.path(a3);
    k1824.space(rt, b0);
    k1824.space(rt, b1);
    if let Some(v) = rt.look(&k1824) {
        return v;
    }
    rt.enter();
    let s1827 = zp::res(b0, &i.l[2]);
    let p1832 = zp::cat_path(a0, &i.k[3]);
    let s1826 = {
      let mut acc1830 = zp::Acc::new();
      for (h1828, t1829) in zp::groups(&s1827) {
        rt.tick();
        let s1833 = r115(rt, i, &p1832, a1, a2, a3, &t1829, b1);
        acc1830.add(s1833);
      }
      acc1830.done()
    };
    let res1825 = s1826;
    rt.leave();
    rt.keep(k1824, &res1825);
    res1825
}

fn r112(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1834 = rt.key(113);
    k1834.path(a0);
    k1834.path(a1);
    k1834.path(a2);
    k1834.path(a3);
    k1834.space(rt, b0);
    k1834.space(rt, b1);
    if let Some(v) = rt.look(&k1834) {
        return v;
    }
    rt.enter();
    let s1837 = zp::res(b0, &i.l[2]);
    let p1842 = zp::cat_path(a0, &i.k[3]);
    let s1836 = {
      let mut acc1840 = zp::Acc::new();
      for (h1838, t1839) in zp::groups(&s1837) {
        rt.tick();
        let s1843 = r99(rt, i, &p1842, a1, a2, a3, &t1839, b1);
        acc1840.add(s1843);
      }
      acc1840.done()
    };
    let res1835 = s1836;
    rt.leave();
    rt.keep(k1834, &res1835);
    res1835
}

fn r113(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1844 = rt.key(114);
    k1844.path(a0);
    k1844.path(a1);
    k1844.path(a2);
    k1844.space(rt, b0);
    k1844.space(rt, b1);
    if let Some(v) = rt.look(&k1844) {
        return v;
    }
    rt.enter();
    let s1847 = zp::res(b0, &i.l[2]);
    let p1852 = zp::cat_path(a0, &i.k[3]);
    let s1846 = {
      let mut acc1850 = zp::Acc::new();
      for (h1848, t1849) in zp::groups(&s1847) {
        rt.tick();
        let s1853 = r116(rt, i, &p1852, a1, a2, &t1849, b1);
        acc1850.add(s1853);
      }
      acc1850.done()
    };
    let res1845 = s1846;
    rt.leave();
    rt.keep(k1844, &res1845);
    res1845
}

fn r114(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1854 = rt.key(115);
    k1854.path(a0);
    k1854.path(a1);
    k1854.path(a2);
    k1854.space(rt, b0);
    k1854.space(rt, b1);
    if let Some(v) = rt.look(&k1854) {
        return v;
    }
    rt.enter();
    let s1857 = zp::res(b0, &i.l[2]);
    let p1862 = zp::cat_path(a0, &i.k[3]);
    let s1856 = {
      let mut acc1860 = zp::Acc::new();
      for (h1858, t1859) in zp::groups(&s1857) {
        rt.tick();
        let s1863 = r105(rt, i, &p1862, a1, a2, &t1859, b1);
        acc1860.add(s1863);
      }
      acc1860.done()
    };
    let res1855 = s1856;
    rt.leave();
    rt.keep(k1854, &res1855);
    res1855
}

fn r115(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1864 = rt.key(116);
    k1864.path(a0);
    k1864.path(a1);
    k1864.path(a2);
    k1864.path(a3);
    k1864.space(rt, b0);
    k1864.space(rt, b1);
    if let Some(v) = rt.look(&k1864) {
        return v;
    }
    rt.enter();
    let s1867 = zp::res(b0, &i.l[2]);
    let p1872 = zp::cat_path(a0, &i.k[3]);
    let s1866 = {
      let mut acc1870 = zp::Acc::new();
      for (h1868, t1869) in zp::groups(&s1867) {
        rt.tick();
        let s1873 = r99(rt, i, &p1872, a1, a2, a3, &t1869, b1);
        acc1870.add(s1873);
      }
      acc1870.done()
    };
    let res1865 = s1866;
    rt.leave();
    rt.keep(k1864, &res1865);
    res1865
}

fn r116(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1874 = rt.key(117);
    k1874.path(a0);
    k1874.path(a1);
    k1874.path(a2);
    k1874.space(rt, b0);
    k1874.space(rt, b1);
    if let Some(v) = rt.look(&k1874) {
        return v;
    }
    rt.enter();
    let s1877 = zp::res(b0, &i.l[2]);
    let p1882 = zp::cat_path(a0, &i.k[3]);
    let s1876 = {
      let mut acc1880 = zp::Acc::new();
      for (h1878, t1879) in zp::groups(&s1877) {
        rt.tick();
        let s1883 = r105(rt, i, &p1882, a1, a2, &t1879, b1);
        acc1880.add(s1883);
      }
      acc1880.done()
    };
    let res1875 = s1876;
    rt.leave();
    rt.keep(k1874, &res1875);
    res1875
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s2 = zp::unwrap(&i.l[0], &i.k[1]);
    let s3 = zp::sub(&s2, &zp::EMPTY);
    let s4 = r0(rt, i, &i.k[0], &s3);
    let s5 = r1(rt, i, &i.k[0], &s4);
    let s6 = r2(rt, i, &i.k[0], &s5);
    let s7 = zp::res(&s6, &i.l[1]);
    let p12 = zp::cat_path(&i.k[0], &i.k[2]);
    let s1 = {
      let mut acc10 = zp::Acc::new();
      for (h8, t9) in zp::groups(&s7) {
        rt.tick();
        let s13 = r3(rt, i, &p12, &t9);
        acc10.add(s13);
      }
      acc10.done()
    };
    let s15 = zp::res(&s6, &i.l[2]);
    let p20 = zp::cat_path(&i.k[0], &i.k[3]);
    let s14 = {
      let mut acc18 = zp::Acc::new();
      for (h16, t17) in zp::groups(&s15) {
        rt.tick();
        let s21 = r4(rt, i, &p20, &t17);
        acc18.add(s21);
      }
      acc18.done()
    };
    let s22 = zp::union(&s1, &s14);
    s22
}
// inputs: K 7, L 5, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "ffa6f2eef70b6c21eaba", run: p0::run, consts: 7, lits: 5, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
