// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key c3e48f685660cca31992
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00"
//   K[2] = "01"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--no-memo | --counts | --check]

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
        let s18 = r1(rt, i, &p17, &t14, b1);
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
        let s26 = r3(rt, i, &p25, &t22, b1);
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
        let s45 = r1(rt, i, &p44, &t41, b1);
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
        let s53 = r4(rt, i, &p52, &t49, b1);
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
    let s57 = zp::res(b1, b0);
    let s58 = r5(rt, i, &s57);
    let s59 = zp::wrap(&s58, a0);
    let res56 = s59;
    rt.leave();
    rt.keep(k55, &res56);
    res56
}

fn r5(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k60 = rt.key(6);
    k60.space(rt, b0);
    if let Some(v) = rt.look(&k60) {
        return v;
    }
    rt.enter();
    let s63 = zp::res(b0, &i.l[0]);
    let s62 = {
      let mut acc66 = zp::Acc::new();
      for (h64, t65) in zp::groups(&s63) {
        rt.tick();
        let s68 = r5(rt, i, &t65);
        acc66.add(s68);
      }
      acc66.done()
    };
    let s70 = zp::res(b0, &i.l[1]);
    let s69 = {
      let mut acc73 = zp::Acc::new();
      for (h71, t72) in zp::groups(&s70) {
        rt.tick();
        let s75 = r6(rt, i, &t72);
        acc73.add(s75);
      }
      acc73.done()
    };
    let s76 = zp::union(&s62, &s69);
    let res61 = s76;
    rt.leave();
    rt.keep(k60, &res61);
    res61
}

fn r6(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k77 = rt.key(7);
    k77.space(rt, b0);
    if let Some(v) = rt.look(&k77) {
        return v;
    }
    rt.enter();
    let s80 = zp::res(b0, &i.l[0]);
    let s79 = {
      let mut acc83 = zp::Acc::new();
      for (h81, t82) in zp::groups(&s80) {
        rt.tick();
        let s85 = r5(rt, i, &t82);
        acc83.add(s85);
      }
      acc83.done()
    };
    let s87 = zp::res(b0, &i.l[1]);
    let s86 = zp::tails_union(&s87);
    let s88 = zp::union(&s79, &s86);
    let res78 = s88;
    rt.leave();
    rt.keep(k77, &res78);
    res78
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
// inputs: K 3, L 2, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "c3e48f685660cca31992", run: p0::run, consts: 3, lits: 2, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
