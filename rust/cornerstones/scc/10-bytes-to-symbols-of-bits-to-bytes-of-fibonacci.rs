// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 6c75d81f67d3d4a9385f
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.01.01"
//   K[1] = ""
//   K[2] = "00"
//   K[3] = "01"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   M[0] = S"g", 12 paths
// value: 6 paths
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
    let s10 = zp::res(b0, &i.l[0]);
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
    let s18 = zp::res(b0, &i.l[1]);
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
    let s29 = zp::res(b0, &i.l[0]);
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
    let s37 = zp::res(b0, &i.l[1]);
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
    let s48 = zp::res(b0, &i.l[0]);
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
    let s56 = zp::res(b0, &i.l[1]);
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
    let s67 = r7(rt, i, &i.k[1], &s66, b1, b0, b2);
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
        let s77 = r0(rt, i, &p76, &t73);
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
        let s85 = r8(rt, i, &p84, &t81);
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
        let s96 = r1(rt, i, &p95, &t92);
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
        let s104 = r9(rt, i, &p103, &t100);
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
        let s115 = r2(rt, i, &p114, &t111);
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
        let s123 = r10(rt, i, &p122, &t119);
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

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k125 = rt.key(8);
    k125.path(a0);
    k125.space(rt, b0);
    k125.space(rt, b1);
    k125.space(rt, b2);
    k125.space(rt, b3);
    if let Some(v) = rt.look(&k125) {
        return v;
    }
    rt.enter();
    let s128 = zp::res(b0, &i.l[0]);
    let p129 = zp::cat_path(a0, &i.k[2]);
    let hs135 = rt.token(b1);
    let hs136 = rt.token(b2);
    let hs137 = rt.token(b3);
    let s127 = {
      let mut acc132 = zp::Acc::new();
      for (h130, t131) in zp::groups(&s128) {
        rt.tick();
        let mut k134 = rt.key(0xe7b3d9ce2f32f48c);
        k134.byte(h130);
        k134.space(rt, &t131);
        k134.path(&p129);
        k134.hash(hs135);
        k134.hash(hs136);
        k134.hash(hs137);
        let r133 = match rt.look(&k134) {
          Some(v) => v,
          None => {
            let s138 = r7(rt, i, &p129, &t131, b1, b2, b3);
            let v = s138;
            rt.keep(k134, &v);
            v
          }
        };
        acc132.add(r133);
      }
      acc132.done()
    };
    let s140 = zp::res(b0, &i.l[1]);
    let p141 = zp::cat_path(a0, &i.k[3]);
    let s139 = {
      let mut acc144 = zp::Acc::new();
      for (h142, t143) in zp::groups(&s140) {
        rt.tick();
        let mut k146 = rt.key(0x1f3512a275e950b2);
        k146.byte(h142);
        k146.space(rt, &t143);
        k146.path(&p141);
        k146.hash(hs135);
        k146.hash(hs136);
        k146.hash(hs137);
        let r145 = match rt.look(&k146) {
          Some(v) => v,
          None => {
            let s147 = r11(rt, i, &p141, &t143, b1, b2, b3);
            let v = s147;
            rt.keep(k146, &v);
            v
          }
        };
        acc144.add(r145);
      }
      acc144.done()
    };
    let s148 = zp::union(&s127, &s139);
    let res126 = s148;
    rt.leave();
    rt.keep(k125, &res126);
    res126
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k149 = rt.key(9);
    k149.path(a0);
    k149.space(rt, b0);
    if let Some(v) = rt.look(&k149) {
        return v;
    }
    rt.enter();
    let s151 = r12(rt, i, &i.k[1], a0, b0);
    let res150 = s151;
    rt.leave();
    rt.keep(k149, &res150);
    res150
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s154 = zp::single(a0);
    let res153 = s154;
    res153
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s157 = zp::single(a0);
    let res156 = s157;
    res156
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k158 = rt.key(10);
    k158.path(a0);
    k158.space(rt, b0);
    k158.space(rt, b1);
    k158.space(rt, b2);
    k158.space(rt, b3);
    if let Some(v) = rt.look(&k158) {
        return v;
    }
    rt.enter();
    let s161 = zp::res(b0, &i.l[0]);
    let p162 = zp::cat_path(a0, &i.k[2]);
    let hs168 = rt.token(b1);
    let hs169 = rt.token(b2);
    let hs170 = rt.token(b3);
    let s160 = {
      let mut acc165 = zp::Acc::new();
      for (h163, t164) in zp::groups(&s161) {
        rt.tick();
        let mut k167 = rt.key(0xd2d1a0e810dc6c92);
        k167.byte(h163);
        k167.space(rt, &t164);
        k167.path(&p162);
        k167.hash(hs168);
        k167.hash(hs169);
        k167.hash(hs170);
        let r166 = match rt.look(&k167) {
          Some(v) => v,
          None => {
            let s171 = r7(rt, i, &p162, &t164, b1, b2, b3);
            let v = s171;
            rt.keep(k167, &v);
            v
          }
        };
        acc165.add(r166);
      }
      acc165.done()
    };
    let s173 = zp::res(b0, &i.l[1]);
    let p174 = zp::cat_path(a0, &i.k[3]);
    let s172 = {
      let mut acc177 = zp::Acc::new();
      for (h175, t176) in zp::groups(&s173) {
        rt.tick();
        let mut k179 = rt.key(0x4606ac569294fb1a);
        k179.byte(h175);
        k179.space(rt, &t176);
        k179.path(&p174);
        k179.hash(hs168);
        k179.hash(hs169);
        k179.hash(hs170);
        let r178 = match rt.look(&k179) {
          Some(v) => v,
          None => {
            let s180 = r13(rt, i, &p174, &t176, b1, b2, b3);
            let v = s180;
            rt.keep(k179, &v);
            v
          }
        };
        acc177.add(r178);
      }
      acc177.done()
    };
    let s181 = zp::union(&s160, &s172);
    let res159 = s181;
    rt.leave();
    rt.keep(k158, &res159);
    res159
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k182 = rt.key(11);
    k182.path(a0);
    k182.path(a1);
    k182.space(rt, b0);
    if let Some(v) = rt.look(&k182) {
        return v;
    }
    rt.enter();
    let s185 = zp::res(b0, &i.l[0]);
    let p190 = zp::cat_path(a0, &i.k[2]);
    let s184 = {
      let mut acc188 = zp::Acc::new();
      for (h186, t187) in zp::groups(&s185) {
        rt.tick();
        let s191 = r12(rt, i, &p190, a1, &t187);
        acc188.add(s191);
      }
      acc188.done()
    };
    let s193 = zp::res(b0, &i.l[1]);
    let p198 = zp::cat_path(a0, &i.k[3]);
    let s192 = {
      let mut acc196 = zp::Acc::new();
      for (h194, t195) in zp::groups(&s193) {
        rt.tick();
        let s199 = r14(rt, i, &p198, a1, &t195);
        acc196.add(s199);
      }
      acc196.done()
    };
    let s200 = zp::union(&s184, &s192);
    let res183 = s200;
    rt.leave();
    rt.keep(k182, &res183);
    res183
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k201 = rt.key(12);
    k201.path(a0);
    k201.space(rt, b0);
    k201.space(rt, b1);
    k201.space(rt, b2);
    k201.space(rt, b3);
    if let Some(v) = rt.look(&k201) {
        return v;
    }
    rt.enter();
    let s204 = zp::single(a0);
    let s203 = {
      let mut cur205 = s204.clone();
      loop {
        rt.tick();
        let step206 = {
          let s207 = zp::inter(&cur205, b3);
          let s208 = zp::inter(&cur205, b3);
          let s209 = zp::res(b2, &s208);
          let s210 = r15(rt, i, &s209);
          let s211 = zp::inter(&s210, b3);
          let s212 = zp::union(&s207, &s211);
          s212
        };
        if !zp::grow(&mut cur205, step206) {
          break;
        }
      }
      cur205
    };
    let s213 = {
      let mut cur214 = s204.clone();
      loop {
        rt.tick();
        let step215 = {
          let s216 = zp::inter(&cur214, b3);
          let s217 = zp::inter(&cur214, b3);
          let s218 = zp::res(b1, &s217);
          let s219 = r15(rt, i, &s218);
          let s220 = zp::inter(&s219, b3);
          let s221 = zp::union(&s216, &s220);
          s221
        };
        if !zp::grow(&mut cur214, step215) {
          break;
        }
      }
      cur214
    };
    let s222 = zp::inter(&s203, &s213);
    let s223 = zp::sub(&s222, &s204);
    let s224 = zp::wrap(&s223, a0);
    let s225 = zp::sub(&s203, &s213);
    let s226 = r3(rt, i, b2, b1, &s225);
    let s227 = zp::sub(&s213, &s203);
    let s228 = r3(rt, i, b2, b1, &s227);
    let s229 = zp::sub(b3, &s203);
    let s230 = zp::sub(&s229, &s213);
    let s231 = r3(rt, i, b2, b1, &s230);
    let s232 = zp::union_all(&[&s224, &s226, &s228, &s231]);
    let res202 = s232;
    rt.leave();
    rt.keep(k201, &res202);
    res202
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k233 = rt.key(13);
    k233.path(a0);
    k233.path(a1);
    k233.space(rt, b0);
    if let Some(v) = rt.look(&k233) {
        return v;
    }
    rt.enter();
    let s236 = zp::res(b0, &i.l[0]);
    let p241 = zp::cat_path(a0, &i.k[2]);
    let s235 = {
      let mut acc239 = zp::Acc::new();
      for (h237, t238) in zp::groups(&s236) {
        rt.tick();
        let s242 = r12(rt, i, &p241, a1, &t238);
        acc239.add(s242);
      }
      acc239.done()
    };
    let s244 = zp::res(b0, &i.l[1]);
    let p249 = zp::cat_path(a0, &i.k[3]);
    let s243 = {
      let mut acc247 = zp::Acc::new();
      for (h245, t246) in zp::groups(&s244) {
        rt.tick();
        let s250 = r16(rt, i, &p249, a1, &t246);
        acc247.add(s250);
      }
      acc247.done()
    };
    let s251 = zp::union(&s235, &s243);
    let res234 = s251;
    rt.leave();
    rt.keep(k233, &res234);
    res234
}

fn r15(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k252 = rt.key(14);
    k252.space(rt, b0);
    if let Some(v) = rt.look(&k252) {
        return v;
    }
    rt.enter();
    let s255 = zp::res(b0, &i.l[0]);
    let s254 = {
      let mut acc258 = zp::Acc::new();
      for (h256, t257) in zp::groups(&s255) {
        rt.tick();
        let s260 = r15(rt, i, &t257);
        acc258.add(s260);
      }
      acc258.done()
    };
    let s262 = zp::res(b0, &i.l[1]);
    let s261 = {
      let mut acc265 = zp::Acc::new();
      for (h263, t264) in zp::groups(&s262) {
        rt.tick();
        let s267 = r17(rt, i, &t264);
        acc265.add(s267);
      }
      acc265.done()
    };
    let s268 = zp::union(&s254, &s261);
    let res253 = s268;
    rt.leave();
    rt.keep(k252, &res253);
    res253
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let p271 = zp::cat_path(a0, a1);
    let s272 = zp::single(&p271);
    let res270 = s272;
    res270
}

fn r17(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k273 = rt.key(15);
    k273.space(rt, b0);
    if let Some(v) = rt.look(&k273) {
        return v;
    }
    rt.enter();
    let s276 = zp::res(b0, &i.l[0]);
    let s275 = {
      let mut acc279 = zp::Acc::new();
      for (h277, t278) in zp::groups(&s276) {
        rt.tick();
        let s281 = r15(rt, i, &t278);
        acc279.add(s281);
      }
      acc279.done()
    };
    let s283 = zp::res(b0, &i.l[1]);
    let s282 = zp::tails_union(&s283);
    let s284 = zp::union(&s275, &s282);
    let res274 = s284;
    rt.leave();
    rt.keep(k273, &res274);
    res274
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
  zp::Program { key: "6c75d81f67d3d4a9385f", run: p0::run, consts: 4, lits: 2, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
