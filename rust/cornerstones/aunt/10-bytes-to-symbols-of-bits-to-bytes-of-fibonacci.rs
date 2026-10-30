// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key fb777f72513a4a487e75
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00.00.00.00.01.01"
//   K[2] = "00"
//   K[3] = "01"
//   K[4] = "01.00.01.01"
//   K[5] = "01.00.00.00.01.01"
//   K[6] = "01.00.00.01.01"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--no-memo | --counts | --check]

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
        let mut k12 = rt.key(0x4b16e3414a1b3da3);
        k12.byte(h8);
        k12.space(rt, &t9);
        k12.path(&p7);
        k12.hash(hs13);
        let r11 = match rt.look(&k12) {
          Some(v) => v,
          None => {
            let s14 = r0(rt, i, &p7, &t9, b1);
            let v = s14;
            rt.keep(k12, &v);
            v
          }
        };
        acc10.add(r11);
      }
      acc10.done()
    };
    let s16 = zp::res(b0, &i.l[1]);
    let p17 = zp::cat_path(a0, &i.k[3]);
    let s15 = {
      let mut acc20 = zp::Acc::new();
      for (h18, t19) in zp::groups(&s16) {
        rt.tick();
        let mut k22 = rt.key(0xb77fae91568e91e9);
        k22.byte(h18);
        k22.space(rt, &t19);
        k22.path(&p17);
        k22.hash(hs13);
        let r21 = match rt.look(&k22) {
          Some(v) => v,
          None => {
            let s23 = r1(rt, i, &p17, &t19, b1);
            let v = s23;
            rt.keep(k22, &v);
            v
          }
        };
        acc20.add(r21);
      }
      acc20.done()
    };
    let s24 = zp::union(&s5, &s15);
    let res4 = s24;
    rt.leave();
    rt.keep(k3, &res4);
    res4
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k25 = rt.key(2);
    k25.path(a0);
    k25.space(rt, b0);
    k25.space(rt, b1);
    if let Some(v) = rt.look(&k25) {
        return v;
    }
    rt.enter();
    let s28 = zp::res(b0, &i.l[0]);
    let p29 = zp::cat_path(a0, &i.k[2]);
    let hs35 = rt.token(b1);
    let s27 = {
      let mut acc32 = zp::Acc::new();
      for (h30, t31) in zp::groups(&s28) {
        rt.tick();
        let mut k34 = rt.key(0xe8f4f4f8f67637c9);
        k34.byte(h30);
        k34.space(rt, &t31);
        k34.path(&p29);
        k34.hash(hs35);
        let r33 = match rt.look(&k34) {
          Some(v) => v,
          None => {
            let s36 = r0(rt, i, &p29, &t31, b1);
            let v = s36;
            rt.keep(k34, &v);
            v
          }
        };
        acc32.add(r33);
      }
      acc32.done()
    };
    let s38 = zp::res(b0, &i.l[1]);
    let p39 = zp::cat_path(a0, &i.k[3]);
    let s37 = {
      let mut acc42 = zp::Acc::new();
      for (h40, t41) in zp::groups(&s38) {
        rt.tick();
        let mut k44 = rt.key(0x18eb6aa1383febd1);
        k44.byte(h40);
        k44.space(rt, &t41);
        k44.path(&p39);
        k44.hash(hs35);
        let r43 = match rt.look(&k44) {
          Some(v) => v,
          None => {
            let s45 = r2(rt, i, &p39, &t41, b1);
            let v = s45;
            rt.keep(k44, &v);
            v
          }
        };
        acc42.add(r43);
      }
      acc42.done()
    };
    let s46 = zp::union(&s27, &s37);
    let res26 = s46;
    rt.leave();
    rt.keep(k25, &res26);
    res26
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k47 = rt.key(3);
    k47.path(a0);
    k47.space(rt, b0);
    k47.space(rt, b1);
    if let Some(v) = rt.look(&k47) {
        return v;
    }
    rt.enter();
    let s49 = zp::unwrap(b1, &i.k[4]);
    let s50 = zp::unwrap(b1, &i.k[5]);
    let p51 = zp::cat_path(&i.k[5], a0);
    let s52 = zp::unwrap(b1, &p51);
    let s53 = zp::res(&s50, &s52);
    let s54 = r3(rt, i, &s53);
    let s55 = zp::res(&s49, &s54);
    let s56 = r3(rt, i, &s55);
    let s57 = zp::sub(&s56, &s52);
    let s58 = zp::unwrap(b1, &i.k[6]);
    let s59 = zp::inter(&s57, &s58);
    let s60 = zp::wrap(&s59, a0);
    let res48 = s60;
    rt.leave();
    rt.keep(k47, &res48);
    res48
}

fn r3(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k61 = rt.key(4);
    k61.space(rt, b0);
    if let Some(v) = rt.look(&k61) {
        return v;
    }
    rt.enter();
    let s64 = zp::res(b0, &i.l[0]);
    let s63 = {
      let mut acc67 = zp::Acc::new();
      for (h65, t66) in zp::groups(&s64) {
        rt.tick();
        let mut k69 = rt.key(0xea39f31fb4131bd7);
        k69.byte(h65);
        k69.space(rt, &t66);
        let r68 = match rt.look(&k69) {
          Some(v) => v,
          None => {
            let s70 = r3(rt, i, &t66);
            let v = s70;
            rt.keep(k69, &v);
            v
          }
        };
        acc67.add(r68);
      }
      acc67.done()
    };
    let s72 = zp::res(b0, &i.l[1]);
    let s71 = {
      let mut acc75 = zp::Acc::new();
      for (h73, t74) in zp::groups(&s72) {
        rt.tick();
        let mut k77 = rt.key(0xa04b8eef52ada36f);
        k77.byte(h73);
        k77.space(rt, &t74);
        let r76 = match rt.look(&k77) {
          Some(v) => v,
          None => {
            let s78 = r4(rt, i, &t74);
            let v = s78;
            rt.keep(k77, &v);
            v
          }
        };
        acc75.add(r76);
      }
      acc75.done()
    };
    let s79 = zp::union(&s63, &s71);
    let res62 = s79;
    rt.leave();
    rt.keep(k61, &res62);
    res62
}

fn r4(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k80 = rt.key(5);
    k80.space(rt, b0);
    if let Some(v) = rt.look(&k80) {
        return v;
    }
    rt.enter();
    let s83 = zp::res(b0, &i.l[0]);
    let s82 = {
      let mut acc86 = zp::Acc::new();
      for (h84, t85) in zp::groups(&s83) {
        rt.tick();
        let mut k88 = rt.key(0x4f1e0a4b18cdae1d);
        k88.byte(h84);
        k88.space(rt, &t85);
        let r87 = match rt.look(&k88) {
          Some(v) => v,
          None => {
            let s89 = r3(rt, i, &t85);
            let v = s89;
            rt.keep(k88, &v);
            v
          }
        };
        acc86.add(r87);
      }
      acc86.done()
    };
    let s91 = zp::res(b0, &i.l[1]);
    let s90 = zp::tails_union(&s91);
    let s92 = zp::union(&s82, &s90);
    let res81 = s92;
    rt.leave();
    rt.keep(k80, &res81);
    res81
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.k[0], &i.m[0], &i.m[1]);
    let s2 = zp::wrap(&s1, &i.k[1]);
    s2
}
// inputs: K 7, L 2, R 0, M 2
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "fb777f72513a4a487e75", run: p0::run, consts: 7, lits: 2, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
