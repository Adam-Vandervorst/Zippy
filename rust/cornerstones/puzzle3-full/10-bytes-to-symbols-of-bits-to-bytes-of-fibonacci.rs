// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 52f1c60494ff542d05ee
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00"
//   K[2] = "01"
//   K[3] = "00.01.01.01.00.01.01"
//   K[4] = "00.01.01.01.00.00.01.01"
//   K[5] = "01.00.00.01.01.01.01"
//   K[6] = "01.00.00.01.01.00.01.01"
//   K[7] = "01.00.01.01.00.01.01"
//   K[8] = "01.00.01.01.01.01"
//   K[9] = "01.01.01.00.00.01.01"
//   K[10] = "01.01.01.00.01.01"
//   K[11] = "01.00.00.01.01"
//   K[12] = "01.00.01.01"
//   K[13] = "01.01"
//   K[14] = "00.01.01"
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
//   L[11] = a literal, 1 paths
//   L[12] = a literal, 1 paths
//   L[13] = a literal, 1 paths
//   L[14] = a literal, 1 paths
//   L[15] = a literal, 4 paths
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--no-memo | --counts | --check]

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
        let mut k15 = rt.key(0x8f47f073f209748b);
        k15.byte(h11);
        k15.space(rt, &t12);
        k15.path(&p10);
        let r14 = match rt.look(&k15) {
          Some(v) => v,
          None => {
            let s16 = r0(rt, i, &p10, &t12);
            let v = s16;
            rt.keep(k15, &v);
            v
          }
        };
        acc13.add(r14);
      }
      acc13.done()
    };
    let s18 = zp::res(b0, &i.l[2]);
    let p19 = zp::cat_path(a0, &i.k[2]);
    let s17 = {
      let mut acc22 = zp::Acc::new();
      for (h20, t21) in zp::groups(&s18) {
        rt.tick();
        let mut k24 = rt.key(0x2ba7f3fc0ffbc8df);
        k24.byte(h20);
        k24.space(rt, &t21);
        k24.path(&p19);
        let r23 = match rt.look(&k24) {
          Some(v) => v,
          None => {
            let s25 = r1(rt, i, &p19, &t21);
            let v = s25;
            rt.keep(k24, &v);
            v
          }
        };
        acc22.add(r23);
      }
      acc22.done()
    };
    let s26 = zp::union(&s8, &s17);
    let res7 = s26;
    rt.leave();
    rt.keep(k6, &res7);
    res7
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
    let p31 = zp::cat_path(a0, &i.k[1]);
    let s29 = {
      let mut acc34 = zp::Acc::new();
      for (h32, t33) in zp::groups(&s30) {
        rt.tick();
        let mut k36 = rt.key(0xf981c95f0975a7bf);
        k36.byte(h32);
        k36.space(rt, &t33);
        k36.path(&p31);
        let r35 = match rt.look(&k36) {
          Some(v) => v,
          None => {
            let s37 = r0(rt, i, &p31, &t33);
            let v = s37;
            rt.keep(k36, &v);
            v
          }
        };
        acc34.add(r35);
      }
      acc34.done()
    };
    let s39 = zp::res(b0, &i.l[2]);
    let p40 = zp::cat_path(a0, &i.k[2]);
    let s38 = {
      let mut acc43 = zp::Acc::new();
      for (h41, t42) in zp::groups(&s39) {
        rt.tick();
        let mut k45 = rt.key(0x2b051b5f3fcfe907);
        k45.byte(h41);
        k45.space(rt, &t42);
        k45.path(&p40);
        let r44 = match rt.look(&k45) {
          Some(v) => v,
          None => {
            let s46 = r2(rt, i, &p40, &t42);
            let v = s46;
            rt.keep(k45, &v);
            v
          }
        };
        acc43.add(r44);
      }
      acc43.done()
    };
    let s47 = zp::union(&s29, &s38);
    let res28 = s47;
    rt.leave();
    rt.keep(k27, &res28);
    res28
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k48 = rt.key(3);
    k48.path(a0);
    k48.space(rt, b0);
    if let Some(v) = rt.look(&k48) {
        return v;
    }
    rt.enter();
    let s50 = r3(rt, i, &i.k[0], a0, b0);
    let res49 = s50;
    rt.leave();
    rt.keep(k48, &res49);
    res49
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k51 = rt.key(4);
    k51.path(a0);
    k51.path(a1);
    k51.space(rt, b0);
    if let Some(v) = rt.look(&k51) {
        return v;
    }
    rt.enter();
    let s54 = zp::res(b0, &i.l[1]);
    let p55 = zp::cat_path(a0, &i.k[1]);
    let s53 = {
      let mut acc58 = zp::Acc::new();
      for (h56, t57) in zp::groups(&s54) {
        rt.tick();
        let mut k60 = rt.key(0x3d0ff48e4e7c4904);
        k60.byte(h56);
        k60.space(rt, &t57);
        k60.path(&p55);
        k60.path(a1);
        let r59 = match rt.look(&k60) {
          Some(v) => v,
          None => {
            let s61 = r3(rt, i, &p55, a1, &t57);
            let v = s61;
            rt.keep(k60, &v);
            v
          }
        };
        acc58.add(r59);
      }
      acc58.done()
    };
    let s63 = zp::res(b0, &i.l[2]);
    let p64 = zp::cat_path(a0, &i.k[2]);
    let s62 = {
      let mut acc67 = zp::Acc::new();
      for (h65, t66) in zp::groups(&s63) {
        rt.tick();
        let mut k69 = rt.key(0xa978bfde5aef9d4a);
        k69.byte(h65);
        k69.space(rt, &t66);
        k69.path(&p64);
        k69.path(a1);
        let r68 = match rt.look(&k69) {
          Some(v) => v,
          None => {
            let s70 = r4(rt, i, &p64, a1, &t66);
            let v = s70;
            rt.keep(k69, &v);
            v
          }
        };
        acc67.add(r68);
      }
      acc67.done()
    };
    let s71 = zp::union(&s53, &s62);
    let res52 = s71;
    rt.leave();
    rt.keep(k51, &res52);
    res52
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k72 = rt.key(5);
    k72.path(a0);
    k72.path(a1);
    k72.space(rt, b0);
    if let Some(v) = rt.look(&k72) {
        return v;
    }
    rt.enter();
    let s75 = zp::res(b0, &i.l[1]);
    let p76 = zp::cat_path(a0, &i.k[1]);
    let s74 = {
      let mut acc79 = zp::Acc::new();
      for (h77, t78) in zp::groups(&s75) {
        rt.tick();
        let mut k81 = rt.key(0xdaee0645fad7432a);
        k81.byte(h77);
        k81.space(rt, &t78);
        k81.path(&p76);
        k81.path(a1);
        let r80 = match rt.look(&k81) {
          Some(v) => v,
          None => {
            let s82 = r3(rt, i, &p76, a1, &t78);
            let v = s82;
            rt.keep(k81, &v);
            v
          }
        };
        acc79.add(r80);
      }
      acc79.done()
    };
    let s84 = zp::res(b0, &i.l[2]);
    let p85 = zp::cat_path(a0, &i.k[2]);
    let s83 = {
      let mut acc88 = zp::Acc::new();
      for (h86, t87) in zp::groups(&s84) {
        rt.tick();
        let mut k90 = rt.key(0x88ccd2dfb2b68e72);
        k90.byte(h86);
        k90.space(rt, &t87);
        k90.path(&p85);
        k90.path(a1);
        let r89 = match rt.look(&k90) {
          Some(v) => v,
          None => {
            let s91 = r5(rt, i, &p85, a1, &t87);
            let v = s91;
            rt.keep(k90, &v);
            v
          }
        };
        acc88.add(r89);
      }
      acc88.done()
    };
    let s92 = zp::union(&s74, &s83);
    let res73 = s92;
    rt.leave();
    rt.keep(k72, &res73);
    res73
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k93 = rt.key(6);
    k93.path(a0);
    k93.path(a1);
    k93.space(rt, b0);
    if let Some(v) = rt.look(&k93) {
        return v;
    }
    rt.enter();
    let s95 = r6(rt, i, &i.k[0], a0, a1, b0);
    let res94 = s95;
    rt.leave();
    rt.keep(k93, &res94);
    res94
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k96 = rt.key(7);
    k96.path(a0);
    k96.path(a1);
    k96.path(a2);
    k96.space(rt, b0);
    if let Some(v) = rt.look(&k96) {
        return v;
    }
    rt.enter();
    let s99 = zp::res(b0, &i.l[1]);
    let p100 = zp::cat_path(a0, &i.k[1]);
    let s98 = {
      let mut acc103 = zp::Acc::new();
      for (h101, t102) in zp::groups(&s99) {
        rt.tick();
        let mut k105 = rt.key(0x20876c0480c9f60e);
        k105.byte(h101);
        k105.space(rt, &t102);
        k105.path(&p100);
        k105.path(a1);
        k105.path(a2);
        let r104 = match rt.look(&k105) {
          Some(v) => v,
          None => {
            let s106 = r6(rt, i, &p100, a1, a2, &t102);
            let v = s106;
            rt.keep(k105, &v);
            v
          }
        };
        acc103.add(r104);
      }
      acc103.done()
    };
    let s108 = zp::res(b0, &i.l[2]);
    let p109 = zp::cat_path(a0, &i.k[2]);
    let s107 = {
      let mut acc112 = zp::Acc::new();
      for (h110, t111) in zp::groups(&s108) {
        rt.tick();
        let mut k114 = rt.key(0x4c2ca60c2330fd84);
        k114.byte(h110);
        k114.space(rt, &t111);
        k114.path(&p109);
        k114.path(a1);
        k114.path(a2);
        let r113 = match rt.look(&k114) {
          Some(v) => v,
          None => {
            let s115 = r7(rt, i, &p109, a1, a2, &t111);
            let v = s115;
            rt.keep(k114, &v);
            v
          }
        };
        acc112.add(r113);
      }
      acc112.done()
    };
    let s116 = zp::union(&s98, &s107);
    let res97 = s116;
    rt.leave();
    rt.keep(k96, &res97);
    res97
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k117 = rt.key(8);
    k117.path(a0);
    k117.path(a1);
    k117.path(a2);
    k117.space(rt, b0);
    if let Some(v) = rt.look(&k117) {
        return v;
    }
    rt.enter();
    let s120 = zp::res(b0, &i.l[1]);
    let p121 = zp::cat_path(a0, &i.k[1]);
    let s119 = {
      let mut acc124 = zp::Acc::new();
      for (h122, t123) in zp::groups(&s120) {
        rt.tick();
        let mut k126 = rt.key(0xd216f09526e32264);
        k126.byte(h122);
        k126.space(rt, &t123);
        k126.path(&p121);
        k126.path(a1);
        k126.path(a2);
        let r125 = match rt.look(&k126) {
          Some(v) => v,
          None => {
            let s127 = r6(rt, i, &p121, a1, a2, &t123);
            let v = s127;
            rt.keep(k126, &v);
            v
          }
        };
        acc124.add(r125);
      }
      acc124.done()
    };
    let s129 = zp::res(b0, &i.l[2]);
    let p130 = zp::cat_path(a0, &i.k[2]);
    let s128 = {
      let mut acc133 = zp::Acc::new();
      for (h131, t132) in zp::groups(&s129) {
        rt.tick();
        let mut k135 = rt.key(0xe17a8d9e6bb705ac);
        k135.byte(h131);
        k135.space(rt, &t132);
        k135.path(&p130);
        k135.path(a1);
        k135.path(a2);
        let r134 = match rt.look(&k135) {
          Some(v) => v,
          None => {
            let s136 = r8(rt, i, &p130, a1, a2, &t132);
            let v = s136;
            rt.keep(k135, &v);
            v
          }
        };
        acc133.add(r134);
      }
      acc133.done()
    };
    let s137 = zp::union(&s119, &s128);
    let res118 = s137;
    rt.leave();
    rt.keep(k117, &res118);
    res118
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k138 = rt.key(9);
    k138.path(a0);
    k138.path(a1);
    k138.path(a2);
    k138.space(rt, b0);
    if let Some(v) = rt.look(&k138) {
        return v;
    }
    rt.enter();
    let s140 = r9(rt, i, &i.k[0], a1, a0, a2, b0);
    let res139 = s140;
    rt.leave();
    rt.keep(k138, &res139);
    res139
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k141 = rt.key(10);
    k141.path(a0);
    k141.path(a1);
    k141.path(a2);
    k141.path(a3);
    k141.space(rt, b0);
    if let Some(v) = rt.look(&k141) {
        return v;
    }
    rt.enter();
    let s144 = zp::res(b0, &i.l[1]);
    let p145 = zp::cat_path(a0, &i.k[1]);
    let s143 = {
      let mut acc148 = zp::Acc::new();
      for (h146, t147) in zp::groups(&s144) {
        rt.tick();
        let mut k150 = rt.key(0xfe206d83080d8157);
        k150.byte(h146);
        k150.space(rt, &t147);
        k150.path(&p145);
        k150.path(a1);
        k150.path(a2);
        k150.path(a3);
        let r149 = match rt.look(&k150) {
          Some(v) => v,
          None => {
            let s151 = r9(rt, i, &p145, a1, a2, a3, &t147);
            let v = s151;
            rt.keep(k150, &v);
            v
          }
        };
        acc148.add(r149);
      }
      acc148.done()
    };
    let s153 = zp::res(b0, &i.l[2]);
    let p154 = zp::cat_path(a0, &i.k[2]);
    let s152 = {
      let mut acc157 = zp::Acc::new();
      for (h155, t156) in zp::groups(&s153) {
        rt.tick();
        let mut k159 = rt.key(0x35a1a6574ec3dd7d);
        k159.byte(h155);
        k159.space(rt, &t156);
        k159.path(&p154);
        k159.path(a1);
        k159.path(a2);
        k159.path(a3);
        let r158 = match rt.look(&k159) {
          Some(v) => v,
          None => {
            let s160 = r10(rt, i, &p154, a1, a2, a3, &t156);
            let v = s160;
            rt.keep(k159, &v);
            v
          }
        };
        acc157.add(r158);
      }
      acc157.done()
    };
    let s161 = zp::union(&s143, &s152);
    let res142 = s161;
    rt.leave();
    rt.keep(k141, &res142);
    res142
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k162 = rt.key(11);
    k162.path(a0);
    k162.path(a1);
    k162.path(a2);
    k162.path(a3);
    k162.space(rt, b0);
    if let Some(v) = rt.look(&k162) {
        return v;
    }
    rt.enter();
    let s165 = zp::res(b0, &i.l[1]);
    let p166 = zp::cat_path(a0, &i.k[1]);
    let s164 = {
      let mut acc169 = zp::Acc::new();
      for (h167, t168) in zp::groups(&s165) {
        rt.tick();
        let mut k171 = rt.key(0xe93e349ce9b6f95d);
        k171.byte(h167);
        k171.space(rt, &t168);
        k171.path(&p166);
        k171.path(a1);
        k171.path(a2);
        k171.path(a3);
        let r170 = match rt.look(&k171) {
          Some(v) => v,
          None => {
            let s172 = r9(rt, i, &p166, a1, a2, a3, &t168);
            let v = s172;
            rt.keep(k171, &v);
            v
          }
        };
        acc169.add(r170);
      }
      acc169.done()
    };
    let s174 = zp::res(b0, &i.l[2]);
    let p175 = zp::cat_path(a0, &i.k[2]);
    let s173 = {
      let mut acc178 = zp::Acc::new();
      for (h176, t177) in zp::groups(&s174) {
        rt.tick();
        let mut k180 = rt.key(0x846edab7cd9fe9a4);
        k180.byte(h176);
        k180.space(rt, &t177);
        k180.path(&p175);
        k180.path(a1);
        k180.path(a2);
        k180.path(a3);
        let r179 = match rt.look(&k180) {
          Some(v) => v,
          None => {
            let s181 = r11(rt, i, &p175, a1, a2, a3, &t177);
            let v = s181;
            rt.keep(k180, &v);
            v
          }
        };
        acc178.add(r179);
      }
      acc178.done()
    };
    let s182 = zp::union(&s164, &s173);
    let res163 = s182;
    rt.leave();
    rt.keep(k162, &res163);
    res163
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k183 = rt.key(12);
    k183.path(a0);
    k183.path(a1);
    k183.path(a2);
    k183.path(a3);
    k183.space(rt, b0);
    if let Some(v) = rt.look(&k183) {
        return v;
    }
    rt.enter();
    let s185 = zp::single(a3);
    let s186 = zp::inter(&s185, &i.l[3]);
    let s187 = r12(rt, i, &s186);
    let p188 = zp::cat_path(a1, a2);
    let p189 = zp::cat_path(&p188, a0);
    let s190 = zp::single(&p189);
    let s191 = r13(rt, i, &i.k[0], &s190);
    let s192 = zp::cat(&s187, &s191);
    let s193 = zp::inter(&s185, &i.l[4]);
    let s194 = r12(rt, i, &s193);
    let s195 = r14(rt, i, &i.k[0], &s190);
    let s196 = zp::cat(&s194, &s195);
    let s197 = zp::inter(&s185, &i.l[5]);
    let s198 = r12(rt, i, &s197);
    let s199 = r15(rt, i, &i.k[0], &s190);
    let s200 = zp::cat(&s198, &s199);
    let s201 = zp::inter(&s185, &i.l[6]);
    let s202 = r12(rt, i, &s201);
    let s203 = r16(rt, i, &i.k[0], &s190);
    let s204 = zp::cat(&s202, &s203);
    let s205 = zp::union_all(&[&s192, &s196, &s200, &s204]);
    let s206 = r17(rt, i, &i.k[0], a3, &s205);
    let s207 = r18(rt, i, &i.k[0], a3, &s206);
    let res184 = s207;
    rt.leave();
    rt.keep(k183, &res184);
    res184
}

fn r12(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k208 = rt.key(13);
    k208.space(rt, b0);
    if let Some(v) = rt.look(&k208) {
        return v;
    }
    rt.enter();
    let s211 = zp::res(b0, &i.l[1]);
    let s210 = {
      let mut acc214 = zp::Acc::new();
      for (h212, t213) in zp::groups(&s211) {
        rt.tick();
        let s216 = r12(rt, i, &t213);
        acc214.add(s216);
      }
      acc214.done()
    };
    let s218 = zp::res(b0, &i.l[2]);
    let s217 = {
      let mut acc221 = zp::Acc::new();
      for (h219, t220) in zp::groups(&s218) {
        rt.tick();
        let s223 = r19(rt, i, &t220);
        acc221.add(s223);
      }
      acc221.done()
    };
    let s224 = zp::union(&s210, &s217);
    let res209 = s224;
    rt.leave();
    rt.keep(k208, &res209);
    res209
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k225 = rt.key(14);
    k225.path(a0);
    k225.space(rt, b0);
    if let Some(v) = rt.look(&k225) {
        return v;
    }
    rt.enter();
    let s228 = zp::res(b0, &i.l[1]);
    let p233 = zp::cat_path(a0, &i.k[1]);
    let s227 = {
      let mut acc231 = zp::Acc::new();
      for (h229, t230) in zp::groups(&s228) {
        rt.tick();
        let s234 = r13(rt, i, &p233, &t230);
        acc231.add(s234);
      }
      acc231.done()
    };
    let s236 = zp::res(b0, &i.l[2]);
    let p241 = zp::cat_path(a0, &i.k[2]);
    let s235 = {
      let mut acc239 = zp::Acc::new();
      for (h237, t238) in zp::groups(&s236) {
        rt.tick();
        let s242 = r20(rt, i, &p241, &t238);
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

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k244 = rt.key(15);
    k244.path(a0);
    k244.space(rt, b0);
    if let Some(v) = rt.look(&k244) {
        return v;
    }
    rt.enter();
    let s247 = zp::res(b0, &i.l[1]);
    let p252 = zp::cat_path(a0, &i.k[1]);
    let s246 = {
      let mut acc250 = zp::Acc::new();
      for (h248, t249) in zp::groups(&s247) {
        rt.tick();
        let s253 = r14(rt, i, &p252, &t249);
        acc250.add(s253);
      }
      acc250.done()
    };
    let s255 = zp::res(b0, &i.l[2]);
    let p260 = zp::cat_path(a0, &i.k[2]);
    let s254 = {
      let mut acc258 = zp::Acc::new();
      for (h256, t257) in zp::groups(&s255) {
        rt.tick();
        let s261 = r21(rt, i, &p260, &t257);
        acc258.add(s261);
      }
      acc258.done()
    };
    let s262 = zp::union(&s246, &s254);
    let res245 = s262;
    rt.leave();
    rt.keep(k244, &res245);
    res245
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k263 = rt.key(16);
    k263.path(a0);
    k263.space(rt, b0);
    if let Some(v) = rt.look(&k263) {
        return v;
    }
    rt.enter();
    let s266 = zp::res(b0, &i.l[1]);
    let p271 = zp::cat_path(a0, &i.k[1]);
    let s265 = {
      let mut acc269 = zp::Acc::new();
      for (h267, t268) in zp::groups(&s266) {
        rt.tick();
        let s272 = r15(rt, i, &p271, &t268);
        acc269.add(s272);
      }
      acc269.done()
    };
    let s274 = zp::res(b0, &i.l[2]);
    let p279 = zp::cat_path(a0, &i.k[2]);
    let s273 = {
      let mut acc277 = zp::Acc::new();
      for (h275, t276) in zp::groups(&s274) {
        rt.tick();
        let s280 = r22(rt, i, &p279, &t276);
        acc277.add(s280);
      }
      acc277.done()
    };
    let s281 = zp::union(&s265, &s273);
    let res264 = s281;
    rt.leave();
    rt.keep(k263, &res264);
    res264
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k282 = rt.key(17);
    k282.path(a0);
    k282.space(rt, b0);
    if let Some(v) = rt.look(&k282) {
        return v;
    }
    rt.enter();
    let s285 = zp::res(b0, &i.l[1]);
    let p290 = zp::cat_path(a0, &i.k[1]);
    let s284 = {
      let mut acc288 = zp::Acc::new();
      for (h286, t287) in zp::groups(&s285) {
        rt.tick();
        let s291 = r16(rt, i, &p290, &t287);
        acc288.add(s291);
      }
      acc288.done()
    };
    let s293 = zp::res(b0, &i.l[2]);
    let p298 = zp::cat_path(a0, &i.k[2]);
    let s292 = {
      let mut acc296 = zp::Acc::new();
      for (h294, t295) in zp::groups(&s293) {
        rt.tick();
        let s299 = r23(rt, i, &p298, &t295);
        acc296.add(s299);
      }
      acc296.done()
    };
    let s300 = zp::union(&s284, &s292);
    let res283 = s300;
    rt.leave();
    rt.keep(k282, &res283);
    res283
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k301 = rt.key(18);
    k301.path(a0);
    k301.path(a1);
    k301.space(rt, b0);
    if let Some(v) = rt.look(&k301) {
        return v;
    }
    rt.enter();
    let s304 = zp::res(b0, &i.l[1]);
    let p309 = zp::cat_path(a0, &i.k[1]);
    let s303 = {
      let mut acc307 = zp::Acc::new();
      for (h305, t306) in zp::groups(&s304) {
        rt.tick();
        let s310 = r17(rt, i, &p309, a1, &t306);
        acc307.add(s310);
      }
      acc307.done()
    };
    let s312 = zp::res(b0, &i.l[2]);
    let p317 = zp::cat_path(a0, &i.k[2]);
    let s311 = {
      let mut acc315 = zp::Acc::new();
      for (h313, t314) in zp::groups(&s312) {
        rt.tick();
        let s318 = r24(rt, i, &p317, a1, &t314);
        acc315.add(s318);
      }
      acc315.done()
    };
    let s319 = zp::union(&s303, &s311);
    let res302 = s319;
    rt.leave();
    rt.keep(k301, &res302);
    res302
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k320 = rt.key(19);
    k320.path(a0);
    k320.path(a1);
    k320.space(rt, b0);
    if let Some(v) = rt.look(&k320) {
        return v;
    }
    rt.enter();
    let s323 = zp::res(b0, &i.l[1]);
    let p324 = zp::cat_path(a0, &i.k[1]);
    let s322 = {
      let mut acc327 = zp::Acc::new();
      for (h325, t326) in zp::groups(&s323) {
        rt.tick();
        let mut k329 = rt.key(0x52ceafbc197f41fe);
        k329.byte(h325);
        k329.space(rt, &t326);
        k329.path(&p324);
        k329.path(a1);
        let r328 = match rt.look(&k329) {
          Some(v) => v,
          None => {
            let s330 = r18(rt, i, &p324, a1, &t326);
            let v = s330;
            rt.keep(k329, &v);
            v
          }
        };
        acc327.add(r328);
      }
      acc327.done()
    };
    let s332 = zp::res(b0, &i.l[2]);
    let p333 = zp::cat_path(a0, &i.k[2]);
    let s331 = {
      let mut acc336 = zp::Acc::new();
      for (h334, t335) in zp::groups(&s332) {
        rt.tick();
        let mut k338 = rt.key(0xbf377b0c25f29644);
        k338.byte(h334);
        k338.space(rt, &t335);
        k338.path(&p333);
        k338.path(a1);
        let r337 = match rt.look(&k338) {
          Some(v) => v,
          None => {
            let s339 = r25(rt, i, &p333, a1, &t335);
            let v = s339;
            rt.keep(k338, &v);
            v
          }
        };
        acc336.add(r337);
      }
      acc336.done()
    };
    let s340 = zp::union(&s322, &s331);
    let res321 = s340;
    rt.leave();
    rt.keep(k320, &res321);
    res321
}

fn r19(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k341 = rt.key(20);
    k341.space(rt, b0);
    if let Some(v) = rt.look(&k341) {
        return v;
    }
    rt.enter();
    let s344 = zp::res(b0, &i.l[1]);
    let s343 = {
      let mut acc347 = zp::Acc::new();
      for (h345, t346) in zp::groups(&s344) {
        rt.tick();
        let s349 = r12(rt, i, &t346);
        acc347.add(s349);
      }
      acc347.done()
    };
    let s351 = zp::res(b0, &i.l[2]);
    let s350 = zp::tails_union(&s351);
    let s352 = zp::union(&s343, &s350);
    let res342 = s352;
    rt.leave();
    rt.keep(k341, &res342);
    res342
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k353 = rt.key(21);
    k353.path(a0);
    k353.space(rt, b0);
    if let Some(v) = rt.look(&k353) {
        return v;
    }
    rt.enter();
    let s356 = zp::res(b0, &i.l[1]);
    let p361 = zp::cat_path(a0, &i.k[1]);
    let s355 = {
      let mut acc359 = zp::Acc::new();
      for (h357, t358) in zp::groups(&s356) {
        rt.tick();
        let s362 = r13(rt, i, &p361, &t358);
        acc359.add(s362);
      }
      acc359.done()
    };
    let s364 = zp::res(b0, &i.l[2]);
    let p369 = zp::cat_path(a0, &i.k[2]);
    let s363 = {
      let mut acc367 = zp::Acc::new();
      for (h365, t366) in zp::groups(&s364) {
        rt.tick();
        let s370 = r26(rt, i, &p369, &t366);
        acc367.add(s370);
      }
      acc367.done()
    };
    let s371 = zp::union(&s355, &s363);
    let res354 = s371;
    rt.leave();
    rt.keep(k353, &res354);
    res354
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k372 = rt.key(22);
    k372.path(a0);
    k372.space(rt, b0);
    if let Some(v) = rt.look(&k372) {
        return v;
    }
    rt.enter();
    let s375 = zp::res(b0, &i.l[1]);
    let p380 = zp::cat_path(a0, &i.k[1]);
    let s374 = {
      let mut acc378 = zp::Acc::new();
      for (h376, t377) in zp::groups(&s375) {
        rt.tick();
        let s381 = r14(rt, i, &p380, &t377);
        acc378.add(s381);
      }
      acc378.done()
    };
    let s383 = zp::res(b0, &i.l[2]);
    let p388 = zp::cat_path(a0, &i.k[2]);
    let s382 = {
      let mut acc386 = zp::Acc::new();
      for (h384, t385) in zp::groups(&s383) {
        rt.tick();
        let s389 = r27(rt, i, &p388, &t385);
        acc386.add(s389);
      }
      acc386.done()
    };
    let s390 = zp::union(&s374, &s382);
    let res373 = s390;
    rt.leave();
    rt.keep(k372, &res373);
    res373
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k391 = rt.key(23);
    k391.path(a0);
    k391.space(rt, b0);
    if let Some(v) = rt.look(&k391) {
        return v;
    }
    rt.enter();
    let s394 = zp::res(b0, &i.l[1]);
    let p399 = zp::cat_path(a0, &i.k[1]);
    let s393 = {
      let mut acc397 = zp::Acc::new();
      for (h395, t396) in zp::groups(&s394) {
        rt.tick();
        let s400 = r15(rt, i, &p399, &t396);
        acc397.add(s400);
      }
      acc397.done()
    };
    let s402 = zp::res(b0, &i.l[2]);
    let p407 = zp::cat_path(a0, &i.k[2]);
    let s401 = {
      let mut acc405 = zp::Acc::new();
      for (h403, t404) in zp::groups(&s402) {
        rt.tick();
        let s408 = r28(rt, i, &p407, &t404);
        acc405.add(s408);
      }
      acc405.done()
    };
    let s409 = zp::union(&s393, &s401);
    let res392 = s409;
    rt.leave();
    rt.keep(k391, &res392);
    res392
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k410 = rt.key(24);
    k410.path(a0);
    k410.space(rt, b0);
    if let Some(v) = rt.look(&k410) {
        return v;
    }
    rt.enter();
    let s413 = zp::res(b0, &i.l[1]);
    let p418 = zp::cat_path(a0, &i.k[1]);
    let s412 = {
      let mut acc416 = zp::Acc::new();
      for (h414, t415) in zp::groups(&s413) {
        rt.tick();
        let s419 = r16(rt, i, &p418, &t415);
        acc416.add(s419);
      }
      acc416.done()
    };
    let s421 = zp::res(b0, &i.l[2]);
    let p426 = zp::cat_path(a0, &i.k[2]);
    let s420 = {
      let mut acc424 = zp::Acc::new();
      for (h422, t423) in zp::groups(&s421) {
        rt.tick();
        let s427 = r29(rt, i, &p426, &t423);
        acc424.add(s427);
      }
      acc424.done()
    };
    let s428 = zp::union(&s412, &s420);
    let res411 = s428;
    rt.leave();
    rt.keep(k410, &res411);
    res411
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k429 = rt.key(25);
    k429.path(a0);
    k429.path(a1);
    k429.space(rt, b0);
    if let Some(v) = rt.look(&k429) {
        return v;
    }
    rt.enter();
    let s432 = zp::res(b0, &i.l[1]);
    let p437 = zp::cat_path(a0, &i.k[1]);
    let s431 = {
      let mut acc435 = zp::Acc::new();
      for (h433, t434) in zp::groups(&s432) {
        rt.tick();
        let s438 = r17(rt, i, &p437, a1, &t434);
        acc435.add(s438);
      }
      acc435.done()
    };
    let s440 = zp::res(b0, &i.l[2]);
    let p445 = zp::cat_path(a0, &i.k[2]);
    let s439 = {
      let mut acc443 = zp::Acc::new();
      for (h441, t442) in zp::groups(&s440) {
        rt.tick();
        let s446 = r30(rt, i, &p445, a1, &t442);
        acc443.add(s446);
      }
      acc443.done()
    };
    let s447 = zp::union(&s431, &s439);
    let res430 = s447;
    rt.leave();
    rt.keep(k429, &res430);
    res430
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k448 = rt.key(26);
    k448.path(a0);
    k448.path(a1);
    k448.space(rt, b0);
    if let Some(v) = rt.look(&k448) {
        return v;
    }
    rt.enter();
    let s451 = zp::res(b0, &i.l[1]);
    let p452 = zp::cat_path(a0, &i.k[1]);
    let s450 = {
      let mut acc455 = zp::Acc::new();
      for (h453, t454) in zp::groups(&s451) {
        rt.tick();
        let mut k457 = rt.key(0xea487b7c57957eb3);
        k457.byte(h453);
        k457.space(rt, &t454);
        k457.path(&p452);
        k457.path(a1);
        let r456 = match rt.look(&k457) {
          Some(v) => v,
          None => {
            let s458 = r18(rt, i, &p452, a1, &t454);
            let v = s458;
            rt.keep(k457, &v);
            v
          }
        };
        acc455.add(r456);
      }
      acc455.done()
    };
    let s460 = zp::res(b0, &i.l[2]);
    let p461 = zp::cat_path(a0, &i.k[2]);
    let s459 = {
      let mut acc464 = zp::Acc::new();
      for (h462, t463) in zp::groups(&s460) {
        rt.tick();
        let mut k466 = rt.key(0x4118d2cb1b3a63bb);
        k466.byte(h462);
        k466.space(rt, &t463);
        k466.path(&p461);
        k466.path(a1);
        let r465 = match rt.look(&k466) {
          Some(v) => v,
          None => {
            let s467 = r31(rt, i, &p461, a1, &t463);
            let v = s467;
            rt.keep(k466, &v);
            v
          }
        };
        acc464.add(r465);
      }
      acc464.done()
    };
    let s468 = zp::union(&s450, &s459);
    let res449 = s468;
    rt.leave();
    rt.keep(k448, &res449);
    res449
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k469 = rt.key(27);
    k469.path(a0);
    k469.space(rt, b0);
    if let Some(v) = rt.look(&k469) {
        return v;
    }
    rt.enter();
    let s471 = r32(rt, i, &i.k[0], a0, b0);
    let res470 = s471;
    rt.leave();
    rt.keep(k469, &res470);
    res470
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k472 = rt.key(28);
    k472.path(a0);
    k472.space(rt, b0);
    if let Some(v) = rt.look(&k472) {
        return v;
    }
    rt.enter();
    let s474 = r33(rt, i, &i.k[0], a0, b0);
    let res473 = s474;
    rt.leave();
    rt.keep(k472, &res473);
    res473
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k475 = rt.key(29);
    k475.path(a0);
    k475.space(rt, b0);
    if let Some(v) = rt.look(&k475) {
        return v;
    }
    rt.enter();
    let s477 = r34(rt, i, &i.k[0], a0, b0);
    let res476 = s477;
    rt.leave();
    rt.keep(k475, &res476);
    res476
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k478 = rt.key(30);
    k478.path(a0);
    k478.space(rt, b0);
    if let Some(v) = rt.look(&k478) {
        return v;
    }
    rt.enter();
    let s480 = r35(rt, i, &i.k[0], a0, b0);
    let res479 = s480;
    rt.leave();
    rt.keep(k478, &res479);
    res479
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k481 = rt.key(31);
    k481.path(a0);
    k481.path(a1);
    k481.space(rt, b0);
    if let Some(v) = rt.look(&k481) {
        return v;
    }
    rt.enter();
    let s483 = zp::wrap(&i.l[7], &i.k[3]);
    let s484 = zp::wrap(&i.l[8], &i.k[4]);
    let s485 = zp::wrap(&i.l[9], &i.k[5]);
    let s486 = zp::wrap(&i.l[8], &i.k[6]);
    let s487 = zp::wrap(&i.l[7], &i.k[7]);
    let s488 = zp::wrap(&i.l[10], &i.k[8]);
    let s489 = zp::wrap(&i.l[9], &i.k[9]);
    let s490 = zp::wrap(&i.l[10], &i.k[10]);
    let s491 = zp::union_all(&[&s483, &s484, &s485, &s486, &s487, &s488, &s489, &s490]);
    let s492 = r36(rt, i, &i.k[0], &s491);
    let s493 = zp::unwrap(&s492, a1);
    let s494 = r37(rt, i, &i.k[0], a0, &s493, b0);
    let res482 = s494;
    rt.leave();
    rt.keep(k481, &res482);
    res482
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k495 = rt.key(32);
    k495.path(a0);
    k495.path(a1);
    k495.space(rt, b0);
    if let Some(v) = rt.look(&k495) {
        return v;
    }
    rt.enter();
    let s497 = zp::wrap(&i.l[7], &i.k[3]);
    let s498 = zp::wrap(&i.l[8], &i.k[4]);
    let s499 = zp::wrap(&i.l[9], &i.k[5]);
    let s500 = zp::wrap(&i.l[8], &i.k[6]);
    let s501 = zp::wrap(&i.l[7], &i.k[7]);
    let s502 = zp::wrap(&i.l[10], &i.k[8]);
    let s503 = zp::wrap(&i.l[9], &i.k[9]);
    let s504 = zp::wrap(&i.l[10], &i.k[10]);
    let s505 = zp::union_all(&[&s497, &s498, &s499, &s500, &s501, &s502, &s503, &s504]);
    let s506 = r36(rt, i, &i.k[0], &s505);
    let p507 = zp::cat_path(a1, a0);
    let p508 = zp::cat_path(&p507, a1);
    let s509 = zp::unwrap(&s506, &p508);
    let s510 = r38(rt, i, &i.k[0], &s509, b0);
    let res496 = s510;
    rt.leave();
    rt.keep(k495, &res496);
    res496
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k511 = rt.key(33);
    k511.path(a0);
    k511.path(a1);
    k511.space(rt, b0);
    if let Some(v) = rt.look(&k511) {
        return v;
    }
    rt.enter();
    let s514 = zp::res(b0, &i.l[1]);
    let p519 = zp::cat_path(a0, &i.k[1]);
    let s513 = {
      let mut acc517 = zp::Acc::new();
      for (h515, t516) in zp::groups(&s514) {
        rt.tick();
        let s520 = r32(rt, i, &p519, a1, &t516);
        acc517.add(s520);
      }
      acc517.done()
    };
    let s522 = zp::res(b0, &i.l[2]);
    let p527 = zp::cat_path(a0, &i.k[2]);
    let s521 = {
      let mut acc525 = zp::Acc::new();
      for (h523, t524) in zp::groups(&s522) {
        rt.tick();
        let s528 = r39(rt, i, &p527, a1, &t524);
        acc525.add(s528);
      }
      acc525.done()
    };
    let s529 = zp::union(&s513, &s521);
    let res512 = s529;
    rt.leave();
    rt.keep(k511, &res512);
    res512
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k530 = rt.key(34);
    k530.path(a0);
    k530.path(a1);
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
        let s539 = r33(rt, i, &p538, a1, &t535);
        acc536.add(s539);
      }
      acc536.done()
    };
    let s541 = zp::res(b0, &i.l[2]);
    let p546 = zp::cat_path(a0, &i.k[2]);
    let s540 = {
      let mut acc544 = zp::Acc::new();
      for (h542, t543) in zp::groups(&s541) {
        rt.tick();
        let s547 = r40(rt, i, &p546, a1, &t543);
        acc544.add(s547);
      }
      acc544.done()
    };
    let s548 = zp::union(&s532, &s540);
    let res531 = s548;
    rt.leave();
    rt.keep(k530, &res531);
    res531
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k549 = rt.key(35);
    k549.path(a0);
    k549.path(a1);
    k549.space(rt, b0);
    if let Some(v) = rt.look(&k549) {
        return v;
    }
    rt.enter();
    let s552 = zp::res(b0, &i.l[1]);
    let p557 = zp::cat_path(a0, &i.k[1]);
    let s551 = {
      let mut acc555 = zp::Acc::new();
      for (h553, t554) in zp::groups(&s552) {
        rt.tick();
        let s558 = r34(rt, i, &p557, a1, &t554);
        acc555.add(s558);
      }
      acc555.done()
    };
    let s560 = zp::res(b0, &i.l[2]);
    let p565 = zp::cat_path(a0, &i.k[2]);
    let s559 = {
      let mut acc563 = zp::Acc::new();
      for (h561, t562) in zp::groups(&s560) {
        rt.tick();
        let s566 = r41(rt, i, &p565, a1, &t562);
        acc563.add(s566);
      }
      acc563.done()
    };
    let s567 = zp::union(&s551, &s559);
    let res550 = s567;
    rt.leave();
    rt.keep(k549, &res550);
    res550
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k568 = rt.key(36);
    k568.path(a0);
    k568.path(a1);
    k568.space(rt, b0);
    if let Some(v) = rt.look(&k568) {
        return v;
    }
    rt.enter();
    let s571 = zp::res(b0, &i.l[1]);
    let p576 = zp::cat_path(a0, &i.k[1]);
    let s570 = {
      let mut acc574 = zp::Acc::new();
      for (h572, t573) in zp::groups(&s571) {
        rt.tick();
        let s577 = r35(rt, i, &p576, a1, &t573);
        acc574.add(s577);
      }
      acc574.done()
    };
    let s579 = zp::res(b0, &i.l[2]);
    let p584 = zp::cat_path(a0, &i.k[2]);
    let s578 = {
      let mut acc582 = zp::Acc::new();
      for (h580, t581) in zp::groups(&s579) {
        rt.tick();
        let s585 = r42(rt, i, &p584, a1, &t581);
        acc582.add(s585);
      }
      acc582.done()
    };
    let s586 = zp::union(&s570, &s578);
    let res569 = s586;
    rt.leave();
    rt.keep(k568, &res569);
    res569
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k587 = rt.key(37);
    k587.path(a0);
    k587.space(rt, b0);
    if let Some(v) = rt.look(&k587) {
        return v;
    }
    rt.enter();
    let s590 = zp::res(b0, &i.l[1]);
    let p595 = zp::cat_path(a0, &i.k[1]);
    let s589 = {
      let mut acc593 = zp::Acc::new();
      for (h591, t592) in zp::groups(&s590) {
        rt.tick();
        let s596 = r36(rt, i, &p595, &t592);
        acc593.add(s596);
      }
      acc593.done()
    };
    let s598 = zp::res(b0, &i.l[2]);
    let p603 = zp::cat_path(a0, &i.k[2]);
    let s597 = {
      let mut acc601 = zp::Acc::new();
      for (h599, t600) in zp::groups(&s598) {
        rt.tick();
        let s604 = r43(rt, i, &p603, &t600);
        acc601.add(s604);
      }
      acc601.done()
    };
    let s605 = zp::union(&s589, &s597);
    let res588 = s605;
    rt.leave();
    rt.keep(k587, &res588);
    res588
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k606 = rt.key(38);
    k606.path(a0);
    k606.path(a1);
    k606.space(rt, b0);
    k606.space(rt, b1);
    if let Some(v) = rt.look(&k606) {
        return v;
    }
    rt.enter();
    let s609 = zp::res(b0, &i.l[1]);
    let p614 = zp::cat_path(a0, &i.k[1]);
    let s608 = {
      let mut acc612 = zp::Acc::new();
      for (h610, t611) in zp::groups(&s609) {
        rt.tick();
        let s615 = r37(rt, i, &p614, a1, &t611, b1);
        acc612.add(s615);
      }
      acc612.done()
    };
    let s617 = zp::res(b0, &i.l[2]);
    let p622 = zp::cat_path(a0, &i.k[2]);
    let s616 = {
      let mut acc620 = zp::Acc::new();
      for (h618, t619) in zp::groups(&s617) {
        rt.tick();
        let s623 = r44(rt, i, &p622, a1, &t619, b1);
        acc620.add(s623);
      }
      acc620.done()
    };
    let s624 = zp::union(&s608, &s616);
    let res607 = s624;
    rt.leave();
    rt.keep(k606, &res607);
    res607
}

fn r38(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k625 = rt.key(39);
    k625.path(a0);
    k625.space(rt, b0);
    k625.space(rt, b1);
    if let Some(v) = rt.look(&k625) {
        return v;
    }
    rt.enter();
    let s628 = zp::res(b0, &i.l[1]);
    let p629 = zp::cat_path(a0, &i.k[1]);
    let hs635 = rt.token(b1);
    let s627 = {
      let mut acc632 = zp::Acc::new();
      for (h630, t631) in zp::groups(&s628) {
        rt.tick();
        let mut k634 = rt.key(0x0f5abfd1f1654957);
        k634.byte(h630);
        k634.space(rt, &t631);
        k634.path(&p629);
        k634.hash(hs635);
        let r633 = match rt.look(&k634) {
          Some(v) => v,
          None => {
            let s636 = r38(rt, i, &p629, &t631, b1);
            let v = s636;
            rt.keep(k634, &v);
            v
          }
        };
        acc632.add(r633);
      }
      acc632.done()
    };
    let s638 = zp::res(b0, &i.l[2]);
    let p639 = zp::cat_path(a0, &i.k[2]);
    let s637 = {
      let mut acc642 = zp::Acc::new();
      for (h640, t641) in zp::groups(&s638) {
        rt.tick();
        let mut k644 = rt.key(0x7bc38b21fdd89d9d);
        k644.byte(h640);
        k644.space(rt, &t641);
        k644.path(&p639);
        k644.hash(hs635);
        let r643 = match rt.look(&k644) {
          Some(v) => v,
          None => {
            let s645 = r45(rt, i, &p639, &t641, b1);
            let v = s645;
            rt.keep(k644, &v);
            v
          }
        };
        acc642.add(r643);
      }
      acc642.done()
    };
    let s646 = zp::union(&s627, &s637);
    let res626 = s646;
    rt.leave();
    rt.keep(k625, &res626);
    res626
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k647 = rt.key(40);
    k647.path(a0);
    k647.path(a1);
    k647.space(rt, b0);
    if let Some(v) = rt.look(&k647) {
        return v;
    }
    rt.enter();
    let s650 = zp::res(b0, &i.l[1]);
    let p655 = zp::cat_path(a0, &i.k[1]);
    let s649 = {
      let mut acc653 = zp::Acc::new();
      for (h651, t652) in zp::groups(&s650) {
        rt.tick();
        let s656 = r32(rt, i, &p655, a1, &t652);
        acc653.add(s656);
      }
      acc653.done()
    };
    let s658 = zp::res(b0, &i.l[2]);
    let p663 = zp::cat_path(a0, &i.k[2]);
    let s657 = {
      let mut acc661 = zp::Acc::new();
      for (h659, t660) in zp::groups(&s658) {
        rt.tick();
        let s664 = r46(rt, i, &p663, a1, &t660);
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

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k666 = rt.key(41);
    k666.path(a0);
    k666.path(a1);
    k666.space(rt, b0);
    if let Some(v) = rt.look(&k666) {
        return v;
    }
    rt.enter();
    let s669 = zp::res(b0, &i.l[1]);
    let p674 = zp::cat_path(a0, &i.k[1]);
    let s668 = {
      let mut acc672 = zp::Acc::new();
      for (h670, t671) in zp::groups(&s669) {
        rt.tick();
        let s675 = r33(rt, i, &p674, a1, &t671);
        acc672.add(s675);
      }
      acc672.done()
    };
    let s677 = zp::res(b0, &i.l[2]);
    let p682 = zp::cat_path(a0, &i.k[2]);
    let s676 = {
      let mut acc680 = zp::Acc::new();
      for (h678, t679) in zp::groups(&s677) {
        rt.tick();
        let s683 = r47(rt, i, &p682, a1, &t679);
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

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k685 = rt.key(42);
    k685.path(a0);
    k685.path(a1);
    k685.space(rt, b0);
    if let Some(v) = rt.look(&k685) {
        return v;
    }
    rt.enter();
    let s688 = zp::res(b0, &i.l[1]);
    let p693 = zp::cat_path(a0, &i.k[1]);
    let s687 = {
      let mut acc691 = zp::Acc::new();
      for (h689, t690) in zp::groups(&s688) {
        rt.tick();
        let s694 = r34(rt, i, &p693, a1, &t690);
        acc691.add(s694);
      }
      acc691.done()
    };
    let s696 = zp::res(b0, &i.l[2]);
    let p701 = zp::cat_path(a0, &i.k[2]);
    let s695 = {
      let mut acc699 = zp::Acc::new();
      for (h697, t698) in zp::groups(&s696) {
        rt.tick();
        let s702 = r48(rt, i, &p701, a1, &t698);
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

fn r42(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k704 = rt.key(43);
    k704.path(a0);
    k704.path(a1);
    k704.space(rt, b0);
    if let Some(v) = rt.look(&k704) {
        return v;
    }
    rt.enter();
    let s707 = zp::res(b0, &i.l[1]);
    let p712 = zp::cat_path(a0, &i.k[1]);
    let s706 = {
      let mut acc710 = zp::Acc::new();
      for (h708, t709) in zp::groups(&s707) {
        rt.tick();
        let s713 = r35(rt, i, &p712, a1, &t709);
        acc710.add(s713);
      }
      acc710.done()
    };
    let s715 = zp::res(b0, &i.l[2]);
    let p720 = zp::cat_path(a0, &i.k[2]);
    let s714 = {
      let mut acc718 = zp::Acc::new();
      for (h716, t717) in zp::groups(&s715) {
        rt.tick();
        let s721 = r49(rt, i, &p720, a1, &t717);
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

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k723 = rt.key(44);
    k723.path(a0);
    k723.space(rt, b0);
    if let Some(v) = rt.look(&k723) {
        return v;
    }
    rt.enter();
    let s726 = zp::res(b0, &i.l[1]);
    let p731 = zp::cat_path(a0, &i.k[1]);
    let s725 = {
      let mut acc729 = zp::Acc::new();
      for (h727, t728) in zp::groups(&s726) {
        rt.tick();
        let s732 = r36(rt, i, &p731, &t728);
        acc729.add(s732);
      }
      acc729.done()
    };
    let s734 = zp::res(b0, &i.l[2]);
    let p739 = zp::cat_path(a0, &i.k[2]);
    let s733 = {
      let mut acc737 = zp::Acc::new();
      for (h735, t736) in zp::groups(&s734) {
        rt.tick();
        let s740 = r50(rt, i, &p739, &t736);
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

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k742 = rt.key(45);
    k742.path(a0);
    k742.path(a1);
    k742.space(rt, b0);
    k742.space(rt, b1);
    if let Some(v) = rt.look(&k742) {
        return v;
    }
    rt.enter();
    let s745 = zp::res(b0, &i.l[1]);
    let p750 = zp::cat_path(a0, &i.k[1]);
    let s744 = {
      let mut acc748 = zp::Acc::new();
      for (h746, t747) in zp::groups(&s745) {
        rt.tick();
        let s751 = r37(rt, i, &p750, a1, &t747, b1);
        acc748.add(s751);
      }
      acc748.done()
    };
    let s753 = zp::res(b0, &i.l[2]);
    let p758 = zp::cat_path(a0, &i.k[2]);
    let s752 = {
      let mut acc756 = zp::Acc::new();
      for (h754, t755) in zp::groups(&s753) {
        rt.tick();
        let s759 = r51(rt, i, &p758, a1, &t755, b1);
        acc756.add(s759);
      }
      acc756.done()
    };
    let s760 = zp::union(&s744, &s752);
    let res743 = s760;
    rt.leave();
    rt.keep(k742, &res743);
    res743
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k761 = rt.key(46);
    k761.path(a0);
    k761.space(rt, b0);
    k761.space(rt, b1);
    if let Some(v) = rt.look(&k761) {
        return v;
    }
    rt.enter();
    let s764 = zp::res(b0, &i.l[1]);
    let p765 = zp::cat_path(a0, &i.k[1]);
    let hs771 = rt.token(b1);
    let s763 = {
      let mut acc768 = zp::Acc::new();
      for (h766, t767) in zp::groups(&s764) {
        rt.tick();
        let mut k770 = rt.key(0xad38d1899dc0437d);
        k770.byte(h766);
        k770.space(rt, &t767);
        k770.path(&p765);
        k770.hash(hs771);
        let r769 = match rt.look(&k770) {
          Some(v) => v,
          None => {
            let s772 = r38(rt, i, &p765, &t767, b1);
            let v = s772;
            rt.keep(k770, &v);
            v
          }
        };
        acc768.add(r769);
      }
      acc768.done()
    };
    let s774 = zp::res(b0, &i.l[2]);
    let p775 = zp::cat_path(a0, &i.k[2]);
    let s773 = {
      let mut acc778 = zp::Acc::new();
      for (h776, t777) in zp::groups(&s774) {
        rt.tick();
        let mut k780 = rt.key(0xdd2f4731df89f785);
        k780.byte(h776);
        k780.space(rt, &t777);
        k780.path(&p775);
        k780.hash(hs771);
        let r779 = match rt.look(&k780) {
          Some(v) => v,
          None => {
            let s781 = r52(rt, i, &p775, &t777, b1);
            let v = s781;
            rt.keep(k780, &v);
            v
          }
        };
        acc778.add(r779);
      }
      acc778.done()
    };
    let s782 = zp::union(&s763, &s773);
    let res762 = s782;
    rt.leave();
    rt.keep(k761, &res762);
    res762
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k783 = rt.key(47);
    k783.path(a0);
    k783.path(a1);
    k783.space(rt, b0);
    if let Some(v) = rt.look(&k783) {
        return v;
    }
    rt.enter();
    let s785 = r53(rt, i, &i.k[0], a1, a0, b0);
    let res784 = s785;
    rt.leave();
    rt.keep(k783, &res784);
    res784
}

fn r47(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k786 = rt.key(48);
    k786.path(a0);
    k786.path(a1);
    k786.space(rt, b0);
    if let Some(v) = rt.look(&k786) {
        return v;
    }
    rt.enter();
    let s788 = r54(rt, i, &i.k[0], a1, a0, b0);
    let res787 = s788;
    rt.leave();
    rt.keep(k786, &res787);
    res787
}

fn r48(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k789 = rt.key(49);
    k789.path(a0);
    k789.path(a1);
    k789.space(rt, b0);
    if let Some(v) = rt.look(&k789) {
        return v;
    }
    rt.enter();
    let s791 = r55(rt, i, &i.k[0], a1, a0, b0);
    let res790 = s791;
    rt.leave();
    rt.keep(k789, &res790);
    res790
}

fn r49(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k792 = rt.key(50);
    k792.path(a0);
    k792.path(a1);
    k792.space(rt, b0);
    if let Some(v) = rt.look(&k792) {
        return v;
    }
    rt.enter();
    let s794 = r56(rt, i, &i.k[0], a0, a1, b0);
    let res793 = s794;
    rt.leave();
    rt.keep(k792, &res793);
    res793
}

fn r50(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k795 = rt.key(51);
    k795.path(a0);
    k795.space(rt, b0);
    if let Some(v) = rt.look(&k795) {
        return v;
    }
    rt.enter();
    let s797 = r57(rt, i, &i.k[0], a0, b0);
    let res796 = s797;
    rt.leave();
    rt.keep(k795, &res796);
    res796
}

fn r51(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let s800 = zp::unwrap(b0, a1);
    let s801 = zp::wrap(&s800, a0);
    let s802 = zp::cat(&s801, b1);
    let res799 = s802;
    res799
}

fn r52(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k803 = rt.key(52);
    k803.path(a0);
    k803.space(rt, b0);
    k803.space(rt, b1);
    if let Some(v) = rt.look(&k803) {
        return v;
    }
    rt.enter();
    let s805 = zp::single(a0);
    let s806 = zp::inter(&s805, &i.l[3]);
    let s807 = zp::unwrap(b1, &i.k[11]);
    let s808 = zp::unwrap(b1, &i.k[12]);
    let s809 = zp::cat(&s807, &s808);
    let s810 = zp::unwrap(b1, &i.k[13]);
    let s811 = zp::cat(&s809, &s810);
    let s812 = zp::cat(&s806, &s811);
    let s813 = zp::inter(&s805, &i.l[4]);
    let s814 = zp::unwrap(b1, &i.k[14]);
    let s815 = zp::cat(&s814, &s808);
    let s816 = zp::cat(&s815, &s810);
    let s817 = zp::cat(&s813, &s816);
    let s818 = zp::inter(&s805, &i.l[5]);
    let s819 = zp::cat(&s814, &s807);
    let s820 = zp::cat(&s819, &s810);
    let s821 = zp::cat(&s818, &s820);
    let s822 = zp::inter(&s805, &i.l[6]);
    let s823 = zp::cat(&s819, &s808);
    let s824 = zp::cat(&s822, &s823);
    let s825 = zp::union_all(&[&s812, &s817, &s821, &s824]);
    let res804 = s825;
    rt.leave();
    rt.keep(k803, &res804);
    res804
}

fn r53(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k826 = rt.key(53);
    k826.path(a0);
    k826.path(a1);
    k826.path(a2);
    k826.space(rt, b0);
    if let Some(v) = rt.look(&k826) {
        return v;
    }
    rt.enter();
    let s829 = zp::res(b0, &i.l[1]);
    let p834 = zp::cat_path(a0, &i.k[1]);
    let s828 = {
      let mut acc832 = zp::Acc::new();
      for (h830, t831) in zp::groups(&s829) {
        rt.tick();
        let s835 = r53(rt, i, &p834, a1, a2, &t831);
        acc832.add(s835);
      }
      acc832.done()
    };
    let s837 = zp::res(b0, &i.l[2]);
    let p842 = zp::cat_path(a0, &i.k[2]);
    let s836 = {
      let mut acc840 = zp::Acc::new();
      for (h838, t839) in zp::groups(&s837) {
        rt.tick();
        let s843 = r58(rt, i, &p842, a1, a2, &t839);
        acc840.add(s843);
      }
      acc840.done()
    };
    let s844 = zp::union(&s828, &s836);
    let res827 = s844;
    rt.leave();
    rt.keep(k826, &res827);
    res827
}

fn r54(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k845 = rt.key(54);
    k845.path(a0);
    k845.path(a1);
    k845.path(a2);
    k845.space(rt, b0);
    if let Some(v) = rt.look(&k845) {
        return v;
    }
    rt.enter();
    let s848 = zp::res(b0, &i.l[1]);
    let p853 = zp::cat_path(a0, &i.k[1]);
    let s847 = {
      let mut acc851 = zp::Acc::new();
      for (h849, t850) in zp::groups(&s848) {
        rt.tick();
        let s854 = r54(rt, i, &p853, a1, a2, &t850);
        acc851.add(s854);
      }
      acc851.done()
    };
    let s856 = zp::res(b0, &i.l[2]);
    let p861 = zp::cat_path(a0, &i.k[2]);
    let s855 = {
      let mut acc859 = zp::Acc::new();
      for (h857, t858) in zp::groups(&s856) {
        rt.tick();
        let s862 = r59(rt, i, &p861, a1, a2, &t858);
        acc859.add(s862);
      }
      acc859.done()
    };
    let s863 = zp::union(&s847, &s855);
    let res846 = s863;
    rt.leave();
    rt.keep(k845, &res846);
    res846
}

fn r55(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k864 = rt.key(55);
    k864.path(a0);
    k864.path(a1);
    k864.path(a2);
    k864.space(rt, b0);
    if let Some(v) = rt.look(&k864) {
        return v;
    }
    rt.enter();
    let s867 = zp::res(b0, &i.l[1]);
    let p872 = zp::cat_path(a0, &i.k[1]);
    let s866 = {
      let mut acc870 = zp::Acc::new();
      for (h868, t869) in zp::groups(&s867) {
        rt.tick();
        let s873 = r55(rt, i, &p872, a1, a2, &t869);
        acc870.add(s873);
      }
      acc870.done()
    };
    let s875 = zp::res(b0, &i.l[2]);
    let p880 = zp::cat_path(a0, &i.k[2]);
    let s874 = {
      let mut acc878 = zp::Acc::new();
      for (h876, t877) in zp::groups(&s875) {
        rt.tick();
        let s881 = r60(rt, i, &p880, a1, a2, &t877);
        acc878.add(s881);
      }
      acc878.done()
    };
    let s882 = zp::union(&s866, &s874);
    let res865 = s882;
    rt.leave();
    rt.keep(k864, &res865);
    res865
}

fn r56(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k883 = rt.key(56);
    k883.path(a0);
    k883.path(a1);
    k883.path(a2);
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
        let s892 = r56(rt, i, &p891, a1, a2, &t888);
        acc889.add(s892);
      }
      acc889.done()
    };
    let s894 = zp::res(b0, &i.l[2]);
    let p899 = zp::cat_path(a0, &i.k[2]);
    let s893 = {
      let mut acc897 = zp::Acc::new();
      for (h895, t896) in zp::groups(&s894) {
        rt.tick();
        let s900 = r61(rt, i, &p899, a1, a2, &t896);
        acc897.add(s900);
      }
      acc897.done()
    };
    let s901 = zp::union(&s885, &s893);
    let res884 = s901;
    rt.leave();
    rt.keep(k883, &res884);
    res884
}

fn r57(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k902 = rt.key(57);
    k902.path(a0);
    k902.path(a1);
    k902.space(rt, b0);
    if let Some(v) = rt.look(&k902) {
        return v;
    }
    rt.enter();
    let s905 = zp::res(b0, &i.l[1]);
    let p910 = zp::cat_path(a0, &i.k[1]);
    let s904 = {
      let mut acc908 = zp::Acc::new();
      for (h906, t907) in zp::groups(&s905) {
        rt.tick();
        let s911 = r57(rt, i, &p910, a1, &t907);
        acc908.add(s911);
      }
      acc908.done()
    };
    let s913 = zp::res(b0, &i.l[2]);
    let p918 = zp::cat_path(a0, &i.k[2]);
    let s912 = {
      let mut acc916 = zp::Acc::new();
      for (h914, t915) in zp::groups(&s913) {
        rt.tick();
        let s919 = r62(rt, i, &p918, a1, &t915);
        acc916.add(s919);
      }
      acc916.done()
    };
    let s920 = zp::union(&s904, &s912);
    let res903 = s920;
    rt.leave();
    rt.keep(k902, &res903);
    res903
}

fn r58(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k921 = rt.key(58);
    k921.path(a0);
    k921.path(a1);
    k921.path(a2);
    k921.space(rt, b0);
    if let Some(v) = rt.look(&k921) {
        return v;
    }
    rt.enter();
    let s924 = zp::res(b0, &i.l[1]);
    let p929 = zp::cat_path(a0, &i.k[1]);
    let s923 = {
      let mut acc927 = zp::Acc::new();
      for (h925, t926) in zp::groups(&s924) {
        rt.tick();
        let s930 = r53(rt, i, &p929, a1, a2, &t926);
        acc927.add(s930);
      }
      acc927.done()
    };
    let s932 = zp::res(b0, &i.l[2]);
    let p937 = zp::cat_path(a0, &i.k[2]);
    let s931 = {
      let mut acc935 = zp::Acc::new();
      for (h933, t934) in zp::groups(&s932) {
        rt.tick();
        let s938 = r63(rt, i, &p937, a1, a2, &t934);
        acc935.add(s938);
      }
      acc935.done()
    };
    let s939 = zp::union(&s923, &s931);
    let res922 = s939;
    rt.leave();
    rt.keep(k921, &res922);
    res922
}

fn r59(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k940 = rt.key(59);
    k940.path(a0);
    k940.path(a1);
    k940.path(a2);
    k940.space(rt, b0);
    if let Some(v) = rt.look(&k940) {
        return v;
    }
    rt.enter();
    let s943 = zp::res(b0, &i.l[1]);
    let p948 = zp::cat_path(a0, &i.k[1]);
    let s942 = {
      let mut acc946 = zp::Acc::new();
      for (h944, t945) in zp::groups(&s943) {
        rt.tick();
        let s949 = r54(rt, i, &p948, a1, a2, &t945);
        acc946.add(s949);
      }
      acc946.done()
    };
    let s951 = zp::res(b0, &i.l[2]);
    let p956 = zp::cat_path(a0, &i.k[2]);
    let s950 = {
      let mut acc954 = zp::Acc::new();
      for (h952, t953) in zp::groups(&s951) {
        rt.tick();
        let s957 = r64(rt, i, &p956, a1, a2, &t953);
        acc954.add(s957);
      }
      acc954.done()
    };
    let s958 = zp::union(&s942, &s950);
    let res941 = s958;
    rt.leave();
    rt.keep(k940, &res941);
    res941
}

fn r60(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k959 = rt.key(60);
    k959.path(a0);
    k959.path(a1);
    k959.path(a2);
    k959.space(rt, b0);
    if let Some(v) = rt.look(&k959) {
        return v;
    }
    rt.enter();
    let s962 = zp::res(b0, &i.l[1]);
    let p967 = zp::cat_path(a0, &i.k[1]);
    let s961 = {
      let mut acc965 = zp::Acc::new();
      for (h963, t964) in zp::groups(&s962) {
        rt.tick();
        let s968 = r55(rt, i, &p967, a1, a2, &t964);
        acc965.add(s968);
      }
      acc965.done()
    };
    let s970 = zp::res(b0, &i.l[2]);
    let p975 = zp::cat_path(a0, &i.k[2]);
    let s969 = {
      let mut acc973 = zp::Acc::new();
      for (h971, t972) in zp::groups(&s970) {
        rt.tick();
        let s976 = r65(rt, i, &p975, a1, a2, &t972);
        acc973.add(s976);
      }
      acc973.done()
    };
    let s977 = zp::union(&s961, &s969);
    let res960 = s977;
    rt.leave();
    rt.keep(k959, &res960);
    res960
}

fn r61(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k978 = rt.key(61);
    k978.path(a0);
    k978.path(a1);
    k978.path(a2);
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
        let s987 = r56(rt, i, &p986, a1, a2, &t983);
        acc984.add(s987);
      }
      acc984.done()
    };
    let s989 = zp::res(b0, &i.l[2]);
    let p994 = zp::cat_path(a0, &i.k[2]);
    let s988 = {
      let mut acc992 = zp::Acc::new();
      for (h990, t991) in zp::groups(&s989) {
        rt.tick();
        let s995 = r66(rt, i, &p994, a1, a2, &t991);
        acc992.add(s995);
      }
      acc992.done()
    };
    let s996 = zp::union(&s980, &s988);
    let res979 = s996;
    rt.leave();
    rt.keep(k978, &res979);
    res979
}

fn r62(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k997 = rt.key(62);
    k997.path(a0);
    k997.path(a1);
    k997.space(rt, b0);
    if let Some(v) = rt.look(&k997) {
        return v;
    }
    rt.enter();
    let s1000 = zp::res(b0, &i.l[1]);
    let p1005 = zp::cat_path(a0, &i.k[1]);
    let s999 = {
      let mut acc1003 = zp::Acc::new();
      for (h1001, t1002) in zp::groups(&s1000) {
        rt.tick();
        let s1006 = r57(rt, i, &p1005, a1, &t1002);
        acc1003.add(s1006);
      }
      acc1003.done()
    };
    let s1008 = zp::res(b0, &i.l[2]);
    let p1013 = zp::cat_path(a0, &i.k[2]);
    let s1007 = {
      let mut acc1011 = zp::Acc::new();
      for (h1009, t1010) in zp::groups(&s1008) {
        rt.tick();
        let s1014 = r67(rt, i, &p1013, a1, &t1010);
        acc1011.add(s1014);
      }
      acc1011.done()
    };
    let s1015 = zp::union(&s999, &s1007);
    let res998 = s1015;
    rt.leave();
    rt.keep(k997, &res998);
    res998
}

fn r63(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1016 = rt.key(63);
    k1016.path(a0);
    k1016.path(a1);
    k1016.path(a2);
    k1016.space(rt, b0);
    if let Some(v) = rt.look(&k1016) {
        return v;
    }
    rt.enter();
    let s1018 = zp::single(a1);
    let s1019 = zp::wrap(&s1018, &i.k[11]);
    let s1020 = zp::single(a2);
    let s1021 = zp::wrap(&s1020, &i.k[12]);
    let s1022 = zp::single(a0);
    let s1023 = zp::wrap(&s1022, &i.k[13]);
    let s1024 = zp::union_all(&[&i.l[11], &s1019, &s1021, &s1023]);
    let res1017 = s1024;
    rt.leave();
    rt.keep(k1016, &res1017);
    res1017
}

fn r64(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1025 = rt.key(64);
    k1025.path(a0);
    k1025.path(a1);
    k1025.path(a2);
    k1025.space(rt, b0);
    if let Some(v) = rt.look(&k1025) {
        return v;
    }
    rt.enter();
    let s1027 = zp::single(a1);
    let s1028 = zp::wrap(&s1027, &i.k[14]);
    let s1029 = zp::single(a2);
    let s1030 = zp::wrap(&s1029, &i.k[12]);
    let s1031 = zp::single(a0);
    let s1032 = zp::wrap(&s1031, &i.k[13]);
    let s1033 = zp::union_all(&[&i.l[12], &s1028, &s1030, &s1032]);
    let res1026 = s1033;
    rt.leave();
    rt.keep(k1025, &res1026);
    res1026
}

fn r65(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1034 = rt.key(65);
    k1034.path(a0);
    k1034.path(a1);
    k1034.path(a2);
    k1034.space(rt, b0);
    if let Some(v) = rt.look(&k1034) {
        return v;
    }
    rt.enter();
    let s1036 = zp::single(a1);
    let s1037 = zp::wrap(&s1036, &i.k[14]);
    let s1038 = zp::single(a2);
    let s1039 = zp::wrap(&s1038, &i.k[11]);
    let s1040 = zp::single(a0);
    let s1041 = zp::wrap(&s1040, &i.k[13]);
    let s1042 = zp::union_all(&[&i.l[13], &s1037, &s1039, &s1041]);
    let res1035 = s1042;
    rt.leave();
    rt.keep(k1034, &res1035);
    res1035
}

fn r66(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1043 = rt.key(66);
    k1043.path(a0);
    k1043.path(a1);
    k1043.path(a2);
    k1043.space(rt, b0);
    if let Some(v) = rt.look(&k1043) {
        return v;
    }
    rt.enter();
    let s1045 = zp::single(a2);
    let s1046 = zp::wrap(&s1045, &i.k[14]);
    let s1047 = zp::single(a1);
    let s1048 = zp::wrap(&s1047, &i.k[11]);
    let s1049 = zp::single(a0);
    let s1050 = zp::wrap(&s1049, &i.k[12]);
    let s1051 = zp::union_all(&[&i.l[14], &s1046, &s1048, &s1050]);
    let res1044 = s1051;
    rt.leave();
    rt.keep(k1043, &res1044);
    res1044
}

fn r67(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1052 = rt.key(67);
    k1052.path(a0);
    k1052.path(a1);
    k1052.space(rt, b0);
    if let Some(v) = rt.look(&k1052) {
        return v;
    }
    rt.enter();
    let s1054 = r68(rt, i, &i.k[0], b0);
    let s1055 = zp::raf(&i.l[15], &s1054);
    let s1056 = zp::union(&s1055, b0);
    let p1057 = zp::cat_path(a1, a0);
    let s1058 = zp::wrap(&s1056, &p1057);
    let res1053 = s1058;
    rt.leave();
    rt.keep(k1052, &res1053);
    res1053
}

fn r68(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1059 = rt.key(68);
    k1059.path(a0);
    k1059.space(rt, b0);
    if let Some(v) = rt.look(&k1059) {
        return v;
    }
    rt.enter();
    let s1062 = zp::res(b0, &i.l[1]);
    let p1067 = zp::cat_path(a0, &i.k[1]);
    let s1061 = {
      let mut acc1065 = zp::Acc::new();
      for (h1063, t1064) in zp::groups(&s1062) {
        rt.tick();
        let s1068 = r68(rt, i, &p1067, &t1064);
        acc1065.add(s1068);
      }
      acc1065.done()
    };
    let s1070 = zp::res(b0, &i.l[2]);
    let p1075 = zp::cat_path(a0, &i.k[2]);
    let s1069 = {
      let mut acc1073 = zp::Acc::new();
      for (h1071, t1072) in zp::groups(&s1070) {
        rt.tick();
        let s1076 = r69(rt, i, &p1075, &t1072);
        acc1073.add(s1076);
      }
      acc1073.done()
    };
    let s1077 = zp::union(&s1061, &s1069);
    let res1060 = s1077;
    rt.leave();
    rt.keep(k1059, &res1060);
    res1060
}

fn r69(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1078 = rt.key(69);
    k1078.path(a0);
    k1078.space(rt, b0);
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
        let s1087 = r68(rt, i, &p1086, &t1083);
        acc1084.add(s1087);
      }
      acc1084.done()
    };
    let s1089 = zp::res(b0, &i.l[2]);
    let p1094 = zp::cat_path(a0, &i.k[2]);
    let s1088 = {
      let mut acc1092 = zp::Acc::new();
      for (h1090, t1091) in zp::groups(&s1089) {
        rt.tick();
        let s1095 = r70(rt, i, &p1094, &t1091);
        acc1092.add(s1095);
      }
      acc1092.done()
    };
    let s1096 = zp::union(&s1080, &s1088);
    let res1079 = s1096;
    rt.leave();
    rt.keep(k1078, &res1079);
    res1079
}

fn r70(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s1099 = zp::single(a0);
    let res1098 = s1099;
    res1098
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
  zp::Program { key: "52f1c60494ff542d05ee", run: p0::run, consts: 15, lits: 16, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
