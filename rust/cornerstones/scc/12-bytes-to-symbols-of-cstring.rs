// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key eeb159a1681d9ac9b72b
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "65.64.67.65.00"
//   K[1] = ""
//   K[2] = "00"
//   L[0] = a literal, 1 paths
//   M[0] = S"g", 12 paths
// value: 6 paths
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
    let s30 = zp::res(b0, &i.l[0]);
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
    let s38 = zp::raf(b0, &i.l[0]);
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
    let s50 = zp::res(b0, &i.l[0]);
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
    let s58 = zp::raf(b0, &i.l[0]);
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
    let s70 = r7(rt, i, &i.k[1], &s69, b1, b0, b2);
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
    let s73 = r8(rt, i, &i.k[1], a0, b0);
    let res72 = s73;
    rt.leave();
    rt.keep(k71, &res72);
    res72
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s76 = zp::single(a0);
    let res75 = s76;
    res75
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s79 = zp::single(a0);
    let res78 = s79;
    res78
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k80 = rt.key(6);
    k80.path(a0);
    k80.space(rt, b0);
    k80.space(rt, b1);
    k80.space(rt, b2);
    k80.space(rt, b3);
    if let Some(v) = rt.look(&k80) {
        return v;
    }
    rt.enter();
    let s83 = zp::res(b0, &i.l[0]);
    let p84 = zp::cat_path(a0, &i.k[2]);
    let hs90 = rt.token(b1);
    let hs91 = rt.token(b2);
    let hs92 = rt.token(b3);
    let s82 = {
      let mut acc87 = zp::Acc::new();
      for (h85, t86) in zp::groups(&s83) {
        rt.tick();
        let mut k89 = rt.key(0xfc7d7f763b08dbdf);
        k89.byte(h85);
        k89.space(rt, &t86);
        k89.path(&p84);
        k89.hash(hs90);
        k89.hash(hs91);
        k89.hash(hs92);
        let r88 = match rt.look(&k89) {
          Some(v) => v,
          None => {
            let s93 = r9(rt, i, &p84, &t86, b1, b2, b3);
            let v = s93;
            rt.keep(k89, &v);
            v
          }
        };
        acc87.add(r88);
      }
      acc87.done()
    };
    let s95 = zp::raf(b0, &i.l[0]);
    let s94 = {
      let mut acc98 = zp::Acc::new();
      for (h96, t97) in zp::groups(&s95) {
        rt.tick();
        let mut k100 = rt.key(0x6f063e627de1f791);
        k100.byte(h96);
        k100.space(rt, &t97);
        k100.path(a0);
        k100.hash(hs90);
        k100.hash(hs91);
        k100.hash(hs92);
        let r99 = match rt.look(&k100) {
          Some(v) => v,
          None => {
            let hp101 = [h96];
            let p102 = zp::cat_path(a0, &hp101);
            let s103 = r7(rt, i, &p102, &t97, b1, b2, b3);
            let v = s103;
            rt.keep(k100, &v);
            v
          }
        };
        acc98.add(r99);
      }
      acc98.done()
    };
    let s104 = zp::union(&s82, &s94);
    let res81 = s104;
    rt.leave();
    rt.keep(k80, &res81);
    res81
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k105 = rt.key(7);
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
        let s123 = r8(rt, i, &p122, a1, &t118);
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

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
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
    let s128 = zp::single(a0);
    let s127 = {
      let mut cur129 = s128.clone();
      loop {
        rt.tick();
        let step130 = {
          let s131 = zp::inter(&cur129, b3);
          let s132 = zp::inter(&cur129, b3);
          let s133 = zp::res(b2, &s132);
          let s134 = r11(rt, i, &s133);
          let s135 = zp::inter(&s134, b3);
          let s136 = zp::union(&s131, &s135);
          s136
        };
        if !zp::grow(&mut cur129, step130) {
          break;
        }
      }
      cur129
    };
    let s137 = {
      let mut cur138 = s128.clone();
      loop {
        rt.tick();
        let step139 = {
          let s140 = zp::inter(&cur138, b3);
          let s141 = zp::inter(&cur138, b3);
          let s142 = zp::res(b1, &s141);
          let s143 = r11(rt, i, &s142);
          let s144 = zp::inter(&s143, b3);
          let s145 = zp::union(&s140, &s144);
          s145
        };
        if !zp::grow(&mut cur138, step139) {
          break;
        }
      }
      cur138
    };
    let s146 = zp::inter(&s127, &s137);
    let s147 = zp::sub(&s146, &s128);
    let s148 = zp::wrap(&s147, a0);
    let s149 = zp::sub(&s127, &s137);
    let s150 = r3(rt, i, b2, b1, &s149);
    let s151 = zp::sub(&s137, &s127);
    let s152 = r3(rt, i, b2, b1, &s151);
    let s153 = zp::sub(b3, &s127);
    let s154 = zp::sub(&s153, &s137);
    let s155 = r3(rt, i, b2, b1, &s154);
    let s156 = zp::union_all(&[&s148, &s150, &s152, &s155]);
    let res126 = s156;
    rt.leave();
    rt.keep(k125, &res126);
    res126
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let p159 = zp::cat_path(a0, a1);
    let s160 = zp::single(&p159);
    let res158 = s160;
    res158
}

fn r11(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k161 = rt.key(9);
    k161.space(rt, b0);
    if let Some(v) = rt.look(&k161) {
        return v;
    }
    rt.enter();
    let s164 = zp::res(b0, &i.l[0]);
    let s163 = zp::tails_union(&s164);
    let s166 = zp::raf(b0, &i.l[0]);
    let s165 = {
      let mut acc169 = zp::Acc::new();
      for (h167, t168) in zp::groups(&s166) {
        rt.tick();
        let s171 = r11(rt, i, &t168);
        acc169.add(s171);
      }
      acc169.done()
    };
    let s172 = zp::union(&s163, &s165);
    let res162 = s172;
    rt.leave();
    rt.keep(k161, &res162);
    res162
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
  zp::Program { key: "eeb159a1681d9ac9b72b", run: p0::run, consts: 3, lits: 1, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
