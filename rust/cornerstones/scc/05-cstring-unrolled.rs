// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 189c3c450585343416b8
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "65.64.67.65.00"
//   K[1] = ""
//   K[2] = "00"
//   L[0] = a literal, 1 paths
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--no-memo | --counts | --check]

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
    let s18 = zp::raf(b0, &i.l[0]);
    let s17 = {
      let mut acc21 = zp::Acc::new();
      for (h19, t20) in zp::groups(&s18) {
        rt.tick();
        let hp23 = [h19];
        let p24 = zp::cat_path(a0, &hp23);
        let s25 = r5(rt, i, &p24, &t20);
        acc21.add(s25);
      }
      acc21.done()
    };
    let s26 = zp::union(&s9, &s17);
    let res8 = s26;
    rt.leave();
    rt.keep(k7, &res8);
    res8
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k27 = rt.key(2);
    k27.path(a0);
    k27.space(rt, b0);
    if let Some(v) = rt.look(&k27) {
        return v;
    }
    rt.enter();
    let s30 = zp::res(b0, &i.l[0]);
    let p35 = zp::cat_path(a0, &i.k[2]);
    let s29 = {
      let mut acc33 = zp::Acc::new();
      for (h31, t32) in zp::groups(&s30) {
        rt.tick();
        let s36 = r6(rt, i, &p35, &t32);
        acc33.add(s36);
      }
      acc33.done()
    };
    let s38 = zp::raf(b0, &i.l[0]);
    let s37 = {
      let mut acc41 = zp::Acc::new();
      for (h39, t40) in zp::groups(&s38) {
        rt.tick();
        let hp43 = [h39];
        let p44 = zp::cat_path(a0, &hp43);
        let s45 = r7(rt, i, &p44, &t40);
        acc41.add(s45);
      }
      acc41.done()
    };
    let s46 = zp::union(&s29, &s37);
    let res28 = s46;
    rt.leave();
    rt.keep(k27, &res28);
    res28
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k47 = rt.key(3);
    k47.path(a0);
    k47.space(rt, b0);
    if let Some(v) = rt.look(&k47) {
        return v;
    }
    rt.enter();
    let s50 = zp::res(b0, &i.l[0]);
    let p55 = zp::cat_path(a0, &i.k[2]);
    let s49 = {
      let mut acc53 = zp::Acc::new();
      for (h51, t52) in zp::groups(&s50) {
        rt.tick();
        let s56 = r8(rt, i, &p55, &t52);
        acc53.add(s56);
      }
      acc53.done()
    };
    let s58 = zp::raf(b0, &i.l[0]);
    let s57 = {
      let mut acc61 = zp::Acc::new();
      for (h59, t60) in zp::groups(&s58) {
        rt.tick();
        let hp63 = [h59];
        let p64 = zp::cat_path(a0, &hp63);
        let s65 = r9(rt, i, &p64, &t60);
        acc61.add(s65);
      }
      acc61.done()
    };
    let s66 = zp::union(&s49, &s57);
    let res48 = s66;
    rt.leave();
    rt.keep(k47, &res48);
    res48
}

fn r3(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k67 = rt.key(4);
    k67.space(rt, b0);
    k67.space(rt, b1);
    k67.space(rt, b2);
    if let Some(v) = rt.look(&k67) {
        return v;
    }
    rt.enter();
    let s69 = zp::range(b2, 1, 2);
    let s70 = r10(rt, i, &i.k[1], &s69, b1, b0, b2);
    let res68 = s70;
    rt.leave();
    rt.keep(k67, &res68);
    res68
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k71 = rt.key(5);
    k71.path(a0);
    k71.space(rt, b0);
    if let Some(v) = rt.look(&k71) {
        return v;
    }
    rt.enter();
    let s73 = r11(rt, i, &i.k[1], a0, b0);
    let res72 = s73;
    rt.leave();
    rt.keep(k71, &res72);
    res72
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k74 = rt.key(6);
    k74.path(a0);
    k74.space(rt, b0);
    if let Some(v) = rt.look(&k74) {
        return v;
    }
    rt.enter();
    let s77 = zp::res(b0, &i.l[0]);
    let p82 = zp::cat_path(a0, &i.k[2]);
    let s76 = {
      let mut acc80 = zp::Acc::new();
      for (h78, t79) in zp::groups(&s77) {
        rt.tick();
        let s83 = r4(rt, i, &p82, &t79);
        acc80.add(s83);
      }
      acc80.done()
    };
    let s85 = zp::raf(b0, &i.l[0]);
    let s84 = {
      let mut acc88 = zp::Acc::new();
      for (h86, t87) in zp::groups(&s85) {
        rt.tick();
        let hp90 = [h86];
        let p91 = zp::cat_path(a0, &hp90);
        let s92 = r12(rt, i, &p91, &t87);
        acc88.add(s92);
      }
      acc88.done()
    };
    let s93 = zp::union(&s76, &s84);
    let res75 = s93;
    rt.leave();
    rt.keep(k74, &res75);
    res75
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s96 = zp::single(a0);
    let res95 = s96;
    res95
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k97 = rt.key(7);
    k97.path(a0);
    k97.space(rt, b0);
    if let Some(v) = rt.look(&k97) {
        return v;
    }
    rt.enter();
    let s100 = zp::res(b0, &i.l[0]);
    let p105 = zp::cat_path(a0, &i.k[2]);
    let s99 = {
      let mut acc103 = zp::Acc::new();
      for (h101, t102) in zp::groups(&s100) {
        rt.tick();
        let s106 = r6(rt, i, &p105, &t102);
        acc103.add(s106);
      }
      acc103.done()
    };
    let s108 = zp::raf(b0, &i.l[0]);
    let s107 = {
      let mut acc111 = zp::Acc::new();
      for (h109, t110) in zp::groups(&s108) {
        rt.tick();
        let hp113 = [h109];
        let p114 = zp::cat_path(a0, &hp113);
        let s115 = r13(rt, i, &p114, &t110);
        acc111.add(s115);
      }
      acc111.done()
    };
    let s116 = zp::union(&s99, &s107);
    let res98 = s116;
    rt.leave();
    rt.keep(k97, &res98);
    res98
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s119 = zp::single(a0);
    let res118 = s119;
    res118
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k120 = rt.key(8);
    k120.path(a0);
    k120.space(rt, b0);
    if let Some(v) = rt.look(&k120) {
        return v;
    }
    rt.enter();
    let s123 = zp::res(b0, &i.l[0]);
    let p128 = zp::cat_path(a0, &i.k[2]);
    let s122 = {
      let mut acc126 = zp::Acc::new();
      for (h124, t125) in zp::groups(&s123) {
        rt.tick();
        let s129 = r8(rt, i, &p128, &t125);
        acc126.add(s129);
      }
      acc126.done()
    };
    let s131 = zp::raf(b0, &i.l[0]);
    let s130 = {
      let mut acc134 = zp::Acc::new();
      for (h132, t133) in zp::groups(&s131) {
        rt.tick();
        let hp136 = [h132];
        let p137 = zp::cat_path(a0, &hp136);
        let s138 = r14(rt, i, &p137, &t133);
        acc134.add(s138);
      }
      acc134.done()
    };
    let s139 = zp::union(&s122, &s130);
    let res121 = s139;
    rt.leave();
    rt.keep(k120, &res121);
    res121
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k140 = rt.key(9);
    k140.path(a0);
    k140.space(rt, b0);
    k140.space(rt, b1);
    k140.space(rt, b2);
    k140.space(rt, b3);
    if let Some(v) = rt.look(&k140) {
        return v;
    }
    rt.enter();
    let s143 = zp::res(b0, &i.l[0]);
    let p144 = zp::cat_path(a0, &i.k[2]);
    let hs150 = rt.token(b1);
    let hs151 = rt.token(b2);
    let hs152 = rt.token(b3);
    let s142 = {
      let mut acc147 = zp::Acc::new();
      for (h145, t146) in zp::groups(&s143) {
        rt.tick();
        let mut k149 = rt.key(0xfc7d7f763b08dbdf);
        k149.byte(h145);
        k149.space(rt, &t146);
        k149.path(&p144);
        k149.hash(hs150);
        k149.hash(hs151);
        k149.hash(hs152);
        let r148 = match rt.look(&k149) {
          Some(v) => v,
          None => {
            let s153 = r15(rt, i, &p144, &t146, b1, b2, b3);
            let v = s153;
            rt.keep(k149, &v);
            v
          }
        };
        acc147.add(r148);
      }
      acc147.done()
    };
    let s155 = zp::raf(b0, &i.l[0]);
    let s154 = {
      let mut acc158 = zp::Acc::new();
      for (h156, t157) in zp::groups(&s155) {
        rt.tick();
        let mut k160 = rt.key(0x338904638f03cba4);
        k160.byte(h156);
        k160.space(rt, &t157);
        k160.path(a0);
        k160.hash(hs150);
        k160.hash(hs151);
        k160.hash(hs152);
        let r159 = match rt.look(&k160) {
          Some(v) => v,
          None => {
            let hp161 = [h156];
            let p162 = zp::cat_path(a0, &hp161);
            let s163 = r16(rt, i, &p162, &t157, b1, b2, b3);
            let v = s163;
            rt.keep(k160, &v);
            v
          }
        };
        acc158.add(r159);
      }
      acc158.done()
    };
    let s164 = zp::union(&s142, &s154);
    let res141 = s164;
    rt.leave();
    rt.keep(k140, &res141);
    res141
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k165 = rt.key(10);
    k165.path(a0);
    k165.path(a1);
    k165.space(rt, b0);
    if let Some(v) = rt.look(&k165) {
        return v;
    }
    rt.enter();
    let s168 = zp::res(b0, &i.l[0]);
    let p173 = zp::cat_path(a0, &i.k[2]);
    let s167 = {
      let mut acc171 = zp::Acc::new();
      for (h169, t170) in zp::groups(&s168) {
        rt.tick();
        let s174 = r17(rt, i, &p173, a1, &t170);
        acc171.add(s174);
      }
      acc171.done()
    };
    let s176 = zp::raf(b0, &i.l[0]);
    let s175 = {
      let mut acc179 = zp::Acc::new();
      for (h177, t178) in zp::groups(&s176) {
        rt.tick();
        let hp181 = [h177];
        let p182 = zp::cat_path(a0, &hp181);
        let s183 = r18(rt, i, &p182, a1, &t178);
        acc179.add(s183);
      }
      acc179.done()
    };
    let s184 = zp::union(&s167, &s175);
    let res166 = s184;
    rt.leave();
    rt.keep(k165, &res166);
    res166
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k185 = rt.key(11);
    k185.path(a0);
    k185.space(rt, b0);
    if let Some(v) = rt.look(&k185) {
        return v;
    }
    rt.enter();
    let s188 = zp::res(b0, &i.l[0]);
    let p193 = zp::cat_path(a0, &i.k[2]);
    let s187 = {
      let mut acc191 = zp::Acc::new();
      for (h189, t190) in zp::groups(&s188) {
        rt.tick();
        let s194 = r4(rt, i, &p193, &t190);
        acc191.add(s194);
      }
      acc191.done()
    };
    let s196 = zp::raf(b0, &i.l[0]);
    let s195 = {
      let mut acc199 = zp::Acc::new();
      for (h197, t198) in zp::groups(&s196) {
        rt.tick();
        let hp201 = [h197];
        let p202 = zp::cat_path(a0, &hp201);
        let s203 = r19(rt, i, &p202, &t198);
        acc199.add(s203);
      }
      acc199.done()
    };
    let s204 = zp::union(&s187, &s195);
    let res186 = s204;
    rt.leave();
    rt.keep(k185, &res186);
    res186
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k205 = rt.key(12);
    k205.path(a0);
    k205.space(rt, b0);
    if let Some(v) = rt.look(&k205) {
        return v;
    }
    rt.enter();
    let s208 = zp::res(b0, &i.l[0]);
    let p213 = zp::cat_path(a0, &i.k[2]);
    let s207 = {
      let mut acc211 = zp::Acc::new();
      for (h209, t210) in zp::groups(&s208) {
        rt.tick();
        let s214 = r6(rt, i, &p213, &t210);
        acc211.add(s214);
      }
      acc211.done()
    };
    let s216 = zp::raf(b0, &i.l[0]);
    let s215 = {
      let mut acc219 = zp::Acc::new();
      for (h217, t218) in zp::groups(&s216) {
        rt.tick();
        let hp221 = [h217];
        let p222 = zp::cat_path(a0, &hp221);
        let s223 = r20(rt, i, &p222, &t218);
        acc219.add(s223);
      }
      acc219.done()
    };
    let s224 = zp::union(&s207, &s215);
    let res206 = s224;
    rt.leave();
    rt.keep(k205, &res206);
    res206
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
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
        let s234 = r8(rt, i, &p233, &t230);
        acc231.add(s234);
      }
      acc231.done()
    };
    let s236 = zp::raf(b0, &i.l[0]);
    let s235 = {
      let mut acc239 = zp::Acc::new();
      for (h237, t238) in zp::groups(&s236) {
        rt.tick();
        let hp241 = [h237];
        let p242 = zp::cat_path(a0, &hp241);
        let s243 = r21(rt, i, &p242, &t238);
        acc239.add(s243);
      }
      acc239.done()
    };
    let s244 = zp::union(&s227, &s235);
    let res226 = s244;
    rt.leave();
    rt.keep(k225, &res226);
    res226
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k245 = rt.key(14);
    k245.path(a0);
    k245.space(rt, b0);
    k245.space(rt, b1);
    k245.space(rt, b2);
    k245.space(rt, b3);
    if let Some(v) = rt.look(&k245) {
        return v;
    }
    rt.enter();
    let s248 = zp::single(a0);
    let s247 = {
      let mut cur249 = s248.clone();
      loop {
        rt.tick();
        let step250 = {
          let s251 = zp::inter(&cur249, b3);
          let s252 = zp::inter(&cur249, b3);
          let s253 = zp::res(b2, &s252);
          let s254 = r22(rt, i, &s253);
          let s255 = zp::inter(&s254, b3);
          let s256 = zp::union(&s251, &s255);
          s256
        };
        if !zp::grow(&mut cur249, step250) {
          break;
        }
      }
      cur249
    };
    let s257 = {
      let mut cur258 = s248.clone();
      loop {
        rt.tick();
        let step259 = {
          let s260 = zp::inter(&cur258, b3);
          let s261 = zp::inter(&cur258, b3);
          let s262 = zp::res(b1, &s261);
          let s263 = r22(rt, i, &s262);
          let s264 = zp::inter(&s263, b3);
          let s265 = zp::union(&s260, &s264);
          s265
        };
        if !zp::grow(&mut cur258, step259) {
          break;
        }
      }
      cur258
    };
    let s266 = zp::inter(&s247, &s257);
    let s267 = zp::sub(&s266, &s248);
    let s268 = zp::wrap(&s267, a0);
    let s269 = zp::sub(&s247, &s257);
    let s270 = r3(rt, i, b2, b1, &s269);
    let s271 = zp::sub(&s257, &s247);
    let s272 = r3(rt, i, b2, b1, &s271);
    let s273 = zp::sub(b3, &s247);
    let s274 = zp::sub(&s273, &s257);
    let s275 = r3(rt, i, b2, b1, &s274);
    let s276 = zp::union_all(&[&s268, &s270, &s272, &s275]);
    let res246 = s276;
    rt.leave();
    rt.keep(k245, &res246);
    res246
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k277 = rt.key(15);
    k277.path(a0);
    k277.space(rt, b0);
    k277.space(rt, b1);
    k277.space(rt, b2);
    k277.space(rt, b3);
    if let Some(v) = rt.look(&k277) {
        return v;
    }
    rt.enter();
    let s280 = zp::res(b0, &i.l[0]);
    let p281 = zp::cat_path(a0, &i.k[2]);
    let hs287 = rt.token(b1);
    let hs288 = rt.token(b2);
    let hs289 = rt.token(b3);
    let s279 = {
      let mut acc284 = zp::Acc::new();
      for (h282, t283) in zp::groups(&s280) {
        rt.tick();
        let mut k286 = rt.key(0xe79b46901cb253e5);
        k286.byte(h282);
        k286.space(rt, &t283);
        k286.path(&p281);
        k286.hash(hs287);
        k286.hash(hs288);
        k286.hash(hs289);
        let r285 = match rt.look(&k286) {
          Some(v) => v,
          None => {
            let s290 = r15(rt, i, &p281, &t283, b1, b2, b3);
            let v = s290;
            rt.keep(k286, &v);
            v
          }
        };
        acc284.add(r285);
      }
      acc284.done()
    };
    let s292 = zp::raf(b0, &i.l[0]);
    let s291 = {
      let mut acc295 = zp::Acc::new();
      for (h293, t294) in zp::groups(&s292) {
        rt.tick();
        let mut k297 = rt.key(0xe6dea044d5cd4b1d);
        k297.byte(h293);
        k297.space(rt, &t294);
        k297.path(a0);
        k297.hash(hs287);
        k297.hash(hs288);
        k297.hash(hs289);
        let r296 = match rt.look(&k297) {
          Some(v) => v,
          None => {
            let hp298 = [h293];
            let p299 = zp::cat_path(a0, &hp298);
            let s300 = r23(rt, i, &p299, &t294, b1, b2, b3);
            let v = s300;
            rt.keep(k297, &v);
            v
          }
        };
        acc295.add(r296);
      }
      acc295.done()
    };
    let s301 = zp::union(&s279, &s291);
    let res278 = s301;
    rt.leave();
    rt.keep(k277, &res278);
    res278
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let p304 = zp::cat_path(a0, a1);
    let s305 = zp::single(&p304);
    let res303 = s305;
    res303
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k306 = rt.key(16);
    k306.path(a0);
    k306.path(a1);
    k306.space(rt, b0);
    if let Some(v) = rt.look(&k306) {
        return v;
    }
    rt.enter();
    let s309 = zp::res(b0, &i.l[0]);
    let p314 = zp::cat_path(a0, &i.k[2]);
    let s308 = {
      let mut acc312 = zp::Acc::new();
      for (h310, t311) in zp::groups(&s309) {
        rt.tick();
        let s315 = r17(rt, i, &p314, a1, &t311);
        acc312.add(s315);
      }
      acc312.done()
    };
    let s317 = zp::raf(b0, &i.l[0]);
    let s316 = {
      let mut acc320 = zp::Acc::new();
      for (h318, t319) in zp::groups(&s317) {
        rt.tick();
        let hp322 = [h318];
        let p323 = zp::cat_path(a0, &hp322);
        let s324 = r24(rt, i, &p323, a1, &t319);
        acc320.add(s324);
      }
      acc320.done()
    };
    let s325 = zp::union(&s308, &s316);
    let res307 = s325;
    rt.leave();
    rt.keep(k306, &res307);
    res307
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k326 = rt.key(17);
    k326.path(a0);
    k326.space(rt, b0);
    if let Some(v) = rt.look(&k326) {
        return v;
    }
    rt.enter();
    let s329 = zp::res(b0, &i.l[0]);
    let p334 = zp::cat_path(a0, &i.k[2]);
    let s328 = {
      let mut acc332 = zp::Acc::new();
      for (h330, t331) in zp::groups(&s329) {
        rt.tick();
        let s335 = r4(rt, i, &p334, &t331);
        acc332.add(s335);
      }
      acc332.done()
    };
    let s337 = zp::raf(b0, &i.l[0]);
    let s336 = {
      let mut acc340 = zp::Acc::new();
      for (h338, t339) in zp::groups(&s337) {
        rt.tick();
        let hp342 = [h338];
        let p343 = zp::cat_path(a0, &hp342);
        let s344 = r25(rt, i, &p343, &t339);
        acc340.add(s344);
      }
      acc340.done()
    };
    let s345 = zp::union(&s328, &s336);
    let res327 = s345;
    rt.leave();
    rt.keep(k326, &res327);
    res327
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k346 = rt.key(18);
    k346.path(a0);
    k346.space(rt, b0);
    if let Some(v) = rt.look(&k346) {
        return v;
    }
    rt.enter();
    let s349 = zp::res(b0, &i.l[0]);
    let p354 = zp::cat_path(a0, &i.k[2]);
    let s348 = {
      let mut acc352 = zp::Acc::new();
      for (h350, t351) in zp::groups(&s349) {
        rt.tick();
        let s355 = r6(rt, i, &p354, &t351);
        acc352.add(s355);
      }
      acc352.done()
    };
    let s357 = zp::raf(b0, &i.l[0]);
    let s356 = {
      let mut acc360 = zp::Acc::new();
      for (h358, t359) in zp::groups(&s357) {
        rt.tick();
        let hp362 = [h358];
        let p363 = zp::cat_path(a0, &hp362);
        let s364 = r26(rt, i, &p363, &t359);
        acc360.add(s364);
      }
      acc360.done()
    };
    let s365 = zp::union(&s348, &s356);
    let res347 = s365;
    rt.leave();
    rt.keep(k346, &res347);
    res347
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k366 = rt.key(19);
    k366.path(a0);
    k366.space(rt, b0);
    if let Some(v) = rt.look(&k366) {
        return v;
    }
    rt.enter();
    let s369 = zp::res(b0, &i.l[0]);
    let p374 = zp::cat_path(a0, &i.k[2]);
    let s368 = {
      let mut acc372 = zp::Acc::new();
      for (h370, t371) in zp::groups(&s369) {
        rt.tick();
        let s375 = r8(rt, i, &p374, &t371);
        acc372.add(s375);
      }
      acc372.done()
    };
    let s377 = zp::raf(b0, &i.l[0]);
    let s376 = {
      let mut acc380 = zp::Acc::new();
      for (h378, t379) in zp::groups(&s377) {
        rt.tick();
        let hp382 = [h378];
        let p383 = zp::cat_path(a0, &hp382);
        let s384 = r27(rt, i, &p383, &t379);
        acc380.add(s384);
      }
      acc380.done()
    };
    let s385 = zp::union(&s368, &s376);
    let res367 = s385;
    rt.leave();
    rt.keep(k366, &res367);
    res367
}

fn r22(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k386 = rt.key(20);
    k386.space(rt, b0);
    if let Some(v) = rt.look(&k386) {
        return v;
    }
    rt.enter();
    let s389 = zp::res(b0, &i.l[0]);
    let s388 = zp::tails_union(&s389);
    let s391 = zp::raf(b0, &i.l[0]);
    let s390 = {
      let mut acc394 = zp::Acc::new();
      for (h392, t393) in zp::groups(&s391) {
        rt.tick();
        let s396 = r28(rt, i, &t393);
        acc394.add(s396);
      }
      acc394.done()
    };
    let s397 = zp::union(&s388, &s390);
    let res387 = s397;
    rt.leave();
    rt.keep(k386, &res387);
    res387
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k398 = rt.key(21);
    k398.path(a0);
    k398.space(rt, b0);
    k398.space(rt, b1);
    k398.space(rt, b2);
    k398.space(rt, b3);
    if let Some(v) = rt.look(&k398) {
        return v;
    }
    rt.enter();
    let s401 = zp::res(b0, &i.l[0]);
    let p402 = zp::cat_path(a0, &i.k[2]);
    let hs408 = rt.token(b1);
    let hs409 = rt.token(b2);
    let hs410 = rt.token(b3);
    let s400 = {
      let mut acc405 = zp::Acc::new();
      for (h403, t404) in zp::groups(&s401) {
        rt.tick();
        let mut k407 = rt.key(0xd2b90da9fe5bcbeb);
        k407.byte(h403);
        k407.space(rt, &t404);
        k407.path(&p402);
        k407.hash(hs408);
        k407.hash(hs409);
        k407.hash(hs410);
        let r406 = match rt.look(&k407) {
          Some(v) => v,
          None => {
            let s411 = r15(rt, i, &p402, &t404, b1, b2, b3);
            let v = s411;
            rt.keep(k407, &v);
            v
          }
        };
        acc405.add(r406);
      }
      acc405.done()
    };
    let s413 = zp::raf(b0, &i.l[0]);
    let s412 = {
      let mut acc416 = zp::Acc::new();
      for (h414, t415) in zp::groups(&s413) {
        rt.tick();
        let mut k418 = rt.key(0x9a343c261c96ca96);
        k418.byte(h414);
        k418.space(rt, &t415);
        k418.path(a0);
        k418.hash(hs408);
        k418.hash(hs409);
        k418.hash(hs410);
        let r417 = match rt.look(&k418) {
          Some(v) => v,
          None => {
            let hp419 = [h414];
            let p420 = zp::cat_path(a0, &hp419);
            let s421 = r29(rt, i, &p420, &t415, b1, b2, b3);
            let v = s421;
            rt.keep(k418, &v);
            v
          }
        };
        acc416.add(r417);
      }
      acc416.done()
    };
    let s422 = zp::union(&s400, &s412);
    let res399 = s422;
    rt.leave();
    rt.keep(k398, &res399);
    res399
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k423 = rt.key(22);
    k423.path(a0);
    k423.path(a1);
    k423.space(rt, b0);
    if let Some(v) = rt.look(&k423) {
        return v;
    }
    rt.enter();
    let s426 = zp::res(b0, &i.l[0]);
    let p431 = zp::cat_path(a0, &i.k[2]);
    let s425 = {
      let mut acc429 = zp::Acc::new();
      for (h427, t428) in zp::groups(&s426) {
        rt.tick();
        let s432 = r17(rt, i, &p431, a1, &t428);
        acc429.add(s432);
      }
      acc429.done()
    };
    let s434 = zp::raf(b0, &i.l[0]);
    let s433 = {
      let mut acc437 = zp::Acc::new();
      for (h435, t436) in zp::groups(&s434) {
        rt.tick();
        let hp439 = [h435];
        let p440 = zp::cat_path(a0, &hp439);
        let s441 = r30(rt, i, &p440, a1, &t436);
        acc437.add(s441);
      }
      acc437.done()
    };
    let s442 = zp::union(&s425, &s433);
    let res424 = s442;
    rt.leave();
    rt.keep(k423, &res424);
    res424
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k443 = rt.key(23);
    k443.path(a0);
    k443.space(rt, b0);
    if let Some(v) = rt.look(&k443) {
        return v;
    }
    rt.enter();
    let s446 = zp::res(b0, &i.l[0]);
    let p451 = zp::cat_path(a0, &i.k[2]);
    let s445 = {
      let mut acc449 = zp::Acc::new();
      for (h447, t448) in zp::groups(&s446) {
        rt.tick();
        let s452 = r4(rt, i, &p451, &t448);
        acc449.add(s452);
      }
      acc449.done()
    };
    let res444 = s445;
    rt.leave();
    rt.keep(k443, &res444);
    res444
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k453 = rt.key(24);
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
        let s462 = r6(rt, i, &p461, &t458);
        acc459.add(s462);
      }
      acc459.done()
    };
    let res454 = s455;
    rt.leave();
    rt.keep(k453, &res454);
    res454
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k463 = rt.key(25);
    k463.path(a0);
    k463.space(rt, b0);
    if let Some(v) = rt.look(&k463) {
        return v;
    }
    rt.enter();
    let s466 = zp::res(b0, &i.l[0]);
    let p471 = zp::cat_path(a0, &i.k[2]);
    let s465 = {
      let mut acc469 = zp::Acc::new();
      for (h467, t468) in zp::groups(&s466) {
        rt.tick();
        let s472 = r8(rt, i, &p471, &t468);
        acc469.add(s472);
      }
      acc469.done()
    };
    let res464 = s465;
    rt.leave();
    rt.keep(k463, &res464);
    res464
}

fn r28(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k473 = rt.key(26);
    k473.space(rt, b0);
    if let Some(v) = rt.look(&k473) {
        return v;
    }
    rt.enter();
    let s476 = zp::res(b0, &i.l[0]);
    let s475 = zp::tails_union(&s476);
    let s478 = zp::raf(b0, &i.l[0]);
    let s477 = {
      let mut acc481 = zp::Acc::new();
      for (h479, t480) in zp::groups(&s478) {
        rt.tick();
        let s483 = r31(rt, i, &t480);
        acc481.add(s483);
      }
      acc481.done()
    };
    let s484 = zp::union(&s475, &s477);
    let res474 = s484;
    rt.leave();
    rt.keep(k473, &res474);
    res474
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k485 = rt.key(27);
    k485.path(a0);
    k485.space(rt, b0);
    k485.space(rt, b1);
    k485.space(rt, b2);
    k485.space(rt, b3);
    if let Some(v) = rt.look(&k485) {
        return v;
    }
    rt.enter();
    let s488 = zp::res(b0, &i.l[0]);
    let p489 = zp::cat_path(a0, &i.k[2]);
    let hs495 = rt.token(b1);
    let hs496 = rt.token(b2);
    let hs497 = rt.token(b3);
    let s487 = {
      let mut acc492 = zp::Acc::new();
      for (h490, t491) in zp::groups(&s488) {
        rt.tick();
        let mut k494 = rt.key(0xbdd6d4c3e00543f1);
        k494.byte(h490);
        k494.space(rt, &t491);
        k494.path(&p489);
        k494.hash(hs495);
        k494.hash(hs496);
        k494.hash(hs497);
        let r493 = match rt.look(&k494) {
          Some(v) => v,
          None => {
            let s498 = r15(rt, i, &p489, &t491, b1, b2, b3);
            let v = s498;
            rt.keep(k494, &v);
            v
          }
        };
        acc492.add(r493);
      }
      acc492.done()
    };
    let s500 = zp::raf(b0, &i.l[0]);
    let s499 = {
      let mut acc503 = zp::Acc::new();
      for (h501, t502) in zp::groups(&s500) {
        rt.tick();
        let mut k505 = rt.key(0x4d89d80763604a0f);
        k505.byte(h501);
        k505.space(rt, &t502);
        k505.path(a0);
        k505.hash(hs495);
        k505.hash(hs496);
        k505.hash(hs497);
        let r504 = match rt.look(&k505) {
          Some(v) => v,
          None => {
            let hp506 = [h501];
            let p507 = zp::cat_path(a0, &hp506);
            let s508 = r32(rt, i, &p507, &t502, b1, b2, b3);
            let v = s508;
            rt.keep(k505, &v);
            v
          }
        };
        acc503.add(r504);
      }
      acc503.done()
    };
    let s509 = zp::union(&s487, &s499);
    let res486 = s509;
    rt.leave();
    rt.keep(k485, &res486);
    res486
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k510 = rt.key(28);
    k510.path(a0);
    k510.path(a1);
    k510.space(rt, b0);
    if let Some(v) = rt.look(&k510) {
        return v;
    }
    rt.enter();
    let s513 = zp::res(b0, &i.l[0]);
    let p518 = zp::cat_path(a0, &i.k[2]);
    let s512 = {
      let mut acc516 = zp::Acc::new();
      for (h514, t515) in zp::groups(&s513) {
        rt.tick();
        let s519 = r17(rt, i, &p518, a1, &t515);
        acc516.add(s519);
      }
      acc516.done()
    };
    let s521 = zp::raf(b0, &i.l[0]);
    let s520 = {
      let mut acc524 = zp::Acc::new();
      for (h522, t523) in zp::groups(&s521) {
        rt.tick();
        let hp526 = [h522];
        let p527 = zp::cat_path(a0, &hp526);
        let s528 = r33(rt, i, &p527, a1, &t523);
        acc524.add(s528);
      }
      acc524.done()
    };
    let s529 = zp::union(&s512, &s520);
    let res511 = s529;
    rt.leave();
    rt.keep(k510, &res511);
    res511
}

fn r31(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k530 = rt.key(29);
    k530.space(rt, b0);
    if let Some(v) = rt.look(&k530) {
        return v;
    }
    rt.enter();
    let s533 = zp::res(b0, &i.l[0]);
    let s532 = zp::tails_union(&s533);
    let s535 = zp::raf(b0, &i.l[0]);
    let s534 = {
      let mut acc538 = zp::Acc::new();
      for (h536, t537) in zp::groups(&s535) {
        rt.tick();
        let s540 = r34(rt, i, &t537);
        acc538.add(s540);
      }
      acc538.done()
    };
    let s541 = zp::union(&s532, &s534);
    let res531 = s541;
    rt.leave();
    rt.keep(k530, &res531);
    res531
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k542 = rt.key(30);
    k542.path(a0);
    k542.space(rt, b0);
    k542.space(rt, b1);
    k542.space(rt, b2);
    k542.space(rt, b3);
    if let Some(v) = rt.look(&k542) {
        return v;
    }
    rt.enter();
    let s545 = zp::res(b0, &i.l[0]);
    let p546 = zp::cat_path(a0, &i.k[2]);
    let hs552 = rt.token(b1);
    let hs553 = rt.token(b2);
    let hs554 = rt.token(b3);
    let s544 = {
      let mut acc549 = zp::Acc::new();
      for (h547, t548) in zp::groups(&s545) {
        rt.tick();
        let mut k551 = rt.key(0xa8f49bddc1aebbf7);
        k551.byte(h547);
        k551.space(rt, &t548);
        k551.path(&p546);
        k551.hash(hs552);
        k551.hash(hs553);
        k551.hash(hs554);
        let r550 = match rt.look(&k551) {
          Some(v) => v,
          None => {
            let s555 = r15(rt, i, &p546, &t548, b1, b2, b3);
            let v = s555;
            rt.keep(k551, &v);
            v
          }
        };
        acc549.add(r550);
      }
      acc549.done()
    };
    let res543 = s544;
    rt.leave();
    rt.keep(k542, &res543);
    res543
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k556 = rt.key(31);
    k556.path(a0);
    k556.path(a1);
    k556.space(rt, b0);
    if let Some(v) = rt.look(&k556) {
        return v;
    }
    rt.enter();
    let s559 = zp::res(b0, &i.l[0]);
    let p564 = zp::cat_path(a0, &i.k[2]);
    let s558 = {
      let mut acc562 = zp::Acc::new();
      for (h560, t561) in zp::groups(&s559) {
        rt.tick();
        let s565 = r17(rt, i, &p564, a1, &t561);
        acc562.add(s565);
      }
      acc562.done()
    };
    let res557 = s558;
    rt.leave();
    rt.keep(k556, &res557);
    res557
}

fn r34(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k566 = rt.key(32);
    k566.space(rt, b0);
    if let Some(v) = rt.look(&k566) {
        return v;
    }
    rt.enter();
    let s569 = zp::res(b0, &i.l[0]);
    let s568 = zp::tails_union(&s569);
    let s571 = zp::raf(b0, &i.l[0]);
    let s570 = {
      let mut acc574 = zp::Acc::new();
      for (h572, t573) in zp::groups(&s571) {
        rt.tick();
        let s576 = r35(rt, i, &t573);
        acc574.add(s576);
      }
      acc574.done()
    };
    let s577 = zp::union(&s568, &s570);
    let res567 = s577;
    rt.leave();
    rt.keep(k566, &res567);
    res567
}

fn r35(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k578 = rt.key(33);
    k578.space(rt, b0);
    if let Some(v) = rt.look(&k578) {
        return v;
    }
    rt.enter();
    let s581 = zp::res(b0, &i.l[0]);
    let s580 = zp::tails_union(&s581);
    let res579 = s580;
    rt.leave();
    rt.keep(k578, &res579);
    res579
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
// inputs: K 3, L 1, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "189c3c450585343416b8", run: p0::run, consts: 3, lits: 1, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
