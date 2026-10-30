// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key b8d66075c6197b716396
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "41.75.6e.74.00"
//   K[2] = "00"
//   K[3] = "70.61.72.65.6e.74.00"
//   K[4] = "63.68.69.6c.64.00"
//   K[5] = "66.65.6d.61.6c.65.00"
//   L[0] = a literal, 1 paths
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k3 = rt.key(1);
    k3.path(a0);
    k3.space(rt, b0);
    k3.space(rt, b1);
    if let Some(v) = rt.look(&k3) {
        return v;
    }
    rt.enter();
    let s6 = zp::res(b0, &i.l[0]);
    let p7 = zp::cat_path(a0, &i.k[2]);
    let hs13 = rt.token(b1);
    let s5 = {
      let mut acc10 = zp::Acc::new();
      for (h8, t9) in zp::groups(&s6) {
        rt.tick();
        let mut k12 = rt.key(0x8509b8a0c0b642e0);
        k12.byte(h8);
        k12.space(rt, &t9);
        k12.path(&p7);
        k12.hash(hs13);
        let r11 = match rt.look(&k12) {
          Some(v) => v,
          None => {
            let s14 = r1(rt, i, &p7, &t9, b1);
            let v = s14;
            rt.keep(k12, &v);
            v
          }
        };
        acc10.add(r11);
      }
      acc10.done()
    };
    let s16 = zp::raf(b0, &i.l[0]);
    let s15 = {
      let mut acc19 = zp::Acc::new();
      for (h17, t18) in zp::groups(&s16) {
        rt.tick();
        let mut k21 = rt.key(0x535ae432d47dbdfc);
        k21.byte(h17);
        k21.space(rt, &t18);
        k21.path(a0);
        k21.hash(hs13);
        let r20 = match rt.look(&k21) {
          Some(v) => v,
          None => {
            let hp22 = [h17];
            let p23 = zp::cat_path(a0, &hp22);
            let s24 = r0(rt, i, &p23, &t18, b1);
            let v = s24;
            rt.keep(k21, &v);
            v
          }
        };
        acc19.add(r20);
      }
      acc19.done()
    };
    let s25 = zp::union(&s5, &s15);
    let res4 = s25;
    rt.leave();
    rt.keep(k3, &res4);
    res4
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k26 = rt.key(2);
    k26.path(a0);
    k26.space(rt, b0);
    k26.space(rt, b1);
    if let Some(v) = rt.look(&k26) {
        return v;
    }
    rt.enter();
    let s28 = zp::unwrap(b1, &i.k[3]);
    let s29 = zp::unwrap(b1, &i.k[4]);
    let p30 = zp::cat_path(&i.k[4], a0);
    let s31 = zp::unwrap(b1, &p30);
    let s32 = zp::res(&s29, &s31);
    let s33 = r2(rt, i, &s32);
    let s34 = zp::res(&s28, &s33);
    let s35 = r2(rt, i, &s34);
    let s36 = zp::sub(&s35, &s31);
    let s37 = zp::unwrap(b1, &i.k[5]);
    let s38 = zp::inter(&s36, &s37);
    let s39 = zp::wrap(&s38, a0);
    let res27 = s39;
    rt.leave();
    rt.keep(k26, &res27);
    res27
}

fn r2(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k40 = rt.key(3);
    k40.space(rt, b0);
    if let Some(v) = rt.look(&k40) {
        return v;
    }
    rt.enter();
    let s43 = zp::res(b0, &i.l[0]);
    let s42 = zp::tails_union(&s43);
    let s45 = zp::raf(b0, &i.l[0]);
    let s44 = {
      let mut acc48 = zp::Acc::new();
      for (h46, t47) in zp::groups(&s45) {
        rt.tick();
        let mut k50 = rt.key(0xeda2000813695555);
        k50.byte(h46);
        k50.space(rt, &t47);
        let r49 = match rt.look(&k50) {
          Some(v) => v,
          None => {
            let s51 = r2(rt, i, &t47);
            let v = s51;
            rt.keep(k50, &v);
            v
          }
        };
        acc48.add(r49);
      }
      acc48.done()
    };
    let s52 = zp::union(&s42, &s44);
    let res41 = s52;
    rt.leave();
    rt.keep(k40, &res41);
    res41
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.k[0], &i.m[0], &i.m[1]);
    let s2 = zp::wrap(&s1, &i.k[1]);
    s2
}
// inputs: K 6, L 1, R 0, M 2
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "b8d66075c6197b716396", run: p0::run, consts: 6, lits: 1, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
