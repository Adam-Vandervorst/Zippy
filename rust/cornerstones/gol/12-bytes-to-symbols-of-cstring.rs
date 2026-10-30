// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key a91d14dbb7008bf9440c
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "43.65.6c.6c.00"
//   K[2] = "00"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 6 paths
//   L[2] = a literal, 7 paths
//   L[3] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--no-memo | --counts | --check]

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
        let mut k16 = rt.key(0xaf48d838b3213704);
        k16.byte(h12);
        k16.space(rt, &t13);
        k16.path(&p11);
        k16.hash(hs17);
        let r15 = match rt.look(&k16) {
          Some(v) => v,
          None => {
            let s18 = r3(rt, i, &p11, &t13, b1);
            let v = s18;
            rt.keep(k16, &v);
            v
          }
        };
        acc14.add(r15);
      }
      acc14.done()
    };
    let s20 = zp::raf(b0, &i.l[0]);
    let s19 = {
      let mut acc23 = zp::Acc::new();
      for (h21, t22) in zp::groups(&s20) {
        rt.tick();
        let mut k25 = rt.key(0x55ab8f6820ac4f82);
        k25.byte(h21);
        k25.space(rt, &t22);
        k25.path(a0);
        k25.hash(hs17);
        let r24 = match rt.look(&k25) {
          Some(v) => v,
          None => {
            let hp26 = [h21];
            let p27 = zp::cat_path(a0, &hp26);
            let s28 = r0(rt, i, &p27, &t22, b1);
            let v = s28;
            rt.keep(k25, &v);
            v
          }
        };
        acc23.add(r24);
      }
      acc23.done()
    };
    let s29 = zp::union(&s9, &s19);
    let res8 = s29;
    rt.leave();
    rt.keep(k7, &res8);
    res8
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k30 = rt.key(2);
    k30.path(a0);
    k30.space(rt, b0);
    if let Some(v) = rt.look(&k30) {
        return v;
    }
    rt.enter();
    let s33 = zp::res(b0, &i.l[0]);
    let p38 = zp::cat_path(a0, &i.k[2]);
    let s32 = {
      let mut acc36 = zp::Acc::new();
      for (h34, t35) in zp::groups(&s33) {
        rt.tick();
        let s39 = r4(rt, i, &p38, &t35);
        acc36.add(s39);
      }
      acc36.done()
    };
    let s41 = zp::raf(b0, &i.l[0]);
    let s40 = {
      let mut acc44 = zp::Acc::new();
      for (h42, t43) in zp::groups(&s41) {
        rt.tick();
        let hp46 = [h42];
        let p47 = zp::cat_path(a0, &hp46);
        let s48 = r1(rt, i, &p47, &t43);
        acc44.add(s48);
      }
      acc44.done()
    };
    let s49 = zp::union(&s32, &s40);
    let res31 = s49;
    rt.leave();
    rt.keep(k30, &res31);
    res31
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k50 = rt.key(3);
    k50.path(a0);
    k50.space(rt, b0);
    k50.space(rt, b1);
    if let Some(v) = rt.look(&k50) {
        return v;
    }
    rt.enter();
    let s53 = zp::res(b0, &i.l[0]);
    let p54 = zp::cat_path(a0, &i.k[2]);
    let hs60 = rt.token(b1);
    let s52 = {
      let mut acc57 = zp::Acc::new();
      for (h55, t56) in zp::groups(&s53) {
        rt.tick();
        let mut k59 = rt.key(0xe7e1f07e2fa2d462);
        k59.byte(h55);
        k59.space(rt, &t56);
        k59.path(&p54);
        k59.hash(hs60);
        let r58 = match rt.look(&k59) {
          Some(v) => v,
          None => {
            let s61 = r5(rt, i, &p54, &t56, b1);
            let v = s61;
            rt.keep(k59, &v);
            v
          }
        };
        acc57.add(r58);
      }
      acc57.done()
    };
    let s63 = zp::raf(b0, &i.l[0]);
    let s62 = {
      let mut acc66 = zp::Acc::new();
      for (h64, t65) in zp::groups(&s63) {
        rt.tick();
        let mut k68 = rt.key(0xf04e482c0bc0b4cc);
        k68.byte(h64);
        k68.space(rt, &t65);
        k68.path(a0);
        k68.hash(hs60);
        let r67 = match rt.look(&k68) {
          Some(v) => v,
          None => {
            let hp69 = [h64];
            let p70 = zp::cat_path(a0, &hp69);
            let s71 = r2(rt, i, &p70, &t65, b1);
            let v = s71;
            rt.keep(k68, &v);
            v
          }
        };
        acc66.add(r67);
      }
      acc66.done()
    };
    let s72 = zp::union(&s52, &s62);
    let res51 = s72;
    rt.leave();
    rt.keep(k50, &res51);
    res51
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k73 = rt.key(4);
    k73.path(a0);
    k73.space(rt, b0);
    k73.space(rt, b1);
    if let Some(v) = rt.look(&k73) {
        return v;
    }
    rt.enter();
    let s75 = r6(rt, i, &i.k[0], a0, b0, b1);
    let res74 = s75;
    rt.leave();
    rt.keep(k73, &res74);
    res74
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k76 = rt.key(5);
    k76.path(a0);
    k76.space(rt, b0);
    if let Some(v) = rt.look(&k76) {
        return v;
    }
    rt.enter();
    let s78 = r7(rt, i, &i.k[0], a0, b0);
    let res77 = s78;
    rt.leave();
    rt.keep(k76, &res77);
    res77
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k79 = rt.key(6);
    k79.path(a0);
    k79.space(rt, b0);
    k79.space(rt, b1);
    if let Some(v) = rt.look(&k79) {
        return v;
    }
    rt.enter();
    let s81 = r8(rt, i, &i.k[0], a0, b0, b1);
    let res80 = s81;
    rt.leave();
    rt.keep(k79, &res80);
    res80
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k82 = rt.key(7);
    k82.path(a0);
    k82.path(a1);
    k82.space(rt, b0);
    k82.space(rt, b1);
    if let Some(v) = rt.look(&k82) {
        return v;
    }
    rt.enter();
    let s85 = zp::res(b0, &i.l[0]);
    let p86 = zp::cat_path(a0, &i.k[2]);
    let hs92 = rt.token(b1);
    let s84 = {
      let mut acc89 = zp::Acc::new();
      for (h87, t88) in zp::groups(&s85) {
        rt.tick();
        let mut k91 = rt.key(0xfbdf6207e36dde54);
        k91.byte(h87);
        k91.space(rt, &t88);
        k91.path(&p86);
        k91.path(a1);
        k91.hash(hs92);
        let r90 = match rt.look(&k91) {
          Some(v) => v,
          None => {
            let s93 = r9(rt, i, &p86, a1, &t88, b1);
            let v = s93;
            rt.keep(k91, &v);
            v
          }
        };
        acc89.add(r90);
      }
      acc89.done()
    };
    let s95 = zp::raf(b0, &i.l[0]);
    let s94 = {
      let mut acc98 = zp::Acc::new();
      for (h96, t97) in zp::groups(&s95) {
        rt.tick();
        let mut k100 = rt.key(0xf354de5090be3599);
        k100.byte(h96);
        k100.space(rt, &t97);
        k100.path(a0);
        k100.path(a1);
        k100.hash(hs92);
        let r99 = match rt.look(&k100) {
          Some(v) => v,
          None => {
            let hp101 = [h96];
            let p102 = zp::cat_path(a0, &hp101);
            let s103 = r6(rt, i, &p102, a1, &t97, b1);
            let v = s103;
            rt.keep(k100, &v);
            v
          }
        };
        acc98.add(r99);
      }
      acc98.done()
    };
    let s104 = zp::union(&s84, &s94);
    let res83 = s104;
    rt.leave();
    rt.keep(k82, &res83);
    res83
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k105 = rt.key(8);
    k105.path(a0);
    k105.path(a1);
    k105.space(rt, b0);
    if let Some(v) = rt.look(&k105) {
        return v;
    }
    rt.enter();
    let s108 = zp::res(b0, &i.l[0]);
    let p113 = zp::cat_path(a0, &i.k[2]);
    let s107 = {
      let mut acc111 = zp::Acc::new();
      for (h109, t110) in zp::groups(&s108) {
        rt.tick();
        let s114 = r10(rt, i, &p113, a1, &t110);
        acc111.add(s114);
      }
      acc111.done()
    };
    let s116 = zp::raf(b0, &i.l[0]);
    let s115 = {
      let mut acc119 = zp::Acc::new();
      for (h117, t118) in zp::groups(&s116) {
        rt.tick();
        let hp121 = [h117];
        let p122 = zp::cat_path(a0, &hp121);
        let s123 = r7(rt, i, &p122, a1, &t118);
        acc119.add(s123);
      }
      acc119.done()
    };
    let s124 = zp::union(&s107, &s115);
    let res106 = s124;
    rt.leave();
    rt.keep(k105, &res106);
    res106
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k125 = rt.key(9);
    k125.path(a0);
    k125.path(a1);
    k125.space(rt, b0);
    k125.space(rt, b1);
    if let Some(v) = rt.look(&k125) {
        return v;
    }
    rt.enter();
    let s128 = zp::res(b0, &i.l[0]);
    let p129 = zp::cat_path(a0, &i.k[2]);
    let hs135 = rt.token(b1);
    let s127 = {
      let mut acc132 = zp::Acc::new();
      for (h130, t131) in zp::groups(&s128) {
        rt.tick();
        let mut k134 = rt.key(0x75fefe9f238a5c19);
        k134.byte(h130);
        k134.space(rt, &t131);
        k134.path(&p129);
        k134.path(a1);
        k134.hash(hs135);
        let r133 = match rt.look(&k134) {
          Some(v) => v,
          None => {
            let s136 = r11(rt, i, &p129, a1, &t131, b1);
            let v = s136;
            rt.keep(k134, &v);
            v
          }
        };
        acc132.add(r133);
      }
      acc132.done()
    };
    let s138 = zp::raf(b0, &i.l[0]);
    let s137 = {
      let mut acc141 = zp::Acc::new();
      for (h139, t140) in zp::groups(&s138) {
        rt.tick();
        let mut k143 = rt.key(0xd59e9bffef0dab78);
        k143.byte(h139);
        k143.space(rt, &t140);
        k143.path(a0);
        k143.path(a1);
        k143.hash(hs135);
        let r142 = match rt.look(&k143) {
          Some(v) => v,
          None => {
            let hp144 = [h139];
            let p145 = zp::cat_path(a0, &hp144);
            let s146 = r8(rt, i, &p145, a1, &t140, b1);
            let v = s146;
            rt.keep(k143, &v);
            v
          }
        };
        acc141.add(r142);
      }
      acc141.done()
    };
    let s147 = zp::union(&s127, &s137);
    let res126 = s147;
    rt.leave();
    rt.keep(k125, &res126);
    res126
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k148 = rt.key(10);
    k148.path(a0);
    k148.path(a1);
    k148.space(rt, b0);
    k148.space(rt, b1);
    if let Some(v) = rt.look(&k148) {
        return v;
    }
    rt.enter();
    let s150 = r12(rt, i, a1, a0);
    let s151 = zp::unwrap(b1, &i.k[1]);
    let s152 = zp::inter(&s150, &s151);
    let s153 = zp::range(&s152, 2, 3);
    let s154 = r13(rt, i, a1, a0, &s153);
    let s155 = zp::range(&s152, 3, 4);
    let s156 = r13(rt, i, a1, a0, &s155);
    let s157 = zp::sub(&s154, &s156);
    let res149 = s157;
    rt.leave();
    rt.keep(k148, &res149);
    res149
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k158 = rt.key(11);
    k158.path(a0);
    k158.path(a1);
    k158.space(rt, b0);
    if let Some(v) = rt.look(&k158) {
        return v;
    }
    rt.enter();
    let s160 = r12(rt, i, a1, a0);
    let res159 = s160;
    rt.leave();
    rt.keep(k158, &res159);
    res159
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k161 = rt.key(12);
    k161.path(a0);
    k161.path(a1);
    k161.space(rt, b0);
    k161.space(rt, b1);
    if let Some(v) = rt.look(&k161) {
        return v;
    }
    rt.enter();
    let s163 = r12(rt, i, a1, a0);
    let s164 = zp::unwrap(b1, &i.k[1]);
    let s165 = zp::inter(&s163, &s164);
    let s166 = zp::range(&s165, 3, 4);
    let s167 = r13(rt, i, a1, a0, &s166);
    let s168 = zp::range(&s165, 4, 5);
    let s169 = r13(rt, i, a1, a0, &s168);
    let s170 = zp::sub(&s167, &s169);
    let res162 = s170;
    rt.leave();
    rt.keep(k161, &res162);
    res162
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8]) -> zp::Space {
    let mut k171 = rt.key(13);
    k171.path(a0);
    k171.path(a1);
    if let Some(v) = rt.look(&k171) {
        return v;
    }
    rt.enter();
    let s173 = zp::unwrap(&i.l[1], a0);
    let s174 = zp::unwrap(&i.l[1], a1);
    let s175 = zp::cat(&s173, &s174);
    let s176 = zp::unwrap(&i.l[2], a1);
    let s177 = zp::cat(&s173, &s176);
    let s178 = zp::unwrap(&i.l[3], a1);
    let s179 = zp::cat(&s173, &s178);
    let s180 = zp::unwrap(&i.l[2], a0);
    let s181 = zp::cat(&s180, &s174);
    let s182 = zp::cat(&s180, &s176);
    let s183 = zp::cat(&s180, &s178);
    let s184 = zp::unwrap(&i.l[3], a0);
    let s185 = zp::cat(&s184, &s174);
    let s186 = zp::cat(&s184, &s176);
    let s187 = zp::cat(&s184, &s178);
    let s188 = zp::union_all(&[&s175, &s177, &s179, &s181, &s182, &s183, &s185, &s186, &s187]);
    let s189 = zp::single(a1);
    let s190 = zp::wrap(&s189, a0);
    let s191 = zp::sub(&s188, &s190);
    let res172 = s191;
    rt.leave();
    rt.keep(k171, &res172);
    res172
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k192 = rt.key(14);
    k192.path(a0);
    k192.path(a1);
    k192.space(rt, b0);
    if let Some(v) = rt.look(&k192) {
        return v;
    }
    rt.enter();
    let s195 = zp::res(b0, &i.l[0]);
    let p200 = zp::cat_path(a0, a1);
    let s194 = {
      let mut acc198 = zp::Acc::new();
      for (h196, t197) in zp::groups(&s195) {
        rt.tick();
        let s201 = zp::single(&p200);
        acc198.add(s201);
      }
      acc198.done()
    };
    let s203 = zp::raf(b0, &i.l[0]);
    let s202 = {
      let mut acc206 = zp::Acc::new();
      for (h204, t205) in zp::groups(&s203) {
        rt.tick();
        let mut k208 = rt.key(0xa4a074e048251d3c);
        k208.byte(h204);
        k208.space(rt, &t205);
        k208.path(a0);
        k208.path(a1);
        let r207 = match rt.look(&k208) {
          Some(v) => v,
          None => {
            let s209 = r13(rt, i, a0, a1, &t205);
            let v = s209;
            rt.keep(k208, &v);
            v
          }
        };
        acc206.add(r207);
      }
      acc206.done()
    };
    let s210 = zp::union(&s194, &s202);
    let res193 = s210;
    rt.leave();
    rt.keep(k192, &res193);
    res193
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
// inputs: K 3, L 4, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "a91d14dbb7008bf9440c", run: p0::run, consts: 3, lits: 4, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
