// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key d1c27e26d29b747dd397
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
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
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--no-memo | --counts | --check]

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
        let s16 = r4(rt, i, &p15, &t12);
        acc13.add(s16);
      }
      acc13.done()
    };
    let s18 = zp::raf(b0, &i.l[1]);
    let s17 = {
      let mut acc21 = zp::Acc::new();
      for (h19, t20) in zp::groups(&s18) {
        rt.tick();
        let hp23 = [h19];
        let p24 = zp::cat_path(a0, &hp23);
        let s25 = r0(rt, i, &p24, &t20);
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
    let s30 = zp::res(b0, &i.l[1]);
    let p35 = zp::cat_path(a0, &i.k[2]);
    let s29 = {
      let mut acc33 = zp::Acc::new();
      for (h31, t32) in zp::groups(&s30) {
        rt.tick();
        let s36 = r5(rt, i, &p35, &t32);
        acc33.add(s36);
      }
      acc33.done()
    };
    let s38 = zp::raf(b0, &i.l[1]);
    let s37 = {
      let mut acc41 = zp::Acc::new();
      for (h39, t40) in zp::groups(&s38) {
        rt.tick();
        let hp43 = [h39];
        let p44 = zp::cat_path(a0, &hp43);
        let s45 = r1(rt, i, &p44, &t40);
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
    let s50 = zp::res(b0, &i.l[1]);
    let p55 = zp::cat_path(a0, &i.k[2]);
    let s49 = {
      let mut acc53 = zp::Acc::new();
      for (h51, t52) in zp::groups(&s50) {
        rt.tick();
        let s56 = r6(rt, i, &p55, &t52);
        acc53.add(s56);
      }
      acc53.done()
    };
    let s58 = zp::raf(b0, &i.l[1]);
    let s57 = {
      let mut acc61 = zp::Acc::new();
      for (h59, t60) in zp::groups(&s58) {
        rt.tick();
        let hp63 = [h59];
        let p64 = zp::cat_path(a0, &hp63);
        let s65 = r2(rt, i, &p64, &t60);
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

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k67 = rt.key(4);
    k67.path(a0);
    k67.space(rt, b0);
    if let Some(v) = rt.look(&k67) {
        return v;
    }
    rt.enter();
    let s70 = zp::res(b0, &i.l[1]);
    let p71 = zp::cat_path(a0, &i.k[2]);
    let s69 = {
      let mut acc74 = zp::Acc::new();
      for (h72, t73) in zp::groups(&s70) {
        rt.tick();
        let mut k76 = rt.key(0xc06ec96a61bb0df5);
        k76.byte(h72);
        k76.space(rt, &t73);
        k76.path(&p71);
        let r75 = match rt.look(&k76) {
          Some(v) => v,
          None => {
            let s77 = r7(rt, i, &p71, &t73);
            let v = s77;
            rt.keep(k76, &v);
            v
          }
        };
        acc74.add(r75);
      }
      acc74.done()
    };
    let s79 = zp::raf(b0, &i.l[1]);
    let s78 = {
      let mut acc82 = zp::Acc::new();
      for (h80, t81) in zp::groups(&s79) {
        rt.tick();
        let mut k84 = rt.key(0x3ef497ada237487c);
        k84.byte(h80);
        k84.space(rt, &t81);
        k84.path(a0);
        let r83 = match rt.look(&k84) {
          Some(v) => v,
          None => {
            let hp85 = [h80];
            let p86 = zp::cat_path(a0, &hp85);
            let s87 = r3(rt, i, &p86, &t81);
            let v = s87;
            rt.keep(k84, &v);
            v
          }
        };
        acc82.add(r83);
      }
      acc82.done()
    };
    let s88 = zp::union(&s69, &s78);
    let res68 = s88;
    rt.leave();
    rt.keep(k67, &res68);
    res68
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k89 = rt.key(5);
    k89.path(a0);
    k89.space(rt, b0);
    if let Some(v) = rt.look(&k89) {
        return v;
    }
    rt.enter();
    let s91 = r8(rt, i, a0, &i.k[3], &i.k[1]);
    let s92 = zp::wrap(&s91, &i.k[0]);
    let s93 = zp::wrap(&s92, a0);
    let res90 = s93;
    rt.leave();
    rt.keep(k89, &res90);
    res90
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k94 = rt.key(6);
    k94.path(a0);
    k94.space(rt, b0);
    if let Some(v) = rt.look(&k94) {
        return v;
    }
    rt.enter();
    let s96 = zp::unwrap(&i.l[0], &i.k[1]);
    let s97 = zp::unwrap(b0, &i.k[4]);
    let s98 = zp::sub(&s96, &s97);
    let s99 = r9(rt, i, &i.k[0], a0, &s98, b0);
    let res95 = s99;
    rt.leave();
    rt.keep(k94, &res95);
    res95
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k100 = rt.key(7);
    k100.path(a0);
    k100.space(rt, b0);
    if let Some(v) = rt.look(&k100) {
        return v;
    }
    rt.enter();
    let s102 = r10(rt, i, &i.k[0], a0, b0);
    let res101 = s102;
    rt.leave();
    rt.keep(k100, &res101);
    res101
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k103 = rt.key(8);
    k103.path(a0);
    k103.space(rt, b0);
    if let Some(v) = rt.look(&k103) {
        return v;
    }
    rt.enter();
    let s105 = r11(rt, i, &i.k[0], a0, b0);
    let res104 = s105;
    rt.leave();
    rt.keep(k103, &res104);
    res104
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    let mut k106 = rt.key(9);
    k106.path(a0);
    k106.path(a1);
    k106.path(a2);
    if let Some(v) = rt.look(&k106) {
        return v;
    }
    rt.enter();
    let s108 = zp::unwrap(&i.l[0], a2);
    let s109 = r12(rt, i, &i.k[0], a1, a0, &s108);
    let s110 = zp::cat(&s108, &s108);
    let s111 = zp::inter(&s109, &s110);
    let res107 = s111;
    rt.leave();
    rt.keep(k106, &res107);
    res107
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k112 = rt.key(10);
    k112.path(a0);
    k112.path(a1);
    k112.space(rt, b0);
    k112.space(rt, b1);
    if let Some(v) = rt.look(&k112) {
        return v;
    }
    rt.enter();
    let s115 = zp::res(b0, &i.l[1]);
    let p120 = zp::cat_path(a0, &i.k[2]);
    let s114 = {
      let mut acc118 = zp::Acc::new();
      for (h116, t117) in zp::groups(&s115) {
        rt.tick();
        let s121 = r13(rt, i, &p120, a1, &t117, b1);
        acc118.add(s121);
      }
      acc118.done()
    };
    let s123 = zp::raf(b0, &i.l[1]);
    let s122 = {
      let mut acc126 = zp::Acc::new();
      for (h124, t125) in zp::groups(&s123) {
        rt.tick();
        let hp128 = [h124];
        let p129 = zp::cat_path(a0, &hp128);
        let s130 = r9(rt, i, &p129, a1, &t125, b1);
        acc126.add(s130);
      }
      acc126.done()
    };
    let s131 = zp::union(&s114, &s122);
    let res113 = s131;
    rt.leave();
    rt.keep(k112, &res113);
    res113
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k132 = rt.key(11);
    k132.path(a0);
    k132.path(a1);
    k132.space(rt, b0);
    if let Some(v) = rt.look(&k132) {
        return v;
    }
    rt.enter();
    let s135 = zp::res(b0, &i.l[1]);
    let p140 = zp::cat_path(a0, &i.k[2]);
    let s134 = {
      let mut acc138 = zp::Acc::new();
      for (h136, t137) in zp::groups(&s135) {
        rt.tick();
        let s141 = r14(rt, i, &p140, a1, &t137);
        acc138.add(s141);
      }
      acc138.done()
    };
    let s143 = zp::raf(b0, &i.l[1]);
    let s142 = {
      let mut acc146 = zp::Acc::new();
      for (h144, t145) in zp::groups(&s143) {
        rt.tick();
        let hp148 = [h144];
        let p149 = zp::cat_path(a0, &hp148);
        let s150 = r10(rt, i, &p149, a1, &t145);
        acc146.add(s150);
      }
      acc146.done()
    };
    let s151 = zp::union(&s134, &s142);
    let res133 = s151;
    rt.leave();
    rt.keep(k132, &res133);
    res133
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k152 = rt.key(12);
    k152.path(a0);
    k152.path(a1);
    k152.space(rt, b0);
    if let Some(v) = rt.look(&k152) {
        return v;
    }
    rt.enter();
    let s155 = zp::res(b0, &i.l[1]);
    let p156 = zp::cat_path(a0, &i.k[2]);
    let s154 = {
      let mut acc159 = zp::Acc::new();
      for (h157, t158) in zp::groups(&s155) {
        rt.tick();
        let mut k161 = rt.key(0xd465bad935f360a3);
        k161.byte(h157);
        k161.space(rt, &t158);
        k161.path(&p156);
        k161.path(a1);
        let r160 = match rt.look(&k161) {
          Some(v) => v,
          None => {
            let s162 = r15(rt, i, &p156, a1, &t158);
            let v = s162;
            rt.keep(k161, &v);
            v
          }
        };
        acc159.add(r160);
      }
      acc159.done()
    };
    let s164 = zp::raf(b0, &i.l[1]);
    let s163 = {
      let mut acc167 = zp::Acc::new();
      for (h165, t166) in zp::groups(&s164) {
        rt.tick();
        let mut k169 = rt.key(0xcab108ae27ce111f);
        k169.byte(h165);
        k169.space(rt, &t166);
        k169.path(a0);
        k169.path(a1);
        let r168 = match rt.look(&k169) {
          Some(v) => v,
          None => {
            let hp170 = [h165];
            let p171 = zp::cat_path(a0, &hp170);
            let s172 = r11(rt, i, &p171, a1, &t166);
            let v = s172;
            rt.keep(k169, &v);
            v
          }
        };
        acc167.add(r168);
      }
      acc167.done()
    };
    let s173 = zp::union(&s154, &s163);
    let res153 = s173;
    rt.leave();
    rt.keep(k152, &res153);
    res153
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k174 = rt.key(13);
    k174.path(a0);
    k174.path(a1);
    k174.path(a2);
    k174.space(rt, b0);
    if let Some(v) = rt.look(&k174) {
        return v;
    }
    rt.enter();
    let s177 = zp::res(b0, &i.l[1]);
    let p178 = zp::cat_path(a0, &i.k[2]);
    let s176 = {
      let mut acc181 = zp::Acc::new();
      for (h179, t180) in zp::groups(&s177) {
        rt.tick();
        let mut k183 = rt.key(0xdd52b6e61f283d76);
        k183.byte(h179);
        k183.space(rt, &t180);
        k183.path(&p178);
        k183.path(a1);
        k183.path(a2);
        let r182 = match rt.look(&k183) {
          Some(v) => v,
          None => {
            let s184 = r16(rt, i, &p178, a1, a2, &t180);
            let v = s184;
            rt.keep(k183, &v);
            v
          }
        };
        acc181.add(r182);
      }
      acc181.done()
    };
    let s186 = zp::raf(b0, &i.l[1]);
    let s185 = {
      let mut acc189 = zp::Acc::new();
      for (h187, t188) in zp::groups(&s186) {
        rt.tick();
        let mut k191 = rt.key(0x73b22a75a314b98f);
        k191.byte(h187);
        k191.space(rt, &t188);
        k191.path(a0);
        k191.path(a1);
        k191.path(a2);
        let r190 = match rt.look(&k191) {
          Some(v) => v,
          None => {
            let hp192 = [h187];
            let p193 = zp::cat_path(a0, &hp192);
            let s194 = r12(rt, i, &p193, a1, a2, &t188);
            let v = s194;
            rt.keep(k191, &v);
            v
          }
        };
        acc189.add(r190);
      }
      acc189.done()
    };
    let s195 = zp::union(&s176, &s185);
    let res175 = s195;
    rt.leave();
    rt.keep(k174, &res175);
    res175
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k196 = rt.key(14);
    k196.path(a0);
    k196.path(a1);
    k196.space(rt, b0);
    k196.space(rt, b1);
    if let Some(v) = rt.look(&k196) {
        return v;
    }
    rt.enter();
    let s198 = r8(rt, i, a0, &i.k[4], &i.k[1]);
    let s199 = zp::union(&s198, b1);
    let s200 = zp::wrap(&s199, a1);
    let s201 = zp::wrap(&s200, a0);
    let res197 = s201;
    rt.leave();
    rt.keep(k196, &res197);
    res197
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k202 = rt.key(15);
    k202.path(a0);
    k202.path(a1);
    k202.space(rt, b0);
    if let Some(v) = rt.look(&k202) {
        return v;
    }
    rt.enter();
    let s204 = zp::unwrap(&i.l[0], &i.k[1]);
    let s205 = zp::unwrap(b0, &i.k[5]);
    let s206 = zp::sub(&s204, &s205);
    let s207 = r17(rt, i, &i.k[0], a1, a0, &s206, b0);
    let res203 = s207;
    rt.leave();
    rt.keep(k202, &res203);
    res203
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k208 = rt.key(16);
    k208.path(a0);
    k208.path(a1);
    k208.space(rt, b0);
    if let Some(v) = rt.look(&k208) {
        return v;
    }
    rt.enter();
    let s210 = r18(rt, i, &i.k[0], a1, a0, b0);
    let res209 = s210;
    rt.leave();
    rt.keep(k208, &res209);
    res209
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k211 = rt.key(17);
    k211.path(a0);
    k211.path(a1);
    k211.path(a2);
    k211.space(rt, b0);
    if let Some(v) = rt.look(&k211) {
        return v;
    }
    rt.enter();
    let s213 = zp::single(a0);
    let s214 = zp::wrap(&s213, a1);
    let s215 = zp::single(a2);
    let s216 = zp::wrap(&s215, a0);
    let s217 = zp::unwrap(&i.l[2], a1);
    let s218 = zp::unwrap(&s217, a0);
    let s219 = zp::unwrap(&i.l[2], a2);
    let s220 = zp::unwrap(&s219, a0);
    let s221 = zp::cat(&s218, &s220);
    let s222 = zp::unwrap(&i.l[3], a2);
    let s223 = zp::unwrap(&s222, a0);
    let s224 = zp::cat(&s218, &s223);
    let s225 = zp::unwrap(&i.l[3], a1);
    let s226 = zp::unwrap(&s225, a0);
    let s227 = zp::cat(&s226, &s220);
    let s228 = zp::cat(&s226, &s223);
    let s229 = zp::union_all(&[&s214, &s216, &s221, &s224, &s227, &s228]);
    let res212 = s229;
    rt.leave();
    rt.keep(k211, &res212);
    res212
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k230 = rt.key(18);
    k230.path(a0);
    k230.path(a1);
    k230.path(a2);
    k230.space(rt, b0);
    k230.space(rt, b1);
    if let Some(v) = rt.look(&k230) {
        return v;
    }
    rt.enter();
    let s233 = zp::res(b0, &i.l[1]);
    let p238 = zp::cat_path(a0, &i.k[2]);
    let s232 = {
      let mut acc236 = zp::Acc::new();
      for (h234, t235) in zp::groups(&s233) {
        rt.tick();
        let s239 = r19(rt, i, &p238, a1, a2, &t235, b1);
        acc236.add(s239);
      }
      acc236.done()
    };
    let s241 = zp::raf(b0, &i.l[1]);
    let s240 = {
      let mut acc244 = zp::Acc::new();
      for (h242, t243) in zp::groups(&s241) {
        rt.tick();
        let hp246 = [h242];
        let p247 = zp::cat_path(a0, &hp246);
        let s248 = r17(rt, i, &p247, a1, a2, &t243, b1);
        acc244.add(s248);
      }
      acc244.done()
    };
    let s249 = zp::union(&s232, &s240);
    let res231 = s249;
    rt.leave();
    rt.keep(k230, &res231);
    res231
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k250 = rt.key(19);
    k250.path(a0);
    k250.path(a1);
    k250.path(a2);
    k250.space(rt, b0);
    if let Some(v) = rt.look(&k250) {
        return v;
    }
    rt.enter();
    let s253 = zp::res(b0, &i.l[1]);
    let p254 = zp::cat_path(a0, &i.k[2]);
    let s252 = {
      let mut acc257 = zp::Acc::new();
      for (h255, t256) in zp::groups(&s253) {
        rt.tick();
        let mut k259 = rt.key(0x5772537d5f44bb3b);
        k259.byte(h255);
        k259.space(rt, &t256);
        k259.path(&p254);
        k259.path(a1);
        k259.path(a2);
        let r258 = match rt.look(&k259) {
          Some(v) => v,
          None => {
            let s260 = r20(rt, i, &p254, a1, a2, &t256);
            let v = s260;
            rt.keep(k259, &v);
            v
          }
        };
        acc257.add(r258);
      }
      acc257.done()
    };
    let s262 = zp::raf(b0, &i.l[1]);
    let s261 = {
      let mut acc265 = zp::Acc::new();
      for (h263, t264) in zp::groups(&s262) {
        rt.tick();
        let mut k267 = rt.key(0x55fbe82501642f6e);
        k267.byte(h263);
        k267.space(rt, &t264);
        k267.path(a0);
        k267.path(a1);
        k267.path(a2);
        let r266 = match rt.look(&k267) {
          Some(v) => v,
          None => {
            let hp268 = [h263];
            let p269 = zp::cat_path(a0, &hp268);
            let s270 = r18(rt, i, &p269, a1, a2, &t264);
            let v = s270;
            rt.keep(k267, &v);
            v
          }
        };
        acc265.add(r266);
      }
      acc265.done()
    };
    let s271 = zp::union(&s252, &s261);
    let res251 = s271;
    rt.leave();
    rt.keep(k250, &res251);
    res251
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k272 = rt.key(20);
    k272.path(a0);
    k272.path(a1);
    k272.path(a2);
    k272.space(rt, b0);
    k272.space(rt, b1);
    if let Some(v) = rt.look(&k272) {
        return v;
    }
    rt.enter();
    let s274 = r8(rt, i, a0, &i.k[5], &i.k[1]);
    let s275 = zp::union(&s274, b1);
    let p276 = zp::cat_path(a1, a2);
    let s277 = zp::wrap(&s275, &p276);
    let s278 = zp::wrap(&s277, a0);
    let res273 = s278;
    rt.leave();
    rt.keep(k272, &res273);
    res273
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k279 = rt.key(21);
    k279.path(a0);
    k279.path(a1);
    k279.path(a2);
    k279.space(rt, b0);
    if let Some(v) = rt.look(&k279) {
        return v;
    }
    rt.enter();
    let s281 = zp::unwrap(&i.l[0], &i.k[1]);
    let s282 = zp::unwrap(b0, &i.k[1]);
    let s283 = zp::sub(&s281, &s282);
    let s284 = r21(rt, i, &i.k[0], a1, a2, a0, &s283, b0);
    let res280 = s284;
    rt.leave();
    rt.keep(k279, &res280);
    res280
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k285 = rt.key(22);
    k285.path(a0);
    k285.path(a1);
    k285.path(a2);
    k285.path(a3);
    k285.space(rt, b0);
    k285.space(rt, b1);
    if let Some(v) = rt.look(&k285) {
        return v;
    }
    rt.enter();
    let s288 = zp::res(b0, &i.l[1]);
    let p289 = zp::cat_path(a0, &i.k[2]);
    let hs295 = rt.token(b1);
    let s287 = {
      let mut acc292 = zp::Acc::new();
      for (h290, t291) in zp::groups(&s288) {
        rt.tick();
        let mut k294 = rt.key(0x62e68098022deb3c);
        k294.byte(h290);
        k294.space(rt, &t291);
        k294.path(&p289);
        k294.path(a1);
        k294.path(a2);
        k294.path(a3);
        k294.hash(hs295);
        let r293 = match rt.look(&k294) {
          Some(v) => v,
          None => {
            let s296 = r22(rt, i, &p289, a1, a2, a3, &t291, b1);
            let v = s296;
            rt.keep(k294, &v);
            v
          }
        };
        acc292.add(r293);
      }
      acc292.done()
    };
    let s298 = zp::raf(b0, &i.l[1]);
    let s297 = {
      let mut acc301 = zp::Acc::new();
      for (h299, t300) in zp::groups(&s298) {
        rt.tick();
        let mut k303 = rt.key(0x547bdd1ad2c853bf);
        k303.byte(h299);
        k303.space(rt, &t300);
        k303.path(a0);
        k303.path(a1);
        k303.path(a2);
        k303.path(a3);
        k303.hash(hs295);
        let r302 = match rt.look(&k303) {
          Some(v) => v,
          None => {
            let hp304 = [h299];
            let p305 = zp::cat_path(a0, &hp304);
            let s306 = r21(rt, i, &p305, a1, a2, a3, &t300, b1);
            let v = s306;
            rt.keep(k303, &v);
            v
          }
        };
        acc301.add(r302);
      }
      acc301.done()
    };
    let s307 = zp::union(&s287, &s297);
    let res286 = s307;
    rt.leave();
    rt.keep(k285, &res286);
    res286
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k308 = rt.key(23);
    k308.path(a0);
    k308.path(a1);
    k308.path(a2);
    k308.path(a3);
    k308.space(rt, b0);
    k308.space(rt, b1);
    if let Some(v) = rt.look(&k308) {
        return v;
    }
    rt.enter();
    let s310 = zp::unwrap(&i.l[0], &i.k[1]);
    let s311 = r12(rt, i, &i.k[0], &i.k[1], a0, &s310);
    let s312 = zp::cat(&s310, &s310);
    let s313 = zp::inter(&s311, &s312);
    let s314 = zp::union(&s313, b1);
    let p315 = zp::cat_path(a1, a2);
    let p316 = zp::cat_path(&p315, a3);
    let s317 = zp::wrap(&s314, &p316);
    let s318 = zp::wrap(&s317, a0);
    let res309 = s318;
    rt.leave();
    rt.keep(k308, &res309);
    res309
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
// inputs: K 6, L 4, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "d1c27e26d29b747dd397", run: p0::run, consts: 6, lits: 4, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
