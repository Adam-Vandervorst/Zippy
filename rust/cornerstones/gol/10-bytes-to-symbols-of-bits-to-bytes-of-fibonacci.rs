// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 69eed6462e80b8ac76b2
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "01.01"
//   K[2] = "00"
//   K[3] = "01"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 6 paths
//   L[3] = a literal, 7 paths
//   L[4] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k7 = rt.key(1);
    k7.path(a0);
    k7.space(rt, b0);
    k7.space(rt, b1);
    if let Some(v) = rt.look(&k7) {
        return v;
    }
    rt.enter();
    let s10 = zp::res(b0, &i.l[0]);
    let p11 = zp::cat_path(a0, &i.k[2]);
    let hs17 = rt.token(b1);
    let s9 = {
      let mut acc14 = zp::Acc::new();
      for (h12, t13) in zp::groups(&s10) {
        rt.tick();
        let mut k16 = rt.key(0x7fc723bda7f3936d);
        k16.byte(h12);
        k16.space(rt, &t13);
        k16.path(&p11);
        k16.hash(hs17);
        let r15 = match rt.look(&k16) {
          Some(v) => v,
          None => {
            let s18 = r0(rt, i, &p11, &t13, b1);
            let v = s18;
            rt.keep(k16, &v);
            v
          }
        };
        acc14.add(r15);
      }
      acc14.done()
    };
    let s20 = zp::res(b0, &i.l[1]);
    let p21 = zp::cat_path(a0, &i.k[3]);
    let s19 = {
      let mut acc24 = zp::Acc::new();
      for (h22, t23) in zp::groups(&s20) {
        rt.tick();
        let mut k26 = rt.key(0x8dbccd27bbf519b4);
        k26.byte(h22);
        k26.space(rt, &t23);
        k26.path(&p21);
        k26.hash(hs17);
        let r25 = match rt.look(&k26) {
          Some(v) => v,
          None => {
            let s27 = r3(rt, i, &p21, &t23, b1);
            let v = s27;
            rt.keep(k26, &v);
            v
          }
        };
        acc24.add(r25);
      }
      acc24.done()
    };
    let s28 = zp::union(&s9, &s19);
    let res8 = s28;
    rt.leave();
    rt.keep(k7, &res8);
    res8
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k29 = rt.key(2);
    k29.path(a0);
    k29.space(rt, b0);
    if let Some(v) = rt.look(&k29) {
        return v;
    }
    rt.enter();
    let s32 = zp::res(b0, &i.l[0]);
    let p37 = zp::cat_path(a0, &i.k[2]);
    let s31 = {
      let mut acc35 = zp::Acc::new();
      for (h33, t34) in zp::groups(&s32) {
        rt.tick();
        let s38 = r1(rt, i, &p37, &t34);
        acc35.add(s38);
      }
      acc35.done()
    };
    let s40 = zp::res(b0, &i.l[1]);
    let p45 = zp::cat_path(a0, &i.k[3]);
    let s39 = {
      let mut acc43 = zp::Acc::new();
      for (h41, t42) in zp::groups(&s40) {
        rt.tick();
        let s46 = r4(rt, i, &p45, &t42);
        acc43.add(s46);
      }
      acc43.done()
    };
    let s47 = zp::union(&s31, &s39);
    let res30 = s47;
    rt.leave();
    rt.keep(k29, &res30);
    res30
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k48 = rt.key(3);
    k48.path(a0);
    k48.space(rt, b0);
    k48.space(rt, b1);
    if let Some(v) = rt.look(&k48) {
        return v;
    }
    rt.enter();
    let s51 = zp::res(b0, &i.l[0]);
    let p52 = zp::cat_path(a0, &i.k[2]);
    let hs58 = rt.token(b1);
    let s50 = {
      let mut acc55 = zp::Acc::new();
      for (h53, t54) in zp::groups(&s51) {
        rt.tick();
        let mut k57 = rt.key(0x60af6e9f3c3d8c97);
        k57.byte(h53);
        k57.space(rt, &t54);
        k57.path(&p52);
        k57.hash(hs58);
        let r56 = match rt.look(&k57) {
          Some(v) => v,
          None => {
            let s59 = r2(rt, i, &p52, &t54, b1);
            let v = s59;
            rt.keep(k57, &v);
            v
          }
        };
        acc55.add(r56);
      }
      acc55.done()
    };
    let s61 = zp::res(b0, &i.l[1]);
    let p62 = zp::cat_path(a0, &i.k[3]);
    let s60 = {
      let mut acc65 = zp::Acc::new();
      for (h63, t64) in zp::groups(&s61) {
        rt.tick();
        let mut k67 = rt.key(0xcd1839ef48b0e0dd);
        k67.byte(h63);
        k67.space(rt, &t64);
        k67.path(&p62);
        k67.hash(hs58);
        let r66 = match rt.look(&k67) {
          Some(v) => v,
          None => {
            let s68 = r5(rt, i, &p62, &t64, b1);
            let v = s68;
            rt.keep(k67, &v);
            v
          }
        };
        acc65.add(r66);
      }
      acc65.done()
    };
    let s69 = zp::union(&s50, &s60);
    let res49 = s69;
    rt.leave();
    rt.keep(k48, &res49);
    res49
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k70 = rt.key(4);
    k70.path(a0);
    k70.space(rt, b0);
    k70.space(rt, b1);
    if let Some(v) = rt.look(&k70) {
        return v;
    }
    rt.enter();
    let s73 = zp::res(b0, &i.l[0]);
    let p74 = zp::cat_path(a0, &i.k[2]);
    let hs80 = rt.token(b1);
    let s72 = {
      let mut acc77 = zp::Acc::new();
      for (h75, t76) in zp::groups(&s73) {
        rt.tick();
        let mut k79 = rt.key(0xbf32138f5bdcbf94);
        k79.byte(h75);
        k79.space(rt, &t76);
        k79.path(&p74);
        k79.hash(hs80);
        let r78 = match rt.look(&k79) {
          Some(v) => v,
          None => {
            let s81 = r0(rt, i, &p74, &t76, b1);
            let v = s81;
            rt.keep(k79, &v);
            v
          }
        };
        acc77.add(r78);
      }
      acc77.done()
    };
    let s83 = zp::res(b0, &i.l[1]);
    let p84 = zp::cat_path(a0, &i.k[3]);
    let s82 = {
      let mut acc87 = zp::Acc::new();
      for (h85, t86) in zp::groups(&s83) {
        rt.tick();
        let mut k89 = rt.key(0x82957a0ade940c1c);
        k89.byte(h85);
        k89.space(rt, &t86);
        k89.path(&p84);
        k89.hash(hs80);
        let r88 = match rt.look(&k89) {
          Some(v) => v,
          None => {
            let s90 = r6(rt, i, &p84, &t86, b1);
            let v = s90;
            rt.keep(k89, &v);
            v
          }
        };
        acc87.add(r88);
      }
      acc87.done()
    };
    let s91 = zp::union(&s72, &s82);
    let res71 = s91;
    rt.leave();
    rt.keep(k70, &res71);
    res71
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k92 = rt.key(5);
    k92.path(a0);
    k92.space(rt, b0);
    if let Some(v) = rt.look(&k92) {
        return v;
    }
    rt.enter();
    let s95 = zp::res(b0, &i.l[0]);
    let p100 = zp::cat_path(a0, &i.k[2]);
    let s94 = {
      let mut acc98 = zp::Acc::new();
      for (h96, t97) in zp::groups(&s95) {
        rt.tick();
        let s101 = r1(rt, i, &p100, &t97);
        acc98.add(s101);
      }
      acc98.done()
    };
    let s103 = zp::res(b0, &i.l[1]);
    let p108 = zp::cat_path(a0, &i.k[3]);
    let s102 = {
      let mut acc106 = zp::Acc::new();
      for (h104, t105) in zp::groups(&s103) {
        rt.tick();
        let s109 = r7(rt, i, &p108, &t105);
        acc106.add(s109);
      }
      acc106.done()
    };
    let s110 = zp::union(&s94, &s102);
    let res93 = s110;
    rt.leave();
    rt.keep(k92, &res93);
    res93
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k111 = rt.key(6);
    k111.path(a0);
    k111.space(rt, b0);
    k111.space(rt, b1);
    if let Some(v) = rt.look(&k111) {
        return v;
    }
    rt.enter();
    let s114 = zp::res(b0, &i.l[0]);
    let p115 = zp::cat_path(a0, &i.k[2]);
    let hs121 = rt.token(b1);
    let s113 = {
      let mut acc118 = zp::Acc::new();
      for (h116, t117) in zp::groups(&s114) {
        rt.tick();
        let mut k120 = rt.key(0xf8293a5f7a53c94c);
        k120.byte(h116);
        k120.space(rt, &t117);
        k120.path(&p115);
        k120.hash(hs121);
        let r119 = match rt.look(&k120) {
          Some(v) => v,
          None => {
            let s122 = r2(rt, i, &p115, &t117, b1);
            let v = s122;
            rt.keep(k120, &v);
            v
          }
        };
        acc118.add(r119);
      }
      acc118.done()
    };
    let s124 = zp::res(b0, &i.l[1]);
    let p125 = zp::cat_path(a0, &i.k[3]);
    let s123 = {
      let mut acc128 = zp::Acc::new();
      for (h126, t127) in zp::groups(&s124) {
        rt.tick();
        let mut k130 = rt.key(0x4ef991ae3df8ae54);
        k130.byte(h126);
        k130.space(rt, &t127);
        k130.path(&p125);
        k130.hash(hs121);
        let r129 = match rt.look(&k130) {
          Some(v) => v,
          None => {
            let s131 = r8(rt, i, &p125, &t127, b1);
            let v = s131;
            rt.keep(k130, &v);
            v
          }
        };
        acc128.add(r129);
      }
      acc128.done()
    };
    let s132 = zp::union(&s113, &s123);
    let res112 = s132;
    rt.leave();
    rt.keep(k111, &res112);
    res112
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k133 = rt.key(7);
    k133.path(a0);
    k133.space(rt, b0);
    k133.space(rt, b1);
    if let Some(v) = rt.look(&k133) {
        return v;
    }
    rt.enter();
    let s135 = r9(rt, i, &i.k[0], a0, b0, b1);
    let res134 = s135;
    rt.leave();
    rt.keep(k133, &res134);
    res134
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k136 = rt.key(8);
    k136.path(a0);
    k136.space(rt, b0);
    if let Some(v) = rt.look(&k136) {
        return v;
    }
    rt.enter();
    let s138 = r10(rt, i, &i.k[0], a0, b0);
    let res137 = s138;
    rt.leave();
    rt.keep(k136, &res137);
    res137
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k139 = rt.key(9);
    k139.path(a0);
    k139.space(rt, b0);
    k139.space(rt, b1);
    if let Some(v) = rt.look(&k139) {
        return v;
    }
    rt.enter();
    let s141 = r11(rt, i, &i.k[0], a0, b0, b1);
    let res140 = s141;
    rt.leave();
    rt.keep(k139, &res140);
    res140
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k142 = rt.key(10);
    k142.path(a0);
    k142.path(a1);
    k142.space(rt, b0);
    k142.space(rt, b1);
    if let Some(v) = rt.look(&k142) {
        return v;
    }
    rt.enter();
    let s145 = zp::res(b0, &i.l[0]);
    let p146 = zp::cat_path(a0, &i.k[2]);
    let hs152 = rt.token(b1);
    let s144 = {
      let mut acc149 = zp::Acc::new();
      for (h147, t148) in zp::groups(&s145) {
        rt.tick();
        let mut k151 = rt.key(0xf938c1af9c6b196f);
        k151.byte(h147);
        k151.space(rt, &t148);
        k151.path(&p146);
        k151.path(a1);
        k151.hash(hs152);
        let r150 = match rt.look(&k151) {
          Some(v) => v,
          None => {
            let s153 = r9(rt, i, &p146, a1, &t148, b1);
            let v = s153;
            rt.keep(k151, &v);
            v
          }
        };
        acc149.add(r150);
      }
      acc149.done()
    };
    let s155 = zp::res(b0, &i.l[1]);
    let p156 = zp::cat_path(a0, &i.k[3]);
    let s154 = {
      let mut acc159 = zp::Acc::new();
      for (h157, t158) in zp::groups(&s155) {
        rt.tick();
        let mut k161 = rt.key(0x24ddfbb73ed220e5);
        k161.byte(h157);
        k161.space(rt, &t158);
        k161.path(&p156);
        k161.path(a1);
        k161.hash(hs152);
        let r160 = match rt.look(&k161) {
          Some(v) => v,
          None => {
            let s162 = r12(rt, i, &p156, a1, &t158, b1);
            let v = s162;
            rt.keep(k161, &v);
            v
          }
        };
        acc159.add(r160);
      }
      acc159.done()
    };
    let s163 = zp::union(&s144, &s154);
    let res143 = s163;
    rt.leave();
    rt.keep(k142, &res143);
    res143
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k164 = rt.key(11);
    k164.path(a0);
    k164.path(a1);
    k164.space(rt, b0);
    if let Some(v) = rt.look(&k164) {
        return v;
    }
    rt.enter();
    let s167 = zp::res(b0, &i.l[0]);
    let p172 = zp::cat_path(a0, &i.k[2]);
    let s166 = {
      let mut acc170 = zp::Acc::new();
      for (h168, t169) in zp::groups(&s167) {
        rt.tick();
        let s173 = r10(rt, i, &p172, a1, &t169);
        acc170.add(s173);
      }
      acc170.done()
    };
    let s175 = zp::res(b0, &i.l[1]);
    let p180 = zp::cat_path(a0, &i.k[3]);
    let s174 = {
      let mut acc178 = zp::Acc::new();
      for (h176, t177) in zp::groups(&s175) {
        rt.tick();
        let s181 = r13(rt, i, &p180, a1, &t177);
        acc178.add(s181);
      }
      acc178.done()
    };
    let s182 = zp::union(&s166, &s174);
    let res165 = s182;
    rt.leave();
    rt.keep(k164, &res165);
    res165
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k183 = rt.key(12);
    k183.path(a0);
    k183.path(a1);
    k183.space(rt, b0);
    k183.space(rt, b1);
    if let Some(v) = rt.look(&k183) {
        return v;
    }
    rt.enter();
    let s186 = zp::res(b0, &i.l[0]);
    let p187 = zp::cat_path(a0, &i.k[2]);
    let hs193 = rt.token(b1);
    let s185 = {
      let mut acc190 = zp::Acc::new();
      for (h188, t189) in zp::groups(&s186) {
        rt.tick();
        let mut k192 = rt.key(0xdee086b947d032e9);
        k192.byte(h188);
        k192.space(rt, &t189);
        k192.path(&p187);
        k192.path(a1);
        k192.hash(hs193);
        let r191 = match rt.look(&k192) {
          Some(v) => v,
          None => {
            let s194 = r11(rt, i, &p187, a1, &t189, b1);
            let v = s194;
            rt.keep(k192, &v);
            v
          }
        };
        acc190.add(r191);
      }
      acc190.done()
    };
    let s196 = zp::res(b0, &i.l[1]);
    let p197 = zp::cat_path(a0, &i.k[3]);
    let s195 = {
      let mut acc200 = zp::Acc::new();
      for (h198, t199) in zp::groups(&s196) {
        rt.tick();
        let mut k202 = rt.key(0x0a85c0c0ea373a5f);
        k202.byte(h198);
        k202.space(rt, &t199);
        k202.path(&p197);
        k202.path(a1);
        k202.hash(hs193);
        let r201 = match rt.look(&k202) {
          Some(v) => v,
          None => {
            let s203 = r14(rt, i, &p197, a1, &t199, b1);
            let v = s203;
            rt.keep(k202, &v);
            v
          }
        };
        acc200.add(r201);
      }
      acc200.done()
    };
    let s204 = zp::union(&s185, &s195);
    let res184 = s204;
    rt.leave();
    rt.keep(k183, &res184);
    res184
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k205 = rt.key(13);
    k205.path(a0);
    k205.path(a1);
    k205.space(rt, b0);
    k205.space(rt, b1);
    if let Some(v) = rt.look(&k205) {
        return v;
    }
    rt.enter();
    let s208 = zp::res(b0, &i.l[0]);
    let p209 = zp::cat_path(a0, &i.k[2]);
    let hs215 = rt.token(b1);
    let s207 = {
      let mut acc212 = zp::Acc::new();
      for (h210, t211) in zp::groups(&s208) {
        rt.tick();
        let mut k214 = rt.key(0xaac84640428445c5);
        k214.byte(h210);
        k214.space(rt, &t211);
        k214.path(&p209);
        k214.path(a1);
        k214.hash(hs215);
        let r213 = match rt.look(&k214) {
          Some(v) => v,
          None => {
            let s216 = r9(rt, i, &p209, a1, &t211, b1);
            let v = s216;
            rt.keep(k214, &v);
            v
          }
        };
        acc212.add(r213);
      }
      acc212.done()
    };
    let s218 = zp::res(b0, &i.l[1]);
    let p219 = zp::cat_path(a0, &i.k[3]);
    let s217 = {
      let mut acc222 = zp::Acc::new();
      for (h220, t221) in zp::groups(&s218) {
        rt.tick();
        let mut k224 = rt.key(0x4208918fcdb5144d);
        k224.byte(h220);
        k224.space(rt, &t221);
        k224.path(&p219);
        k224.path(a1);
        k224.hash(hs215);
        let r223 = match rt.look(&k224) {
          Some(v) => v,
          None => {
            let s225 = r15(rt, i, &p219, a1, &t221, b1);
            let v = s225;
            rt.keep(k224, &v);
            v
          }
        };
        acc222.add(r223);
      }
      acc222.done()
    };
    let s226 = zp::union(&s207, &s217);
    let res206 = s226;
    rt.leave();
    rt.keep(k205, &res206);
    res206
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k227 = rt.key(14);
    k227.path(a0);
    k227.path(a1);
    k227.space(rt, b0);
    if let Some(v) = rt.look(&k227) {
        return v;
    }
    rt.enter();
    let s230 = zp::res(b0, &i.l[0]);
    let p235 = zp::cat_path(a0, &i.k[2]);
    let s229 = {
      let mut acc233 = zp::Acc::new();
      for (h231, t232) in zp::groups(&s230) {
        rt.tick();
        let s236 = r10(rt, i, &p235, a1, &t232);
        acc233.add(s236);
      }
      acc233.done()
    };
    let s238 = zp::res(b0, &i.l[1]);
    let p243 = zp::cat_path(a0, &i.k[3]);
    let s237 = {
      let mut acc241 = zp::Acc::new();
      for (h239, t240) in zp::groups(&s238) {
        rt.tick();
        let s244 = r16(rt, i, &p243, a1, &t240);
        acc241.add(s244);
      }
      acc241.done()
    };
    let s245 = zp::union(&s229, &s237);
    let res228 = s245;
    rt.leave();
    rt.keep(k227, &res228);
    res228
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k246 = rt.key(15);
    k246.path(a0);
    k246.path(a1);
    k246.space(rt, b0);
    k246.space(rt, b1);
    if let Some(v) = rt.look(&k246) {
        return v;
    }
    rt.enter();
    let s249 = zp::res(b0, &i.l[0]);
    let p250 = zp::cat_path(a0, &i.k[2]);
    let hs256 = rt.token(b1);
    let s248 = {
      let mut acc253 = zp::Acc::new();
      for (h251, t252) in zp::groups(&s249) {
        rt.tick();
        let mut k255 = rt.key(0x90700b49ede95f3f);
        k255.byte(h251);
        k255.space(rt, &t252);
        k255.path(&p250);
        k255.path(a1);
        k255.hash(hs256);
        let r254 = match rt.look(&k255) {
          Some(v) => v,
          None => {
            let s257 = r11(rt, i, &p250, a1, &t252, b1);
            let v = s257;
            rt.keep(k255, &v);
            v
          }
        };
        acc253.add(r254);
      }
      acc253.done()
    };
    let s259 = zp::res(b0, &i.l[1]);
    let p260 = zp::cat_path(a0, &i.k[3]);
    let s258 = {
      let mut acc263 = zp::Acc::new();
      for (h261, t262) in zp::groups(&s259) {
        rt.tick();
        let mut k265 = rt.key(0x7906aa5b6ec74a47);
        k265.byte(h261);
        k265.space(rt, &t262);
        k265.path(&p260);
        k265.path(a1);
        k265.hash(hs256);
        let r264 = match rt.look(&k265) {
          Some(v) => v,
          None => {
            let s266 = r17(rt, i, &p260, a1, &t262, b1);
            let v = s266;
            rt.keep(k265, &v);
            v
          }
        };
        acc263.add(r264);
      }
      acc263.done()
    };
    let s267 = zp::union(&s248, &s258);
    let res247 = s267;
    rt.leave();
    rt.keep(k246, &res247);
    res247
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k268 = rt.key(16);
    k268.path(a0);
    k268.path(a1);
    k268.space(rt, b0);
    k268.space(rt, b1);
    if let Some(v) = rt.look(&k268) {
        return v;
    }
    rt.enter();
    let s270 = r18(rt, i, a1, a0);
    let s271 = zp::unwrap(b1, &i.k[1]);
    let s272 = zp::inter(&s270, &s271);
    let s273 = zp::range(&s272, 2, 3);
    let s274 = r19(rt, i, a1, a0, &s273);
    let s275 = zp::range(&s272, 3, 4);
    let s276 = r19(rt, i, a1, a0, &s275);
    let s277 = zp::sub(&s274, &s276);
    let res269 = s277;
    rt.leave();
    rt.keep(k268, &res269);
    res269
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k278 = rt.key(17);
    k278.path(a0);
    k278.path(a1);
    k278.space(rt, b0);
    if let Some(v) = rt.look(&k278) {
        return v;
    }
    rt.enter();
    let s280 = r18(rt, i, a1, a0);
    let res279 = s280;
    rt.leave();
    rt.keep(k278, &res279);
    res279
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k281 = rt.key(18);
    k281.path(a0);
    k281.path(a1);
    k281.space(rt, b0);
    k281.space(rt, b1);
    if let Some(v) = rt.look(&k281) {
        return v;
    }
    rt.enter();
    let s283 = r18(rt, i, a1, a0);
    let s284 = zp::unwrap(b1, &i.k[1]);
    let s285 = zp::inter(&s283, &s284);
    let s286 = zp::range(&s285, 3, 4);
    let s287 = r19(rt, i, a1, a0, &s286);
    let s288 = zp::range(&s285, 4, 5);
    let s289 = r19(rt, i, a1, a0, &s288);
    let s290 = zp::sub(&s287, &s289);
    let res282 = s290;
    rt.leave();
    rt.keep(k281, &res282);
    res282
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8]) -> zp::Space {
    let mut k291 = rt.key(19);
    k291.path(a0);
    k291.path(a1);
    if let Some(v) = rt.look(&k291) {
        return v;
    }
    rt.enter();
    let s293 = zp::unwrap(&i.l[2], a0);
    let s294 = zp::unwrap(&i.l[2], a1);
    let s295 = zp::cat(&s293, &s294);
    let s296 = zp::unwrap(&i.l[3], a1);
    let s297 = zp::cat(&s293, &s296);
    let s298 = zp::unwrap(&i.l[4], a1);
    let s299 = zp::cat(&s293, &s298);
    let s300 = zp::unwrap(&i.l[3], a0);
    let s301 = zp::cat(&s300, &s294);
    let s302 = zp::cat(&s300, &s296);
    let s303 = zp::cat(&s300, &s298);
    let s304 = zp::unwrap(&i.l[4], a0);
    let s305 = zp::cat(&s304, &s294);
    let s306 = zp::cat(&s304, &s296);
    let s307 = zp::cat(&s304, &s298);
    let s308 = zp::union_all(&[&s295, &s297, &s299, &s301, &s302, &s303, &s305, &s306, &s307]);
    let s309 = zp::single(a1);
    let s310 = zp::wrap(&s309, a0);
    let s311 = zp::sub(&s308, &s310);
    let res292 = s311;
    rt.leave();
    rt.keep(k291, &res292);
    res292
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k312 = rt.key(20);
    k312.path(a0);
    k312.path(a1);
    k312.space(rt, b0);
    if let Some(v) = rt.look(&k312) {
        return v;
    }
    rt.enter();
    let s315 = zp::res(b0, &i.l[0]);
    let s314 = {
      let mut acc318 = zp::Acc::new();
      for (h316, t317) in zp::groups(&s315) {
        rt.tick();
        let mut k320 = rt.key(0xa47da14cd6d18dc5);
        k320.byte(h316);
        k320.space(rt, &t317);
        k320.path(a0);
        k320.path(a1);
        let r319 = match rt.look(&k320) {
          Some(v) => v,
          None => {
            let s321 = r19(rt, i, a0, a1, &t317);
            let v = s321;
            rt.keep(k320, &v);
            v
          }
        };
        acc318.add(r319);
      }
      acc318.done()
    };
    let s323 = zp::res(b0, &i.l[1]);
    let s322 = {
      let mut acc326 = zp::Acc::new();
      for (h324, t325) in zp::groups(&s323) {
        rt.tick();
        let mut k328 = rt.key(0xb8e3b19f35c4bcdd);
        k328.byte(h324);
        k328.space(rt, &t325);
        k328.path(a0);
        k328.path(a1);
        let r327 = match rt.look(&k328) {
          Some(v) => v,
          None => {
            let s329 = r20(rt, i, a0, a1, &t325);
            let v = s329;
            rt.keep(k328, &v);
            v
          }
        };
        acc326.add(r327);
      }
      acc326.done()
    };
    let s330 = zp::union(&s314, &s322);
    let res313 = s330;
    rt.leave();
    rt.keep(k312, &res313);
    res313
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k331 = rt.key(21);
    k331.path(a0);
    k331.path(a1);
    k331.space(rt, b0);
    if let Some(v) = rt.look(&k331) {
        return v;
    }
    rt.enter();
    let s334 = zp::res(b0, &i.l[0]);
    let s333 = {
      let mut acc337 = zp::Acc::new();
      for (h335, t336) in zp::groups(&s334) {
        rt.tick();
        let mut k339 = rt.key(0x425bb304832c87eb);
        k339.byte(h335);
        k339.space(rt, &t336);
        k339.path(a0);
        k339.path(a1);
        let r338 = match rt.look(&k339) {
          Some(v) => v,
          None => {
            let s340 = r19(rt, i, a0, a1, &t336);
            let v = s340;
            rt.keep(k339, &v);
            v
          }
        };
        acc337.add(r338);
      }
      acc337.done()
    };
    let s342 = zp::res(b0, &i.l[1]);
    let p347 = zp::cat_path(a0, a1);
    let s341 = {
      let mut acc345 = zp::Acc::new();
      for (h343, t344) in zp::groups(&s342) {
        rt.tick();
        let s348 = zp::single(&p347);
        acc345.add(s348);
      }
      acc345.done()
    };
    let s349 = zp::union(&s333, &s341);
    let res332 = s349;
    rt.leave();
    rt.keep(k331, &res332);
    res332
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], &i.k[1]);
    let s2 = r0(rt, i, &i.k[0], &s1, &i.m[0]);
    let s3 = r1(rt, i, &i.k[0], &s1);
    let s4 = r2(rt, i, &i.k[0], &s3, &i.m[0]);
    let s5 = zp::union(&s2, &s4);
    let s6 = zp::wrap(&s5, &i.k[1]);
    s6
}
// inputs: K 4, L 5, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "69eed6462e80b8ac76b2", run: p0::run, consts: 4, lits: 5, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
