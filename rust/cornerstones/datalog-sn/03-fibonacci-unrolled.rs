// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 9ab0128d82fcf92928cf
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0"
//   K[2] = "1"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k2 = rt.key(1);
    k2.space(rt, b0);
    k2.space(rt, b1);
    k2.space(rt, b2);
    if let Some(v) = rt.look(&k2) {
        return v;
    }
    rt.enter();
    let s4 = r1(rt, i, &i.k[0], b2, b0);
    let s5 = zp::sub(&s4, b1);
    let s6 = zp::union(b1, &s5);
    let s7 = r2s(rt, i, b0, &s6, &s5);
    let s8 = zp::union(b1, &s7);
    let res3 = s8;
    rt.leave();
    rt.keep(k2, &res3);
    res3
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k9 = rt.key(2);
    k9.path(a0);
    k9.space(rt, b0);
    k9.space(rt, b1);
    if let Some(v) = rt.look(&k9) {
        return v;
    }
    rt.enter();
    let s12 = zp::res(b0, &i.l[0]);
    let p17 = zp::cat_path(a0, &i.k[1]);
    let s11 = {
      let mut acc15 = zp::Acc::new();
      for (h13, t14) in zp::groups(&s12) {
        rt.tick();
        let s18 = r3(rt, i, &p17, &t14, b1);
        acc15.add(s18);
      }
      acc15.done()
    };
    let s20 = zp::res(b0, &i.l[1]);
    let p25 = zp::cat_path(a0, &i.k[2]);
    let s19 = {
      let mut acc23 = zp::Acc::new();
      for (h21, t22) in zp::groups(&s20) {
        rt.tick();
        let s26 = r4(rt, i, &p25, &t22, b1);
        acc23.add(s26);
      }
      acc23.done()
    };
    let s27 = zp::union(&s11, &s19);
    let res10 = s27;
    rt.leave();
    rt.keep(k9, &res10);
    res10
}

fn r2s(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k28 = rt.key(3);
    k28.space(rt, b0);
    k28.space(rt, b1);
    k28.space(rt, b2);
    if let Some(v) = rt.look(&k28) {
        return v;
    }
    rt.enter();
    let mut same30 = true;
    if same30 {
        let s31 = r1(rt, i, &i.k[0], b2, b0);
        let s32 = zp::sub(&s31, b1);
        let s33 = zp::union(b1, &s32);
        same30 = rt.same(&s33, b1);
    }
    if same30 {
        let s34 = r1(rt, i, &i.k[0], b2, b0);
        let s35 = zp::sub(&s34, b1);
        same30 = rt.same(&s35, b2);
    }
    let res29 = if same30 {
        b1.clone()
    } else {
        r0(rt, i, b0, b1, b2)
    };
    rt.leave();
    rt.keep(k28, &res29);
    res29
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k36 = rt.key(4);
    k36.path(a0);
    k36.space(rt, b0);
    k36.space(rt, b1);
    if let Some(v) = rt.look(&k36) {
        return v;
    }
    rt.enter();
    let s39 = zp::res(b0, &i.l[0]);
    let p44 = zp::cat_path(a0, &i.k[1]);
    let s38 = {
      let mut acc42 = zp::Acc::new();
      for (h40, t41) in zp::groups(&s39) {
        rt.tick();
        let s45 = r5(rt, i, &p44, &t41, b1);
        acc42.add(s45);
      }
      acc42.done()
    };
    let s47 = zp::res(b0, &i.l[1]);
    let p52 = zp::cat_path(a0, &i.k[2]);
    let s46 = {
      let mut acc50 = zp::Acc::new();
      for (h48, t49) in zp::groups(&s47) {
        rt.tick();
        let s53 = r6(rt, i, &p52, &t49, b1);
        acc50.add(s53);
      }
      acc50.done()
    };
    let s54 = zp::union(&s38, &s46);
    let res37 = s54;
    rt.leave();
    rt.keep(k36, &res37);
    res37
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k55 = rt.key(5);
    k55.path(a0);
    k55.space(rt, b0);
    k55.space(rt, b1);
    if let Some(v) = rt.look(&k55) {
        return v;
    }
    rt.enter();
    let s58 = zp::res(b0, &i.l[0]);
    let p63 = zp::cat_path(a0, &i.k[1]);
    let s57 = {
      let mut acc61 = zp::Acc::new();
      for (h59, t60) in zp::groups(&s58) {
        rt.tick();
        let s64 = r5(rt, i, &p63, &t60, b1);
        acc61.add(s64);
      }
      acc61.done()
    };
    let s66 = zp::res(b0, &i.l[1]);
    let p71 = zp::cat_path(a0, &i.k[2]);
    let s65 = {
      let mut acc69 = zp::Acc::new();
      for (h67, t68) in zp::groups(&s66) {
        rt.tick();
        let s72 = r7(rt, i, &p71, &t68, b1);
        acc69.add(s72);
      }
      acc69.done()
    };
    let s73 = zp::union(&s57, &s65);
    let res56 = s73;
    rt.leave();
    rt.keep(k55, &res56);
    res56
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k74 = rt.key(6);
    k74.path(a0);
    k74.space(rt, b0);
    k74.space(rt, b1);
    if let Some(v) = rt.look(&k74) {
        return v;
    }
    rt.enter();
    let s77 = zp::res(b0, &i.l[1]);
    let p82 = zp::cat_path(a0, &i.k[2]);
    let s76 = {
      let mut acc80 = zp::Acc::new();
      for (h78, t79) in zp::groups(&s77) {
        rt.tick();
        let s83 = r8(rt, i, &p82, &t79, b1);
        acc80.add(s83);
      }
      acc80.done()
    };
    let res75 = s76;
    rt.leave();
    rt.keep(k74, &res75);
    res75
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k84 = rt.key(7);
    k84.path(a0);
    k84.space(rt, b0);
    k84.space(rt, b1);
    if let Some(v) = rt.look(&k84) {
        return v;
    }
    rt.enter();
    let s87 = zp::res(b0, &i.l[1]);
    let p92 = zp::cat_path(a0, &i.k[2]);
    let s86 = {
      let mut acc90 = zp::Acc::new();
      for (h88, t89) in zp::groups(&s87) {
        rt.tick();
        let s93 = r7(rt, i, &p92, &t89, b1);
        acc90.add(s93);
      }
      acc90.done()
    };
    let res85 = s86;
    rt.leave();
    rt.keep(k84, &res85);
    res85
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k94 = rt.key(8);
    k94.path(a0);
    k94.space(rt, b0);
    k94.space(rt, b1);
    if let Some(v) = rt.look(&k94) {
        return v;
    }
    rt.enter();
    let s96 = zp::res(b1, b0);
    let s97 = r9(rt, i, &s96);
    let s98 = zp::wrap(&s97, a0);
    let res95 = s98;
    rt.leave();
    rt.keep(k94, &res95);
    res95
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k99 = rt.key(9);
    k99.path(a0);
    k99.space(rt, b0);
    k99.space(rt, b1);
    if let Some(v) = rt.look(&k99) {
        return v;
    }
    rt.enter();
    let s102 = zp::res(b0, &i.l[1]);
    let p107 = zp::cat_path(a0, &i.k[2]);
    let s101 = {
      let mut acc105 = zp::Acc::new();
      for (h103, t104) in zp::groups(&s102) {
        rt.tick();
        let s108 = r7(rt, i, &p107, &t104, b1);
        acc105.add(s108);
      }
      acc105.done()
    };
    let res100 = s101;
    rt.leave();
    rt.keep(k99, &res100);
    res100
}

fn r9(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k109 = rt.key(10);
    k109.space(rt, b0);
    if let Some(v) = rt.look(&k109) {
        return v;
    }
    rt.enter();
    let s112 = zp::res(b0, &i.l[0]);
    let s111 = {
      let mut acc115 = zp::Acc::new();
      for (h113, t114) in zp::groups(&s112) {
        rt.tick();
        let s117 = r10(rt, i, &t114);
        acc115.add(s117);
      }
      acc115.done()
    };
    let s119 = zp::res(b0, &i.l[1]);
    let s118 = {
      let mut acc122 = zp::Acc::new();
      for (h120, t121) in zp::groups(&s119) {
        rt.tick();
        let s124 = r11(rt, i, &t121);
        acc122.add(s124);
      }
      acc122.done()
    };
    let s125 = zp::union(&s111, &s118);
    let res110 = s125;
    rt.leave();
    rt.keep(k109, &res110);
    res110
}

fn r10(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k126 = rt.key(11);
    k126.space(rt, b0);
    if let Some(v) = rt.look(&k126) {
        return v;
    }
    rt.enter();
    let s129 = zp::res(b0, &i.l[0]);
    let s128 = {
      let mut acc132 = zp::Acc::new();
      for (h130, t131) in zp::groups(&s129) {
        rt.tick();
        let s134 = r12(rt, i, &t131);
        acc132.add(s134);
      }
      acc132.done()
    };
    let s136 = zp::res(b0, &i.l[1]);
    let s135 = {
      let mut acc139 = zp::Acc::new();
      for (h137, t138) in zp::groups(&s136) {
        rt.tick();
        let s141 = r13(rt, i, &t138);
        acc139.add(s141);
      }
      acc139.done()
    };
    let s142 = zp::union(&s128, &s135);
    let res127 = s142;
    rt.leave();
    rt.keep(k126, &res127);
    res127
}

fn r11(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k143 = rt.key(12);
    k143.space(rt, b0);
    if let Some(v) = rt.look(&k143) {
        return v;
    }
    rt.enter();
    let s146 = zp::res(b0, &i.l[0]);
    let s145 = {
      let mut acc149 = zp::Acc::new();
      for (h147, t148) in zp::groups(&s146) {
        rt.tick();
        let s151 = r12(rt, i, &t148);
        acc149.add(s151);
      }
      acc149.done()
    };
    let s153 = zp::res(b0, &i.l[1]);
    let s152 = zp::tails_union(&s153);
    let s154 = zp::union(&s145, &s152);
    let res144 = s154;
    rt.leave();
    rt.keep(k143, &res144);
    res144
}

fn r12(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k155 = rt.key(13);
    k155.space(rt, b0);
    if let Some(v) = rt.look(&k155) {
        return v;
    }
    rt.enter();
    let s158 = zp::res(b0, &i.l[1]);
    let s157 = {
      let mut acc161 = zp::Acc::new();
      for (h159, t160) in zp::groups(&s158) {
        rt.tick();
        let s163 = r14(rt, i, &t160);
        acc161.add(s163);
      }
      acc161.done()
    };
    let res156 = s157;
    rt.leave();
    rt.keep(k155, &res156);
    res156
}

fn r13(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k164 = rt.key(14);
    k164.space(rt, b0);
    if let Some(v) = rt.look(&k164) {
        return v;
    }
    rt.enter();
    let s167 = zp::res(b0, &i.l[1]);
    let s166 = zp::tails_union(&s167);
    let res165 = s166;
    rt.leave();
    rt.keep(k164, &res165);
    res165
}

fn r14(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k168 = rt.key(15);
    k168.space(rt, b0);
    if let Some(v) = rt.look(&k168) {
        return v;
    }
    rt.enter();
    let s171 = zp::res(b0, &i.l[1]);
    let s170 = zp::tails_union(&s171);
    let res169 = s170;
    rt.leave();
    rt.keep(k168, &res169);
    res169
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
// inputs: K 3, L 2, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "9ab0128d82fcf92928cf", run: p0::run, consts: 3, lits: 2, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
