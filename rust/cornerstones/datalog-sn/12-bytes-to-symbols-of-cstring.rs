// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key c5ae74e4e06db8e9bf29
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00"
//   L[0] = a literal, 1 paths
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--no-memo | --counts | --check]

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
    let s20 = zp::raf(b0, &i.l[0]);
    let s19 = {
      let mut acc23 = zp::Acc::new();
      for (h21, t22) in zp::groups(&s20) {
        rt.tick();
        let hp25 = [h21];
        let p26 = zp::cat_path(a0, &hp25);
        let s27 = r1(rt, i, &p26, &t22, b1);
        acc23.add(s27);
      }
      acc23.done()
    };
    let s28 = zp::union(&s11, &s19);
    let res10 = s28;
    rt.leave();
    rt.keep(k9, &res10);
    res10
}

fn r2s(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k29 = rt.key(3);
    k29.space(rt, b0);
    k29.space(rt, b1);
    k29.space(rt, b2);
    if let Some(v) = rt.look(&k29) {
        return v;
    }
    rt.enter();
    let mut same31 = true;
    if same31 {
        let s32 = r1(rt, i, &i.k[0], b2, b0);
        let s33 = zp::sub(&s32, b1);
        let s34 = zp::union(b1, &s33);
        same31 = rt.same(&s34, b1);
    }
    if same31 {
        let s35 = r1(rt, i, &i.k[0], b2, b0);
        let s36 = zp::sub(&s35, b1);
        same31 = rt.same(&s36, b2);
    }
    let res30 = if same31 {
        b1.clone()
    } else {
        r0(rt, i, b0, b1, b2)
    };
    rt.leave();
    rt.keep(k29, &res30);
    res30
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k37 = rt.key(4);
    k37.path(a0);
    k37.space(rt, b0);
    k37.space(rt, b1);
    if let Some(v) = rt.look(&k37) {
        return v;
    }
    rt.enter();
    let s39 = zp::res(b1, b0);
    let s40 = r4(rt, i, &s39);
    let s41 = zp::wrap(&s40, a0);
    let res38 = s41;
    rt.leave();
    rt.keep(k37, &res38);
    res38
}

fn r4(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k42 = rt.key(5);
    k42.space(rt, b0);
    if let Some(v) = rt.look(&k42) {
        return v;
    }
    rt.enter();
    let s45 = zp::res(b0, &i.l[0]);
    let s44 = zp::tails_union(&s45);
    let s47 = zp::raf(b0, &i.l[0]);
    let s46 = {
      let mut acc50 = zp::Acc::new();
      for (h48, t49) in zp::groups(&s47) {
        rt.tick();
        let s52 = r4(rt, i, &t49);
        acc50.add(s52);
      }
      acc50.done()
    };
    let s53 = zp::union(&s44, &s46);
    let res43 = s53;
    rt.leave();
    rt.keep(k42, &res43);
    res43
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
// inputs: K 2, L 1, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "c5ae74e4e06db8e9bf29", run: p0::run, consts: 2, lits: 1, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
