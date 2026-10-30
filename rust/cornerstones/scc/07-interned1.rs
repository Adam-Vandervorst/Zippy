// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key 093904a72e66f71415c7
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "04"
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-interned1.rs -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k22 = rt.key(1);
    k22.space(rt, b0);
    k22.space(rt, b1);
    k22.space(rt, b2);
    if let Some(v) = rt.look(&k22) {
        return v;
    }
    rt.enter();
    let s25 = zp::range(b2, 1, 2);
    let hs31 = rt.token(b0);
    let hs32 = rt.token(b2);
    let hs33 = rt.token(b1);
    let s24 = {
      let mut acc28 = zp::Acc::new();
      for (h26, t27) in zp::groups(&s25) {
        rt.tick();
        let mut k30 = rt.key(0x1f57a4234f051cc5);
        k30.byte(h26);
        k30.space(rt, &t27);
        k30.hash(hs31);
        k30.hash(hs32);
        k30.hash(hs33);
        let r29 = match rt.look(&k30) {
          Some(v) => v,
          None => {
            let hp34 = [h26];
            let s35 = zp::single(&hp34);
            let s36 = r1(rt, i, b0, b2, &s35);
            let s37 = r1(rt, i, b1, b2, &s35);
            let s38 = zp::inter(&s36, &s37);
            let s39 = zp::sub(&s38, &s35);
            let s40 = zp::wrap(&s39, &hp34);
            let s41 = zp::sub(&s36, &s37);
            let s42 = r0(rt, i, b0, b1, &s41);
            let s43 = zp::sub(&s37, &s36);
            let s44 = r0(rt, i, b0, b1, &s43);
            let s45 = zp::sub(b2, &s36);
            let s46 = zp::sub(&s45, &s37);
            let s47 = r0(rt, i, b0, b1, &s46);
            let s48 = zp::union_all(&[&s40, &s42, &s44, &s47]);
            let v = s48;
            rt.keep(k30, &v);
            v
          }
        };
        acc28.add(r29);
      }
      acc28.done()
    };
    let res23 = s24;
    rt.leave();
    rt.keep(k22, &res23);
    res23
}

fn r1(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k49 = rt.key(2);
    k49.space(rt, b0);
    k49.space(rt, b1);
    k49.space(rt, b2);
    if let Some(v) = rt.look(&k49) {
        return v;
    }
    rt.enter();
    let s51 = {
      let mut cur52 = b2.clone();
      loop {
        rt.tick();
        let step53 = {
          let s54 = zp::inter(&cur52, b1);
          let s55 = zp::inter(&cur52, b1);
          let s56 = zp::res(b0, &s55);
          let s57 = zp::tails_union(&s56);
          let s58 = zp::inter(&s57, b1);
          let s59 = zp::union(&s54, &s58);
          s59
        };
        if !zp::grow(&mut cur52, step53) {
          break;
        }
      }
      cur52
    };
    let res50 = s51;
    rt.leave();
    rt.keep(k49, &res50);
    res50
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], &i.k[0]);
    let s2 = {
      let mut acc5 = zp::Acc::new();
      for (h3, t4) in zp::groups(&s1) {
        rt.tick();
        let hp8 = [h3];
        let mut k16 = rt.key(0xc3f7423ee77ebc14);
        let hs17 = rt.token(&t4);
        k16.hash(hs17);
        k16.path(&hp8);
        let s7 = match rt.look(&k16) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc11 = zp::Acc::new();
              for (h9, t10) in zp::groups(&t4) {
                rt.tick();
                let hp13 = [h9];
                let p14 = zp::cat_path(&hp13, &hp8);
                let s15 = zp::single(&p14);
                acc11.add(s15);
              }
              acc11.done()
            };
            rt.keep(k16, &v);
            v
          }
        };
        acc5.add(s7);
      }
      acc5.done()
    };
    let s18 = zp::head(&s1);
    let s19 = zp::head(&s2);
    let s20 = zp::union(&s18, &s19);
    let s21 = r0(rt, i, &s1, &s2, &s20);
    s21
}
// inputs: K 1, L 0, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "093904a72e66f71415c7", run: p0::run, consts: 1, lits: 0, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
