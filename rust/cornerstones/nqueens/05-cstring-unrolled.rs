// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 75b6de6a298ea02d689e
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "34.00"
//   K[2] = "00"
//   K[3] = "31.00"
//   K[4] = "32.00"
//   K[5] = "33.00"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 16 paths
//   L[3] = a literal, 10 paths
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k24 = rt.key(1);
    k24.path(a0);
    k24.space(rt, b0);
    if let Some(v) = rt.look(&k24) {
        return v;
    }
    rt.enter();
    let s27 = zp::res(b0, &i.l[1]);
    let p32 = zp::cat_path(a0, &i.k[2]);
    let s26 = {
      let mut acc30 = zp::Acc::new();
      for (h28, t29) in zp::groups(&s27) {
        rt.tick();
        let s33 = r5(rt, i, &p32, &t29);
        acc30.add(s33);
      }
      acc30.done()
    };
    let s35 = zp::raf(b0, &i.l[1]);
    let s34 = {
      let mut acc38 = zp::Acc::new();
      for (h36, t37) in zp::groups(&s35) {
        rt.tick();
        let hp40 = [h36];
        let p41 = zp::cat_path(a0, &hp40);
        let s42 = r6(rt, i, &p41, &t37);
        acc38.add(s42);
      }
      acc38.done()
    };
    let s43 = zp::union(&s26, &s34);
    let res25 = s43;
    rt.leave();
    rt.keep(k24, &res25);
    res25
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k44 = rt.key(2);
    k44.path(a0);
    k44.space(rt, b0);
    if let Some(v) = rt.look(&k44) {
        return v;
    }
    rt.enter();
    let s47 = zp::res(b0, &i.l[1]);
    let p52 = zp::cat_path(a0, &i.k[2]);
    let s46 = {
      let mut acc50 = zp::Acc::new();
      for (h48, t49) in zp::groups(&s47) {
        rt.tick();
        let s53 = r7(rt, i, &p52, &t49);
        acc50.add(s53);
      }
      acc50.done()
    };
    let s55 = zp::raf(b0, &i.l[1]);
    let s54 = {
      let mut acc58 = zp::Acc::new();
      for (h56, t57) in zp::groups(&s55) {
        rt.tick();
        let hp60 = [h56];
        let p61 = zp::cat_path(a0, &hp60);
        let s62 = r8(rt, i, &p61, &t57);
        acc58.add(s62);
      }
      acc58.done()
    };
    let s63 = zp::union(&s46, &s54);
    let res45 = s63;
    rt.leave();
    rt.keep(k44, &res45);
    res45
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k64 = rt.key(3);
    k64.path(a0);
    k64.space(rt, b0);
    if let Some(v) = rt.look(&k64) {
        return v;
    }
    rt.enter();
    let s67 = zp::res(b0, &i.l[1]);
    let p72 = zp::cat_path(a0, &i.k[2]);
    let s66 = {
      let mut acc70 = zp::Acc::new();
      for (h68, t69) in zp::groups(&s67) {
        rt.tick();
        let s73 = r9(rt, i, &p72, &t69);
        acc70.add(s73);
      }
      acc70.done()
    };
    let s75 = zp::raf(b0, &i.l[1]);
    let s74 = {
      let mut acc78 = zp::Acc::new();
      for (h76, t77) in zp::groups(&s75) {
        rt.tick();
        let hp80 = [h76];
        let p81 = zp::cat_path(a0, &hp80);
        let s82 = r10(rt, i, &p81, &t77);
        acc78.add(s82);
      }
      acc78.done()
    };
    let s83 = zp::union(&s66, &s74);
    let res65 = s83;
    rt.leave();
    rt.keep(k64, &res65);
    res65
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k84 = rt.key(4);
    k84.path(a0);
    k84.space(rt, b0);
    if let Some(v) = rt.look(&k84) {
        return v;
    }
    rt.enter();
    let s87 = zp::res(b0, &i.l[1]);
    let p92 = zp::cat_path(&i.k[0], &i.k[2]);
    let s86 = {
      let mut acc90 = zp::Acc::new();
      for (h88, t89) in zp::groups(&s87) {
        rt.tick();
        let s93 = r11(rt, i, &p92, a0, &t89);
        acc90.add(s93);
      }
      acc90.done()
    };
    let s95 = zp::raf(b0, &i.l[1]);
    let s94 = {
      let mut acc98 = zp::Acc::new();
      for (h96, t97) in zp::groups(&s95) {
        rt.tick();
        let hp100 = [h96];
        let p101 = zp::cat_path(&i.k[0], &hp100);
        let s102 = r12(rt, i, &p101, a0, &t97);
        acc98.add(s102);
      }
      acc98.done()
    };
    let s103 = zp::union(&s86, &s94);
    let res85 = s103;
    rt.leave();
    rt.keep(k84, &res85);
    res85
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k104 = rt.key(5);
    k104.path(a0);
    k104.space(rt, b0);
    if let Some(v) = rt.look(&k104) {
        return v;
    }
    rt.enter();
    let s107 = zp::res(b0, &i.l[1]);
    let p112 = zp::cat_path(a0, &i.k[2]);
    let s106 = {
      let mut acc110 = zp::Acc::new();
      for (h108, t109) in zp::groups(&s107) {
        rt.tick();
        let s113 = r3(rt, i, &p112, &t109);
        acc110.add(s113);
      }
      acc110.done()
    };
    let res105 = s106;
    rt.leave();
    rt.keep(k104, &res105);
    res105
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k114 = rt.key(6);
    k114.path(a0);
    k114.space(rt, b0);
    if let Some(v) = rt.look(&k114) {
        return v;
    }
    rt.enter();
    let s116 = r13(rt, i, a0, &i.k[3], &i.k[1]);
    let s117 = zp::wrap(&s116, &i.k[0]);
    let s118 = zp::wrap(&s117, a0);
    let res115 = s118;
    rt.leave();
    rt.keep(k114, &res115);
    res115
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k119 = rt.key(7);
    k119.path(a0);
    k119.space(rt, b0);
    if let Some(v) = rt.look(&k119) {
        return v;
    }
    rt.enter();
    let s122 = zp::res(b0, &i.l[1]);
    let p127 = zp::cat_path(a0, &i.k[2]);
    let s121 = {
      let mut acc125 = zp::Acc::new();
      for (h123, t124) in zp::groups(&s122) {
        rt.tick();
        let s128 = r5(rt, i, &p127, &t124);
        acc125.add(s128);
      }
      acc125.done()
    };
    let res120 = s121;
    rt.leave();
    rt.keep(k119, &res120);
    res120
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k129 = rt.key(8);
    k129.path(a0);
    k129.space(rt, b0);
    if let Some(v) = rt.look(&k129) {
        return v;
    }
    rt.enter();
    let s131 = zp::unwrap(&i.l[0], &i.k[1]);
    let s132 = zp::unwrap(b0, &i.k[4]);
    let s133 = zp::sub(&s131, &s132);
    let s134 = r14(rt, i, &i.k[0], a0, &s133, b0);
    let res130 = s134;
    rt.leave();
    rt.keep(k129, &res130);
    res130
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k135 = rt.key(9);
    k135.path(a0);
    k135.space(rt, b0);
    if let Some(v) = rt.look(&k135) {
        return v;
    }
    rt.enter();
    let s138 = zp::res(b0, &i.l[1]);
    let p143 = zp::cat_path(a0, &i.k[2]);
    let s137 = {
      let mut acc141 = zp::Acc::new();
      for (h139, t140) in zp::groups(&s138) {
        rt.tick();
        let s144 = r7(rt, i, &p143, &t140);
        acc141.add(s144);
      }
      acc141.done()
    };
    let res136 = s137;
    rt.leave();
    rt.keep(k135, &res136);
    res136
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k145 = rt.key(10);
    k145.path(a0);
    k145.space(rt, b0);
    if let Some(v) = rt.look(&k145) {
        return v;
    }
    rt.enter();
    let s147 = r15(rt, i, &i.k[0], a0, b0);
    let res146 = s147;
    rt.leave();
    rt.keep(k145, &res146);
    res146
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k148 = rt.key(11);
    k148.path(a0);
    k148.space(rt, b0);
    if let Some(v) = rt.look(&k148) {
        return v;
    }
    rt.enter();
    let s151 = zp::res(b0, &i.l[1]);
    let p156 = zp::cat_path(a0, &i.k[2]);
    let s150 = {
      let mut acc154 = zp::Acc::new();
      for (h152, t153) in zp::groups(&s151) {
        rt.tick();
        let s157 = r9(rt, i, &p156, &t153);
        acc154.add(s157);
      }
      acc154.done()
    };
    let res149 = s150;
    rt.leave();
    rt.keep(k148, &res149);
    res149
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k158 = rt.key(12);
    k158.path(a0);
    k158.path(a1);
    k158.space(rt, b0);
    if let Some(v) = rt.look(&k158) {
        return v;
    }
    rt.enter();
    let s161 = zp::res(b0, &i.l[1]);
    let p166 = zp::cat_path(&i.k[0], &i.k[2]);
    let s160 = {
      let mut acc164 = zp::Acc::new();
      for (h162, t163) in zp::groups(&s161) {
        rt.tick();
        let s167 = r16(rt, i, &p166, a1, a0, &t163);
        acc164.add(s167);
      }
      acc164.done()
    };
    let s169 = zp::raf(b0, &i.l[1]);
    let s168 = {
      let mut acc172 = zp::Acc::new();
      for (h170, t171) in zp::groups(&s169) {
        rt.tick();
        let hp174 = [h170];
        let p175 = zp::cat_path(&i.k[0], &hp174);
        let s176 = r17(rt, i, &p175, a1, a0, &t171);
        acc172.add(s176);
      }
      acc172.done()
    };
    let s177 = zp::union(&s160, &s168);
    let res159 = s177;
    rt.leave();
    rt.keep(k158, &res159);
    res159
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k178 = rt.key(13);
    k178.path(a0);
    k178.path(a1);
    k178.space(rt, b0);
    if let Some(v) = rt.look(&k178) {
        return v;
    }
    rt.enter();
    let s181 = zp::res(b0, &i.l[1]);
    let p186 = zp::cat_path(a0, &i.k[2]);
    let s180 = {
      let mut acc184 = zp::Acc::new();
      for (h182, t183) in zp::groups(&s181) {
        rt.tick();
        let s187 = r11(rt, i, &p186, a1, &t183);
        acc184.add(s187);
      }
      acc184.done()
    };
    let res179 = s180;
    rt.leave();
    rt.keep(k178, &res179);
    res179
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    let mut k188 = rt.key(14);
    k188.path(a0);
    k188.path(a1);
    k188.path(a2);
    if let Some(v) = rt.look(&k188) {
        return v;
    }
    rt.enter();
    let s190 = zp::unwrap(&i.l[0], a2);
    let s191 = zp::cat(&s190, &s190);
    let s193 = zp::res(&s190, &i.l[1]);
    let p198 = zp::cat_path(&i.k[0], &i.k[2]);
    let s192 = {
      let mut acc196 = zp::Acc::new();
      for (h194, t195) in zp::groups(&s193) {
        rt.tick();
        let s199 = r18(rt, i, &p198, a1, a0, &t195);
        acc196.add(s199);
      }
      acc196.done()
    };
    let s200 = zp::inter(&s192, &s191);
    let s202 = zp::raf(&s190, &i.l[1]);
    let s201 = {
      let mut acc205 = zp::Acc::new();
      for (h203, t204) in zp::groups(&s202) {
        rt.tick();
        let hp207 = [h203];
        let p208 = zp::cat_path(&i.k[0], &hp207);
        let s209 = r19(rt, i, &p208, a1, a0, &t204);
        acc205.add(s209);
      }
      acc205.done()
    };
    let s210 = zp::inter(&s201, &s191);
    let s211 = zp::union(&s200, &s210);
    let res189 = s211;
    rt.leave();
    rt.keep(k188, &res189);
    res189
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k212 = rt.key(15);
    k212.path(a0);
    k212.path(a1);
    k212.space(rt, b0);
    k212.space(rt, b1);
    if let Some(v) = rt.look(&k212) {
        return v;
    }
    rt.enter();
    let s215 = zp::res(b0, &i.l[1]);
    let p220 = zp::cat_path(a0, &i.k[2]);
    let s214 = {
      let mut acc218 = zp::Acc::new();
      for (h216, t217) in zp::groups(&s215) {
        rt.tick();
        let s221 = r20(rt, i, &p220, a1, &t217, b1);
        acc218.add(s221);
      }
      acc218.done()
    };
    let s223 = zp::raf(b0, &i.l[1]);
    let s222 = {
      let mut acc226 = zp::Acc::new();
      for (h224, t225) in zp::groups(&s223) {
        rt.tick();
        let hp228 = [h224];
        let p229 = zp::cat_path(a0, &hp228);
        let s230 = r21(rt, i, &p229, a1, &t225, b1);
        acc226.add(s230);
      }
      acc226.done()
    };
    let s231 = zp::union(&s214, &s222);
    let res213 = s231;
    rt.leave();
    rt.keep(k212, &res213);
    res213
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k232 = rt.key(16);
    k232.path(a0);
    k232.path(a1);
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
        let s241 = r22(rt, i, &p240, a1, &t237);
        acc238.add(s241);
      }
      acc238.done()
    };
    let s243 = zp::raf(b0, &i.l[1]);
    let s242 = {
      let mut acc246 = zp::Acc::new();
      for (h244, t245) in zp::groups(&s243) {
        rt.tick();
        let hp248 = [h244];
        let p249 = zp::cat_path(a0, &hp248);
        let s250 = r23(rt, i, &p249, a1, &t245);
        acc246.add(s250);
      }
      acc246.done()
    };
    let s251 = zp::union(&s234, &s242);
    let res233 = s251;
    rt.leave();
    rt.keep(k232, &res233);
    res233
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k252 = rt.key(17);
    k252.path(a0);
    k252.path(a1);
    k252.path(a2);
    k252.space(rt, b0);
    if let Some(v) = rt.look(&k252) {
        return v;
    }
    rt.enter();
    let s255 = zp::unwrap(&i.l[0], &i.k[1]);
    let s256 = zp::unwrap(b0, &i.k[1]);
    let s257 = zp::sub(&s255, &s256);
    let s258 = zp::res(&s257, &i.l[1]);
    let p263 = zp::cat_path(&i.k[0], &i.k[2]);
    let s254 = {
      let mut acc261 = zp::Acc::new();
      for (h259, t260) in zp::groups(&s258) {
        rt.tick();
        let s264 = r24(rt, i, &p263, a1, a2, a0, &t260, b0);
        acc261.add(s264);
      }
      acc261.done()
    };
    let s266 = zp::raf(&s257, &i.l[1]);
    let s265 = {
      let mut acc269 = zp::Acc::new();
      for (h267, t268) in zp::groups(&s266) {
        rt.tick();
        let hp271 = [h267];
        let p272 = zp::cat_path(&i.k[0], &hp271);
        let s273 = r25(rt, i, &p272, a1, a2, a0, &t268, b0);
        acc269.add(s273);
      }
      acc269.done()
    };
    let s274 = zp::union(&s254, &s265);
    let res253 = s274;
    rt.leave();
    rt.keep(k252, &res253);
    res253
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k275 = rt.key(18);
    k275.path(a0);
    k275.path(a1);
    k275.path(a2);
    k275.space(rt, b0);
    if let Some(v) = rt.look(&k275) {
        return v;
    }
    rt.enter();
    let s278 = zp::res(b0, &i.l[1]);
    let p283 = zp::cat_path(a0, &i.k[2]);
    let s277 = {
      let mut acc281 = zp::Acc::new();
      for (h279, t280) in zp::groups(&s278) {
        rt.tick();
        let s284 = r16(rt, i, &p283, a1, a2, &t280);
        acc281.add(s284);
      }
      acc281.done()
    };
    let res276 = s277;
    rt.leave();
    rt.keep(k275, &res276);
    res276
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k285 = rt.key(19);
    k285.path(a0);
    k285.path(a1);
    k285.path(a2);
    k285.space(rt, b0);
    if let Some(v) = rt.look(&k285) {
        return v;
    }
    rt.enter();
    let s287 = zp::single(a0);
    let s288 = zp::wrap(&s287, a1);
    let s289 = zp::single(a2);
    let s290 = zp::wrap(&s289, a0);
    let s291 = zp::unwrap(&i.l[2], a1);
    let s292 = zp::unwrap(&s291, a0);
    let s293 = zp::unwrap(&i.l[2], a2);
    let s294 = zp::unwrap(&s293, a0);
    let s295 = zp::cat(&s292, &s294);
    let s296 = zp::unwrap(&i.l[3], a2);
    let s297 = zp::unwrap(&s296, a0);
    let s298 = zp::cat(&s292, &s297);
    let s299 = zp::unwrap(&i.l[3], a1);
    let s300 = zp::unwrap(&s299, a0);
    let s301 = zp::cat(&s300, &s294);
    let s302 = zp::cat(&s300, &s297);
    let s303 = zp::union_all(&[&s288, &s290, &s295, &s298, &s301, &s302]);
    let res286 = s303;
    rt.leave();
    rt.keep(k285, &res286);
    res286
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k304 = rt.key(20);
    k304.path(a0);
    k304.path(a1);
    k304.path(a2);
    k304.space(rt, b0);
    if let Some(v) = rt.look(&k304) {
        return v;
    }
    rt.enter();
    let s307 = zp::res(b0, &i.l[1]);
    let p312 = zp::cat_path(a0, &i.k[2]);
    let s306 = {
      let mut acc310 = zp::Acc::new();
      for (h308, t309) in zp::groups(&s307) {
        rt.tick();
        let s313 = r18(rt, i, &p312, a1, a2, &t309);
        acc310.add(s313);
      }
      acc310.done()
    };
    let res305 = s306;
    rt.leave();
    rt.keep(k304, &res305);
    res305
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k314 = rt.key(21);
    k314.path(a0);
    k314.path(a1);
    k314.space(rt, b0);
    k314.space(rt, b1);
    if let Some(v) = rt.look(&k314) {
        return v;
    }
    rt.enter();
    let s316 = r13(rt, i, a0, &i.k[4], &i.k[1]);
    let s317 = zp::union(&s316, b1);
    let s318 = zp::wrap(&s317, a1);
    let s319 = zp::wrap(&s318, a0);
    let res315 = s319;
    rt.leave();
    rt.keep(k314, &res315);
    res315
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k320 = rt.key(22);
    k320.path(a0);
    k320.path(a1);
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
        let s329 = r20(rt, i, &p328, a1, &t325, b1);
        acc326.add(s329);
      }
      acc326.done()
    };
    let res321 = s322;
    rt.leave();
    rt.keep(k320, &res321);
    res321
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k330 = rt.key(23);
    k330.path(a0);
    k330.path(a1);
    k330.space(rt, b0);
    if let Some(v) = rt.look(&k330) {
        return v;
    }
    rt.enter();
    let s332 = zp::unwrap(&i.l[0], &i.k[1]);
    let s333 = zp::unwrap(b0, &i.k[5]);
    let s334 = zp::sub(&s332, &s333);
    let s335 = r26(rt, i, &i.k[0], a1, a0, &s334, b0);
    let res331 = s335;
    rt.leave();
    rt.keep(k330, &res331);
    res331
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k336 = rt.key(24);
    k336.path(a0);
    k336.path(a1);
    k336.space(rt, b0);
    if let Some(v) = rt.look(&k336) {
        return v;
    }
    rt.enter();
    let s339 = zp::res(b0, &i.l[1]);
    let p344 = zp::cat_path(a0, &i.k[2]);
    let s338 = {
      let mut acc342 = zp::Acc::new();
      for (h340, t341) in zp::groups(&s339) {
        rt.tick();
        let s345 = r22(rt, i, &p344, a1, &t341);
        acc342.add(s345);
      }
      acc342.done()
    };
    let res337 = s338;
    rt.leave();
    rt.keep(k336, &res337);
    res337
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k346 = rt.key(25);
    k346.path(a0);
    k346.path(a1);
    k346.path(a2);
    k346.path(a3);
    k346.space(rt, b0);
    k346.space(rt, b1);
    if let Some(v) = rt.look(&k346) {
        return v;
    }
    rt.enter();
    let s348 = zp::unwrap(&i.l[0], &i.k[1]);
    let s349 = zp::cat(&s348, &s348);
    let s351 = zp::res(&s348, &i.l[1]);
    let p356 = zp::cat_path(&i.k[0], &i.k[2]);
    let s350 = {
      let mut acc354 = zp::Acc::new();
      for (h352, t353) in zp::groups(&s351) {
        rt.tick();
        let s357 = r18(rt, i, &p356, &i.k[1], a0, &t353);
        acc354.add(s357);
      }
      acc354.done()
    };
    let s358 = zp::inter(&s350, &s349);
    let s360 = zp::raf(&s348, &i.l[1]);
    let s359 = {
      let mut acc363 = zp::Acc::new();
      for (h361, t362) in zp::groups(&s360) {
        rt.tick();
        let hp365 = [h361];
        let p366 = zp::cat_path(&i.k[0], &hp365);
        let s367 = r19(rt, i, &p366, &i.k[1], a0, &t362);
        acc363.add(s367);
      }
      acc363.done()
    };
    let s368 = zp::inter(&s359, &s349);
    let s369 = zp::union(&s358, &s368);
    let s370 = zp::union(&s369, b1);
    let p371 = zp::cat_path(a1, a2);
    let p372 = zp::cat_path(&p371, a3);
    let s373 = zp::wrap(&s370, &p372);
    let s374 = zp::wrap(&s373, a0);
    let res347 = s374;
    rt.leave();
    rt.keep(k346, &res347);
    res347
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k375 = rt.key(26);
    k375.path(a0);
    k375.path(a1);
    k375.path(a2);
    k375.path(a3);
    k375.space(rt, b0);
    k375.space(rt, b1);
    if let Some(v) = rt.look(&k375) {
        return v;
    }
    rt.enter();
    let s378 = zp::res(b0, &i.l[1]);
    let p383 = zp::cat_path(a0, &i.k[2]);
    let s377 = {
      let mut acc381 = zp::Acc::new();
      for (h379, t380) in zp::groups(&s378) {
        rt.tick();
        let s384 = r24(rt, i, &p383, a1, a2, a3, &t380, b1);
        acc381.add(s384);
      }
      acc381.done()
    };
    let res376 = s377;
    rt.leave();
    rt.keep(k375, &res376);
    res376
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k385 = rt.key(27);
    k385.path(a0);
    k385.path(a1);
    k385.path(a2);
    k385.space(rt, b0);
    k385.space(rt, b1);
    if let Some(v) = rt.look(&k385) {
        return v;
    }
    rt.enter();
    let s388 = zp::res(b0, &i.l[1]);
    let p393 = zp::cat_path(a0, &i.k[2]);
    let s387 = {
      let mut acc391 = zp::Acc::new();
      for (h389, t390) in zp::groups(&s388) {
        rt.tick();
        let s394 = r27(rt, i, &p393, a1, a2, &t390, b1);
        acc391.add(s394);
      }
      acc391.done()
    };
    let s396 = zp::raf(b0, &i.l[1]);
    let s395 = {
      let mut acc399 = zp::Acc::new();
      for (h397, t398) in zp::groups(&s396) {
        rt.tick();
        let hp401 = [h397];
        let p402 = zp::cat_path(a0, &hp401);
        let s403 = r28(rt, i, &p402, a1, a2, &t398, b1);
        acc399.add(s403);
      }
      acc399.done()
    };
    let s404 = zp::union(&s387, &s395);
    let res386 = s404;
    rt.leave();
    rt.keep(k385, &res386);
    res386
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k405 = rt.key(28);
    k405.path(a0);
    k405.path(a1);
    k405.path(a2);
    k405.space(rt, b0);
    k405.space(rt, b1);
    if let Some(v) = rt.look(&k405) {
        return v;
    }
    rt.enter();
    let s407 = r13(rt, i, a0, &i.k[5], &i.k[1]);
    let s408 = zp::union(&s407, b1);
    let p409 = zp::cat_path(a1, a2);
    let s410 = zp::wrap(&s408, &p409);
    let s411 = zp::wrap(&s410, a0);
    let res406 = s411;
    rt.leave();
    rt.keep(k405, &res406);
    res406
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k412 = rt.key(29);
    k412.path(a0);
    k412.path(a1);
    k412.path(a2);
    k412.space(rt, b0);
    k412.space(rt, b1);
    if let Some(v) = rt.look(&k412) {
        return v;
    }
    rt.enter();
    let s415 = zp::res(b0, &i.l[1]);
    let p420 = zp::cat_path(a0, &i.k[2]);
    let s414 = {
      let mut acc418 = zp::Acc::new();
      for (h416, t417) in zp::groups(&s415) {
        rt.tick();
        let s421 = r27(rt, i, &p420, a1, a2, &t417, b1);
        acc418.add(s421);
      }
      acc418.done()
    };
    let res413 = s414;
    rt.leave();
    rt.keep(k412, &res413);
    res413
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
    let s15 = zp::raf(&s6, &i.l[1]);
    let s14 = {
      let mut acc18 = zp::Acc::new();
      for (h16, t17) in zp::groups(&s15) {
        rt.tick();
        let hp20 = [h16];
        let p21 = zp::cat_path(&i.k[0], &hp20);
        let s22 = r4(rt, i, &p21, &t17);
        acc18.add(s22);
      }
      acc18.done()
    };
    let s23 = zp::union(&s1, &s14);
    s23
}
// inputs: K 6, L 4, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "75b6de6a298ea02d689e", run: p0::run, consts: 6, lits: 4, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
