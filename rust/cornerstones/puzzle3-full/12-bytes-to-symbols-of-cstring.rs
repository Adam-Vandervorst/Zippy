// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 1b7f5dd4a2eb9a37e92e
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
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
//   L[10] = a literal, 1 paths
//   L[11] = a literal, 1 paths
//   L[12] = a literal, 1 paths
//   L[13] = a literal, 1 paths
//   L[14] = a literal, 4 paths
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--no-memo | --counts | --check]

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
    let p10 = zp::cat_path(a0, &i.k[1]);
    let s8 = {
      let mut acc13 = zp::Acc::new();
      for (h11, t12) in zp::groups(&s9) {
        rt.tick();
        let mut k15 = rt.key(0x93761182abb40fa0);
        k15.byte(h11);
        k15.space(rt, &t12);
        k15.path(&p10);
        let r14 = match rt.look(&k15) {
          Some(v) => v,
          None => {
            let s16 = r1(rt, i, &p10, &t12);
            let v = s16;
            rt.keep(k15, &v);
            v
          }
        };
        acc13.add(r14);
      }
      acc13.done()
    };
    let s18 = zp::raf(b0, &i.l[1]);
    let s17 = {
      let mut acc21 = zp::Acc::new();
      for (h19, t20) in zp::groups(&s18) {
        rt.tick();
        let mut k23 = rt.key(0x516fd661f4c3d2dd);
        k23.byte(h19);
        k23.space(rt, &t20);
        k23.path(a0);
        let r22 = match rt.look(&k23) {
          Some(v) => v,
          None => {
            let hp24 = [h19];
            let p25 = zp::cat_path(a0, &hp24);
            let s26 = r0(rt, i, &p25, &t20);
            let v = s26;
            rt.keep(k23, &v);
            v
          }
        };
        acc21.add(r22);
      }
      acc21.done()
    };
    let s27 = zp::union(&s8, &s17);
    let res7 = s27;
    rt.leave();
    rt.keep(k6, &res7);
    res7
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k28 = rt.key(2);
    k28.path(a0);
    k28.space(rt, b0);
    if let Some(v) = rt.look(&k28) {
        return v;
    }
    rt.enter();
    let s30 = r2(rt, i, &i.k[0], a0, b0);
    let res29 = s30;
    rt.leave();
    rt.keep(k28, &res29);
    res29
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k31 = rt.key(3);
    k31.path(a0);
    k31.path(a1);
    k31.space(rt, b0);
    if let Some(v) = rt.look(&k31) {
        return v;
    }
    rt.enter();
    let s34 = zp::res(b0, &i.l[1]);
    let p35 = zp::cat_path(a0, &i.k[1]);
    let s33 = {
      let mut acc38 = zp::Acc::new();
      for (h36, t37) in zp::groups(&s34) {
        rt.tick();
        let mut k40 = rt.key(0x1b44c4abd0c95627);
        k40.byte(h36);
        k40.space(rt, &t37);
        k40.path(&p35);
        k40.path(a1);
        let r39 = match rt.look(&k40) {
          Some(v) => v,
          None => {
            let s41 = r3(rt, i, &p35, a1, &t37);
            let v = s41;
            rt.keep(k40, &v);
            v
          }
        };
        acc38.add(r39);
      }
      acc38.done()
    };
    let s43 = zp::raf(b0, &i.l[1]);
    let s42 = {
      let mut acc46 = zp::Acc::new();
      for (h44, t45) in zp::groups(&s43) {
        rt.tick();
        let mut k48 = rt.key(0x1ecf1191abf1bb2b);
        k48.byte(h44);
        k48.space(rt, &t45);
        k48.path(a0);
        k48.path(a1);
        let r47 = match rt.look(&k48) {
          Some(v) => v,
          None => {
            let hp49 = [h44];
            let p50 = zp::cat_path(a0, &hp49);
            let s51 = r2(rt, i, &p50, a1, &t45);
            let v = s51;
            rt.keep(k48, &v);
            v
          }
        };
        acc46.add(r47);
      }
      acc46.done()
    };
    let s52 = zp::union(&s33, &s42);
    let res32 = s52;
    rt.leave();
    rt.keep(k31, &res32);
    res32
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k53 = rt.key(4);
    k53.path(a0);
    k53.path(a1);
    k53.space(rt, b0);
    if let Some(v) = rt.look(&k53) {
        return v;
    }
    rt.enter();
    let s55 = r4(rt, i, &i.k[0], a0, a1, b0);
    let res54 = s55;
    rt.leave();
    rt.keep(k53, &res54);
    res54
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k56 = rt.key(5);
    k56.path(a0);
    k56.path(a1);
    k56.path(a2);
    k56.space(rt, b0);
    if let Some(v) = rt.look(&k56) {
        return v;
    }
    rt.enter();
    let s59 = zp::res(b0, &i.l[1]);
    let p60 = zp::cat_path(a0, &i.k[1]);
    let s58 = {
      let mut acc63 = zp::Acc::new();
      for (h61, t62) in zp::groups(&s59) {
        rt.tick();
        let mut k65 = rt.key(0x522c531f774ec158);
        k65.byte(h61);
        k65.space(rt, &t62);
        k65.path(&p60);
        k65.path(a1);
        k65.path(a2);
        let r64 = match rt.look(&k65) {
          Some(v) => v,
          None => {
            let s66 = r5(rt, i, &p60, a1, a2, &t62);
            let v = s66;
            rt.keep(k65, &v);
            v
          }
        };
        acc63.add(r64);
      }
      acc63.done()
    };
    let s68 = zp::raf(b0, &i.l[1]);
    let s67 = {
      let mut acc71 = zp::Acc::new();
      for (h69, t70) in zp::groups(&s68) {
        rt.tick();
        let mut k73 = rt.key(0xd2c5f94c93c38bda);
        k73.byte(h69);
        k73.space(rt, &t70);
        k73.path(a0);
        k73.path(a1);
        k73.path(a2);
        let r72 = match rt.look(&k73) {
          Some(v) => v,
          None => {
            let hp74 = [h69];
            let p75 = zp::cat_path(a0, &hp74);
            let s76 = r4(rt, i, &p75, a1, a2, &t70);
            let v = s76;
            rt.keep(k73, &v);
            v
          }
        };
        acc71.add(r72);
      }
      acc71.done()
    };
    let s77 = zp::union(&s58, &s67);
    let res57 = s77;
    rt.leave();
    rt.keep(k56, &res57);
    res57
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k78 = rt.key(6);
    k78.path(a0);
    k78.path(a1);
    k78.path(a2);
    k78.space(rt, b0);
    if let Some(v) = rt.look(&k78) {
        return v;
    }
    rt.enter();
    let s80 = r6(rt, i, &i.k[0], a1, a0, a2, b0);
    let res79 = s80;
    rt.leave();
    rt.keep(k78, &res79);
    res79
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k81 = rt.key(7);
    k81.path(a0);
    k81.path(a1);
    k81.path(a2);
    k81.path(a3);
    k81.space(rt, b0);
    if let Some(v) = rt.look(&k81) {
        return v;
    }
    rt.enter();
    let s84 = zp::res(b0, &i.l[1]);
    let p85 = zp::cat_path(a0, &i.k[1]);
    let s83 = {
      let mut acc88 = zp::Acc::new();
      for (h86, t87) in zp::groups(&s84) {
        rt.tick();
        let mut k90 = rt.key(0xa4f6cb030d954cb6);
        k90.byte(h86);
        k90.space(rt, &t87);
        k90.path(&p85);
        k90.path(a1);
        k90.path(a2);
        k90.path(a3);
        let r89 = match rt.look(&k90) {
          Some(v) => v,
          None => {
            let s91 = r7(rt, i, &p85, a1, a2, a3, &t87);
            let v = s91;
            rt.keep(k90, &v);
            v
          }
        };
        acc88.add(r89);
      }
      acc88.done()
    };
    let s93 = zp::raf(b0, &i.l[1]);
    let s92 = {
      let mut acc96 = zp::Acc::new();
      for (h94, t95) in zp::groups(&s93) {
        rt.tick();
        let mut k98 = rt.key(0x42b2d4ceafdbdd0c);
        k98.byte(h94);
        k98.space(rt, &t95);
        k98.path(a0);
        k98.path(a1);
        k98.path(a2);
        k98.path(a3);
        let r97 = match rt.look(&k98) {
          Some(v) => v,
          None => {
            let hp99 = [h94];
            let p100 = zp::cat_path(a0, &hp99);
            let s101 = r6(rt, i, &p100, a1, a2, a3, &t95);
            let v = s101;
            rt.keep(k98, &v);
            v
          }
        };
        acc96.add(r97);
      }
      acc96.done()
    };
    let s102 = zp::union(&s83, &s92);
    let res82 = s102;
    rt.leave();
    rt.keep(k81, &res82);
    res82
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k103 = rt.key(8);
    k103.path(a0);
    k103.path(a1);
    k103.path(a2);
    k103.path(a3);
    k103.space(rt, b0);
    if let Some(v) = rt.look(&k103) {
        return v;
    }
    rt.enter();
    let s105 = zp::single(a3);
    let s106 = zp::inter(&s105, &i.l[2]);
    let s107 = r8(rt, i, &s106);
    let p108 = zp::cat_path(a1, a2);
    let p109 = zp::cat_path(&p108, a0);
    let s110 = zp::single(&p109);
    let s111 = r9(rt, i, &i.k[0], &s110);
    let s112 = zp::cat(&s107, &s111);
    let s113 = zp::inter(&s105, &i.l[3]);
    let s114 = r8(rt, i, &s113);
    let s115 = r10(rt, i, &i.k[0], &s110);
    let s116 = zp::cat(&s114, &s115);
    let s117 = zp::inter(&s105, &i.l[4]);
    let s118 = r8(rt, i, &s117);
    let s119 = r11(rt, i, &i.k[0], &s110);
    let s120 = zp::cat(&s118, &s119);
    let s121 = zp::inter(&s105, &i.l[5]);
    let s122 = r8(rt, i, &s121);
    let s123 = r12(rt, i, &i.k[0], &s110);
    let s124 = zp::cat(&s122, &s123);
    let s125 = zp::union_all(&[&s112, &s116, &s120, &s124]);
    let s126 = r13(rt, i, &i.k[0], a3, &s125);
    let s127 = r14(rt, i, &i.k[0], a3, &s126);
    let res104 = s127;
    rt.leave();
    rt.keep(k103, &res104);
    res104
}

fn r8(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k128 = rt.key(9);
    k128.space(rt, b0);
    if let Some(v) = rt.look(&k128) {
        return v;
    }
    rt.enter();
    let s131 = zp::res(b0, &i.l[1]);
    let s130 = zp::tails_union(&s131);
    let s133 = zp::raf(b0, &i.l[1]);
    let s132 = {
      let mut acc136 = zp::Acc::new();
      for (h134, t135) in zp::groups(&s133) {
        rt.tick();
        let s138 = r8(rt, i, &t135);
        acc136.add(s138);
      }
      acc136.done()
    };
    let s139 = zp::union(&s130, &s132);
    let res129 = s139;
    rt.leave();
    rt.keep(k128, &res129);
    res129
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k140 = rt.key(10);
    k140.path(a0);
    k140.space(rt, b0);
    if let Some(v) = rt.look(&k140) {
        return v;
    }
    rt.enter();
    let s143 = zp::res(b0, &i.l[1]);
    let p148 = zp::cat_path(a0, &i.k[1]);
    let s142 = {
      let mut acc146 = zp::Acc::new();
      for (h144, t145) in zp::groups(&s143) {
        rt.tick();
        let s149 = r15(rt, i, &p148, &t145);
        acc146.add(s149);
      }
      acc146.done()
    };
    let s151 = zp::raf(b0, &i.l[1]);
    let s150 = {
      let mut acc154 = zp::Acc::new();
      for (h152, t153) in zp::groups(&s151) {
        rt.tick();
        let hp156 = [h152];
        let p157 = zp::cat_path(a0, &hp156);
        let s158 = r9(rt, i, &p157, &t153);
        acc154.add(s158);
      }
      acc154.done()
    };
    let s159 = zp::union(&s142, &s150);
    let res141 = s159;
    rt.leave();
    rt.keep(k140, &res141);
    res141
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k160 = rt.key(11);
    k160.path(a0);
    k160.space(rt, b0);
    if let Some(v) = rt.look(&k160) {
        return v;
    }
    rt.enter();
    let s163 = zp::res(b0, &i.l[1]);
    let p168 = zp::cat_path(a0, &i.k[1]);
    let s162 = {
      let mut acc166 = zp::Acc::new();
      for (h164, t165) in zp::groups(&s163) {
        rt.tick();
        let s169 = r16(rt, i, &p168, &t165);
        acc166.add(s169);
      }
      acc166.done()
    };
    let s171 = zp::raf(b0, &i.l[1]);
    let s170 = {
      let mut acc174 = zp::Acc::new();
      for (h172, t173) in zp::groups(&s171) {
        rt.tick();
        let hp176 = [h172];
        let p177 = zp::cat_path(a0, &hp176);
        let s178 = r10(rt, i, &p177, &t173);
        acc174.add(s178);
      }
      acc174.done()
    };
    let s179 = zp::union(&s162, &s170);
    let res161 = s179;
    rt.leave();
    rt.keep(k160, &res161);
    res161
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k180 = rt.key(12);
    k180.path(a0);
    k180.space(rt, b0);
    if let Some(v) = rt.look(&k180) {
        return v;
    }
    rt.enter();
    let s183 = zp::res(b0, &i.l[1]);
    let p188 = zp::cat_path(a0, &i.k[1]);
    let s182 = {
      let mut acc186 = zp::Acc::new();
      for (h184, t185) in zp::groups(&s183) {
        rt.tick();
        let s189 = r17(rt, i, &p188, &t185);
        acc186.add(s189);
      }
      acc186.done()
    };
    let s191 = zp::raf(b0, &i.l[1]);
    let s190 = {
      let mut acc194 = zp::Acc::new();
      for (h192, t193) in zp::groups(&s191) {
        rt.tick();
        let hp196 = [h192];
        let p197 = zp::cat_path(a0, &hp196);
        let s198 = r11(rt, i, &p197, &t193);
        acc194.add(s198);
      }
      acc194.done()
    };
    let s199 = zp::union(&s182, &s190);
    let res181 = s199;
    rt.leave();
    rt.keep(k180, &res181);
    res181
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k200 = rt.key(13);
    k200.path(a0);
    k200.space(rt, b0);
    if let Some(v) = rt.look(&k200) {
        return v;
    }
    rt.enter();
    let s203 = zp::res(b0, &i.l[1]);
    let p208 = zp::cat_path(a0, &i.k[1]);
    let s202 = {
      let mut acc206 = zp::Acc::new();
      for (h204, t205) in zp::groups(&s203) {
        rt.tick();
        let s209 = r18(rt, i, &p208, &t205);
        acc206.add(s209);
      }
      acc206.done()
    };
    let s211 = zp::raf(b0, &i.l[1]);
    let s210 = {
      let mut acc214 = zp::Acc::new();
      for (h212, t213) in zp::groups(&s211) {
        rt.tick();
        let hp216 = [h212];
        let p217 = zp::cat_path(a0, &hp216);
        let s218 = r12(rt, i, &p217, &t213);
        acc214.add(s218);
      }
      acc214.done()
    };
    let s219 = zp::union(&s202, &s210);
    let res201 = s219;
    rt.leave();
    rt.keep(k200, &res201);
    res201
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k220 = rt.key(14);
    k220.path(a0);
    k220.path(a1);
    k220.space(rt, b0);
    if let Some(v) = rt.look(&k220) {
        return v;
    }
    rt.enter();
    let s223 = zp::res(b0, &i.l[1]);
    let p228 = zp::cat_path(a0, &i.k[1]);
    let s222 = {
      let mut acc226 = zp::Acc::new();
      for (h224, t225) in zp::groups(&s223) {
        rt.tick();
        let s229 = r19(rt, i, &p228, a1, &t225);
        acc226.add(s229);
      }
      acc226.done()
    };
    let s231 = zp::raf(b0, &i.l[1]);
    let s230 = {
      let mut acc234 = zp::Acc::new();
      for (h232, t233) in zp::groups(&s231) {
        rt.tick();
        let hp236 = [h232];
        let p237 = zp::cat_path(a0, &hp236);
        let s238 = r13(rt, i, &p237, a1, &t233);
        acc234.add(s238);
      }
      acc234.done()
    };
    let s239 = zp::union(&s222, &s230);
    let res221 = s239;
    rt.leave();
    rt.keep(k220, &res221);
    res221
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k240 = rt.key(15);
    k240.path(a0);
    k240.path(a1);
    k240.space(rt, b0);
    if let Some(v) = rt.look(&k240) {
        return v;
    }
    rt.enter();
    let s243 = zp::res(b0, &i.l[1]);
    let p244 = zp::cat_path(a0, &i.k[1]);
    let s242 = {
      let mut acc247 = zp::Acc::new();
      for (h245, t246) in zp::groups(&s243) {
        rt.tick();
        let mut k249 = rt.key(0xda01319b0ce489c9);
        k249.byte(h245);
        k249.space(rt, &t246);
        k249.path(&p244);
        k249.path(a1);
        let r248 = match rt.look(&k249) {
          Some(v) => v,
          None => {
            let s250 = r20(rt, i, &p244, a1, &t246);
            let v = s250;
            rt.keep(k249, &v);
            v
          }
        };
        acc247.add(r248);
      }
      acc247.done()
    };
    let s252 = zp::raf(b0, &i.l[1]);
    let s251 = {
      let mut acc255 = zp::Acc::new();
      for (h253, t254) in zp::groups(&s252) {
        rt.tick();
        let mut k257 = rt.key(0xd3303215627b9109);
        k257.byte(h253);
        k257.space(rt, &t254);
        k257.path(a0);
        k257.path(a1);
        let r256 = match rt.look(&k257) {
          Some(v) => v,
          None => {
            let hp258 = [h253];
            let p259 = zp::cat_path(a0, &hp258);
            let s260 = r14(rt, i, &p259, a1, &t254);
            let v = s260;
            rt.keep(k257, &v);
            v
          }
        };
        acc255.add(r256);
      }
      acc255.done()
    };
    let s261 = zp::union(&s242, &s251);
    let res241 = s261;
    rt.leave();
    rt.keep(k240, &res241);
    res241
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k262 = rt.key(16);
    k262.path(a0);
    k262.space(rt, b0);
    if let Some(v) = rt.look(&k262) {
        return v;
    }
    rt.enter();
    let s264 = r21(rt, i, &i.k[0], a0, b0);
    let res263 = s264;
    rt.leave();
    rt.keep(k262, &res263);
    res263
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k265 = rt.key(17);
    k265.path(a0);
    k265.space(rt, b0);
    if let Some(v) = rt.look(&k265) {
        return v;
    }
    rt.enter();
    let s267 = r22(rt, i, &i.k[0], a0, b0);
    let res266 = s267;
    rt.leave();
    rt.keep(k265, &res266);
    res266
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k268 = rt.key(18);
    k268.path(a0);
    k268.space(rt, b0);
    if let Some(v) = rt.look(&k268) {
        return v;
    }
    rt.enter();
    let s270 = r23(rt, i, &i.k[0], a0, b0);
    let res269 = s270;
    rt.leave();
    rt.keep(k268, &res269);
    res269
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k271 = rt.key(19);
    k271.path(a0);
    k271.space(rt, b0);
    if let Some(v) = rt.look(&k271) {
        return v;
    }
    rt.enter();
    let s273 = r24(rt, i, &i.k[0], a0, b0);
    let res272 = s273;
    rt.leave();
    rt.keep(k271, &res272);
    res272
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k274 = rt.key(20);
    k274.path(a0);
    k274.path(a1);
    k274.space(rt, b0);
    if let Some(v) = rt.look(&k274) {
        return v;
    }
    rt.enter();
    let s276 = zp::wrap(&i.l[6], &i.k[2]);
    let s277 = zp::wrap(&i.l[7], &i.k[3]);
    let s278 = zp::wrap(&i.l[8], &i.k[4]);
    let s279 = zp::wrap(&i.l[7], &i.k[5]);
    let s280 = zp::wrap(&i.l[6], &i.k[6]);
    let s281 = zp::wrap(&i.l[9], &i.k[7]);
    let s282 = zp::wrap(&i.l[8], &i.k[8]);
    let s283 = zp::wrap(&i.l[9], &i.k[9]);
    let s284 = zp::union_all(&[&s276, &s277, &s278, &s279, &s280, &s281, &s282, &s283]);
    let s285 = r25(rt, i, &i.k[0], &s284);
    let s286 = zp::unwrap(&s285, a1);
    let s287 = r26(rt, i, &i.k[0], a0, &s286, b0);
    let res275 = s287;
    rt.leave();
    rt.keep(k274, &res275);
    res275
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k288 = rt.key(21);
    k288.path(a0);
    k288.path(a1);
    k288.space(rt, b0);
    if let Some(v) = rt.look(&k288) {
        return v;
    }
    rt.enter();
    let s290 = zp::wrap(&i.l[6], &i.k[2]);
    let s291 = zp::wrap(&i.l[7], &i.k[3]);
    let s292 = zp::wrap(&i.l[8], &i.k[4]);
    let s293 = zp::wrap(&i.l[7], &i.k[5]);
    let s294 = zp::wrap(&i.l[6], &i.k[6]);
    let s295 = zp::wrap(&i.l[9], &i.k[7]);
    let s296 = zp::wrap(&i.l[8], &i.k[8]);
    let s297 = zp::wrap(&i.l[9], &i.k[9]);
    let s298 = zp::union_all(&[&s290, &s291, &s292, &s293, &s294, &s295, &s296, &s297]);
    let s299 = r25(rt, i, &i.k[0], &s298);
    let p300 = zp::cat_path(a1, a0);
    let p301 = zp::cat_path(&p300, a1);
    let s302 = zp::unwrap(&s299, &p301);
    let s303 = r27(rt, i, &i.k[0], &s302, b0);
    let res289 = s303;
    rt.leave();
    rt.keep(k288, &res289);
    res289
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k304 = rt.key(22);
    k304.path(a0);
    k304.path(a1);
    k304.space(rt, b0);
    if let Some(v) = rt.look(&k304) {
        return v;
    }
    rt.enter();
    let s307 = zp::res(b0, &i.l[1]);
    let p312 = zp::cat_path(a0, &i.k[1]);
    let s306 = {
      let mut acc310 = zp::Acc::new();
      for (h308, t309) in zp::groups(&s307) {
        rt.tick();
        let s313 = r28(rt, i, &p312, a1, &t309);
        acc310.add(s313);
      }
      acc310.done()
    };
    let s315 = zp::raf(b0, &i.l[1]);
    let s314 = {
      let mut acc318 = zp::Acc::new();
      for (h316, t317) in zp::groups(&s315) {
        rt.tick();
        let hp320 = [h316];
        let p321 = zp::cat_path(a0, &hp320);
        let s322 = r21(rt, i, &p321, a1, &t317);
        acc318.add(s322);
      }
      acc318.done()
    };
    let s323 = zp::union(&s306, &s314);
    let res305 = s323;
    rt.leave();
    rt.keep(k304, &res305);
    res305
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k324 = rt.key(23);
    k324.path(a0);
    k324.path(a1);
    k324.space(rt, b0);
    if let Some(v) = rt.look(&k324) {
        return v;
    }
    rt.enter();
    let s327 = zp::res(b0, &i.l[1]);
    let p332 = zp::cat_path(a0, &i.k[1]);
    let s326 = {
      let mut acc330 = zp::Acc::new();
      for (h328, t329) in zp::groups(&s327) {
        rt.tick();
        let s333 = r29(rt, i, &p332, a1, &t329);
        acc330.add(s333);
      }
      acc330.done()
    };
    let s335 = zp::raf(b0, &i.l[1]);
    let s334 = {
      let mut acc338 = zp::Acc::new();
      for (h336, t337) in zp::groups(&s335) {
        rt.tick();
        let hp340 = [h336];
        let p341 = zp::cat_path(a0, &hp340);
        let s342 = r22(rt, i, &p341, a1, &t337);
        acc338.add(s342);
      }
      acc338.done()
    };
    let s343 = zp::union(&s326, &s334);
    let res325 = s343;
    rt.leave();
    rt.keep(k324, &res325);
    res325
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k344 = rt.key(24);
    k344.path(a0);
    k344.path(a1);
    k344.space(rt, b0);
    if let Some(v) = rt.look(&k344) {
        return v;
    }
    rt.enter();
    let s347 = zp::res(b0, &i.l[1]);
    let p352 = zp::cat_path(a0, &i.k[1]);
    let s346 = {
      let mut acc350 = zp::Acc::new();
      for (h348, t349) in zp::groups(&s347) {
        rt.tick();
        let s353 = r30(rt, i, &p352, a1, &t349);
        acc350.add(s353);
      }
      acc350.done()
    };
    let s355 = zp::raf(b0, &i.l[1]);
    let s354 = {
      let mut acc358 = zp::Acc::new();
      for (h356, t357) in zp::groups(&s355) {
        rt.tick();
        let hp360 = [h356];
        let p361 = zp::cat_path(a0, &hp360);
        let s362 = r23(rt, i, &p361, a1, &t357);
        acc358.add(s362);
      }
      acc358.done()
    };
    let s363 = zp::union(&s346, &s354);
    let res345 = s363;
    rt.leave();
    rt.keep(k344, &res345);
    res345
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k364 = rt.key(25);
    k364.path(a0);
    k364.path(a1);
    k364.space(rt, b0);
    if let Some(v) = rt.look(&k364) {
        return v;
    }
    rt.enter();
    let s367 = zp::res(b0, &i.l[1]);
    let p372 = zp::cat_path(a0, &i.k[1]);
    let s366 = {
      let mut acc370 = zp::Acc::new();
      for (h368, t369) in zp::groups(&s367) {
        rt.tick();
        let s373 = r31(rt, i, &p372, a1, &t369);
        acc370.add(s373);
      }
      acc370.done()
    };
    let s375 = zp::raf(b0, &i.l[1]);
    let s374 = {
      let mut acc378 = zp::Acc::new();
      for (h376, t377) in zp::groups(&s375) {
        rt.tick();
        let hp380 = [h376];
        let p381 = zp::cat_path(a0, &hp380);
        let s382 = r24(rt, i, &p381, a1, &t377);
        acc378.add(s382);
      }
      acc378.done()
    };
    let s383 = zp::union(&s366, &s374);
    let res365 = s383;
    rt.leave();
    rt.keep(k364, &res365);
    res365
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k384 = rt.key(26);
    k384.path(a0);
    k384.space(rt, b0);
    if let Some(v) = rt.look(&k384) {
        return v;
    }
    rt.enter();
    let s387 = zp::res(b0, &i.l[1]);
    let p392 = zp::cat_path(a0, &i.k[1]);
    let s386 = {
      let mut acc390 = zp::Acc::new();
      for (h388, t389) in zp::groups(&s387) {
        rt.tick();
        let s393 = r32(rt, i, &p392, &t389);
        acc390.add(s393);
      }
      acc390.done()
    };
    let s395 = zp::raf(b0, &i.l[1]);
    let s394 = {
      let mut acc398 = zp::Acc::new();
      for (h396, t397) in zp::groups(&s395) {
        rt.tick();
        let hp400 = [h396];
        let p401 = zp::cat_path(a0, &hp400);
        let s402 = r25(rt, i, &p401, &t397);
        acc398.add(s402);
      }
      acc398.done()
    };
    let s403 = zp::union(&s386, &s394);
    let res385 = s403;
    rt.leave();
    rt.keep(k384, &res385);
    res385
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k404 = rt.key(27);
    k404.path(a0);
    k404.path(a1);
    k404.space(rt, b0);
    k404.space(rt, b1);
    if let Some(v) = rt.look(&k404) {
        return v;
    }
    rt.enter();
    let s407 = zp::res(b0, &i.l[1]);
    let p412 = zp::cat_path(a0, &i.k[1]);
    let s406 = {
      let mut acc410 = zp::Acc::new();
      for (h408, t409) in zp::groups(&s407) {
        rt.tick();
        let s413 = r33(rt, i, &p412, a1, &t409, b1);
        acc410.add(s413);
      }
      acc410.done()
    };
    let s415 = zp::raf(b0, &i.l[1]);
    let s414 = {
      let mut acc418 = zp::Acc::new();
      for (h416, t417) in zp::groups(&s415) {
        rt.tick();
        let hp420 = [h416];
        let p421 = zp::cat_path(a0, &hp420);
        let s422 = r26(rt, i, &p421, a1, &t417, b1);
        acc418.add(s422);
      }
      acc418.done()
    };
    let s423 = zp::union(&s406, &s414);
    let res405 = s423;
    rt.leave();
    rt.keep(k404, &res405);
    res405
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k424 = rt.key(28);
    k424.path(a0);
    k424.space(rt, b0);
    k424.space(rt, b1);
    if let Some(v) = rt.look(&k424) {
        return v;
    }
    rt.enter();
    let s427 = zp::res(b0, &i.l[1]);
    let p428 = zp::cat_path(a0, &i.k[1]);
    let hs434 = rt.token(b1);
    let s426 = {
      let mut acc431 = zp::Acc::new();
      for (h429, t430) in zp::groups(&s427) {
        rt.tick();
        let mut k433 = rt.key(0xe72ba6e9145b48ba);
        k433.byte(h429);
        k433.space(rt, &t430);
        k433.path(&p428);
        k433.hash(hs434);
        let r432 = match rt.look(&k433) {
          Some(v) => v,
          None => {
            let s435 = r34(rt, i, &p428, &t430, b1);
            let v = s435;
            rt.keep(k433, &v);
            v
          }
        };
        acc431.add(r432);
      }
      acc431.done()
    };
    let s437 = zp::raf(b0, &i.l[1]);
    let s436 = {
      let mut acc440 = zp::Acc::new();
      for (h438, t439) in zp::groups(&s437) {
        rt.tick();
        let mut k442 = rt.key(0x3ac0fed706eab4ca);
        k442.byte(h438);
        k442.space(rt, &t439);
        k442.path(a0);
        k442.hash(hs434);
        let r441 = match rt.look(&k442) {
          Some(v) => v,
          None => {
            let hp443 = [h438];
            let p444 = zp::cat_path(a0, &hp443);
            let s445 = r27(rt, i, &p444, &t439, b1);
            let v = s445;
            rt.keep(k442, &v);
            v
          }
        };
        acc440.add(r441);
      }
      acc440.done()
    };
    let s446 = zp::union(&s426, &s436);
    let res425 = s446;
    rt.leave();
    rt.keep(k424, &res425);
    res425
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k447 = rt.key(29);
    k447.path(a0);
    k447.path(a1);
    k447.space(rt, b0);
    if let Some(v) = rt.look(&k447) {
        return v;
    }
    rt.enter();
    let s449 = r35(rt, i, &i.k[0], a1, a0, b0);
    let res448 = s449;
    rt.leave();
    rt.keep(k447, &res448);
    res448
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k450 = rt.key(30);
    k450.path(a0);
    k450.path(a1);
    k450.space(rt, b0);
    if let Some(v) = rt.look(&k450) {
        return v;
    }
    rt.enter();
    let s452 = r36(rt, i, &i.k[0], a1, a0, b0);
    let res451 = s452;
    rt.leave();
    rt.keep(k450, &res451);
    res451
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k453 = rt.key(31);
    k453.path(a0);
    k453.path(a1);
    k453.space(rt, b0);
    if let Some(v) = rt.look(&k453) {
        return v;
    }
    rt.enter();
    let s455 = r37(rt, i, &i.k[0], a1, a0, b0);
    let res454 = s455;
    rt.leave();
    rt.keep(k453, &res454);
    res454
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k456 = rt.key(32);
    k456.path(a0);
    k456.path(a1);
    k456.space(rt, b0);
    if let Some(v) = rt.look(&k456) {
        return v;
    }
    rt.enter();
    let s458 = r38(rt, i, &i.k[0], a0, a1, b0);
    let res457 = s458;
    rt.leave();
    rt.keep(k456, &res457);
    res457
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k459 = rt.key(33);
    k459.path(a0);
    k459.space(rt, b0);
    if let Some(v) = rt.look(&k459) {
        return v;
    }
    rt.enter();
    let s461 = r39(rt, i, &i.k[0], a0, b0);
    let res460 = s461;
    rt.leave();
    rt.keep(k459, &res460);
    res460
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let s464 = zp::unwrap(b0, a1);
    let s465 = zp::wrap(&s464, a0);
    let s466 = zp::cat(&s465, b1);
    let res463 = s466;
    res463
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k467 = rt.key(34);
    k467.path(a0);
    k467.space(rt, b0);
    k467.space(rt, b1);
    if let Some(v) = rt.look(&k467) {
        return v;
    }
    rt.enter();
    let s469 = zp::single(a0);
    let s470 = zp::inter(&s469, &i.l[2]);
    let s471 = zp::unwrap(b1, &i.k[10]);
    let s472 = zp::unwrap(b1, &i.k[11]);
    let s473 = zp::cat(&s471, &s472);
    let s474 = zp::unwrap(b1, &i.k[12]);
    let s475 = zp::cat(&s473, &s474);
    let s476 = zp::cat(&s470, &s475);
    let s477 = zp::inter(&s469, &i.l[3]);
    let s478 = zp::unwrap(b1, &i.k[13]);
    let s479 = zp::cat(&s478, &s472);
    let s480 = zp::cat(&s479, &s474);
    let s481 = zp::cat(&s477, &s480);
    let s482 = zp::inter(&s469, &i.l[4]);
    let s483 = zp::cat(&s478, &s471);
    let s484 = zp::cat(&s483, &s474);
    let s485 = zp::cat(&s482, &s484);
    let s486 = zp::inter(&s469, &i.l[5]);
    let s487 = zp::cat(&s483, &s472);
    let s488 = zp::cat(&s486, &s487);
    let s489 = zp::union_all(&[&s476, &s481, &s485, &s488]);
    let res468 = s489;
    rt.leave();
    rt.keep(k467, &res468);
    res468
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k490 = rt.key(35);
    k490.path(a0);
    k490.path(a1);
    k490.path(a2);
    k490.space(rt, b0);
    if let Some(v) = rt.look(&k490) {
        return v;
    }
    rt.enter();
    let s493 = zp::res(b0, &i.l[1]);
    let p498 = zp::cat_path(a0, &i.k[1]);
    let s492 = {
      let mut acc496 = zp::Acc::new();
      for (h494, t495) in zp::groups(&s493) {
        rt.tick();
        let s499 = r40(rt, i, &p498, a1, a2, &t495);
        acc496.add(s499);
      }
      acc496.done()
    };
    let s501 = zp::raf(b0, &i.l[1]);
    let s500 = {
      let mut acc504 = zp::Acc::new();
      for (h502, t503) in zp::groups(&s501) {
        rt.tick();
        let hp506 = [h502];
        let p507 = zp::cat_path(a0, &hp506);
        let s508 = r35(rt, i, &p507, a1, a2, &t503);
        acc504.add(s508);
      }
      acc504.done()
    };
    let s509 = zp::union(&s492, &s500);
    let res491 = s509;
    rt.leave();
    rt.keep(k490, &res491);
    res491
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k510 = rt.key(36);
    k510.path(a0);
    k510.path(a1);
    k510.path(a2);
    k510.space(rt, b0);
    if let Some(v) = rt.look(&k510) {
        return v;
    }
    rt.enter();
    let s513 = zp::res(b0, &i.l[1]);
    let p518 = zp::cat_path(a0, &i.k[1]);
    let s512 = {
      let mut acc516 = zp::Acc::new();
      for (h514, t515) in zp::groups(&s513) {
        rt.tick();
        let s519 = r41(rt, i, &p518, a1, a2, &t515);
        acc516.add(s519);
      }
      acc516.done()
    };
    let s521 = zp::raf(b0, &i.l[1]);
    let s520 = {
      let mut acc524 = zp::Acc::new();
      for (h522, t523) in zp::groups(&s521) {
        rt.tick();
        let hp526 = [h522];
        let p527 = zp::cat_path(a0, &hp526);
        let s528 = r36(rt, i, &p527, a1, a2, &t523);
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

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k530 = rt.key(37);
    k530.path(a0);
    k530.path(a1);
    k530.path(a2);
    k530.space(rt, b0);
    if let Some(v) = rt.look(&k530) {
        return v;
    }
    rt.enter();
    let s533 = zp::res(b0, &i.l[1]);
    let p538 = zp::cat_path(a0, &i.k[1]);
    let s532 = {
      let mut acc536 = zp::Acc::new();
      for (h534, t535) in zp::groups(&s533) {
        rt.tick();
        let s539 = r42(rt, i, &p538, a1, a2, &t535);
        acc536.add(s539);
      }
      acc536.done()
    };
    let s541 = zp::raf(b0, &i.l[1]);
    let s540 = {
      let mut acc544 = zp::Acc::new();
      for (h542, t543) in zp::groups(&s541) {
        rt.tick();
        let hp546 = [h542];
        let p547 = zp::cat_path(a0, &hp546);
        let s548 = r37(rt, i, &p547, a1, a2, &t543);
        acc544.add(s548);
      }
      acc544.done()
    };
    let s549 = zp::union(&s532, &s540);
    let res531 = s549;
    rt.leave();
    rt.keep(k530, &res531);
    res531
}

fn r38(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k550 = rt.key(38);
    k550.path(a0);
    k550.path(a1);
    k550.path(a2);
    k550.space(rt, b0);
    if let Some(v) = rt.look(&k550) {
        return v;
    }
    rt.enter();
    let s553 = zp::res(b0, &i.l[1]);
    let p558 = zp::cat_path(a0, &i.k[1]);
    let s552 = {
      let mut acc556 = zp::Acc::new();
      for (h554, t555) in zp::groups(&s553) {
        rt.tick();
        let s559 = r43(rt, i, &p558, a1, a2, &t555);
        acc556.add(s559);
      }
      acc556.done()
    };
    let s561 = zp::raf(b0, &i.l[1]);
    let s560 = {
      let mut acc564 = zp::Acc::new();
      for (h562, t563) in zp::groups(&s561) {
        rt.tick();
        let hp566 = [h562];
        let p567 = zp::cat_path(a0, &hp566);
        let s568 = r38(rt, i, &p567, a1, a2, &t563);
        acc564.add(s568);
      }
      acc564.done()
    };
    let s569 = zp::union(&s552, &s560);
    let res551 = s569;
    rt.leave();
    rt.keep(k550, &res551);
    res551
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k570 = rt.key(39);
    k570.path(a0);
    k570.path(a1);
    k570.space(rt, b0);
    if let Some(v) = rt.look(&k570) {
        return v;
    }
    rt.enter();
    let s573 = zp::res(b0, &i.l[1]);
    let p578 = zp::cat_path(a0, &i.k[1]);
    let s572 = {
      let mut acc576 = zp::Acc::new();
      for (h574, t575) in zp::groups(&s573) {
        rt.tick();
        let s579 = r44(rt, i, &p578, a1, &t575);
        acc576.add(s579);
      }
      acc576.done()
    };
    let s581 = zp::raf(b0, &i.l[1]);
    let s580 = {
      let mut acc584 = zp::Acc::new();
      for (h582, t583) in zp::groups(&s581) {
        rt.tick();
        let hp586 = [h582];
        let p587 = zp::cat_path(a0, &hp586);
        let s588 = r39(rt, i, &p587, a1, &t583);
        acc584.add(s588);
      }
      acc584.done()
    };
    let s589 = zp::union(&s572, &s580);
    let res571 = s589;
    rt.leave();
    rt.keep(k570, &res571);
    res571
}

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k590 = rt.key(40);
    k590.path(a0);
    k590.path(a1);
    k590.path(a2);
    k590.space(rt, b0);
    if let Some(v) = rt.look(&k590) {
        return v;
    }
    rt.enter();
    let s592 = zp::single(a1);
    let s593 = zp::wrap(&s592, &i.k[10]);
    let s594 = zp::single(a2);
    let s595 = zp::wrap(&s594, &i.k[11]);
    let s596 = zp::single(a0);
    let s597 = zp::wrap(&s596, &i.k[12]);
    let s598 = zp::union_all(&[&i.l[10], &s593, &s595, &s597]);
    let res591 = s598;
    rt.leave();
    rt.keep(k590, &res591);
    res591
}

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k599 = rt.key(41);
    k599.path(a0);
    k599.path(a1);
    k599.path(a2);
    k599.space(rt, b0);
    if let Some(v) = rt.look(&k599) {
        return v;
    }
    rt.enter();
    let s601 = zp::single(a1);
    let s602 = zp::wrap(&s601, &i.k[13]);
    let s603 = zp::single(a2);
    let s604 = zp::wrap(&s603, &i.k[11]);
    let s605 = zp::single(a0);
    let s606 = zp::wrap(&s605, &i.k[12]);
    let s607 = zp::union_all(&[&i.l[11], &s602, &s604, &s606]);
    let res600 = s607;
    rt.leave();
    rt.keep(k599, &res600);
    res600
}

fn r42(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k608 = rt.key(42);
    k608.path(a0);
    k608.path(a1);
    k608.path(a2);
    k608.space(rt, b0);
    if let Some(v) = rt.look(&k608) {
        return v;
    }
    rt.enter();
    let s610 = zp::single(a1);
    let s611 = zp::wrap(&s610, &i.k[13]);
    let s612 = zp::single(a2);
    let s613 = zp::wrap(&s612, &i.k[10]);
    let s614 = zp::single(a0);
    let s615 = zp::wrap(&s614, &i.k[12]);
    let s616 = zp::union_all(&[&i.l[12], &s611, &s613, &s615]);
    let res609 = s616;
    rt.leave();
    rt.keep(k608, &res609);
    res609
}

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k617 = rt.key(43);
    k617.path(a0);
    k617.path(a1);
    k617.path(a2);
    k617.space(rt, b0);
    if let Some(v) = rt.look(&k617) {
        return v;
    }
    rt.enter();
    let s619 = zp::single(a2);
    let s620 = zp::wrap(&s619, &i.k[13]);
    let s621 = zp::single(a1);
    let s622 = zp::wrap(&s621, &i.k[10]);
    let s623 = zp::single(a0);
    let s624 = zp::wrap(&s623, &i.k[11]);
    let s625 = zp::union_all(&[&i.l[13], &s620, &s622, &s624]);
    let res618 = s625;
    rt.leave();
    rt.keep(k617, &res618);
    res618
}

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k626 = rt.key(44);
    k626.path(a0);
    k626.path(a1);
    k626.space(rt, b0);
    if let Some(v) = rt.look(&k626) {
        return v;
    }
    rt.enter();
    let s628 = r45(rt, i, &i.k[0], b0);
    let s629 = zp::raf(&i.l[14], &s628);
    let s630 = zp::union(&s629, b0);
    let p631 = zp::cat_path(a1, a0);
    let s632 = zp::wrap(&s630, &p631);
    let res627 = s632;
    rt.leave();
    rt.keep(k626, &res627);
    res627
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k633 = rt.key(45);
    k633.path(a0);
    k633.space(rt, b0);
    if let Some(v) = rt.look(&k633) {
        return v;
    }
    rt.enter();
    let s636 = zp::res(b0, &i.l[1]);
    let p641 = zp::cat_path(a0, &i.k[1]);
    let s635 = {
      let mut acc639 = zp::Acc::new();
      for (h637, t638) in zp::groups(&s636) {
        rt.tick();
        let s642 = r46(rt, i, &p641, &t638);
        acc639.add(s642);
      }
      acc639.done()
    };
    let s644 = zp::raf(b0, &i.l[1]);
    let s643 = {
      let mut acc647 = zp::Acc::new();
      for (h645, t646) in zp::groups(&s644) {
        rt.tick();
        let hp649 = [h645];
        let p650 = zp::cat_path(a0, &hp649);
        let s651 = r45(rt, i, &p650, &t646);
        acc647.add(s651);
      }
      acc647.done()
    };
    let s652 = zp::union(&s635, &s643);
    let res634 = s652;
    rt.leave();
    rt.keep(k633, &res634);
    res634
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s655 = zp::single(a0);
    let res654 = s655;
    res654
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
  zp::Program { key: "1b7f5dd4a2eb9a37e92e", run: p0::run, consts: 14, lits: 15, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
