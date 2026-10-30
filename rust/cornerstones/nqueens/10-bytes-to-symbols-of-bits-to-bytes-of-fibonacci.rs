// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 72b2a720d545dec29e6a
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00.01.01"
//   K[2] = "00"
//   K[3] = "01"
//   K[4] = "00.00.00.01.01"
//   K[5] = "00.00.01.01"
//   K[6] = "00.01.00.01.01"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 1 paths
//   L[3] = a literal, 16 paths
//   L[4] = a literal, 10 paths
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--no-memo | --counts | --check]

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
    let s10 = zp::res(b0, &i.l[1]);
    let p15 = zp::cat_path(a0, &i.k[2]);
    let s9 = {
      let mut acc13 = zp::Acc::new();
      for (h11, t12) in zp::groups(&s10) {
        rt.tick();
        let s16 = r0(rt, i, &p15, &t12);
        acc13.add(s16);
      }
      acc13.done()
    };
    let s18 = zp::res(b0, &i.l[2]);
    let p23 = zp::cat_path(a0, &i.k[3]);
    let s17 = {
      let mut acc21 = zp::Acc::new();
      for (h19, t20) in zp::groups(&s18) {
        rt.tick();
        let s24 = r4(rt, i, &p23, &t20);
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
    let s29 = zp::res(b0, &i.l[1]);
    let p34 = zp::cat_path(a0, &i.k[2]);
    let s28 = {
      let mut acc32 = zp::Acc::new();
      for (h30, t31) in zp::groups(&s29) {
        rt.tick();
        let s35 = r1(rt, i, &p34, &t31);
        acc32.add(s35);
      }
      acc32.done()
    };
    let s37 = zp::res(b0, &i.l[2]);
    let p42 = zp::cat_path(a0, &i.k[3]);
    let s36 = {
      let mut acc40 = zp::Acc::new();
      for (h38, t39) in zp::groups(&s37) {
        rt.tick();
        let s43 = r5(rt, i, &p42, &t39);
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
    let s48 = zp::res(b0, &i.l[1]);
    let p53 = zp::cat_path(a0, &i.k[2]);
    let s47 = {
      let mut acc51 = zp::Acc::new();
      for (h49, t50) in zp::groups(&s48) {
        rt.tick();
        let s54 = r2(rt, i, &p53, &t50);
        acc51.add(s54);
      }
      acc51.done()
    };
    let s56 = zp::res(b0, &i.l[2]);
    let p61 = zp::cat_path(a0, &i.k[3]);
    let s55 = {
      let mut acc59 = zp::Acc::new();
      for (h57, t58) in zp::groups(&s56) {
        rt.tick();
        let s62 = r6(rt, i, &p61, &t58);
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

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k64 = rt.key(4);
    k64.path(a0);
    k64.space(rt, b0);
    if let Some(v) = rt.look(&k64) {
        return v;
    }
    rt.enter();
    let s67 = zp::res(b0, &i.l[1]);
    let p68 = zp::cat_path(a0, &i.k[2]);
    let s66 = {
      let mut acc71 = zp::Acc::new();
      for (h69, t70) in zp::groups(&s67) {
        rt.tick();
        let mut k73 = rt.key(0xaefe45ab543c3442);
        k73.byte(h69);
        k73.space(rt, &t70);
        k73.path(&p68);
        let r72 = match rt.look(&k73) {
          Some(v) => v,
          None => {
            let s74 = r3(rt, i, &p68, &t70);
            let v = s74;
            rt.keep(k73, &v);
            v
          }
        };
        acc71.add(r72);
      }
      acc71.done()
    };
    let s76 = zp::res(b0, &i.l[2]);
    let p77 = zp::cat_path(a0, &i.k[3]);
    let s75 = {
      let mut acc80 = zp::Acc::new();
      for (h78, t79) in zp::groups(&s76) {
        rt.tick();
        let mut k82 = rt.key(0x254e3e6bec4f8ad8);
        k82.byte(h78);
        k82.space(rt, &t79);
        k82.path(&p77);
        let r81 = match rt.look(&k82) {
          Some(v) => v,
          None => {
            let s83 = r7(rt, i, &p77, &t79);
            let v = s83;
            rt.keep(k82, &v);
            v
          }
        };
        acc80.add(r81);
      }
      acc80.done()
    };
    let s84 = zp::union(&s66, &s75);
    let res65 = s84;
    rt.leave();
    rt.keep(k64, &res65);
    res65
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k85 = rt.key(5);
    k85.path(a0);
    k85.space(rt, b0);
    if let Some(v) = rt.look(&k85) {
        return v;
    }
    rt.enter();
    let s88 = zp::res(b0, &i.l[1]);
    let p93 = zp::cat_path(a0, &i.k[2]);
    let s87 = {
      let mut acc91 = zp::Acc::new();
      for (h89, t90) in zp::groups(&s88) {
        rt.tick();
        let s94 = r0(rt, i, &p93, &t90);
        acc91.add(s94);
      }
      acc91.done()
    };
    let s96 = zp::res(b0, &i.l[2]);
    let p101 = zp::cat_path(a0, &i.k[3]);
    let s95 = {
      let mut acc99 = zp::Acc::new();
      for (h97, t98) in zp::groups(&s96) {
        rt.tick();
        let s102 = r8(rt, i, &p101, &t98);
        acc99.add(s102);
      }
      acc99.done()
    };
    let s103 = zp::union(&s87, &s95);
    let res86 = s103;
    rt.leave();
    rt.keep(k85, &res86);
    res86
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k104 = rt.key(6);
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
        let s113 = r1(rt, i, &p112, &t109);
        acc110.add(s113);
      }
      acc110.done()
    };
    let s115 = zp::res(b0, &i.l[2]);
    let p120 = zp::cat_path(a0, &i.k[3]);
    let s114 = {
      let mut acc118 = zp::Acc::new();
      for (h116, t117) in zp::groups(&s115) {
        rt.tick();
        let s121 = r9(rt, i, &p120, &t117);
        acc118.add(s121);
      }
      acc118.done()
    };
    let s122 = zp::union(&s106, &s114);
    let res105 = s122;
    rt.leave();
    rt.keep(k104, &res105);
    res105
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k123 = rt.key(7);
    k123.path(a0);
    k123.space(rt, b0);
    if let Some(v) = rt.look(&k123) {
        return v;
    }
    rt.enter();
    let s126 = zp::res(b0, &i.l[1]);
    let p131 = zp::cat_path(a0, &i.k[2]);
    let s125 = {
      let mut acc129 = zp::Acc::new();
      for (h127, t128) in zp::groups(&s126) {
        rt.tick();
        let s132 = r2(rt, i, &p131, &t128);
        acc129.add(s132);
      }
      acc129.done()
    };
    let s134 = zp::res(b0, &i.l[2]);
    let p139 = zp::cat_path(a0, &i.k[3]);
    let s133 = {
      let mut acc137 = zp::Acc::new();
      for (h135, t136) in zp::groups(&s134) {
        rt.tick();
        let s140 = r10(rt, i, &p139, &t136);
        acc137.add(s140);
      }
      acc137.done()
    };
    let s141 = zp::union(&s125, &s133);
    let res124 = s141;
    rt.leave();
    rt.keep(k123, &res124);
    res124
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k142 = rt.key(8);
    k142.path(a0);
    k142.space(rt, b0);
    if let Some(v) = rt.look(&k142) {
        return v;
    }
    rt.enter();
    let s145 = zp::res(b0, &i.l[1]);
    let p146 = zp::cat_path(a0, &i.k[2]);
    let s144 = {
      let mut acc149 = zp::Acc::new();
      for (h147, t148) in zp::groups(&s145) {
        rt.tick();
        let mut k151 = rt.key(0xbedf08445e141b0f);
        k151.byte(h147);
        k151.space(rt, &t148);
        k151.path(&p146);
        let r150 = match rt.look(&k151) {
          Some(v) => v,
          None => {
            let s152 = r3(rt, i, &p146, &t148);
            let v = s152;
            rt.keep(k151, &v);
            v
          }
        };
        acc149.add(r150);
      }
      acc149.done()
    };
    let s154 = zp::res(b0, &i.l[2]);
    let p155 = zp::cat_path(a0, &i.k[3]);
    let s153 = {
      let mut acc158 = zp::Acc::new();
      for (h156, t157) in zp::groups(&s154) {
        rt.tick();
        let mut k160 = rt.key(0xbfae9e7b399cddd7);
        k160.byte(h156);
        k160.space(rt, &t157);
        k160.path(&p155);
        let r159 = match rt.look(&k160) {
          Some(v) => v,
          None => {
            let s161 = r11(rt, i, &p155, &t157);
            let v = s161;
            rt.keep(k160, &v);
            v
          }
        };
        acc158.add(r159);
      }
      acc158.done()
    };
    let s162 = zp::union(&s144, &s153);
    let res143 = s162;
    rt.leave();
    rt.keep(k142, &res143);
    res143
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k163 = rt.key(9);
    k163.path(a0);
    k163.space(rt, b0);
    if let Some(v) = rt.look(&k163) {
        return v;
    }
    rt.enter();
    let s165 = r12(rt, i, a0, &i.k[4], &i.k[1]);
    let s166 = zp::wrap(&s165, &i.k[0]);
    let s167 = zp::wrap(&s166, a0);
    let res164 = s167;
    rt.leave();
    rt.keep(k163, &res164);
    res164
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k168 = rt.key(10);
    k168.path(a0);
    k168.space(rt, b0);
    if let Some(v) = rt.look(&k168) {
        return v;
    }
    rt.enter();
    let s170 = zp::unwrap(&i.l[0], &i.k[1]);
    let s171 = zp::unwrap(b0, &i.k[5]);
    let s172 = zp::sub(&s170, &s171);
    let s173 = r13(rt, i, &i.k[0], a0, &s172, b0);
    let res169 = s173;
    rt.leave();
    rt.keep(k168, &res169);
    res169
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k174 = rt.key(11);
    k174.path(a0);
    k174.space(rt, b0);
    if let Some(v) = rt.look(&k174) {
        return v;
    }
    rt.enter();
    let s176 = r14(rt, i, &i.k[0], a0, b0);
    let res175 = s176;
    rt.leave();
    rt.keep(k174, &res175);
    res175
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k177 = rt.key(12);
    k177.path(a0);
    k177.space(rt, b0);
    if let Some(v) = rt.look(&k177) {
        return v;
    }
    rt.enter();
    let s179 = r15(rt, i, &i.k[0], a0, b0);
    let res178 = s179;
    rt.leave();
    rt.keep(k177, &res178);
    res178
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    let mut k180 = rt.key(13);
    k180.path(a0);
    k180.path(a1);
    k180.path(a2);
    if let Some(v) = rt.look(&k180) {
        return v;
    }
    rt.enter();
    let s182 = zp::unwrap(&i.l[0], a2);
    let s183 = r16(rt, i, &i.k[0], a1, a0, &s182);
    let s184 = zp::cat(&s182, &s182);
    let s185 = zp::inter(&s183, &s184);
    let res181 = s185;
    rt.leave();
    rt.keep(k180, &res181);
    res181
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k186 = rt.key(14);
    k186.path(a0);
    k186.path(a1);
    k186.space(rt, b0);
    k186.space(rt, b1);
    if let Some(v) = rt.look(&k186) {
        return v;
    }
    rt.enter();
    let s189 = zp::res(b0, &i.l[1]);
    let p194 = zp::cat_path(a0, &i.k[2]);
    let s188 = {
      let mut acc192 = zp::Acc::new();
      for (h190, t191) in zp::groups(&s189) {
        rt.tick();
        let s195 = r13(rt, i, &p194, a1, &t191, b1);
        acc192.add(s195);
      }
      acc192.done()
    };
    let s197 = zp::res(b0, &i.l[2]);
    let p202 = zp::cat_path(a0, &i.k[3]);
    let s196 = {
      let mut acc200 = zp::Acc::new();
      for (h198, t199) in zp::groups(&s197) {
        rt.tick();
        let s203 = r17(rt, i, &p202, a1, &t199, b1);
        acc200.add(s203);
      }
      acc200.done()
    };
    let s204 = zp::union(&s188, &s196);
    let res187 = s204;
    rt.leave();
    rt.keep(k186, &res187);
    res187
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k205 = rt.key(15);
    k205.path(a0);
    k205.path(a1);
    k205.space(rt, b0);
    if let Some(v) = rt.look(&k205) {
        return v;
    }
    rt.enter();
    let s208 = zp::res(b0, &i.l[1]);
    let p213 = zp::cat_path(a0, &i.k[2]);
    let s207 = {
      let mut acc211 = zp::Acc::new();
      for (h209, t210) in zp::groups(&s208) {
        rt.tick();
        let s214 = r14(rt, i, &p213, a1, &t210);
        acc211.add(s214);
      }
      acc211.done()
    };
    let s216 = zp::res(b0, &i.l[2]);
    let p221 = zp::cat_path(a0, &i.k[3]);
    let s215 = {
      let mut acc219 = zp::Acc::new();
      for (h217, t218) in zp::groups(&s216) {
        rt.tick();
        let s222 = r18(rt, i, &p221, a1, &t218);
        acc219.add(s222);
      }
      acc219.done()
    };
    let s223 = zp::union(&s207, &s215);
    let res206 = s223;
    rt.leave();
    rt.keep(k205, &res206);
    res206
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k224 = rt.key(16);
    k224.path(a0);
    k224.path(a1);
    k224.space(rt, b0);
    if let Some(v) = rt.look(&k224) {
        return v;
    }
    rt.enter();
    let s227 = zp::res(b0, &i.l[1]);
    let p228 = zp::cat_path(a0, &i.k[2]);
    let s226 = {
      let mut acc231 = zp::Acc::new();
      for (h229, t230) in zp::groups(&s227) {
        rt.tick();
        let mut k233 = rt.key(0x1a987dc63e381cf3);
        k233.byte(h229);
        k233.space(rt, &t230);
        k233.path(&p228);
        k233.path(a1);
        let r232 = match rt.look(&k233) {
          Some(v) => v,
          None => {
            let s234 = r15(rt, i, &p228, a1, &t230);
            let v = s234;
            rt.keep(k233, &v);
            v
          }
        };
        acc231.add(r232);
      }
      acc231.done()
    };
    let s236 = zp::res(b0, &i.l[2]);
    let p237 = zp::cat_path(a0, &i.k[3]);
    let s235 = {
      let mut acc240 = zp::Acc::new();
      for (h238, t239) in zp::groups(&s236) {
        rt.tick();
        let mut k242 = rt.key(0x870149164aab7139);
        k242.byte(h238);
        k242.space(rt, &t239);
        k242.path(&p237);
        k242.path(a1);
        let r241 = match rt.look(&k242) {
          Some(v) => v,
          None => {
            let s243 = r19(rt, i, &p237, a1, &t239);
            let v = s243;
            rt.keep(k242, &v);
            v
          }
        };
        acc240.add(r241);
      }
      acc240.done()
    };
    let s244 = zp::union(&s226, &s235);
    let res225 = s244;
    rt.leave();
    rt.keep(k224, &res225);
    res225
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k245 = rt.key(17);
    k245.path(a0);
    k245.path(a1);
    k245.path(a2);
    k245.space(rt, b0);
    if let Some(v) = rt.look(&k245) {
        return v;
    }
    rt.enter();
    let s248 = zp::res(b0, &i.l[1]);
    let p249 = zp::cat_path(a0, &i.k[2]);
    let s247 = {
      let mut acc252 = zp::Acc::new();
      for (h250, t251) in zp::groups(&s248) {
        rt.tick();
        let mut k254 = rt.key(0x51c7bbde2ce2da7b);
        k254.byte(h250);
        k254.space(rt, &t251);
        k254.path(&p249);
        k254.path(a1);
        k254.path(a2);
        let r253 = match rt.look(&k254) {
          Some(v) => v,
          None => {
            let s255 = r16(rt, i, &p249, a1, a2, &t251);
            let v = s255;
            rt.keep(k254, &v);
            v
          }
        };
        acc252.add(r253);
      }
      acc252.done()
    };
    let s257 = zp::res(b0, &i.l[2]);
    let p258 = zp::cat_path(a0, &i.k[3]);
    let s256 = {
      let mut acc261 = zp::Acc::new();
      for (h259, t260) in zp::groups(&s257) {
        rt.tick();
        let mut k263 = rt.key(0x7d6cf5e5cf49e1f1);
        k263.byte(h259);
        k263.space(rt, &t260);
        k263.path(&p258);
        k263.path(a1);
        k263.path(a2);
        let r262 = match rt.look(&k263) {
          Some(v) => v,
          None => {
            let s264 = r20(rt, i, &p258, a1, a2, &t260);
            let v = s264;
            rt.keep(k263, &v);
            v
          }
        };
        acc261.add(r262);
      }
      acc261.done()
    };
    let s265 = zp::union(&s247, &s256);
    let res246 = s265;
    rt.leave();
    rt.keep(k245, &res246);
    res246
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k266 = rt.key(18);
    k266.path(a0);
    k266.path(a1);
    k266.space(rt, b0);
    k266.space(rt, b1);
    if let Some(v) = rt.look(&k266) {
        return v;
    }
    rt.enter();
    let s269 = zp::res(b0, &i.l[1]);
    let p274 = zp::cat_path(a0, &i.k[2]);
    let s268 = {
      let mut acc272 = zp::Acc::new();
      for (h270, t271) in zp::groups(&s269) {
        rt.tick();
        let s275 = r13(rt, i, &p274, a1, &t271, b1);
        acc272.add(s275);
      }
      acc272.done()
    };
    let s277 = zp::res(b0, &i.l[2]);
    let p282 = zp::cat_path(a0, &i.k[3]);
    let s276 = {
      let mut acc280 = zp::Acc::new();
      for (h278, t279) in zp::groups(&s277) {
        rt.tick();
        let s283 = r21(rt, i, &p282, a1, &t279, b1);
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

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k285 = rt.key(19);
    k285.path(a0);
    k285.path(a1);
    k285.space(rt, b0);
    if let Some(v) = rt.look(&k285) {
        return v;
    }
    rt.enter();
    let s288 = zp::res(b0, &i.l[1]);
    let p293 = zp::cat_path(a0, &i.k[2]);
    let s287 = {
      let mut acc291 = zp::Acc::new();
      for (h289, t290) in zp::groups(&s288) {
        rt.tick();
        let s294 = r14(rt, i, &p293, a1, &t290);
        acc291.add(s294);
      }
      acc291.done()
    };
    let s296 = zp::res(b0, &i.l[2]);
    let p301 = zp::cat_path(a0, &i.k[3]);
    let s295 = {
      let mut acc299 = zp::Acc::new();
      for (h297, t298) in zp::groups(&s296) {
        rt.tick();
        let s302 = r22(rt, i, &p301, a1, &t298);
        acc299.add(s302);
      }
      acc299.done()
    };
    let s303 = zp::union(&s287, &s295);
    let res286 = s303;
    rt.leave();
    rt.keep(k285, &res286);
    res286
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k304 = rt.key(20);
    k304.path(a0);
    k304.path(a1);
    k304.space(rt, b0);
    if let Some(v) = rt.look(&k304) {
        return v;
    }
    rt.enter();
    let s307 = zp::res(b0, &i.l[1]);
    let p308 = zp::cat_path(a0, &i.k[2]);
    let s306 = {
      let mut acc311 = zp::Acc::new();
      for (h309, t310) in zp::groups(&s307) {
        rt.tick();
        let mut k313 = rt.key(0xb8768f7dea931719);
        k313.byte(h309);
        k313.space(rt, &t310);
        k313.path(&p308);
        k313.path(a1);
        let r312 = match rt.look(&k313) {
          Some(v) => v,
          None => {
            let s314 = r15(rt, i, &p308, a1, &t310);
            let v = s314;
            rt.keep(k313, &v);
            v
          }
        };
        acc311.add(r312);
      }
      acc311.done()
    };
    let s316 = zp::res(b0, &i.l[2]);
    let p317 = zp::cat_path(a0, &i.k[3]);
    let s315 = {
      let mut acc320 = zp::Acc::new();
      for (h318, t319) in zp::groups(&s316) {
        rt.tick();
        let mut k322 = rt.key(0x45906e630dc12fe1);
        k322.byte(h318);
        k322.space(rt, &t319);
        k322.path(&p317);
        k322.path(a1);
        let r321 = match rt.look(&k322) {
          Some(v) => v,
          None => {
            let s323 = r23(rt, i, &p317, a1, &t319);
            let v = s323;
            rt.keep(k322, &v);
            v
          }
        };
        acc320.add(r321);
      }
      acc320.done()
    };
    let s324 = zp::union(&s306, &s315);
    let res305 = s324;
    rt.leave();
    rt.keep(k304, &res305);
    res305
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k325 = rt.key(21);
    k325.path(a0);
    k325.path(a1);
    k325.path(a2);
    k325.space(rt, b0);
    if let Some(v) = rt.look(&k325) {
        return v;
    }
    rt.enter();
    let s328 = zp::res(b0, &i.l[1]);
    let p329 = zp::cat_path(a0, &i.k[2]);
    let s327 = {
      let mut acc332 = zp::Acc::new();
      for (h330, t331) in zp::groups(&s328) {
        rt.tick();
        let mut k334 = rt.key(0x0357406ed2fc06d1);
        k334.byte(h330);
        k334.space(rt, &t331);
        k334.path(&p329);
        k334.path(a1);
        k334.path(a2);
        let r333 = match rt.look(&k334) {
          Some(v) => v,
          None => {
            let s335 = r16(rt, i, &p329, a1, a2, &t331);
            let v = s335;
            rt.keep(k334, &v);
            v
          }
        };
        acc332.add(r333);
      }
      acc332.done()
    };
    let s337 = zp::res(b0, &i.l[2]);
    let p338 = zp::cat_path(a0, &i.k[3]);
    let s336 = {
      let mut acc341 = zp::Acc::new();
      for (h339, t340) in zp::groups(&s337) {
        rt.tick();
        let mut k343 = rt.key(0x71ec61dd63564719);
        k343.byte(h339);
        k343.space(rt, &t340);
        k343.path(&p338);
        k343.path(a1);
        k343.path(a2);
        let r342 = match rt.look(&k343) {
          Some(v) => v,
          None => {
            let s344 = r24(rt, i, &p338, a1, a2, &t340);
            let v = s344;
            rt.keep(k343, &v);
            v
          }
        };
        acc341.add(r342);
      }
      acc341.done()
    };
    let s345 = zp::union(&s327, &s336);
    let res326 = s345;
    rt.leave();
    rt.keep(k325, &res326);
    res326
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k346 = rt.key(22);
    k346.path(a0);
    k346.path(a1);
    k346.space(rt, b0);
    k346.space(rt, b1);
    if let Some(v) = rt.look(&k346) {
        return v;
    }
    rt.enter();
    let s348 = r12(rt, i, a0, &i.k[5], &i.k[1]);
    let s349 = zp::union(&s348, b1);
    let s350 = zp::wrap(&s349, a1);
    let s351 = zp::wrap(&s350, a0);
    let res347 = s351;
    rt.leave();
    rt.keep(k346, &res347);
    res347
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k352 = rt.key(23);
    k352.path(a0);
    k352.path(a1);
    k352.space(rt, b0);
    if let Some(v) = rt.look(&k352) {
        return v;
    }
    rt.enter();
    let s354 = zp::unwrap(&i.l[0], &i.k[1]);
    let s355 = zp::unwrap(b0, &i.k[6]);
    let s356 = zp::sub(&s354, &s355);
    let s357 = r25(rt, i, &i.k[0], a1, a0, &s356, b0);
    let res353 = s357;
    rt.leave();
    rt.keep(k352, &res353);
    res353
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k358 = rt.key(24);
    k358.path(a0);
    k358.path(a1);
    k358.space(rt, b0);
    if let Some(v) = rt.look(&k358) {
        return v;
    }
    rt.enter();
    let s360 = r26(rt, i, &i.k[0], a1, a0, b0);
    let res359 = s360;
    rt.leave();
    rt.keep(k358, &res359);
    res359
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k361 = rt.key(25);
    k361.path(a0);
    k361.path(a1);
    k361.path(a2);
    k361.space(rt, b0);
    if let Some(v) = rt.look(&k361) {
        return v;
    }
    rt.enter();
    let s363 = zp::single(a0);
    let s364 = zp::wrap(&s363, a1);
    let s365 = zp::single(a2);
    let s366 = zp::wrap(&s365, a0);
    let s367 = zp::unwrap(&i.l[3], a1);
    let s368 = zp::unwrap(&s367, a0);
    let s369 = zp::unwrap(&i.l[3], a2);
    let s370 = zp::unwrap(&s369, a0);
    let s371 = zp::cat(&s368, &s370);
    let s372 = zp::unwrap(&i.l[4], a2);
    let s373 = zp::unwrap(&s372, a0);
    let s374 = zp::cat(&s368, &s373);
    let s375 = zp::unwrap(&i.l[4], a1);
    let s376 = zp::unwrap(&s375, a0);
    let s377 = zp::cat(&s376, &s370);
    let s378 = zp::cat(&s376, &s373);
    let s379 = zp::union_all(&[&s364, &s366, &s371, &s374, &s377, &s378]);
    let res362 = s379;
    rt.leave();
    rt.keep(k361, &res362);
    res362
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k380 = rt.key(26);
    k380.path(a0);
    k380.path(a1);
    k380.path(a2);
    k380.space(rt, b0);
    k380.space(rt, b1);
    if let Some(v) = rt.look(&k380) {
        return v;
    }
    rt.enter();
    let s383 = zp::res(b0, &i.l[1]);
    let p388 = zp::cat_path(a0, &i.k[2]);
    let s382 = {
      let mut acc386 = zp::Acc::new();
      for (h384, t385) in zp::groups(&s383) {
        rt.tick();
        let s389 = r25(rt, i, &p388, a1, a2, &t385, b1);
        acc386.add(s389);
      }
      acc386.done()
    };
    let s391 = zp::res(b0, &i.l[2]);
    let p396 = zp::cat_path(a0, &i.k[3]);
    let s390 = {
      let mut acc394 = zp::Acc::new();
      for (h392, t393) in zp::groups(&s391) {
        rt.tick();
        let s397 = r27(rt, i, &p396, a1, a2, &t393, b1);
        acc394.add(s397);
      }
      acc394.done()
    };
    let s398 = zp::union(&s382, &s390);
    let res381 = s398;
    rt.leave();
    rt.keep(k380, &res381);
    res381
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k399 = rt.key(27);
    k399.path(a0);
    k399.path(a1);
    k399.path(a2);
    k399.space(rt, b0);
    if let Some(v) = rt.look(&k399) {
        return v;
    }
    rt.enter();
    let s402 = zp::res(b0, &i.l[1]);
    let p403 = zp::cat_path(a0, &i.k[2]);
    let s401 = {
      let mut acc406 = zp::Acc::new();
      for (h404, t405) in zp::groups(&s402) {
        rt.tick();
        let mut k408 = rt.key(0x376f80e7d847f3f5);
        k408.byte(h404);
        k408.space(rt, &t405);
        k408.path(&p403);
        k408.path(a1);
        k408.path(a2);
        let r407 = match rt.look(&k408) {
          Some(v) => v,
          None => {
            let s409 = r26(rt, i, &p403, a1, a2, &t405);
            let v = s409;
            rt.keep(k408, &v);
            v
          }
        };
        acc406.add(r407);
      }
      acc406.done()
    };
    let s411 = zp::res(b0, &i.l[2]);
    let p412 = zp::cat_path(a0, &i.k[3]);
    let s410 = {
      let mut acc415 = zp::Acc::new();
      for (h413, t414) in zp::groups(&s411) {
        rt.tick();
        let mut k417 = rt.key(0x6314baef7aaefb6b);
        k417.byte(h413);
        k417.space(rt, &t414);
        k417.path(&p412);
        k417.path(a1);
        k417.path(a2);
        let r416 = match rt.look(&k417) {
          Some(v) => v,
          None => {
            let s418 = r28(rt, i, &p412, a1, a2, &t414);
            let v = s418;
            rt.keep(k417, &v);
            v
          }
        };
        acc415.add(r416);
      }
      acc415.done()
    };
    let s419 = zp::union(&s401, &s410);
    let res400 = s419;
    rt.leave();
    rt.keep(k399, &res400);
    res400
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k420 = rt.key(28);
    k420.path(a0);
    k420.path(a1);
    k420.path(a2);
    k420.space(rt, b0);
    k420.space(rt, b1);
    if let Some(v) = rt.look(&k420) {
        return v;
    }
    rt.enter();
    let s423 = zp::res(b0, &i.l[1]);
    let p428 = zp::cat_path(a0, &i.k[2]);
    let s422 = {
      let mut acc426 = zp::Acc::new();
      for (h424, t425) in zp::groups(&s423) {
        rt.tick();
        let s429 = r25(rt, i, &p428, a1, a2, &t425, b1);
        acc426.add(s429);
      }
      acc426.done()
    };
    let s431 = zp::res(b0, &i.l[2]);
    let p436 = zp::cat_path(a0, &i.k[3]);
    let s430 = {
      let mut acc434 = zp::Acc::new();
      for (h432, t433) in zp::groups(&s431) {
        rt.tick();
        let s437 = r29(rt, i, &p436, a1, a2, &t433, b1);
        acc434.add(s437);
      }
      acc434.done()
    };
    let s438 = zp::union(&s422, &s430);
    let res421 = s438;
    rt.leave();
    rt.keep(k420, &res421);
    res421
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k439 = rt.key(29);
    k439.path(a0);
    k439.path(a1);
    k439.path(a2);
    k439.space(rt, b0);
    if let Some(v) = rt.look(&k439) {
        return v;
    }
    rt.enter();
    let s442 = zp::res(b0, &i.l[1]);
    let p443 = zp::cat_path(a0, &i.k[2]);
    let s441 = {
      let mut acc446 = zp::Acc::new();
      for (h444, t445) in zp::groups(&s442) {
        rt.tick();
        let mut k448 = rt.key(0xe8ff05787e61204b);
        k448.byte(h444);
        k448.space(rt, &t445);
        k448.path(&p443);
        k448.path(a1);
        k448.path(a2);
        let r447 = match rt.look(&k448) {
          Some(v) => v,
          None => {
            let s449 = r26(rt, i, &p443, a1, a2, &t445);
            let v = s449;
            rt.keep(k448, &v);
            v
          }
        };
        acc446.add(r447);
      }
      acc446.done()
    };
    let s451 = zp::res(b0, &i.l[2]);
    let p452 = zp::cat_path(a0, &i.k[3]);
    let s450 = {
      let mut acc455 = zp::Acc::new();
      for (h453, t454) in zp::groups(&s451) {
        rt.tick();
        let mut k457 = rt.key(0xa8ea7aa904687d13);
        k457.byte(h453);
        k457.space(rt, &t454);
        k457.path(&p452);
        k457.path(a1);
        k457.path(a2);
        let r456 = match rt.look(&k457) {
          Some(v) => v,
          None => {
            let s458 = r30(rt, i, &p452, a1, a2, &t454);
            let v = s458;
            rt.keep(k457, &v);
            v
          }
        };
        acc455.add(r456);
      }
      acc455.done()
    };
    let s459 = zp::union(&s441, &s450);
    let res440 = s459;
    rt.leave();
    rt.keep(k439, &res440);
    res440
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k460 = rt.key(30);
    k460.path(a0);
    k460.path(a1);
    k460.path(a2);
    k460.space(rt, b0);
    k460.space(rt, b1);
    if let Some(v) = rt.look(&k460) {
        return v;
    }
    rt.enter();
    let s462 = r12(rt, i, a0, &i.k[6], &i.k[1]);
    let s463 = zp::union(&s462, b1);
    let p464 = zp::cat_path(a1, a2);
    let s465 = zp::wrap(&s463, &p464);
    let s466 = zp::wrap(&s465, a0);
    let res461 = s466;
    rt.leave();
    rt.keep(k460, &res461);
    res461
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k467 = rt.key(31);
    k467.path(a0);
    k467.path(a1);
    k467.path(a2);
    k467.space(rt, b0);
    if let Some(v) = rt.look(&k467) {
        return v;
    }
    rt.enter();
    let s469 = zp::unwrap(&i.l[0], &i.k[1]);
    let s470 = zp::unwrap(b0, &i.k[1]);
    let s471 = zp::sub(&s469, &s470);
    let s472 = r31(rt, i, &i.k[0], a1, a2, a0, &s471, b0);
    let res468 = s472;
    rt.leave();
    rt.keep(k467, &res468);
    res468
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k473 = rt.key(32);
    k473.path(a0);
    k473.path(a1);
    k473.path(a2);
    k473.path(a3);
    k473.space(rt, b0);
    k473.space(rt, b1);
    if let Some(v) = rt.look(&k473) {
        return v;
    }
    rt.enter();
    let s476 = zp::res(b0, &i.l[1]);
    let p477 = zp::cat_path(a0, &i.k[2]);
    let hs483 = rt.token(b1);
    let s475 = {
      let mut acc480 = zp::Acc::new();
      for (h478, t479) in zp::groups(&s476) {
        rt.tick();
        let mut k482 = rt.key(0xd1ce8b41c6e25fc7);
        k482.byte(h478);
        k482.space(rt, &t479);
        k482.path(&p477);
        k482.path(a1);
        k482.path(a2);
        k482.path(a3);
        k482.hash(hs483);
        let r481 = match rt.look(&k482) {
          Some(v) => v,
          None => {
            let s484 = r31(rt, i, &p477, a1, a2, a3, &t479, b1);
            let v = s484;
            rt.keep(k482, &v);
            v
          }
        };
        acc480.add(r481);
      }
      acc480.done()
    };
    let s486 = zp::res(b0, &i.l[2]);
    let p487 = zp::cat_path(a0, &i.k[3]);
    let s485 = {
      let mut acc490 = zp::Acc::new();
      for (h488, t489) in zp::groups(&s486) {
        rt.tick();
        let mut k492 = rt.key(0x79e9615512fcfe1d);
        k492.byte(h488);
        k492.space(rt, &t489);
        k492.path(&p487);
        k492.path(a1);
        k492.path(a2);
        k492.path(a3);
        k492.hash(hs483);
        let r491 = match rt.look(&k492) {
          Some(v) => v,
          None => {
            let s493 = r32(rt, i, &p487, a1, a2, a3, &t489, b1);
            let v = s493;
            rt.keep(k492, &v);
            v
          }
        };
        acc490.add(r491);
      }
      acc490.done()
    };
    let s494 = zp::union(&s475, &s485);
    let res474 = s494;
    rt.leave();
    rt.keep(k473, &res474);
    res474
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k495 = rt.key(33);
    k495.path(a0);
    k495.path(a1);
    k495.path(a2);
    k495.path(a3);
    k495.space(rt, b0);
    k495.space(rt, b1);
    if let Some(v) = rt.look(&k495) {
        return v;
    }
    rt.enter();
    let s498 = zp::res(b0, &i.l[1]);
    let p499 = zp::cat_path(a0, &i.k[2]);
    let hs505 = rt.token(b1);
    let s497 = {
      let mut acc502 = zp::Acc::new();
      for (h500, t501) in zp::groups(&s498) {
        rt.tick();
        let mut k504 = rt.key(0xf22fbdcd772f48fd);
        k504.byte(h500);
        k504.space(rt, &t501);
        k504.path(&p499);
        k504.path(a1);
        k504.path(a2);
        k504.path(a3);
        k504.hash(hs505);
        let r503 = match rt.look(&k504) {
          Some(v) => v,
          None => {
            let s506 = r31(rt, i, &p499, a1, a2, a3, &t501, b1);
            let v = s506;
            rt.keep(k504, &v);
            v
          }
        };
        acc502.add(r503);
      }
      acc502.done()
    };
    let s508 = zp::res(b0, &i.l[2]);
    let p509 = zp::cat_path(a0, &i.k[3]);
    let s507 = {
      let mut acc512 = zp::Acc::new();
      for (h510, t511) in zp::groups(&s508) {
        rt.tick();
        let mut k514 = rt.key(0xfe0a3057929eba05);
        k514.byte(h510);
        k514.space(rt, &t511);
        k514.path(&p509);
        k514.path(a1);
        k514.path(a2);
        k514.path(a3);
        k514.hash(hs505);
        let r513 = match rt.look(&k514) {
          Some(v) => v,
          None => {
            let s515 = r33(rt, i, &p509, a1, a2, a3, &t511, b1);
            let v = s515;
            rt.keep(k514, &v);
            v
          }
        };
        acc512.add(r513);
      }
      acc512.done()
    };
    let s516 = zp::union(&s497, &s507);
    let res496 = s516;
    rt.leave();
    rt.keep(k495, &res496);
    res496
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k517 = rt.key(34);
    k517.path(a0);
    k517.path(a1);
    k517.path(a2);
    k517.path(a3);
    k517.space(rt, b0);
    k517.space(rt, b1);
    if let Some(v) = rt.look(&k517) {
        return v;
    }
    rt.enter();
    let s519 = zp::unwrap(&i.l[0], &i.k[1]);
    let s520 = r16(rt, i, &i.k[0], &i.k[1], a0, &s519);
    let s521 = zp::cat(&s519, &s519);
    let s522 = zp::inter(&s520, &s521);
    let s523 = zp::union(&s522, b1);
    let p524 = zp::cat_path(a1, a2);
    let p525 = zp::cat_path(&p524, a3);
    let s526 = zp::wrap(&s523, &p525);
    let s527 = zp::wrap(&s526, a0);
    let res518 = s527;
    rt.leave();
    rt.keep(k517, &res518);
    res518
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.l[0], &i.k[1]);
    let s2 = zp::sub(&s1, &zp::EMPTY);
    let s3 = r0(rt, i, &i.k[0], &s2);
    let s4 = r1(rt, i, &i.k[0], &s3);
    let s5 = r2(rt, i, &i.k[0], &s4);
    let s6 = r3(rt, i, &i.k[0], &s5);
    s6
}
// inputs: K 7, L 5, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "72b2a720d545dec29e6a", run: p0::run, consts: 7, lits: 5, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
