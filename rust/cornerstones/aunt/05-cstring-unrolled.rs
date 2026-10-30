// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key f91d965cb7c5f96b01ed
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00"
//   K[2] = "41.75.6e.74.00"
//   K[3] = "70.61.72.65.6e.74.00"
//   K[4] = "63.68.69.6c.64.00"
//   K[5] = "66.65.6d.61.6c.65.00"
//   L[0] = a literal, 1 paths
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k20 = rt.key(1);
    k20.path(a0);
    k20.space(rt, b0);
    k20.space(rt, b1);
    if let Some(v) = rt.look(&k20) {
        return v;
    }
    rt.enter();
    let s23 = zp::unwrap(b1, &i.k[3]);
    let s25 = zp::unwrap(b1, &i.k[4]);
    let p26 = zp::cat_path(&i.k[4], a0);
    let s27 = zp::unwrap(b1, &p26);
    let s28 = zp::res(&s25, &s27);
    let s29 = zp::res(&s28, &i.l[0]);
    let s24 = zp::tails_union(&s29);
    let s31 = zp::raf(&s28, &i.l[0]);
    let s30 = {
      let mut acc34 = zp::Acc::new();
      for (h32, t33) in zp::groups(&s31) {
        rt.tick();
        let s36 = r2(rt, i, &t33);
        acc34.add(s36);
      }
      acc34.done()
    };
    let s37 = zp::union(&s24, &s30);
    let s38 = zp::res(&s23, &s37);
    let s39 = zp::res(&s38, &i.l[0]);
    let s22 = zp::tails_union(&s39);
    let s41 = zp::raf(&s38, &i.l[0]);
    let s40 = {
      let mut acc44 = zp::Acc::new();
      for (h42, t43) in zp::groups(&s41) {
        rt.tick();
        let s46 = r2(rt, i, &t43);
        acc44.add(s46);
      }
      acc44.done()
    };
    let s47 = zp::union(&s22, &s40);
    let s48 = zp::sub(&s47, &s27);
    let s49 = zp::unwrap(b1, &i.k[5]);
    let s50 = zp::inter(&s48, &s49);
    let s51 = zp::wrap(&s50, a0);
    let res21 = s51;
    rt.leave();
    rt.keep(k20, &res21);
    res21
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k52 = rt.key(2);
    k52.path(a0);
    k52.space(rt, b0);
    k52.space(rt, b1);
    if let Some(v) = rt.look(&k52) {
        return v;
    }
    rt.enter();
    let s55 = zp::res(b0, &i.l[0]);
    let p60 = zp::cat_path(a0, &i.k[1]);
    let s54 = {
      let mut acc58 = zp::Acc::new();
      for (h56, t57) in zp::groups(&s55) {
        rt.tick();
        let s61 = r0(rt, i, &p60, &t57, b1);
        acc58.add(s61);
      }
      acc58.done()
    };
    let s63 = zp::raf(b0, &i.l[0]);
    let s62 = {
      let mut acc66 = zp::Acc::new();
      for (h64, t65) in zp::groups(&s63) {
        rt.tick();
        let hp68 = [h64];
        let p69 = zp::cat_path(a0, &hp68);
        let s70 = r3(rt, i, &p69, &t65, b1);
        acc66.add(s70);
      }
      acc66.done()
    };
    let s71 = zp::union(&s54, &s62);
    let res53 = s71;
    rt.leave();
    rt.keep(k52, &res53);
    res53
}

fn r2(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k72 = rt.key(3);
    k72.space(rt, b0);
    if let Some(v) = rt.look(&k72) {
        return v;
    }
    rt.enter();
    let s75 = zp::res(b0, &i.l[0]);
    let s74 = zp::tails_union(&s75);
    let s77 = zp::raf(b0, &i.l[0]);
    let s76 = {
      let mut acc80 = zp::Acc::new();
      for (h78, t79) in zp::groups(&s77) {
        rt.tick();
        let s82 = r4(rt, i, &t79);
        acc80.add(s82);
      }
      acc80.done()
    };
    let s83 = zp::union(&s74, &s76);
    let res73 = s83;
    rt.leave();
    rt.keep(k72, &res73);
    res73
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k84 = rt.key(4);
    k84.path(a0);
    k84.space(rt, b0);
    k84.space(rt, b1);
    if let Some(v) = rt.look(&k84) {
        return v;
    }
    rt.enter();
    let s87 = zp::res(b0, &i.l[0]);
    let p92 = zp::cat_path(a0, &i.k[1]);
    let s86 = {
      let mut acc90 = zp::Acc::new();
      for (h88, t89) in zp::groups(&s87) {
        rt.tick();
        let s93 = r0(rt, i, &p92, &t89, b1);
        acc90.add(s93);
      }
      acc90.done()
    };
    let s95 = zp::raf(b0, &i.l[0]);
    let s94 = {
      let mut acc98 = zp::Acc::new();
      for (h96, t97) in zp::groups(&s95) {
        rt.tick();
        let hp100 = [h96];
        let p101 = zp::cat_path(a0, &hp100);
        let s102 = r5(rt, i, &p101, &t97, b1);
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

fn r4(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k104 = rt.key(5);
    k104.space(rt, b0);
    if let Some(v) = rt.look(&k104) {
        return v;
    }
    rt.enter();
    let s107 = zp::res(b0, &i.l[0]);
    let s106 = zp::tails_union(&s107);
    let s109 = zp::raf(b0, &i.l[0]);
    let s108 = {
      let mut acc112 = zp::Acc::new();
      for (h110, t111) in zp::groups(&s109) {
        rt.tick();
        let s114 = r6(rt, i, &t111);
        acc112.add(s114);
      }
      acc112.done()
    };
    let s115 = zp::union(&s106, &s108);
    let res105 = s115;
    rt.leave();
    rt.keep(k104, &res105);
    res105
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k116 = rt.key(6);
    k116.path(a0);
    k116.space(rt, b0);
    k116.space(rt, b1);
    if let Some(v) = rt.look(&k116) {
        return v;
    }
    rt.enter();
    let s119 = zp::res(b0, &i.l[0]);
    let p124 = zp::cat_path(a0, &i.k[1]);
    let s118 = {
      let mut acc122 = zp::Acc::new();
      for (h120, t121) in zp::groups(&s119) {
        rt.tick();
        let s125 = r0(rt, i, &p124, &t121, b1);
        acc122.add(s125);
      }
      acc122.done()
    };
    let s127 = zp::raf(b0, &i.l[0]);
    let s126 = {
      let mut acc130 = zp::Acc::new();
      for (h128, t129) in zp::groups(&s127) {
        rt.tick();
        let hp132 = [h128];
        let p133 = zp::cat_path(a0, &hp132);
        let s134 = r7(rt, i, &p133, &t129, b1);
        acc130.add(s134);
      }
      acc130.done()
    };
    let s135 = zp::union(&s118, &s126);
    let res117 = s135;
    rt.leave();
    rt.keep(k116, &res117);
    res117
}

fn r6(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k136 = rt.key(7);
    k136.space(rt, b0);
    if let Some(v) = rt.look(&k136) {
        return v;
    }
    rt.enter();
    let s139 = zp::res(b0, &i.l[0]);
    let s138 = zp::tails_union(&s139);
    let s141 = zp::raf(b0, &i.l[0]);
    let s140 = {
      let mut acc144 = zp::Acc::new();
      for (h142, t143) in zp::groups(&s141) {
        rt.tick();
        let s146 = r8(rt, i, &t143);
        acc144.add(s146);
      }
      acc144.done()
    };
    let s147 = zp::union(&s138, &s140);
    let res137 = s147;
    rt.leave();
    rt.keep(k136, &res137);
    res137
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k148 = rt.key(8);
    k148.path(a0);
    k148.space(rt, b0);
    k148.space(rt, b1);
    if let Some(v) = rt.look(&k148) {
        return v;
    }
    rt.enter();
    let s151 = zp::res(b0, &i.l[0]);
    let p156 = zp::cat_path(a0, &i.k[1]);
    let s150 = {
      let mut acc154 = zp::Acc::new();
      for (h152, t153) in zp::groups(&s151) {
        rt.tick();
        let s157 = r0(rt, i, &p156, &t153, b1);
        acc154.add(s157);
      }
      acc154.done()
    };
    let s159 = zp::raf(b0, &i.l[0]);
    let s158 = {
      let mut acc162 = zp::Acc::new();
      for (h160, t161) in zp::groups(&s159) {
        rt.tick();
        let hp164 = [h160];
        let p165 = zp::cat_path(a0, &hp164);
        let s166 = r9(rt, i, &p165, &t161, b1);
        acc162.add(s166);
      }
      acc162.done()
    };
    let s167 = zp::union(&s150, &s158);
    let res149 = s167;
    rt.leave();
    rt.keep(k148, &res149);
    res149
}

fn r8(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k168 = rt.key(9);
    k168.space(rt, b0);
    if let Some(v) = rt.look(&k168) {
        return v;
    }
    rt.enter();
    let s171 = zp::res(b0, &i.l[0]);
    let s170 = zp::tails_union(&s171);
    let s173 = zp::raf(b0, &i.l[0]);
    let s172 = {
      let mut acc176 = zp::Acc::new();
      for (h174, t175) in zp::groups(&s173) {
        rt.tick();
        let s178 = r10(rt, i, &t175);
        acc176.add(s178);
      }
      acc176.done()
    };
    let s179 = zp::union(&s170, &s172);
    let res169 = s179;
    rt.leave();
    rt.keep(k168, &res169);
    res169
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k180 = rt.key(10);
    k180.path(a0);
    k180.space(rt, b0);
    k180.space(rt, b1);
    if let Some(v) = rt.look(&k180) {
        return v;
    }
    rt.enter();
    let s183 = zp::res(b0, &i.l[0]);
    let p188 = zp::cat_path(a0, &i.k[1]);
    let s182 = {
      let mut acc186 = zp::Acc::new();
      for (h184, t185) in zp::groups(&s183) {
        rt.tick();
        let s189 = r0(rt, i, &p188, &t185, b1);
        acc186.add(s189);
      }
      acc186.done()
    };
    let s191 = zp::raf(b0, &i.l[0]);
    let s190 = {
      let mut acc194 = zp::Acc::new();
      for (h192, t193) in zp::groups(&s191) {
        rt.tick();
        let hp196 = [h192];
        let p197 = zp::cat_path(a0, &hp196);
        let s198 = r11(rt, i, &p197, &t193, b1);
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

fn r10(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k200 = rt.key(11);
    k200.space(rt, b0);
    if let Some(v) = rt.look(&k200) {
        return v;
    }
    rt.enter();
    let s203 = zp::res(b0, &i.l[0]);
    let s202 = zp::tails_union(&s203);
    let s205 = zp::raf(b0, &i.l[0]);
    let s204 = {
      let mut acc208 = zp::Acc::new();
      for (h206, t207) in zp::groups(&s205) {
        rt.tick();
        let s210 = r12(rt, i, &t207);
        acc208.add(s210);
      }
      acc208.done()
    };
    let s211 = zp::union(&s202, &s204);
    let res201 = s211;
    rt.leave();
    rt.keep(k200, &res201);
    res201
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k212 = rt.key(12);
    k212.path(a0);
    k212.space(rt, b0);
    k212.space(rt, b1);
    if let Some(v) = rt.look(&k212) {
        return v;
    }
    rt.enter();
    let s215 = zp::res(b0, &i.l[0]);
    let p220 = zp::cat_path(a0, &i.k[1]);
    let s214 = {
      let mut acc218 = zp::Acc::new();
      for (h216, t217) in zp::groups(&s215) {
        rt.tick();
        let s221 = r0(rt, i, &p220, &t217, b1);
        acc218.add(s221);
      }
      acc218.done()
    };
    let res213 = s214;
    rt.leave();
    rt.keep(k212, &res213);
    res213
}

fn r12(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k222 = rt.key(13);
    k222.space(rt, b0);
    if let Some(v) = rt.look(&k222) {
        return v;
    }
    rt.enter();
    let s225 = zp::res(b0, &i.l[0]);
    let s224 = zp::tails_union(&s225);
    let res223 = s224;
    rt.leave();
    rt.keep(k222, &res223);
    res223
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s2 = zp::res(&i.m[0], &i.l[0]);
    let p7 = zp::cat_path(&i.k[0], &i.k[1]);
    let s1 = {
      let mut acc5 = zp::Acc::new();
      for (h3, t4) in zp::groups(&s2) {
        rt.tick();
        let s8 = r0(rt, i, &p7, &t4, &i.m[1]);
        acc5.add(s8);
      }
      acc5.done()
    };
    let s10 = zp::raf(&i.m[0], &i.l[0]);
    let s9 = {
      let mut acc13 = zp::Acc::new();
      for (h11, t12) in zp::groups(&s10) {
        rt.tick();
        let hp15 = [h11];
        let p16 = zp::cat_path(&i.k[0], &hp15);
        let s17 = r1(rt, i, &p16, &t12, &i.m[1]);
        acc13.add(s17);
      }
      acc13.done()
    };
    let s18 = zp::union(&s1, &s9);
    let s19 = zp::wrap(&s18, &i.k[2]);
    s19
}
// inputs: K 6, L 1, R 0, M 2
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f91d965cb7c5f96b01ed", run: p0::run, consts: 6, lits: 1, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
