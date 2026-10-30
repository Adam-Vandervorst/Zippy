// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key f9c8169164b278209fce
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0"
//   K[2] = "1"
//   K[3] = "0.1.1.1.0.1.1"
//   K[4] = "0.1.1.1.0.0.1.1"
//   K[5] = "1.0.0.1.1.1.1"
//   K[6] = "1.0.0.1.1.0.1.1"
//   K[7] = "1.0.1.1.0.1.1"
//   K[8] = "1.0.1.1.1.1"
//   K[9] = "1.1.1.0.0.1.1"
//   K[10] = "1.1.1.0.1.1"
//   K[11] = "1.0.0.1.1"
//   K[12] = "1.0.1.1"
//   K[13] = "1.1"
//   K[14] = "0.1.1"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 1 paths
//   L[3] = a literal, 1 paths
//   L[4] = a literal, 1 paths
//   L[5] = a literal, 1 paths
//   L[6] = a literal, 1 paths
//   L[7] = a literal, 2 paths
//   L[8] = a literal, 2 paths
//   L[9] = a literal, 2 paths
//   L[10] = a literal, 2 paths
//   L[11] = a literal, 4 paths
//   L[12] = a literal, 1 paths
//   L[13] = a literal, 1 paths
//   L[14] = a literal, 1 paths
//   L[15] = a literal, 1 paths
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--no-memo | --counts | --check]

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
    let s17 = zp::res(b0, &i.l[2]);
    let p22 = zp::cat_path(a0, &i.k[2]);
    let s16 = {
      let mut acc20 = zp::Acc::new();
      for (h18, t19) in zp::groups(&s17) {
        rt.tick();
        let s23 = r2(rt, i, &p22, &t19);
        acc20.add(s23);
      }
      acc20.done()
    };
    let s24 = zp::union(&s8, &s16);
    let res7 = s24;
    rt.leave();
    rt.keep(k6, &res7);
    res7
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k25 = rt.key(2);
    k25.path(a0);
    k25.space(rt, b0);
    if let Some(v) = rt.look(&k25) {
        return v;
    }
    rt.enter();
    let s28 = zp::res(b0, &i.l[1]);
    let p33 = zp::cat_path(a0, &i.k[1]);
    let s27 = {
      let mut acc31 = zp::Acc::new();
      for (h29, t30) in zp::groups(&s28) {
        rt.tick();
        let s34 = r3(rt, i, &p33, &t30);
        acc31.add(s34);
      }
      acc31.done()
    };
    let s36 = zp::res(b0, &i.l[2]);
    let p41 = zp::cat_path(a0, &i.k[2]);
    let s35 = {
      let mut acc39 = zp::Acc::new();
      for (h37, t38) in zp::groups(&s36) {
        rt.tick();
        let s42 = r4(rt, i, &p41, &t38);
        acc39.add(s42);
      }
      acc39.done()
    };
    let s43 = zp::union(&s27, &s35);
    let res26 = s43;
    rt.leave();
    rt.keep(k25, &res26);
    res26
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k44 = rt.key(3);
    k44.path(a0);
    k44.space(rt, b0);
    if let Some(v) = rt.look(&k44) {
        return v;
    }
    rt.enter();
    let s47 = zp::res(b0, &i.l[1]);
    let p52 = zp::cat_path(a0, &i.k[1]);
    let s46 = {
      let mut acc50 = zp::Acc::new();
      for (h48, t49) in zp::groups(&s47) {
        rt.tick();
        let s53 = r3(rt, i, &p52, &t49);
        acc50.add(s53);
      }
      acc50.done()
    };
    let s55 = zp::res(b0, &i.l[2]);
    let p60 = zp::cat_path(a0, &i.k[2]);
    let s54 = {
      let mut acc58 = zp::Acc::new();
      for (h56, t57) in zp::groups(&s55) {
        rt.tick();
        let s61 = r5(rt, i, &p60, &t57);
        acc58.add(s61);
      }
      acc58.done()
    };
    let s62 = zp::union(&s46, &s54);
    let res45 = s62;
    rt.leave();
    rt.keep(k44, &res45);
    res45
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k63 = rt.key(4);
    k63.path(a0);
    k63.space(rt, b0);
    if let Some(v) = rt.look(&k63) {
        return v;
    }
    rt.enter();
    let s66 = zp::res(b0, &i.l[1]);
    let p71 = zp::cat_path(a0, &i.k[1]);
    let s65 = {
      let mut acc69 = zp::Acc::new();
      for (h67, t68) in zp::groups(&s66) {
        rt.tick();
        let s72 = r6(rt, i, &p71, &t68);
        acc69.add(s72);
      }
      acc69.done()
    };
    let s74 = zp::res(b0, &i.l[2]);
    let p79 = zp::cat_path(a0, &i.k[2]);
    let s73 = {
      let mut acc77 = zp::Acc::new();
      for (h75, t76) in zp::groups(&s74) {
        rt.tick();
        let s80 = r7(rt, i, &p79, &t76);
        acc77.add(s80);
      }
      acc77.done()
    };
    let s81 = zp::union(&s65, &s73);
    let res64 = s81;
    rt.leave();
    rt.keep(k63, &res64);
    res64
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k82 = rt.key(5);
    k82.path(a0);
    k82.space(rt, b0);
    if let Some(v) = rt.look(&k82) {
        return v;
    }
    rt.enter();
    let s85 = zp::res(b0, &i.l[1]);
    let p90 = zp::cat_path(a0, &i.k[1]);
    let s84 = {
      let mut acc88 = zp::Acc::new();
      for (h86, t87) in zp::groups(&s85) {
        rt.tick();
        let s91 = r6(rt, i, &p90, &t87);
        acc88.add(s91);
      }
      acc88.done()
    };
    let s93 = zp::res(b0, &i.l[2]);
    let p98 = zp::cat_path(a0, &i.k[2]);
    let s92 = {
      let mut acc96 = zp::Acc::new();
      for (h94, t95) in zp::groups(&s93) {
        rt.tick();
        let s99 = r5(rt, i, &p98, &t95);
        acc96.add(s99);
      }
      acc96.done()
    };
    let s100 = zp::union(&s84, &s92);
    let res83 = s100;
    rt.leave();
    rt.keep(k82, &res83);
    res83
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k101 = rt.key(6);
    k101.path(a0);
    k101.space(rt, b0);
    if let Some(v) = rt.look(&k101) {
        return v;
    }
    rt.enter();
    let s104 = zp::res(b0, &i.l[1]);
    let p109 = zp::cat_path(&i.k[0], &i.k[1]);
    let s103 = {
      let mut acc107 = zp::Acc::new();
      for (h105, t106) in zp::groups(&s104) {
        rt.tick();
        let s110 = r8(rt, i, &p109, a0, &t106);
        acc107.add(s110);
      }
      acc107.done()
    };
    let s112 = zp::res(b0, &i.l[2]);
    let p117 = zp::cat_path(&i.k[0], &i.k[2]);
    let s111 = {
      let mut acc115 = zp::Acc::new();
      for (h113, t114) in zp::groups(&s112) {
        rt.tick();
        let s118 = r9(rt, i, &p117, a0, &t114);
        acc115.add(s118);
      }
      acc115.done()
    };
    let s119 = zp::union(&s103, &s111);
    let res102 = s119;
    rt.leave();
    rt.keep(k101, &res102);
    res102
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k120 = rt.key(7);
    k120.path(a0);
    k120.space(rt, b0);
    if let Some(v) = rt.look(&k120) {
        return v;
    }
    rt.enter();
    let s123 = zp::res(b0, &i.l[1]);
    let p128 = zp::cat_path(a0, &i.k[1]);
    let s122 = {
      let mut acc126 = zp::Acc::new();
      for (h124, t125) in zp::groups(&s123) {
        rt.tick();
        let s129 = r10(rt, i, &p128, &t125);
        acc126.add(s129);
      }
      acc126.done()
    };
    let s131 = zp::res(b0, &i.l[2]);
    let p136 = zp::cat_path(a0, &i.k[2]);
    let s130 = {
      let mut acc134 = zp::Acc::new();
      for (h132, t133) in zp::groups(&s131) {
        rt.tick();
        let s137 = r11(rt, i, &p136, &t133);
        acc134.add(s137);
      }
      acc134.done()
    };
    let s138 = zp::union(&s122, &s130);
    let res121 = s138;
    rt.leave();
    rt.keep(k120, &res121);
    res121
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k139 = rt.key(8);
    k139.path(a0);
    k139.space(rt, b0);
    if let Some(v) = rt.look(&k139) {
        return v;
    }
    rt.enter();
    let s142 = zp::res(b0, &i.l[1]);
    let p147 = zp::cat_path(a0, &i.k[1]);
    let s141 = {
      let mut acc145 = zp::Acc::new();
      for (h143, t144) in zp::groups(&s142) {
        rt.tick();
        let s148 = r10(rt, i, &p147, &t144);
        acc145.add(s148);
      }
      acc145.done()
    };
    let s150 = zp::res(b0, &i.l[2]);
    let p155 = zp::cat_path(a0, &i.k[2]);
    let s149 = {
      let mut acc153 = zp::Acc::new();
      for (h151, t152) in zp::groups(&s150) {
        rt.tick();
        let s156 = r5(rt, i, &p155, &t152);
        acc153.add(s156);
      }
      acc153.done()
    };
    let s157 = zp::union(&s141, &s149);
    let res140 = s157;
    rt.leave();
    rt.keep(k139, &res140);
    res140
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k158 = rt.key(9);
    k158.path(a0);
    k158.path(a1);
    k158.space(rt, b0);
    if let Some(v) = rt.look(&k158) {
        return v;
    }
    rt.enter();
    let s161 = zp::res(b0, &i.l[1]);
    let p166 = zp::cat_path(a0, &i.k[1]);
    let s160 = {
      let mut acc164 = zp::Acc::new();
      for (h162, t163) in zp::groups(&s161) {
        rt.tick();
        let s167 = r12(rt, i, &p166, a1, &t163);
        acc164.add(s167);
      }
      acc164.done()
    };
    let s169 = zp::res(b0, &i.l[2]);
    let p174 = zp::cat_path(a0, &i.k[2]);
    let s168 = {
      let mut acc172 = zp::Acc::new();
      for (h170, t171) in zp::groups(&s169) {
        rt.tick();
        let s175 = r13(rt, i, &p174, a1, &t171);
        acc172.add(s175);
      }
      acc172.done()
    };
    let s176 = zp::union(&s160, &s168);
    let res159 = s176;
    rt.leave();
    rt.keep(k158, &res159);
    res159
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k177 = rt.key(10);
    k177.path(a0);
    k177.path(a1);
    k177.space(rt, b0);
    if let Some(v) = rt.look(&k177) {
        return v;
    }
    rt.enter();
    let s180 = zp::res(b0, &i.l[1]);
    let p185 = zp::cat_path(a0, &i.k[1]);
    let s179 = {
      let mut acc183 = zp::Acc::new();
      for (h181, t182) in zp::groups(&s180) {
        rt.tick();
        let s186 = r12(rt, i, &p185, a1, &t182);
        acc183.add(s186);
      }
      acc183.done()
    };
    let s188 = zp::res(b0, &i.l[2]);
    let p193 = zp::cat_path(a0, &i.k[2]);
    let s187 = {
      let mut acc191 = zp::Acc::new();
      for (h189, t190) in zp::groups(&s188) {
        rt.tick();
        let s194 = r14(rt, i, &p193, a1, &t190);
        acc191.add(s194);
      }
      acc191.done()
    };
    let s195 = zp::union(&s179, &s187);
    let res178 = s195;
    rt.leave();
    rt.keep(k177, &res178);
    res178
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k196 = rt.key(11);
    k196.path(a0);
    k196.space(rt, b0);
    if let Some(v) = rt.look(&k196) {
        return v;
    }
    rt.enter();
    let s199 = zp::res(b0, &i.l[2]);
    let p204 = zp::cat_path(a0, &i.k[2]);
    let s198 = {
      let mut acc202 = zp::Acc::new();
      for (h200, t201) in zp::groups(&s199) {
        rt.tick();
        let s205 = r15(rt, i, &p204, &t201);
        acc202.add(s205);
      }
      acc202.done()
    };
    let res197 = s198;
    rt.leave();
    rt.keep(k196, &res197);
    res197
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k206 = rt.key(12);
    k206.path(a0);
    k206.space(rt, b0);
    if let Some(v) = rt.look(&k206) {
        return v;
    }
    rt.enter();
    let s209 = zp::res(b0, &i.l[2]);
    let p214 = zp::cat_path(a0, &i.k[2]);
    let s208 = {
      let mut acc212 = zp::Acc::new();
      for (h210, t211) in zp::groups(&s209) {
        rt.tick();
        let s215 = r5(rt, i, &p214, &t211);
        acc212.add(s215);
      }
      acc212.done()
    };
    let res207 = s208;
    rt.leave();
    rt.keep(k206, &res207);
    res207
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k216 = rt.key(13);
    k216.path(a0);
    k216.path(a1);
    k216.space(rt, b0);
    if let Some(v) = rt.look(&k216) {
        return v;
    }
    rt.enter();
    let s219 = zp::res(b0, &i.l[1]);
    let p224 = zp::cat_path(a0, &i.k[1]);
    let s218 = {
      let mut acc222 = zp::Acc::new();
      for (h220, t221) in zp::groups(&s219) {
        rt.tick();
        let s225 = r16(rt, i, &p224, a1, &t221);
        acc222.add(s225);
      }
      acc222.done()
    };
    let s227 = zp::res(b0, &i.l[2]);
    let p232 = zp::cat_path(a0, &i.k[2]);
    let s226 = {
      let mut acc230 = zp::Acc::new();
      for (h228, t229) in zp::groups(&s227) {
        rt.tick();
        let s233 = r17(rt, i, &p232, a1, &t229);
        acc230.add(s233);
      }
      acc230.done()
    };
    let s234 = zp::union(&s218, &s226);
    let res217 = s234;
    rt.leave();
    rt.keep(k216, &res217);
    res217
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k235 = rt.key(14);
    k235.path(a0);
    k235.path(a1);
    k235.space(rt, b0);
    if let Some(v) = rt.look(&k235) {
        return v;
    }
    rt.enter();
    let s238 = zp::res(b0, &i.l[1]);
    let p243 = zp::cat_path(a0, &i.k[1]);
    let s237 = {
      let mut acc241 = zp::Acc::new();
      for (h239, t240) in zp::groups(&s238) {
        rt.tick();
        let s244 = r16(rt, i, &p243, a1, &t240);
        acc241.add(s244);
      }
      acc241.done()
    };
    let s246 = zp::res(b0, &i.l[2]);
    let p251 = zp::cat_path(a0, &i.k[2]);
    let s245 = {
      let mut acc249 = zp::Acc::new();
      for (h247, t248) in zp::groups(&s246) {
        rt.tick();
        let s252 = r14(rt, i, &p251, a1, &t248);
        acc249.add(s252);
      }
      acc249.done()
    };
    let s253 = zp::union(&s237, &s245);
    let res236 = s253;
    rt.leave();
    rt.keep(k235, &res236);
    res236
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k254 = rt.key(15);
    k254.path(a0);
    k254.path(a1);
    k254.space(rt, b0);
    if let Some(v) = rt.look(&k254) {
        return v;
    }
    rt.enter();
    let s257 = zp::res(b0, &i.l[1]);
    let p262 = zp::cat_path(&i.k[0], &i.k[1]);
    let s256 = {
      let mut acc260 = zp::Acc::new();
      for (h258, t259) in zp::groups(&s257) {
        rt.tick();
        let s263 = r18(rt, i, &p262, a0, a1, &t259);
        acc260.add(s263);
      }
      acc260.done()
    };
    let s265 = zp::res(b0, &i.l[2]);
    let p270 = zp::cat_path(&i.k[0], &i.k[2]);
    let s264 = {
      let mut acc268 = zp::Acc::new();
      for (h266, t267) in zp::groups(&s265) {
        rt.tick();
        let s271 = r19(rt, i, &p270, a0, a1, &t267);
        acc268.add(s271);
      }
      acc268.done()
    };
    let s272 = zp::union(&s256, &s264);
    let res255 = s272;
    rt.leave();
    rt.keep(k254, &res255);
    res255
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k273 = rt.key(16);
    k273.path(a0);
    k273.space(rt, b0);
    if let Some(v) = rt.look(&k273) {
        return v;
    }
    rt.enter();
    let s276 = zp::res(b0, &i.l[2]);
    let p281 = zp::cat_path(a0, &i.k[2]);
    let s275 = {
      let mut acc279 = zp::Acc::new();
      for (h277, t278) in zp::groups(&s276) {
        rt.tick();
        let s282 = r5(rt, i, &p281, &t278);
        acc279.add(s282);
      }
      acc279.done()
    };
    let res274 = s275;
    rt.leave();
    rt.keep(k273, &res274);
    res274
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k283 = rt.key(17);
    k283.path(a0);
    k283.path(a1);
    k283.space(rt, b0);
    if let Some(v) = rt.look(&k283) {
        return v;
    }
    rt.enter();
    let s286 = zp::res(b0, &i.l[1]);
    let p291 = zp::cat_path(a0, &i.k[1]);
    let s285 = {
      let mut acc289 = zp::Acc::new();
      for (h287, t288) in zp::groups(&s286) {
        rt.tick();
        let s292 = r20(rt, i, &p291, a1, &t288);
        acc289.add(s292);
      }
      acc289.done()
    };
    let s294 = zp::res(b0, &i.l[2]);
    let p299 = zp::cat_path(a0, &i.k[2]);
    let s293 = {
      let mut acc297 = zp::Acc::new();
      for (h295, t296) in zp::groups(&s294) {
        rt.tick();
        let s300 = r21(rt, i, &p299, a1, &t296);
        acc297.add(s300);
      }
      acc297.done()
    };
    let s301 = zp::union(&s285, &s293);
    let res284 = s301;
    rt.leave();
    rt.keep(k283, &res284);
    res284
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k302 = rt.key(18);
    k302.path(a0);
    k302.path(a1);
    k302.space(rt, b0);
    if let Some(v) = rt.look(&k302) {
        return v;
    }
    rt.enter();
    let s305 = zp::res(b0, &i.l[1]);
    let p310 = zp::cat_path(a0, &i.k[1]);
    let s304 = {
      let mut acc308 = zp::Acc::new();
      for (h306, t307) in zp::groups(&s305) {
        rt.tick();
        let s311 = r20(rt, i, &p310, a1, &t307);
        acc308.add(s311);
      }
      acc308.done()
    };
    let s313 = zp::res(b0, &i.l[2]);
    let p318 = zp::cat_path(a0, &i.k[2]);
    let s312 = {
      let mut acc316 = zp::Acc::new();
      for (h314, t315) in zp::groups(&s313) {
        rt.tick();
        let s319 = r14(rt, i, &p318, a1, &t315);
        acc316.add(s319);
      }
      acc316.done()
    };
    let s320 = zp::union(&s304, &s312);
    let res303 = s320;
    rt.leave();
    rt.keep(k302, &res303);
    res303
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k321 = rt.key(19);
    k321.path(a0);
    k321.path(a1);
    k321.path(a2);
    k321.space(rt, b0);
    if let Some(v) = rt.look(&k321) {
        return v;
    }
    rt.enter();
    let s324 = zp::res(b0, &i.l[1]);
    let p329 = zp::cat_path(a0, &i.k[1]);
    let s323 = {
      let mut acc327 = zp::Acc::new();
      for (h325, t326) in zp::groups(&s324) {
        rt.tick();
        let s330 = r22(rt, i, &p329, a1, a2, &t326);
        acc327.add(s330);
      }
      acc327.done()
    };
    let s332 = zp::res(b0, &i.l[2]);
    let p337 = zp::cat_path(a0, &i.k[2]);
    let s331 = {
      let mut acc335 = zp::Acc::new();
      for (h333, t334) in zp::groups(&s332) {
        rt.tick();
        let s338 = r23(rt, i, &p337, a1, a2, &t334);
        acc335.add(s338);
      }
      acc335.done()
    };
    let s339 = zp::union(&s323, &s331);
    let res322 = s339;
    rt.leave();
    rt.keep(k321, &res322);
    res322
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k340 = rt.key(20);
    k340.path(a0);
    k340.path(a1);
    k340.path(a2);
    k340.space(rt, b0);
    if let Some(v) = rt.look(&k340) {
        return v;
    }
    rt.enter();
    let s343 = zp::res(b0, &i.l[1]);
    let p348 = zp::cat_path(a0, &i.k[1]);
    let s342 = {
      let mut acc346 = zp::Acc::new();
      for (h344, t345) in zp::groups(&s343) {
        rt.tick();
        let s349 = r22(rt, i, &p348, a1, a2, &t345);
        acc346.add(s349);
      }
      acc346.done()
    };
    let s351 = zp::res(b0, &i.l[2]);
    let p356 = zp::cat_path(a0, &i.k[2]);
    let s350 = {
      let mut acc354 = zp::Acc::new();
      for (h352, t353) in zp::groups(&s351) {
        rt.tick();
        let s357 = r24(rt, i, &p356, a1, a2, &t353);
        acc354.add(s357);
      }
      acc354.done()
    };
    let s358 = zp::union(&s342, &s350);
    let res341 = s358;
    rt.leave();
    rt.keep(k340, &res341);
    res341
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k359 = rt.key(21);
    k359.path(a0);
    k359.path(a1);
    k359.space(rt, b0);
    if let Some(v) = rt.look(&k359) {
        return v;
    }
    rt.enter();
    let s362 = zp::res(b0, &i.l[2]);
    let p367 = zp::cat_path(a0, &i.k[2]);
    let s361 = {
      let mut acc365 = zp::Acc::new();
      for (h363, t364) in zp::groups(&s362) {
        rt.tick();
        let s368 = r25(rt, i, &p367, a1, &t364);
        acc365.add(s368);
      }
      acc365.done()
    };
    let res360 = s361;
    rt.leave();
    rt.keep(k359, &res360);
    res360
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k369 = rt.key(22);
    k369.path(a0);
    k369.path(a1);
    k369.space(rt, b0);
    if let Some(v) = rt.look(&k369) {
        return v;
    }
    rt.enter();
    let s372 = zp::res(b0, &i.l[2]);
    let p377 = zp::cat_path(a0, &i.k[2]);
    let s371 = {
      let mut acc375 = zp::Acc::new();
      for (h373, t374) in zp::groups(&s372) {
        rt.tick();
        let s378 = r14(rt, i, &p377, a1, &t374);
        acc375.add(s378);
      }
      acc375.done()
    };
    let res370 = s371;
    rt.leave();
    rt.keep(k369, &res370);
    res370
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k379 = rt.key(23);
    k379.path(a0);
    k379.path(a1);
    k379.path(a2);
    k379.space(rt, b0);
    if let Some(v) = rt.look(&k379) {
        return v;
    }
    rt.enter();
    let s382 = zp::res(b0, &i.l[1]);
    let p387 = zp::cat_path(a0, &i.k[1]);
    let s381 = {
      let mut acc385 = zp::Acc::new();
      for (h383, t384) in zp::groups(&s382) {
        rt.tick();
        let s388 = r26(rt, i, &p387, a1, a2, &t384);
        acc385.add(s388);
      }
      acc385.done()
    };
    let s390 = zp::res(b0, &i.l[2]);
    let p395 = zp::cat_path(a0, &i.k[2]);
    let s389 = {
      let mut acc393 = zp::Acc::new();
      for (h391, t392) in zp::groups(&s390) {
        rt.tick();
        let s396 = r27(rt, i, &p395, a1, a2, &t392);
        acc393.add(s396);
      }
      acc393.done()
    };
    let s397 = zp::union(&s381, &s389);
    let res380 = s397;
    rt.leave();
    rt.keep(k379, &res380);
    res380
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k398 = rt.key(24);
    k398.path(a0);
    k398.path(a1);
    k398.path(a2);
    k398.space(rt, b0);
    if let Some(v) = rt.look(&k398) {
        return v;
    }
    rt.enter();
    let s401 = zp::res(b0, &i.l[1]);
    let p406 = zp::cat_path(a0, &i.k[1]);
    let s400 = {
      let mut acc404 = zp::Acc::new();
      for (h402, t403) in zp::groups(&s401) {
        rt.tick();
        let s407 = r26(rt, i, &p406, a1, a2, &t403);
        acc404.add(s407);
      }
      acc404.done()
    };
    let s409 = zp::res(b0, &i.l[2]);
    let p414 = zp::cat_path(a0, &i.k[2]);
    let s408 = {
      let mut acc412 = zp::Acc::new();
      for (h410, t411) in zp::groups(&s409) {
        rt.tick();
        let s415 = r24(rt, i, &p414, a1, a2, &t411);
        acc412.add(s415);
      }
      acc412.done()
    };
    let s416 = zp::union(&s400, &s408);
    let res399 = s416;
    rt.leave();
    rt.keep(k398, &res399);
    res399
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k417 = rt.key(25);
    k417.path(a0);
    k417.path(a1);
    k417.path(a2);
    k417.space(rt, b0);
    if let Some(v) = rt.look(&k417) {
        return v;
    }
    rt.enter();
    let s420 = zp::res(b0, &i.l[1]);
    let p425 = zp::cat_path(&i.k[0], &i.k[1]);
    let s419 = {
      let mut acc423 = zp::Acc::new();
      for (h421, t422) in zp::groups(&s420) {
        rt.tick();
        let s426 = r28(rt, i, &p425, a1, a0, a2, &t422);
        acc423.add(s426);
      }
      acc423.done()
    };
    let s428 = zp::res(b0, &i.l[2]);
    let p433 = zp::cat_path(&i.k[0], &i.k[2]);
    let s427 = {
      let mut acc431 = zp::Acc::new();
      for (h429, t430) in zp::groups(&s428) {
        rt.tick();
        let s434 = r29(rt, i, &p433, a1, a0, a2, &t430);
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

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k436 = rt.key(26);
    k436.path(a0);
    k436.path(a1);
    k436.space(rt, b0);
    if let Some(v) = rt.look(&k436) {
        return v;
    }
    rt.enter();
    let s439 = zp::res(b0, &i.l[2]);
    let p444 = zp::cat_path(a0, &i.k[2]);
    let s438 = {
      let mut acc442 = zp::Acc::new();
      for (h440, t441) in zp::groups(&s439) {
        rt.tick();
        let s445 = r14(rt, i, &p444, a1, &t441);
        acc442.add(s445);
      }
      acc442.done()
    };
    let res437 = s438;
    rt.leave();
    rt.keep(k436, &res437);
    res437
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k446 = rt.key(27);
    k446.path(a0);
    k446.path(a1);
    k446.path(a2);
    k446.space(rt, b0);
    if let Some(v) = rt.look(&k446) {
        return v;
    }
    rt.enter();
    let s449 = zp::res(b0, &i.l[1]);
    let p454 = zp::cat_path(a0, &i.k[1]);
    let s448 = {
      let mut acc452 = zp::Acc::new();
      for (h450, t451) in zp::groups(&s449) {
        rt.tick();
        let s455 = r30(rt, i, &p454, a1, a2, &t451);
        acc452.add(s455);
      }
      acc452.done()
    };
    let s457 = zp::res(b0, &i.l[2]);
    let p462 = zp::cat_path(a0, &i.k[2]);
    let s456 = {
      let mut acc460 = zp::Acc::new();
      for (h458, t459) in zp::groups(&s457) {
        rt.tick();
        let s463 = r31(rt, i, &p462, a1, a2, &t459);
        acc460.add(s463);
      }
      acc460.done()
    };
    let s464 = zp::union(&s448, &s456);
    let res447 = s464;
    rt.leave();
    rt.keep(k446, &res447);
    res447
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k465 = rt.key(28);
    k465.path(a0);
    k465.path(a1);
    k465.path(a2);
    k465.space(rt, b0);
    if let Some(v) = rt.look(&k465) {
        return v;
    }
    rt.enter();
    let s468 = zp::res(b0, &i.l[1]);
    let p473 = zp::cat_path(a0, &i.k[1]);
    let s467 = {
      let mut acc471 = zp::Acc::new();
      for (h469, t470) in zp::groups(&s468) {
        rt.tick();
        let s474 = r30(rt, i, &p473, a1, a2, &t470);
        acc471.add(s474);
      }
      acc471.done()
    };
    let s476 = zp::res(b0, &i.l[2]);
    let p481 = zp::cat_path(a0, &i.k[2]);
    let s475 = {
      let mut acc479 = zp::Acc::new();
      for (h477, t478) in zp::groups(&s476) {
        rt.tick();
        let s482 = r24(rt, i, &p481, a1, a2, &t478);
        acc479.add(s482);
      }
      acc479.done()
    };
    let s483 = zp::union(&s467, &s475);
    let res466 = s483;
    rt.leave();
    rt.keep(k465, &res466);
    res466
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k484 = rt.key(29);
    k484.path(a0);
    k484.path(a1);
    k484.path(a2);
    k484.path(a3);
    k484.space(rt, b0);
    if let Some(v) = rt.look(&k484) {
        return v;
    }
    rt.enter();
    let s487 = zp::res(b0, &i.l[1]);
    let p492 = zp::cat_path(a0, &i.k[1]);
    let s486 = {
      let mut acc490 = zp::Acc::new();
      for (h488, t489) in zp::groups(&s487) {
        rt.tick();
        let s493 = r32(rt, i, &p492, a1, a2, a3, &t489);
        acc490.add(s493);
      }
      acc490.done()
    };
    let s495 = zp::res(b0, &i.l[2]);
    let p500 = zp::cat_path(a0, &i.k[2]);
    let s494 = {
      let mut acc498 = zp::Acc::new();
      for (h496, t497) in zp::groups(&s495) {
        rt.tick();
        let s501 = r33(rt, i, &p500, a1, a2, a3, &t497);
        acc498.add(s501);
      }
      acc498.done()
    };
    let s502 = zp::union(&s486, &s494);
    let res485 = s502;
    rt.leave();
    rt.keep(k484, &res485);
    res485
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k503 = rt.key(30);
    k503.path(a0);
    k503.path(a1);
    k503.path(a2);
    k503.path(a3);
    k503.space(rt, b0);
    if let Some(v) = rt.look(&k503) {
        return v;
    }
    rt.enter();
    let s506 = zp::res(b0, &i.l[1]);
    let p511 = zp::cat_path(a0, &i.k[1]);
    let s505 = {
      let mut acc509 = zp::Acc::new();
      for (h507, t508) in zp::groups(&s506) {
        rt.tick();
        let s512 = r32(rt, i, &p511, a1, a2, a3, &t508);
        acc509.add(s512);
      }
      acc509.done()
    };
    let s514 = zp::res(b0, &i.l[2]);
    let p519 = zp::cat_path(a0, &i.k[2]);
    let s513 = {
      let mut acc517 = zp::Acc::new();
      for (h515, t516) in zp::groups(&s514) {
        rt.tick();
        let s520 = r34(rt, i, &p519, a1, a2, a3, &t516);
        acc517.add(s520);
      }
      acc517.done()
    };
    let s521 = zp::union(&s505, &s513);
    let res504 = s521;
    rt.leave();
    rt.keep(k503, &res504);
    res504
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k522 = rt.key(31);
    k522.path(a0);
    k522.path(a1);
    k522.path(a2);
    k522.space(rt, b0);
    if let Some(v) = rt.look(&k522) {
        return v;
    }
    rt.enter();
    let s525 = zp::res(b0, &i.l[2]);
    let p530 = zp::cat_path(a0, &i.k[2]);
    let s524 = {
      let mut acc528 = zp::Acc::new();
      for (h526, t527) in zp::groups(&s525) {
        rt.tick();
        let s531 = r35(rt, i, &p530, a1, a2, &t527);
        acc528.add(s531);
      }
      acc528.done()
    };
    let res523 = s524;
    rt.leave();
    rt.keep(k522, &res523);
    res523
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k532 = rt.key(32);
    k532.path(a0);
    k532.path(a1);
    k532.path(a2);
    k532.space(rt, b0);
    if let Some(v) = rt.look(&k532) {
        return v;
    }
    rt.enter();
    let s535 = zp::res(b0, &i.l[2]);
    let p540 = zp::cat_path(a0, &i.k[2]);
    let s534 = {
      let mut acc538 = zp::Acc::new();
      for (h536, t537) in zp::groups(&s535) {
        rt.tick();
        let s541 = r24(rt, i, &p540, a1, a2, &t537);
        acc538.add(s541);
      }
      acc538.done()
    };
    let res533 = s534;
    rt.leave();
    rt.keep(k532, &res533);
    res533
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k542 = rt.key(33);
    k542.path(a0);
    k542.path(a1);
    k542.path(a2);
    k542.path(a3);
    k542.space(rt, b0);
    if let Some(v) = rt.look(&k542) {
        return v;
    }
    rt.enter();
    let s545 = zp::res(b0, &i.l[1]);
    let p550 = zp::cat_path(a0, &i.k[1]);
    let s544 = {
      let mut acc548 = zp::Acc::new();
      for (h546, t547) in zp::groups(&s545) {
        rt.tick();
        let s551 = r36(rt, i, &p550, a1, a2, a3, &t547);
        acc548.add(s551);
      }
      acc548.done()
    };
    let s553 = zp::res(b0, &i.l[2]);
    let p558 = zp::cat_path(a0, &i.k[2]);
    let s552 = {
      let mut acc556 = zp::Acc::new();
      for (h554, t555) in zp::groups(&s553) {
        rt.tick();
        let s559 = r37(rt, i, &p558, a1, a2, a3, &t555);
        acc556.add(s559);
      }
      acc556.done()
    };
    let s560 = zp::union(&s544, &s552);
    let res543 = s560;
    rt.leave();
    rt.keep(k542, &res543);
    res543
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k561 = rt.key(34);
    k561.path(a0);
    k561.path(a1);
    k561.path(a2);
    k561.path(a3);
    k561.space(rt, b0);
    if let Some(v) = rt.look(&k561) {
        return v;
    }
    rt.enter();
    let s564 = zp::res(b0, &i.l[1]);
    let p569 = zp::cat_path(a0, &i.k[1]);
    let s563 = {
      let mut acc567 = zp::Acc::new();
      for (h565, t566) in zp::groups(&s564) {
        rt.tick();
        let s570 = r36(rt, i, &p569, a1, a2, a3, &t566);
        acc567.add(s570);
      }
      acc567.done()
    };
    let s572 = zp::res(b0, &i.l[2]);
    let p577 = zp::cat_path(a0, &i.k[2]);
    let s571 = {
      let mut acc575 = zp::Acc::new();
      for (h573, t574) in zp::groups(&s572) {
        rt.tick();
        let s578 = r34(rt, i, &p577, a1, a2, a3, &t574);
        acc575.add(s578);
      }
      acc575.done()
    };
    let s579 = zp::union(&s563, &s571);
    let res562 = s579;
    rt.leave();
    rt.keep(k561, &res562);
    res562
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k580 = rt.key(35);
    k580.path(a0);
    k580.path(a1);
    k580.path(a2);
    k580.path(a3);
    k580.space(rt, b0);
    if let Some(v) = rt.look(&k580) {
        return v;
    }
    rt.enter();
    let s583 = zp::single(a3);
    let s584 = zp::inter(&s583, &i.l[3]);
    let s585 = r38(rt, i, &s584);
    let p586 = zp::cat_path(a1, a2);
    let p587 = zp::cat_path(&p586, a0);
    let s588 = zp::single(&p587);
    let s589 = r39(rt, i, &i.k[0], &s588);
    let s590 = zp::cat(&s585, &s589);
    let s591 = zp::inter(&s583, &i.l[4]);
    let s592 = r38(rt, i, &s591);
    let s593 = r40(rt, i, &i.k[0], &s588);
    let s594 = zp::cat(&s592, &s593);
    let s595 = zp::inter(&s583, &i.l[5]);
    let s596 = r38(rt, i, &s595);
    let s597 = r41(rt, i, &i.k[0], &s588);
    let s598 = zp::cat(&s596, &s597);
    let s599 = zp::inter(&s583, &i.l[6]);
    let s600 = r38(rt, i, &s599);
    let s601 = r42(rt, i, &i.k[0], &s588);
    let s602 = zp::cat(&s600, &s601);
    let s603 = zp::union_all(&[&s590, &s594, &s598, &s602]);
    let s604 = r43(rt, i, &i.k[0], a3, &s603);
    let s605 = zp::res(&s604, &i.l[1]);
    let p610 = zp::cat_path(&i.k[0], &i.k[1]);
    let s582 = {
      let mut acc608 = zp::Acc::new();
      for (h606, t607) in zp::groups(&s605) {
        rt.tick();
        let s611 = r44(rt, i, &p610, a3, &t607);
        acc608.add(s611);
      }
      acc608.done()
    };
    let s613 = zp::res(&s604, &i.l[2]);
    let p618 = zp::cat_path(&i.k[0], &i.k[2]);
    let s612 = {
      let mut acc616 = zp::Acc::new();
      for (h614, t615) in zp::groups(&s613) {
        rt.tick();
        let s619 = r45(rt, i, &p618, a3, &t615);
        acc616.add(s619);
      }
      acc616.done()
    };
    let s620 = zp::union(&s582, &s612);
    let res581 = s620;
    rt.leave();
    rt.keep(k580, &res581);
    res581
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k621 = rt.key(36);
    k621.path(a0);
    k621.path(a1);
    k621.path(a2);
    k621.space(rt, b0);
    if let Some(v) = rt.look(&k621) {
        return v;
    }
    rt.enter();
    let s624 = zp::res(b0, &i.l[2]);
    let p629 = zp::cat_path(a0, &i.k[2]);
    let s623 = {
      let mut acc627 = zp::Acc::new();
      for (h625, t626) in zp::groups(&s624) {
        rt.tick();
        let s630 = r24(rt, i, &p629, a1, a2, &t626);
        acc627.add(s630);
      }
      acc627.done()
    };
    let res622 = s623;
    rt.leave();
    rt.keep(k621, &res622);
    res622
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k631 = rt.key(37);
    k631.path(a0);
    k631.path(a1);
    k631.path(a2);
    k631.path(a3);
    k631.space(rt, b0);
    if let Some(v) = rt.look(&k631) {
        return v;
    }
    rt.enter();
    let s634 = zp::res(b0, &i.l[1]);
    let p639 = zp::cat_path(a0, &i.k[1]);
    let s633 = {
      let mut acc637 = zp::Acc::new();
      for (h635, t636) in zp::groups(&s634) {
        rt.tick();
        let s640 = r46(rt, i, &p639, a1, a2, a3, &t636);
        acc637.add(s640);
      }
      acc637.done()
    };
    let s642 = zp::res(b0, &i.l[2]);
    let p647 = zp::cat_path(a0, &i.k[2]);
    let s641 = {
      let mut acc645 = zp::Acc::new();
      for (h643, t644) in zp::groups(&s642) {
        rt.tick();
        let s648 = r47(rt, i, &p647, a1, a2, a3, &t644);
        acc645.add(s648);
      }
      acc645.done()
    };
    let s649 = zp::union(&s633, &s641);
    let res632 = s649;
    rt.leave();
    rt.keep(k631, &res632);
    res632
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k650 = rt.key(38);
    k650.path(a0);
    k650.path(a1);
    k650.path(a2);
    k650.path(a3);
    k650.space(rt, b0);
    if let Some(v) = rt.look(&k650) {
        return v;
    }
    rt.enter();
    let s653 = zp::res(b0, &i.l[1]);
    let p658 = zp::cat_path(a0, &i.k[1]);
    let s652 = {
      let mut acc656 = zp::Acc::new();
      for (h654, t655) in zp::groups(&s653) {
        rt.tick();
        let s659 = r46(rt, i, &p658, a1, a2, a3, &t655);
        acc656.add(s659);
      }
      acc656.done()
    };
    let s661 = zp::res(b0, &i.l[2]);
    let p666 = zp::cat_path(a0, &i.k[2]);
    let s660 = {
      let mut acc664 = zp::Acc::new();
      for (h662, t663) in zp::groups(&s661) {
        rt.tick();
        let s667 = r34(rt, i, &p666, a1, a2, a3, &t663);
        acc664.add(s667);
      }
      acc664.done()
    };
    let s668 = zp::union(&s652, &s660);
    let res651 = s668;
    rt.leave();
    rt.keep(k650, &res651);
    res651
}

fn r38(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k669 = rt.key(39);
    k669.space(rt, b0);
    if let Some(v) = rt.look(&k669) {
        return v;
    }
    rt.enter();
    let s672 = zp::res(b0, &i.l[1]);
    let s671 = {
      let mut acc675 = zp::Acc::new();
      for (h673, t674) in zp::groups(&s672) {
        rt.tick();
        let s677 = r48(rt, i, &t674);
        acc675.add(s677);
      }
      acc675.done()
    };
    let s679 = zp::res(b0, &i.l[2]);
    let s678 = {
      let mut acc682 = zp::Acc::new();
      for (h680, t681) in zp::groups(&s679) {
        rt.tick();
        let s684 = r49(rt, i, &t681);
        acc682.add(s684);
      }
      acc682.done()
    };
    let s685 = zp::union(&s671, &s678);
    let res670 = s685;
    rt.leave();
    rt.keep(k669, &res670);
    res670
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k686 = rt.key(40);
    k686.path(a0);
    k686.space(rt, b0);
    if let Some(v) = rt.look(&k686) {
        return v;
    }
    rt.enter();
    let s689 = zp::res(b0, &i.l[1]);
    let p694 = zp::cat_path(a0, &i.k[1]);
    let s688 = {
      let mut acc692 = zp::Acc::new();
      for (h690, t691) in zp::groups(&s689) {
        rt.tick();
        let s695 = r50(rt, i, &p694, &t691);
        acc692.add(s695);
      }
      acc692.done()
    };
    let s697 = zp::res(b0, &i.l[2]);
    let p702 = zp::cat_path(a0, &i.k[2]);
    let s696 = {
      let mut acc700 = zp::Acc::new();
      for (h698, t699) in zp::groups(&s697) {
        rt.tick();
        let s703 = r51(rt, i, &p702, &t699);
        acc700.add(s703);
      }
      acc700.done()
    };
    let s704 = zp::union(&s688, &s696);
    let res687 = s704;
    rt.leave();
    rt.keep(k686, &res687);
    res687
}

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k705 = rt.key(41);
    k705.path(a0);
    k705.space(rt, b0);
    if let Some(v) = rt.look(&k705) {
        return v;
    }
    rt.enter();
    let s708 = zp::res(b0, &i.l[1]);
    let p713 = zp::cat_path(a0, &i.k[1]);
    let s707 = {
      let mut acc711 = zp::Acc::new();
      for (h709, t710) in zp::groups(&s708) {
        rt.tick();
        let s714 = r52(rt, i, &p713, &t710);
        acc711.add(s714);
      }
      acc711.done()
    };
    let s716 = zp::res(b0, &i.l[2]);
    let p721 = zp::cat_path(a0, &i.k[2]);
    let s715 = {
      let mut acc719 = zp::Acc::new();
      for (h717, t718) in zp::groups(&s716) {
        rt.tick();
        let s722 = r53(rt, i, &p721, &t718);
        acc719.add(s722);
      }
      acc719.done()
    };
    let s723 = zp::union(&s707, &s715);
    let res706 = s723;
    rt.leave();
    rt.keep(k705, &res706);
    res706
}

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k724 = rt.key(42);
    k724.path(a0);
    k724.space(rt, b0);
    if let Some(v) = rt.look(&k724) {
        return v;
    }
    rt.enter();
    let s727 = zp::res(b0, &i.l[1]);
    let p732 = zp::cat_path(a0, &i.k[1]);
    let s726 = {
      let mut acc730 = zp::Acc::new();
      for (h728, t729) in zp::groups(&s727) {
        rt.tick();
        let s733 = r54(rt, i, &p732, &t729);
        acc730.add(s733);
      }
      acc730.done()
    };
    let s735 = zp::res(b0, &i.l[2]);
    let p740 = zp::cat_path(a0, &i.k[2]);
    let s734 = {
      let mut acc738 = zp::Acc::new();
      for (h736, t737) in zp::groups(&s735) {
        rt.tick();
        let s741 = r55(rt, i, &p740, &t737);
        acc738.add(s741);
      }
      acc738.done()
    };
    let s742 = zp::union(&s726, &s734);
    let res725 = s742;
    rt.leave();
    rt.keep(k724, &res725);
    res725
}

fn r42(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k743 = rt.key(43);
    k743.path(a0);
    k743.space(rt, b0);
    if let Some(v) = rt.look(&k743) {
        return v;
    }
    rt.enter();
    let s746 = zp::res(b0, &i.l[1]);
    let p751 = zp::cat_path(a0, &i.k[1]);
    let s745 = {
      let mut acc749 = zp::Acc::new();
      for (h747, t748) in zp::groups(&s746) {
        rt.tick();
        let s752 = r56(rt, i, &p751, &t748);
        acc749.add(s752);
      }
      acc749.done()
    };
    let s754 = zp::res(b0, &i.l[2]);
    let p759 = zp::cat_path(a0, &i.k[2]);
    let s753 = {
      let mut acc757 = zp::Acc::new();
      for (h755, t756) in zp::groups(&s754) {
        rt.tick();
        let s760 = r57(rt, i, &p759, &t756);
        acc757.add(s760);
      }
      acc757.done()
    };
    let s761 = zp::union(&s745, &s753);
    let res744 = s761;
    rt.leave();
    rt.keep(k743, &res744);
    res744
}

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k762 = rt.key(44);
    k762.path(a0);
    k762.path(a1);
    k762.space(rt, b0);
    if let Some(v) = rt.look(&k762) {
        return v;
    }
    rt.enter();
    let s765 = zp::res(b0, &i.l[1]);
    let p770 = zp::cat_path(a0, &i.k[1]);
    let s764 = {
      let mut acc768 = zp::Acc::new();
      for (h766, t767) in zp::groups(&s765) {
        rt.tick();
        let s771 = r58(rt, i, &p770, a1, &t767);
        acc768.add(s771);
      }
      acc768.done()
    };
    let s773 = zp::res(b0, &i.l[2]);
    let p778 = zp::cat_path(a0, &i.k[2]);
    let s772 = {
      let mut acc776 = zp::Acc::new();
      for (h774, t775) in zp::groups(&s773) {
        rt.tick();
        let s779 = r59(rt, i, &p778, a1, &t775);
        acc776.add(s779);
      }
      acc776.done()
    };
    let s780 = zp::union(&s764, &s772);
    let res763 = s780;
    rt.leave();
    rt.keep(k762, &res763);
    res763
}

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k781 = rt.key(45);
    k781.path(a0);
    k781.path(a1);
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
        let s790 = r60(rt, i, &p789, a1, &t786);
        acc787.add(s790);
      }
      acc787.done()
    };
    let s792 = zp::res(b0, &i.l[2]);
    let p797 = zp::cat_path(a0, &i.k[2]);
    let s791 = {
      let mut acc795 = zp::Acc::new();
      for (h793, t794) in zp::groups(&s792) {
        rt.tick();
        let s798 = r61(rt, i, &p797, a1, &t794);
        acc795.add(s798);
      }
      acc795.done()
    };
    let s799 = zp::union(&s783, &s791);
    let res782 = s799;
    rt.leave();
    rt.keep(k781, &res782);
    res782
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k800 = rt.key(46);
    k800.path(a0);
    k800.path(a1);
    k800.space(rt, b0);
    if let Some(v) = rt.look(&k800) {
        return v;
    }
    rt.enter();
    let s803 = zp::res(b0, &i.l[1]);
    let p808 = zp::cat_path(a0, &i.k[1]);
    let s802 = {
      let mut acc806 = zp::Acc::new();
      for (h804, t805) in zp::groups(&s803) {
        rt.tick();
        let s809 = r60(rt, i, &p808, a1, &t805);
        acc806.add(s809);
      }
      acc806.done()
    };
    let s811 = zp::res(b0, &i.l[2]);
    let p816 = zp::cat_path(a0, &i.k[2]);
    let s810 = {
      let mut acc814 = zp::Acc::new();
      for (h812, t813) in zp::groups(&s811) {
        rt.tick();
        let s817 = r62(rt, i, &p816, a1, &t813);
        acc814.add(s817);
      }
      acc814.done()
    };
    let s818 = zp::union(&s802, &s810);
    let res801 = s818;
    rt.leave();
    rt.keep(k800, &res801);
    res801
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k819 = rt.key(47);
    k819.path(a0);
    k819.path(a1);
    k819.path(a2);
    k819.path(a3);
    k819.space(rt, b0);
    if let Some(v) = rt.look(&k819) {
        return v;
    }
    rt.enter();
    let s822 = zp::res(b0, &i.l[2]);
    let p827 = zp::cat_path(a0, &i.k[2]);
    let s821 = {
      let mut acc825 = zp::Acc::new();
      for (h823, t824) in zp::groups(&s822) {
        rt.tick();
        let s828 = r63(rt, i, &p827, a1, a2, a3, &t824);
        acc825.add(s828);
      }
      acc825.done()
    };
    let res820 = s821;
    rt.leave();
    rt.keep(k819, &res820);
    res820
}

fn r47(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k829 = rt.key(48);
    k829.path(a0);
    k829.path(a1);
    k829.path(a2);
    k829.path(a3);
    k829.space(rt, b0);
    if let Some(v) = rt.look(&k829) {
        return v;
    }
    rt.enter();
    let s832 = zp::res(b0, &i.l[2]);
    let p837 = zp::cat_path(a0, &i.k[2]);
    let s831 = {
      let mut acc835 = zp::Acc::new();
      for (h833, t834) in zp::groups(&s832) {
        rt.tick();
        let s838 = r34(rt, i, &p837, a1, a2, a3, &t834);
        acc835.add(s838);
      }
      acc835.done()
    };
    let res830 = s831;
    rt.leave();
    rt.keep(k829, &res830);
    res830
}

fn r48(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k839 = rt.key(49);
    k839.space(rt, b0);
    if let Some(v) = rt.look(&k839) {
        return v;
    }
    rt.enter();
    let s842 = zp::res(b0, &i.l[1]);
    let s841 = {
      let mut acc845 = zp::Acc::new();
      for (h843, t844) in zp::groups(&s842) {
        rt.tick();
        let s847 = r64(rt, i, &t844);
        acc845.add(s847);
      }
      acc845.done()
    };
    let s849 = zp::res(b0, &i.l[2]);
    let s848 = {
      let mut acc852 = zp::Acc::new();
      for (h850, t851) in zp::groups(&s849) {
        rt.tick();
        let s854 = r65(rt, i, &t851);
        acc852.add(s854);
      }
      acc852.done()
    };
    let s855 = zp::union(&s841, &s848);
    let res840 = s855;
    rt.leave();
    rt.keep(k839, &res840);
    res840
}

fn r49(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k856 = rt.key(50);
    k856.space(rt, b0);
    if let Some(v) = rt.look(&k856) {
        return v;
    }
    rt.enter();
    let s859 = zp::res(b0, &i.l[1]);
    let s858 = {
      let mut acc862 = zp::Acc::new();
      for (h860, t861) in zp::groups(&s859) {
        rt.tick();
        let s864 = r64(rt, i, &t861);
        acc862.add(s864);
      }
      acc862.done()
    };
    let s866 = zp::res(b0, &i.l[2]);
    let s865 = zp::tails_union(&s866);
    let s867 = zp::union(&s858, &s865);
    let res857 = s867;
    rt.leave();
    rt.keep(k856, &res857);
    res857
}

fn r50(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k868 = rt.key(51);
    k868.path(a0);
    k868.space(rt, b0);
    if let Some(v) = rt.look(&k868) {
        return v;
    }
    rt.enter();
    let s871 = zp::res(b0, &i.l[1]);
    let p876 = zp::cat_path(a0, &i.k[1]);
    let s870 = {
      let mut acc874 = zp::Acc::new();
      for (h872, t873) in zp::groups(&s871) {
        rt.tick();
        let s877 = r66(rt, i, &p876, &t873);
        acc874.add(s877);
      }
      acc874.done()
    };
    let s879 = zp::res(b0, &i.l[2]);
    let p884 = zp::cat_path(a0, &i.k[2]);
    let s878 = {
      let mut acc882 = zp::Acc::new();
      for (h880, t881) in zp::groups(&s879) {
        rt.tick();
        let s885 = r67(rt, i, &p884, &t881);
        acc882.add(s885);
      }
      acc882.done()
    };
    let s886 = zp::union(&s870, &s878);
    let res869 = s886;
    rt.leave();
    rt.keep(k868, &res869);
    res869
}

fn r51(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k887 = rt.key(52);
    k887.path(a0);
    k887.space(rt, b0);
    if let Some(v) = rt.look(&k887) {
        return v;
    }
    rt.enter();
    let s890 = zp::res(b0, &i.l[1]);
    let p895 = zp::cat_path(a0, &i.k[1]);
    let s889 = {
      let mut acc893 = zp::Acc::new();
      for (h891, t892) in zp::groups(&s890) {
        rt.tick();
        let s896 = r66(rt, i, &p895, &t892);
        acc893.add(s896);
      }
      acc893.done()
    };
    let s898 = zp::res(b0, &i.l[2]);
    let p903 = zp::cat_path(a0, &i.k[2]);
    let s897 = {
      let mut acc901 = zp::Acc::new();
      for (h899, t900) in zp::groups(&s898) {
        rt.tick();
        let s904 = r68(rt, i, &p903, &t900);
        acc901.add(s904);
      }
      acc901.done()
    };
    let s905 = zp::union(&s889, &s897);
    let res888 = s905;
    rt.leave();
    rt.keep(k887, &res888);
    res888
}

fn r52(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k906 = rt.key(53);
    k906.path(a0);
    k906.space(rt, b0);
    if let Some(v) = rt.look(&k906) {
        return v;
    }
    rt.enter();
    let s909 = zp::res(b0, &i.l[1]);
    let p914 = zp::cat_path(a0, &i.k[1]);
    let s908 = {
      let mut acc912 = zp::Acc::new();
      for (h910, t911) in zp::groups(&s909) {
        rt.tick();
        let s915 = r69(rt, i, &p914, &t911);
        acc912.add(s915);
      }
      acc912.done()
    };
    let s917 = zp::res(b0, &i.l[2]);
    let p922 = zp::cat_path(a0, &i.k[2]);
    let s916 = {
      let mut acc920 = zp::Acc::new();
      for (h918, t919) in zp::groups(&s917) {
        rt.tick();
        let s923 = r70(rt, i, &p922, &t919);
        acc920.add(s923);
      }
      acc920.done()
    };
    let s924 = zp::union(&s908, &s916);
    let res907 = s924;
    rt.leave();
    rt.keep(k906, &res907);
    res907
}

fn r53(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k925 = rt.key(54);
    k925.path(a0);
    k925.space(rt, b0);
    if let Some(v) = rt.look(&k925) {
        return v;
    }
    rt.enter();
    let s928 = zp::res(b0, &i.l[1]);
    let p933 = zp::cat_path(a0, &i.k[1]);
    let s927 = {
      let mut acc931 = zp::Acc::new();
      for (h929, t930) in zp::groups(&s928) {
        rt.tick();
        let s934 = r69(rt, i, &p933, &t930);
        acc931.add(s934);
      }
      acc931.done()
    };
    let s936 = zp::res(b0, &i.l[2]);
    let p941 = zp::cat_path(a0, &i.k[2]);
    let s935 = {
      let mut acc939 = zp::Acc::new();
      for (h937, t938) in zp::groups(&s936) {
        rt.tick();
        let s942 = r71(rt, i, &p941, &t938);
        acc939.add(s942);
      }
      acc939.done()
    };
    let s943 = zp::union(&s927, &s935);
    let res926 = s943;
    rt.leave();
    rt.keep(k925, &res926);
    res926
}

fn r54(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k944 = rt.key(55);
    k944.path(a0);
    k944.space(rt, b0);
    if let Some(v) = rt.look(&k944) {
        return v;
    }
    rt.enter();
    let s947 = zp::res(b0, &i.l[1]);
    let p952 = zp::cat_path(a0, &i.k[1]);
    let s946 = {
      let mut acc950 = zp::Acc::new();
      for (h948, t949) in zp::groups(&s947) {
        rt.tick();
        let s953 = r72(rt, i, &p952, &t949);
        acc950.add(s953);
      }
      acc950.done()
    };
    let s955 = zp::res(b0, &i.l[2]);
    let p960 = zp::cat_path(a0, &i.k[2]);
    let s954 = {
      let mut acc958 = zp::Acc::new();
      for (h956, t957) in zp::groups(&s955) {
        rt.tick();
        let s961 = r73(rt, i, &p960, &t957);
        acc958.add(s961);
      }
      acc958.done()
    };
    let s962 = zp::union(&s946, &s954);
    let res945 = s962;
    rt.leave();
    rt.keep(k944, &res945);
    res945
}

fn r55(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k963 = rt.key(56);
    k963.path(a0);
    k963.space(rt, b0);
    if let Some(v) = rt.look(&k963) {
        return v;
    }
    rt.enter();
    let s966 = zp::res(b0, &i.l[1]);
    let p971 = zp::cat_path(a0, &i.k[1]);
    let s965 = {
      let mut acc969 = zp::Acc::new();
      for (h967, t968) in zp::groups(&s966) {
        rt.tick();
        let s972 = r72(rt, i, &p971, &t968);
        acc969.add(s972);
      }
      acc969.done()
    };
    let s974 = zp::res(b0, &i.l[2]);
    let p979 = zp::cat_path(a0, &i.k[2]);
    let s973 = {
      let mut acc977 = zp::Acc::new();
      for (h975, t976) in zp::groups(&s974) {
        rt.tick();
        let s980 = r74(rt, i, &p979, &t976);
        acc977.add(s980);
      }
      acc977.done()
    };
    let s981 = zp::union(&s965, &s973);
    let res964 = s981;
    rt.leave();
    rt.keep(k963, &res964);
    res964
}

fn r56(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k982 = rt.key(57);
    k982.path(a0);
    k982.space(rt, b0);
    if let Some(v) = rt.look(&k982) {
        return v;
    }
    rt.enter();
    let s985 = zp::res(b0, &i.l[1]);
    let p990 = zp::cat_path(a0, &i.k[1]);
    let s984 = {
      let mut acc988 = zp::Acc::new();
      for (h986, t987) in zp::groups(&s985) {
        rt.tick();
        let s991 = r75(rt, i, &p990, &t987);
        acc988.add(s991);
      }
      acc988.done()
    };
    let s993 = zp::res(b0, &i.l[2]);
    let p998 = zp::cat_path(a0, &i.k[2]);
    let s992 = {
      let mut acc996 = zp::Acc::new();
      for (h994, t995) in zp::groups(&s993) {
        rt.tick();
        let s999 = r76(rt, i, &p998, &t995);
        acc996.add(s999);
      }
      acc996.done()
    };
    let s1000 = zp::union(&s984, &s992);
    let res983 = s1000;
    rt.leave();
    rt.keep(k982, &res983);
    res983
}

fn r57(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1001 = rt.key(58);
    k1001.path(a0);
    k1001.space(rt, b0);
    if let Some(v) = rt.look(&k1001) {
        return v;
    }
    rt.enter();
    let s1004 = zp::res(b0, &i.l[1]);
    let p1009 = zp::cat_path(a0, &i.k[1]);
    let s1003 = {
      let mut acc1007 = zp::Acc::new();
      for (h1005, t1006) in zp::groups(&s1004) {
        rt.tick();
        let s1010 = r75(rt, i, &p1009, &t1006);
        acc1007.add(s1010);
      }
      acc1007.done()
    };
    let s1012 = zp::res(b0, &i.l[2]);
    let p1017 = zp::cat_path(a0, &i.k[2]);
    let s1011 = {
      let mut acc1015 = zp::Acc::new();
      for (h1013, t1014) in zp::groups(&s1012) {
        rt.tick();
        let s1018 = r77(rt, i, &p1017, &t1014);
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

fn r58(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1020 = rt.key(59);
    k1020.path(a0);
    k1020.path(a1);
    k1020.space(rt, b0);
    if let Some(v) = rt.look(&k1020) {
        return v;
    }
    rt.enter();
    let s1023 = zp::res(b0, &i.l[1]);
    let p1028 = zp::cat_path(a0, &i.k[1]);
    let s1022 = {
      let mut acc1026 = zp::Acc::new();
      for (h1024, t1025) in zp::groups(&s1023) {
        rt.tick();
        let s1029 = r78(rt, i, &p1028, a1, &t1025);
        acc1026.add(s1029);
      }
      acc1026.done()
    };
    let s1031 = zp::res(b0, &i.l[2]);
    let p1036 = zp::cat_path(a0, &i.k[2]);
    let s1030 = {
      let mut acc1034 = zp::Acc::new();
      for (h1032, t1033) in zp::groups(&s1031) {
        rt.tick();
        let s1037 = r79(rt, i, &p1036, a1, &t1033);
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

fn r59(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1039 = rt.key(60);
    k1039.path(a0);
    k1039.path(a1);
    k1039.space(rt, b0);
    if let Some(v) = rt.look(&k1039) {
        return v;
    }
    rt.enter();
    let s1042 = zp::res(b0, &i.l[1]);
    let p1047 = zp::cat_path(a0, &i.k[1]);
    let s1041 = {
      let mut acc1045 = zp::Acc::new();
      for (h1043, t1044) in zp::groups(&s1042) {
        rt.tick();
        let s1048 = r78(rt, i, &p1047, a1, &t1044);
        acc1045.add(s1048);
      }
      acc1045.done()
    };
    let s1050 = zp::res(b0, &i.l[2]);
    let p1055 = zp::cat_path(a0, &i.k[2]);
    let s1049 = {
      let mut acc1053 = zp::Acc::new();
      for (h1051, t1052) in zp::groups(&s1050) {
        rt.tick();
        let s1056 = r80(rt, i, &p1055, a1, &t1052);
        acc1053.add(s1056);
      }
      acc1053.done()
    };
    let s1057 = zp::union(&s1041, &s1049);
    let res1040 = s1057;
    rt.leave();
    rt.keep(k1039, &res1040);
    res1040
}

fn r60(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1058 = rt.key(61);
    k1058.path(a0);
    k1058.path(a1);
    k1058.space(rt, b0);
    if let Some(v) = rt.look(&k1058) {
        return v;
    }
    rt.enter();
    let s1061 = zp::res(b0, &i.l[1]);
    let p1066 = zp::cat_path(a0, &i.k[1]);
    let s1060 = {
      let mut acc1064 = zp::Acc::new();
      for (h1062, t1063) in zp::groups(&s1061) {
        rt.tick();
        let s1067 = r81(rt, i, &p1066, a1, &t1063);
        acc1064.add(s1067);
      }
      acc1064.done()
    };
    let s1069 = zp::res(b0, &i.l[2]);
    let p1074 = zp::cat_path(a0, &i.k[2]);
    let s1068 = {
      let mut acc1072 = zp::Acc::new();
      for (h1070, t1071) in zp::groups(&s1069) {
        rt.tick();
        let s1075 = r82(rt, i, &p1074, a1, &t1071);
        acc1072.add(s1075);
      }
      acc1072.done()
    };
    let s1076 = zp::union(&s1060, &s1068);
    let res1059 = s1076;
    rt.leave();
    rt.keep(k1058, &res1059);
    res1059
}

fn r61(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1077 = rt.key(62);
    k1077.path(a0);
    k1077.path(a1);
    k1077.space(rt, b0);
    if let Some(v) = rt.look(&k1077) {
        return v;
    }
    rt.enter();
    let s1080 = zp::res(b0, &i.l[1]);
    let p1085 = zp::cat_path(a0, &i.k[1]);
    let s1079 = {
      let mut acc1083 = zp::Acc::new();
      for (h1081, t1082) in zp::groups(&s1080) {
        rt.tick();
        let s1086 = r81(rt, i, &p1085, a1, &t1082);
        acc1083.add(s1086);
      }
      acc1083.done()
    };
    let s1088 = zp::res(b0, &i.l[2]);
    let p1093 = zp::cat_path(a0, &i.k[2]);
    let s1087 = {
      let mut acc1091 = zp::Acc::new();
      for (h1089, t1090) in zp::groups(&s1088) {
        rt.tick();
        let s1094 = r62(rt, i, &p1093, a1, &t1090);
        acc1091.add(s1094);
      }
      acc1091.done()
    };
    let s1095 = zp::union(&s1079, &s1087);
    let res1078 = s1095;
    rt.leave();
    rt.keep(k1077, &res1078);
    res1078
}

fn r62(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1096 = rt.key(63);
    k1096.path(a0);
    k1096.path(a1);
    k1096.space(rt, b0);
    if let Some(v) = rt.look(&k1096) {
        return v;
    }
    rt.enter();
    let s1099 = zp::wrap(&i.l[7], &i.k[3]);
    let s1100 = zp::wrap(&i.l[8], &i.k[4]);
    let s1101 = zp::wrap(&i.l[9], &i.k[5]);
    let s1102 = zp::wrap(&i.l[8], &i.k[6]);
    let s1103 = zp::wrap(&i.l[7], &i.k[7]);
    let s1104 = zp::wrap(&i.l[10], &i.k[8]);
    let s1105 = zp::wrap(&i.l[9], &i.k[9]);
    let s1106 = zp::wrap(&i.l[10], &i.k[10]);
    let s1107 = zp::union_all(&[&s1099, &s1100, &s1101, &s1102, &s1103, &s1104, &s1105, &s1106]);
    let s1108 = r83(rt, i, &i.k[0], &s1107);
    let p1109 = zp::cat_path(a1, a0);
    let p1110 = zp::cat_path(&p1109, a1);
    let s1111 = zp::unwrap(&s1108, &p1110);
    let s1112 = zp::res(&s1111, &i.l[1]);
    let p1117 = zp::cat_path(&i.k[0], &i.k[1]);
    let s1098 = {
      let mut acc1115 = zp::Acc::new();
      for (h1113, t1114) in zp::groups(&s1112) {
        rt.tick();
        let s1118 = r84(rt, i, &p1117, &t1114, b0);
        acc1115.add(s1118);
      }
      acc1115.done()
    };
    let s1120 = zp::res(&s1111, &i.l[2]);
    let p1125 = zp::cat_path(&i.k[0], &i.k[2]);
    let s1119 = {
      let mut acc1123 = zp::Acc::new();
      for (h1121, t1122) in zp::groups(&s1120) {
        rt.tick();
        let s1126 = r85(rt, i, &p1125, &t1122, b0);
        acc1123.add(s1126);
      }
      acc1123.done()
    };
    let s1127 = zp::union(&s1098, &s1119);
    let res1097 = s1127;
    rt.leave();
    rt.keep(k1096, &res1097);
    res1097
}

fn r63(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1128 = rt.key(64);
    k1128.path(a0);
    k1128.path(a1);
    k1128.path(a2);
    k1128.path(a3);
    k1128.space(rt, b0);
    if let Some(v) = rt.look(&k1128) {
        return v;
    }
    rt.enter();
    let s1131 = zp::res(b0, &i.l[2]);
    let p1136 = zp::cat_path(a0, &i.k[2]);
    let s1130 = {
      let mut acc1134 = zp::Acc::new();
      for (h1132, t1133) in zp::groups(&s1131) {
        rt.tick();
        let s1137 = r34(rt, i, &p1136, a1, a2, a3, &t1133);
        acc1134.add(s1137);
      }
      acc1134.done()
    };
    let res1129 = s1130;
    rt.leave();
    rt.keep(k1128, &res1129);
    res1129
}

fn r64(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1138 = rt.key(65);
    k1138.space(rt, b0);
    if let Some(v) = rt.look(&k1138) {
        return v;
    }
    rt.enter();
    let s1141 = zp::res(b0, &i.l[1]);
    let s1140 = {
      let mut acc1144 = zp::Acc::new();
      for (h1142, t1143) in zp::groups(&s1141) {
        rt.tick();
        let s1146 = r86(rt, i, &t1143);
        acc1144.add(s1146);
      }
      acc1144.done()
    };
    let s1148 = zp::res(b0, &i.l[2]);
    let s1147 = {
      let mut acc1151 = zp::Acc::new();
      for (h1149, t1150) in zp::groups(&s1148) {
        rt.tick();
        let s1153 = r87(rt, i, &t1150);
        acc1151.add(s1153);
      }
      acc1151.done()
    };
    let s1154 = zp::union(&s1140, &s1147);
    let res1139 = s1154;
    rt.leave();
    rt.keep(k1138, &res1139);
    res1139
}

fn r65(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1155 = rt.key(66);
    k1155.space(rt, b0);
    if let Some(v) = rt.look(&k1155) {
        return v;
    }
    rt.enter();
    let s1158 = zp::res(b0, &i.l[1]);
    let s1157 = {
      let mut acc1161 = zp::Acc::new();
      for (h1159, t1160) in zp::groups(&s1158) {
        rt.tick();
        let s1163 = r86(rt, i, &t1160);
        acc1161.add(s1163);
      }
      acc1161.done()
    };
    let s1165 = zp::res(b0, &i.l[2]);
    let s1164 = zp::tails_union(&s1165);
    let s1166 = zp::union(&s1157, &s1164);
    let res1156 = s1166;
    rt.leave();
    rt.keep(k1155, &res1156);
    res1156
}

fn r66(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1167 = rt.key(67);
    k1167.path(a0);
    k1167.space(rt, b0);
    if let Some(v) = rt.look(&k1167) {
        return v;
    }
    rt.enter();
    let s1170 = zp::res(b0, &i.l[1]);
    let p1175 = zp::cat_path(a0, &i.k[1]);
    let s1169 = {
      let mut acc1173 = zp::Acc::new();
      for (h1171, t1172) in zp::groups(&s1170) {
        rt.tick();
        let s1176 = r88(rt, i, &p1175, &t1172);
        acc1173.add(s1176);
      }
      acc1173.done()
    };
    let s1178 = zp::res(b0, &i.l[2]);
    let p1183 = zp::cat_path(a0, &i.k[2]);
    let s1177 = {
      let mut acc1181 = zp::Acc::new();
      for (h1179, t1180) in zp::groups(&s1178) {
        rt.tick();
        let s1184 = r89(rt, i, &p1183, &t1180);
        acc1181.add(s1184);
      }
      acc1181.done()
    };
    let s1185 = zp::union(&s1169, &s1177);
    let res1168 = s1185;
    rt.leave();
    rt.keep(k1167, &res1168);
    res1168
}

fn r67(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1186 = rt.key(68);
    k1186.path(a0);
    k1186.space(rt, b0);
    if let Some(v) = rt.look(&k1186) {
        return v;
    }
    rt.enter();
    let s1189 = zp::res(b0, &i.l[1]);
    let p1194 = zp::cat_path(a0, &i.k[1]);
    let s1188 = {
      let mut acc1192 = zp::Acc::new();
      for (h1190, t1191) in zp::groups(&s1189) {
        rt.tick();
        let s1195 = r88(rt, i, &p1194, &t1191);
        acc1192.add(s1195);
      }
      acc1192.done()
    };
    let s1197 = zp::res(b0, &i.l[2]);
    let p1202 = zp::cat_path(a0, &i.k[2]);
    let s1196 = {
      let mut acc1200 = zp::Acc::new();
      for (h1198, t1199) in zp::groups(&s1197) {
        rt.tick();
        let s1203 = r68(rt, i, &p1202, &t1199);
        acc1200.add(s1203);
      }
      acc1200.done()
    };
    let s1204 = zp::union(&s1188, &s1196);
    let res1187 = s1204;
    rt.leave();
    rt.keep(k1186, &res1187);
    res1187
}

fn r68(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1205 = rt.key(69);
    k1205.path(a0);
    k1205.space(rt, b0);
    if let Some(v) = rt.look(&k1205) {
        return v;
    }
    rt.enter();
    let s1207 = r90(rt, i, &i.k[0], a0, b0);
    let res1206 = s1207;
    rt.leave();
    rt.keep(k1205, &res1206);
    res1206
}

fn r69(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1208 = rt.key(70);
    k1208.path(a0);
    k1208.space(rt, b0);
    if let Some(v) = rt.look(&k1208) {
        return v;
    }
    rt.enter();
    let s1211 = zp::res(b0, &i.l[1]);
    let p1216 = zp::cat_path(a0, &i.k[1]);
    let s1210 = {
      let mut acc1214 = zp::Acc::new();
      for (h1212, t1213) in zp::groups(&s1211) {
        rt.tick();
        let s1217 = r91(rt, i, &p1216, &t1213);
        acc1214.add(s1217);
      }
      acc1214.done()
    };
    let s1219 = zp::res(b0, &i.l[2]);
    let p1224 = zp::cat_path(a0, &i.k[2]);
    let s1218 = {
      let mut acc1222 = zp::Acc::new();
      for (h1220, t1221) in zp::groups(&s1219) {
        rt.tick();
        let s1225 = r92(rt, i, &p1224, &t1221);
        acc1222.add(s1225);
      }
      acc1222.done()
    };
    let s1226 = zp::union(&s1210, &s1218);
    let res1209 = s1226;
    rt.leave();
    rt.keep(k1208, &res1209);
    res1209
}

fn r70(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1227 = rt.key(71);
    k1227.path(a0);
    k1227.space(rt, b0);
    if let Some(v) = rt.look(&k1227) {
        return v;
    }
    rt.enter();
    let s1230 = zp::res(b0, &i.l[1]);
    let p1235 = zp::cat_path(a0, &i.k[1]);
    let s1229 = {
      let mut acc1233 = zp::Acc::new();
      for (h1231, t1232) in zp::groups(&s1230) {
        rt.tick();
        let s1236 = r91(rt, i, &p1235, &t1232);
        acc1233.add(s1236);
      }
      acc1233.done()
    };
    let s1238 = zp::res(b0, &i.l[2]);
    let p1243 = zp::cat_path(a0, &i.k[2]);
    let s1237 = {
      let mut acc1241 = zp::Acc::new();
      for (h1239, t1240) in zp::groups(&s1238) {
        rt.tick();
        let s1244 = r71(rt, i, &p1243, &t1240);
        acc1241.add(s1244);
      }
      acc1241.done()
    };
    let s1245 = zp::union(&s1229, &s1237);
    let res1228 = s1245;
    rt.leave();
    rt.keep(k1227, &res1228);
    res1228
}

fn r71(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1246 = rt.key(72);
    k1246.path(a0);
    k1246.space(rt, b0);
    if let Some(v) = rt.look(&k1246) {
        return v;
    }
    rt.enter();
    let s1248 = r93(rt, i, &i.k[0], a0, b0);
    let res1247 = s1248;
    rt.leave();
    rt.keep(k1246, &res1247);
    res1247
}

fn r72(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1249 = rt.key(73);
    k1249.path(a0);
    k1249.space(rt, b0);
    if let Some(v) = rt.look(&k1249) {
        return v;
    }
    rt.enter();
    let s1252 = zp::res(b0, &i.l[1]);
    let p1257 = zp::cat_path(a0, &i.k[1]);
    let s1251 = {
      let mut acc1255 = zp::Acc::new();
      for (h1253, t1254) in zp::groups(&s1252) {
        rt.tick();
        let s1258 = r94(rt, i, &p1257, &t1254);
        acc1255.add(s1258);
      }
      acc1255.done()
    };
    let s1260 = zp::res(b0, &i.l[2]);
    let p1265 = zp::cat_path(a0, &i.k[2]);
    let s1259 = {
      let mut acc1263 = zp::Acc::new();
      for (h1261, t1262) in zp::groups(&s1260) {
        rt.tick();
        let s1266 = r95(rt, i, &p1265, &t1262);
        acc1263.add(s1266);
      }
      acc1263.done()
    };
    let s1267 = zp::union(&s1251, &s1259);
    let res1250 = s1267;
    rt.leave();
    rt.keep(k1249, &res1250);
    res1250
}

fn r73(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1268 = rt.key(74);
    k1268.path(a0);
    k1268.space(rt, b0);
    if let Some(v) = rt.look(&k1268) {
        return v;
    }
    rt.enter();
    let s1271 = zp::res(b0, &i.l[1]);
    let p1276 = zp::cat_path(a0, &i.k[1]);
    let s1270 = {
      let mut acc1274 = zp::Acc::new();
      for (h1272, t1273) in zp::groups(&s1271) {
        rt.tick();
        let s1277 = r94(rt, i, &p1276, &t1273);
        acc1274.add(s1277);
      }
      acc1274.done()
    };
    let s1279 = zp::res(b0, &i.l[2]);
    let p1284 = zp::cat_path(a0, &i.k[2]);
    let s1278 = {
      let mut acc1282 = zp::Acc::new();
      for (h1280, t1281) in zp::groups(&s1279) {
        rt.tick();
        let s1285 = r74(rt, i, &p1284, &t1281);
        acc1282.add(s1285);
      }
      acc1282.done()
    };
    let s1286 = zp::union(&s1270, &s1278);
    let res1269 = s1286;
    rt.leave();
    rt.keep(k1268, &res1269);
    res1269
}

fn r74(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1287 = rt.key(75);
    k1287.path(a0);
    k1287.space(rt, b0);
    if let Some(v) = rt.look(&k1287) {
        return v;
    }
    rt.enter();
    let s1289 = r96(rt, i, &i.k[0], a0, b0);
    let res1288 = s1289;
    rt.leave();
    rt.keep(k1287, &res1288);
    res1288
}

fn r75(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1290 = rt.key(76);
    k1290.path(a0);
    k1290.space(rt, b0);
    if let Some(v) = rt.look(&k1290) {
        return v;
    }
    rt.enter();
    let s1293 = zp::res(b0, &i.l[1]);
    let p1298 = zp::cat_path(a0, &i.k[1]);
    let s1292 = {
      let mut acc1296 = zp::Acc::new();
      for (h1294, t1295) in zp::groups(&s1293) {
        rt.tick();
        let s1299 = r97(rt, i, &p1298, &t1295);
        acc1296.add(s1299);
      }
      acc1296.done()
    };
    let s1301 = zp::res(b0, &i.l[2]);
    let p1306 = zp::cat_path(a0, &i.k[2]);
    let s1300 = {
      let mut acc1304 = zp::Acc::new();
      for (h1302, t1303) in zp::groups(&s1301) {
        rt.tick();
        let s1307 = r98(rt, i, &p1306, &t1303);
        acc1304.add(s1307);
      }
      acc1304.done()
    };
    let s1308 = zp::union(&s1292, &s1300);
    let res1291 = s1308;
    rt.leave();
    rt.keep(k1290, &res1291);
    res1291
}

fn r76(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1309 = rt.key(77);
    k1309.path(a0);
    k1309.space(rt, b0);
    if let Some(v) = rt.look(&k1309) {
        return v;
    }
    rt.enter();
    let s1312 = zp::res(b0, &i.l[1]);
    let p1317 = zp::cat_path(a0, &i.k[1]);
    let s1311 = {
      let mut acc1315 = zp::Acc::new();
      for (h1313, t1314) in zp::groups(&s1312) {
        rt.tick();
        let s1318 = r97(rt, i, &p1317, &t1314);
        acc1315.add(s1318);
      }
      acc1315.done()
    };
    let s1320 = zp::res(b0, &i.l[2]);
    let p1325 = zp::cat_path(a0, &i.k[2]);
    let s1319 = {
      let mut acc1323 = zp::Acc::new();
      for (h1321, t1322) in zp::groups(&s1320) {
        rt.tick();
        let s1326 = r77(rt, i, &p1325, &t1322);
        acc1323.add(s1326);
      }
      acc1323.done()
    };
    let s1327 = zp::union(&s1311, &s1319);
    let res1310 = s1327;
    rt.leave();
    rt.keep(k1309, &res1310);
    res1310
}

fn r77(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1328 = rt.key(78);
    k1328.path(a0);
    k1328.space(rt, b0);
    if let Some(v) = rt.look(&k1328) {
        return v;
    }
    rt.enter();
    let s1330 = r99(rt, i, &i.k[0], a0, b0);
    let res1329 = s1330;
    rt.leave();
    rt.keep(k1328, &res1329);
    res1329
}

fn r78(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1331 = rt.key(79);
    k1331.path(a0);
    k1331.path(a1);
    k1331.space(rt, b0);
    if let Some(v) = rt.look(&k1331) {
        return v;
    }
    rt.enter();
    let s1334 = zp::res(b0, &i.l[1]);
    let p1339 = zp::cat_path(a0, &i.k[1]);
    let s1333 = {
      let mut acc1337 = zp::Acc::new();
      for (h1335, t1336) in zp::groups(&s1334) {
        rt.tick();
        let s1340 = r100(rt, i, &p1339, a1, &t1336);
        acc1337.add(s1340);
      }
      acc1337.done()
    };
    let s1342 = zp::res(b0, &i.l[2]);
    let p1347 = zp::cat_path(a0, &i.k[2]);
    let s1341 = {
      let mut acc1345 = zp::Acc::new();
      for (h1343, t1344) in zp::groups(&s1342) {
        rt.tick();
        let s1348 = r101(rt, i, &p1347, a1, &t1344);
        acc1345.add(s1348);
      }
      acc1345.done()
    };
    let s1349 = zp::union(&s1333, &s1341);
    let res1332 = s1349;
    rt.leave();
    rt.keep(k1331, &res1332);
    res1332
}

fn r79(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1350 = rt.key(80);
    k1350.path(a0);
    k1350.path(a1);
    k1350.space(rt, b0);
    if let Some(v) = rt.look(&k1350) {
        return v;
    }
    rt.enter();
    let s1353 = zp::res(b0, &i.l[1]);
    let p1358 = zp::cat_path(a0, &i.k[1]);
    let s1352 = {
      let mut acc1356 = zp::Acc::new();
      for (h1354, t1355) in zp::groups(&s1353) {
        rt.tick();
        let s1359 = r100(rt, i, &p1358, a1, &t1355);
        acc1356.add(s1359);
      }
      acc1356.done()
    };
    let s1361 = zp::res(b0, &i.l[2]);
    let p1366 = zp::cat_path(a0, &i.k[2]);
    let s1360 = {
      let mut acc1364 = zp::Acc::new();
      for (h1362, t1363) in zp::groups(&s1361) {
        rt.tick();
        let s1367 = r80(rt, i, &p1366, a1, &t1363);
        acc1364.add(s1367);
      }
      acc1364.done()
    };
    let s1368 = zp::union(&s1352, &s1360);
    let res1351 = s1368;
    rt.leave();
    rt.keep(k1350, &res1351);
    res1351
}

fn r80(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1369 = rt.key(81);
    k1369.path(a0);
    k1369.path(a1);
    k1369.space(rt, b0);
    if let Some(v) = rt.look(&k1369) {
        return v;
    }
    rt.enter();
    let s1371 = zp::wrap(&i.l[7], &i.k[3]);
    let s1372 = zp::wrap(&i.l[8], &i.k[4]);
    let s1373 = zp::wrap(&i.l[9], &i.k[5]);
    let s1374 = zp::wrap(&i.l[8], &i.k[6]);
    let s1375 = zp::wrap(&i.l[7], &i.k[7]);
    let s1376 = zp::wrap(&i.l[10], &i.k[8]);
    let s1377 = zp::wrap(&i.l[9], &i.k[9]);
    let s1378 = zp::wrap(&i.l[10], &i.k[10]);
    let s1379 = zp::union_all(&[&s1371, &s1372, &s1373, &s1374, &s1375, &s1376, &s1377, &s1378]);
    let s1380 = r83(rt, i, &i.k[0], &s1379);
    let s1381 = zp::unwrap(&s1380, a1);
    let s1382 = r102(rt, i, &i.k[0], a0, &s1381, b0);
    let res1370 = s1382;
    rt.leave();
    rt.keep(k1369, &res1370);
    res1370
}

fn r81(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1383 = rt.key(82);
    k1383.path(a0);
    k1383.path(a1);
    k1383.space(rt, b0);
    if let Some(v) = rt.look(&k1383) {
        return v;
    }
    rt.enter();
    let s1386 = zp::res(b0, &i.l[1]);
    let p1391 = zp::cat_path(a0, &i.k[1]);
    let s1385 = {
      let mut acc1389 = zp::Acc::new();
      for (h1387, t1388) in zp::groups(&s1386) {
        rt.tick();
        let s1392 = r103(rt, i, &p1391, a1, &t1388);
        acc1389.add(s1392);
      }
      acc1389.done()
    };
    let s1394 = zp::res(b0, &i.l[2]);
    let p1399 = zp::cat_path(a0, &i.k[2]);
    let s1393 = {
      let mut acc1397 = zp::Acc::new();
      for (h1395, t1396) in zp::groups(&s1394) {
        rt.tick();
        let s1400 = r104(rt, i, &p1399, a1, &t1396);
        acc1397.add(s1400);
      }
      acc1397.done()
    };
    let s1401 = zp::union(&s1385, &s1393);
    let res1384 = s1401;
    rt.leave();
    rt.keep(k1383, &res1384);
    res1384
}

fn r82(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1402 = rt.key(83);
    k1402.path(a0);
    k1402.path(a1);
    k1402.space(rt, b0);
    if let Some(v) = rt.look(&k1402) {
        return v;
    }
    rt.enter();
    let s1405 = zp::res(b0, &i.l[1]);
    let p1410 = zp::cat_path(a0, &i.k[1]);
    let s1404 = {
      let mut acc1408 = zp::Acc::new();
      for (h1406, t1407) in zp::groups(&s1405) {
        rt.tick();
        let s1411 = r103(rt, i, &p1410, a1, &t1407);
        acc1408.add(s1411);
      }
      acc1408.done()
    };
    let s1413 = zp::res(b0, &i.l[2]);
    let p1418 = zp::cat_path(a0, &i.k[2]);
    let s1412 = {
      let mut acc1416 = zp::Acc::new();
      for (h1414, t1415) in zp::groups(&s1413) {
        rt.tick();
        let s1419 = r62(rt, i, &p1418, a1, &t1415);
        acc1416.add(s1419);
      }
      acc1416.done()
    };
    let s1420 = zp::union(&s1404, &s1412);
    let res1403 = s1420;
    rt.leave();
    rt.keep(k1402, &res1403);
    res1403
}

fn r83(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1421 = rt.key(84);
    k1421.path(a0);
    k1421.space(rt, b0);
    if let Some(v) = rt.look(&k1421) {
        return v;
    }
    rt.enter();
    let s1424 = zp::res(b0, &i.l[1]);
    let p1429 = zp::cat_path(a0, &i.k[1]);
    let s1423 = {
      let mut acc1427 = zp::Acc::new();
      for (h1425, t1426) in zp::groups(&s1424) {
        rt.tick();
        let s1430 = r105(rt, i, &p1429, &t1426);
        acc1427.add(s1430);
      }
      acc1427.done()
    };
    let s1432 = zp::res(b0, &i.l[2]);
    let p1437 = zp::cat_path(a0, &i.k[2]);
    let s1431 = {
      let mut acc1435 = zp::Acc::new();
      for (h1433, t1434) in zp::groups(&s1432) {
        rt.tick();
        let s1438 = r106(rt, i, &p1437, &t1434);
        acc1435.add(s1438);
      }
      acc1435.done()
    };
    let s1439 = zp::union(&s1423, &s1431);
    let res1422 = s1439;
    rt.leave();
    rt.keep(k1421, &res1422);
    res1422
}

fn r84(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1440 = rt.key(85);
    k1440.path(a0);
    k1440.space(rt, b0);
    k1440.space(rt, b1);
    if let Some(v) = rt.look(&k1440) {
        return v;
    }
    rt.enter();
    let s1443 = zp::res(b0, &i.l[1]);
    let p1448 = zp::cat_path(a0, &i.k[1]);
    let s1442 = {
      let mut acc1446 = zp::Acc::new();
      for (h1444, t1445) in zp::groups(&s1443) {
        rt.tick();
        let s1449 = r107(rt, i, &p1448, &t1445, b1);
        acc1446.add(s1449);
      }
      acc1446.done()
    };
    let s1451 = zp::res(b0, &i.l[2]);
    let p1456 = zp::cat_path(a0, &i.k[2]);
    let s1450 = {
      let mut acc1454 = zp::Acc::new();
      for (h1452, t1453) in zp::groups(&s1451) {
        rt.tick();
        let s1457 = r108(rt, i, &p1456, &t1453, b1);
        acc1454.add(s1457);
      }
      acc1454.done()
    };
    let s1458 = zp::union(&s1442, &s1450);
    let res1441 = s1458;
    rt.leave();
    rt.keep(k1440, &res1441);
    res1441
}

fn r85(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1459 = rt.key(86);
    k1459.path(a0);
    k1459.space(rt, b0);
    k1459.space(rt, b1);
    if let Some(v) = rt.look(&k1459) {
        return v;
    }
    rt.enter();
    let s1462 = zp::res(b0, &i.l[1]);
    let p1467 = zp::cat_path(a0, &i.k[1]);
    let s1461 = {
      let mut acc1465 = zp::Acc::new();
      for (h1463, t1464) in zp::groups(&s1462) {
        rt.tick();
        let s1468 = r107(rt, i, &p1467, &t1464, b1);
        acc1465.add(s1468);
      }
      acc1465.done()
    };
    let s1470 = zp::res(b0, &i.l[2]);
    let p1475 = zp::cat_path(a0, &i.k[2]);
    let s1469 = {
      let mut acc1473 = zp::Acc::new();
      for (h1471, t1472) in zp::groups(&s1470) {
        rt.tick();
        let s1476 = r109(rt, i, &p1475, &t1472, b1);
        acc1473.add(s1476);
      }
      acc1473.done()
    };
    let s1477 = zp::union(&s1461, &s1469);
    let res1460 = s1477;
    rt.leave();
    rt.keep(k1459, &res1460);
    res1460
}

fn r86(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1478 = rt.key(87);
    k1478.space(rt, b0);
    if let Some(v) = rt.look(&k1478) {
        return v;
    }
    rt.enter();
    let s1481 = zp::res(b0, &i.l[1]);
    let s1480 = {
      let mut acc1484 = zp::Acc::new();
      for (h1482, t1483) in zp::groups(&s1481) {
        rt.tick();
        let s1486 = r110(rt, i, &t1483);
        acc1484.add(s1486);
      }
      acc1484.done()
    };
    let s1488 = zp::res(b0, &i.l[2]);
    let s1487 = {
      let mut acc1491 = zp::Acc::new();
      for (h1489, t1490) in zp::groups(&s1488) {
        rt.tick();
        let s1493 = r111(rt, i, &t1490);
        acc1491.add(s1493);
      }
      acc1491.done()
    };
    let s1494 = zp::union(&s1480, &s1487);
    let res1479 = s1494;
    rt.leave();
    rt.keep(k1478, &res1479);
    res1479
}

fn r87(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1495 = rt.key(88);
    k1495.space(rt, b0);
    if let Some(v) = rt.look(&k1495) {
        return v;
    }
    rt.enter();
    let s1498 = zp::res(b0, &i.l[1]);
    let s1497 = {
      let mut acc1501 = zp::Acc::new();
      for (h1499, t1500) in zp::groups(&s1498) {
        rt.tick();
        let s1503 = r110(rt, i, &t1500);
        acc1501.add(s1503);
      }
      acc1501.done()
    };
    let s1505 = zp::res(b0, &i.l[2]);
    let s1504 = zp::tails_union(&s1505);
    let s1506 = zp::union(&s1497, &s1504);
    let res1496 = s1506;
    rt.leave();
    rt.keep(k1495, &res1496);
    res1496
}

fn r88(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1507 = rt.key(89);
    k1507.path(a0);
    k1507.space(rt, b0);
    if let Some(v) = rt.look(&k1507) {
        return v;
    }
    rt.enter();
    let s1510 = zp::res(b0, &i.l[1]);
    let p1515 = zp::cat_path(a0, &i.k[1]);
    let s1509 = {
      let mut acc1513 = zp::Acc::new();
      for (h1511, t1512) in zp::groups(&s1510) {
        rt.tick();
        let s1516 = r112(rt, i, &p1515, &t1512);
        acc1513.add(s1516);
      }
      acc1513.done()
    };
    let s1518 = zp::res(b0, &i.l[2]);
    let p1523 = zp::cat_path(a0, &i.k[2]);
    let s1517 = {
      let mut acc1521 = zp::Acc::new();
      for (h1519, t1520) in zp::groups(&s1518) {
        rt.tick();
        let s1524 = r113(rt, i, &p1523, &t1520);
        acc1521.add(s1524);
      }
      acc1521.done()
    };
    let s1525 = zp::union(&s1509, &s1517);
    let res1508 = s1525;
    rt.leave();
    rt.keep(k1507, &res1508);
    res1508
}

fn r89(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1526 = rt.key(90);
    k1526.path(a0);
    k1526.space(rt, b0);
    if let Some(v) = rt.look(&k1526) {
        return v;
    }
    rt.enter();
    let s1529 = zp::res(b0, &i.l[1]);
    let p1534 = zp::cat_path(a0, &i.k[1]);
    let s1528 = {
      let mut acc1532 = zp::Acc::new();
      for (h1530, t1531) in zp::groups(&s1529) {
        rt.tick();
        let s1535 = r112(rt, i, &p1534, &t1531);
        acc1532.add(s1535);
      }
      acc1532.done()
    };
    let s1537 = zp::res(b0, &i.l[2]);
    let p1542 = zp::cat_path(a0, &i.k[2]);
    let s1536 = {
      let mut acc1540 = zp::Acc::new();
      for (h1538, t1539) in zp::groups(&s1537) {
        rt.tick();
        let s1543 = r68(rt, i, &p1542, &t1539);
        acc1540.add(s1543);
      }
      acc1540.done()
    };
    let s1544 = zp::union(&s1528, &s1536);
    let res1527 = s1544;
    rt.leave();
    rt.keep(k1526, &res1527);
    res1527
}

fn r90(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1545 = rt.key(91);
    k1545.path(a0);
    k1545.path(a1);
    k1545.space(rt, b0);
    if let Some(v) = rt.look(&k1545) {
        return v;
    }
    rt.enter();
    let s1548 = zp::res(b0, &i.l[1]);
    let p1553 = zp::cat_path(a0, &i.k[1]);
    let s1547 = {
      let mut acc1551 = zp::Acc::new();
      for (h1549, t1550) in zp::groups(&s1548) {
        rt.tick();
        let s1554 = r114(rt, i, &p1553, a1, &t1550);
        acc1551.add(s1554);
      }
      acc1551.done()
    };
    let s1556 = zp::res(b0, &i.l[2]);
    let p1561 = zp::cat_path(a0, &i.k[2]);
    let s1555 = {
      let mut acc1559 = zp::Acc::new();
      for (h1557, t1558) in zp::groups(&s1556) {
        rt.tick();
        let s1562 = r115(rt, i, &p1561, a1, &t1558);
        acc1559.add(s1562);
      }
      acc1559.done()
    };
    let s1563 = zp::union(&s1547, &s1555);
    let res1546 = s1563;
    rt.leave();
    rt.keep(k1545, &res1546);
    res1546
}

fn r91(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1564 = rt.key(92);
    k1564.path(a0);
    k1564.space(rt, b0);
    if let Some(v) = rt.look(&k1564) {
        return v;
    }
    rt.enter();
    let s1567 = zp::res(b0, &i.l[1]);
    let p1572 = zp::cat_path(a0, &i.k[1]);
    let s1566 = {
      let mut acc1570 = zp::Acc::new();
      for (h1568, t1569) in zp::groups(&s1567) {
        rt.tick();
        let s1573 = r116(rt, i, &p1572, &t1569);
        acc1570.add(s1573);
      }
      acc1570.done()
    };
    let s1575 = zp::res(b0, &i.l[2]);
    let p1580 = zp::cat_path(a0, &i.k[2]);
    let s1574 = {
      let mut acc1578 = zp::Acc::new();
      for (h1576, t1577) in zp::groups(&s1575) {
        rt.tick();
        let s1581 = r117(rt, i, &p1580, &t1577);
        acc1578.add(s1581);
      }
      acc1578.done()
    };
    let s1582 = zp::union(&s1566, &s1574);
    let res1565 = s1582;
    rt.leave();
    rt.keep(k1564, &res1565);
    res1565
}

fn r92(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1583 = rt.key(93);
    k1583.path(a0);
    k1583.space(rt, b0);
    if let Some(v) = rt.look(&k1583) {
        return v;
    }
    rt.enter();
    let s1586 = zp::res(b0, &i.l[1]);
    let p1591 = zp::cat_path(a0, &i.k[1]);
    let s1585 = {
      let mut acc1589 = zp::Acc::new();
      for (h1587, t1588) in zp::groups(&s1586) {
        rt.tick();
        let s1592 = r116(rt, i, &p1591, &t1588);
        acc1589.add(s1592);
      }
      acc1589.done()
    };
    let s1594 = zp::res(b0, &i.l[2]);
    let p1599 = zp::cat_path(a0, &i.k[2]);
    let s1593 = {
      let mut acc1597 = zp::Acc::new();
      for (h1595, t1596) in zp::groups(&s1594) {
        rt.tick();
        let s1600 = r71(rt, i, &p1599, &t1596);
        acc1597.add(s1600);
      }
      acc1597.done()
    };
    let s1601 = zp::union(&s1585, &s1593);
    let res1584 = s1601;
    rt.leave();
    rt.keep(k1583, &res1584);
    res1584
}

fn r93(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1602 = rt.key(94);
    k1602.path(a0);
    k1602.path(a1);
    k1602.space(rt, b0);
    if let Some(v) = rt.look(&k1602) {
        return v;
    }
    rt.enter();
    let s1605 = zp::res(b0, &i.l[1]);
    let p1610 = zp::cat_path(a0, &i.k[1]);
    let s1604 = {
      let mut acc1608 = zp::Acc::new();
      for (h1606, t1607) in zp::groups(&s1605) {
        rt.tick();
        let s1611 = r118(rt, i, &p1610, a1, &t1607);
        acc1608.add(s1611);
      }
      acc1608.done()
    };
    let s1613 = zp::res(b0, &i.l[2]);
    let p1618 = zp::cat_path(a0, &i.k[2]);
    let s1612 = {
      let mut acc1616 = zp::Acc::new();
      for (h1614, t1615) in zp::groups(&s1613) {
        rt.tick();
        let s1619 = r119(rt, i, &p1618, a1, &t1615);
        acc1616.add(s1619);
      }
      acc1616.done()
    };
    let s1620 = zp::union(&s1604, &s1612);
    let res1603 = s1620;
    rt.leave();
    rt.keep(k1602, &res1603);
    res1603
}

fn r94(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1621 = rt.key(95);
    k1621.path(a0);
    k1621.space(rt, b0);
    if let Some(v) = rt.look(&k1621) {
        return v;
    }
    rt.enter();
    let s1624 = zp::res(b0, &i.l[1]);
    let p1629 = zp::cat_path(a0, &i.k[1]);
    let s1623 = {
      let mut acc1627 = zp::Acc::new();
      for (h1625, t1626) in zp::groups(&s1624) {
        rt.tick();
        let s1630 = r120(rt, i, &p1629, &t1626);
        acc1627.add(s1630);
      }
      acc1627.done()
    };
    let s1632 = zp::res(b0, &i.l[2]);
    let p1637 = zp::cat_path(a0, &i.k[2]);
    let s1631 = {
      let mut acc1635 = zp::Acc::new();
      for (h1633, t1634) in zp::groups(&s1632) {
        rt.tick();
        let s1638 = r121(rt, i, &p1637, &t1634);
        acc1635.add(s1638);
      }
      acc1635.done()
    };
    let s1639 = zp::union(&s1623, &s1631);
    let res1622 = s1639;
    rt.leave();
    rt.keep(k1621, &res1622);
    res1622
}

fn r95(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1640 = rt.key(96);
    k1640.path(a0);
    k1640.space(rt, b0);
    if let Some(v) = rt.look(&k1640) {
        return v;
    }
    rt.enter();
    let s1643 = zp::res(b0, &i.l[1]);
    let p1648 = zp::cat_path(a0, &i.k[1]);
    let s1642 = {
      let mut acc1646 = zp::Acc::new();
      for (h1644, t1645) in zp::groups(&s1643) {
        rt.tick();
        let s1649 = r120(rt, i, &p1648, &t1645);
        acc1646.add(s1649);
      }
      acc1646.done()
    };
    let s1651 = zp::res(b0, &i.l[2]);
    let p1656 = zp::cat_path(a0, &i.k[2]);
    let s1650 = {
      let mut acc1654 = zp::Acc::new();
      for (h1652, t1653) in zp::groups(&s1651) {
        rt.tick();
        let s1657 = r74(rt, i, &p1656, &t1653);
        acc1654.add(s1657);
      }
      acc1654.done()
    };
    let s1658 = zp::union(&s1642, &s1650);
    let res1641 = s1658;
    rt.leave();
    rt.keep(k1640, &res1641);
    res1641
}

fn r96(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1659 = rt.key(97);
    k1659.path(a0);
    k1659.path(a1);
    k1659.space(rt, b0);
    if let Some(v) = rt.look(&k1659) {
        return v;
    }
    rt.enter();
    let s1662 = zp::res(b0, &i.l[1]);
    let p1667 = zp::cat_path(a0, &i.k[1]);
    let s1661 = {
      let mut acc1665 = zp::Acc::new();
      for (h1663, t1664) in zp::groups(&s1662) {
        rt.tick();
        let s1668 = r122(rt, i, &p1667, a1, &t1664);
        acc1665.add(s1668);
      }
      acc1665.done()
    };
    let s1670 = zp::res(b0, &i.l[2]);
    let p1675 = zp::cat_path(a0, &i.k[2]);
    let s1669 = {
      let mut acc1673 = zp::Acc::new();
      for (h1671, t1672) in zp::groups(&s1670) {
        rt.tick();
        let s1676 = r123(rt, i, &p1675, a1, &t1672);
        acc1673.add(s1676);
      }
      acc1673.done()
    };
    let s1677 = zp::union(&s1661, &s1669);
    let res1660 = s1677;
    rt.leave();
    rt.keep(k1659, &res1660);
    res1660
}

fn r97(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1678 = rt.key(98);
    k1678.path(a0);
    k1678.space(rt, b0);
    if let Some(v) = rt.look(&k1678) {
        return v;
    }
    rt.enter();
    let s1681 = zp::res(b0, &i.l[1]);
    let p1686 = zp::cat_path(a0, &i.k[1]);
    let s1680 = {
      let mut acc1684 = zp::Acc::new();
      for (h1682, t1683) in zp::groups(&s1681) {
        rt.tick();
        let s1687 = r124(rt, i, &p1686, &t1683);
        acc1684.add(s1687);
      }
      acc1684.done()
    };
    let s1689 = zp::res(b0, &i.l[2]);
    let p1694 = zp::cat_path(a0, &i.k[2]);
    let s1688 = {
      let mut acc1692 = zp::Acc::new();
      for (h1690, t1691) in zp::groups(&s1689) {
        rt.tick();
        let s1695 = r125(rt, i, &p1694, &t1691);
        acc1692.add(s1695);
      }
      acc1692.done()
    };
    let s1696 = zp::union(&s1680, &s1688);
    let res1679 = s1696;
    rt.leave();
    rt.keep(k1678, &res1679);
    res1679
}

fn r98(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1697 = rt.key(99);
    k1697.path(a0);
    k1697.space(rt, b0);
    if let Some(v) = rt.look(&k1697) {
        return v;
    }
    rt.enter();
    let s1700 = zp::res(b0, &i.l[1]);
    let p1705 = zp::cat_path(a0, &i.k[1]);
    let s1699 = {
      let mut acc1703 = zp::Acc::new();
      for (h1701, t1702) in zp::groups(&s1700) {
        rt.tick();
        let s1706 = r124(rt, i, &p1705, &t1702);
        acc1703.add(s1706);
      }
      acc1703.done()
    };
    let s1708 = zp::res(b0, &i.l[2]);
    let p1713 = zp::cat_path(a0, &i.k[2]);
    let s1707 = {
      let mut acc1711 = zp::Acc::new();
      for (h1709, t1710) in zp::groups(&s1708) {
        rt.tick();
        let s1714 = r77(rt, i, &p1713, &t1710);
        acc1711.add(s1714);
      }
      acc1711.done()
    };
    let s1715 = zp::union(&s1699, &s1707);
    let res1698 = s1715;
    rt.leave();
    rt.keep(k1697, &res1698);
    res1698
}

fn r99(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1716 = rt.key(100);
    k1716.path(a0);
    k1716.path(a1);
    k1716.space(rt, b0);
    if let Some(v) = rt.look(&k1716) {
        return v;
    }
    rt.enter();
    let s1719 = zp::res(b0, &i.l[1]);
    let p1724 = zp::cat_path(a0, &i.k[1]);
    let s1718 = {
      let mut acc1722 = zp::Acc::new();
      for (h1720, t1721) in zp::groups(&s1719) {
        rt.tick();
        let s1725 = r126(rt, i, &p1724, a1, &t1721);
        acc1722.add(s1725);
      }
      acc1722.done()
    };
    let s1727 = zp::res(b0, &i.l[2]);
    let p1732 = zp::cat_path(a0, &i.k[2]);
    let s1726 = {
      let mut acc1730 = zp::Acc::new();
      for (h1728, t1729) in zp::groups(&s1727) {
        rt.tick();
        let s1733 = r127(rt, i, &p1732, a1, &t1729);
        acc1730.add(s1733);
      }
      acc1730.done()
    };
    let s1734 = zp::union(&s1718, &s1726);
    let res1717 = s1734;
    rt.leave();
    rt.keep(k1716, &res1717);
    res1717
}

fn r100(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1735 = rt.key(101);
    k1735.path(a0);
    k1735.path(a1);
    k1735.space(rt, b0);
    if let Some(v) = rt.look(&k1735) {
        return v;
    }
    rt.enter();
    let s1738 = zp::res(b0, &i.l[1]);
    let p1743 = zp::cat_path(a0, &i.k[1]);
    let s1737 = {
      let mut acc1741 = zp::Acc::new();
      for (h1739, t1740) in zp::groups(&s1738) {
        rt.tick();
        let s1744 = r128(rt, i, &p1743, a1, &t1740);
        acc1741.add(s1744);
      }
      acc1741.done()
    };
    let s1746 = zp::res(b0, &i.l[2]);
    let p1751 = zp::cat_path(a0, &i.k[2]);
    let s1745 = {
      let mut acc1749 = zp::Acc::new();
      for (h1747, t1748) in zp::groups(&s1746) {
        rt.tick();
        let s1752 = r129(rt, i, &p1751, a1, &t1748);
        acc1749.add(s1752);
      }
      acc1749.done()
    };
    let s1753 = zp::union(&s1737, &s1745);
    let res1736 = s1753;
    rt.leave();
    rt.keep(k1735, &res1736);
    res1736
}

fn r101(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1754 = rt.key(102);
    k1754.path(a0);
    k1754.path(a1);
    k1754.space(rt, b0);
    if let Some(v) = rt.look(&k1754) {
        return v;
    }
    rt.enter();
    let s1757 = zp::res(b0, &i.l[1]);
    let p1762 = zp::cat_path(a0, &i.k[1]);
    let s1756 = {
      let mut acc1760 = zp::Acc::new();
      for (h1758, t1759) in zp::groups(&s1757) {
        rt.tick();
        let s1763 = r128(rt, i, &p1762, a1, &t1759);
        acc1760.add(s1763);
      }
      acc1760.done()
    };
    let s1765 = zp::res(b0, &i.l[2]);
    let p1770 = zp::cat_path(a0, &i.k[2]);
    let s1764 = {
      let mut acc1768 = zp::Acc::new();
      for (h1766, t1767) in zp::groups(&s1765) {
        rt.tick();
        let s1771 = r80(rt, i, &p1770, a1, &t1767);
        acc1768.add(s1771);
      }
      acc1768.done()
    };
    let s1772 = zp::union(&s1756, &s1764);
    let res1755 = s1772;
    rt.leave();
    rt.keep(k1754, &res1755);
    res1755
}

fn r102(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1773 = rt.key(103);
    k1773.path(a0);
    k1773.path(a1);
    k1773.space(rt, b0);
    k1773.space(rt, b1);
    if let Some(v) = rt.look(&k1773) {
        return v;
    }
    rt.enter();
    let s1776 = zp::res(b0, &i.l[1]);
    let p1781 = zp::cat_path(a0, &i.k[1]);
    let s1775 = {
      let mut acc1779 = zp::Acc::new();
      for (h1777, t1778) in zp::groups(&s1776) {
        rt.tick();
        let s1782 = r130(rt, i, &p1781, a1, &t1778, b1);
        acc1779.add(s1782);
      }
      acc1779.done()
    };
    let s1784 = zp::res(b0, &i.l[2]);
    let p1789 = zp::cat_path(a0, &i.k[2]);
    let s1783 = {
      let mut acc1787 = zp::Acc::new();
      for (h1785, t1786) in zp::groups(&s1784) {
        rt.tick();
        let s1790 = r131(rt, i, &p1789, a1, &t1786, b1);
        acc1787.add(s1790);
      }
      acc1787.done()
    };
    let s1791 = zp::union(&s1775, &s1783);
    let res1774 = s1791;
    rt.leave();
    rt.keep(k1773, &res1774);
    res1774
}

fn r103(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1792 = rt.key(104);
    k1792.path(a0);
    k1792.path(a1);
    k1792.space(rt, b0);
    if let Some(v) = rt.look(&k1792) {
        return v;
    }
    rt.enter();
    let s1795 = zp::res(b0, &i.l[2]);
    let p1800 = zp::cat_path(a0, &i.k[2]);
    let s1794 = {
      let mut acc1798 = zp::Acc::new();
      for (h1796, t1797) in zp::groups(&s1795) {
        rt.tick();
        let s1801 = r132(rt, i, &p1800, a1, &t1797);
        acc1798.add(s1801);
      }
      acc1798.done()
    };
    let res1793 = s1794;
    rt.leave();
    rt.keep(k1792, &res1793);
    res1793
}

fn r104(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1802 = rt.key(105);
    k1802.path(a0);
    k1802.path(a1);
    k1802.space(rt, b0);
    if let Some(v) = rt.look(&k1802) {
        return v;
    }
    rt.enter();
    let s1805 = zp::res(b0, &i.l[2]);
    let p1810 = zp::cat_path(a0, &i.k[2]);
    let s1804 = {
      let mut acc1808 = zp::Acc::new();
      for (h1806, t1807) in zp::groups(&s1805) {
        rt.tick();
        let s1811 = r62(rt, i, &p1810, a1, &t1807);
        acc1808.add(s1811);
      }
      acc1808.done()
    };
    let res1803 = s1804;
    rt.leave();
    rt.keep(k1802, &res1803);
    res1803
}

fn r105(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1812 = rt.key(106);
    k1812.path(a0);
    k1812.space(rt, b0);
    if let Some(v) = rt.look(&k1812) {
        return v;
    }
    rt.enter();
    let s1815 = zp::res(b0, &i.l[1]);
    let p1820 = zp::cat_path(a0, &i.k[1]);
    let s1814 = {
      let mut acc1818 = zp::Acc::new();
      for (h1816, t1817) in zp::groups(&s1815) {
        rt.tick();
        let s1821 = r133(rt, i, &p1820, &t1817);
        acc1818.add(s1821);
      }
      acc1818.done()
    };
    let s1823 = zp::res(b0, &i.l[2]);
    let p1828 = zp::cat_path(a0, &i.k[2]);
    let s1822 = {
      let mut acc1826 = zp::Acc::new();
      for (h1824, t1825) in zp::groups(&s1823) {
        rt.tick();
        let s1829 = r134(rt, i, &p1828, &t1825);
        acc1826.add(s1829);
      }
      acc1826.done()
    };
    let s1830 = zp::union(&s1814, &s1822);
    let res1813 = s1830;
    rt.leave();
    rt.keep(k1812, &res1813);
    res1813
}

fn r106(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1831 = rt.key(107);
    k1831.path(a0);
    k1831.space(rt, b0);
    if let Some(v) = rt.look(&k1831) {
        return v;
    }
    rt.enter();
    let s1834 = zp::res(b0, &i.l[1]);
    let p1839 = zp::cat_path(a0, &i.k[1]);
    let s1833 = {
      let mut acc1837 = zp::Acc::new();
      for (h1835, t1836) in zp::groups(&s1834) {
        rt.tick();
        let s1840 = r133(rt, i, &p1839, &t1836);
        acc1837.add(s1840);
      }
      acc1837.done()
    };
    let s1842 = zp::res(b0, &i.l[2]);
    let p1847 = zp::cat_path(a0, &i.k[2]);
    let s1841 = {
      let mut acc1845 = zp::Acc::new();
      for (h1843, t1844) in zp::groups(&s1842) {
        rt.tick();
        let s1848 = r135(rt, i, &p1847, &t1844);
        acc1845.add(s1848);
      }
      acc1845.done()
    };
    let s1849 = zp::union(&s1833, &s1841);
    let res1832 = s1849;
    rt.leave();
    rt.keep(k1831, &res1832);
    res1832
}

fn r107(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1850 = rt.key(108);
    k1850.path(a0);
    k1850.space(rt, b0);
    k1850.space(rt, b1);
    if let Some(v) = rt.look(&k1850) {
        return v;
    }
    rt.enter();
    let s1853 = zp::res(b0, &i.l[1]);
    let p1858 = zp::cat_path(a0, &i.k[1]);
    let s1852 = {
      let mut acc1856 = zp::Acc::new();
      for (h1854, t1855) in zp::groups(&s1853) {
        rt.tick();
        let s1859 = r136(rt, i, &p1858, &t1855, b1);
        acc1856.add(s1859);
      }
      acc1856.done()
    };
    let s1861 = zp::res(b0, &i.l[2]);
    let p1866 = zp::cat_path(a0, &i.k[2]);
    let s1860 = {
      let mut acc1864 = zp::Acc::new();
      for (h1862, t1863) in zp::groups(&s1861) {
        rt.tick();
        let s1867 = r137(rt, i, &p1866, &t1863, b1);
        acc1864.add(s1867);
      }
      acc1864.done()
    };
    let s1868 = zp::union(&s1852, &s1860);
    let res1851 = s1868;
    rt.leave();
    rt.keep(k1850, &res1851);
    res1851
}

fn r108(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1869 = rt.key(109);
    k1869.path(a0);
    k1869.space(rt, b0);
    k1869.space(rt, b1);
    if let Some(v) = rt.look(&k1869) {
        return v;
    }
    rt.enter();
    let s1872 = zp::res(b0, &i.l[1]);
    let p1877 = zp::cat_path(a0, &i.k[1]);
    let s1871 = {
      let mut acc1875 = zp::Acc::new();
      for (h1873, t1874) in zp::groups(&s1872) {
        rt.tick();
        let s1878 = r136(rt, i, &p1877, &t1874, b1);
        acc1875.add(s1878);
      }
      acc1875.done()
    };
    let s1880 = zp::res(b0, &i.l[2]);
    let p1885 = zp::cat_path(a0, &i.k[2]);
    let s1879 = {
      let mut acc1883 = zp::Acc::new();
      for (h1881, t1882) in zp::groups(&s1880) {
        rt.tick();
        let s1886 = r109(rt, i, &p1885, &t1882, b1);
        acc1883.add(s1886);
      }
      acc1883.done()
    };
    let s1887 = zp::union(&s1871, &s1879);
    let res1870 = s1887;
    rt.leave();
    rt.keep(k1869, &res1870);
    res1870
}

fn r109(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1888 = rt.key(110);
    k1888.path(a0);
    k1888.space(rt, b0);
    k1888.space(rt, b1);
    if let Some(v) = rt.look(&k1888) {
        return v;
    }
    rt.enter();
    let s1890 = zp::single(a0);
    let s1891 = zp::inter(&s1890, &i.l[3]);
    let s1892 = zp::unwrap(b1, &i.k[11]);
    let s1893 = zp::unwrap(b1, &i.k[12]);
    let s1894 = zp::cat(&s1892, &s1893);
    let s1895 = zp::unwrap(b1, &i.k[13]);
    let s1896 = zp::cat(&s1894, &s1895);
    let s1897 = zp::cat(&s1891, &s1896);
    let s1898 = zp::inter(&s1890, &i.l[4]);
    let s1899 = zp::unwrap(b1, &i.k[14]);
    let s1900 = zp::cat(&s1899, &s1893);
    let s1901 = zp::cat(&s1900, &s1895);
    let s1902 = zp::cat(&s1898, &s1901);
    let s1903 = zp::inter(&s1890, &i.l[5]);
    let s1904 = zp::cat(&s1899, &s1892);
    let s1905 = zp::cat(&s1904, &s1895);
    let s1906 = zp::cat(&s1903, &s1905);
    let s1907 = zp::inter(&s1890, &i.l[6]);
    let s1908 = zp::cat(&s1904, &s1893);
    let s1909 = zp::cat(&s1907, &s1908);
    let s1910 = zp::union_all(&[&s1897, &s1902, &s1906, &s1909]);
    let res1889 = s1910;
    rt.leave();
    rt.keep(k1888, &res1889);
    res1889
}

fn r110(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1911 = rt.key(111);
    k1911.space(rt, b0);
    if let Some(v) = rt.look(&k1911) {
        return v;
    }
    rt.enter();
    let s1914 = zp::res(b0, &i.l[2]);
    let s1913 = {
      let mut acc1917 = zp::Acc::new();
      for (h1915, t1916) in zp::groups(&s1914) {
        rt.tick();
        let s1919 = r138(rt, i, &t1916);
        acc1917.add(s1919);
      }
      acc1917.done()
    };
    let res1912 = s1913;
    rt.leave();
    rt.keep(k1911, &res1912);
    res1912
}

fn r111(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k1920 = rt.key(112);
    k1920.space(rt, b0);
    if let Some(v) = rt.look(&k1920) {
        return v;
    }
    rt.enter();
    let s1923 = zp::res(b0, &i.l[2]);
    let s1922 = zp::tails_union(&s1923);
    let res1921 = s1922;
    rt.leave();
    rt.keep(k1920, &res1921);
    res1921
}

fn r112(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1924 = rt.key(113);
    k1924.path(a0);
    k1924.space(rt, b0);
    if let Some(v) = rt.look(&k1924) {
        return v;
    }
    rt.enter();
    let s1927 = zp::res(b0, &i.l[2]);
    let p1932 = zp::cat_path(a0, &i.k[2]);
    let s1926 = {
      let mut acc1930 = zp::Acc::new();
      for (h1928, t1929) in zp::groups(&s1927) {
        rt.tick();
        let s1933 = r139(rt, i, &p1932, &t1929);
        acc1930.add(s1933);
      }
      acc1930.done()
    };
    let res1925 = s1926;
    rt.leave();
    rt.keep(k1924, &res1925);
    res1925
}

fn r113(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1934 = rt.key(114);
    k1934.path(a0);
    k1934.space(rt, b0);
    if let Some(v) = rt.look(&k1934) {
        return v;
    }
    rt.enter();
    let s1937 = zp::res(b0, &i.l[2]);
    let p1942 = zp::cat_path(a0, &i.k[2]);
    let s1936 = {
      let mut acc1940 = zp::Acc::new();
      for (h1938, t1939) in zp::groups(&s1937) {
        rt.tick();
        let s1943 = r68(rt, i, &p1942, &t1939);
        acc1940.add(s1943);
      }
      acc1940.done()
    };
    let res1935 = s1936;
    rt.leave();
    rt.keep(k1934, &res1935);
    res1935
}

fn r114(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1944 = rt.key(115);
    k1944.path(a0);
    k1944.path(a1);
    k1944.space(rt, b0);
    if let Some(v) = rt.look(&k1944) {
        return v;
    }
    rt.enter();
    let s1947 = zp::res(b0, &i.l[1]);
    let p1952 = zp::cat_path(a0, &i.k[1]);
    let s1946 = {
      let mut acc1950 = zp::Acc::new();
      for (h1948, t1949) in zp::groups(&s1947) {
        rt.tick();
        let s1953 = r140(rt, i, &p1952, a1, &t1949);
        acc1950.add(s1953);
      }
      acc1950.done()
    };
    let s1955 = zp::res(b0, &i.l[2]);
    let p1960 = zp::cat_path(a0, &i.k[2]);
    let s1954 = {
      let mut acc1958 = zp::Acc::new();
      for (h1956, t1957) in zp::groups(&s1955) {
        rt.tick();
        let s1961 = r141(rt, i, &p1960, a1, &t1957);
        acc1958.add(s1961);
      }
      acc1958.done()
    };
    let s1962 = zp::union(&s1946, &s1954);
    let res1945 = s1962;
    rt.leave();
    rt.keep(k1944, &res1945);
    res1945
}

fn r115(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1963 = rt.key(116);
    k1963.path(a0);
    k1963.path(a1);
    k1963.space(rt, b0);
    if let Some(v) = rt.look(&k1963) {
        return v;
    }
    rt.enter();
    let s1966 = zp::res(b0, &i.l[1]);
    let p1971 = zp::cat_path(a0, &i.k[1]);
    let s1965 = {
      let mut acc1969 = zp::Acc::new();
      for (h1967, t1968) in zp::groups(&s1966) {
        rt.tick();
        let s1972 = r140(rt, i, &p1971, a1, &t1968);
        acc1969.add(s1972);
      }
      acc1969.done()
    };
    let s1974 = zp::res(b0, &i.l[2]);
    let p1979 = zp::cat_path(a0, &i.k[2]);
    let s1973 = {
      let mut acc1977 = zp::Acc::new();
      for (h1975, t1976) in zp::groups(&s1974) {
        rt.tick();
        let s1980 = r142(rt, i, &p1979, a1, &t1976);
        acc1977.add(s1980);
      }
      acc1977.done()
    };
    let s1981 = zp::union(&s1965, &s1973);
    let res1964 = s1981;
    rt.leave();
    rt.keep(k1963, &res1964);
    res1964
}

fn r116(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1982 = rt.key(117);
    k1982.path(a0);
    k1982.space(rt, b0);
    if let Some(v) = rt.look(&k1982) {
        return v;
    }
    rt.enter();
    let s1985 = zp::res(b0, &i.l[2]);
    let p1990 = zp::cat_path(a0, &i.k[2]);
    let s1984 = {
      let mut acc1988 = zp::Acc::new();
      for (h1986, t1987) in zp::groups(&s1985) {
        rt.tick();
        let s1991 = r143(rt, i, &p1990, &t1987);
        acc1988.add(s1991);
      }
      acc1988.done()
    };
    let res1983 = s1984;
    rt.leave();
    rt.keep(k1982, &res1983);
    res1983
}

fn r117(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1992 = rt.key(118);
    k1992.path(a0);
    k1992.space(rt, b0);
    if let Some(v) = rt.look(&k1992) {
        return v;
    }
    rt.enter();
    let s1995 = zp::res(b0, &i.l[2]);
    let p2000 = zp::cat_path(a0, &i.k[2]);
    let s1994 = {
      let mut acc1998 = zp::Acc::new();
      for (h1996, t1997) in zp::groups(&s1995) {
        rt.tick();
        let s2001 = r71(rt, i, &p2000, &t1997);
        acc1998.add(s2001);
      }
      acc1998.done()
    };
    let res1993 = s1994;
    rt.leave();
    rt.keep(k1992, &res1993);
    res1993
}

fn r118(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2002 = rt.key(119);
    k2002.path(a0);
    k2002.path(a1);
    k2002.space(rt, b0);
    if let Some(v) = rt.look(&k2002) {
        return v;
    }
    rt.enter();
    let s2005 = zp::res(b0, &i.l[1]);
    let p2010 = zp::cat_path(a0, &i.k[1]);
    let s2004 = {
      let mut acc2008 = zp::Acc::new();
      for (h2006, t2007) in zp::groups(&s2005) {
        rt.tick();
        let s2011 = r144(rt, i, &p2010, a1, &t2007);
        acc2008.add(s2011);
      }
      acc2008.done()
    };
    let s2013 = zp::res(b0, &i.l[2]);
    let p2018 = zp::cat_path(a0, &i.k[2]);
    let s2012 = {
      let mut acc2016 = zp::Acc::new();
      for (h2014, t2015) in zp::groups(&s2013) {
        rt.tick();
        let s2019 = r145(rt, i, &p2018, a1, &t2015);
        acc2016.add(s2019);
      }
      acc2016.done()
    };
    let s2020 = zp::union(&s2004, &s2012);
    let res2003 = s2020;
    rt.leave();
    rt.keep(k2002, &res2003);
    res2003
}

fn r119(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2021 = rt.key(120);
    k2021.path(a0);
    k2021.path(a1);
    k2021.space(rt, b0);
    if let Some(v) = rt.look(&k2021) {
        return v;
    }
    rt.enter();
    let s2024 = zp::res(b0, &i.l[1]);
    let p2029 = zp::cat_path(a0, &i.k[1]);
    let s2023 = {
      let mut acc2027 = zp::Acc::new();
      for (h2025, t2026) in zp::groups(&s2024) {
        rt.tick();
        let s2030 = r144(rt, i, &p2029, a1, &t2026);
        acc2027.add(s2030);
      }
      acc2027.done()
    };
    let s2032 = zp::res(b0, &i.l[2]);
    let p2037 = zp::cat_path(a0, &i.k[2]);
    let s2031 = {
      let mut acc2035 = zp::Acc::new();
      for (h2033, t2034) in zp::groups(&s2032) {
        rt.tick();
        let s2038 = r146(rt, i, &p2037, a1, &t2034);
        acc2035.add(s2038);
      }
      acc2035.done()
    };
    let s2039 = zp::union(&s2023, &s2031);
    let res2022 = s2039;
    rt.leave();
    rt.keep(k2021, &res2022);
    res2022
}

fn r120(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2040 = rt.key(121);
    k2040.path(a0);
    k2040.space(rt, b0);
    if let Some(v) = rt.look(&k2040) {
        return v;
    }
    rt.enter();
    let s2043 = zp::res(b0, &i.l[2]);
    let p2048 = zp::cat_path(a0, &i.k[2]);
    let s2042 = {
      let mut acc2046 = zp::Acc::new();
      for (h2044, t2045) in zp::groups(&s2043) {
        rt.tick();
        let s2049 = r147(rt, i, &p2048, &t2045);
        acc2046.add(s2049);
      }
      acc2046.done()
    };
    let res2041 = s2042;
    rt.leave();
    rt.keep(k2040, &res2041);
    res2041
}

fn r121(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2050 = rt.key(122);
    k2050.path(a0);
    k2050.space(rt, b0);
    if let Some(v) = rt.look(&k2050) {
        return v;
    }
    rt.enter();
    let s2053 = zp::res(b0, &i.l[2]);
    let p2058 = zp::cat_path(a0, &i.k[2]);
    let s2052 = {
      let mut acc2056 = zp::Acc::new();
      for (h2054, t2055) in zp::groups(&s2053) {
        rt.tick();
        let s2059 = r74(rt, i, &p2058, &t2055);
        acc2056.add(s2059);
      }
      acc2056.done()
    };
    let res2051 = s2052;
    rt.leave();
    rt.keep(k2050, &res2051);
    res2051
}

fn r122(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2060 = rt.key(123);
    k2060.path(a0);
    k2060.path(a1);
    k2060.space(rt, b0);
    if let Some(v) = rt.look(&k2060) {
        return v;
    }
    rt.enter();
    let s2063 = zp::res(b0, &i.l[1]);
    let p2068 = zp::cat_path(a0, &i.k[1]);
    let s2062 = {
      let mut acc2066 = zp::Acc::new();
      for (h2064, t2065) in zp::groups(&s2063) {
        rt.tick();
        let s2069 = r148(rt, i, &p2068, a1, &t2065);
        acc2066.add(s2069);
      }
      acc2066.done()
    };
    let s2071 = zp::res(b0, &i.l[2]);
    let p2076 = zp::cat_path(a0, &i.k[2]);
    let s2070 = {
      let mut acc2074 = zp::Acc::new();
      for (h2072, t2073) in zp::groups(&s2071) {
        rt.tick();
        let s2077 = r149(rt, i, &p2076, a1, &t2073);
        acc2074.add(s2077);
      }
      acc2074.done()
    };
    let s2078 = zp::union(&s2062, &s2070);
    let res2061 = s2078;
    rt.leave();
    rt.keep(k2060, &res2061);
    res2061
}

fn r123(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2079 = rt.key(124);
    k2079.path(a0);
    k2079.path(a1);
    k2079.space(rt, b0);
    if let Some(v) = rt.look(&k2079) {
        return v;
    }
    rt.enter();
    let s2082 = zp::res(b0, &i.l[1]);
    let p2087 = zp::cat_path(a0, &i.k[1]);
    let s2081 = {
      let mut acc2085 = zp::Acc::new();
      for (h2083, t2084) in zp::groups(&s2082) {
        rt.tick();
        let s2088 = r148(rt, i, &p2087, a1, &t2084);
        acc2085.add(s2088);
      }
      acc2085.done()
    };
    let s2090 = zp::res(b0, &i.l[2]);
    let p2095 = zp::cat_path(a0, &i.k[2]);
    let s2089 = {
      let mut acc2093 = zp::Acc::new();
      for (h2091, t2092) in zp::groups(&s2090) {
        rt.tick();
        let s2096 = r150(rt, i, &p2095, a1, &t2092);
        acc2093.add(s2096);
      }
      acc2093.done()
    };
    let s2097 = zp::union(&s2081, &s2089);
    let res2080 = s2097;
    rt.leave();
    rt.keep(k2079, &res2080);
    res2080
}

fn r124(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2098 = rt.key(125);
    k2098.path(a0);
    k2098.space(rt, b0);
    if let Some(v) = rt.look(&k2098) {
        return v;
    }
    rt.enter();
    let s2101 = zp::res(b0, &i.l[2]);
    let p2106 = zp::cat_path(a0, &i.k[2]);
    let s2100 = {
      let mut acc2104 = zp::Acc::new();
      for (h2102, t2103) in zp::groups(&s2101) {
        rt.tick();
        let s2107 = r151(rt, i, &p2106, &t2103);
        acc2104.add(s2107);
      }
      acc2104.done()
    };
    let res2099 = s2100;
    rt.leave();
    rt.keep(k2098, &res2099);
    res2099
}

fn r125(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2108 = rt.key(126);
    k2108.path(a0);
    k2108.space(rt, b0);
    if let Some(v) = rt.look(&k2108) {
        return v;
    }
    rt.enter();
    let s2111 = zp::res(b0, &i.l[2]);
    let p2116 = zp::cat_path(a0, &i.k[2]);
    let s2110 = {
      let mut acc2114 = zp::Acc::new();
      for (h2112, t2113) in zp::groups(&s2111) {
        rt.tick();
        let s2117 = r77(rt, i, &p2116, &t2113);
        acc2114.add(s2117);
      }
      acc2114.done()
    };
    let res2109 = s2110;
    rt.leave();
    rt.keep(k2108, &res2109);
    res2109
}

fn r126(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2118 = rt.key(127);
    k2118.path(a0);
    k2118.path(a1);
    k2118.space(rt, b0);
    if let Some(v) = rt.look(&k2118) {
        return v;
    }
    rt.enter();
    let s2121 = zp::res(b0, &i.l[1]);
    let p2126 = zp::cat_path(a0, &i.k[1]);
    let s2120 = {
      let mut acc2124 = zp::Acc::new();
      for (h2122, t2123) in zp::groups(&s2121) {
        rt.tick();
        let s2127 = r152(rt, i, &p2126, a1, &t2123);
        acc2124.add(s2127);
      }
      acc2124.done()
    };
    let s2129 = zp::res(b0, &i.l[2]);
    let p2134 = zp::cat_path(a0, &i.k[2]);
    let s2128 = {
      let mut acc2132 = zp::Acc::new();
      for (h2130, t2131) in zp::groups(&s2129) {
        rt.tick();
        let s2135 = r153(rt, i, &p2134, a1, &t2131);
        acc2132.add(s2135);
      }
      acc2132.done()
    };
    let s2136 = zp::union(&s2120, &s2128);
    let res2119 = s2136;
    rt.leave();
    rt.keep(k2118, &res2119);
    res2119
}

fn r127(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2137 = rt.key(128);
    k2137.path(a0);
    k2137.path(a1);
    k2137.space(rt, b0);
    if let Some(v) = rt.look(&k2137) {
        return v;
    }
    rt.enter();
    let s2140 = zp::res(b0, &i.l[1]);
    let p2145 = zp::cat_path(a0, &i.k[1]);
    let s2139 = {
      let mut acc2143 = zp::Acc::new();
      for (h2141, t2142) in zp::groups(&s2140) {
        rt.tick();
        let s2146 = r152(rt, i, &p2145, a1, &t2142);
        acc2143.add(s2146);
      }
      acc2143.done()
    };
    let s2148 = zp::res(b0, &i.l[2]);
    let p2153 = zp::cat_path(a0, &i.k[2]);
    let s2147 = {
      let mut acc2151 = zp::Acc::new();
      for (h2149, t2150) in zp::groups(&s2148) {
        rt.tick();
        let s2154 = r154(rt, i, &p2153, a1, &t2150);
        acc2151.add(s2154);
      }
      acc2151.done()
    };
    let s2155 = zp::union(&s2139, &s2147);
    let res2138 = s2155;
    rt.leave();
    rt.keep(k2137, &res2138);
    res2138
}

fn r128(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2156 = rt.key(129);
    k2156.path(a0);
    k2156.path(a1);
    k2156.space(rt, b0);
    if let Some(v) = rt.look(&k2156) {
        return v;
    }
    rt.enter();
    let s2159 = zp::res(b0, &i.l[2]);
    let p2164 = zp::cat_path(a0, &i.k[2]);
    let s2158 = {
      let mut acc2162 = zp::Acc::new();
      for (h2160, t2161) in zp::groups(&s2159) {
        rt.tick();
        let s2165 = r155(rt, i, &p2164, a1, &t2161);
        acc2162.add(s2165);
      }
      acc2162.done()
    };
    let res2157 = s2158;
    rt.leave();
    rt.keep(k2156, &res2157);
    res2157
}

fn r129(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2166 = rt.key(130);
    k2166.path(a0);
    k2166.path(a1);
    k2166.space(rt, b0);
    if let Some(v) = rt.look(&k2166) {
        return v;
    }
    rt.enter();
    let s2169 = zp::res(b0, &i.l[2]);
    let p2174 = zp::cat_path(a0, &i.k[2]);
    let s2168 = {
      let mut acc2172 = zp::Acc::new();
      for (h2170, t2171) in zp::groups(&s2169) {
        rt.tick();
        let s2175 = r80(rt, i, &p2174, a1, &t2171);
        acc2172.add(s2175);
      }
      acc2172.done()
    };
    let res2167 = s2168;
    rt.leave();
    rt.keep(k2166, &res2167);
    res2167
}

fn r130(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2176 = rt.key(131);
    k2176.path(a0);
    k2176.path(a1);
    k2176.space(rt, b0);
    k2176.space(rt, b1);
    if let Some(v) = rt.look(&k2176) {
        return v;
    }
    rt.enter();
    let s2179 = zp::res(b0, &i.l[1]);
    let p2184 = zp::cat_path(a0, &i.k[1]);
    let s2178 = {
      let mut acc2182 = zp::Acc::new();
      for (h2180, t2181) in zp::groups(&s2179) {
        rt.tick();
        let s2185 = r156(rt, i, &p2184, a1, &t2181, b1);
        acc2182.add(s2185);
      }
      acc2182.done()
    };
    let s2187 = zp::res(b0, &i.l[2]);
    let p2192 = zp::cat_path(a0, &i.k[2]);
    let s2186 = {
      let mut acc2190 = zp::Acc::new();
      for (h2188, t2189) in zp::groups(&s2187) {
        rt.tick();
        let s2193 = r157(rt, i, &p2192, a1, &t2189, b1);
        acc2190.add(s2193);
      }
      acc2190.done()
    };
    let s2194 = zp::union(&s2178, &s2186);
    let res2177 = s2194;
    rt.leave();
    rt.keep(k2176, &res2177);
    res2177
}

fn r131(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2195 = rt.key(132);
    k2195.path(a0);
    k2195.path(a1);
    k2195.space(rt, b0);
    k2195.space(rt, b1);
    if let Some(v) = rt.look(&k2195) {
        return v;
    }
    rt.enter();
    let s2198 = zp::res(b0, &i.l[1]);
    let p2203 = zp::cat_path(a0, &i.k[1]);
    let s2197 = {
      let mut acc2201 = zp::Acc::new();
      for (h2199, t2200) in zp::groups(&s2198) {
        rt.tick();
        let s2204 = r156(rt, i, &p2203, a1, &t2200, b1);
        acc2201.add(s2204);
      }
      acc2201.done()
    };
    let s2206 = zp::res(b0, &i.l[2]);
    let p2211 = zp::cat_path(a0, &i.k[2]);
    let s2205 = {
      let mut acc2209 = zp::Acc::new();
      for (h2207, t2208) in zp::groups(&s2206) {
        rt.tick();
        let s2212 = r158(rt, i, &p2211, a1, &t2208, b1);
        acc2209.add(s2212);
      }
      acc2209.done()
    };
    let s2213 = zp::union(&s2197, &s2205);
    let res2196 = s2213;
    rt.leave();
    rt.keep(k2195, &res2196);
    res2196
}

fn r132(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2214 = rt.key(133);
    k2214.path(a0);
    k2214.path(a1);
    k2214.space(rt, b0);
    if let Some(v) = rt.look(&k2214) {
        return v;
    }
    rt.enter();
    let s2217 = zp::res(b0, &i.l[2]);
    let p2222 = zp::cat_path(a0, &i.k[2]);
    let s2216 = {
      let mut acc2220 = zp::Acc::new();
      for (h2218, t2219) in zp::groups(&s2217) {
        rt.tick();
        let s2223 = r62(rt, i, &p2222, a1, &t2219);
        acc2220.add(s2223);
      }
      acc2220.done()
    };
    let res2215 = s2216;
    rt.leave();
    rt.keep(k2214, &res2215);
    res2215
}

fn r133(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2224 = rt.key(134);
    k2224.path(a0);
    k2224.space(rt, b0);
    if let Some(v) = rt.look(&k2224) {
        return v;
    }
    rt.enter();
    let s2227 = zp::res(b0, &i.l[1]);
    let p2232 = zp::cat_path(a0, &i.k[1]);
    let s2226 = {
      let mut acc2230 = zp::Acc::new();
      for (h2228, t2229) in zp::groups(&s2227) {
        rt.tick();
        let s2233 = r159(rt, i, &p2232, &t2229);
        acc2230.add(s2233);
      }
      acc2230.done()
    };
    let s2235 = zp::res(b0, &i.l[2]);
    let p2240 = zp::cat_path(a0, &i.k[2]);
    let s2234 = {
      let mut acc2238 = zp::Acc::new();
      for (h2236, t2237) in zp::groups(&s2235) {
        rt.tick();
        let s2241 = r160(rt, i, &p2240, &t2237);
        acc2238.add(s2241);
      }
      acc2238.done()
    };
    let s2242 = zp::union(&s2226, &s2234);
    let res2225 = s2242;
    rt.leave();
    rt.keep(k2224, &res2225);
    res2225
}

fn r134(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2243 = rt.key(135);
    k2243.path(a0);
    k2243.space(rt, b0);
    if let Some(v) = rt.look(&k2243) {
        return v;
    }
    rt.enter();
    let s2246 = zp::res(b0, &i.l[1]);
    let p2251 = zp::cat_path(a0, &i.k[1]);
    let s2245 = {
      let mut acc2249 = zp::Acc::new();
      for (h2247, t2248) in zp::groups(&s2246) {
        rt.tick();
        let s2252 = r159(rt, i, &p2251, &t2248);
        acc2249.add(s2252);
      }
      acc2249.done()
    };
    let s2254 = zp::res(b0, &i.l[2]);
    let p2259 = zp::cat_path(a0, &i.k[2]);
    let s2253 = {
      let mut acc2257 = zp::Acc::new();
      for (h2255, t2256) in zp::groups(&s2254) {
        rt.tick();
        let s2260 = r135(rt, i, &p2259, &t2256);
        acc2257.add(s2260);
      }
      acc2257.done()
    };
    let s2261 = zp::union(&s2245, &s2253);
    let res2244 = s2261;
    rt.leave();
    rt.keep(k2243, &res2244);
    res2244
}

fn r135(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2262 = rt.key(136);
    k2262.path(a0);
    k2262.space(rt, b0);
    if let Some(v) = rt.look(&k2262) {
        return v;
    }
    rt.enter();
    let s2264 = r161(rt, i, &i.k[0], a0, b0);
    let res2263 = s2264;
    rt.leave();
    rt.keep(k2262, &res2263);
    res2263
}

fn r136(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2265 = rt.key(137);
    k2265.path(a0);
    k2265.space(rt, b0);
    k2265.space(rt, b1);
    if let Some(v) = rt.look(&k2265) {
        return v;
    }
    rt.enter();
    let s2268 = zp::res(b0, &i.l[1]);
    let p2273 = zp::cat_path(a0, &i.k[1]);
    let s2267 = {
      let mut acc2271 = zp::Acc::new();
      for (h2269, t2270) in zp::groups(&s2268) {
        rt.tick();
        let s2274 = r162(rt, i, &p2273, &t2270, b1);
        acc2271.add(s2274);
      }
      acc2271.done()
    };
    let s2276 = zp::res(b0, &i.l[2]);
    let p2281 = zp::cat_path(a0, &i.k[2]);
    let s2275 = {
      let mut acc2279 = zp::Acc::new();
      for (h2277, t2278) in zp::groups(&s2276) {
        rt.tick();
        let s2282 = r163(rt, i, &p2281, &t2278, b1);
        acc2279.add(s2282);
      }
      acc2279.done()
    };
    let s2283 = zp::union(&s2267, &s2275);
    let res2266 = s2283;
    rt.leave();
    rt.keep(k2265, &res2266);
    res2266
}

fn r137(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2284 = rt.key(138);
    k2284.path(a0);
    k2284.space(rt, b0);
    k2284.space(rt, b1);
    if let Some(v) = rt.look(&k2284) {
        return v;
    }
    rt.enter();
    let s2287 = zp::res(b0, &i.l[1]);
    let p2292 = zp::cat_path(a0, &i.k[1]);
    let s2286 = {
      let mut acc2290 = zp::Acc::new();
      for (h2288, t2289) in zp::groups(&s2287) {
        rt.tick();
        let s2293 = r162(rt, i, &p2292, &t2289, b1);
        acc2290.add(s2293);
      }
      acc2290.done()
    };
    let s2295 = zp::res(b0, &i.l[2]);
    let p2300 = zp::cat_path(a0, &i.k[2]);
    let s2294 = {
      let mut acc2298 = zp::Acc::new();
      for (h2296, t2297) in zp::groups(&s2295) {
        rt.tick();
        let s2301 = r109(rt, i, &p2300, &t2297, b1);
        acc2298.add(s2301);
      }
      acc2298.done()
    };
    let s2302 = zp::union(&s2286, &s2294);
    let res2285 = s2302;
    rt.leave();
    rt.keep(k2284, &res2285);
    res2285
}

fn r138(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k2303 = rt.key(139);
    k2303.space(rt, b0);
    if let Some(v) = rt.look(&k2303) {
        return v;
    }
    rt.enter();
    let s2306 = zp::res(b0, &i.l[2]);
    let s2305 = zp::tails_union(&s2306);
    let res2304 = s2305;
    rt.leave();
    rt.keep(k2303, &res2304);
    res2304
}

fn r139(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2307 = rt.key(140);
    k2307.path(a0);
    k2307.space(rt, b0);
    if let Some(v) = rt.look(&k2307) {
        return v;
    }
    rt.enter();
    let s2310 = zp::res(b0, &i.l[2]);
    let p2315 = zp::cat_path(a0, &i.k[2]);
    let s2309 = {
      let mut acc2313 = zp::Acc::new();
      for (h2311, t2312) in zp::groups(&s2310) {
        rt.tick();
        let s2316 = r68(rt, i, &p2315, &t2312);
        acc2313.add(s2316);
      }
      acc2313.done()
    };
    let res2308 = s2309;
    rt.leave();
    rt.keep(k2307, &res2308);
    res2308
}

fn r140(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2317 = rt.key(141);
    k2317.path(a0);
    k2317.path(a1);
    k2317.space(rt, b0);
    if let Some(v) = rt.look(&k2317) {
        return v;
    }
    rt.enter();
    let s2320 = zp::res(b0, &i.l[1]);
    let p2325 = zp::cat_path(a0, &i.k[1]);
    let s2319 = {
      let mut acc2323 = zp::Acc::new();
      for (h2321, t2322) in zp::groups(&s2320) {
        rt.tick();
        let s2326 = r164(rt, i, &p2325, a1, &t2322);
        acc2323.add(s2326);
      }
      acc2323.done()
    };
    let s2328 = zp::res(b0, &i.l[2]);
    let p2333 = zp::cat_path(a0, &i.k[2]);
    let s2327 = {
      let mut acc2331 = zp::Acc::new();
      for (h2329, t2330) in zp::groups(&s2328) {
        rt.tick();
        let s2334 = r165(rt, i, &p2333, a1, &t2330);
        acc2331.add(s2334);
      }
      acc2331.done()
    };
    let s2335 = zp::union(&s2319, &s2327);
    let res2318 = s2335;
    rt.leave();
    rt.keep(k2317, &res2318);
    res2318
}

fn r141(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2336 = rt.key(142);
    k2336.path(a0);
    k2336.path(a1);
    k2336.space(rt, b0);
    if let Some(v) = rt.look(&k2336) {
        return v;
    }
    rt.enter();
    let s2339 = zp::res(b0, &i.l[1]);
    let p2344 = zp::cat_path(a0, &i.k[1]);
    let s2338 = {
      let mut acc2342 = zp::Acc::new();
      for (h2340, t2341) in zp::groups(&s2339) {
        rt.tick();
        let s2345 = r164(rt, i, &p2344, a1, &t2341);
        acc2342.add(s2345);
      }
      acc2342.done()
    };
    let s2347 = zp::res(b0, &i.l[2]);
    let p2352 = zp::cat_path(a0, &i.k[2]);
    let s2346 = {
      let mut acc2350 = zp::Acc::new();
      for (h2348, t2349) in zp::groups(&s2347) {
        rt.tick();
        let s2353 = r142(rt, i, &p2352, a1, &t2349);
        acc2350.add(s2353);
      }
      acc2350.done()
    };
    let s2354 = zp::union(&s2338, &s2346);
    let res2337 = s2354;
    rt.leave();
    rt.keep(k2336, &res2337);
    res2337
}

fn r142(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2355 = rt.key(143);
    k2355.path(a0);
    k2355.path(a1);
    k2355.space(rt, b0);
    if let Some(v) = rt.look(&k2355) {
        return v;
    }
    rt.enter();
    let s2357 = r166(rt, i, &i.k[0], a1, a0, b0);
    let res2356 = s2357;
    rt.leave();
    rt.keep(k2355, &res2356);
    res2356
}

fn r143(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2358 = rt.key(144);
    k2358.path(a0);
    k2358.space(rt, b0);
    if let Some(v) = rt.look(&k2358) {
        return v;
    }
    rt.enter();
    let s2361 = zp::res(b0, &i.l[2]);
    let p2366 = zp::cat_path(a0, &i.k[2]);
    let s2360 = {
      let mut acc2364 = zp::Acc::new();
      for (h2362, t2363) in zp::groups(&s2361) {
        rt.tick();
        let s2367 = r71(rt, i, &p2366, &t2363);
        acc2364.add(s2367);
      }
      acc2364.done()
    };
    let res2359 = s2360;
    rt.leave();
    rt.keep(k2358, &res2359);
    res2359
}

fn r144(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2368 = rt.key(145);
    k2368.path(a0);
    k2368.path(a1);
    k2368.space(rt, b0);
    if let Some(v) = rt.look(&k2368) {
        return v;
    }
    rt.enter();
    let s2371 = zp::res(b0, &i.l[1]);
    let p2376 = zp::cat_path(a0, &i.k[1]);
    let s2370 = {
      let mut acc2374 = zp::Acc::new();
      for (h2372, t2373) in zp::groups(&s2371) {
        rt.tick();
        let s2377 = r167(rt, i, &p2376, a1, &t2373);
        acc2374.add(s2377);
      }
      acc2374.done()
    };
    let s2379 = zp::res(b0, &i.l[2]);
    let p2384 = zp::cat_path(a0, &i.k[2]);
    let s2378 = {
      let mut acc2382 = zp::Acc::new();
      for (h2380, t2381) in zp::groups(&s2379) {
        rt.tick();
        let s2385 = r168(rt, i, &p2384, a1, &t2381);
        acc2382.add(s2385);
      }
      acc2382.done()
    };
    let s2386 = zp::union(&s2370, &s2378);
    let res2369 = s2386;
    rt.leave();
    rt.keep(k2368, &res2369);
    res2369
}

fn r145(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2387 = rt.key(146);
    k2387.path(a0);
    k2387.path(a1);
    k2387.space(rt, b0);
    if let Some(v) = rt.look(&k2387) {
        return v;
    }
    rt.enter();
    let s2390 = zp::res(b0, &i.l[1]);
    let p2395 = zp::cat_path(a0, &i.k[1]);
    let s2389 = {
      let mut acc2393 = zp::Acc::new();
      for (h2391, t2392) in zp::groups(&s2390) {
        rt.tick();
        let s2396 = r167(rt, i, &p2395, a1, &t2392);
        acc2393.add(s2396);
      }
      acc2393.done()
    };
    let s2398 = zp::res(b0, &i.l[2]);
    let p2403 = zp::cat_path(a0, &i.k[2]);
    let s2397 = {
      let mut acc2401 = zp::Acc::new();
      for (h2399, t2400) in zp::groups(&s2398) {
        rt.tick();
        let s2404 = r146(rt, i, &p2403, a1, &t2400);
        acc2401.add(s2404);
      }
      acc2401.done()
    };
    let s2405 = zp::union(&s2389, &s2397);
    let res2388 = s2405;
    rt.leave();
    rt.keep(k2387, &res2388);
    res2388
}

fn r146(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2406 = rt.key(147);
    k2406.path(a0);
    k2406.path(a1);
    k2406.space(rt, b0);
    if let Some(v) = rt.look(&k2406) {
        return v;
    }
    rt.enter();
    let s2408 = r169(rt, i, &i.k[0], a1, a0, b0);
    let res2407 = s2408;
    rt.leave();
    rt.keep(k2406, &res2407);
    res2407
}

fn r147(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2409 = rt.key(148);
    k2409.path(a0);
    k2409.space(rt, b0);
    if let Some(v) = rt.look(&k2409) {
        return v;
    }
    rt.enter();
    let s2412 = zp::res(b0, &i.l[2]);
    let p2417 = zp::cat_path(a0, &i.k[2]);
    let s2411 = {
      let mut acc2415 = zp::Acc::new();
      for (h2413, t2414) in zp::groups(&s2412) {
        rt.tick();
        let s2418 = r74(rt, i, &p2417, &t2414);
        acc2415.add(s2418);
      }
      acc2415.done()
    };
    let res2410 = s2411;
    rt.leave();
    rt.keep(k2409, &res2410);
    res2410
}

fn r148(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2419 = rt.key(149);
    k2419.path(a0);
    k2419.path(a1);
    k2419.space(rt, b0);
    if let Some(v) = rt.look(&k2419) {
        return v;
    }
    rt.enter();
    let s2422 = zp::res(b0, &i.l[1]);
    let p2427 = zp::cat_path(a0, &i.k[1]);
    let s2421 = {
      let mut acc2425 = zp::Acc::new();
      for (h2423, t2424) in zp::groups(&s2422) {
        rt.tick();
        let s2428 = r170(rt, i, &p2427, a1, &t2424);
        acc2425.add(s2428);
      }
      acc2425.done()
    };
    let s2430 = zp::res(b0, &i.l[2]);
    let p2435 = zp::cat_path(a0, &i.k[2]);
    let s2429 = {
      let mut acc2433 = zp::Acc::new();
      for (h2431, t2432) in zp::groups(&s2430) {
        rt.tick();
        let s2436 = r171(rt, i, &p2435, a1, &t2432);
        acc2433.add(s2436);
      }
      acc2433.done()
    };
    let s2437 = zp::union(&s2421, &s2429);
    let res2420 = s2437;
    rt.leave();
    rt.keep(k2419, &res2420);
    res2420
}

fn r149(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2438 = rt.key(150);
    k2438.path(a0);
    k2438.path(a1);
    k2438.space(rt, b0);
    if let Some(v) = rt.look(&k2438) {
        return v;
    }
    rt.enter();
    let s2441 = zp::res(b0, &i.l[1]);
    let p2446 = zp::cat_path(a0, &i.k[1]);
    let s2440 = {
      let mut acc2444 = zp::Acc::new();
      for (h2442, t2443) in zp::groups(&s2441) {
        rt.tick();
        let s2447 = r170(rt, i, &p2446, a1, &t2443);
        acc2444.add(s2447);
      }
      acc2444.done()
    };
    let s2449 = zp::res(b0, &i.l[2]);
    let p2454 = zp::cat_path(a0, &i.k[2]);
    let s2448 = {
      let mut acc2452 = zp::Acc::new();
      for (h2450, t2451) in zp::groups(&s2449) {
        rt.tick();
        let s2455 = r150(rt, i, &p2454, a1, &t2451);
        acc2452.add(s2455);
      }
      acc2452.done()
    };
    let s2456 = zp::union(&s2440, &s2448);
    let res2439 = s2456;
    rt.leave();
    rt.keep(k2438, &res2439);
    res2439
}

fn r150(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2457 = rt.key(151);
    k2457.path(a0);
    k2457.path(a1);
    k2457.space(rt, b0);
    if let Some(v) = rt.look(&k2457) {
        return v;
    }
    rt.enter();
    let s2459 = r172(rt, i, &i.k[0], a1, a0, b0);
    let res2458 = s2459;
    rt.leave();
    rt.keep(k2457, &res2458);
    res2458
}

fn r151(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2460 = rt.key(152);
    k2460.path(a0);
    k2460.space(rt, b0);
    if let Some(v) = rt.look(&k2460) {
        return v;
    }
    rt.enter();
    let s2463 = zp::res(b0, &i.l[2]);
    let p2468 = zp::cat_path(a0, &i.k[2]);
    let s2462 = {
      let mut acc2466 = zp::Acc::new();
      for (h2464, t2465) in zp::groups(&s2463) {
        rt.tick();
        let s2469 = r77(rt, i, &p2468, &t2465);
        acc2466.add(s2469);
      }
      acc2466.done()
    };
    let res2461 = s2462;
    rt.leave();
    rt.keep(k2460, &res2461);
    res2461
}

fn r152(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2470 = rt.key(153);
    k2470.path(a0);
    k2470.path(a1);
    k2470.space(rt, b0);
    if let Some(v) = rt.look(&k2470) {
        return v;
    }
    rt.enter();
    let s2473 = zp::res(b0, &i.l[1]);
    let p2478 = zp::cat_path(a0, &i.k[1]);
    let s2472 = {
      let mut acc2476 = zp::Acc::new();
      for (h2474, t2475) in zp::groups(&s2473) {
        rt.tick();
        let s2479 = r173(rt, i, &p2478, a1, &t2475);
        acc2476.add(s2479);
      }
      acc2476.done()
    };
    let s2481 = zp::res(b0, &i.l[2]);
    let p2486 = zp::cat_path(a0, &i.k[2]);
    let s2480 = {
      let mut acc2484 = zp::Acc::new();
      for (h2482, t2483) in zp::groups(&s2481) {
        rt.tick();
        let s2487 = r174(rt, i, &p2486, a1, &t2483);
        acc2484.add(s2487);
      }
      acc2484.done()
    };
    let s2488 = zp::union(&s2472, &s2480);
    let res2471 = s2488;
    rt.leave();
    rt.keep(k2470, &res2471);
    res2471
}

fn r153(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2489 = rt.key(154);
    k2489.path(a0);
    k2489.path(a1);
    k2489.space(rt, b0);
    if let Some(v) = rt.look(&k2489) {
        return v;
    }
    rt.enter();
    let s2492 = zp::res(b0, &i.l[1]);
    let p2497 = zp::cat_path(a0, &i.k[1]);
    let s2491 = {
      let mut acc2495 = zp::Acc::new();
      for (h2493, t2494) in zp::groups(&s2492) {
        rt.tick();
        let s2498 = r173(rt, i, &p2497, a1, &t2494);
        acc2495.add(s2498);
      }
      acc2495.done()
    };
    let s2500 = zp::res(b0, &i.l[2]);
    let p2505 = zp::cat_path(a0, &i.k[2]);
    let s2499 = {
      let mut acc2503 = zp::Acc::new();
      for (h2501, t2502) in zp::groups(&s2500) {
        rt.tick();
        let s2506 = r154(rt, i, &p2505, a1, &t2502);
        acc2503.add(s2506);
      }
      acc2503.done()
    };
    let s2507 = zp::union(&s2491, &s2499);
    let res2490 = s2507;
    rt.leave();
    rt.keep(k2489, &res2490);
    res2490
}

fn r154(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2508 = rt.key(155);
    k2508.path(a0);
    k2508.path(a1);
    k2508.space(rt, b0);
    if let Some(v) = rt.look(&k2508) {
        return v;
    }
    rt.enter();
    let s2510 = r175(rt, i, &i.k[0], a0, a1, b0);
    let res2509 = s2510;
    rt.leave();
    rt.keep(k2508, &res2509);
    res2509
}

fn r155(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2511 = rt.key(156);
    k2511.path(a0);
    k2511.path(a1);
    k2511.space(rt, b0);
    if let Some(v) = rt.look(&k2511) {
        return v;
    }
    rt.enter();
    let s2514 = zp::res(b0, &i.l[2]);
    let p2519 = zp::cat_path(a0, &i.k[2]);
    let s2513 = {
      let mut acc2517 = zp::Acc::new();
      for (h2515, t2516) in zp::groups(&s2514) {
        rt.tick();
        let s2520 = r80(rt, i, &p2519, a1, &t2516);
        acc2517.add(s2520);
      }
      acc2517.done()
    };
    let res2512 = s2513;
    rt.leave();
    rt.keep(k2511, &res2512);
    res2512
}

fn r156(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2521 = rt.key(157);
    k2521.path(a0);
    k2521.path(a1);
    k2521.space(rt, b0);
    k2521.space(rt, b1);
    if let Some(v) = rt.look(&k2521) {
        return v;
    }
    rt.enter();
    let s2524 = zp::res(b0, &i.l[1]);
    let p2529 = zp::cat_path(a0, &i.k[1]);
    let s2523 = {
      let mut acc2527 = zp::Acc::new();
      for (h2525, t2526) in zp::groups(&s2524) {
        rt.tick();
        let s2530 = r176(rt, i, &p2529, a1, &t2526, b1);
        acc2527.add(s2530);
      }
      acc2527.done()
    };
    let s2532 = zp::res(b0, &i.l[2]);
    let p2537 = zp::cat_path(a0, &i.k[2]);
    let s2531 = {
      let mut acc2535 = zp::Acc::new();
      for (h2533, t2534) in zp::groups(&s2532) {
        rt.tick();
        let s2538 = r177(rt, i, &p2537, a1, &t2534, b1);
        acc2535.add(s2538);
      }
      acc2535.done()
    };
    let s2539 = zp::union(&s2523, &s2531);
    let res2522 = s2539;
    rt.leave();
    rt.keep(k2521, &res2522);
    res2522
}

fn r157(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2540 = rt.key(158);
    k2540.path(a0);
    k2540.path(a1);
    k2540.space(rt, b0);
    k2540.space(rt, b1);
    if let Some(v) = rt.look(&k2540) {
        return v;
    }
    rt.enter();
    let s2543 = zp::res(b0, &i.l[1]);
    let p2548 = zp::cat_path(a0, &i.k[1]);
    let s2542 = {
      let mut acc2546 = zp::Acc::new();
      for (h2544, t2545) in zp::groups(&s2543) {
        rt.tick();
        let s2549 = r176(rt, i, &p2548, a1, &t2545, b1);
        acc2546.add(s2549);
      }
      acc2546.done()
    };
    let s2551 = zp::res(b0, &i.l[2]);
    let p2556 = zp::cat_path(a0, &i.k[2]);
    let s2550 = {
      let mut acc2554 = zp::Acc::new();
      for (h2552, t2553) in zp::groups(&s2551) {
        rt.tick();
        let s2557 = r158(rt, i, &p2556, a1, &t2553, b1);
        acc2554.add(s2557);
      }
      acc2554.done()
    };
    let s2558 = zp::union(&s2542, &s2550);
    let res2541 = s2558;
    rt.leave();
    rt.keep(k2540, &res2541);
    res2541
}

fn r158(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let s2561 = zp::unwrap(b0, a1);
    let s2562 = zp::wrap(&s2561, a0);
    let s2563 = zp::cat(&s2562, b1);
    let res2560 = s2563;
    res2560
}

fn r159(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2564 = rt.key(159);
    k2564.path(a0);
    k2564.space(rt, b0);
    if let Some(v) = rt.look(&k2564) {
        return v;
    }
    rt.enter();
    let s2567 = zp::res(b0, &i.l[1]);
    let p2572 = zp::cat_path(a0, &i.k[1]);
    let s2566 = {
      let mut acc2570 = zp::Acc::new();
      for (h2568, t2569) in zp::groups(&s2567) {
        rt.tick();
        let s2573 = r178(rt, i, &p2572, &t2569);
        acc2570.add(s2573);
      }
      acc2570.done()
    };
    let s2575 = zp::res(b0, &i.l[2]);
    let p2580 = zp::cat_path(a0, &i.k[2]);
    let s2574 = {
      let mut acc2578 = zp::Acc::new();
      for (h2576, t2577) in zp::groups(&s2575) {
        rt.tick();
        let s2581 = r179(rt, i, &p2580, &t2577);
        acc2578.add(s2581);
      }
      acc2578.done()
    };
    let s2582 = zp::union(&s2566, &s2574);
    let res2565 = s2582;
    rt.leave();
    rt.keep(k2564, &res2565);
    res2565
}

fn r160(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2583 = rt.key(160);
    k2583.path(a0);
    k2583.space(rt, b0);
    if let Some(v) = rt.look(&k2583) {
        return v;
    }
    rt.enter();
    let s2586 = zp::res(b0, &i.l[1]);
    let p2591 = zp::cat_path(a0, &i.k[1]);
    let s2585 = {
      let mut acc2589 = zp::Acc::new();
      for (h2587, t2588) in zp::groups(&s2586) {
        rt.tick();
        let s2592 = r178(rt, i, &p2591, &t2588);
        acc2589.add(s2592);
      }
      acc2589.done()
    };
    let s2594 = zp::res(b0, &i.l[2]);
    let p2599 = zp::cat_path(a0, &i.k[2]);
    let s2593 = {
      let mut acc2597 = zp::Acc::new();
      for (h2595, t2596) in zp::groups(&s2594) {
        rt.tick();
        let s2600 = r135(rt, i, &p2599, &t2596);
        acc2597.add(s2600);
      }
      acc2597.done()
    };
    let s2601 = zp::union(&s2585, &s2593);
    let res2584 = s2601;
    rt.leave();
    rt.keep(k2583, &res2584);
    res2584
}

fn r161(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2602 = rt.key(161);
    k2602.path(a0);
    k2602.path(a1);
    k2602.space(rt, b0);
    if let Some(v) = rt.look(&k2602) {
        return v;
    }
    rt.enter();
    let s2605 = zp::res(b0, &i.l[1]);
    let p2610 = zp::cat_path(a0, &i.k[1]);
    let s2604 = {
      let mut acc2608 = zp::Acc::new();
      for (h2606, t2607) in zp::groups(&s2605) {
        rt.tick();
        let s2611 = r180(rt, i, &p2610, a1, &t2607);
        acc2608.add(s2611);
      }
      acc2608.done()
    };
    let s2613 = zp::res(b0, &i.l[2]);
    let p2618 = zp::cat_path(a0, &i.k[2]);
    let s2612 = {
      let mut acc2616 = zp::Acc::new();
      for (h2614, t2615) in zp::groups(&s2613) {
        rt.tick();
        let s2619 = r181(rt, i, &p2618, a1, &t2615);
        acc2616.add(s2619);
      }
      acc2616.done()
    };
    let s2620 = zp::union(&s2604, &s2612);
    let res2603 = s2620;
    rt.leave();
    rt.keep(k2602, &res2603);
    res2603
}

fn r162(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2621 = rt.key(162);
    k2621.path(a0);
    k2621.space(rt, b0);
    k2621.space(rt, b1);
    if let Some(v) = rt.look(&k2621) {
        return v;
    }
    rt.enter();
    let s2624 = zp::res(b0, &i.l[2]);
    let p2629 = zp::cat_path(a0, &i.k[2]);
    let s2623 = {
      let mut acc2627 = zp::Acc::new();
      for (h2625, t2626) in zp::groups(&s2624) {
        rt.tick();
        let s2630 = r182(rt, i, &p2629, &t2626, b1);
        acc2627.add(s2630);
      }
      acc2627.done()
    };
    let res2622 = s2623;
    rt.leave();
    rt.keep(k2621, &res2622);
    res2622
}

fn r163(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2631 = rt.key(163);
    k2631.path(a0);
    k2631.space(rt, b0);
    k2631.space(rt, b1);
    if let Some(v) = rt.look(&k2631) {
        return v;
    }
    rt.enter();
    let s2634 = zp::res(b0, &i.l[2]);
    let p2639 = zp::cat_path(a0, &i.k[2]);
    let s2633 = {
      let mut acc2637 = zp::Acc::new();
      for (h2635, t2636) in zp::groups(&s2634) {
        rt.tick();
        let s2640 = r109(rt, i, &p2639, &t2636, b1);
        acc2637.add(s2640);
      }
      acc2637.done()
    };
    let res2632 = s2633;
    rt.leave();
    rt.keep(k2631, &res2632);
    res2632
}

fn r164(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2641 = rt.key(164);
    k2641.path(a0);
    k2641.path(a1);
    k2641.space(rt, b0);
    if let Some(v) = rt.look(&k2641) {
        return v;
    }
    rt.enter();
    let s2644 = zp::res(b0, &i.l[1]);
    let p2649 = zp::cat_path(a0, &i.k[1]);
    let s2643 = {
      let mut acc2647 = zp::Acc::new();
      for (h2645, t2646) in zp::groups(&s2644) {
        rt.tick();
        let s2650 = r183(rt, i, &p2649, a1, &t2646);
        acc2647.add(s2650);
      }
      acc2647.done()
    };
    let s2652 = zp::res(b0, &i.l[2]);
    let p2657 = zp::cat_path(a0, &i.k[2]);
    let s2651 = {
      let mut acc2655 = zp::Acc::new();
      for (h2653, t2654) in zp::groups(&s2652) {
        rt.tick();
        let s2658 = r184(rt, i, &p2657, a1, &t2654);
        acc2655.add(s2658);
      }
      acc2655.done()
    };
    let s2659 = zp::union(&s2643, &s2651);
    let res2642 = s2659;
    rt.leave();
    rt.keep(k2641, &res2642);
    res2642
}

fn r165(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2660 = rt.key(165);
    k2660.path(a0);
    k2660.path(a1);
    k2660.space(rt, b0);
    if let Some(v) = rt.look(&k2660) {
        return v;
    }
    rt.enter();
    let s2663 = zp::res(b0, &i.l[1]);
    let p2668 = zp::cat_path(a0, &i.k[1]);
    let s2662 = {
      let mut acc2666 = zp::Acc::new();
      for (h2664, t2665) in zp::groups(&s2663) {
        rt.tick();
        let s2669 = r183(rt, i, &p2668, a1, &t2665);
        acc2666.add(s2669);
      }
      acc2666.done()
    };
    let s2671 = zp::res(b0, &i.l[2]);
    let p2676 = zp::cat_path(a0, &i.k[2]);
    let s2670 = {
      let mut acc2674 = zp::Acc::new();
      for (h2672, t2673) in zp::groups(&s2671) {
        rt.tick();
        let s2677 = r142(rt, i, &p2676, a1, &t2673);
        acc2674.add(s2677);
      }
      acc2674.done()
    };
    let s2678 = zp::union(&s2662, &s2670);
    let res2661 = s2678;
    rt.leave();
    rt.keep(k2660, &res2661);
    res2661
}

fn r166(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2679 = rt.key(166);
    k2679.path(a0);
    k2679.path(a1);
    k2679.path(a2);
    k2679.space(rt, b0);
    if let Some(v) = rt.look(&k2679) {
        return v;
    }
    rt.enter();
    let s2682 = zp::res(b0, &i.l[1]);
    let p2687 = zp::cat_path(a0, &i.k[1]);
    let s2681 = {
      let mut acc2685 = zp::Acc::new();
      for (h2683, t2684) in zp::groups(&s2682) {
        rt.tick();
        let s2688 = r185(rt, i, &p2687, a1, a2, &t2684);
        acc2685.add(s2688);
      }
      acc2685.done()
    };
    let s2690 = zp::res(b0, &i.l[2]);
    let p2695 = zp::cat_path(a0, &i.k[2]);
    let s2689 = {
      let mut acc2693 = zp::Acc::new();
      for (h2691, t2692) in zp::groups(&s2690) {
        rt.tick();
        let s2696 = r186(rt, i, &p2695, a1, a2, &t2692);
        acc2693.add(s2696);
      }
      acc2693.done()
    };
    let s2697 = zp::union(&s2681, &s2689);
    let res2680 = s2697;
    rt.leave();
    rt.keep(k2679, &res2680);
    res2680
}

fn r167(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2698 = rt.key(167);
    k2698.path(a0);
    k2698.path(a1);
    k2698.space(rt, b0);
    if let Some(v) = rt.look(&k2698) {
        return v;
    }
    rt.enter();
    let s2701 = zp::res(b0, &i.l[1]);
    let p2706 = zp::cat_path(a0, &i.k[1]);
    let s2700 = {
      let mut acc2704 = zp::Acc::new();
      for (h2702, t2703) in zp::groups(&s2701) {
        rt.tick();
        let s2707 = r187(rt, i, &p2706, a1, &t2703);
        acc2704.add(s2707);
      }
      acc2704.done()
    };
    let s2709 = zp::res(b0, &i.l[2]);
    let p2714 = zp::cat_path(a0, &i.k[2]);
    let s2708 = {
      let mut acc2712 = zp::Acc::new();
      for (h2710, t2711) in zp::groups(&s2709) {
        rt.tick();
        let s2715 = r188(rt, i, &p2714, a1, &t2711);
        acc2712.add(s2715);
      }
      acc2712.done()
    };
    let s2716 = zp::union(&s2700, &s2708);
    let res2699 = s2716;
    rt.leave();
    rt.keep(k2698, &res2699);
    res2699
}

fn r168(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2717 = rt.key(168);
    k2717.path(a0);
    k2717.path(a1);
    k2717.space(rt, b0);
    if let Some(v) = rt.look(&k2717) {
        return v;
    }
    rt.enter();
    let s2720 = zp::res(b0, &i.l[1]);
    let p2725 = zp::cat_path(a0, &i.k[1]);
    let s2719 = {
      let mut acc2723 = zp::Acc::new();
      for (h2721, t2722) in zp::groups(&s2720) {
        rt.tick();
        let s2726 = r187(rt, i, &p2725, a1, &t2722);
        acc2723.add(s2726);
      }
      acc2723.done()
    };
    let s2728 = zp::res(b0, &i.l[2]);
    let p2733 = zp::cat_path(a0, &i.k[2]);
    let s2727 = {
      let mut acc2731 = zp::Acc::new();
      for (h2729, t2730) in zp::groups(&s2728) {
        rt.tick();
        let s2734 = r146(rt, i, &p2733, a1, &t2730);
        acc2731.add(s2734);
      }
      acc2731.done()
    };
    let s2735 = zp::union(&s2719, &s2727);
    let res2718 = s2735;
    rt.leave();
    rt.keep(k2717, &res2718);
    res2718
}

fn r169(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2736 = rt.key(169);
    k2736.path(a0);
    k2736.path(a1);
    k2736.path(a2);
    k2736.space(rt, b0);
    if let Some(v) = rt.look(&k2736) {
        return v;
    }
    rt.enter();
    let s2739 = zp::res(b0, &i.l[1]);
    let p2744 = zp::cat_path(a0, &i.k[1]);
    let s2738 = {
      let mut acc2742 = zp::Acc::new();
      for (h2740, t2741) in zp::groups(&s2739) {
        rt.tick();
        let s2745 = r189(rt, i, &p2744, a1, a2, &t2741);
        acc2742.add(s2745);
      }
      acc2742.done()
    };
    let s2747 = zp::res(b0, &i.l[2]);
    let p2752 = zp::cat_path(a0, &i.k[2]);
    let s2746 = {
      let mut acc2750 = zp::Acc::new();
      for (h2748, t2749) in zp::groups(&s2747) {
        rt.tick();
        let s2753 = r190(rt, i, &p2752, a1, a2, &t2749);
        acc2750.add(s2753);
      }
      acc2750.done()
    };
    let s2754 = zp::union(&s2738, &s2746);
    let res2737 = s2754;
    rt.leave();
    rt.keep(k2736, &res2737);
    res2737
}

fn r170(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2755 = rt.key(170);
    k2755.path(a0);
    k2755.path(a1);
    k2755.space(rt, b0);
    if let Some(v) = rt.look(&k2755) {
        return v;
    }
    rt.enter();
    let s2758 = zp::res(b0, &i.l[1]);
    let p2763 = zp::cat_path(a0, &i.k[1]);
    let s2757 = {
      let mut acc2761 = zp::Acc::new();
      for (h2759, t2760) in zp::groups(&s2758) {
        rt.tick();
        let s2764 = r191(rt, i, &p2763, a1, &t2760);
        acc2761.add(s2764);
      }
      acc2761.done()
    };
    let s2766 = zp::res(b0, &i.l[2]);
    let p2771 = zp::cat_path(a0, &i.k[2]);
    let s2765 = {
      let mut acc2769 = zp::Acc::new();
      for (h2767, t2768) in zp::groups(&s2766) {
        rt.tick();
        let s2772 = r192(rt, i, &p2771, a1, &t2768);
        acc2769.add(s2772);
      }
      acc2769.done()
    };
    let s2773 = zp::union(&s2757, &s2765);
    let res2756 = s2773;
    rt.leave();
    rt.keep(k2755, &res2756);
    res2756
}

fn r171(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2774 = rt.key(171);
    k2774.path(a0);
    k2774.path(a1);
    k2774.space(rt, b0);
    if let Some(v) = rt.look(&k2774) {
        return v;
    }
    rt.enter();
    let s2777 = zp::res(b0, &i.l[1]);
    let p2782 = zp::cat_path(a0, &i.k[1]);
    let s2776 = {
      let mut acc2780 = zp::Acc::new();
      for (h2778, t2779) in zp::groups(&s2777) {
        rt.tick();
        let s2783 = r191(rt, i, &p2782, a1, &t2779);
        acc2780.add(s2783);
      }
      acc2780.done()
    };
    let s2785 = zp::res(b0, &i.l[2]);
    let p2790 = zp::cat_path(a0, &i.k[2]);
    let s2784 = {
      let mut acc2788 = zp::Acc::new();
      for (h2786, t2787) in zp::groups(&s2785) {
        rt.tick();
        let s2791 = r150(rt, i, &p2790, a1, &t2787);
        acc2788.add(s2791);
      }
      acc2788.done()
    };
    let s2792 = zp::union(&s2776, &s2784);
    let res2775 = s2792;
    rt.leave();
    rt.keep(k2774, &res2775);
    res2775
}

fn r172(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2793 = rt.key(172);
    k2793.path(a0);
    k2793.path(a1);
    k2793.path(a2);
    k2793.space(rt, b0);
    if let Some(v) = rt.look(&k2793) {
        return v;
    }
    rt.enter();
    let s2796 = zp::res(b0, &i.l[1]);
    let p2801 = zp::cat_path(a0, &i.k[1]);
    let s2795 = {
      let mut acc2799 = zp::Acc::new();
      for (h2797, t2798) in zp::groups(&s2796) {
        rt.tick();
        let s2802 = r193(rt, i, &p2801, a1, a2, &t2798);
        acc2799.add(s2802);
      }
      acc2799.done()
    };
    let s2804 = zp::res(b0, &i.l[2]);
    let p2809 = zp::cat_path(a0, &i.k[2]);
    let s2803 = {
      let mut acc2807 = zp::Acc::new();
      for (h2805, t2806) in zp::groups(&s2804) {
        rt.tick();
        let s2810 = r194(rt, i, &p2809, a1, a2, &t2806);
        acc2807.add(s2810);
      }
      acc2807.done()
    };
    let s2811 = zp::union(&s2795, &s2803);
    let res2794 = s2811;
    rt.leave();
    rt.keep(k2793, &res2794);
    res2794
}

fn r173(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2812 = rt.key(173);
    k2812.path(a0);
    k2812.path(a1);
    k2812.space(rt, b0);
    if let Some(v) = rt.look(&k2812) {
        return v;
    }
    rt.enter();
    let s2815 = zp::res(b0, &i.l[1]);
    let p2820 = zp::cat_path(a0, &i.k[1]);
    let s2814 = {
      let mut acc2818 = zp::Acc::new();
      for (h2816, t2817) in zp::groups(&s2815) {
        rt.tick();
        let s2821 = r195(rt, i, &p2820, a1, &t2817);
        acc2818.add(s2821);
      }
      acc2818.done()
    };
    let s2823 = zp::res(b0, &i.l[2]);
    let p2828 = zp::cat_path(a0, &i.k[2]);
    let s2822 = {
      let mut acc2826 = zp::Acc::new();
      for (h2824, t2825) in zp::groups(&s2823) {
        rt.tick();
        let s2829 = r196(rt, i, &p2828, a1, &t2825);
        acc2826.add(s2829);
      }
      acc2826.done()
    };
    let s2830 = zp::union(&s2814, &s2822);
    let res2813 = s2830;
    rt.leave();
    rt.keep(k2812, &res2813);
    res2813
}

fn r174(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2831 = rt.key(174);
    k2831.path(a0);
    k2831.path(a1);
    k2831.space(rt, b0);
    if let Some(v) = rt.look(&k2831) {
        return v;
    }
    rt.enter();
    let s2834 = zp::res(b0, &i.l[1]);
    let p2839 = zp::cat_path(a0, &i.k[1]);
    let s2833 = {
      let mut acc2837 = zp::Acc::new();
      for (h2835, t2836) in zp::groups(&s2834) {
        rt.tick();
        let s2840 = r195(rt, i, &p2839, a1, &t2836);
        acc2837.add(s2840);
      }
      acc2837.done()
    };
    let s2842 = zp::res(b0, &i.l[2]);
    let p2847 = zp::cat_path(a0, &i.k[2]);
    let s2841 = {
      let mut acc2845 = zp::Acc::new();
      for (h2843, t2844) in zp::groups(&s2842) {
        rt.tick();
        let s2848 = r154(rt, i, &p2847, a1, &t2844);
        acc2845.add(s2848);
      }
      acc2845.done()
    };
    let s2849 = zp::union(&s2833, &s2841);
    let res2832 = s2849;
    rt.leave();
    rt.keep(k2831, &res2832);
    res2832
}

fn r175(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2850 = rt.key(175);
    k2850.path(a0);
    k2850.path(a1);
    k2850.path(a2);
    k2850.space(rt, b0);
    if let Some(v) = rt.look(&k2850) {
        return v;
    }
    rt.enter();
    let s2853 = zp::res(b0, &i.l[1]);
    let p2858 = zp::cat_path(a0, &i.k[1]);
    let s2852 = {
      let mut acc2856 = zp::Acc::new();
      for (h2854, t2855) in zp::groups(&s2853) {
        rt.tick();
        let s2859 = r197(rt, i, &p2858, a1, a2, &t2855);
        acc2856.add(s2859);
      }
      acc2856.done()
    };
    let s2861 = zp::res(b0, &i.l[2]);
    let p2866 = zp::cat_path(a0, &i.k[2]);
    let s2860 = {
      let mut acc2864 = zp::Acc::new();
      for (h2862, t2863) in zp::groups(&s2861) {
        rt.tick();
        let s2867 = r198(rt, i, &p2866, a1, a2, &t2863);
        acc2864.add(s2867);
      }
      acc2864.done()
    };
    let s2868 = zp::union(&s2852, &s2860);
    let res2851 = s2868;
    rt.leave();
    rt.keep(k2850, &res2851);
    res2851
}

fn r176(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2869 = rt.key(176);
    k2869.path(a0);
    k2869.path(a1);
    k2869.space(rt, b0);
    k2869.space(rt, b1);
    if let Some(v) = rt.look(&k2869) {
        return v;
    }
    rt.enter();
    let s2872 = zp::res(b0, &i.l[1]);
    let p2877 = zp::cat_path(a0, &i.k[1]);
    let s2871 = {
      let mut acc2875 = zp::Acc::new();
      for (h2873, t2874) in zp::groups(&s2872) {
        rt.tick();
        let s2878 = r199(rt, i, &p2877, a1, &t2874, b1);
        acc2875.add(s2878);
      }
      acc2875.done()
    };
    let s2880 = zp::res(b0, &i.l[2]);
    let p2885 = zp::cat_path(a0, &i.k[2]);
    let s2879 = {
      let mut acc2883 = zp::Acc::new();
      for (h2881, t2882) in zp::groups(&s2880) {
        rt.tick();
        let s2886 = r200(rt, i, &p2885, a1, &t2882, b1);
        acc2883.add(s2886);
      }
      acc2883.done()
    };
    let s2887 = zp::union(&s2871, &s2879);
    let res2870 = s2887;
    rt.leave();
    rt.keep(k2869, &res2870);
    res2870
}

fn r177(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2888 = rt.key(177);
    k2888.path(a0);
    k2888.path(a1);
    k2888.space(rt, b0);
    k2888.space(rt, b1);
    if let Some(v) = rt.look(&k2888) {
        return v;
    }
    rt.enter();
    let s2891 = zp::res(b0, &i.l[1]);
    let p2896 = zp::cat_path(a0, &i.k[1]);
    let s2890 = {
      let mut acc2894 = zp::Acc::new();
      for (h2892, t2893) in zp::groups(&s2891) {
        rt.tick();
        let s2897 = r199(rt, i, &p2896, a1, &t2893, b1);
        acc2894.add(s2897);
      }
      acc2894.done()
    };
    let s2899 = zp::res(b0, &i.l[2]);
    let p2904 = zp::cat_path(a0, &i.k[2]);
    let s2898 = {
      let mut acc2902 = zp::Acc::new();
      for (h2900, t2901) in zp::groups(&s2899) {
        rt.tick();
        let s2905 = r158(rt, i, &p2904, a1, &t2901, b1);
        acc2902.add(s2905);
      }
      acc2902.done()
    };
    let s2906 = zp::union(&s2890, &s2898);
    let res2889 = s2906;
    rt.leave();
    rt.keep(k2888, &res2889);
    res2889
}

fn r178(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2907 = rt.key(178);
    k2907.path(a0);
    k2907.space(rt, b0);
    if let Some(v) = rt.look(&k2907) {
        return v;
    }
    rt.enter();
    let s2910 = zp::res(b0, &i.l[2]);
    let p2915 = zp::cat_path(a0, &i.k[2]);
    let s2909 = {
      let mut acc2913 = zp::Acc::new();
      for (h2911, t2912) in zp::groups(&s2910) {
        rt.tick();
        let s2916 = r201(rt, i, &p2915, &t2912);
        acc2913.add(s2916);
      }
      acc2913.done()
    };
    let res2908 = s2909;
    rt.leave();
    rt.keep(k2907, &res2908);
    res2908
}

fn r179(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2917 = rt.key(179);
    k2917.path(a0);
    k2917.space(rt, b0);
    if let Some(v) = rt.look(&k2917) {
        return v;
    }
    rt.enter();
    let s2920 = zp::res(b0, &i.l[2]);
    let p2925 = zp::cat_path(a0, &i.k[2]);
    let s2919 = {
      let mut acc2923 = zp::Acc::new();
      for (h2921, t2922) in zp::groups(&s2920) {
        rt.tick();
        let s2926 = r135(rt, i, &p2925, &t2922);
        acc2923.add(s2926);
      }
      acc2923.done()
    };
    let res2918 = s2919;
    rt.leave();
    rt.keep(k2917, &res2918);
    res2918
}

fn r180(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2927 = rt.key(180);
    k2927.path(a0);
    k2927.path(a1);
    k2927.space(rt, b0);
    if let Some(v) = rt.look(&k2927) {
        return v;
    }
    rt.enter();
    let s2930 = zp::res(b0, &i.l[1]);
    let p2935 = zp::cat_path(a0, &i.k[1]);
    let s2929 = {
      let mut acc2933 = zp::Acc::new();
      for (h2931, t2932) in zp::groups(&s2930) {
        rt.tick();
        let s2936 = r202(rt, i, &p2935, a1, &t2932);
        acc2933.add(s2936);
      }
      acc2933.done()
    };
    let s2938 = zp::res(b0, &i.l[2]);
    let p2943 = zp::cat_path(a0, &i.k[2]);
    let s2937 = {
      let mut acc2941 = zp::Acc::new();
      for (h2939, t2940) in zp::groups(&s2938) {
        rt.tick();
        let s2944 = r203(rt, i, &p2943, a1, &t2940);
        acc2941.add(s2944);
      }
      acc2941.done()
    };
    let s2945 = zp::union(&s2929, &s2937);
    let res2928 = s2945;
    rt.leave();
    rt.keep(k2927, &res2928);
    res2928
}

fn r181(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2946 = rt.key(181);
    k2946.path(a0);
    k2946.path(a1);
    k2946.space(rt, b0);
    if let Some(v) = rt.look(&k2946) {
        return v;
    }
    rt.enter();
    let s2949 = zp::res(b0, &i.l[1]);
    let p2954 = zp::cat_path(a0, &i.k[1]);
    let s2948 = {
      let mut acc2952 = zp::Acc::new();
      for (h2950, t2951) in zp::groups(&s2949) {
        rt.tick();
        let s2955 = r202(rt, i, &p2954, a1, &t2951);
        acc2952.add(s2955);
      }
      acc2952.done()
    };
    let s2957 = zp::res(b0, &i.l[2]);
    let p2962 = zp::cat_path(a0, &i.k[2]);
    let s2956 = {
      let mut acc2960 = zp::Acc::new();
      for (h2958, t2959) in zp::groups(&s2957) {
        rt.tick();
        let s2963 = r204(rt, i, &p2962, a1, &t2959);
        acc2960.add(s2963);
      }
      acc2960.done()
    };
    let s2964 = zp::union(&s2948, &s2956);
    let res2947 = s2964;
    rt.leave();
    rt.keep(k2946, &res2947);
    res2947
}

fn r182(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2965 = rt.key(182);
    k2965.path(a0);
    k2965.space(rt, b0);
    k2965.space(rt, b1);
    if let Some(v) = rt.look(&k2965) {
        return v;
    }
    rt.enter();
    let s2968 = zp::res(b0, &i.l[2]);
    let p2973 = zp::cat_path(a0, &i.k[2]);
    let s2967 = {
      let mut acc2971 = zp::Acc::new();
      for (h2969, t2970) in zp::groups(&s2968) {
        rt.tick();
        let s2974 = r109(rt, i, &p2973, &t2970, b1);
        acc2971.add(s2974);
      }
      acc2971.done()
    };
    let res2966 = s2967;
    rt.leave();
    rt.keep(k2965, &res2966);
    res2966
}

fn r183(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2975 = rt.key(183);
    k2975.path(a0);
    k2975.path(a1);
    k2975.space(rt, b0);
    if let Some(v) = rt.look(&k2975) {
        return v;
    }
    rt.enter();
    let s2978 = zp::res(b0, &i.l[2]);
    let p2983 = zp::cat_path(a0, &i.k[2]);
    let s2977 = {
      let mut acc2981 = zp::Acc::new();
      for (h2979, t2980) in zp::groups(&s2978) {
        rt.tick();
        let s2984 = r205(rt, i, &p2983, a1, &t2980);
        acc2981.add(s2984);
      }
      acc2981.done()
    };
    let res2976 = s2977;
    rt.leave();
    rt.keep(k2975, &res2976);
    res2976
}

fn r184(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2985 = rt.key(184);
    k2985.path(a0);
    k2985.path(a1);
    k2985.space(rt, b0);
    if let Some(v) = rt.look(&k2985) {
        return v;
    }
    rt.enter();
    let s2988 = zp::res(b0, &i.l[2]);
    let p2993 = zp::cat_path(a0, &i.k[2]);
    let s2987 = {
      let mut acc2991 = zp::Acc::new();
      for (h2989, t2990) in zp::groups(&s2988) {
        rt.tick();
        let s2994 = r142(rt, i, &p2993, a1, &t2990);
        acc2991.add(s2994);
      }
      acc2991.done()
    };
    let res2986 = s2987;
    rt.leave();
    rt.keep(k2985, &res2986);
    res2986
}

fn r185(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2995 = rt.key(185);
    k2995.path(a0);
    k2995.path(a1);
    k2995.path(a2);
    k2995.space(rt, b0);
    if let Some(v) = rt.look(&k2995) {
        return v;
    }
    rt.enter();
    let s2998 = zp::res(b0, &i.l[1]);
    let p3003 = zp::cat_path(a0, &i.k[1]);
    let s2997 = {
      let mut acc3001 = zp::Acc::new();
      for (h2999, t3000) in zp::groups(&s2998) {
        rt.tick();
        let s3004 = r206(rt, i, &p3003, a1, a2, &t3000);
        acc3001.add(s3004);
      }
      acc3001.done()
    };
    let s3006 = zp::res(b0, &i.l[2]);
    let p3011 = zp::cat_path(a0, &i.k[2]);
    let s3005 = {
      let mut acc3009 = zp::Acc::new();
      for (h3007, t3008) in zp::groups(&s3006) {
        rt.tick();
        let s3012 = r207(rt, i, &p3011, a1, a2, &t3008);
        acc3009.add(s3012);
      }
      acc3009.done()
    };
    let s3013 = zp::union(&s2997, &s3005);
    let res2996 = s3013;
    rt.leave();
    rt.keep(k2995, &res2996);
    res2996
}

fn r186(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3014 = rt.key(186);
    k3014.path(a0);
    k3014.path(a1);
    k3014.path(a2);
    k3014.space(rt, b0);
    if let Some(v) = rt.look(&k3014) {
        return v;
    }
    rt.enter();
    let s3017 = zp::res(b0, &i.l[1]);
    let p3022 = zp::cat_path(a0, &i.k[1]);
    let s3016 = {
      let mut acc3020 = zp::Acc::new();
      for (h3018, t3019) in zp::groups(&s3017) {
        rt.tick();
        let s3023 = r206(rt, i, &p3022, a1, a2, &t3019);
        acc3020.add(s3023);
      }
      acc3020.done()
    };
    let s3025 = zp::res(b0, &i.l[2]);
    let p3030 = zp::cat_path(a0, &i.k[2]);
    let s3024 = {
      let mut acc3028 = zp::Acc::new();
      for (h3026, t3027) in zp::groups(&s3025) {
        rt.tick();
        let s3031 = r208(rt, i, &p3030, a1, a2, &t3027);
        acc3028.add(s3031);
      }
      acc3028.done()
    };
    let s3032 = zp::union(&s3016, &s3024);
    let res3015 = s3032;
    rt.leave();
    rt.keep(k3014, &res3015);
    res3015
}

fn r187(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3033 = rt.key(187);
    k3033.path(a0);
    k3033.path(a1);
    k3033.space(rt, b0);
    if let Some(v) = rt.look(&k3033) {
        return v;
    }
    rt.enter();
    let s3036 = zp::res(b0, &i.l[2]);
    let p3041 = zp::cat_path(a0, &i.k[2]);
    let s3035 = {
      let mut acc3039 = zp::Acc::new();
      for (h3037, t3038) in zp::groups(&s3036) {
        rt.tick();
        let s3042 = r209(rt, i, &p3041, a1, &t3038);
        acc3039.add(s3042);
      }
      acc3039.done()
    };
    let res3034 = s3035;
    rt.leave();
    rt.keep(k3033, &res3034);
    res3034
}

fn r188(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3043 = rt.key(188);
    k3043.path(a0);
    k3043.path(a1);
    k3043.space(rt, b0);
    if let Some(v) = rt.look(&k3043) {
        return v;
    }
    rt.enter();
    let s3046 = zp::res(b0, &i.l[2]);
    let p3051 = zp::cat_path(a0, &i.k[2]);
    let s3045 = {
      let mut acc3049 = zp::Acc::new();
      for (h3047, t3048) in zp::groups(&s3046) {
        rt.tick();
        let s3052 = r146(rt, i, &p3051, a1, &t3048);
        acc3049.add(s3052);
      }
      acc3049.done()
    };
    let res3044 = s3045;
    rt.leave();
    rt.keep(k3043, &res3044);
    res3044
}

fn r189(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3053 = rt.key(189);
    k3053.path(a0);
    k3053.path(a1);
    k3053.path(a2);
    k3053.space(rt, b0);
    if let Some(v) = rt.look(&k3053) {
        return v;
    }
    rt.enter();
    let s3056 = zp::res(b0, &i.l[1]);
    let p3061 = zp::cat_path(a0, &i.k[1]);
    let s3055 = {
      let mut acc3059 = zp::Acc::new();
      for (h3057, t3058) in zp::groups(&s3056) {
        rt.tick();
        let s3062 = r210(rt, i, &p3061, a1, a2, &t3058);
        acc3059.add(s3062);
      }
      acc3059.done()
    };
    let s3064 = zp::res(b0, &i.l[2]);
    let p3069 = zp::cat_path(a0, &i.k[2]);
    let s3063 = {
      let mut acc3067 = zp::Acc::new();
      for (h3065, t3066) in zp::groups(&s3064) {
        rt.tick();
        let s3070 = r211(rt, i, &p3069, a1, a2, &t3066);
        acc3067.add(s3070);
      }
      acc3067.done()
    };
    let s3071 = zp::union(&s3055, &s3063);
    let res3054 = s3071;
    rt.leave();
    rt.keep(k3053, &res3054);
    res3054
}

fn r190(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3072 = rt.key(190);
    k3072.path(a0);
    k3072.path(a1);
    k3072.path(a2);
    k3072.space(rt, b0);
    if let Some(v) = rt.look(&k3072) {
        return v;
    }
    rt.enter();
    let s3075 = zp::res(b0, &i.l[1]);
    let p3080 = zp::cat_path(a0, &i.k[1]);
    let s3074 = {
      let mut acc3078 = zp::Acc::new();
      for (h3076, t3077) in zp::groups(&s3075) {
        rt.tick();
        let s3081 = r210(rt, i, &p3080, a1, a2, &t3077);
        acc3078.add(s3081);
      }
      acc3078.done()
    };
    let s3083 = zp::res(b0, &i.l[2]);
    let p3088 = zp::cat_path(a0, &i.k[2]);
    let s3082 = {
      let mut acc3086 = zp::Acc::new();
      for (h3084, t3085) in zp::groups(&s3083) {
        rt.tick();
        let s3089 = r212(rt, i, &p3088, a1, a2, &t3085);
        acc3086.add(s3089);
      }
      acc3086.done()
    };
    let s3090 = zp::union(&s3074, &s3082);
    let res3073 = s3090;
    rt.leave();
    rt.keep(k3072, &res3073);
    res3073
}

fn r191(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3091 = rt.key(191);
    k3091.path(a0);
    k3091.path(a1);
    k3091.space(rt, b0);
    if let Some(v) = rt.look(&k3091) {
        return v;
    }
    rt.enter();
    let s3094 = zp::res(b0, &i.l[2]);
    let p3099 = zp::cat_path(a0, &i.k[2]);
    let s3093 = {
      let mut acc3097 = zp::Acc::new();
      for (h3095, t3096) in zp::groups(&s3094) {
        rt.tick();
        let s3100 = r213(rt, i, &p3099, a1, &t3096);
        acc3097.add(s3100);
      }
      acc3097.done()
    };
    let res3092 = s3093;
    rt.leave();
    rt.keep(k3091, &res3092);
    res3092
}

fn r192(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3101 = rt.key(192);
    k3101.path(a0);
    k3101.path(a1);
    k3101.space(rt, b0);
    if let Some(v) = rt.look(&k3101) {
        return v;
    }
    rt.enter();
    let s3104 = zp::res(b0, &i.l[2]);
    let p3109 = zp::cat_path(a0, &i.k[2]);
    let s3103 = {
      let mut acc3107 = zp::Acc::new();
      for (h3105, t3106) in zp::groups(&s3104) {
        rt.tick();
        let s3110 = r150(rt, i, &p3109, a1, &t3106);
        acc3107.add(s3110);
      }
      acc3107.done()
    };
    let res3102 = s3103;
    rt.leave();
    rt.keep(k3101, &res3102);
    res3102
}

fn r193(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3111 = rt.key(193);
    k3111.path(a0);
    k3111.path(a1);
    k3111.path(a2);
    k3111.space(rt, b0);
    if let Some(v) = rt.look(&k3111) {
        return v;
    }
    rt.enter();
    let s3114 = zp::res(b0, &i.l[1]);
    let p3119 = zp::cat_path(a0, &i.k[1]);
    let s3113 = {
      let mut acc3117 = zp::Acc::new();
      for (h3115, t3116) in zp::groups(&s3114) {
        rt.tick();
        let s3120 = r214(rt, i, &p3119, a1, a2, &t3116);
        acc3117.add(s3120);
      }
      acc3117.done()
    };
    let s3122 = zp::res(b0, &i.l[2]);
    let p3127 = zp::cat_path(a0, &i.k[2]);
    let s3121 = {
      let mut acc3125 = zp::Acc::new();
      for (h3123, t3124) in zp::groups(&s3122) {
        rt.tick();
        let s3128 = r215(rt, i, &p3127, a1, a2, &t3124);
        acc3125.add(s3128);
      }
      acc3125.done()
    };
    let s3129 = zp::union(&s3113, &s3121);
    let res3112 = s3129;
    rt.leave();
    rt.keep(k3111, &res3112);
    res3112
}

fn r194(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3130 = rt.key(194);
    k3130.path(a0);
    k3130.path(a1);
    k3130.path(a2);
    k3130.space(rt, b0);
    if let Some(v) = rt.look(&k3130) {
        return v;
    }
    rt.enter();
    let s3133 = zp::res(b0, &i.l[1]);
    let p3138 = zp::cat_path(a0, &i.k[1]);
    let s3132 = {
      let mut acc3136 = zp::Acc::new();
      for (h3134, t3135) in zp::groups(&s3133) {
        rt.tick();
        let s3139 = r214(rt, i, &p3138, a1, a2, &t3135);
        acc3136.add(s3139);
      }
      acc3136.done()
    };
    let s3141 = zp::res(b0, &i.l[2]);
    let p3146 = zp::cat_path(a0, &i.k[2]);
    let s3140 = {
      let mut acc3144 = zp::Acc::new();
      for (h3142, t3143) in zp::groups(&s3141) {
        rt.tick();
        let s3147 = r216(rt, i, &p3146, a1, a2, &t3143);
        acc3144.add(s3147);
      }
      acc3144.done()
    };
    let s3148 = zp::union(&s3132, &s3140);
    let res3131 = s3148;
    rt.leave();
    rt.keep(k3130, &res3131);
    res3131
}

fn r195(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3149 = rt.key(195);
    k3149.path(a0);
    k3149.path(a1);
    k3149.space(rt, b0);
    if let Some(v) = rt.look(&k3149) {
        return v;
    }
    rt.enter();
    let s3152 = zp::res(b0, &i.l[2]);
    let p3157 = zp::cat_path(a0, &i.k[2]);
    let s3151 = {
      let mut acc3155 = zp::Acc::new();
      for (h3153, t3154) in zp::groups(&s3152) {
        rt.tick();
        let s3158 = r217(rt, i, &p3157, a1, &t3154);
        acc3155.add(s3158);
      }
      acc3155.done()
    };
    let res3150 = s3151;
    rt.leave();
    rt.keep(k3149, &res3150);
    res3150
}

fn r196(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3159 = rt.key(196);
    k3159.path(a0);
    k3159.path(a1);
    k3159.space(rt, b0);
    if let Some(v) = rt.look(&k3159) {
        return v;
    }
    rt.enter();
    let s3162 = zp::res(b0, &i.l[2]);
    let p3167 = zp::cat_path(a0, &i.k[2]);
    let s3161 = {
      let mut acc3165 = zp::Acc::new();
      for (h3163, t3164) in zp::groups(&s3162) {
        rt.tick();
        let s3168 = r154(rt, i, &p3167, a1, &t3164);
        acc3165.add(s3168);
      }
      acc3165.done()
    };
    let res3160 = s3161;
    rt.leave();
    rt.keep(k3159, &res3160);
    res3160
}

fn r197(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3169 = rt.key(197);
    k3169.path(a0);
    k3169.path(a1);
    k3169.path(a2);
    k3169.space(rt, b0);
    if let Some(v) = rt.look(&k3169) {
        return v;
    }
    rt.enter();
    let s3172 = zp::res(b0, &i.l[1]);
    let p3177 = zp::cat_path(a0, &i.k[1]);
    let s3171 = {
      let mut acc3175 = zp::Acc::new();
      for (h3173, t3174) in zp::groups(&s3172) {
        rt.tick();
        let s3178 = r218(rt, i, &p3177, a1, a2, &t3174);
        acc3175.add(s3178);
      }
      acc3175.done()
    };
    let s3180 = zp::res(b0, &i.l[2]);
    let p3185 = zp::cat_path(a0, &i.k[2]);
    let s3179 = {
      let mut acc3183 = zp::Acc::new();
      for (h3181, t3182) in zp::groups(&s3180) {
        rt.tick();
        let s3186 = r219(rt, i, &p3185, a1, a2, &t3182);
        acc3183.add(s3186);
      }
      acc3183.done()
    };
    let s3187 = zp::union(&s3171, &s3179);
    let res3170 = s3187;
    rt.leave();
    rt.keep(k3169, &res3170);
    res3170
}

fn r198(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3188 = rt.key(198);
    k3188.path(a0);
    k3188.path(a1);
    k3188.path(a2);
    k3188.space(rt, b0);
    if let Some(v) = rt.look(&k3188) {
        return v;
    }
    rt.enter();
    let s3191 = zp::res(b0, &i.l[1]);
    let p3196 = zp::cat_path(a0, &i.k[1]);
    let s3190 = {
      let mut acc3194 = zp::Acc::new();
      for (h3192, t3193) in zp::groups(&s3191) {
        rt.tick();
        let s3197 = r218(rt, i, &p3196, a1, a2, &t3193);
        acc3194.add(s3197);
      }
      acc3194.done()
    };
    let s3199 = zp::res(b0, &i.l[2]);
    let p3204 = zp::cat_path(a0, &i.k[2]);
    let s3198 = {
      let mut acc3202 = zp::Acc::new();
      for (h3200, t3201) in zp::groups(&s3199) {
        rt.tick();
        let s3205 = r220(rt, i, &p3204, a1, a2, &t3201);
        acc3202.add(s3205);
      }
      acc3202.done()
    };
    let s3206 = zp::union(&s3190, &s3198);
    let res3189 = s3206;
    rt.leave();
    rt.keep(k3188, &res3189);
    res3189
}

fn r199(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k3207 = rt.key(199);
    k3207.path(a0);
    k3207.path(a1);
    k3207.space(rt, b0);
    k3207.space(rt, b1);
    if let Some(v) = rt.look(&k3207) {
        return v;
    }
    rt.enter();
    let s3210 = zp::res(b0, &i.l[2]);
    let p3215 = zp::cat_path(a0, &i.k[2]);
    let s3209 = {
      let mut acc3213 = zp::Acc::new();
      for (h3211, t3212) in zp::groups(&s3210) {
        rt.tick();
        let s3216 = r221(rt, i, &p3215, a1, &t3212, b1);
        acc3213.add(s3216);
      }
      acc3213.done()
    };
    let res3208 = s3209;
    rt.leave();
    rt.keep(k3207, &res3208);
    res3208
}

fn r200(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k3217 = rt.key(200);
    k3217.path(a0);
    k3217.path(a1);
    k3217.space(rt, b0);
    k3217.space(rt, b1);
    if let Some(v) = rt.look(&k3217) {
        return v;
    }
    rt.enter();
    let s3220 = zp::res(b0, &i.l[2]);
    let p3225 = zp::cat_path(a0, &i.k[2]);
    let s3219 = {
      let mut acc3223 = zp::Acc::new();
      for (h3221, t3222) in zp::groups(&s3220) {
        rt.tick();
        let s3226 = r158(rt, i, &p3225, a1, &t3222, b1);
        acc3223.add(s3226);
      }
      acc3223.done()
    };
    let res3218 = s3219;
    rt.leave();
    rt.keep(k3217, &res3218);
    res3218
}

fn r201(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3227 = rt.key(201);
    k3227.path(a0);
    k3227.space(rt, b0);
    if let Some(v) = rt.look(&k3227) {
        return v;
    }
    rt.enter();
    let s3230 = zp::res(b0, &i.l[2]);
    let p3235 = zp::cat_path(a0, &i.k[2]);
    let s3229 = {
      let mut acc3233 = zp::Acc::new();
      for (h3231, t3232) in zp::groups(&s3230) {
        rt.tick();
        let s3236 = r135(rt, i, &p3235, &t3232);
        acc3233.add(s3236);
      }
      acc3233.done()
    };
    let res3228 = s3229;
    rt.leave();
    rt.keep(k3227, &res3228);
    res3228
}

fn r202(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3237 = rt.key(202);
    k3237.path(a0);
    k3237.path(a1);
    k3237.space(rt, b0);
    if let Some(v) = rt.look(&k3237) {
        return v;
    }
    rt.enter();
    let s3240 = zp::res(b0, &i.l[1]);
    let p3245 = zp::cat_path(a0, &i.k[1]);
    let s3239 = {
      let mut acc3243 = zp::Acc::new();
      for (h3241, t3242) in zp::groups(&s3240) {
        rt.tick();
        let s3246 = r222(rt, i, &p3245, a1, &t3242);
        acc3243.add(s3246);
      }
      acc3243.done()
    };
    let s3248 = zp::res(b0, &i.l[2]);
    let p3253 = zp::cat_path(a0, &i.k[2]);
    let s3247 = {
      let mut acc3251 = zp::Acc::new();
      for (h3249, t3250) in zp::groups(&s3248) {
        rt.tick();
        let s3254 = r223(rt, i, &p3253, a1, &t3250);
        acc3251.add(s3254);
      }
      acc3251.done()
    };
    let s3255 = zp::union(&s3239, &s3247);
    let res3238 = s3255;
    rt.leave();
    rt.keep(k3237, &res3238);
    res3238
}

fn r203(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3256 = rt.key(203);
    k3256.path(a0);
    k3256.path(a1);
    k3256.space(rt, b0);
    if let Some(v) = rt.look(&k3256) {
        return v;
    }
    rt.enter();
    let s3259 = zp::res(b0, &i.l[1]);
    let p3264 = zp::cat_path(a0, &i.k[1]);
    let s3258 = {
      let mut acc3262 = zp::Acc::new();
      for (h3260, t3261) in zp::groups(&s3259) {
        rt.tick();
        let s3265 = r222(rt, i, &p3264, a1, &t3261);
        acc3262.add(s3265);
      }
      acc3262.done()
    };
    let s3267 = zp::res(b0, &i.l[2]);
    let p3272 = zp::cat_path(a0, &i.k[2]);
    let s3266 = {
      let mut acc3270 = zp::Acc::new();
      for (h3268, t3269) in zp::groups(&s3267) {
        rt.tick();
        let s3273 = r204(rt, i, &p3272, a1, &t3269);
        acc3270.add(s3273);
      }
      acc3270.done()
    };
    let s3274 = zp::union(&s3258, &s3266);
    let res3257 = s3274;
    rt.leave();
    rt.keep(k3256, &res3257);
    res3257
}

fn r204(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3275 = rt.key(204);
    k3275.path(a0);
    k3275.path(a1);
    k3275.space(rt, b0);
    if let Some(v) = rt.look(&k3275) {
        return v;
    }
    rt.enter();
    let s3277 = r224(rt, i, &i.k[0], b0);
    let s3278 = zp::raf(&i.l[11], &s3277);
    let s3279 = zp::union(&s3278, b0);
    let p3280 = zp::cat_path(a1, a0);
    let s3281 = zp::wrap(&s3279, &p3280);
    let res3276 = s3281;
    rt.leave();
    rt.keep(k3275, &res3276);
    res3276
}

fn r205(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3282 = rt.key(205);
    k3282.path(a0);
    k3282.path(a1);
    k3282.space(rt, b0);
    if let Some(v) = rt.look(&k3282) {
        return v;
    }
    rt.enter();
    let s3285 = zp::res(b0, &i.l[2]);
    let p3290 = zp::cat_path(a0, &i.k[2]);
    let s3284 = {
      let mut acc3288 = zp::Acc::new();
      for (h3286, t3287) in zp::groups(&s3285) {
        rt.tick();
        let s3291 = r142(rt, i, &p3290, a1, &t3287);
        acc3288.add(s3291);
      }
      acc3288.done()
    };
    let res3283 = s3284;
    rt.leave();
    rt.keep(k3282, &res3283);
    res3283
}

fn r206(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3292 = rt.key(206);
    k3292.path(a0);
    k3292.path(a1);
    k3292.path(a2);
    k3292.space(rt, b0);
    if let Some(v) = rt.look(&k3292) {
        return v;
    }
    rt.enter();
    let s3295 = zp::res(b0, &i.l[1]);
    let p3300 = zp::cat_path(a0, &i.k[1]);
    let s3294 = {
      let mut acc3298 = zp::Acc::new();
      for (h3296, t3297) in zp::groups(&s3295) {
        rt.tick();
        let s3301 = r225(rt, i, &p3300, a1, a2, &t3297);
        acc3298.add(s3301);
      }
      acc3298.done()
    };
    let s3303 = zp::res(b0, &i.l[2]);
    let p3308 = zp::cat_path(a0, &i.k[2]);
    let s3302 = {
      let mut acc3306 = zp::Acc::new();
      for (h3304, t3305) in zp::groups(&s3303) {
        rt.tick();
        let s3309 = r226(rt, i, &p3308, a1, a2, &t3305);
        acc3306.add(s3309);
      }
      acc3306.done()
    };
    let s3310 = zp::union(&s3294, &s3302);
    let res3293 = s3310;
    rt.leave();
    rt.keep(k3292, &res3293);
    res3293
}

fn r207(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3311 = rt.key(207);
    k3311.path(a0);
    k3311.path(a1);
    k3311.path(a2);
    k3311.space(rt, b0);
    if let Some(v) = rt.look(&k3311) {
        return v;
    }
    rt.enter();
    let s3314 = zp::res(b0, &i.l[1]);
    let p3319 = zp::cat_path(a0, &i.k[1]);
    let s3313 = {
      let mut acc3317 = zp::Acc::new();
      for (h3315, t3316) in zp::groups(&s3314) {
        rt.tick();
        let s3320 = r225(rt, i, &p3319, a1, a2, &t3316);
        acc3317.add(s3320);
      }
      acc3317.done()
    };
    let s3322 = zp::res(b0, &i.l[2]);
    let p3327 = zp::cat_path(a0, &i.k[2]);
    let s3321 = {
      let mut acc3325 = zp::Acc::new();
      for (h3323, t3324) in zp::groups(&s3322) {
        rt.tick();
        let s3328 = r208(rt, i, &p3327, a1, a2, &t3324);
        acc3325.add(s3328);
      }
      acc3325.done()
    };
    let s3329 = zp::union(&s3313, &s3321);
    let res3312 = s3329;
    rt.leave();
    rt.keep(k3311, &res3312);
    res3312
}

fn r208(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3330 = rt.key(208);
    k3330.path(a0);
    k3330.path(a1);
    k3330.path(a2);
    k3330.space(rt, b0);
    if let Some(v) = rt.look(&k3330) {
        return v;
    }
    rt.enter();
    let s3332 = zp::single(a1);
    let s3333 = zp::wrap(&s3332, &i.k[11]);
    let s3334 = zp::single(a2);
    let s3335 = zp::wrap(&s3334, &i.k[12]);
    let s3336 = zp::single(a0);
    let s3337 = zp::wrap(&s3336, &i.k[13]);
    let s3338 = zp::union_all(&[&i.l[12], &s3333, &s3335, &s3337]);
    let res3331 = s3338;
    rt.leave();
    rt.keep(k3330, &res3331);
    res3331
}

fn r209(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3339 = rt.key(209);
    k3339.path(a0);
    k3339.path(a1);
    k3339.space(rt, b0);
    if let Some(v) = rt.look(&k3339) {
        return v;
    }
    rt.enter();
    let s3342 = zp::res(b0, &i.l[2]);
    let p3347 = zp::cat_path(a0, &i.k[2]);
    let s3341 = {
      let mut acc3345 = zp::Acc::new();
      for (h3343, t3344) in zp::groups(&s3342) {
        rt.tick();
        let s3348 = r146(rt, i, &p3347, a1, &t3344);
        acc3345.add(s3348);
      }
      acc3345.done()
    };
    let res3340 = s3341;
    rt.leave();
    rt.keep(k3339, &res3340);
    res3340
}

fn r210(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3349 = rt.key(210);
    k3349.path(a0);
    k3349.path(a1);
    k3349.path(a2);
    k3349.space(rt, b0);
    if let Some(v) = rt.look(&k3349) {
        return v;
    }
    rt.enter();
    let s3352 = zp::res(b0, &i.l[1]);
    let p3357 = zp::cat_path(a0, &i.k[1]);
    let s3351 = {
      let mut acc3355 = zp::Acc::new();
      for (h3353, t3354) in zp::groups(&s3352) {
        rt.tick();
        let s3358 = r227(rt, i, &p3357, a1, a2, &t3354);
        acc3355.add(s3358);
      }
      acc3355.done()
    };
    let s3360 = zp::res(b0, &i.l[2]);
    let p3365 = zp::cat_path(a0, &i.k[2]);
    let s3359 = {
      let mut acc3363 = zp::Acc::new();
      for (h3361, t3362) in zp::groups(&s3360) {
        rt.tick();
        let s3366 = r228(rt, i, &p3365, a1, a2, &t3362);
        acc3363.add(s3366);
      }
      acc3363.done()
    };
    let s3367 = zp::union(&s3351, &s3359);
    let res3350 = s3367;
    rt.leave();
    rt.keep(k3349, &res3350);
    res3350
}

fn r211(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3368 = rt.key(211);
    k3368.path(a0);
    k3368.path(a1);
    k3368.path(a2);
    k3368.space(rt, b0);
    if let Some(v) = rt.look(&k3368) {
        return v;
    }
    rt.enter();
    let s3371 = zp::res(b0, &i.l[1]);
    let p3376 = zp::cat_path(a0, &i.k[1]);
    let s3370 = {
      let mut acc3374 = zp::Acc::new();
      for (h3372, t3373) in zp::groups(&s3371) {
        rt.tick();
        let s3377 = r227(rt, i, &p3376, a1, a2, &t3373);
        acc3374.add(s3377);
      }
      acc3374.done()
    };
    let s3379 = zp::res(b0, &i.l[2]);
    let p3384 = zp::cat_path(a0, &i.k[2]);
    let s3378 = {
      let mut acc3382 = zp::Acc::new();
      for (h3380, t3381) in zp::groups(&s3379) {
        rt.tick();
        let s3385 = r212(rt, i, &p3384, a1, a2, &t3381);
        acc3382.add(s3385);
      }
      acc3382.done()
    };
    let s3386 = zp::union(&s3370, &s3378);
    let res3369 = s3386;
    rt.leave();
    rt.keep(k3368, &res3369);
    res3369
}

fn r212(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3387 = rt.key(212);
    k3387.path(a0);
    k3387.path(a1);
    k3387.path(a2);
    k3387.space(rt, b0);
    if let Some(v) = rt.look(&k3387) {
        return v;
    }
    rt.enter();
    let s3389 = zp::single(a1);
    let s3390 = zp::wrap(&s3389, &i.k[14]);
    let s3391 = zp::single(a2);
    let s3392 = zp::wrap(&s3391, &i.k[12]);
    let s3393 = zp::single(a0);
    let s3394 = zp::wrap(&s3393, &i.k[13]);
    let s3395 = zp::union_all(&[&i.l[13], &s3390, &s3392, &s3394]);
    let res3388 = s3395;
    rt.leave();
    rt.keep(k3387, &res3388);
    res3388
}

fn r213(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3396 = rt.key(213);
    k3396.path(a0);
    k3396.path(a1);
    k3396.space(rt, b0);
    if let Some(v) = rt.look(&k3396) {
        return v;
    }
    rt.enter();
    let s3399 = zp::res(b0, &i.l[2]);
    let p3404 = zp::cat_path(a0, &i.k[2]);
    let s3398 = {
      let mut acc3402 = zp::Acc::new();
      for (h3400, t3401) in zp::groups(&s3399) {
        rt.tick();
        let s3405 = r150(rt, i, &p3404, a1, &t3401);
        acc3402.add(s3405);
      }
      acc3402.done()
    };
    let res3397 = s3398;
    rt.leave();
    rt.keep(k3396, &res3397);
    res3397
}

fn r214(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3406 = rt.key(214);
    k3406.path(a0);
    k3406.path(a1);
    k3406.path(a2);
    k3406.space(rt, b0);
    if let Some(v) = rt.look(&k3406) {
        return v;
    }
    rt.enter();
    let s3409 = zp::res(b0, &i.l[1]);
    let p3414 = zp::cat_path(a0, &i.k[1]);
    let s3408 = {
      let mut acc3412 = zp::Acc::new();
      for (h3410, t3411) in zp::groups(&s3409) {
        rt.tick();
        let s3415 = r229(rt, i, &p3414, a1, a2, &t3411);
        acc3412.add(s3415);
      }
      acc3412.done()
    };
    let s3417 = zp::res(b0, &i.l[2]);
    let p3422 = zp::cat_path(a0, &i.k[2]);
    let s3416 = {
      let mut acc3420 = zp::Acc::new();
      for (h3418, t3419) in zp::groups(&s3417) {
        rt.tick();
        let s3423 = r230(rt, i, &p3422, a1, a2, &t3419);
        acc3420.add(s3423);
      }
      acc3420.done()
    };
    let s3424 = zp::union(&s3408, &s3416);
    let res3407 = s3424;
    rt.leave();
    rt.keep(k3406, &res3407);
    res3407
}

fn r215(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3425 = rt.key(215);
    k3425.path(a0);
    k3425.path(a1);
    k3425.path(a2);
    k3425.space(rt, b0);
    if let Some(v) = rt.look(&k3425) {
        return v;
    }
    rt.enter();
    let s3428 = zp::res(b0, &i.l[1]);
    let p3433 = zp::cat_path(a0, &i.k[1]);
    let s3427 = {
      let mut acc3431 = zp::Acc::new();
      for (h3429, t3430) in zp::groups(&s3428) {
        rt.tick();
        let s3434 = r229(rt, i, &p3433, a1, a2, &t3430);
        acc3431.add(s3434);
      }
      acc3431.done()
    };
    let s3436 = zp::res(b0, &i.l[2]);
    let p3441 = zp::cat_path(a0, &i.k[2]);
    let s3435 = {
      let mut acc3439 = zp::Acc::new();
      for (h3437, t3438) in zp::groups(&s3436) {
        rt.tick();
        let s3442 = r216(rt, i, &p3441, a1, a2, &t3438);
        acc3439.add(s3442);
      }
      acc3439.done()
    };
    let s3443 = zp::union(&s3427, &s3435);
    let res3426 = s3443;
    rt.leave();
    rt.keep(k3425, &res3426);
    res3426
}

fn r216(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3444 = rt.key(216);
    k3444.path(a0);
    k3444.path(a1);
    k3444.path(a2);
    k3444.space(rt, b0);
    if let Some(v) = rt.look(&k3444) {
        return v;
    }
    rt.enter();
    let s3446 = zp::single(a1);
    let s3447 = zp::wrap(&s3446, &i.k[14]);
    let s3448 = zp::single(a2);
    let s3449 = zp::wrap(&s3448, &i.k[11]);
    let s3450 = zp::single(a0);
    let s3451 = zp::wrap(&s3450, &i.k[13]);
    let s3452 = zp::union_all(&[&i.l[14], &s3447, &s3449, &s3451]);
    let res3445 = s3452;
    rt.leave();
    rt.keep(k3444, &res3445);
    res3445
}

fn r217(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3453 = rt.key(217);
    k3453.path(a0);
    k3453.path(a1);
    k3453.space(rt, b0);
    if let Some(v) = rt.look(&k3453) {
        return v;
    }
    rt.enter();
    let s3456 = zp::res(b0, &i.l[2]);
    let p3461 = zp::cat_path(a0, &i.k[2]);
    let s3455 = {
      let mut acc3459 = zp::Acc::new();
      for (h3457, t3458) in zp::groups(&s3456) {
        rt.tick();
        let s3462 = r154(rt, i, &p3461, a1, &t3458);
        acc3459.add(s3462);
      }
      acc3459.done()
    };
    let res3454 = s3455;
    rt.leave();
    rt.keep(k3453, &res3454);
    res3454
}

fn r218(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3463 = rt.key(218);
    k3463.path(a0);
    k3463.path(a1);
    k3463.path(a2);
    k3463.space(rt, b0);
    if let Some(v) = rt.look(&k3463) {
        return v;
    }
    rt.enter();
    let s3466 = zp::res(b0, &i.l[1]);
    let p3471 = zp::cat_path(a0, &i.k[1]);
    let s3465 = {
      let mut acc3469 = zp::Acc::new();
      for (h3467, t3468) in zp::groups(&s3466) {
        rt.tick();
        let s3472 = r231(rt, i, &p3471, a1, a2, &t3468);
        acc3469.add(s3472);
      }
      acc3469.done()
    };
    let s3474 = zp::res(b0, &i.l[2]);
    let p3479 = zp::cat_path(a0, &i.k[2]);
    let s3473 = {
      let mut acc3477 = zp::Acc::new();
      for (h3475, t3476) in zp::groups(&s3474) {
        rt.tick();
        let s3480 = r232(rt, i, &p3479, a1, a2, &t3476);
        acc3477.add(s3480);
      }
      acc3477.done()
    };
    let s3481 = zp::union(&s3465, &s3473);
    let res3464 = s3481;
    rt.leave();
    rt.keep(k3463, &res3464);
    res3464
}

fn r219(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3482 = rt.key(219);
    k3482.path(a0);
    k3482.path(a1);
    k3482.path(a2);
    k3482.space(rt, b0);
    if let Some(v) = rt.look(&k3482) {
        return v;
    }
    rt.enter();
    let s3485 = zp::res(b0, &i.l[1]);
    let p3490 = zp::cat_path(a0, &i.k[1]);
    let s3484 = {
      let mut acc3488 = zp::Acc::new();
      for (h3486, t3487) in zp::groups(&s3485) {
        rt.tick();
        let s3491 = r231(rt, i, &p3490, a1, a2, &t3487);
        acc3488.add(s3491);
      }
      acc3488.done()
    };
    let s3493 = zp::res(b0, &i.l[2]);
    let p3498 = zp::cat_path(a0, &i.k[2]);
    let s3492 = {
      let mut acc3496 = zp::Acc::new();
      for (h3494, t3495) in zp::groups(&s3493) {
        rt.tick();
        let s3499 = r220(rt, i, &p3498, a1, a2, &t3495);
        acc3496.add(s3499);
      }
      acc3496.done()
    };
    let s3500 = zp::union(&s3484, &s3492);
    let res3483 = s3500;
    rt.leave();
    rt.keep(k3482, &res3483);
    res3483
}

fn r220(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3501 = rt.key(220);
    k3501.path(a0);
    k3501.path(a1);
    k3501.path(a2);
    k3501.space(rt, b0);
    if let Some(v) = rt.look(&k3501) {
        return v;
    }
    rt.enter();
    let s3503 = zp::single(a2);
    let s3504 = zp::wrap(&s3503, &i.k[14]);
    let s3505 = zp::single(a1);
    let s3506 = zp::wrap(&s3505, &i.k[11]);
    let s3507 = zp::single(a0);
    let s3508 = zp::wrap(&s3507, &i.k[12]);
    let s3509 = zp::union_all(&[&i.l[15], &s3504, &s3506, &s3508]);
    let res3502 = s3509;
    rt.leave();
    rt.keep(k3501, &res3502);
    res3502
}

fn r221(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k3510 = rt.key(221);
    k3510.path(a0);
    k3510.path(a1);
    k3510.space(rt, b0);
    k3510.space(rt, b1);
    if let Some(v) = rt.look(&k3510) {
        return v;
    }
    rt.enter();
    let s3513 = zp::res(b0, &i.l[2]);
    let p3518 = zp::cat_path(a0, &i.k[2]);
    let s3512 = {
      let mut acc3516 = zp::Acc::new();
      for (h3514, t3515) in zp::groups(&s3513) {
        rt.tick();
        let s3519 = r158(rt, i, &p3518, a1, &t3515, b1);
        acc3516.add(s3519);
      }
      acc3516.done()
    };
    let res3511 = s3512;
    rt.leave();
    rt.keep(k3510, &res3511);
    res3511
}

fn r222(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3520 = rt.key(222);
    k3520.path(a0);
    k3520.path(a1);
    k3520.space(rt, b0);
    if let Some(v) = rt.look(&k3520) {
        return v;
    }
    rt.enter();
    let s3523 = zp::res(b0, &i.l[1]);
    let p3528 = zp::cat_path(a0, &i.k[1]);
    let s3522 = {
      let mut acc3526 = zp::Acc::new();
      for (h3524, t3525) in zp::groups(&s3523) {
        rt.tick();
        let s3529 = r233(rt, i, &p3528, a1, &t3525);
        acc3526.add(s3529);
      }
      acc3526.done()
    };
    let s3531 = zp::res(b0, &i.l[2]);
    let p3536 = zp::cat_path(a0, &i.k[2]);
    let s3530 = {
      let mut acc3534 = zp::Acc::new();
      for (h3532, t3533) in zp::groups(&s3531) {
        rt.tick();
        let s3537 = r234(rt, i, &p3536, a1, &t3533);
        acc3534.add(s3537);
      }
      acc3534.done()
    };
    let s3538 = zp::union(&s3522, &s3530);
    let res3521 = s3538;
    rt.leave();
    rt.keep(k3520, &res3521);
    res3521
}

fn r223(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3539 = rt.key(223);
    k3539.path(a0);
    k3539.path(a1);
    k3539.space(rt, b0);
    if let Some(v) = rt.look(&k3539) {
        return v;
    }
    rt.enter();
    let s3542 = zp::res(b0, &i.l[1]);
    let p3547 = zp::cat_path(a0, &i.k[1]);
    let s3541 = {
      let mut acc3545 = zp::Acc::new();
      for (h3543, t3544) in zp::groups(&s3542) {
        rt.tick();
        let s3548 = r233(rt, i, &p3547, a1, &t3544);
        acc3545.add(s3548);
      }
      acc3545.done()
    };
    let s3550 = zp::res(b0, &i.l[2]);
    let p3555 = zp::cat_path(a0, &i.k[2]);
    let s3549 = {
      let mut acc3553 = zp::Acc::new();
      for (h3551, t3552) in zp::groups(&s3550) {
        rt.tick();
        let s3556 = r204(rt, i, &p3555, a1, &t3552);
        acc3553.add(s3556);
      }
      acc3553.done()
    };
    let s3557 = zp::union(&s3541, &s3549);
    let res3540 = s3557;
    rt.leave();
    rt.keep(k3539, &res3540);
    res3540
}

fn r224(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3558 = rt.key(224);
    k3558.path(a0);
    k3558.space(rt, b0);
    if let Some(v) = rt.look(&k3558) {
        return v;
    }
    rt.enter();
    let s3561 = zp::res(b0, &i.l[1]);
    let p3566 = zp::cat_path(a0, &i.k[1]);
    let s3560 = {
      let mut acc3564 = zp::Acc::new();
      for (h3562, t3563) in zp::groups(&s3561) {
        rt.tick();
        let s3567 = r235(rt, i, &p3566, &t3563);
        acc3564.add(s3567);
      }
      acc3564.done()
    };
    let s3569 = zp::res(b0, &i.l[2]);
    let p3574 = zp::cat_path(a0, &i.k[2]);
    let s3568 = {
      let mut acc3572 = zp::Acc::new();
      for (h3570, t3571) in zp::groups(&s3569) {
        rt.tick();
        let s3575 = r236(rt, i, &p3574, &t3571);
        acc3572.add(s3575);
      }
      acc3572.done()
    };
    let s3576 = zp::union(&s3560, &s3568);
    let res3559 = s3576;
    rt.leave();
    rt.keep(k3558, &res3559);
    res3559
}

fn r225(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3577 = rt.key(225);
    k3577.path(a0);
    k3577.path(a1);
    k3577.path(a2);
    k3577.space(rt, b0);
    if let Some(v) = rt.look(&k3577) {
        return v;
    }
    rt.enter();
    let s3580 = zp::res(b0, &i.l[1]);
    let p3585 = zp::cat_path(a0, &i.k[1]);
    let s3579 = {
      let mut acc3583 = zp::Acc::new();
      for (h3581, t3582) in zp::groups(&s3580) {
        rt.tick();
        let s3586 = r237(rt, i, &p3585, a1, a2, &t3582);
        acc3583.add(s3586);
      }
      acc3583.done()
    };
    let s3588 = zp::res(b0, &i.l[2]);
    let p3593 = zp::cat_path(a0, &i.k[2]);
    let s3587 = {
      let mut acc3591 = zp::Acc::new();
      for (h3589, t3590) in zp::groups(&s3588) {
        rt.tick();
        let s3594 = r238(rt, i, &p3593, a1, a2, &t3590);
        acc3591.add(s3594);
      }
      acc3591.done()
    };
    let s3595 = zp::union(&s3579, &s3587);
    let res3578 = s3595;
    rt.leave();
    rt.keep(k3577, &res3578);
    res3578
}

fn r226(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3596 = rt.key(226);
    k3596.path(a0);
    k3596.path(a1);
    k3596.path(a2);
    k3596.space(rt, b0);
    if let Some(v) = rt.look(&k3596) {
        return v;
    }
    rt.enter();
    let s3599 = zp::res(b0, &i.l[1]);
    let p3604 = zp::cat_path(a0, &i.k[1]);
    let s3598 = {
      let mut acc3602 = zp::Acc::new();
      for (h3600, t3601) in zp::groups(&s3599) {
        rt.tick();
        let s3605 = r237(rt, i, &p3604, a1, a2, &t3601);
        acc3602.add(s3605);
      }
      acc3602.done()
    };
    let s3607 = zp::res(b0, &i.l[2]);
    let p3612 = zp::cat_path(a0, &i.k[2]);
    let s3606 = {
      let mut acc3610 = zp::Acc::new();
      for (h3608, t3609) in zp::groups(&s3607) {
        rt.tick();
        let s3613 = r208(rt, i, &p3612, a1, a2, &t3609);
        acc3610.add(s3613);
      }
      acc3610.done()
    };
    let s3614 = zp::union(&s3598, &s3606);
    let res3597 = s3614;
    rt.leave();
    rt.keep(k3596, &res3597);
    res3597
}

fn r227(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3615 = rt.key(227);
    k3615.path(a0);
    k3615.path(a1);
    k3615.path(a2);
    k3615.space(rt, b0);
    if let Some(v) = rt.look(&k3615) {
        return v;
    }
    rt.enter();
    let s3618 = zp::res(b0, &i.l[1]);
    let p3623 = zp::cat_path(a0, &i.k[1]);
    let s3617 = {
      let mut acc3621 = zp::Acc::new();
      for (h3619, t3620) in zp::groups(&s3618) {
        rt.tick();
        let s3624 = r239(rt, i, &p3623, a1, a2, &t3620);
        acc3621.add(s3624);
      }
      acc3621.done()
    };
    let s3626 = zp::res(b0, &i.l[2]);
    let p3631 = zp::cat_path(a0, &i.k[2]);
    let s3625 = {
      let mut acc3629 = zp::Acc::new();
      for (h3627, t3628) in zp::groups(&s3626) {
        rt.tick();
        let s3632 = r240(rt, i, &p3631, a1, a2, &t3628);
        acc3629.add(s3632);
      }
      acc3629.done()
    };
    let s3633 = zp::union(&s3617, &s3625);
    let res3616 = s3633;
    rt.leave();
    rt.keep(k3615, &res3616);
    res3616
}

fn r228(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3634 = rt.key(228);
    k3634.path(a0);
    k3634.path(a1);
    k3634.path(a2);
    k3634.space(rt, b0);
    if let Some(v) = rt.look(&k3634) {
        return v;
    }
    rt.enter();
    let s3637 = zp::res(b0, &i.l[1]);
    let p3642 = zp::cat_path(a0, &i.k[1]);
    let s3636 = {
      let mut acc3640 = zp::Acc::new();
      for (h3638, t3639) in zp::groups(&s3637) {
        rt.tick();
        let s3643 = r239(rt, i, &p3642, a1, a2, &t3639);
        acc3640.add(s3643);
      }
      acc3640.done()
    };
    let s3645 = zp::res(b0, &i.l[2]);
    let p3650 = zp::cat_path(a0, &i.k[2]);
    let s3644 = {
      let mut acc3648 = zp::Acc::new();
      for (h3646, t3647) in zp::groups(&s3645) {
        rt.tick();
        let s3651 = r212(rt, i, &p3650, a1, a2, &t3647);
        acc3648.add(s3651);
      }
      acc3648.done()
    };
    let s3652 = zp::union(&s3636, &s3644);
    let res3635 = s3652;
    rt.leave();
    rt.keep(k3634, &res3635);
    res3635
}

fn r229(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3653 = rt.key(229);
    k3653.path(a0);
    k3653.path(a1);
    k3653.path(a2);
    k3653.space(rt, b0);
    if let Some(v) = rt.look(&k3653) {
        return v;
    }
    rt.enter();
    let s3656 = zp::res(b0, &i.l[1]);
    let p3661 = zp::cat_path(a0, &i.k[1]);
    let s3655 = {
      let mut acc3659 = zp::Acc::new();
      for (h3657, t3658) in zp::groups(&s3656) {
        rt.tick();
        let s3662 = r241(rt, i, &p3661, a1, a2, &t3658);
        acc3659.add(s3662);
      }
      acc3659.done()
    };
    let s3664 = zp::res(b0, &i.l[2]);
    let p3669 = zp::cat_path(a0, &i.k[2]);
    let s3663 = {
      let mut acc3667 = zp::Acc::new();
      for (h3665, t3666) in zp::groups(&s3664) {
        rt.tick();
        let s3670 = r242(rt, i, &p3669, a1, a2, &t3666);
        acc3667.add(s3670);
      }
      acc3667.done()
    };
    let s3671 = zp::union(&s3655, &s3663);
    let res3654 = s3671;
    rt.leave();
    rt.keep(k3653, &res3654);
    res3654
}

fn r230(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3672 = rt.key(230);
    k3672.path(a0);
    k3672.path(a1);
    k3672.path(a2);
    k3672.space(rt, b0);
    if let Some(v) = rt.look(&k3672) {
        return v;
    }
    rt.enter();
    let s3675 = zp::res(b0, &i.l[1]);
    let p3680 = zp::cat_path(a0, &i.k[1]);
    let s3674 = {
      let mut acc3678 = zp::Acc::new();
      for (h3676, t3677) in zp::groups(&s3675) {
        rt.tick();
        let s3681 = r241(rt, i, &p3680, a1, a2, &t3677);
        acc3678.add(s3681);
      }
      acc3678.done()
    };
    let s3683 = zp::res(b0, &i.l[2]);
    let p3688 = zp::cat_path(a0, &i.k[2]);
    let s3682 = {
      let mut acc3686 = zp::Acc::new();
      for (h3684, t3685) in zp::groups(&s3683) {
        rt.tick();
        let s3689 = r216(rt, i, &p3688, a1, a2, &t3685);
        acc3686.add(s3689);
      }
      acc3686.done()
    };
    let s3690 = zp::union(&s3674, &s3682);
    let res3673 = s3690;
    rt.leave();
    rt.keep(k3672, &res3673);
    res3673
}

fn r231(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3691 = rt.key(231);
    k3691.path(a0);
    k3691.path(a1);
    k3691.path(a2);
    k3691.space(rt, b0);
    if let Some(v) = rt.look(&k3691) {
        return v;
    }
    rt.enter();
    let s3694 = zp::res(b0, &i.l[1]);
    let p3699 = zp::cat_path(a0, &i.k[1]);
    let s3693 = {
      let mut acc3697 = zp::Acc::new();
      for (h3695, t3696) in zp::groups(&s3694) {
        rt.tick();
        let s3700 = r243(rt, i, &p3699, a1, a2, &t3696);
        acc3697.add(s3700);
      }
      acc3697.done()
    };
    let s3702 = zp::res(b0, &i.l[2]);
    let p3707 = zp::cat_path(a0, &i.k[2]);
    let s3701 = {
      let mut acc3705 = zp::Acc::new();
      for (h3703, t3704) in zp::groups(&s3702) {
        rt.tick();
        let s3708 = r244(rt, i, &p3707, a1, a2, &t3704);
        acc3705.add(s3708);
      }
      acc3705.done()
    };
    let s3709 = zp::union(&s3693, &s3701);
    let res3692 = s3709;
    rt.leave();
    rt.keep(k3691, &res3692);
    res3692
}

fn r232(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3710 = rt.key(232);
    k3710.path(a0);
    k3710.path(a1);
    k3710.path(a2);
    k3710.space(rt, b0);
    if let Some(v) = rt.look(&k3710) {
        return v;
    }
    rt.enter();
    let s3713 = zp::res(b0, &i.l[1]);
    let p3718 = zp::cat_path(a0, &i.k[1]);
    let s3712 = {
      let mut acc3716 = zp::Acc::new();
      for (h3714, t3715) in zp::groups(&s3713) {
        rt.tick();
        let s3719 = r243(rt, i, &p3718, a1, a2, &t3715);
        acc3716.add(s3719);
      }
      acc3716.done()
    };
    let s3721 = zp::res(b0, &i.l[2]);
    let p3726 = zp::cat_path(a0, &i.k[2]);
    let s3720 = {
      let mut acc3724 = zp::Acc::new();
      for (h3722, t3723) in zp::groups(&s3721) {
        rt.tick();
        let s3727 = r220(rt, i, &p3726, a1, a2, &t3723);
        acc3724.add(s3727);
      }
      acc3724.done()
    };
    let s3728 = zp::union(&s3712, &s3720);
    let res3711 = s3728;
    rt.leave();
    rt.keep(k3710, &res3711);
    res3711
}

fn r233(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3729 = rt.key(233);
    k3729.path(a0);
    k3729.path(a1);
    k3729.space(rt, b0);
    if let Some(v) = rt.look(&k3729) {
        return v;
    }
    rt.enter();
    let s3732 = zp::res(b0, &i.l[2]);
    let p3737 = zp::cat_path(a0, &i.k[2]);
    let s3731 = {
      let mut acc3735 = zp::Acc::new();
      for (h3733, t3734) in zp::groups(&s3732) {
        rt.tick();
        let s3738 = r245(rt, i, &p3737, a1, &t3734);
        acc3735.add(s3738);
      }
      acc3735.done()
    };
    let res3730 = s3731;
    rt.leave();
    rt.keep(k3729, &res3730);
    res3730
}

fn r234(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3739 = rt.key(234);
    k3739.path(a0);
    k3739.path(a1);
    k3739.space(rt, b0);
    if let Some(v) = rt.look(&k3739) {
        return v;
    }
    rt.enter();
    let s3742 = zp::res(b0, &i.l[2]);
    let p3747 = zp::cat_path(a0, &i.k[2]);
    let s3741 = {
      let mut acc3745 = zp::Acc::new();
      for (h3743, t3744) in zp::groups(&s3742) {
        rt.tick();
        let s3748 = r204(rt, i, &p3747, a1, &t3744);
        acc3745.add(s3748);
      }
      acc3745.done()
    };
    let res3740 = s3741;
    rt.leave();
    rt.keep(k3739, &res3740);
    res3740
}

fn r235(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3749 = rt.key(235);
    k3749.path(a0);
    k3749.space(rt, b0);
    if let Some(v) = rt.look(&k3749) {
        return v;
    }
    rt.enter();
    let s3752 = zp::res(b0, &i.l[1]);
    let p3757 = zp::cat_path(a0, &i.k[1]);
    let s3751 = {
      let mut acc3755 = zp::Acc::new();
      for (h3753, t3754) in zp::groups(&s3752) {
        rt.tick();
        let s3758 = r246(rt, i, &p3757, &t3754);
        acc3755.add(s3758);
      }
      acc3755.done()
    };
    let s3760 = zp::res(b0, &i.l[2]);
    let p3765 = zp::cat_path(a0, &i.k[2]);
    let s3759 = {
      let mut acc3763 = zp::Acc::new();
      for (h3761, t3762) in zp::groups(&s3760) {
        rt.tick();
        let s3766 = r247(rt, i, &p3765, &t3762);
        acc3763.add(s3766);
      }
      acc3763.done()
    };
    let s3767 = zp::union(&s3751, &s3759);
    let res3750 = s3767;
    rt.leave();
    rt.keep(k3749, &res3750);
    res3750
}

fn r236(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3768 = rt.key(236);
    k3768.path(a0);
    k3768.space(rt, b0);
    if let Some(v) = rt.look(&k3768) {
        return v;
    }
    rt.enter();
    let s3771 = zp::res(b0, &i.l[1]);
    let p3776 = zp::cat_path(a0, &i.k[1]);
    let s3770 = {
      let mut acc3774 = zp::Acc::new();
      for (h3772, t3773) in zp::groups(&s3771) {
        rt.tick();
        let s3777 = r246(rt, i, &p3776, &t3773);
        acc3774.add(s3777);
      }
      acc3774.done()
    };
    let s3779 = zp::res(b0, &i.l[2]);
    let p3784 = zp::cat_path(a0, &i.k[2]);
    let s3778 = {
      let mut acc3782 = zp::Acc::new();
      for (h3780, t3781) in zp::groups(&s3779) {
        rt.tick();
        let s3785 = r248(rt, i, &p3784, &t3781);
        acc3782.add(s3785);
      }
      acc3782.done()
    };
    let s3786 = zp::union(&s3770, &s3778);
    let res3769 = s3786;
    rt.leave();
    rt.keep(k3768, &res3769);
    res3769
}

fn r237(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3787 = rt.key(237);
    k3787.path(a0);
    k3787.path(a1);
    k3787.path(a2);
    k3787.space(rt, b0);
    if let Some(v) = rt.look(&k3787) {
        return v;
    }
    rt.enter();
    let s3790 = zp::res(b0, &i.l[2]);
    let p3795 = zp::cat_path(a0, &i.k[2]);
    let s3789 = {
      let mut acc3793 = zp::Acc::new();
      for (h3791, t3792) in zp::groups(&s3790) {
        rt.tick();
        let s3796 = r249(rt, i, &p3795, a1, a2, &t3792);
        acc3793.add(s3796);
      }
      acc3793.done()
    };
    let res3788 = s3789;
    rt.leave();
    rt.keep(k3787, &res3788);
    res3788
}

fn r238(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3797 = rt.key(238);
    k3797.path(a0);
    k3797.path(a1);
    k3797.path(a2);
    k3797.space(rt, b0);
    if let Some(v) = rt.look(&k3797) {
        return v;
    }
    rt.enter();
    let s3800 = zp::res(b0, &i.l[2]);
    let p3805 = zp::cat_path(a0, &i.k[2]);
    let s3799 = {
      let mut acc3803 = zp::Acc::new();
      for (h3801, t3802) in zp::groups(&s3800) {
        rt.tick();
        let s3806 = r208(rt, i, &p3805, a1, a2, &t3802);
        acc3803.add(s3806);
      }
      acc3803.done()
    };
    let res3798 = s3799;
    rt.leave();
    rt.keep(k3797, &res3798);
    res3798
}

fn r239(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3807 = rt.key(239);
    k3807.path(a0);
    k3807.path(a1);
    k3807.path(a2);
    k3807.space(rt, b0);
    if let Some(v) = rt.look(&k3807) {
        return v;
    }
    rt.enter();
    let s3810 = zp::res(b0, &i.l[2]);
    let p3815 = zp::cat_path(a0, &i.k[2]);
    let s3809 = {
      let mut acc3813 = zp::Acc::new();
      for (h3811, t3812) in zp::groups(&s3810) {
        rt.tick();
        let s3816 = r250(rt, i, &p3815, a1, a2, &t3812);
        acc3813.add(s3816);
      }
      acc3813.done()
    };
    let res3808 = s3809;
    rt.leave();
    rt.keep(k3807, &res3808);
    res3808
}

fn r240(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3817 = rt.key(240);
    k3817.path(a0);
    k3817.path(a1);
    k3817.path(a2);
    k3817.space(rt, b0);
    if let Some(v) = rt.look(&k3817) {
        return v;
    }
    rt.enter();
    let s3820 = zp::res(b0, &i.l[2]);
    let p3825 = zp::cat_path(a0, &i.k[2]);
    let s3819 = {
      let mut acc3823 = zp::Acc::new();
      for (h3821, t3822) in zp::groups(&s3820) {
        rt.tick();
        let s3826 = r212(rt, i, &p3825, a1, a2, &t3822);
        acc3823.add(s3826);
      }
      acc3823.done()
    };
    let res3818 = s3819;
    rt.leave();
    rt.keep(k3817, &res3818);
    res3818
}

fn r241(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3827 = rt.key(241);
    k3827.path(a0);
    k3827.path(a1);
    k3827.path(a2);
    k3827.space(rt, b0);
    if let Some(v) = rt.look(&k3827) {
        return v;
    }
    rt.enter();
    let s3830 = zp::res(b0, &i.l[2]);
    let p3835 = zp::cat_path(a0, &i.k[2]);
    let s3829 = {
      let mut acc3833 = zp::Acc::new();
      for (h3831, t3832) in zp::groups(&s3830) {
        rt.tick();
        let s3836 = r251(rt, i, &p3835, a1, a2, &t3832);
        acc3833.add(s3836);
      }
      acc3833.done()
    };
    let res3828 = s3829;
    rt.leave();
    rt.keep(k3827, &res3828);
    res3828
}

fn r242(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3837 = rt.key(242);
    k3837.path(a0);
    k3837.path(a1);
    k3837.path(a2);
    k3837.space(rt, b0);
    if let Some(v) = rt.look(&k3837) {
        return v;
    }
    rt.enter();
    let s3840 = zp::res(b0, &i.l[2]);
    let p3845 = zp::cat_path(a0, &i.k[2]);
    let s3839 = {
      let mut acc3843 = zp::Acc::new();
      for (h3841, t3842) in zp::groups(&s3840) {
        rt.tick();
        let s3846 = r216(rt, i, &p3845, a1, a2, &t3842);
        acc3843.add(s3846);
      }
      acc3843.done()
    };
    let res3838 = s3839;
    rt.leave();
    rt.keep(k3837, &res3838);
    res3838
}

fn r243(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3847 = rt.key(243);
    k3847.path(a0);
    k3847.path(a1);
    k3847.path(a2);
    k3847.space(rt, b0);
    if let Some(v) = rt.look(&k3847) {
        return v;
    }
    rt.enter();
    let s3850 = zp::res(b0, &i.l[2]);
    let p3855 = zp::cat_path(a0, &i.k[2]);
    let s3849 = {
      let mut acc3853 = zp::Acc::new();
      for (h3851, t3852) in zp::groups(&s3850) {
        rt.tick();
        let s3856 = r252(rt, i, &p3855, a1, a2, &t3852);
        acc3853.add(s3856);
      }
      acc3853.done()
    };
    let res3848 = s3849;
    rt.leave();
    rt.keep(k3847, &res3848);
    res3848
}

fn r244(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3857 = rt.key(244);
    k3857.path(a0);
    k3857.path(a1);
    k3857.path(a2);
    k3857.space(rt, b0);
    if let Some(v) = rt.look(&k3857) {
        return v;
    }
    rt.enter();
    let s3860 = zp::res(b0, &i.l[2]);
    let p3865 = zp::cat_path(a0, &i.k[2]);
    let s3859 = {
      let mut acc3863 = zp::Acc::new();
      for (h3861, t3862) in zp::groups(&s3860) {
        rt.tick();
        let s3866 = r220(rt, i, &p3865, a1, a2, &t3862);
        acc3863.add(s3866);
      }
      acc3863.done()
    };
    let res3858 = s3859;
    rt.leave();
    rt.keep(k3857, &res3858);
    res3858
}

fn r245(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3867 = rt.key(245);
    k3867.path(a0);
    k3867.path(a1);
    k3867.space(rt, b0);
    if let Some(v) = rt.look(&k3867) {
        return v;
    }
    rt.enter();
    let s3870 = zp::res(b0, &i.l[2]);
    let p3875 = zp::cat_path(a0, &i.k[2]);
    let s3869 = {
      let mut acc3873 = zp::Acc::new();
      for (h3871, t3872) in zp::groups(&s3870) {
        rt.tick();
        let s3876 = r204(rt, i, &p3875, a1, &t3872);
        acc3873.add(s3876);
      }
      acc3873.done()
    };
    let res3868 = s3869;
    rt.leave();
    rt.keep(k3867, &res3868);
    res3868
}

fn r246(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3877 = rt.key(246);
    k3877.path(a0);
    k3877.space(rt, b0);
    if let Some(v) = rt.look(&k3877) {
        return v;
    }
    rt.enter();
    let s3880 = zp::res(b0, &i.l[1]);
    let p3885 = zp::cat_path(a0, &i.k[1]);
    let s3879 = {
      let mut acc3883 = zp::Acc::new();
      for (h3881, t3882) in zp::groups(&s3880) {
        rt.tick();
        let s3886 = r253(rt, i, &p3885, &t3882);
        acc3883.add(s3886);
      }
      acc3883.done()
    };
    let s3888 = zp::res(b0, &i.l[2]);
    let p3893 = zp::cat_path(a0, &i.k[2]);
    let s3887 = {
      let mut acc3891 = zp::Acc::new();
      for (h3889, t3890) in zp::groups(&s3888) {
        rt.tick();
        let s3894 = r254(rt, i, &p3893, &t3890);
        acc3891.add(s3894);
      }
      acc3891.done()
    };
    let s3895 = zp::union(&s3879, &s3887);
    let res3878 = s3895;
    rt.leave();
    rt.keep(k3877, &res3878);
    res3878
}

fn r247(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3896 = rt.key(247);
    k3896.path(a0);
    k3896.space(rt, b0);
    if let Some(v) = rt.look(&k3896) {
        return v;
    }
    rt.enter();
    let s3899 = zp::res(b0, &i.l[1]);
    let p3904 = zp::cat_path(a0, &i.k[1]);
    let s3898 = {
      let mut acc3902 = zp::Acc::new();
      for (h3900, t3901) in zp::groups(&s3899) {
        rt.tick();
        let s3905 = r253(rt, i, &p3904, &t3901);
        acc3902.add(s3905);
      }
      acc3902.done()
    };
    let s3907 = zp::res(b0, &i.l[2]);
    let p3912 = zp::cat_path(a0, &i.k[2]);
    let s3906 = {
      let mut acc3910 = zp::Acc::new();
      for (h3908, t3909) in zp::groups(&s3907) {
        rt.tick();
        let s3913 = r248(rt, i, &p3912, &t3909);
        acc3910.add(s3913);
      }
      acc3910.done()
    };
    let s3914 = zp::union(&s3898, &s3906);
    let res3897 = s3914;
    rt.leave();
    rt.keep(k3896, &res3897);
    res3897
}

fn r248(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s3917 = zp::single(a0);
    let res3916 = s3917;
    res3916
}

fn r249(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3918 = rt.key(248);
    k3918.path(a0);
    k3918.path(a1);
    k3918.path(a2);
    k3918.space(rt, b0);
    if let Some(v) = rt.look(&k3918) {
        return v;
    }
    rt.enter();
    let s3921 = zp::res(b0, &i.l[2]);
    let p3926 = zp::cat_path(a0, &i.k[2]);
    let s3920 = {
      let mut acc3924 = zp::Acc::new();
      for (h3922, t3923) in zp::groups(&s3921) {
        rt.tick();
        let s3927 = r208(rt, i, &p3926, a1, a2, &t3923);
        acc3924.add(s3927);
      }
      acc3924.done()
    };
    let res3919 = s3920;
    rt.leave();
    rt.keep(k3918, &res3919);
    res3919
}

fn r250(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3928 = rt.key(249);
    k3928.path(a0);
    k3928.path(a1);
    k3928.path(a2);
    k3928.space(rt, b0);
    if let Some(v) = rt.look(&k3928) {
        return v;
    }
    rt.enter();
    let s3931 = zp::res(b0, &i.l[2]);
    let p3936 = zp::cat_path(a0, &i.k[2]);
    let s3930 = {
      let mut acc3934 = zp::Acc::new();
      for (h3932, t3933) in zp::groups(&s3931) {
        rt.tick();
        let s3937 = r212(rt, i, &p3936, a1, a2, &t3933);
        acc3934.add(s3937);
      }
      acc3934.done()
    };
    let res3929 = s3930;
    rt.leave();
    rt.keep(k3928, &res3929);
    res3929
}

fn r251(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3938 = rt.key(250);
    k3938.path(a0);
    k3938.path(a1);
    k3938.path(a2);
    k3938.space(rt, b0);
    if let Some(v) = rt.look(&k3938) {
        return v;
    }
    rt.enter();
    let s3941 = zp::res(b0, &i.l[2]);
    let p3946 = zp::cat_path(a0, &i.k[2]);
    let s3940 = {
      let mut acc3944 = zp::Acc::new();
      for (h3942, t3943) in zp::groups(&s3941) {
        rt.tick();
        let s3947 = r216(rt, i, &p3946, a1, a2, &t3943);
        acc3944.add(s3947);
      }
      acc3944.done()
    };
    let res3939 = s3940;
    rt.leave();
    rt.keep(k3938, &res3939);
    res3939
}

fn r252(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3948 = rt.key(251);
    k3948.path(a0);
    k3948.path(a1);
    k3948.path(a2);
    k3948.space(rt, b0);
    if let Some(v) = rt.look(&k3948) {
        return v;
    }
    rt.enter();
    let s3951 = zp::res(b0, &i.l[2]);
    let p3956 = zp::cat_path(a0, &i.k[2]);
    let s3950 = {
      let mut acc3954 = zp::Acc::new();
      for (h3952, t3953) in zp::groups(&s3951) {
        rt.tick();
        let s3957 = r220(rt, i, &p3956, a1, a2, &t3953);
        acc3954.add(s3957);
      }
      acc3954.done()
    };
    let res3949 = s3950;
    rt.leave();
    rt.keep(k3948, &res3949);
    res3949
}

fn r253(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3958 = rt.key(252);
    k3958.path(a0);
    k3958.space(rt, b0);
    if let Some(v) = rt.look(&k3958) {
        return v;
    }
    rt.enter();
    let s3961 = zp::res(b0, &i.l[1]);
    let p3966 = zp::cat_path(a0, &i.k[1]);
    let s3960 = {
      let mut acc3964 = zp::Acc::new();
      for (h3962, t3963) in zp::groups(&s3961) {
        rt.tick();
        let s3967 = r255(rt, i, &p3966, &t3963);
        acc3964.add(s3967);
      }
      acc3964.done()
    };
    let s3969 = zp::res(b0, &i.l[2]);
    let p3974 = zp::cat_path(a0, &i.k[2]);
    let s3968 = {
      let mut acc3972 = zp::Acc::new();
      for (h3970, t3971) in zp::groups(&s3969) {
        rt.tick();
        let s3975 = r256(rt, i, &p3974, &t3971);
        acc3972.add(s3975);
      }
      acc3972.done()
    };
    let s3976 = zp::union(&s3960, &s3968);
    let res3959 = s3976;
    rt.leave();
    rt.keep(k3958, &res3959);
    res3959
}

fn r254(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3977 = rt.key(253);
    k3977.path(a0);
    k3977.space(rt, b0);
    if let Some(v) = rt.look(&k3977) {
        return v;
    }
    rt.enter();
    let s3980 = zp::res(b0, &i.l[1]);
    let p3985 = zp::cat_path(a0, &i.k[1]);
    let s3979 = {
      let mut acc3983 = zp::Acc::new();
      for (h3981, t3982) in zp::groups(&s3980) {
        rt.tick();
        let s3986 = r255(rt, i, &p3985, &t3982);
        acc3983.add(s3986);
      }
      acc3983.done()
    };
    let s3988 = zp::res(b0, &i.l[2]);
    let p3993 = zp::cat_path(a0, &i.k[2]);
    let s3987 = {
      let mut acc3991 = zp::Acc::new();
      for (h3989, t3990) in zp::groups(&s3988) {
        rt.tick();
        let s3994 = r248(rt, i, &p3993, &t3990);
        acc3991.add(s3994);
      }
      acc3991.done()
    };
    let s3995 = zp::union(&s3979, &s3987);
    let res3978 = s3995;
    rt.leave();
    rt.keep(k3977, &res3978);
    res3978
}

fn r255(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3996 = rt.key(254);
    k3996.path(a0);
    k3996.space(rt, b0);
    if let Some(v) = rt.look(&k3996) {
        return v;
    }
    rt.enter();
    let s3999 = zp::res(b0, &i.l[2]);
    let p4004 = zp::cat_path(a0, &i.k[2]);
    let s3998 = {
      let mut acc4002 = zp::Acc::new();
      for (h4000, t4001) in zp::groups(&s3999) {
        rt.tick();
        let s4005 = r257(rt, i, &p4004, &t4001);
        acc4002.add(s4005);
      }
      acc4002.done()
    };
    let res3997 = s3998;
    rt.leave();
    rt.keep(k3996, &res3997);
    res3997
}

fn r256(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4006 = rt.key(255);
    k4006.path(a0);
    k4006.space(rt, b0);
    if let Some(v) = rt.look(&k4006) {
        return v;
    }
    rt.enter();
    let s4009 = zp::res(b0, &i.l[2]);
    let p4014 = zp::cat_path(a0, &i.k[2]);
    let s4008 = {
      let mut acc4012 = zp::Acc::new();
      for (h4010, t4011) in zp::groups(&s4009) {
        rt.tick();
        let s4015 = r248(rt, i, &p4014, &t4011);
        acc4012.add(s4015);
      }
      acc4012.done()
    };
    let res4007 = s4008;
    rt.leave();
    rt.keep(k4006, &res4007);
    res4007
}

fn r257(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k4016 = rt.key(256);
    k4016.path(a0);
    k4016.space(rt, b0);
    if let Some(v) = rt.look(&k4016) {
        return v;
    }
    rt.enter();
    let s4019 = zp::res(b0, &i.l[2]);
    let p4024 = zp::cat_path(a0, &i.k[2]);
    let s4018 = {
      let mut acc4022 = zp::Acc::new();
      for (h4020, t4021) in zp::groups(&s4019) {
        rt.tick();
        let s4025 = r248(rt, i, &p4024, &t4021);
        acc4022.add(s4025);
      }
      acc4022.done()
    };
    let res4017 = s4018;
    rt.leave();
    rt.keep(k4016, &res4017);
    res4017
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
// inputs: K 15, L 16, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f9c8169164b278209fce", run: p0::run, consts: 15, lits: 16, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
