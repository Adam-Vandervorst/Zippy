// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 506953d79b0aab53539a
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.0.1.1"
//   K[1] = ""
//   K[2] = "0"
//   K[3] = "1"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7 = rt.key(1);
    k7.path(a0);
    k7.space(rt, b0);
    if let Some(v) = rt.look(&k7) {
        return v;
    }
    rt.enter();
    let s10 = zp::res(b0, &i.l[0]);
    let p15 = zp::cat_path(a0, &i.k[2]);
    let s9 = {
      let mut acc13 = zp::Acc::new();
      for (h11, t12) in zp::groups(&s10) {
        rt.tick();
        let s16 = r4(rt, i, &p15, &t12);
        acc13.add(s16);
      }
      acc13.done()
    };
    let s18 = zp::res(b0, &i.l[1]);
    let p23 = zp::cat_path(a0, &i.k[3]);
    let s17 = {
      let mut acc21 = zp::Acc::new();
      for (h19, t20) in zp::groups(&s18) {
        rt.tick();
        let s24 = r5(rt, i, &p23, &t20);
        acc21.add(s24);
      }
      acc21.done()
    };
    let s25 = zp::union(&s9, &s17);
    let res8 = s25;
    rt.leave();
    rt.keep(k7, &res8);
    res8
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k26 = rt.key(2);
    k26.path(a0);
    k26.space(rt, b0);
    if let Some(v) = rt.look(&k26) {
        return v;
    }
    rt.enter();
    let s29 = zp::res(b0, &i.l[0]);
    let p34 = zp::cat_path(a0, &i.k[2]);
    let s28 = {
      let mut acc32 = zp::Acc::new();
      for (h30, t31) in zp::groups(&s29) {
        rt.tick();
        let s35 = r6(rt, i, &p34, &t31);
        acc32.add(s35);
      }
      acc32.done()
    };
    let s37 = zp::res(b0, &i.l[1]);
    let p42 = zp::cat_path(a0, &i.k[3]);
    let s36 = {
      let mut acc40 = zp::Acc::new();
      for (h38, t39) in zp::groups(&s37) {
        rt.tick();
        let s43 = r7(rt, i, &p42, &t39);
        acc40.add(s43);
      }
      acc40.done()
    };
    let s44 = zp::union(&s28, &s36);
    let res27 = s44;
    rt.leave();
    rt.keep(k26, &res27);
    res27
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k45 = rt.key(3);
    k45.path(a0);
    k45.space(rt, b0);
    if let Some(v) = rt.look(&k45) {
        return v;
    }
    rt.enter();
    let s48 = zp::res(b0, &i.l[0]);
    let p53 = zp::cat_path(a0, &i.k[2]);
    let s47 = {
      let mut acc51 = zp::Acc::new();
      for (h49, t50) in zp::groups(&s48) {
        rt.tick();
        let s54 = r8(rt, i, &p53, &t50);
        acc51.add(s54);
      }
      acc51.done()
    };
    let s56 = zp::res(b0, &i.l[1]);
    let p61 = zp::cat_path(a0, &i.k[3]);
    let s55 = {
      let mut acc59 = zp::Acc::new();
      for (h57, t58) in zp::groups(&s56) {
        rt.tick();
        let s62 = r9(rt, i, &p61, &t58);
        acc59.add(s62);
      }
      acc59.done()
    };
    let s63 = zp::union(&s47, &s55);
    let res46 = s63;
    rt.leave();
    rt.keep(k45, &res46);
    res46
}

fn r3(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k64 = rt.key(4);
    k64.space(rt, b0);
    k64.space(rt, b1);
    k64.space(rt, b2);
    if let Some(v) = rt.look(&k64) {
        return v;
    }
    rt.enter();
    let s66 = zp::range(b2, 1, 2);
    let s67 = r10(rt, i, &i.k[1], &s66, b1, b0, b2);
    let res65 = s67;
    rt.leave();
    rt.keep(k64, &res65);
    res65
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k68 = rt.key(5);
    k68.path(a0);
    k68.space(rt, b0);
    if let Some(v) = rt.look(&k68) {
        return v;
    }
    rt.enter();
    let s71 = zp::res(b0, &i.l[0]);
    let p76 = zp::cat_path(a0, &i.k[2]);
    let s70 = {
      let mut acc74 = zp::Acc::new();
      for (h72, t73) in zp::groups(&s71) {
        rt.tick();
        let s77 = r11(rt, i, &p76, &t73);
        acc74.add(s77);
      }
      acc74.done()
    };
    let s79 = zp::res(b0, &i.l[1]);
    let p84 = zp::cat_path(a0, &i.k[3]);
    let s78 = {
      let mut acc82 = zp::Acc::new();
      for (h80, t81) in zp::groups(&s79) {
        rt.tick();
        let s85 = r12(rt, i, &p84, &t81);
        acc82.add(s85);
      }
      acc82.done()
    };
    let s86 = zp::union(&s70, &s78);
    let res69 = s86;
    rt.leave();
    rt.keep(k68, &res69);
    res69
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k87 = rt.key(6);
    k87.path(a0);
    k87.space(rt, b0);
    if let Some(v) = rt.look(&k87) {
        return v;
    }
    rt.enter();
    let s90 = zp::res(b0, &i.l[0]);
    let p95 = zp::cat_path(a0, &i.k[2]);
    let s89 = {
      let mut acc93 = zp::Acc::new();
      for (h91, t92) in zp::groups(&s90) {
        rt.tick();
        let s96 = r11(rt, i, &p95, &t92);
        acc93.add(s96);
      }
      acc93.done()
    };
    let s98 = zp::res(b0, &i.l[1]);
    let p103 = zp::cat_path(a0, &i.k[3]);
    let s97 = {
      let mut acc101 = zp::Acc::new();
      for (h99, t100) in zp::groups(&s98) {
        rt.tick();
        let s104 = r13(rt, i, &p103, &t100);
        acc101.add(s104);
      }
      acc101.done()
    };
    let s105 = zp::union(&s89, &s97);
    let res88 = s105;
    rt.leave();
    rt.keep(k87, &res88);
    res88
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k106 = rt.key(7);
    k106.path(a0);
    k106.space(rt, b0);
    if let Some(v) = rt.look(&k106) {
        return v;
    }
    rt.enter();
    let s109 = zp::res(b0, &i.l[0]);
    let p114 = zp::cat_path(a0, &i.k[2]);
    let s108 = {
      let mut acc112 = zp::Acc::new();
      for (h110, t111) in zp::groups(&s109) {
        rt.tick();
        let s115 = r14(rt, i, &p114, &t111);
        acc112.add(s115);
      }
      acc112.done()
    };
    let s117 = zp::res(b0, &i.l[1]);
    let p122 = zp::cat_path(a0, &i.k[3]);
    let s116 = {
      let mut acc120 = zp::Acc::new();
      for (h118, t119) in zp::groups(&s117) {
        rt.tick();
        let s123 = r15(rt, i, &p122, &t119);
        acc120.add(s123);
      }
      acc120.done()
    };
    let s124 = zp::union(&s108, &s116);
    let res107 = s124;
    rt.leave();
    rt.keep(k106, &res107);
    res107
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k125 = rt.key(8);
    k125.path(a0);
    k125.space(rt, b0);
    if let Some(v) = rt.look(&k125) {
        return v;
    }
    rt.enter();
    let s128 = zp::res(b0, &i.l[0]);
    let p133 = zp::cat_path(a0, &i.k[2]);
    let s127 = {
      let mut acc131 = zp::Acc::new();
      for (h129, t130) in zp::groups(&s128) {
        rt.tick();
        let s134 = r14(rt, i, &p133, &t130);
        acc131.add(s134);
      }
      acc131.done()
    };
    let s136 = zp::res(b0, &i.l[1]);
    let p141 = zp::cat_path(a0, &i.k[3]);
    let s135 = {
      let mut acc139 = zp::Acc::new();
      for (h137, t138) in zp::groups(&s136) {
        rt.tick();
        let s142 = r16(rt, i, &p141, &t138);
        acc139.add(s142);
      }
      acc139.done()
    };
    let s143 = zp::union(&s127, &s135);
    let res126 = s143;
    rt.leave();
    rt.keep(k125, &res126);
    res126
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k144 = rt.key(9);
    k144.path(a0);
    k144.space(rt, b0);
    if let Some(v) = rt.look(&k144) {
        return v;
    }
    rt.enter();
    let s147 = zp::res(b0, &i.l[0]);
    let p152 = zp::cat_path(a0, &i.k[2]);
    let s146 = {
      let mut acc150 = zp::Acc::new();
      for (h148, t149) in zp::groups(&s147) {
        rt.tick();
        let s153 = r17(rt, i, &p152, &t149);
        acc150.add(s153);
      }
      acc150.done()
    };
    let s155 = zp::res(b0, &i.l[1]);
    let p160 = zp::cat_path(a0, &i.k[3]);
    let s154 = {
      let mut acc158 = zp::Acc::new();
      for (h156, t157) in zp::groups(&s155) {
        rt.tick();
        let s161 = r18(rt, i, &p160, &t157);
        acc158.add(s161);
      }
      acc158.done()
    };
    let s162 = zp::union(&s146, &s154);
    let res145 = s162;
    rt.leave();
    rt.keep(k144, &res145);
    res145
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k163 = rt.key(10);
    k163.path(a0);
    k163.space(rt, b0);
    if let Some(v) = rt.look(&k163) {
        return v;
    }
    rt.enter();
    let s166 = zp::res(b0, &i.l[0]);
    let p171 = zp::cat_path(a0, &i.k[2]);
    let s165 = {
      let mut acc169 = zp::Acc::new();
      for (h167, t168) in zp::groups(&s166) {
        rt.tick();
        let s172 = r17(rt, i, &p171, &t168);
        acc169.add(s172);
      }
      acc169.done()
    };
    let s174 = zp::res(b0, &i.l[1]);
    let p179 = zp::cat_path(a0, &i.k[3]);
    let s173 = {
      let mut acc177 = zp::Acc::new();
      for (h175, t176) in zp::groups(&s174) {
        rt.tick();
        let s180 = r19(rt, i, &p179, &t176);
        acc177.add(s180);
      }
      acc177.done()
    };
    let s181 = zp::union(&s165, &s173);
    let res164 = s181;
    rt.leave();
    rt.keep(k163, &res164);
    res164
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k182 = rt.key(11);
    k182.path(a0);
    k182.space(rt, b0);
    k182.space(rt, b1);
    k182.space(rt, b2);
    k182.space(rt, b3);
    if let Some(v) = rt.look(&k182) {
        return v;
    }
    rt.enter();
    let s185 = zp::res(b0, &i.l[0]);
    let p186 = zp::cat_path(a0, &i.k[2]);
    let hs192 = rt.token(b1);
    let hs193 = rt.token(b2);
    let hs194 = rt.token(b3);
    let s184 = {
      let mut acc189 = zp::Acc::new();
      for (h187, t188) in zp::groups(&s185) {
        rt.tick();
        let mut k191 = rt.key(0xac369fcf4054c89f);
        k191.byte(h187);
        k191.space(rt, &t188);
        k191.path(&p186);
        k191.hash(hs192);
        k191.hash(hs193);
        k191.hash(hs194);
        let r190 = match rt.look(&k191) {
          Some(v) => v,
          None => {
            let s195 = r20(rt, i, &p186, &t188, b1, b2, b3);
            let v = s195;
            rt.keep(k191, &v);
            v
          }
        };
        acc189.add(r190);
      }
      acc189.done()
    };
    let s197 = zp::res(b0, &i.l[1]);
    let p198 = zp::cat_path(a0, &i.k[3]);
    let s196 = {
      let mut acc201 = zp::Acc::new();
      for (h199, t200) in zp::groups(&s197) {
        rt.tick();
        let mut k203 = rt.key(0x7d5d9a5622c4c943);
        k203.byte(h199);
        k203.space(rt, &t200);
        k203.path(&p198);
        k203.hash(hs192);
        k203.hash(hs193);
        k203.hash(hs194);
        let r202 = match rt.look(&k203) {
          Some(v) => v,
          None => {
            let s204 = r21(rt, i, &p198, &t200, b1, b2, b3);
            let v = s204;
            rt.keep(k203, &v);
            v
          }
        };
        acc201.add(r202);
      }
      acc201.done()
    };
    let s205 = zp::union(&s184, &s196);
    let res183 = s205;
    rt.leave();
    rt.keep(k182, &res183);
    res183
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k206 = rt.key(12);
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
        let s215 = r22(rt, i, &p214, &t211);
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
        let s223 = r23(rt, i, &p222, &t219);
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

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k225 = rt.key(13);
    k225.path(a0);
    k225.space(rt, b0);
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
        let s234 = r22(rt, i, &p233, &t230);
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
        let s242 = r13(rt, i, &p241, &t238);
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

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k244 = rt.key(14);
    k244.path(a0);
    k244.space(rt, b0);
    if let Some(v) = rt.look(&k244) {
        return v;
    }
    rt.enter();
    let s246 = r24(rt, i, &i.k[1], a0, b0);
    let res245 = s246;
    rt.leave();
    rt.keep(k244, &res245);
    res245
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k247 = rt.key(15);
    k247.path(a0);
    k247.space(rt, b0);
    if let Some(v) = rt.look(&k247) {
        return v;
    }
    rt.enter();
    let s250 = zp::res(b0, &i.l[0]);
    let p255 = zp::cat_path(a0, &i.k[2]);
    let s249 = {
      let mut acc253 = zp::Acc::new();
      for (h251, t252) in zp::groups(&s250) {
        rt.tick();
        let s256 = r25(rt, i, &p255, &t252);
        acc253.add(s256);
      }
      acc253.done()
    };
    let s258 = zp::res(b0, &i.l[1]);
    let p263 = zp::cat_path(a0, &i.k[3]);
    let s257 = {
      let mut acc261 = zp::Acc::new();
      for (h259, t260) in zp::groups(&s258) {
        rt.tick();
        let s264 = r26(rt, i, &p263, &t260);
        acc261.add(s264);
      }
      acc261.done()
    };
    let s265 = zp::union(&s249, &s257);
    let res248 = s265;
    rt.leave();
    rt.keep(k247, &res248);
    res248
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k266 = rt.key(16);
    k266.path(a0);
    k266.space(rt, b0);
    if let Some(v) = rt.look(&k266) {
        return v;
    }
    rt.enter();
    let s269 = zp::res(b0, &i.l[0]);
    let p274 = zp::cat_path(a0, &i.k[2]);
    let s268 = {
      let mut acc272 = zp::Acc::new();
      for (h270, t271) in zp::groups(&s269) {
        rt.tick();
        let s275 = r25(rt, i, &p274, &t271);
        acc272.add(s275);
      }
      acc272.done()
    };
    let s277 = zp::res(b0, &i.l[1]);
    let p282 = zp::cat_path(a0, &i.k[3]);
    let s276 = {
      let mut acc280 = zp::Acc::new();
      for (h278, t279) in zp::groups(&s277) {
        rt.tick();
        let s283 = r16(rt, i, &p282, &t279);
        acc280.add(s283);
      }
      acc280.done()
    };
    let s284 = zp::union(&s268, &s276);
    let res267 = s284;
    rt.leave();
    rt.keep(k266, &res267);
    res267
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s287 = zp::single(a0);
    let res286 = s287;
    res286
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k288 = rt.key(17);
    k288.path(a0);
    k288.space(rt, b0);
    if let Some(v) = rt.look(&k288) {
        return v;
    }
    rt.enter();
    let s291 = zp::res(b0, &i.l[0]);
    let p296 = zp::cat_path(a0, &i.k[2]);
    let s290 = {
      let mut acc294 = zp::Acc::new();
      for (h292, t293) in zp::groups(&s291) {
        rt.tick();
        let s297 = r27(rt, i, &p296, &t293);
        acc294.add(s297);
      }
      acc294.done()
    };
    let s299 = zp::res(b0, &i.l[1]);
    let p304 = zp::cat_path(a0, &i.k[3]);
    let s298 = {
      let mut acc302 = zp::Acc::new();
      for (h300, t301) in zp::groups(&s299) {
        rt.tick();
        let s305 = r28(rt, i, &p304, &t301);
        acc302.add(s305);
      }
      acc302.done()
    };
    let s306 = zp::union(&s290, &s298);
    let res289 = s306;
    rt.leave();
    rt.keep(k288, &res289);
    res289
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k307 = rt.key(18);
    k307.path(a0);
    k307.space(rt, b0);
    if let Some(v) = rt.look(&k307) {
        return v;
    }
    rt.enter();
    let s310 = zp::res(b0, &i.l[0]);
    let p315 = zp::cat_path(a0, &i.k[2]);
    let s309 = {
      let mut acc313 = zp::Acc::new();
      for (h311, t312) in zp::groups(&s310) {
        rt.tick();
        let s316 = r27(rt, i, &p315, &t312);
        acc313.add(s316);
      }
      acc313.done()
    };
    let s318 = zp::res(b0, &i.l[1]);
    let p323 = zp::cat_path(a0, &i.k[3]);
    let s317 = {
      let mut acc321 = zp::Acc::new();
      for (h319, t320) in zp::groups(&s318) {
        rt.tick();
        let s324 = r19(rt, i, &p323, &t320);
        acc321.add(s324);
      }
      acc321.done()
    };
    let s325 = zp::union(&s309, &s317);
    let res308 = s325;
    rt.leave();
    rt.keep(k307, &res308);
    res308
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s328 = zp::single(a0);
    let res327 = s328;
    res327
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k329 = rt.key(19);
    k329.path(a0);
    k329.space(rt, b0);
    k329.space(rt, b1);
    k329.space(rt, b2);
    k329.space(rt, b3);
    if let Some(v) = rt.look(&k329) {
        return v;
    }
    rt.enter();
    let s332 = zp::res(b0, &i.l[0]);
    let p333 = zp::cat_path(a0, &i.k[2]);
    let hs339 = rt.token(b1);
    let hs340 = rt.token(b2);
    let hs341 = rt.token(b3);
    let s331 = {
      let mut acc336 = zp::Acc::new();
      for (h334, t335) in zp::groups(&s332) {
        rt.tick();
        let mut k338 = rt.key(0x706a39f6f2d1f596);
        k338.byte(h334);
        k338.space(rt, &t335);
        k338.path(&p333);
        k338.hash(hs339);
        k338.hash(hs340);
        k338.hash(hs341);
        let r337 = match rt.look(&k338) {
          Some(v) => v,
          None => {
            let s342 = r29(rt, i, &p333, &t335, b1, b2, b3);
            let v = s342;
            rt.keep(k338, &v);
            v
          }
        };
        acc336.add(r337);
      }
      acc336.done()
    };
    let s344 = zp::res(b0, &i.l[1]);
    let p345 = zp::cat_path(a0, &i.k[3]);
    let s343 = {
      let mut acc348 = zp::Acc::new();
      for (h346, t347) in zp::groups(&s344) {
        rt.tick();
        let mut k350 = rt.key(0x4191347dd541f63a);
        k350.byte(h346);
        k350.space(rt, &t347);
        k350.path(&p345);
        k350.hash(hs339);
        k350.hash(hs340);
        k350.hash(hs341);
        let r349 = match rt.look(&k350) {
          Some(v) => v,
          None => {
            let s351 = r30(rt, i, &p345, &t347, b1, b2, b3);
            let v = s351;
            rt.keep(k350, &v);
            v
          }
        };
        acc348.add(r349);
      }
      acc348.done()
    };
    let s352 = zp::union(&s331, &s343);
    let res330 = s352;
    rt.leave();
    rt.keep(k329, &res330);
    res330
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k353 = rt.key(20);
    k353.path(a0);
    k353.space(rt, b0);
    k353.space(rt, b1);
    k353.space(rt, b2);
    k353.space(rt, b3);
    if let Some(v) = rt.look(&k353) {
        return v;
    }
    rt.enter();
    let s356 = zp::res(b0, &i.l[0]);
    let p357 = zp::cat_path(a0, &i.k[2]);
    let hs363 = rt.token(b1);
    let hs364 = rt.token(b2);
    let hs365 = rt.token(b3);
    let s355 = {
      let mut acc360 = zp::Acc::new();
      for (h358, t359) in zp::groups(&s356) {
        rt.tick();
        let mut k362 = rt.key(0x5b880110d47b6d9c);
        k362.byte(h358);
        k362.space(rt, &t359);
        k362.path(&p357);
        k362.hash(hs363);
        k362.hash(hs364);
        k362.hash(hs365);
        let r361 = match rt.look(&k362) {
          Some(v) => v,
          None => {
            let s366 = r29(rt, i, &p357, &t359, b1, b2, b3);
            let v = s366;
            rt.keep(k362, &v);
            v
          }
        };
        acc360.add(r361);
      }
      acc360.done()
    };
    let s368 = zp::res(b0, &i.l[1]);
    let p369 = zp::cat_path(a0, &i.k[3]);
    let s367 = {
      let mut acc372 = zp::Acc::new();
      for (h370, t371) in zp::groups(&s368) {
        rt.tick();
        let mut k374 = rt.key(0x31247370743e7320);
        k374.byte(h370);
        k374.space(rt, &t371);
        k374.path(&p369);
        k374.hash(hs363);
        k374.hash(hs364);
        k374.hash(hs365);
        let r373 = match rt.look(&k374) {
          Some(v) => v,
          None => {
            let s375 = r31(rt, i, &p369, &t371, b1, b2, b3);
            let v = s375;
            rt.keep(k374, &v);
            v
          }
        };
        acc372.add(r373);
      }
      acc372.done()
    };
    let s376 = zp::union(&s355, &s367);
    let res354 = s376;
    rt.leave();
    rt.keep(k353, &res354);
    res354
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k377 = rt.key(21);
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
        let s386 = r32(rt, i, &p385, &t382);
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
        let s394 = r33(rt, i, &p393, &t390);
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

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k396 = rt.key(22);
    k396.path(a0);
    k396.space(rt, b0);
    if let Some(v) = rt.look(&k396) {
        return v;
    }
    rt.enter();
    let s399 = zp::res(b0, &i.l[0]);
    let p404 = zp::cat_path(a0, &i.k[2]);
    let s398 = {
      let mut acc402 = zp::Acc::new();
      for (h400, t401) in zp::groups(&s399) {
        rt.tick();
        let s405 = r32(rt, i, &p404, &t401);
        acc402.add(s405);
      }
      acc402.done()
    };
    let s407 = zp::res(b0, &i.l[1]);
    let p412 = zp::cat_path(a0, &i.k[3]);
    let s406 = {
      let mut acc410 = zp::Acc::new();
      for (h408, t409) in zp::groups(&s407) {
        rt.tick();
        let s413 = r13(rt, i, &p412, &t409);
        acc410.add(s413);
      }
      acc410.done()
    };
    let s414 = zp::union(&s398, &s406);
    let res397 = s414;
    rt.leave();
    rt.keep(k396, &res397);
    res397
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k415 = rt.key(23);
    k415.path(a0);
    k415.path(a1);
    k415.space(rt, b0);
    if let Some(v) = rt.look(&k415) {
        return v;
    }
    rt.enter();
    let s418 = zp::res(b0, &i.l[0]);
    let p423 = zp::cat_path(a0, &i.k[2]);
    let s417 = {
      let mut acc421 = zp::Acc::new();
      for (h419, t420) in zp::groups(&s418) {
        rt.tick();
        let s424 = r34(rt, i, &p423, a1, &t420);
        acc421.add(s424);
      }
      acc421.done()
    };
    let s426 = zp::res(b0, &i.l[1]);
    let p431 = zp::cat_path(a0, &i.k[3]);
    let s425 = {
      let mut acc429 = zp::Acc::new();
      for (h427, t428) in zp::groups(&s426) {
        rt.tick();
        let s432 = r35(rt, i, &p431, a1, &t428);
        acc429.add(s432);
      }
      acc429.done()
    };
    let s433 = zp::union(&s417, &s425);
    let res416 = s433;
    rt.leave();
    rt.keep(k415, &res416);
    res416
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k434 = rt.key(24);
    k434.path(a0);
    k434.space(rt, b0);
    if let Some(v) = rt.look(&k434) {
        return v;
    }
    rt.enter();
    let s437 = zp::res(b0, &i.l[0]);
    let p442 = zp::cat_path(a0, &i.k[2]);
    let s436 = {
      let mut acc440 = zp::Acc::new();
      for (h438, t439) in zp::groups(&s437) {
        rt.tick();
        let s443 = r36(rt, i, &p442, &t439);
        acc440.add(s443);
      }
      acc440.done()
    };
    let s445 = zp::res(b0, &i.l[1]);
    let p450 = zp::cat_path(a0, &i.k[3]);
    let s444 = {
      let mut acc448 = zp::Acc::new();
      for (h446, t447) in zp::groups(&s445) {
        rt.tick();
        let s451 = r37(rt, i, &p450, &t447);
        acc448.add(s451);
      }
      acc448.done()
    };
    let s452 = zp::union(&s436, &s444);
    let res435 = s452;
    rt.leave();
    rt.keep(k434, &res435);
    res435
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k453 = rt.key(25);
    k453.path(a0);
    k453.space(rt, b0);
    if let Some(v) = rt.look(&k453) {
        return v;
    }
    rt.enter();
    let s456 = zp::res(b0, &i.l[0]);
    let p461 = zp::cat_path(a0, &i.k[2]);
    let s455 = {
      let mut acc459 = zp::Acc::new();
      for (h457, t458) in zp::groups(&s456) {
        rt.tick();
        let s462 = r36(rt, i, &p461, &t458);
        acc459.add(s462);
      }
      acc459.done()
    };
    let s464 = zp::res(b0, &i.l[1]);
    let p469 = zp::cat_path(a0, &i.k[3]);
    let s463 = {
      let mut acc467 = zp::Acc::new();
      for (h465, t466) in zp::groups(&s464) {
        rt.tick();
        let s470 = r16(rt, i, &p469, &t466);
        acc467.add(s470);
      }
      acc467.done()
    };
    let s471 = zp::union(&s455, &s463);
    let res454 = s471;
    rt.leave();
    rt.keep(k453, &res454);
    res454
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k472 = rt.key(26);
    k472.path(a0);
    k472.space(rt, b0);
    if let Some(v) = rt.look(&k472) {
        return v;
    }
    rt.enter();
    let s475 = zp::res(b0, &i.l[0]);
    let p480 = zp::cat_path(a0, &i.k[2]);
    let s474 = {
      let mut acc478 = zp::Acc::new();
      for (h476, t477) in zp::groups(&s475) {
        rt.tick();
        let s481 = r38(rt, i, &p480, &t477);
        acc478.add(s481);
      }
      acc478.done()
    };
    let s483 = zp::res(b0, &i.l[1]);
    let p488 = zp::cat_path(a0, &i.k[3]);
    let s482 = {
      let mut acc486 = zp::Acc::new();
      for (h484, t485) in zp::groups(&s483) {
        rt.tick();
        let s489 = r39(rt, i, &p488, &t485);
        acc486.add(s489);
      }
      acc486.done()
    };
    let s490 = zp::union(&s474, &s482);
    let res473 = s490;
    rt.leave();
    rt.keep(k472, &res473);
    res473
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k491 = rt.key(27);
    k491.path(a0);
    k491.space(rt, b0);
    if let Some(v) = rt.look(&k491) {
        return v;
    }
    rt.enter();
    let s494 = zp::res(b0, &i.l[0]);
    let p499 = zp::cat_path(a0, &i.k[2]);
    let s493 = {
      let mut acc497 = zp::Acc::new();
      for (h495, t496) in zp::groups(&s494) {
        rt.tick();
        let s500 = r38(rt, i, &p499, &t496);
        acc497.add(s500);
      }
      acc497.done()
    };
    let s502 = zp::res(b0, &i.l[1]);
    let p507 = zp::cat_path(a0, &i.k[3]);
    let s501 = {
      let mut acc505 = zp::Acc::new();
      for (h503, t504) in zp::groups(&s502) {
        rt.tick();
        let s508 = r19(rt, i, &p507, &t504);
        acc505.add(s508);
      }
      acc505.done()
    };
    let s509 = zp::union(&s493, &s501);
    let res492 = s509;
    rt.leave();
    rt.keep(k491, &res492);
    res492
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k510 = rt.key(28);
    k510.path(a0);
    k510.space(rt, b0);
    k510.space(rt, b1);
    k510.space(rt, b2);
    k510.space(rt, b3);
    if let Some(v) = rt.look(&k510) {
        return v;
    }
    rt.enter();
    let s513 = zp::res(b0, &i.l[0]);
    let p514 = zp::cat_path(a0, &i.k[2]);
    let hs520 = rt.token(b1);
    let hs521 = rt.token(b2);
    let hs522 = rt.token(b3);
    let s512 = {
      let mut acc517 = zp::Acc::new();
      for (h515, t516) in zp::groups(&s513) {
        rt.tick();
        let mut k519 = rt.key(0x1fbb9b3886f89a93);
        k519.byte(h515);
        k519.space(rt, &t516);
        k519.path(&p514);
        k519.hash(hs520);
        k519.hash(hs521);
        k519.hash(hs522);
        let r518 = match rt.look(&k519) {
          Some(v) => v,
          None => {
            let s523 = r40(rt, i, &p514, &t516, b1, b2, b3);
            let v = s523;
            rt.keep(k519, &v);
            v
          }
        };
        acc517.add(r518);
      }
      acc517.done()
    };
    let s525 = zp::res(b0, &i.l[1]);
    let p526 = zp::cat_path(a0, &i.k[3]);
    let s524 = {
      let mut acc529 = zp::Acc::new();
      for (h527, t528) in zp::groups(&s525) {
        rt.tick();
        let mut k531 = rt.key(0xf0e295bf69689b37);
        k531.byte(h527);
        k531.space(rt, &t528);
        k531.path(&p526);
        k531.hash(hs520);
        k531.hash(hs521);
        k531.hash(hs522);
        let r530 = match rt.look(&k531) {
          Some(v) => v,
          None => {
            let s532 = r41(rt, i, &p526, &t528, b1, b2, b3);
            let v = s532;
            rt.keep(k531, &v);
            v
          }
        };
        acc529.add(r530);
      }
      acc529.done()
    };
    let s533 = zp::union(&s512, &s524);
    let res511 = s533;
    rt.leave();
    rt.keep(k510, &res511);
    res511
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k534 = rt.key(29);
    k534.path(a0);
    k534.space(rt, b0);
    k534.space(rt, b1);
    k534.space(rt, b2);
    k534.space(rt, b3);
    if let Some(v) = rt.look(&k534) {
        return v;
    }
    rt.enter();
    let s537 = zp::res(b0, &i.l[0]);
    let p538 = zp::cat_path(a0, &i.k[2]);
    let hs544 = rt.token(b1);
    let hs545 = rt.token(b2);
    let hs546 = rt.token(b3);
    let s536 = {
      let mut acc541 = zp::Acc::new();
      for (h539, t540) in zp::groups(&s537) {
        rt.tick();
        let mut k543 = rt.key(0x0ad9625268a21299);
        k543.byte(h539);
        k543.space(rt, &t540);
        k543.path(&p538);
        k543.hash(hs544);
        k543.hash(hs545);
        k543.hash(hs546);
        let r542 = match rt.look(&k543) {
          Some(v) => v,
          None => {
            let s547 = r40(rt, i, &p538, &t540, b1, b2, b3);
            let v = s547;
            rt.keep(k543, &v);
            v
          }
        };
        acc541.add(r542);
      }
      acc541.done()
    };
    let s549 = zp::res(b0, &i.l[1]);
    let p550 = zp::cat_path(a0, &i.k[3]);
    let s548 = {
      let mut acc553 = zp::Acc::new();
      for (h551, t552) in zp::groups(&s549) {
        rt.tick();
        let mut k555 = rt.key(0x29bc6d3b22b6887d);
        k555.byte(h551);
        k555.space(rt, &t552);
        k555.path(&p550);
        k555.hash(hs544);
        k555.hash(hs545);
        k555.hash(hs546);
        let r554 = match rt.look(&k555) {
          Some(v) => v,
          None => {
            let s556 = r31(rt, i, &p550, &t552, b1, b2, b3);
            let v = s556;
            rt.keep(k555, &v);
            v
          }
        };
        acc553.add(r554);
      }
      acc553.done()
    };
    let s557 = zp::union(&s536, &s548);
    let res535 = s557;
    rt.leave();
    rt.keep(k534, &res535);
    res535
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k558 = rt.key(30);
    k558.path(a0);
    k558.space(rt, b0);
    k558.space(rt, b1);
    k558.space(rt, b2);
    k558.space(rt, b3);
    if let Some(v) = rt.look(&k558) {
        return v;
    }
    rt.enter();
    let s561 = zp::single(a0);
    let s560 = {
      let mut cur562 = s561.clone();
      loop {
        rt.tick();
        let step563 = {
          let s564 = zp::inter(&cur562, b3);
          let s565 = zp::inter(&cur562, b3);
          let s566 = zp::res(b2, &s565);
          let s567 = r42(rt, i, &s566);
          let s568 = zp::inter(&s567, b3);
          let s569 = zp::union(&s564, &s568);
          s569
        };
        if !zp::grow(&mut cur562, step563) {
          break;
        }
      }
      cur562
    };
    let s570 = {
      let mut cur571 = s561.clone();
      loop {
        rt.tick();
        let step572 = {
          let s573 = zp::inter(&cur571, b3);
          let s574 = zp::inter(&cur571, b3);
          let s575 = zp::res(b1, &s574);
          let s576 = r42(rt, i, &s575);
          let s577 = zp::inter(&s576, b3);
          let s578 = zp::union(&s573, &s577);
          s578
        };
        if !zp::grow(&mut cur571, step572) {
          break;
        }
      }
      cur571
    };
    let s579 = zp::inter(&s560, &s570);
    let s580 = zp::sub(&s579, &s561);
    let s581 = zp::wrap(&s580, a0);
    let s582 = zp::sub(&s560, &s570);
    let s583 = r3(rt, i, b2, b1, &s582);
    let s584 = zp::sub(&s570, &s560);
    let s585 = r3(rt, i, b2, b1, &s584);
    let s586 = zp::sub(b3, &s560);
    let s587 = zp::sub(&s586, &s570);
    let s588 = r3(rt, i, b2, b1, &s587);
    let s589 = zp::union_all(&[&s581, &s583, &s585, &s588]);
    let res559 = s589;
    rt.leave();
    rt.keep(k558, &res559);
    res559
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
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
        let s607 = r44(rt, i, &p606, &t603);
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

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k609 = rt.key(32);
    k609.path(a0);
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
        let s618 = r43(rt, i, &p617, &t614);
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
        let s626 = r13(rt, i, &p625, &t622);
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

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k628 = rt.key(33);
    k628.path(a0);
    k628.path(a1);
    k628.space(rt, b0);
    if let Some(v) = rt.look(&k628) {
        return v;
    }
    rt.enter();
    let s631 = zp::res(b0, &i.l[0]);
    let p636 = zp::cat_path(a0, &i.k[2]);
    let s630 = {
      let mut acc634 = zp::Acc::new();
      for (h632, t633) in zp::groups(&s631) {
        rt.tick();
        let s637 = r45(rt, i, &p636, a1, &t633);
        acc634.add(s637);
      }
      acc634.done()
    };
    let s639 = zp::res(b0, &i.l[1]);
    let p644 = zp::cat_path(a0, &i.k[3]);
    let s638 = {
      let mut acc642 = zp::Acc::new();
      for (h640, t641) in zp::groups(&s639) {
        rt.tick();
        let s645 = r46(rt, i, &p644, a1, &t641);
        acc642.add(s645);
      }
      acc642.done()
    };
    let s646 = zp::union(&s630, &s638);
    let res629 = s646;
    rt.leave();
    rt.keep(k628, &res629);
    res629
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k647 = rt.key(34);
    k647.path(a0);
    k647.path(a1);
    k647.space(rt, b0);
    if let Some(v) = rt.look(&k647) {
        return v;
    }
    rt.enter();
    let s650 = zp::res(b0, &i.l[0]);
    let p655 = zp::cat_path(a0, &i.k[2]);
    let s649 = {
      let mut acc653 = zp::Acc::new();
      for (h651, t652) in zp::groups(&s650) {
        rt.tick();
        let s656 = r45(rt, i, &p655, a1, &t652);
        acc653.add(s656);
      }
      acc653.done()
    };
    let s658 = zp::res(b0, &i.l[1]);
    let p663 = zp::cat_path(a0, &i.k[3]);
    let s657 = {
      let mut acc661 = zp::Acc::new();
      for (h659, t660) in zp::groups(&s658) {
        rt.tick();
        let s664 = r47(rt, i, &p663, a1, &t660);
        acc661.add(s664);
      }
      acc661.done()
    };
    let s665 = zp::union(&s649, &s657);
    let res648 = s665;
    rt.leave();
    rt.keep(k647, &res648);
    res648
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k666 = rt.key(35);
    k666.path(a0);
    k666.space(rt, b0);
    if let Some(v) = rt.look(&k666) {
        return v;
    }
    rt.enter();
    let s669 = zp::res(b0, &i.l[0]);
    let p674 = zp::cat_path(a0, &i.k[2]);
    let s668 = {
      let mut acc672 = zp::Acc::new();
      for (h670, t671) in zp::groups(&s669) {
        rt.tick();
        let s675 = r48(rt, i, &p674, &t671);
        acc672.add(s675);
      }
      acc672.done()
    };
    let s677 = zp::res(b0, &i.l[1]);
    let p682 = zp::cat_path(a0, &i.k[3]);
    let s676 = {
      let mut acc680 = zp::Acc::new();
      for (h678, t679) in zp::groups(&s677) {
        rt.tick();
        let s683 = r49(rt, i, &p682, &t679);
        acc680.add(s683);
      }
      acc680.done()
    };
    let s684 = zp::union(&s668, &s676);
    let res667 = s684;
    rt.leave();
    rt.keep(k666, &res667);
    res667
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k685 = rt.key(36);
    k685.path(a0);
    k685.space(rt, b0);
    if let Some(v) = rt.look(&k685) {
        return v;
    }
    rt.enter();
    let s688 = zp::res(b0, &i.l[0]);
    let p693 = zp::cat_path(a0, &i.k[2]);
    let s687 = {
      let mut acc691 = zp::Acc::new();
      for (h689, t690) in zp::groups(&s688) {
        rt.tick();
        let s694 = r48(rt, i, &p693, &t690);
        acc691.add(s694);
      }
      acc691.done()
    };
    let s696 = zp::res(b0, &i.l[1]);
    let p701 = zp::cat_path(a0, &i.k[3]);
    let s695 = {
      let mut acc699 = zp::Acc::new();
      for (h697, t698) in zp::groups(&s696) {
        rt.tick();
        let s702 = r16(rt, i, &p701, &t698);
        acc699.add(s702);
      }
      acc699.done()
    };
    let s703 = zp::union(&s687, &s695);
    let res686 = s703;
    rt.leave();
    rt.keep(k685, &res686);
    res686
}

fn r38(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k704 = rt.key(37);
    k704.path(a0);
    k704.space(rt, b0);
    if let Some(v) = rt.look(&k704) {
        return v;
    }
    rt.enter();
    let s707 = zp::res(b0, &i.l[0]);
    let p712 = zp::cat_path(a0, &i.k[2]);
    let s706 = {
      let mut acc710 = zp::Acc::new();
      for (h708, t709) in zp::groups(&s707) {
        rt.tick();
        let s713 = r50(rt, i, &p712, &t709);
        acc710.add(s713);
      }
      acc710.done()
    };
    let s715 = zp::res(b0, &i.l[1]);
    let p720 = zp::cat_path(a0, &i.k[3]);
    let s714 = {
      let mut acc718 = zp::Acc::new();
      for (h716, t717) in zp::groups(&s715) {
        rt.tick();
        let s721 = r51(rt, i, &p720, &t717);
        acc718.add(s721);
      }
      acc718.done()
    };
    let s722 = zp::union(&s706, &s714);
    let res705 = s722;
    rt.leave();
    rt.keep(k704, &res705);
    res705
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k723 = rt.key(38);
    k723.path(a0);
    k723.space(rt, b0);
    if let Some(v) = rt.look(&k723) {
        return v;
    }
    rt.enter();
    let s726 = zp::res(b0, &i.l[0]);
    let p731 = zp::cat_path(a0, &i.k[2]);
    let s725 = {
      let mut acc729 = zp::Acc::new();
      for (h727, t728) in zp::groups(&s726) {
        rt.tick();
        let s732 = r50(rt, i, &p731, &t728);
        acc729.add(s732);
      }
      acc729.done()
    };
    let s734 = zp::res(b0, &i.l[1]);
    let p739 = zp::cat_path(a0, &i.k[3]);
    let s733 = {
      let mut acc737 = zp::Acc::new();
      for (h735, t736) in zp::groups(&s734) {
        rt.tick();
        let s740 = r19(rt, i, &p739, &t736);
        acc737.add(s740);
      }
      acc737.done()
    };
    let s741 = zp::union(&s725, &s733);
    let res724 = s741;
    rt.leave();
    rt.keep(k723, &res724);
    res724
}

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k742 = rt.key(39);
    k742.path(a0);
    k742.space(rt, b0);
    k742.space(rt, b1);
    k742.space(rt, b2);
    k742.space(rt, b3);
    if let Some(v) = rt.look(&k742) {
        return v;
    }
    rt.enter();
    let s745 = zp::res(b0, &i.l[0]);
    let p746 = zp::cat_path(a0, &i.k[2]);
    let hs752 = rt.token(b1);
    let hs753 = rt.token(b2);
    let hs754 = rt.token(b3);
    let s744 = {
      let mut acc749 = zp::Acc::new();
      for (h747, t748) in zp::groups(&s745) {
        rt.tick();
        let mut k751 = rt.key(0xf1696811064464e1);
        k751.byte(h747);
        k751.space(rt, &t748);
        k751.path(&p746);
        k751.hash(hs752);
        k751.hash(hs753);
        k751.hash(hs754);
        let r750 = match rt.look(&k751) {
          Some(v) => v,
          None => {
            let s755 = r52(rt, i, &p746, &t748, b1, b2, b3);
            let v = s755;
            rt.keep(k751, &v);
            v
          }
        };
        acc749.add(r750);
      }
      acc749.done()
    };
    let s757 = zp::res(b0, &i.l[1]);
    let p758 = zp::cat_path(a0, &i.k[3]);
    let s756 = {
      let mut acc761 = zp::Acc::new();
      for (h759, t760) in zp::groups(&s757) {
        rt.tick();
        let mut k763 = rt.key(0xc2906297e8b46585);
        k763.byte(h759);
        k763.space(rt, &t760);
        k763.path(&p758);
        k763.hash(hs752);
        k763.hash(hs753);
        k763.hash(hs754);
        let r762 = match rt.look(&k763) {
          Some(v) => v,
          None => {
            let s764 = r53(rt, i, &p758, &t760, b1, b2, b3);
            let v = s764;
            rt.keep(k763, &v);
            v
          }
        };
        acc761.add(r762);
      }
      acc761.done()
    };
    let s765 = zp::union(&s744, &s756);
    let res743 = s765;
    rt.leave();
    rt.keep(k742, &res743);
    res743
}

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k766 = rt.key(40);
    k766.path(a0);
    k766.space(rt, b0);
    k766.space(rt, b1);
    k766.space(rt, b2);
    k766.space(rt, b3);
    if let Some(v) = rt.look(&k766) {
        return v;
    }
    rt.enter();
    let s769 = zp::res(b0, &i.l[0]);
    let p770 = zp::cat_path(a0, &i.k[2]);
    let hs776 = rt.token(b1);
    let hs777 = rt.token(b2);
    let hs778 = rt.token(b3);
    let s768 = {
      let mut acc773 = zp::Acc::new();
      for (h771, t772) in zp::groups(&s769) {
        rt.tick();
        let mut k775 = rt.key(0xdc872f2ae7eddce7);
        k775.byte(h771);
        k775.space(rt, &t772);
        k775.path(&p770);
        k775.hash(hs776);
        k775.hash(hs777);
        k775.hash(hs778);
        let r774 = match rt.look(&k775) {
          Some(v) => v,
          None => {
            let s779 = r52(rt, i, &p770, &t772, b1, b2, b3);
            let v = s779;
            rt.keep(k775, &v);
            v
          }
        };
        acc773.add(r774);
      }
      acc773.done()
    };
    let s781 = zp::res(b0, &i.l[1]);
    let p782 = zp::cat_path(a0, &i.k[3]);
    let s780 = {
      let mut acc785 = zp::Acc::new();
      for (h783, t784) in zp::groups(&s781) {
        rt.tick();
        let mut k787 = rt.key(0xfff7fb6ee6097889);
        k787.byte(h783);
        k787.space(rt, &t784);
        k787.path(&p782);
        k787.hash(hs776);
        k787.hash(hs777);
        k787.hash(hs778);
        let r786 = match rt.look(&k787) {
          Some(v) => v,
          None => {
            let s788 = r31(rt, i, &p782, &t784, b1, b2, b3);
            let v = s788;
            rt.keep(k787, &v);
            v
          }
        };
        acc785.add(r786);
      }
      acc785.done()
    };
    let s789 = zp::union(&s768, &s780);
    let res767 = s789;
    rt.leave();
    rt.keep(k766, &res767);
    res767
}

fn r42(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k790 = rt.key(41);
    k790.space(rt, b0);
    if let Some(v) = rt.look(&k790) {
        return v;
    }
    rt.enter();
    let s793 = zp::res(b0, &i.l[0]);
    let s792 = {
      let mut acc796 = zp::Acc::new();
      for (h794, t795) in zp::groups(&s793) {
        rt.tick();
        let s798 = r54(rt, i, &t795);
        acc796.add(s798);
      }
      acc796.done()
    };
    let s800 = zp::res(b0, &i.l[1]);
    let s799 = {
      let mut acc803 = zp::Acc::new();
      for (h801, t802) in zp::groups(&s800) {
        rt.tick();
        let s805 = r55(rt, i, &t802);
        acc803.add(s805);
      }
      acc803.done()
    };
    let s806 = zp::union(&s792, &s799);
    let res791 = s806;
    rt.leave();
    rt.keep(k790, &res791);
    res791
}

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k807 = rt.key(42);
    k807.path(a0);
    k807.space(rt, b0);
    if let Some(v) = rt.look(&k807) {
        return v;
    }
    rt.enter();
    let s810 = zp::res(b0, &i.l[1]);
    let p815 = zp::cat_path(a0, &i.k[3]);
    let s809 = {
      let mut acc813 = zp::Acc::new();
      for (h811, t812) in zp::groups(&s810) {
        rt.tick();
        let s816 = r56(rt, i, &p815, &t812);
        acc813.add(s816);
      }
      acc813.done()
    };
    let res808 = s809;
    rt.leave();
    rt.keep(k807, &res808);
    res808
}

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k817 = rt.key(43);
    k817.path(a0);
    k817.space(rt, b0);
    if let Some(v) = rt.look(&k817) {
        return v;
    }
    rt.enter();
    let s820 = zp::res(b0, &i.l[1]);
    let p825 = zp::cat_path(a0, &i.k[3]);
    let s819 = {
      let mut acc823 = zp::Acc::new();
      for (h821, t822) in zp::groups(&s820) {
        rt.tick();
        let s826 = r13(rt, i, &p825, &t822);
        acc823.add(s826);
      }
      acc823.done()
    };
    let res818 = s819;
    rt.leave();
    rt.keep(k817, &res818);
    res818
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k827 = rt.key(44);
    k827.path(a0);
    k827.path(a1);
    k827.space(rt, b0);
    if let Some(v) = rt.look(&k827) {
        return v;
    }
    rt.enter();
    let s830 = zp::res(b0, &i.l[0]);
    let p835 = zp::cat_path(a0, &i.k[2]);
    let s829 = {
      let mut acc833 = zp::Acc::new();
      for (h831, t832) in zp::groups(&s830) {
        rt.tick();
        let s836 = r57(rt, i, &p835, a1, &t832);
        acc833.add(s836);
      }
      acc833.done()
    };
    let s838 = zp::res(b0, &i.l[1]);
    let p843 = zp::cat_path(a0, &i.k[3]);
    let s837 = {
      let mut acc841 = zp::Acc::new();
      for (h839, t840) in zp::groups(&s838) {
        rt.tick();
        let s844 = r58(rt, i, &p843, a1, &t840);
        acc841.add(s844);
      }
      acc841.done()
    };
    let s845 = zp::union(&s829, &s837);
    let res828 = s845;
    rt.leave();
    rt.keep(k827, &res828);
    res828
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k846 = rt.key(45);
    k846.path(a0);
    k846.path(a1);
    k846.space(rt, b0);
    if let Some(v) = rt.look(&k846) {
        return v;
    }
    rt.enter();
    let s849 = zp::res(b0, &i.l[0]);
    let p854 = zp::cat_path(a0, &i.k[2]);
    let s848 = {
      let mut acc852 = zp::Acc::new();
      for (h850, t851) in zp::groups(&s849) {
        rt.tick();
        let s855 = r57(rt, i, &p854, a1, &t851);
        acc852.add(s855);
      }
      acc852.done()
    };
    let s857 = zp::res(b0, &i.l[1]);
    let p862 = zp::cat_path(a0, &i.k[3]);
    let s856 = {
      let mut acc860 = zp::Acc::new();
      for (h858, t859) in zp::groups(&s857) {
        rt.tick();
        let s863 = r47(rt, i, &p862, a1, &t859);
        acc860.add(s863);
      }
      acc860.done()
    };
    let s864 = zp::union(&s848, &s856);
    let res847 = s864;
    rt.leave();
    rt.keep(k846, &res847);
    res847
}

fn r47(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let p867 = zp::cat_path(a0, a1);
    let s868 = zp::single(&p867);
    let res866 = s868;
    res866
}

fn r48(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k869 = rt.key(46);
    k869.path(a0);
    k869.space(rt, b0);
    if let Some(v) = rt.look(&k869) {
        return v;
    }
    rt.enter();
    let s872 = zp::res(b0, &i.l[1]);
    let p877 = zp::cat_path(a0, &i.k[3]);
    let s871 = {
      let mut acc875 = zp::Acc::new();
      for (h873, t874) in zp::groups(&s872) {
        rt.tick();
        let s878 = r59(rt, i, &p877, &t874);
        acc875.add(s878);
      }
      acc875.done()
    };
    let res870 = s871;
    rt.leave();
    rt.keep(k869, &res870);
    res870
}

fn r49(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k879 = rt.key(47);
    k879.path(a0);
    k879.space(rt, b0);
    if let Some(v) = rt.look(&k879) {
        return v;
    }
    rt.enter();
    let s882 = zp::res(b0, &i.l[1]);
    let p887 = zp::cat_path(a0, &i.k[3]);
    let s881 = {
      let mut acc885 = zp::Acc::new();
      for (h883, t884) in zp::groups(&s882) {
        rt.tick();
        let s888 = r16(rt, i, &p887, &t884);
        acc885.add(s888);
      }
      acc885.done()
    };
    let res880 = s881;
    rt.leave();
    rt.keep(k879, &res880);
    res880
}

fn r50(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k889 = rt.key(48);
    k889.path(a0);
    k889.space(rt, b0);
    if let Some(v) = rt.look(&k889) {
        return v;
    }
    rt.enter();
    let s892 = zp::res(b0, &i.l[1]);
    let p897 = zp::cat_path(a0, &i.k[3]);
    let s891 = {
      let mut acc895 = zp::Acc::new();
      for (h893, t894) in zp::groups(&s892) {
        rt.tick();
        let s898 = r60(rt, i, &p897, &t894);
        acc895.add(s898);
      }
      acc895.done()
    };
    let res890 = s891;
    rt.leave();
    rt.keep(k889, &res890);
    res890
}

fn r51(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k899 = rt.key(49);
    k899.path(a0);
    k899.space(rt, b0);
    if let Some(v) = rt.look(&k899) {
        return v;
    }
    rt.enter();
    let s902 = zp::res(b0, &i.l[1]);
    let p907 = zp::cat_path(a0, &i.k[3]);
    let s901 = {
      let mut acc905 = zp::Acc::new();
      for (h903, t904) in zp::groups(&s902) {
        rt.tick();
        let s908 = r19(rt, i, &p907, &t904);
        acc905.add(s908);
      }
      acc905.done()
    };
    let res900 = s901;
    rt.leave();
    rt.keep(k899, &res900);
    res900
}

fn r52(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k909 = rt.key(50);
    k909.path(a0);
    k909.space(rt, b0);
    k909.space(rt, b1);
    k909.space(rt, b2);
    k909.space(rt, b3);
    if let Some(v) = rt.look(&k909) {
        return v;
    }
    rt.enter();
    let s912 = zp::res(b0, &i.l[0]);
    let p913 = zp::cat_path(a0, &i.k[2]);
    let hs919 = rt.token(b1);
    let hs920 = rt.token(b2);
    let hs921 = rt.token(b3);
    let s911 = {
      let mut acc916 = zp::Acc::new();
      for (h914, t915) in zp::groups(&s912) {
        rt.tick();
        let mut k918 = rt.key(0xa0bac9529a6b09de);
        k918.byte(h914);
        k918.space(rt, &t915);
        k918.path(&p913);
        k918.hash(hs919);
        k918.hash(hs920);
        k918.hash(hs921);
        let r917 = match rt.look(&k918) {
          Some(v) => v,
          None => {
            let s922 = r61(rt, i, &p913, &t915, b1, b2, b3);
            let v = s922;
            rt.keep(k918, &v);
            v
          }
        };
        acc916.add(r917);
      }
      acc916.done()
    };
    let s924 = zp::res(b0, &i.l[1]);
    let p925 = zp::cat_path(a0, &i.k[3]);
    let s923 = {
      let mut acc928 = zp::Acc::new();
      for (h926, t927) in zp::groups(&s924) {
        rt.tick();
        let mut k930 = rt.key(0x71e1c3d97cdb0a82);
        k930.byte(h926);
        k930.space(rt, &t927);
        k930.path(&p925);
        k930.hash(hs919);
        k930.hash(hs920);
        k930.hash(hs921);
        let r929 = match rt.look(&k930) {
          Some(v) => v,
          None => {
            let s931 = r62(rt, i, &p925, &t927, b1, b2, b3);
            let v = s931;
            rt.keep(k930, &v);
            v
          }
        };
        acc928.add(r929);
      }
      acc928.done()
    };
    let s932 = zp::union(&s911, &s923);
    let res910 = s932;
    rt.leave();
    rt.keep(k909, &res910);
    res910
}

fn r53(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k933 = rt.key(51);
    k933.path(a0);
    k933.space(rt, b0);
    k933.space(rt, b1);
    k933.space(rt, b2);
    k933.space(rt, b3);
    if let Some(v) = rt.look(&k933) {
        return v;
    }
    rt.enter();
    let s936 = zp::res(b0, &i.l[0]);
    let p937 = zp::cat_path(a0, &i.k[2]);
    let hs943 = rt.token(b1);
    let hs944 = rt.token(b2);
    let hs945 = rt.token(b3);
    let s935 = {
      let mut acc940 = zp::Acc::new();
      for (h938, t939) in zp::groups(&s936) {
        rt.tick();
        let mut k942 = rt.key(0x8bd8906c7c1481e4);
        k942.byte(h938);
        k942.space(rt, &t939);
        k942.path(&p937);
        k942.hash(hs943);
        k942.hash(hs944);
        k942.hash(hs945);
        let r941 = match rt.look(&k942) {
          Some(v) => v,
          None => {
            let s946 = r61(rt, i, &p937, &t939, b1, b2, b3);
            let v = s946;
            rt.keep(k942, &v);
            v
          }
        };
        acc940.add(r941);
      }
      acc940.done()
    };
    let s948 = zp::res(b0, &i.l[1]);
    let p949 = zp::cat_path(a0, &i.k[3]);
    let s947 = {
      let mut acc952 = zp::Acc::new();
      for (h950, t951) in zp::groups(&s948) {
        rt.tick();
        let mut k954 = rt.key(0xd63389a2a95c6895);
        k954.byte(h950);
        k954.space(rt, &t951);
        k954.path(&p949);
        k954.hash(hs943);
        k954.hash(hs944);
        k954.hash(hs945);
        let r953 = match rt.look(&k954) {
          Some(v) => v,
          None => {
            let s955 = r31(rt, i, &p949, &t951, b1, b2, b3);
            let v = s955;
            rt.keep(k954, &v);
            v
          }
        };
        acc952.add(r953);
      }
      acc952.done()
    };
    let s956 = zp::union(&s935, &s947);
    let res934 = s956;
    rt.leave();
    rt.keep(k933, &res934);
    res934
}

fn r54(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k957 = rt.key(52);
    k957.space(rt, b0);
    if let Some(v) = rt.look(&k957) {
        return v;
    }
    rt.enter();
    let s960 = zp::res(b0, &i.l[0]);
    let s959 = {
      let mut acc963 = zp::Acc::new();
      for (h961, t962) in zp::groups(&s960) {
        rt.tick();
        let s965 = r63(rt, i, &t962);
        acc963.add(s965);
      }
      acc963.done()
    };
    let s967 = zp::res(b0, &i.l[1]);
    let s966 = {
      let mut acc970 = zp::Acc::new();
      for (h968, t969) in zp::groups(&s967) {
        rt.tick();
        let s972 = r64(rt, i, &t969);
        acc970.add(s972);
      }
      acc970.done()
    };
    let s973 = zp::union(&s959, &s966);
    let res958 = s973;
    rt.leave();
    rt.keep(k957, &res958);
    res958
}

fn r55(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k974 = rt.key(53);
    k974.space(rt, b0);
    if let Some(v) = rt.look(&k974) {
        return v;
    }
    rt.enter();
    let s977 = zp::res(b0, &i.l[0]);
    let s976 = {
      let mut acc980 = zp::Acc::new();
      for (h978, t979) in zp::groups(&s977) {
        rt.tick();
        let s982 = r63(rt, i, &t979);
        acc980.add(s982);
      }
      acc980.done()
    };
    let s984 = zp::res(b0, &i.l[1]);
    let s983 = zp::tails_union(&s984);
    let s985 = zp::union(&s976, &s983);
    let res975 = s985;
    rt.leave();
    rt.keep(k974, &res975);
    res975
}

fn r56(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k986 = rt.key(54);
    k986.path(a0);
    k986.space(rt, b0);
    if let Some(v) = rt.look(&k986) {
        return v;
    }
    rt.enter();
    let s989 = zp::res(b0, &i.l[1]);
    let p994 = zp::cat_path(a0, &i.k[3]);
    let s988 = {
      let mut acc992 = zp::Acc::new();
      for (h990, t991) in zp::groups(&s989) {
        rt.tick();
        let s995 = r13(rt, i, &p994, &t991);
        acc992.add(s995);
      }
      acc992.done()
    };
    let res987 = s988;
    rt.leave();
    rt.keep(k986, &res987);
    res987
}

fn r57(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k996 = rt.key(55);
    k996.path(a0);
    k996.path(a1);
    k996.space(rt, b0);
    if let Some(v) = rt.look(&k996) {
        return v;
    }
    rt.enter();
    let s999 = zp::res(b0, &i.l[0]);
    let p1004 = zp::cat_path(a0, &i.k[2]);
    let s998 = {
      let mut acc1002 = zp::Acc::new();
      for (h1000, t1001) in zp::groups(&s999) {
        rt.tick();
        let s1005 = r65(rt, i, &p1004, a1, &t1001);
        acc1002.add(s1005);
      }
      acc1002.done()
    };
    let s1007 = zp::res(b0, &i.l[1]);
    let p1012 = zp::cat_path(a0, &i.k[3]);
    let s1006 = {
      let mut acc1010 = zp::Acc::new();
      for (h1008, t1009) in zp::groups(&s1007) {
        rt.tick();
        let s1013 = r66(rt, i, &p1012, a1, &t1009);
        acc1010.add(s1013);
      }
      acc1010.done()
    };
    let s1014 = zp::union(&s998, &s1006);
    let res997 = s1014;
    rt.leave();
    rt.keep(k996, &res997);
    res997
}

fn r58(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1015 = rt.key(56);
    k1015.path(a0);
    k1015.path(a1);
    k1015.space(rt, b0);
    if let Some(v) = rt.look(&k1015) {
        return v;
    }
    rt.enter();
    let s1018 = zp::res(b0, &i.l[0]);
    let p1023 = zp::cat_path(a0, &i.k[2]);
    let s1017 = {
      let mut acc1021 = zp::Acc::new();
      for (h1019, t1020) in zp::groups(&s1018) {
        rt.tick();
        let s1024 = r65(rt, i, &p1023, a1, &t1020);
        acc1021.add(s1024);
      }
      acc1021.done()
    };
    let s1026 = zp::res(b0, &i.l[1]);
    let p1031 = zp::cat_path(a0, &i.k[3]);
    let s1025 = {
      let mut acc1029 = zp::Acc::new();
      for (h1027, t1028) in zp::groups(&s1026) {
        rt.tick();
        let s1032 = r47(rt, i, &p1031, a1, &t1028);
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

fn r59(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1034 = rt.key(57);
    k1034.path(a0);
    k1034.space(rt, b0);
    if let Some(v) = rt.look(&k1034) {
        return v;
    }
    rt.enter();
    let s1037 = zp::res(b0, &i.l[1]);
    let p1042 = zp::cat_path(a0, &i.k[3]);
    let s1036 = {
      let mut acc1040 = zp::Acc::new();
      for (h1038, t1039) in zp::groups(&s1037) {
        rt.tick();
        let s1043 = r16(rt, i, &p1042, &t1039);
        acc1040.add(s1043);
      }
      acc1040.done()
    };
    let res1035 = s1036;
    rt.leave();
    rt.keep(k1034, &res1035);
    res1035
}

fn r60(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1044 = rt.key(58);
    k1044.path(a0);
    k1044.space(rt, b0);
    if let Some(v) = rt.look(&k1044) {
        return v;
    }
    rt.enter();
    let s1047 = zp::res(b0, &i.l[1]);
    let p1052 = zp::cat_path(a0, &i.k[3]);
    let s1046 = {
      let mut acc1050 = zp::Acc::new();
      for (h1048, t1049) in zp::groups(&s1047) {
        rt.tick();
        let s1053 = r19(rt, i, &p1052, &t1049);
        acc1050.add(s1053);
      }
      acc1050.done()
    };
    let res1045 = s1046;
    rt.leave();
    rt.keep(k1044, &res1045);
    res1045
}

fn r61(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k1054 = rt.key(59);
    k1054.path(a0);
    k1054.space(rt, b0);
    k1054.space(rt, b1);
    k1054.space(rt, b2);
    k1054.space(rt, b3);
    if let Some(v) = rt.look(&k1054) {
        return v;
    }
    rt.enter();
    let s1057 = zp::res(b0, &i.l[1]);
    let p1058 = zp::cat_path(a0, &i.k[3]);
    let hs1064 = rt.token(b1);
    let hs1065 = rt.token(b2);
    let hs1066 = rt.token(b3);
    let s1056 = {
      let mut acc1061 = zp::Acc::new();
      for (h1059, t1060) in zp::groups(&s1057) {
        rt.tick();
        let mut k1063 = rt.key(0xdd0f4d714d67308c);
        k1063.byte(h1059);
        k1063.space(rt, &t1060);
        k1063.path(&p1058);
        k1063.hash(hs1064);
        k1063.hash(hs1065);
        k1063.hash(hs1066);
        let r1062 = match rt.look(&k1063) {
          Some(v) => v,
          None => {
            let s1067 = r67(rt, i, &p1058, &t1060, b1, b2, b3);
            let v = s1067;
            rt.keep(k1063, &v);
            v
          }
        };
        acc1061.add(r1062);
      }
      acc1061.done()
    };
    let res1055 = s1056;
    rt.leave();
    rt.keep(k1054, &res1055);
    res1055
}

fn r62(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k1068 = rt.key(60);
    k1068.path(a0);
    k1068.space(rt, b0);
    k1068.space(rt, b1);
    k1068.space(rt, b2);
    k1068.space(rt, b3);
    if let Some(v) = rt.look(&k1068) {
        return v;
    }
    rt.enter();
    let s1071 = zp::res(b0, &i.l[1]);
    let p1072 = zp::cat_path(a0, &i.k[3]);
    let hs1078 = rt.token(b1);
    let hs1079 = rt.token(b2);
    let hs1080 = rt.token(b3);
    let s1070 = {
      let mut acc1075 = zp::Acc::new();
      for (h1073, t1074) in zp::groups(&s1071) {
        rt.tick();
        let mut k1077 = rt.key(0x684b402ca914d9ae);
        k1077.byte(h1073);
        k1077.space(rt, &t1074);
        k1077.path(&p1072);
        k1077.hash(hs1078);
        k1077.hash(hs1079);
        k1077.hash(hs1080);
        let r1076 = match rt.look(&k1077) {
          Some(v) => v,
          None => {
            let s1081 = r31(rt, i, &p1072, &t1074, b1, b2, b3);
            let v = s1081;
            rt.keep(k1077, &v);
            v
          }
        };
        acc1075.add(r1076);
      }
      acc1075.done()
    };
    let res1069 = s1070;
    rt.leave();
    rt.keep(k1068, &res1069);
    res1069
}

fn r63(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1082 = rt.key(61);
    k1082.space(rt, b0);
    if let Some(v) = rt.look(&k1082) {
        return v;
    }
    rt.enter();
    let s1085 = zp::res(b0, &i.l[0]);
    let s1084 = {
      let mut acc1088 = zp::Acc::new();
      for (h1086, t1087) in zp::groups(&s1085) {
        rt.tick();
        let s1090 = r68(rt, i, &t1087);
        acc1088.add(s1090);
      }
      acc1088.done()
    };
    let s1092 = zp::res(b0, &i.l[1]);
    let s1091 = {
      let mut acc1095 = zp::Acc::new();
      for (h1093, t1094) in zp::groups(&s1092) {
        rt.tick();
        let s1097 = r69(rt, i, &t1094);
        acc1095.add(s1097);
      }
      acc1095.done()
    };
    let s1098 = zp::union(&s1084, &s1091);
    let res1083 = s1098;
    rt.leave();
    rt.keep(k1082, &res1083);
    res1083
}

fn r64(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1099 = rt.key(62);
    k1099.space(rt, b0);
    if let Some(v) = rt.look(&k1099) {
        return v;
    }
    rt.enter();
    let s1102 = zp::res(b0, &i.l[0]);
    let s1101 = {
      let mut acc1105 = zp::Acc::new();
      for (h1103, t1104) in zp::groups(&s1102) {
        rt.tick();
        let s1107 = r68(rt, i, &t1104);
        acc1105.add(s1107);
      }
      acc1105.done()
    };
    let s1109 = zp::res(b0, &i.l[1]);
    let s1108 = zp::tails_union(&s1109);
    let s1110 = zp::union(&s1101, &s1108);
    let res1100 = s1110;
    rt.leave();
    rt.keep(k1099, &res1100);
    res1100
}

fn r65(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1111 = rt.key(63);
    k1111.path(a0);
    k1111.path(a1);
    k1111.space(rt, b0);
    if let Some(v) = rt.look(&k1111) {
        return v;
    }
    rt.enter();
    let s1114 = zp::res(b0, &i.l[0]);
    let p1119 = zp::cat_path(a0, &i.k[2]);
    let s1113 = {
      let mut acc1117 = zp::Acc::new();
      for (h1115, t1116) in zp::groups(&s1114) {
        rt.tick();
        let s1120 = r70(rt, i, &p1119, a1, &t1116);
        acc1117.add(s1120);
      }
      acc1117.done()
    };
    let s1122 = zp::res(b0, &i.l[1]);
    let p1127 = zp::cat_path(a0, &i.k[3]);
    let s1121 = {
      let mut acc1125 = zp::Acc::new();
      for (h1123, t1124) in zp::groups(&s1122) {
        rt.tick();
        let s1128 = r71(rt, i, &p1127, a1, &t1124);
        acc1125.add(s1128);
      }
      acc1125.done()
    };
    let s1129 = zp::union(&s1113, &s1121);
    let res1112 = s1129;
    rt.leave();
    rt.keep(k1111, &res1112);
    res1112
}

fn r66(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1130 = rt.key(64);
    k1130.path(a0);
    k1130.path(a1);
    k1130.space(rt, b0);
    if let Some(v) = rt.look(&k1130) {
        return v;
    }
    rt.enter();
    let s1133 = zp::res(b0, &i.l[0]);
    let p1138 = zp::cat_path(a0, &i.k[2]);
    let s1132 = {
      let mut acc1136 = zp::Acc::new();
      for (h1134, t1135) in zp::groups(&s1133) {
        rt.tick();
        let s1139 = r70(rt, i, &p1138, a1, &t1135);
        acc1136.add(s1139);
      }
      acc1136.done()
    };
    let s1141 = zp::res(b0, &i.l[1]);
    let p1146 = zp::cat_path(a0, &i.k[3]);
    let s1140 = {
      let mut acc1144 = zp::Acc::new();
      for (h1142, t1143) in zp::groups(&s1141) {
        rt.tick();
        let s1147 = r47(rt, i, &p1146, a1, &t1143);
        acc1144.add(s1147);
      }
      acc1144.done()
    };
    let s1148 = zp::union(&s1132, &s1140);
    let res1131 = s1148;
    rt.leave();
    rt.keep(k1130, &res1131);
    res1131
}

fn r67(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k1149 = rt.key(65);
    k1149.path(a0);
    k1149.space(rt, b0);
    k1149.space(rt, b1);
    k1149.space(rt, b2);
    k1149.space(rt, b3);
    if let Some(v) = rt.look(&k1149) {
        return v;
    }
    rt.enter();
    let s1152 = zp::res(b0, &i.l[1]);
    let p1153 = zp::cat_path(a0, &i.k[3]);
    let hs1159 = rt.token(b1);
    let hs1160 = rt.token(b2);
    let hs1161 = rt.token(b3);
    let s1151 = {
      let mut acc1156 = zp::Acc::new();
      for (h1154, t1155) in zp::groups(&s1152) {
        rt.tick();
        let mut k1158 = rt.key(0x536907468abe51b4);
        k1158.byte(h1154);
        k1158.space(rt, &t1155);
        k1158.path(&p1153);
        k1158.hash(hs1159);
        k1158.hash(hs1160);
        k1158.hash(hs1161);
        let r1157 = match rt.look(&k1158) {
          Some(v) => v,
          None => {
            let s1162 = r31(rt, i, &p1153, &t1155, b1, b2, b3);
            let v = s1162;
            rt.keep(k1158, &v);
            v
          }
        };
        acc1156.add(r1157);
      }
      acc1156.done()
    };
    let res1150 = s1151;
    rt.leave();
    rt.keep(k1149, &res1150);
    res1150
}

fn r68(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1163 = rt.key(66);
    k1163.space(rt, b0);
    if let Some(v) = rt.look(&k1163) {
        return v;
    }
    rt.enter();
    let s1166 = zp::res(b0, &i.l[0]);
    let s1165 = {
      let mut acc1169 = zp::Acc::new();
      for (h1167, t1168) in zp::groups(&s1166) {
        rt.tick();
        let s1171 = r72(rt, i, &t1168);
        acc1169.add(s1171);
      }
      acc1169.done()
    };
    let s1173 = zp::res(b0, &i.l[1]);
    let s1172 = {
      let mut acc1176 = zp::Acc::new();
      for (h1174, t1175) in zp::groups(&s1173) {
        rt.tick();
        let s1178 = r73(rt, i, &t1175);
        acc1176.add(s1178);
      }
      acc1176.done()
    };
    let s1179 = zp::union(&s1165, &s1172);
    let res1164 = s1179;
    rt.leave();
    rt.keep(k1163, &res1164);
    res1164
}

fn r69(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1180 = rt.key(67);
    k1180.space(rt, b0);
    if let Some(v) = rt.look(&k1180) {
        return v;
    }
    rt.enter();
    let s1183 = zp::res(b0, &i.l[0]);
    let s1182 = {
      let mut acc1186 = zp::Acc::new();
      for (h1184, t1185) in zp::groups(&s1183) {
        rt.tick();
        let s1188 = r72(rt, i, &t1185);
        acc1186.add(s1188);
      }
      acc1186.done()
    };
    let s1190 = zp::res(b0, &i.l[1]);
    let s1189 = zp::tails_union(&s1190);
    let s1191 = zp::union(&s1182, &s1189);
    let res1181 = s1191;
    rt.leave();
    rt.keep(k1180, &res1181);
    res1181
}

fn r70(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1192 = rt.key(68);
    k1192.path(a0);
    k1192.path(a1);
    k1192.space(rt, b0);
    if let Some(v) = rt.look(&k1192) {
        return v;
    }
    rt.enter();
    let s1195 = zp::res(b0, &i.l[1]);
    let p1200 = zp::cat_path(a0, &i.k[3]);
    let s1194 = {
      let mut acc1198 = zp::Acc::new();
      for (h1196, t1197) in zp::groups(&s1195) {
        rt.tick();
        let s1201 = r74(rt, i, &p1200, a1, &t1197);
        acc1198.add(s1201);
      }
      acc1198.done()
    };
    let res1193 = s1194;
    rt.leave();
    rt.keep(k1192, &res1193);
    res1193
}

fn r71(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1202 = rt.key(69);
    k1202.path(a0);
    k1202.path(a1);
    k1202.space(rt, b0);
    if let Some(v) = rt.look(&k1202) {
        return v;
    }
    rt.enter();
    let s1205 = zp::res(b0, &i.l[1]);
    let p1210 = zp::cat_path(a0, &i.k[3]);
    let s1204 = {
      let mut acc1208 = zp::Acc::new();
      for (h1206, t1207) in zp::groups(&s1205) {
        rt.tick();
        let s1211 = r47(rt, i, &p1210, a1, &t1207);
        acc1208.add(s1211);
      }
      acc1208.done()
    };
    let res1203 = s1204;
    rt.leave();
    rt.keep(k1202, &res1203);
    res1203
}

fn r72(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1212 = rt.key(70);
    k1212.space(rt, b0);
    if let Some(v) = rt.look(&k1212) {
        return v;
    }
    rt.enter();
    let s1215 = zp::res(b0, &i.l[0]);
    let s1214 = {
      let mut acc1218 = zp::Acc::new();
      for (h1216, t1217) in zp::groups(&s1215) {
        rt.tick();
        let s1220 = r75(rt, i, &t1217);
        acc1218.add(s1220);
      }
      acc1218.done()
    };
    let s1222 = zp::res(b0, &i.l[1]);
    let s1221 = {
      let mut acc1225 = zp::Acc::new();
      for (h1223, t1224) in zp::groups(&s1222) {
        rt.tick();
        let s1227 = r76(rt, i, &t1224);
        acc1225.add(s1227);
      }
      acc1225.done()
    };
    let s1228 = zp::union(&s1214, &s1221);
    let res1213 = s1228;
    rt.leave();
    rt.keep(k1212, &res1213);
    res1213
}

fn r73(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1229 = rt.key(71);
    k1229.space(rt, b0);
    if let Some(v) = rt.look(&k1229) {
        return v;
    }
    rt.enter();
    let s1232 = zp::res(b0, &i.l[0]);
    let s1231 = {
      let mut acc1235 = zp::Acc::new();
      for (h1233, t1234) in zp::groups(&s1232) {
        rt.tick();
        let s1237 = r75(rt, i, &t1234);
        acc1235.add(s1237);
      }
      acc1235.done()
    };
    let s1239 = zp::res(b0, &i.l[1]);
    let s1238 = zp::tails_union(&s1239);
    let s1240 = zp::union(&s1231, &s1238);
    let res1230 = s1240;
    rt.leave();
    rt.keep(k1229, &res1230);
    res1230
}

fn r74(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1241 = rt.key(72);
    k1241.path(a0);
    k1241.path(a1);
    k1241.space(rt, b0);
    if let Some(v) = rt.look(&k1241) {
        return v;
    }
    rt.enter();
    let s1244 = zp::res(b0, &i.l[1]);
    let p1249 = zp::cat_path(a0, &i.k[3]);
    let s1243 = {
      let mut acc1247 = zp::Acc::new();
      for (h1245, t1246) in zp::groups(&s1244) {
        rt.tick();
        let s1250 = r47(rt, i, &p1249, a1, &t1246);
        acc1247.add(s1250);
      }
      acc1247.done()
    };
    let res1242 = s1243;
    rt.leave();
    rt.keep(k1241, &res1242);
    res1242
}

fn r75(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1251 = rt.key(73);
    k1251.space(rt, b0);
    if let Some(v) = rt.look(&k1251) {
        return v;
    }
    rt.enter();
    let s1254 = zp::res(b0, &i.l[1]);
    let s1253 = {
      let mut acc1257 = zp::Acc::new();
      for (h1255, t1256) in zp::groups(&s1254) {
        rt.tick();
        let s1259 = r77(rt, i, &t1256);
        acc1257.add(s1259);
      }
      acc1257.done()
    };
    let res1252 = s1253;
    rt.leave();
    rt.keep(k1251, &res1252);
    res1252
}

fn r76(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1260 = rt.key(74);
    k1260.space(rt, b0);
    if let Some(v) = rt.look(&k1260) {
        return v;
    }
    rt.enter();
    let s1263 = zp::res(b0, &i.l[1]);
    let s1262 = zp::tails_union(&s1263);
    let res1261 = s1262;
    rt.leave();
    rt.keep(k1260, &res1261);
    res1261
}

fn r77(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1264 = rt.key(75);
    k1264.space(rt, b0);
    if let Some(v) = rt.look(&k1264) {
        return v;
    }
    rt.enter();
    let s1267 = zp::res(b0, &i.l[1]);
    let s1266 = zp::tails_union(&s1267);
    let res1265 = s1266;
    rt.leave();
    rt.keep(k1264, &res1265);
    res1265
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], &i.k[0]);
    let s2 = r0(rt, i, &i.k[1], &s1);
    let s3 = r1(rt, i, &i.k[1], &s1);
    let s4 = r2(rt, i, &i.k[1], &s2);
    let s5 = zp::union(&s3, &s4);
    let s6 = r3(rt, i, &s1, &s2, &s5);
    s6
}
// inputs: K 4, L 2, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "506953d79b0aab53539a", run: p0::run, consts: 4, lits: 2, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
