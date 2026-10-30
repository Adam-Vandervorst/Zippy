// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key 4f5bc73bf16c1fb6954f
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-interned1.rs -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--no-memo | --counts | --check]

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
    let s4 = {
      let mut acc7 = zp::Acc::new();
      for (h5, t6) in zp::groups(b2) {
        rt.tick();
        let s9 = zp::res(b0, &t6);
        let s10 = zp::tails_union(&s9);
        acc7.arc(h5, s10);
      }
      acc7.done()
    };
    let s11 = zp::sub(&s4, b1);
    let s12 = zp::union(b1, &s11);
    let s13 = r1s(rt, i, b0, &s12, &s11);
    let s14 = zp::union(b1, &s13);
    let res3 = s14;
    rt.leave();
    rt.keep(k2, &res3);
    res3
}

fn r1s(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k15 = rt.key(2);
    k15.space(rt, b0);
    k15.space(rt, b1);
    k15.space(rt, b2);
    if let Some(v) = rt.look(&k15) {
        return v;
    }
    rt.enter();
    let mut same17 = true;
    if same17 {
        let s18 = {
          let mut acc21 = zp::Acc::new();
          for (h19, t20) in zp::groups(b2) {
            rt.tick();
            let s23 = zp::res(b0, &t20);
            let s24 = zp::tails_union(&s23);
            acc21.arc(h19, s24);
          }
          acc21.done()
        };
        let s25 = zp::sub(&s18, b1);
        let s26 = zp::union(b1, &s25);
        same17 = rt.same(&s26, b1);
    }
    if same17 {
        let s27 = {
          let mut acc30 = zp::Acc::new();
          for (h28, t29) in zp::groups(b2) {
            rt.tick();
            let s32 = zp::res(b0, &t29);
            let s33 = zp::tails_union(&s32);
            acc30.arc(h28, s33);
          }
          acc30.done()
        };
        let s34 = zp::sub(&s27, b1);
        same17 = rt.same(&s34, b2);
    }
    let res16 = if same17 {
        b1.clone()
    } else {
        r0(rt, i, b0, b1, b2)
    };
    rt.leave();
    rt.keep(k15, &res16);
    res16
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
// inputs: K 0, L 0, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "4f5bc73bf16c1fb6954f", run: p0::run, consts: 0, lits: 0, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
